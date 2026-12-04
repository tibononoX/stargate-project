import { afterEach, describe, expect, it } from 'vitest';
import { dotStuff, formatMessage, isLoopback, isSendableAddress, parseAddress, sendMail, SmtpError, type SmtpSettings } from '../src/mail/smtp.js';
import { fakeSmtp, TEST_CERT, type FakeSmtpOptions } from './fakeSmtp.js';

const mail = { to: 'teal.c@example.test', subject: 'Stargate: choose a new password', text: 'Hello Teal’c,\n.\nIndeed.\n' };
const from = { name: 'Stargate', address: 'no-reply@sgc.example.test' };

let servers: Awaited<ReturnType<typeof fakeSmtp>>[] = [];
afterEach(async () => {
  await Promise.all(servers.map((s) => s.close()));
  servers = [];
});

async function server(options: FakeSmtpOptions = {}) {
  const s = await fakeSmtp(options);
  servers.push(s);
  return s;
}

const settings = (port: number, more: Partial<SmtpSettings> = {}): SmtpSettings => ({
  host: 'localhost',
  port,
  secure: false,
  user: null,
  pass: null,
  from,
  ca: TEST_CERT,
  timeoutMs: 2000,
  ...more,
});

/** The text of a received message (its body is base64). */
function bodyOf(data: string): string {
  const [, body] = data.split('\r\n\r\n');
  return Buffer.from(body!.replace(/\r\n/g, ''), 'base64').toString('utf8');
}

