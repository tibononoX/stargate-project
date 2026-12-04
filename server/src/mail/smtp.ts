// A small SMTP client (RFC 5321) for the site's few emails (password recovery): Node's own net and tls, no
// package. One message per connection: TLS from the first byte (port 465) or STARTTLS (587), AUTH PLAIN or LOGIN,
// MAIL, RCPT, DATA. The certificate is always checked, and nothing (no password, no link) leaves without TLS
// unless the mail server is this machine. Errors name the step and the server's code, never what the server
// said (it may repeat the address).
import { randomBytes } from 'node:crypto';
import net from 'node:net';
import tls from 'node:tls';

export type Address = { name: string | null; address: string };

export type SmtpSettings = {
  host: string;
  port: number;
  /** TLS from the first byte (port 465). Otherwise the server must offer STARTTLS (unless it is this machine). */
  secure: boolean;
  user: string | null;
  pass: string | null;
  from: Address;
  /** Per step (connecting, each reply). Default 20 s. */
  timeoutMs?: number;
  /** Certificates to trust instead of the system's (tests). */
  ca?: string;
};

export type Mail = { to: string; subject: string; text: string };

/** An address SMTP can carry without extensions: printable ASCII, one @, a dot in the domain, nothing to escape. */
const PLAIN_ADDRESS = /^[!#-'*+\-/-9=?A-Z^-~]+(\.[!#-'*+\-/-9=?A-Z^-~]+)*@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$/;

export function isSendableAddress(address: string): boolean {
  return address.length <= 254 && PLAIN_ADDRESS.test(address);
}

/** `Name <address>` or `address` (MAIL_FROM). Null if it is neither. */
export function parseAddress(value: string): Address | null {
  const text = value.trim();
  const named = /^(.*?)\s*<([^<>]+)>$/.exec(text);
  const name = named ? named[1]!.trim().replace(/^"(.*)"$/, '$1') : null;
  const address = named ? named[2]!.trim() : text;
  if (!isSendableAddress(address)) return null;
  if (name !== null && /[\u0000-\u001f\u007f"\\]/.test(name)) return null;
  return { name: name || null, address };
}

/** The server is this machine: no one can listen in between. */
export function isLoopback(host: string): boolean {
  const h = host.toLowerCase().replace(/^\[(.*)\]$/, '$1');
  return h === 'localhost' || h === '::1' || /^127\.\d{1,3}\.\d{1,3}\.\d{1,3}$/.test(h);
}

/** A header word in UTF-8 if it isn't plain ASCII (RFC 2047). */
function encodeWord(text: string): string {
  return /^[\x20-\x7e]*$/.test(text) ? text : `=?UTF-8?B?${Buffer.from(text, 'utf8').toString('base64')}?=`;
}

function formatAddress(a: Address): string {
  if (!a.name) return a.address;
  const name = /^[\x20-\x7e]*$/.test(a.name) ? `"${a.name}"` : encodeWord(a.name);
  return `${name} <${a.address}>`;
}

/** The message as sent after DATA: headers, a blank line, the text in base64 (so any line or character is safe). */
export function formatMessage(from: Address, mail: Mail, date: Date, id: string = randomBytes(16).toString('hex')): string {
  if (/[\r\n]/.test(mail.subject)) throw new Error('SMTP: a subject is one line');
  const domain = from.address.slice(from.address.lastIndexOf('@') + 1);
  const body = Buffer.from(mail.text.replace(/\r?\n/g, '\r\n'), 'utf8').toString('base64');
  return [
    `From: ${formatAddress(from)}`,
    `To: ${mail.to}`,
    `Subject: ${encodeWord(mail.subject)}`,
    `Date: ${date.toUTCString().replace('GMT', '+0000')}`,
    `Message-ID: <${id}@${domain}>`,
    'MIME-Version: 1.0',
    'Content-Type: text/plain; charset=utf-8',
    'Content-Transfer-Encoding: base64',
    'Auto-Submitted: auto-generated',
    '',
    ...(body.match(/.{1,76}/g) ?? []),
    '',
  ].join('\r\n');
}

/** A line starting with a dot gets another (RFC 5321 4.5.2), so only the final "." ends the message. */
export function dotStuff(message: string): string {
  return message.replace(/(^|\r\n)\./g, '$1..');
}

export class SmtpError extends Error {
  constructor(
    readonly step: string,
    readonly code: number | null,
  ) {
    super(code === null ? `SMTP: ${step}` : `SMTP: ${step} refused (${code})`);
  }
}

type Reply = { code: number; lines: string[] };

/** Reads the server's replies (multi-line ones joined) off the socket, and sends commands. */
class Conversation {
  private socket!: net.Socket;
  private buffer = '';
  private lines: string[] = [];
  private replies: Reply[] = [];
  private waiting: { resolve: (r: Reply) => void; reject: (e: Error) => void } | null = null;
  private error: Error | null = null;
  private readonly onData = (chunk: Buffer) => this.read(chunk.toString('utf8'));
  private readonly onError = () => this.fail(new SmtpError('connection lost', null));
  private readonly onEnd = () => this.fail(new SmtpError('connection closed by the server', null));
  private readonly onTimeout = () => this.fail(new SmtpError('timed out', null));

  constructor(
    socket: net.Socket,
    private readonly timeoutMs: number,
  ) {
    this.attach(socket);
  }

  private attach(socket: net.Socket) {
    this.socket = socket;
    socket.on('data', this.onData);
    socket.on('error', this.onError);
    socket.on('end', this.onEnd);
    socket.setTimeout(this.timeoutMs, this.onTimeout);
  }

  private detach(): net.Socket {
    const s = this.socket;
    s.off('data', this.onData);
    s.off('error', this.onError);
    s.off('end', this.onEnd);
    s.setTimeout(0);
    s.off('timeout', this.onTimeout);
    return s;
  }

  private read(text: string) {
    this.buffer += text;
    for (let end = this.buffer.indexOf('\n'); end >= 0; end = this.buffer.indexOf('\n')) {
      const line = this.buffer.slice(0, end).replace(/\r$/, '');
      this.buffer = this.buffer.slice(end + 1);
      const m = /^(\d{3})(?:([ -])(.*))?$/.exec(line);
      if (!m) return this.fail(new SmtpError('unexpected reply', null));
      this.lines.push(m[3] ?? '');
      if (m[2] === '-') continue;
      const reply = { code: Number(m[1]), lines: this.lines };
      this.lines = [];
      if (this.waiting) {
        const w = this.waiting;
        this.waiting = null;
        w.resolve(reply);
      } else {
        this.replies.push(reply);
      }
    }
  }

  private fail(error: Error) {
    if (this.error) return;
    this.error = error;
    this.waiting?.reject(error);
    this.waiting = null;
    this.socket.destroy();
  }

  private next(): Promise<Reply> {
    const queued = this.replies.shift();
    if (queued) return Promise.resolve(queued);
    if (this.error) return Promise.reject(this.error);
    return new Promise((resolve, reject) => {
      this.waiting = { resolve, reject };
    });
  }

  /** Sends a line (none: only waits, for the greeting) and expects one of the codes. */
  async command(step: string, line: string | null, expect: readonly number[]): Promise<Reply> {
    if (this.error) throw this.error;
    if (line !== null) this.socket.write(`${line}\r\n`);
    const reply = await this.next();
    if (!expect.includes(reply.code)) throw new SmtpError(step, reply.code);
    return reply;
  }

  /** STARTTLS: the same connection, encrypted from here (anything the server sent before is dropped). */
  async startTls(settings: SmtpSettings): Promise<void> {
    const raw = this.detach();
    this.buffer = '';
    this.lines = [];
    this.replies = [];
    raw.on('error', () => undefined); // its errors reach the TLS socket wrapping it
    const secure = await openTls({ socket: raw, host: settings.host }, settings);
    this.attach(secure);
  }

  close() {
    this.detach().on('error', () => undefined);
    this.socket.destroy();
  }
}

function openTls(base: { socket?: net.Socket; host: string; port?: number }, settings: SmtpSettings): Promise<tls.TLSSocket> {
  return new Promise((resolve, reject) => {
    const socket = tls.connect({
      ...base,
      ...(net.isIP(settings.host) === 0 ? { servername: settings.host } : {}),
      ...(settings.ca ? { ca: settings.ca } : {}),
      minVersion: 'TLSv1.2',
    });
    settle(socket, 'secureConnect', settings, resolve, reject);
  });
}

function openPlain(settings: SmtpSettings): Promise<net.Socket> {
  return new Promise((resolve, reject) => {
    settle(net.connect({ host: settings.host, port: settings.port }), 'connect', settings, resolve, reject);
  });
}

function settle<S extends net.Socket>(socket: S, ready: string, settings: SmtpSettings, resolve: (s: S) => void, reject: (e: Error) => void) {
  const timer = setTimeout(() => done(new SmtpError('timed out connecting', null)), settings.timeoutMs ?? 20_000);
  const onError = (error: Error & { code?: string }) =>
    done(new SmtpError(/CERT|SELF_SIGNED|ALTNAME|UNABLE_TO/.test(error.code ?? '') ? `certificate refused (${error.code})` : `can't connect (${error.code ?? 'error'})`, null));
  const done = (error: Error | null) => {
    clearTimeout(timer);
    socket.off('error', onError);
    socket.off(ready, onReady);
    if (error) {
      socket.destroy();
      reject(error);
    } else {
      resolve(socket);
    }
  };
  const onReady = () => done(null);
  socket.once('error', onError);
  socket.once(ready, onReady);
}

/** The capabilities an EHLO reply lists (its first line is the greeting). */
function capabilities(reply: Reply): Map<string, string[]> {
  const map = new Map<string, string[]>();
  for (const line of reply.lines.slice(1)) {
    const [key, ...rest] = line.trim().split(/[\s=]+/);
    if (key) map.set(key.toUpperCase(), rest.map((r) => r.toUpperCase()));
  }
  return map;
}

/** Sends one email. Resolves once the server has taken it; rejects with an SmtpError otherwise. */
export async function sendMail(settings: SmtpSettings, mail: Mail, date: Date = new Date()): Promise<void> {
  if (!isSendableAddress(mail.to)) throw new SmtpError('the address is not one SMTP can carry', null);
  const message = dotStuff(formatMessage(settings.from, mail, date));
  const timeout = settings.timeoutMs ?? 20_000;
  const socket = settings.secure ? await openTls({ host: settings.host, port: settings.port }, settings) : await openPlain(settings);
  const smtp = new Conversation(socket, timeout);
  const helo = `EHLO ${settings.from.address.slice(settings.from.address.lastIndexOf('@') + 1)}`;
  try {
    await smtp.command('greeting', null, [220]);
    let caps = capabilities(await smtp.command('EHLO', helo, [250]));
    if (!settings.secure) {
      if (caps.has('STARTTLS')) {
        await smtp.command('STARTTLS', 'STARTTLS', [220]);
        await smtp.startTls(settings);
        caps = capabilities(await smtp.command('EHLO', helo, [250]));
      } else if (!isLoopback(settings.host)) {
        throw new SmtpError('the server offers no STARTTLS (refusing to send in clear)', null);
      }
    }
    if (settings.user !== null) {
      const auth = caps.get('AUTH') ?? [];
      const pass = settings.pass ?? '';
      if (auth.includes('PLAIN')) {
        await smtp.command('AUTH', `AUTH PLAIN ${Buffer.from(`\0${settings.user}\0${pass}`, 'utf8').toString('base64')}`, [235]);
      } else if (auth.includes('LOGIN')) {
        await smtp.command('AUTH', 'AUTH LOGIN', [334]);
        await smtp.command('AUTH', Buffer.from(settings.user, 'utf8').toString('base64'), [334]);
        await smtp.command('AUTH', Buffer.from(pass, 'utf8').toString('base64'), [235]);
      } else {
        throw new SmtpError('the server offers no AUTH PLAIN or LOGIN', null);
      }
    }
    await smtp.command('MAIL FROM', `MAIL FROM:<${settings.from.address}>`, [250]);
    await smtp.command('RCPT TO', `RCPT TO:<${mail.to}>`, [250, 251]);
    await smtp.command('DATA', 'DATA', [354]);
    await smtp.command('message', `${message}.`, [250]);
    await smtp.command('QUIT', 'QUIT', [221]).catch(() => undefined);
  } finally {
    smtp.close();
  }
}
