import request from 'supertest';
import { describe, expect, it, vi } from 'vitest';
import { hashToken } from '../src/auth/sessions.js';
import { loadConfig } from '../src/config.js';
import { testApp } from './helpers.js';

const PASSWORD = 'correct horse battery';
const NEW_PASSWORD = 'staple battery horse';

const signup = {
  username: 'Hammond',
  email: 'hammond@example.test',
  password: PASSWORD,
  planet: {
    name: 'Chulak',
    seed: 4242,
    colors: { front: 'rgb(201, 168, 92)', mid: 'rgb(20, 60, 20)', sky: '#87ceeb' },
    address: 'MNOPQR',
    poo: 19,
    dialMode: 'dhd',
  },
};

const sessionCookie = (res: request.Response) =>
  ([] as string[]).concat(res.headers['set-cookie'] ?? []).find((c) => c.startsWith('sg_session='))?.split(';')[0];

async function withAccount(options: Parameters<typeof testApp>[0] = {}) {
  const t = testApp(options);
  const res = await request(t.app).post('/api/auth/signup').send(signup);
  return { ...t, userId: res.body.user.id as number, cookie: sessionCookie(res)! };
}

/** Asks for a link; the token from the email it got. */
async function forgot(app: Parameters<typeof request>[0], mails: { text: string }[], email = 'hammond@example.test') {
  const res = await request(app).post('/api/auth/forgot').send({ email });
  expect(res.status).toBe(202);
  const link = /http:\/\/localhost:5180\/reset#([A-Za-z0-9_-]+)/.exec(mails.at(-1)?.text ?? '');
  return link?.[1];
}

const me = async (app: Parameters<typeof request>[0], cookie: string) => (await request(app).get('/api/me').set('Cookie', cookie)).body.user;

