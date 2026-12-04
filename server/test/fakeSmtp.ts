// A fake mail server for the SMTP client's tests: enough of RFC 5321 (EHLO, STARTTLS, AUTH PLAIN and LOGIN,
// MAIL, RCPT, DATA, QUIT) on a local port, recording what it was sent. Its certificate (fixtures/smtp-localhost.*,
// self-signed for localhost and 127.0.0.1) is a test-only one.
import fs from 'node:fs';
import net from 'node:net';
import tls from 'node:tls';

const fixture = (name: string) => fs.readFileSync(new URL(`fixtures/${name}`, import.meta.url), 'utf8');
export const TEST_CERT = fixture('smtp-localhost.crt');
const TEST_KEY = fixture('smtp-localhost.key');

export type Received = { from: string; to: string; data: string; tls: boolean; user: string | null; commands: string[] };

export type FakeSmtpOptions = {
  /** TLS from the first byte (like port 465). */
  implicitTls?: boolean;
  /** Offers STARTTLS (default true unless implicitTls). */
  starttls?: boolean;
  /** The AUTH mechanisms offered (default PLAIN LOGIN) and the one account accepted. */
  auth?: { mechanisms?: string[]; user: string; pass: string };
  /** Refuses this command with this code. */
  refuse?: { command: 'MAIL' | 'RCPT' | 'DATA'; code: number };
  /** Says nothing at all (for timeouts). */
  silent?: boolean;
  /** Hangs up after this command. */
  hangUpAfter?: string;
};

export async function fakeSmtp(options: FakeSmtpOptions = {}) {
  const received: Received[] = [];
  const sockets = new Set<net.Socket>();

  const serve = (socket: net.Socket, secure: boolean) => {
    sockets.add(socket);
    socket.on('error', () => undefined);
    const mail: Received = { from: '', to: '', data: '', tls: secure, user: null, commands: [] };
    let buffer = '';
    let inData = false;
    let login: 'user' | 'pass' | null = null;
    let loginUser = '';
    const say = (line: string): void => {
      socket.write(`${line}\r\n`);
    };

    const onLine = (line: string): 'upgrade' | void => {
      if (inData) {
        if (line === '.') {
          inData = false;
          received.push(mail);
          return say('250 2.0.0 queued');
        }
        mail.data += `${line}\r\n`;
        return;
      }
      if (login) {
        const value = Buffer.from(line, 'base64').toString('utf8');
        if (login === 'user') {
          loginUser = value;
          login = 'pass';
          return say('334 UGFzc3dvcmQ6');
        }
        login = null;
        const ok = loginUser === options.auth?.user && value === options.auth?.pass;
        if (ok) mail.user = loginUser;
        return say(ok ? '235 2.7.0 ok' : '535 5.7.8 bad credentials');
      }
      const verb = line.split(' ')[0]!.toUpperCase();
      mail.commands.push(verb === 'AUTH' ? line.split(' ').slice(0, 2).join(' ') : line);
      if (options.refuse && verb === options.refuse.command) return say(`${options.refuse.code} 5.1.1 <${line}> no`);
      switch (verb) {
        case 'EHLO': {
          const caps = ['fake.test greets you'];
          if (!secure && (options.starttls ?? !options.implicitTls)) caps.push('STARTTLS');
          if (options.auth) caps.push(`AUTH ${(options.auth.mechanisms ?? ['PLAIN', 'LOGIN']).join(' ')}`);
          caps.push('8BITMIME');
          caps.forEach((c, i) => say(`250${i === caps.length - 1 ? ' ' : '-'}${c}`));
          break;
        }
        case 'STARTTLS':
          say('220 2.0.0 ready');
          return 'upgrade';
        case 'AUTH': {
          const [, mech, initial] = line.split(' ');
          if (mech === 'PLAIN') {
            const [, user, pass] = Buffer.from(initial ?? '', 'base64').toString('utf8').split('\0');
            const ok = user === options.auth?.user && pass === options.auth?.pass;
            if (ok) mail.user = user!;
            say(ok ? '235 2.7.0 ok' : '535 5.7.8 bad credentials');
          } else {
            login = 'user';
            say('334 VXNlcm5hbWU6');
          }
          break;
        }
        case 'MAIL':
          mail.from = /<(.*)>/.exec(line)?.[1] ?? '';
          say('250 2.1.0 ok');
          break;
        case 'RCPT':
          mail.to = /<(.*)>/.exec(line)?.[1] ?? '';
          say('250 2.1.5 ok');
          break;
        case 'DATA':
          inData = true;
          say('354 go ahead');
          break;
        case 'QUIT':
          say('221 2.0.0 bye');
          socket.end();
          break;
        default:
          say('502 5.5.2 what?');
      }
      if (options.hangUpAfter === verb) socket.destroy();
    };

    const onData = (chunk: Buffer) => {
      buffer += chunk.toString('utf8');
      for (let end = buffer.indexOf('\r\n'); end >= 0; end = buffer.indexOf('\r\n')) {
        const line = buffer.slice(0, end);
        buffer = buffer.slice(end + 2);
        if (onLine(line) === 'upgrade') {
          socket.off('data', onData);
          const secureSocket = new tls.TLSSocket(socket, { isServer: true, key: TEST_KEY, cert: TEST_CERT });
          secureSocket.on('error', () => undefined);
          mail.tls = true;
          secure = true;
          socket = secureSocket;
          sockets.add(secureSocket);
          secureSocket.on('data', onData);
          return;
        }
      }
    };
    socket.on('data', onData);
    if (!options.silent) say('220 fake.test ESMTP');
  };

  const server = options.implicitTls
    ? tls.createServer({ key: TEST_KEY, cert: TEST_CERT }, (s) => serve(s, true))
    : net.createServer((s) => serve(s, false));
  server.on('tlsClientError', () => undefined);
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
  const port = (server.address() as net.AddressInfo).port;
  return {
    port,
    received,
    close: () =>
      new Promise<void>((resolve) => {
        for (const s of sockets) s.destroy();
        server.close(() => resolve());
      }),
  };
}