describe('the SMTP client', () => {
  it('sends over STARTTLS with AUTH PLAIN: envelope, headers and text as given', async () => {
    const s = await server({ auth: { user: 'sgc', pass: 'kree' } });
    await sendMail(settings(s.port, { user: 'sgc', pass: 'kree' }), mail, new Date('2026-12-04T10:00:00Z'));
    const [got] = s.received;
    expect(got).toMatchObject({ from: from.address, to: mail.to, tls: true, user: 'sgc' });
    expect(got!.commands).toEqual(['EHLO sgc.example.test', 'STARTTLS', 'EHLO sgc.example.test', 'AUTH PLAIN', `MAIL FROM:<${from.address}>`, `RCPT TO:<${mail.to}>`, 'DATA', 'QUIT']);
    expect(got!.data).toContain('From: "Stargate" <no-reply@sgc.example.test>\r\n');
    expect(got!.data).toContain('To: teal.c@example.test\r\n');
    expect(got!.data).toContain('Subject: Stargate: choose a new password\r\n');
    expect(got!.data).toContain('Date: Fri, 04 Dec 2026 10:00:00 +0000\r\n');
    expect(got!.data).toMatch(/Message-ID: <[0-9a-f]{32}@sgc\.example\.test>\r\n/);
    expect(bodyOf(got!.data)).toBe('Hello Teal’c,\r\n.\r\nIndeed.\r\n');
  });

  it('sends over TLS from the first byte (port 465), and with AUTH LOGIN when PLAIN is not offered', async () => {
    const s = await server({ implicitTls: true, auth: { mechanisms: ['LOGIN'], user: 'sgc', pass: 'kree' } });
    await sendMail(settings(s.port, { secure: true, user: 'sgc', pass: 'kree' }), mail);
    expect(s.received[0]).toMatchObject({ tls: true, user: 'sgc', to: mail.to });
    expect(s.received[0]!.commands).not.toContain('STARTTLS');
  });

  it('checks the certificate: one it does not trust stops it before anything is sent', async () => {
    const s = await server();
    const { ca: _ca, ...untrusting } = settings(s.port);
    await expect(sendMail(untrusting, mail)).rejects.toThrow(/certificate refused/);
    const implicit = await server({ implicitTls: true });
    await expect(sendMail({ ...untrusting, port: implicit.port, secure: true }, mail)).rejects.toThrow(/certificate refused/);
    expect([...s.received, ...implicit.received]).toEqual([]);
  });

  it('says which step failed and the code, never what the server said (it may repeat the address)', async () => {
    const s = await server({ refuse: { command: 'RCPT', code: 550 } });
    const error = await sendMail(settings(s.port), mail).catch((e: unknown) => e);
    expect(error).toBeInstanceOf(SmtpError);
    expect(error).toMatchObject({ step: 'RCPT TO', code: 550, message: 'SMTP: RCPT TO refused (550)' });
    expect(String((error as Error).message)).not.toContain('teal');
    const auth = await server({ auth: { user: 'sgc', pass: 'kree' } });
    await expect(sendMail(settings(auth.port, { user: 'sgc', pass: 'wrong' }), mail)).rejects.toThrow('SMTP: AUTH refused (535)');
    expect(auth.received).toEqual([]);
  });

  it('gives up on a server that hangs up or stays silent', async () => {
    const rude = await server({ hangUpAfter: 'MAIL', starttls: false });
    await expect(sendMail(settings(rude.port), mail)).rejects.toThrow(/connection/);
    const silent = await server({ silent: true });
    await expect(sendMail(settings(silent.port, { timeoutMs: 150 }), mail)).rejects.toThrow('SMTP: timed out');
    await expect(sendMail(settings(1, { host: '127.0.0.1' }), mail)).rejects.toThrow(/can't connect/);
  });

  it('sends in clear only to this machine; no AUTH offered: no password sent', async () => {
    const s = await server({ starttls: false });
    await sendMail(settings(s.port), mail);
    expect(s.received[0]).toMatchObject({ tls: false, user: null });
    const noAuth = await server();
    await expect(sendMail(settings(noAuth.port, { user: 'sgc', pass: 'kree' }), mail)).rejects.toThrow(/no AUTH PLAIN or LOGIN/);
    expect(isLoopback('localhost')).toBe(true);
    expect(isLoopback('127.0.0.1')).toBe(true);
    expect(isLoopback('[::1]')).toBe(true);
    expect(isLoopback('smtp.example.test')).toBe(false);
    expect(isLoopback('127.0.0.1.example.test')).toBe(false);
  });

  it('refuses an address it would have to escape (or that could add a header or a recipient)', async () => {
    const s = await server();
    for (const to of ['a@b.test\r\nBcc: x@y.test', 'a@b.test>, x@y.test', 'nobody', 'été@b.test']) {
      expect(isSendableAddress(to), to).toBe(false);
      await expect(sendMail(settings(s.port), { ...mail, to })).rejects.toThrow(/not one SMTP can carry/);
    }
    expect(isSendableAddress("o'neill+sg1@sgc.example.test")).toBe(true);
    expect(s.received).toEqual([]);
  });
});

describe('the message', () => {
  it('doubles a dot that starts a line, so only the last "." ends it', () => {
    expect(dotStuff('.a\r\nb\r\n.\r\n..c')).toBe('..a\r\nb\r\n..\r\n...c');
  });

  it('encodes a subject or a sender name that is not ASCII, and refuses a subject of two lines', () => {
    const message = formatMessage({ name: 'Porte des étoiles', address: 'no-reply@sgc.example.test' }, { ...mail, subject: 'Mot de passe oublié' }, new Date(0), 'id');
    expect(message).toContain(`From: =?UTF-8?B?${Buffer.from('Porte des étoiles').toString('base64')}?= <no-reply@sgc.example.test>`);
    expect(message).toContain(`Subject: =?UTF-8?B?${Buffer.from('Mot de passe oublié').toString('base64')}?=`);
    expect(message.split('\r\n').every((line) => line.length <= 998)).toBe(true);
    expect(() => formatMessage(from, { ...mail, subject: 'a\r\nBcc: x@y.test' }, new Date(0))).toThrow();
  });

  it('reads MAIL_FROM as "Name <address>" or an address', () => {
    expect(parseAddress('Stargate <no-reply@tibuntu.example>')).toEqual({ name: 'Stargate', address: 'no-reply@tibuntu.example' });
    expect(parseAddress('"Stargate SG-1" <no-reply@tibuntu.example>')).toEqual({ name: 'Stargate SG-1', address: 'no-reply@tibuntu.example' });
    expect(parseAddress('no-reply@tibuntu.example')).toEqual({ name: null, address: 'no-reply@tibuntu.example' });
    expect(parseAddress('Stargate')).toBeNull();
    expect(parseAddress('Star"gate <a@b.test>')).toBeNull();
  });
});