describe('password recovery: the link', () => {
  it("emails the account's address a link; an unknown address gets the same answer and no email", async () => {
    const { app, db, mails } = await withAccount();
    const known = await request(app).post('/api/auth/forgot').send({ email: ' HAMMOND@example.test ' });
    expect(known.status).toBe(202);
    expect(mails).toHaveLength(1);
    expect(mails[0]).toMatchObject({ to: 'hammond@example.test', subject: 'Stargate: choose a new password' });
    expect(mails[0]!.text).toContain('Hello Hammond,');
    expect(mails[0]!.text).toMatch(/within the hour/);
    const unknown = await request(app).post('/api/auth/forgot').send({ email: 'nobody@example.test' });
    expect(unknown.status).toBe(202);
    expect(unknown.body).toEqual(known.body);
    expect(mails).toHaveLength(1);
    // Only the token's hash is kept: a copy of the database can't use the link.
    const token = /reset#([A-Za-z0-9_-]+)/.exec(mails[0]!.text)![1]!;
    expect(token).toHaveLength(43);
    expect(db.prepare('SELECT token_hash FROM password_resets').all()).toEqual([{ token_hash: hashToken(token) }]);
  });

  it("starts with the site's address (PUBLIC_URL), whatever Host the request names", async () => {
    const { app, mails } = await withAccount({ config: { recovery: { publicUrl: 'https://stargate.example.test', smtp: null } } });
    await request(app).post('/api/auth/forgot').set('Host', 'evil.test').send({ email: 'hammond@example.test' });
    expect(mails[0]!.text).toMatch(/^https:\/\/stargate\.example\.test\/reset#[A-Za-z0-9_-]{43}$/m);
    expect(mails[0]!.text).not.toContain('evil.test');
  });

  it('sends one account at most 3 links an hour, whoever asks; the answer never changes', async () => {
    const { app, mails, clock } = await withAccount();
    for (let i = 0; i < 5; i++) await forgot(app, mails);
    expect(mails).toHaveLength(3);
    clock.now = new Date(clock.now.getTime() + 61 * 60_000);
    await forgot(app, mails);
    expect(mails).toHaveLength(4);
  });

  it("sends nothing to a login that isn't an address SMTP can carry (two old accounts)", async () => {
    const { app, repos, mails } = testApp();
    repos.users.create({ username: 'Odd', email: 'odd-login', passwordHash: 'x', createdAt: '2022-01-01T00:00:00.000Z', currentPlanetId: 1 });
    expect((await request(app).post('/api/auth/forgot').send({ email: 'odd-login' })).status).toBe(202);
    expect(mails).toEqual([]);
  });

  it("logs a mail that didn't leave without its address; the answer stays the same", async () => {
    const logged = vi.spyOn(console, 'error').mockImplementation(() => {});
    const { app } = await withAccount({ mailFails: true });
    const res = await request(app).post('/api/auth/forgot').send({ email: 'hammond@example.test' });
    expect(res.status).toBe(202);
    await new Promise((resolve) => setImmediate(resolve));
    expect(logged).toHaveBeenCalledWith('[mail] a recovery email was not sent:', 'SMTP: RCPT TO refused (550)');
    expect(JSON.stringify(logged.mock.calls)).not.toContain('hammond');
    logged.mockRestore();
  });

  it('without a mail server, says so (the login page hides its link) and sends nothing', async () => {
    expect((await request(testApp().app).get('/api/auth/recovery')).body).toEqual({ available: true });
    const { app, mails } = testApp({ config: { recovery: null } });
    expect((await request(app).get('/api/auth/recovery')).body).toEqual({ available: false });
    const res = await request(app).post('/api/auth/forgot').send({ email: 'hammond@example.test' });
    expect(res.status).toBe(503);
    expect(res.body.error.code).toBe('unavailable');
    expect(mails).toEqual([]);
  });

  it('limits the requests per IP', async () => {
    const { app } = testApp({ limits: { recovery: 2 } });
    for (let i = 0; i < 2; i++) expect((await request(app).post('/api/auth/forgot').send({ email: 'a@example.test' })).status).toBe(202);
    const limited = await request(app).post('/api/auth/forgot').send({ email: 'a@example.test' });
    expect(limited.status).toBe(429);
    expect(limited.body.error.code).toBe('rate_limited');
  });
});

describe('password recovery: the new password', () => {
  it('works once: the old password, every session and the other links end; this browser is logged in', async () => {
    const { app, mails, cookie, userId, signedOut } = await withAccount();
    const other = sessionCookie(await request(app).post('/api/auth/login').send({ email: 'hammond@example.test', password: PASSWORD }))!;
    const token = (await forgot(app, mails))!;
    const spare = (await forgot(app, mails))!;
    const res = await request(app).post('/api/auth/reset').send({ token, password: NEW_PASSWORD });
    expect(res.status).toBe(200);
    expect(res.body.user).toMatchObject({ id: userId, username: 'Hammond', email: 'hammond@example.test' });
    const fresh = sessionCookie(res)!;
    expect(await me(app, fresh)).toMatchObject({ id: userId });
    expect(await me(app, cookie)).toBeNull();
    expect(await me(app, other)).toBeNull();
    expect(signedOut).toEqual([userId]);
    expect((await request(app).post('/api/auth/login').send({ email: 'hammond@example.test', password: PASSWORD })).status).toBe(401);
    expect((await request(app).post('/api/auth/login').send({ email: 'hammond@example.test', password: NEW_PASSWORD })).status).toBe(200);
    for (const used of [token, spare]) {
      const again = await request(app).post('/api/auth/reset').send({ token: used, password: 'another password' });
      expect(again.status).toBe(400);
      expect(again.body.error.code).toBe('invalid_token');
    }
  });

  it('works for an hour', async () => {
    const { app, mails, clock } = await withAccount();
    const token = (await forgot(app, mails))!;
    clock.now = new Date(clock.now.getTime() + 60 * 60_000);
    const late = await request(app).post('/api/auth/reset').send({ token, password: NEW_PASSWORD });
    expect(late.status).toBe(400);
    expect(late.body.error.code).toBe('invalid_token');
    expect(sessionCookie(late)).toBeUndefined();
  });

  it('is checked like a signup password, before the link is used up', async () => {
    const { app, mails } = await withAccount();
    const token = (await forgot(app, mails))!;
    const short = await request(app).post('/api/auth/reset').send({ token, password: 'short' });
    expect(short.status).toBe(400);
    expect(short.body.error.fields).toHaveProperty('password');
    expect((await request(app).post('/api/auth/reset').send({ token, password: NEW_PASSWORD })).status).toBe(200);
    expect((await request(app).post('/api/auth/reset').send({ token: 'not a token!', password: NEW_PASSWORD })).body.error.fields).toHaveProperty('token');
    expect((await request(app).post('/api/auth/reset').send({ token: 'x'.repeat(43), password: NEW_PASSWORD })).body.error.code).toBe('invalid_token');
  });

  it('limits failed attempts per IP', async () => {
    const { app } = testApp({ limits: { login: 2 } });
    const wrong = { token: 'x'.repeat(43), password: NEW_PASSWORD };
    for (let i = 0; i < 2; i++) expect((await request(app).post('/api/auth/reset').send(wrong)).status).toBe(400);
    expect((await request(app).post('/api/auth/reset').send(wrong)).status).toBe(429);
  });
});

describe('password recovery: settings', () => {
  const smtp = {
    SMTP_HOST: 'smtp.example.test',
    PUBLIC_URL: 'https://stargate.example.test/',
    MAIL_FROM: 'Stargate <no-reply@example.test>',
    SMTP_USER: 'sender',
    SMTP_PASS: 'secret',
  };

  it('sends by SMTP with TLS (587 STARTTLS, or 465), to links on the public address', () => {
    expect(loadConfig(smtp).recovery).toEqual({
      publicUrl: 'https://stargate.example.test',
      smtp: { host: 'smtp.example.test', port: 587, secure: false, user: 'sender', pass: 'secret', from: { name: 'Stargate', address: 'no-reply@example.test' } },
    });
    expect(loadConfig({ ...smtp, SMTP_SECURE: '1' }).recovery?.smtp).toMatchObject({ port: 465, secure: true });
    expect(loadConfig({ ...smtp, SMTP_PORT: '465' }).recovery?.smtp).toMatchObject({ port: 465, secure: true });
    expect(loadConfig({ ...smtp, SMTP_PORT: '2525', SMTP_USER: '', SMTP_PASS: '' }).recovery?.smtp).toMatchObject({ port: 2525, secure: false, user: null, pass: null });
  });

  it('prints the emails on the console in development, has no recovery in production without SMTP_HOST', () => {
    expect(loadConfig({}).recovery).toEqual({ publicUrl: 'http://localhost:5180', smtp: null });
    expect(loadConfig({ PUBLIC_URL: 'http://localhost:8000' }).recovery).toEqual({ publicUrl: 'http://localhost:8000', smtp: null });
    expect(loadConfig({ NODE_ENV: 'production' }).recovery).toBeNull();
  });

  it('stops the server on half-set mail settings', () => {
    expect(() => loadConfig({ ...smtp, PUBLIC_URL: '' })).toThrow(/PUBLIC_URL/);
    expect(() => loadConfig({ ...smtp, PUBLIC_URL: 'https://stargate.example.test/reset' })).toThrow(/PUBLIC_URL/);
    expect(() => loadConfig({ ...smtp, PUBLIC_URL: 'stargate.example.test' })).toThrow(/PUBLIC_URL/);
    expect(() => loadConfig({ ...smtp, MAIL_FROM: '' })).toThrow(/MAIL_FROM/);
    expect(() => loadConfig({ ...smtp, SMTP_PASS: '' })).toThrow(/SMTP_PASS/);
    expect(() => loadConfig({ ...smtp, SMTP_PORT: '99999' })).toThrow(/SMTP_PORT/);
  });
});
