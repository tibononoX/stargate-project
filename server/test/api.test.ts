import argon2 from 'argon2';
import request from 'supertest';
import { describe, expect, it, vi } from 'vitest';
import { biomeColors, environmentSchema, resolveEnvironment, type Environment } from '@stargate/shared';
import { hashToken } from '../src/auth/sessions.js';
import { testApp } from './helpers.js';

const PASSWORD = 'correct horse battery';
/** "legacy-test-password" hashed with the old app's settings (m=4096, t=3, p=1). */
const LEGACY_HASH = '$argon2id$v=19$m=4096,t=3,p=1$qPgz8WW/uJmACNf5R/n+HQ$Rub97ZSLD5ebkupjRs/0yoUbtaStHAQqFAT6auuDqqA';

const signup = (over: Record<string, unknown> = {}, planet: Record<string, unknown> = {}) => ({
  username: 'Hammond',
  email: 'hammond@example.test',
  password: PASSWORD,
  planet: {
    name: 'Chulak',
    seed: 4242,
    colors: {
      front: 'linear-gradient(0deg, rgb(201, 168, 92) 0%, rgba(255, 209, 136, 1) 40%)',
      mid: 'rgba(20, 60, 20, 1)',
      sky: '#87ceeb',
    },
    address: 'MNOPQR',
    poo: 19, // S
    dialMode: 'dhd',
    ...planet,
  },
  ...over,
});

const sessionCookie = (res: request.Response) =>
  ([] as string[]).concat(res.headers['set-cookie'] ?? []).find((c) => c.startsWith('sg_session='));

describe('glyphs and planets', () => {
  it('lists the glyph catalog', async () => {
    const res = await request(testApp().app).get('/api/glyphs');
    expect(res.status).toBe(200);
    expect(res.body.glyphs).toHaveLength(40);
    expect(res.body.glyphs[0]).toEqual({ id: 1, letter: 'A', label: 'Earth', ringSlot: 0, exclusive: true });
  });

  it('lists the planets without owners', async () => {
    const res = await request(testApp().app).get('/api/planets');
    expect(res.status).toBe(200);
    expect(res.body.planets.map((p: { name: string }) => p.name)).toEqual(['Earth', 'Abydos', 'Tollan']);
    expect(res.body.planets[0]).toMatchObject({ id: 1, address: 'bZEjKc', poo: 1, dialMode: 'earth', hasIris: true, alarm: true });
    expect(Object.keys(res.body.planets[0])).not.toContain('ownerId');
    expect(res.headers['cache-control']).toBe('no-store');
  });

  it('gets one planet, or a 404', async () => {
    const { app } = testApp();
    expect((await request(app).get('/api/planets/2')).body.planet.name).toBe('Abydos');
    expect((await request(app).get('/api/planets/99')).status).toBe(404);
    expect((await request(app).get('/api/planets/abc')).status).toBe(404);
  });
});

describe('signup', () => {
  it('creates the user and the planet in one request, logs in, and starts on Earth', async () => {
    const { app, repos } = testApp();
    const agent = request.agent(app);
    const res = await agent.post('/api/auth/signup').send(signup());
    expect(res.status).toBe(201);
    expect(res.body.user).toMatchObject({ username: 'Hammond', role: 'user', currentPlanetId: 1 });
    expect(res.body.user.planetId).toBeGreaterThan(3);
    expect(JSON.stringify(res.body)).not.toContain('argon2');

    const cookie = sessionCookie(res)!;
    expect(cookie).toMatch(/HttpOnly/);
    expect(cookie).toMatch(/SameSite=Strict/);
    expect(cookie).toMatch(/Path=\//);
    expect(cookie).not.toMatch(/Secure/); // development: plain http

    const planet = repos.planets.findById(res.body.user.planetId)!;
    expect(planet).toMatchObject({ name: 'Chulak', gateAddress: 'MNOPQR', ownerId: res.body.user.id, hasIris: false });
    expect(repos.users.findById(res.body.user.id)!.passwordHash).toMatch(/^\$argon2id\$v=19\$m=19456,t=2,p=1\$/);

    const me = await agent.get('/api/me');
    expect(me.body.user).toEqual(res.body.user);
  });

  it('trims names and keeps the email as typed', async () => {
    const res = await request(testApp().app)
      .post('/api/auth/signup')
      .send(signup({ username: '  Teal\'c ', email: ' TEALC@Example.test ' }, { name: ' Dakara ' }));
    expect(res.status).toBe(201);
    expect(res.body.user).toMatchObject({ username: "Teal'c", email: 'TEALC@Example.test' });
  });

  it('says which fields are wrong', async () => {
    const res = await request(testApp().app)
      .post('/api/auth/signup')
      .send(
        signup(
          { username: 'Guest1234', email: 'nope', password: 'short' },
          { name: '', colors: { front: 'url(https://example.test/x.png)', mid: 'red', sky: 'red' }, dialMode: 'warp' },
        ),
      );
    expect(res.status).toBe(400);
    expect(res.body.error.code).toBe('invalid');
    expect(Object.keys(res.body.error.fields).sort()).toEqual([
      'email',
      'password',
      'planet.colors.front',
      'planet.dialMode',
      'planet.name',
      'username',
    ]);
  });

  it('applies the address rules', async () => {
    const { app } = testApp();
    const field = async (planet: Record<string, unknown>) =>
      (await request(app).post('/api/auth/signup').send(signup({}, planet))).body.error?.fields;
    expect(await field({ address: 'MNOPQS' })).toEqual({ 'planet.address': "The point of origin can't be in the address" });
    expect(await field({ address: 'MNOPQA' })).toEqual({ 'planet.address': "Earth's and Abydos's glyphs can't be used" });
    expect(await field({ address: 'MNOPQM' })).toEqual({ 'planet.address': 'Each glyph can only be used once' });
    expect(await field({ poo: 1 })).toEqual({ 'planet.poo': "Earth's and Abydos's points of origin can't be used" });
    expect(await field({ address: 'MNOPQ' })).toEqual({ 'planet.address': '6 glyphs' });
  });

  it('refuses unknown fields', async () => {
    const res = await request(testApp().app).post('/api/auth/signup').send(signup({ role: 'admin' }));
    expect(res.status).toBe(400);
    expect(res.body.error.fields).toHaveProperty('_');
  });

  it('refuses a taken email (any case), planet name (any case) or address, all at once', async () => {
    const { app } = testApp();
    await request(app).post('/api/auth/signup').send(signup());
    const res = await request(app)
      .post('/api/auth/signup')
      .send(signup({ username: 'Other', email: 'HAMMOND@example.test' }, { name: 'CHULAK' }));
    expect(res.status).toBe(409);
    expect(res.body.error).toMatchObject({
      code: 'taken',
      fields: {
        email: 'An account already uses this email',
        'planet.name': 'A planet already has this name',
        'planet.address': 'A planet already has this address',
        'planet.seed': 'Another planet has this seed: roll another',
      },
    });
    // Addresses are case-sensitive: "mnopqr" is a different address. Seeds are unique.
    const ok = await request(app)
      .post('/api/auth/signup')
      .send(signup({ email: 'other@example.test' }, { name: 'Other', address: 'mNOPQR', seed: 4243 }));
    expect(ok.status).toBe(201);
  });
});

describe('login and logout', () => {
  async function withAccount() {
    const t = testApp();
    await request(t.app).post('/api/auth/signup').send(signup());
    return t;
  }

  it('logs in with the email in any case and replaces the old session', async () => {
    const { app, db } = await withAccount();
    const agent = request.agent(app);
    const first = await agent.post('/api/auth/login').send({ email: 'HAMMOND@example.test', password: PASSWORD });
    expect(first.status).toBe(200);
    expect(first.body.user.username).toBe('Hammond');
    const firstToken = sessionCookie(first)!.split(';')[0]!.split('=')[1]!;
    const cookies = ([] as string[]).concat(first.headers['set-cookie'] ?? []);
    expect(cookies.filter((c) => c.startsWith('sg_session='))).toHaveLength(1);
    await agent.post('/api/auth/login').send({ email: 'hammond@example.test', password: PASSWORD });
    const rows = db.prepare('SELECT token_hash FROM sessions').all() as { token_hash: string }[];
    expect(rows.map((r) => r.token_hash)).not.toContain(hashToken(firstToken));
  });

  it('gives the same answer for a wrong password and an unknown email', async () => {
    const { app } = await withAccount();
    const wrong = await request(app).post('/api/auth/login').send({ email: 'hammond@example.test', password: 'wrong password' });
    const unknown = await request(app).post('/api/auth/login').send({ email: 'nobody@example.test', password: 'wrong password' });
    expect(wrong.status).toBe(401);
    expect(unknown.status).toBe(401);
    expect(wrong.body).toEqual(unknown.body);
    expect(sessionCookie(wrong)).toBeUndefined();
  });

  it('accepts an old account and upgrades its hash', async () => {
    const { app, repos } = testApp();
    const user = repos.users.create({
      username: 'Old timer',
      email: 'old@example.test',
      passwordHash: LEGACY_HASH,
      createdAt: '2022-11-09T10:12:33.000Z',
      currentPlanetId: 2,
    });
    const res = await request(app).post('/api/auth/login').send({ email: 'old@example.test', password: 'legacy-test-password' });
    expect(res.status).toBe(200);
    expect(res.body.user).toMatchObject({ currentPlanetId: 2, planetId: null });
    const upgraded = repos.users.findById(user.id)!.passwordHash;
    expect(upgraded).toMatch(/m=19456,t=2,p=1/);
    expect(await argon2.verify(upgraded, 'legacy-test-password')).toBe(true);
  });

  it('logs out: the session is deleted, so the old cookie stops working', async () => {
    const { app } = await withAccount();
    const login = await request(app).post('/api/auth/login').send({ email: 'hammond@example.test', password: PASSWORD });
    const cookie = sessionCookie(login)!.split(';')[0]!;
    expect((await request(app).get('/api/me').set('Cookie', cookie)).body.user).not.toBeNull();
    const out = await request(app).post('/api/auth/logout').set('Cookie', cookie);
    expect(out.status).toBe(204);
    expect(sessionCookie(out)).toMatch(/Expires=Thu, 01 Jan 1970/);
    expect((await request(app).get('/api/me').set('Cookie', cookie)).body.user).toBeNull();
  });

  it('treats a guest, a junk cookie and an expired session alike: { user: null }', async () => {
    const { app, clock } = await withAccount();
    expect((await request(app).get('/api/me')).body).toEqual({ user: null });
    expect((await request(app).get('/api/me').set('Cookie', 'sg_session=junk%')).body).toEqual({ user: null });
    const login = await request(app).post('/api/auth/login').send({ email: 'hammond@example.test', password: PASSWORD });
    const cookie = sessionCookie(login)!.split(';')[0]!;
    clock.now = new Date(clock.now.getTime() + 31 * 86_400_000);
    expect((await request(app).get('/api/me').set('Cookie', cookie)).body).toEqual({ user: null });
  });
});

describe('a planet for an account without one', () => {
  it('is created once, for the logged-in player only', async () => {
    const { app, repos } = testApp();
    repos.users.create({
      username: 'Old timer',
      email: 'old@example.test',
      passwordHash: LEGACY_HASH,
      createdAt: '2022-11-09T10:12:33.000Z',
      currentPlanetId: 1,
    });
    const planet = signup().planet;
    expect((await request(app).post('/api/me/planet').send(planet)).status).toBe(401);

    const agent = request.agent(app);
    await agent.post('/api/auth/login').send({ email: 'old@example.test', password: 'legacy-test-password' });
    const res = await agent.post('/api/me/planet').send(planet);
    expect(res.status).toBe(201);
    expect(res.body.planet).toMatchObject({ name: 'Chulak', address: 'MNOPQR' });
    expect(res.body.user.planetId).toBe(res.body.planet.id);
    const again = await agent.post('/api/me/planet').send({ ...planet, name: 'Another', address: 'STUVWX', poo: 2 });
    expect(again.status).toBe(409);
    expect(again.body.error.code).toBe('has_planet');
  });
});

describe('planet environments and the planet editor', () => {
  const EARTHLIKE = {
    biome: 'forest',
    detail: 0.8,
    sky: 'atmosphere',
    atmosphere: { pressure: 1, gases: { n2: 0.78, o2: 0.21, ar: 0.01, co2: 0.0004, ch4: 0, h2o: 0.01, so2: 0 }, dust: 0.03, haze: 0, clouds: 0.4 },
    star: { temperature: 5800, insolation: 1 },
    day: { minutes: 20, offset: 0.25, latitude: 40 },
    moons: 2,
  };
  /** What the server keeps of an environment sent: the choices; the air, star, day and moons from the seed. */
  const seeded = (env: unknown, seed: number) => resolveEnvironment(environmentSchema.parse(env), seed);
  /** A planet editor's save; its seed is the signed-up planet's (seeds can't change but by the super admin). */
  const look = (over: Record<string, unknown> = {}) => ({
    seed: 4242,
    colors: { front: 'rgb(40, 90, 40)', mid: 'rgb(60, 110, 60)', sky: '#87ceeb' },
    environment: EARTHLIKE,
    ...over,
  });

  it("gives planets without one an environment from their seed and colours, then the biome's colours", async () => {
    const res = await request(testApp().app).get('/api/planets');
    const abydos = res.body.planets.find((p: { name: string }) => p.name === 'Abydos');
    expect(abydos.environmentChosen).toBe(false);
    expect(abydos.environment).toMatchObject({ biome: 'desert', sky: 'atmosphere' });
    expect(abydos.colors).toEqual({ ...biomeColors(abydos.environment, 12487), sky: 'linear-gradient(0deg, rgba(211,242,255,1) 0%, rgba(136,199,255,1) 100%)' });
    // The same answer every time: the day stays where it was.
    expect((await request(testApp().app).get('/api/planets/2')).body.planet.environment).toEqual(abydos.environment);
  });

  it('stores the environment chosen at signup', async () => {
    const { app } = testApp();
    const res = await request(app).post('/api/auth/signup').send(signup({}, { environment: EARTHLIKE }));
    expect(res.status).toBe(201);
    const planet = (await request(app).get(`/api/planets/${res.body.user.planetId}`)).body.planet;
    expect(planet).toMatchObject({ environment: seeded(EARTHLIKE, 4242), environmentChosen: true });
    expect(planet.colors.front).toBe(biomeColors(seeded(EARTHLIKE, 4242), 4242).front);
  });

  it("lets the owner change the colours and environment, not the seed, name or address", async () => {
    const { app, changes } = testApp();
    const agent = request.agent(app);
    const id = (await agent.post('/api/auth/signup').send(signup())).body.user.planetId;
    const before = changes.count;
    const res = await agent.put(`/api/planets/${id}`).send(look());
    expect(res.status).toBe(200);
    expect(res.body.planet).toMatchObject({ id, name: 'Chulak', address: 'MNOPQR', seed: 4242, environment: seeded(EARTHLIKE, 4242), environmentChosen: true });
    // The choices are kept (biome, detail); the air, star and day come from the seed, whatever is sent.
    expect(res.body.planet.environment).toMatchObject({ biome: 'forest', detail: 0.8 });
    expect(res.body.planet.environment.star).not.toEqual(EARTHLIKE.star);
    // The hills and ground follow the biome, whatever colours are sent; the sky colour is kept.
    expect(res.body.planet.colors).toEqual({ ...biomeColors(seeded(EARTHLIKE, 4242), 4242), sky: '#87ceeb' });
    expect(res.body.planet.colors.front).not.toBe('rgb(40, 90, 40)');
    expect(changes.count).toBe(before + 1);
    // A planet's seed is its own for good (access.ts).
    const reseeded = await agent.put(`/api/planets/${id}`).send(look({ seed: 77 }));
    expect(reseeded.status).toBe(403);
    expect(reseeded.body.error.fields).toHaveProperty('seed');
    // Renaming is for admins (access.ts).
    const renamed = await agent.put(`/api/planets/${id}`).send(look({ name: 'Renamed' }));
    expect(renamed.status).toBe(403);
    expect(renamed.body.error.fields).toHaveProperty('name');
  });

  it('refuses strangers, other players and bad values', async () => {
    const { app } = testApp();
    expect((await request(app).put('/api/planets/2').send(look())).status).toBe(401);
    const agent = request.agent(app);
    await agent.post('/api/auth/signup').send(signup());
    expect((await agent.put('/api/planets/2').send(look())).body.error.code).toBe('not_yours');
    expect((await agent.put('/api/planets/99').send(look())).status).toBe(404);
    const bad = async (environment: unknown) => (await agent.put('/api/planets/4').send(look({ environment }))).status;
    expect(await bad({ ...EARTHLIKE, biome: 'lava-lamp' })).toBe(400);
    expect(await bad({ ...EARTHLIKE, atmosphere: { ...EARTHLIKE.atmosphere, pressure: 1000 } })).toBe(400);
    expect(await bad({ ...EARTHLIKE, day: { ...EARTHLIKE.day, minutes: 0 } })).toBe(400);
    expect(await bad({ ...EARTHLIKE, extra: true })).toBe(400);
    expect(await bad({ ...EARTHLIKE, rock: 'marble' })).toBe(400);
    expect((await agent.put('/api/planets/4').send(look({ colors: { front: 'url(x)', mid: 'red', sky: 'red' } }))).status).toBe(400);
  });

  it('saves a new biome and a chosen bedrock, and keeps planets saved as ocean as beaches', async () => {
    const { app, repos } = testApp();
    const agent = request.agent(app);
    const id = (await agent.post('/api/auth/signup').send(signup())).body.user.planetId;
    const res = await agent.put(`/api/planets/${id}`).send(look({ environment: { ...EARTHLIKE, biome: 'taiga', rock: 'slate' } }));
    expect(res.status).toBe(200);
    expect(res.body.planet.environment).toMatchObject({ biome: 'taiga', rock: 'slate' });
    expect(res.body.planet.colors.front).toBe(biomeColors(seeded({ ...EARTHLIKE, biome: 'taiga', rock: 'slate' }, 4242), 4242).front);
    expect((await agent.put(`/api/planets/${id}`).send(look({ environment: { ...EARTHLIKE, biome: 'ocean' } }))).body.planet.environment.biome).toBe('beach');
    expect(repos.planets.findById(id)?.environment?.biome).toBe('beach');
  });

  it('lets the super admin edit any planet', async () => {
    const { app, repos } = testApp({ config: { superAdmin: 500 } });
    const agent = request.agent(app);
    const user = (await agent.post('/api/auth/signup').send(signup())).body.user;
    repos.users.create({ id: 500, username: 'Admin', email: 'admin@example.test', passwordHash: await argon2.hash(PASSWORD), createdAt: '2026-01-01T00:00:00.000Z', currentPlanetId: 1, role: 'admin' });
    const admin = request.agent(app);
    await admin.post('/api/auth/login').send({ email: 'admin@example.test', password: PASSWORD });
    // He alone moves a seed, to one no other planet has.
    expect((await admin.put('/api/planets/2').send(look())).status).toBe(409);
    expect((await admin.put('/api/planets/2').send(look({ seed: 77 }))).status).toBe(200);
    expect((await admin.put(`/api/planets/${user.planetId}`).send(look())).status).toBe(200);
    // Saved without a mount: the gate gets a platform.
    expect(repos.planets.findById(2)?.environment).toEqual(seeded({ ...EARTHLIKE, mount: 'ramp' }, 77));
    expect((await admin.put('/api/planets/2').send(look({ seed: 77, environment: { ...EARTHLIKE, mount: 'buried' } }))).body.planet.environment.mount).toBe('buried');
    expect((await admin.put('/api/planets/2').send(look({ seed: 77, environment: { ...EARTHLIKE, mount: 'floating' } }))).status).toBe(400);
  });
});

describe('protections', () => {
  it('refuses writes from another site', async () => {
    const { app } = testApp();
    const evil = await request(app)
      .post('/api/auth/login')
      .set('Host', 'stargate.test')
      .set('Origin', 'https://evil.test')
      .send({ email: 'a@example.test', password: 'x' });
    expect(evil.status).toBe(403);
    expect(evil.body.error.code).toBe('bad_origin');
    const same = await request(app)
      .post('/api/auth/login')
      .set('Host', 'stargate.test')
      .set('Origin', 'http://stargate.test')
      .send({ email: 'a@example.test', password: 'x' });
    expect(same.status).toBe(401);
  });

  it('limits failed logins, but not successful ones', async () => {
    const { app } = testApp({ limits: { login: 2 } });
    await request(app).post('/api/auth/signup').send(signup());
    for (let i = 0; i < 3; i++) {
      expect((await request(app).post('/api/auth/login').send({ email: 'hammond@example.test', password: PASSWORD })).status).toBe(200);
    }
    const bad = { email: 'hammond@example.test', password: 'wrong password' };
    expect((await request(app).post('/api/auth/login').send(bad)).status).toBe(401);
    expect((await request(app).post('/api/auth/login').send(bad)).status).toBe(401);
    const limited = await request(app).post('/api/auth/login').send(bad);
    expect(limited.status).toBe(429);
    expect(limited.body.error.code).toBe('rate_limited');
  });

  it('limits signups', async () => {
    const { app } = testApp({ limits: { signup: 1 } });
    expect((await request(app).post('/api/auth/signup').send(signup())).status).toBe(201);
    const second = await request(app).post('/api/auth/signup').send(signup({ email: 'b@example.test' }, { name: 'B', address: 'STUVWX', poo: 2 }));
    expect(second.status).toBe(429);
  });

  it('marks the cookie Secure in production', async () => {
    const { app } = testApp({ config: { cookieSecure: true } });
    expect(sessionCookie(await request(app).post('/api/auth/signup').send(signup()))).toMatch(/; Secure/);
  });

  it("doesn't leak database errors", async () => {
    const quiet = vi.spyOn(console, 'error').mockImplementation(() => {});
    const { app } = testApp({ config: { startPlanetId: 999 } }); // a start planet that doesn't exist
    const res = await request(app).post('/api/auth/signup').send(signup());
    quiet.mockRestore();
    expect(res.status).toBe(500);
    expect(res.body).toEqual({ error: { code: 'server_error', message: 'Something went wrong' } });
  });

  it('refuses bodies over 16 kB', async () => {
    const res = await request(testApp().app).post('/api/auth/login').send({ email: 'x'.repeat(20_000), password: 'x' });
    expect(res.status).toBe(413);
    expect(res.body.error.code).toBe('too_large');
  });
});
