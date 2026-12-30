// Who may do what (access.ts): players, admins (role 'admin', given by the super admin in the game) and the super
// admin (SUPER_ADMIN).
import { once } from 'node:events';
import fs from 'node:fs';
import http from 'node:http';
import type { AddressInfo } from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { brotliCompressSync } from 'node:zlib';
import argon2 from 'argon2';
import request from 'supertest';
import { afterAll, describe, expect, it } from 'vitest';
import { EARTH_ENVIRONMENT, environmentSchema, resolveEnvironment, seededAddress, seededPlanet } from '@stargate/shared';
import { editorRights, isAdmin, mayWorkIris } from '../src/access.js';
import { HASH_OPTIONS } from '../src/auth/passwords.js';
import { loadConfig } from '../src/config.js';
import type { Config } from '../src/config.js';
import type { Role } from '../src/db/repositories.js';
import { fakeWebBuild, testApp } from './helpers.js';
import { HTML, line, made, ours, signed } from './releaseMade.js';

const PASSWORD = 'correct horse battery';
/** Its hash, made once for the file at the server's own settings (each login only checks it: argon2's defaults made every login hash it again). */
const HASH = argon2.hash(PASSWORD, HASH_OPTIONS);
const SUPER = 500;
const EARTHLIKE = {
  biome: 'forest',
  detail: 0.8,
  sky: 'atmosphere',
  atmosphere: { pressure: 1, gases: { n2: 0.78, o2: 0.21, ar: 0.01, co2: 0.0004, ch4: 0, h2o: 0.01, so2: 0 }, dust: 0.03, haze: 0, clouds: 0.4 },
  star: { temperature: 5800, insolation: 1 },
  day: { minutes: 20, offset: 0.25, latitude: 40 },
  moons: 2,
  mount: 'ramp',
} as const;
const HAND_MADE = { ...EARTHLIKE, world: 'chosen', moons: 3, star: { temperature: 9100, insolation: 1.4 }, giant: { kind: 'saturnian', size: 300, color: '#3366cc', rings: { material: 'metallic' } } };


/** A player, an admin and the super admin, each with a planet, each logged in. */
async function setup(config: Partial<Config> = {}) {
  const t = testApp({ config: { superAdmin: SUPER, ...config } });
  const hash = await HASH;
  let address = 0;
  async function account(username: string, role: Role, id?: number) {
    const user = t.repos.users.create({ ...(id ? { id } : {}), username, email: `${username.toLowerCase()}@example.test`, passwordHash: hash, createdAt: '2026-01-01T00:00:00.000Z', currentPlanetId: 1, role });
    const planet = t.repos.planets.create({
      name: `${username}'s world`,
      seed: 100 + address,
      frontColor: 'green',
      midColor: 'green',
      skyColor: 'blue',
      gateAddress: ['MNOPQR', 'STUVWX', 'BCDEFG', 'HIJKLY'][address++]!,
      pooGlyphId: 26,
      dialMode: 'dhd',
      ownerId: user.id,
    });
    const agent = request.agent(t.app);
    expect((await agent.post('/api/auth/login').send({ email: user.email, password: PASSWORD })).status).toBe(200);
    return { user, planet, agent };
  }
  /** A planet editor's save: the planet's own seed unless another is given. */
  const save = (agent: ReturnType<typeof request.agent>, id: number, over: Record<string, unknown> = {}) =>
    agent.put(`/api/planets/${id}`).send({ seed: t.repos.planets.findById(id)!.seed, colors: { front: 'red', mid: 'red', sky: '#87ceeb' }, environment: EARTHLIKE, ...over });
  return { ...t, save, player: await account('Hammond', 'user'), admin: await account('Carter', 'admin'), boss: await account('Tibuntu', 'admin', SUPER), account };
}

describe('the rules', () => {
  it("give players their planet's name (its seed final), admins also the full editor and the iris of their own; the super admin everything", () => {
    const player = { id: 1, role: 'user' as const };
    const admin = { id: 2, role: 'admin' as const };
    const boss = { id: SUPER, role: 'user' as const }; // whatever the database says
    expect(editorRights(SUPER, player, 1)).toEqual({ edit: true, fullEditor: false, rename: true, iris: false, seed: false });
    expect(editorRights(SUPER, admin, 2)).toEqual({ edit: true, fullEditor: true, rename: true, iris: true, seed: false });
    expect(editorRights(SUPER, player, 2)).toEqual({ edit: false, fullEditor: false, rename: false, iris: false, seed: false });
    expect(editorRights(SUPER, admin, 1).edit).toBe(false);
    expect(editorRights(SUPER, admin, null).edit).toBe(false);
    for (const owner of [1, 2, null]) expect(editorRights(SUPER, boss, owner)).toEqual({ edit: true, fullEditor: true, rename: true, iris: true, seed: true });
    expect(editorRights(null, boss, 1).edit).toBe(false); // no SUPER_ADMIN set: nobody is
    expect(isAdmin(SUPER, boss)).toBe(true);
    expect(mayWorkIris(SUPER, player, null)).toBe(true); // Earth's
    expect(mayWorkIris(SUPER, player, 2)).toBe(false);
    expect(mayWorkIris(SUPER, admin, 2)).toBe(true);
    expect(mayWorkIris(SUPER, boss, 2)).toBe(true);
    expect(mayWorkIris(SUPER, null, null)).toBe(false);
  });

  it('read SUPER_ADMIN as an account id', () => {
    expect(loadConfig({}).superAdmin).toBeNull();
    expect(loadConfig({ SUPER_ADMIN: ' 1 ' }).superAdmin).toBe(1);
    expect(() => loadConfig({ SUPER_ADMIN: 'Tibuntu' })).toThrow(/SUPER_ADMIN/);
  });
});

describe('the planet editor', () => {
  it("lets an admin set their own planet's whole world by hand, gas giant included; a player's stays the seed's", async () => {
    const { app, admin, player, save } = await setup();
    const res = await save(admin.agent, admin.planet.id, { environment: HAND_MADE });
    expect(res.status).toBe(200);
    expect(res.body.planet.environment).toEqual(environmentSchema.parse(HAND_MADE));
    const listed = (await request(app).get('/api/planets')).body.planets.find((p: { id: number }) => p.id === admin.planet.id);
    expect(listed.environment).toEqual(res.body.planet.environment);
    const plain = (await save(player.agent, player.planet.id, { environment: HAND_MADE })).body.planet.environment;
    expect(plain.world).toBeUndefined();
    expect(plain.giant).toBeUndefined();
    expect(plain).toEqual(resolveEnvironment(environmentSchema.parse({ ...EARTHLIKE }), player.planet.seed));
    expect((await save(admin.agent, player.planet.id)).body.error.code).toBe('not_yours');
  });

  it('keeps a world set by hand when someone without the full editor saves (their choices only)', async () => {
    const { boss, player, repos, save } = await setup();
    await save(boss.agent, player.planet.id, { environment: HAND_MADE });
    const res = await save(player.agent, player.planet.id, { environment: { ...EARTHLIKE, biome: 'taiga', detail: 0.3 } });
    expect(res.status).toBe(200);
    expect(res.body.planet.environment).toEqual({ ...environmentSchema.parse(HAND_MADE), biome: 'taiga', detail: 0.3 });
    expect(repos.planets.findById(player.planet.id)!.environment!.world).toBe('chosen');
  });

  it("keeps a year set by hand with the full editor only, and never a season picked for a seasonal biome", async () => {
    const { admin, player, save } = await setup();
    const year = { hours: 30, tilt: 41, offset: 0.25 };
    const own = (await save(admin.agent, admin.planet.id, { environment: { ...HAND_MADE, biome: 'forest', variant: 'autumn', year } })).body.planet.environment;
    expect(own.year).toEqual(year);
    // The forest's look is its season's (shared calendar.ts): the pick goes.
    expect(own.variant).toBeUndefined();
    const plain = (await save(player.agent, player.planet.id, { environment: { ...EARTHLIKE, year } })).body.planet.environment;
    expect(plain.year).toBeUndefined();
    // A player's look is the seed's, whatever is picked (the owner's decision, 2026-12-05).
    expect((await save(player.agent, player.planet.id, { environment: { ...EARTHLIKE, biome: 'desert', variant: 'canyon' } })).body.planet.environment.variant).toBeUndefined();
    expect((await save(player.agent, player.planet.id, { environment: { ...EARTHLIKE, biome: 'taiga', variant: 'snowbound' } })).body.planet.environment.variant).toBeUndefined();
  });

  it("keeps a hand-set world's year when its player saves, never their season pick", async () => {
    const { boss, player, save } = await setup();
    const year = { hours: 300, tilt: 12, offset: 0 };
    await save(boss.agent, player.planet.id, { environment: { ...HAND_MADE, year } });
    const res = await save(player.agent, player.planet.id, { environment: { ...EARTHLIKE, biome: 'tundra', variant: 'polar' } });
    expect(res.body.planet.environment.year).toEqual(year);
    expect(res.body.planet.environment.variant).toBeUndefined();
  });

  it("never keeps Earth's own world (shared solar.ts), whoever sends it: the planet stays its seed's", async () => {
    const { save, player, admin, boss } = await setup();
    for (const { agent, planet } of [player, admin, boss]) {
      const saved = await save(agent, planet.id, { environment: EARTH_ENVIRONMENT });
      expect(saved.status).toBe(200);
      expect(saved.body.planet.environment).toEqual(seededPlanet(planet.seed));
    }
  });

  it('renames: a player or an admin their own planet, the super admin any; names stay unique, ignoring case', async () => {
    const { admin, boss, player, save } = await setup();
    const renamed = await save(admin.agent, admin.planet.id, { name: '  Froid-3  ' });
    expect(renamed.status).toBe(200);
    expect(renamed.body.planet).toMatchObject({ name: 'Froid-3', address: admin.planet.gateAddress });
    expect((await save(admin.agent, admin.planet.id, { name: 'FROID-3' })).status).toBe(200);
    const taken = await save(admin.agent, admin.planet.id, { name: "hammond's WORLD" });
    expect(taken.status).toBe(409);
    expect(taken.body.error.fields).toEqual({ name: 'A planet already has this name' });
    expect((await save(boss.agent, player.planet.id, { name: 'Chulak' })).body.planet.name).toBe('Chulak');
    expect((await save(player.agent, player.planet.id, { name: 'Mine' })).body.planet.name).toBe('Mine');
    expect((await save(player.agent, admin.planet.id, { name: 'Theirs' })).status).toBe(403);
  });

  it("gives an iris if wanted: an admin's own planet, the super admin any (Earth's too)", async () => {
    const { admin, boss, player, save } = await setup();
    const on = await save(admin.agent, admin.planet.id, { hasIris: true });
    expect(on.body.planet).toMatchObject({ hasIris: true, privateIris: true });
    expect((await save(admin.agent, admin.planet.id, { hasIris: false })).body.planet.hasIris).toBe(false);
    expect((await save(player.agent, player.planet.id, { hasIris: true })).status).toBe(403);
    expect((await save(boss.agent, player.planet.id, { hasIris: true })).body.planet.hasIris).toBe(true);
    const earth = await save(boss.agent, 1, { hasIris: false });
    expect(earth.body.planet).toMatchObject({ hasIris: false, privateIris: false });
    expect((await save(boss.agent, 1, { hasIris: true })).body.planet).toMatchObject({ hasIris: true, privateIris: false });
  });

  it("keeps every planet's seed final and unique: only the super admin moves one, to a free seed, its address following", async () => {
    const { app, admin, boss, player, save } = await setup();
    // A player's or an admin's seed is final once made (the owner's rule, 2026-12-05).
    const refused = await save(player.agent, player.planet.id, { seed: 42 });
    expect(refused.status).toBe(403);
    expect(refused.body.error.fields).toHaveProperty('seed');
    expect((await save(admin.agent, admin.planet.id, { seed: 43 })).status).toBe(403);
    // Saving its own seed is no change.
    expect((await save(player.agent, player.planet.id, { seed: player.planet.seed })).status).toBe(200);
    // The super admin moves any: its world is the new seed's, wholly (the pyramid), its address the seed's.
    const moved = await save(boss.agent, player.planet.id, { seed: 42 });
    expect(moved.status).toBe(200);
    expect(moved.body.planet).toMatchObject({ seed: 42, address: seededAddress(42).address, poo: seededAddress(42).poo });
    expect(moved.body.planet.environment.biome).toBe(seededPlanet(42).biome);
    const taken = await save(boss.agent, admin.planet.id, { seed: 42 });
    expect(taken.status).toBe(409);
    expect(taken.body.error.fields).toEqual({ seed: 'Another planet has this seed' });
    const signup = await request(app)
      .post('/api/auth/signup')
      .send({ username: 'New', email: 'new@example.test', password: PASSWORD, planet: { name: 'Fresh', seed: 42, colors: { front: 'red', mid: 'red', sky: 'red' }, dialMode: 'dhd' } });
    expect(signup.status).toBe(409);
    expect(signup.body.error.fields).toHaveProperty(['planet.seed']);
  });
});

describe('accounts (the super admin)', () => {
  it('finds accounts by name or id, without their emails; nobody else may look', async () => {
    const { app, admin, boss, player, save } = await setup();
    expect((await request(app).get('/api/accounts')).status).toBe(401);
    expect((await player.agent.get('/api/accounts')).status).toBe(403);
    expect((await admin.agent.get('/api/accounts')).status).toBe(403);
    const found = await boss.agent.get('/api/accounts?q=HAMM');
    expect(found.body.accounts).toEqual([{ id: player.user.id, username: 'Hammond', role: 'user', planet: { id: player.planet.id, name: "Hammond's world" }, superAdmin: false }]);
    expect(JSON.stringify((await boss.agent.get('/api/accounts')).body)).not.toContain('@');
    expect((await boss.agent.get(`/api/accounts?q=${SUPER}`)).body.accounts).toMatchObject([{ username: 'Tibuntu', superAdmin: true }]);
  });

  it('makes an account an admin or not (it shows at once), but never touches the super admin', async () => {
    const { accountsChanged, boss, player, save } = await setup();
    const made = await boss.agent.put(`/api/accounts/${player.user.id}/role`).send({ role: 'admin' });
    expect(made.body.account).toMatchObject({ id: player.user.id, role: 'admin' });
    expect(accountsChanged).toEqual([player.user.id]);
    expect((await player.agent.get('/api/me')).body.user).toMatchObject({ role: 'admin', superAdmin: false });
    expect((await save(player.agent, player.planet.id, { name: 'Promoted' })).status).toBe(200);
    expect((await boss.agent.put(`/api/accounts/${player.user.id}/role`).send({ role: 'user' })).body.account.role).toBe('user');
    expect((await player.agent.put(`/api/accounts/${player.user.id}/role`).send({ role: 'admin' })).status).toBe(403);
    expect((await boss.agent.put(`/api/accounts/${SUPER}/role`).send({ role: 'user' })).body.error.code).toBe('super_admin');
    expect((await boss.agent.put('/api/accounts/999/role').send({ role: 'admin' })).status).toBe(404);
    expect((await boss.agent.put(`/api/accounts/${player.user.id}/role`).send({ role: 'god' })).status).toBe(400);
    expect((await boss.agent.get('/api/me')).body.user).toMatchObject({ superAdmin: true });
  });
});

describe('the tools (the hub, the viewer, the galaxy explorer, /tools)', () => {
  const PAGES = ['/', '/viewer', '/galaxyexplorer', '/tools/sound'];
  const CODE = '/assets/tools/Hub-abc123.js';
  const web = fakeWebBuild();
  afterAll(() => web.remove());
  const withWeb = () => setup({ webDir: web.dir });

  it('send a guest and a player to the game, and give them none of their code', async () => {
    const { app, player } = await withWeb();
    for (const visitor of [request(app), player.agent]) {
      for (const page of PAGES) {
        const res = await visitor.get(page);
        expect([res.status, res.headers.location, res.headers['cache-control']], page).toEqual([302, '/play', 'no-store']);
      }
      const code = await visitor.get(CODE);
      expect([code.status, code.headers['cache-control']]).toEqual([404, 'no-store']);
      expect(code.text).not.toContain('a tool');
      for (const page of ['/play', '/planet', '/login', '/legal', '/assets/app-abc123.js']) expect((await visitor.get(page)).status, page).toBe(200);
    }
  });

  it('hold however the address of their code is written', async () => {
    const { app } = await withWeb();
    const server = app.listen(0, '127.0.0.1');
    await once(server, 'listening');
    const { port } = server.address() as AddressInfo;
    // (Sent as written: supertest would tidy the address first.)
    const ask = (path: string) =>
      new Promise<string>((resolve, reject) => {
        http.get({ host: '127.0.0.1', port, path }, (res) => res.setEncoding('utf8').on('data', (d: string) => (body += d)).on('end', () => resolve(body))).on('error', reject);
        let body = '';
      });
    const file = 'Hub-abc123.js';
    for (const path of [`/assets//tools/${file}`, `//assets/tools/${file}`, `/assets/./tools/${file}`, `/assets/x/../tools/${file}`, `/x/%2e%2e/assets/tools/${file}`, `/assets/%74ools/${file}`, `/assets%2ftools%2f${file}`, `/ASSETS/tools/${file}`, `/assets/Tools/${file}`, `/assets%5Ctools%5C${file}`, `/assets/tools/${file}?x`])
      expect(await ask(path), path).not.toContain('a tool');
    expect(await ask('/assets/app-abc123.js')).toContain('console.log'); // (the way it asks works)
    server.close();
  });

  it('open for an admin and the super admin, their code asked for again each time; no more once logged out or no longer an admin', async () => {
    const { admin, boss } = await withWeb();
    for (const { agent } of [admin, boss]) {
      for (const page of PAGES) expect((await agent.get(page)).status, page).toBe(200);
      const code = await agent.get(CODE);
      expect([code.status, code.headers['cache-control']]).toEqual([200, 'private, no-cache']);
    }
    await boss.agent.put(`/api/accounts/${admin.user.id}/role`).send({ role: 'user' });
    expect((await admin.agent.get('/')).status).toBe(302);
    expect((await admin.agent.get(CODE)).status).toBe(404);
    await boss.agent.post('/api/auth/logout');
    expect((await boss.agent.get('/')).status).toBe(302);
  });

  it('give Stargate Galaxy its own page and its files, compressed as they were built, to admins alone', async () => {
    const { app, player, admin } = await withWeb();
    const folder = path.join(web.dir, 'assets/tools/galaxy');
    // (Not built with the site: the web app's page, which says so.)
    expect((await admin.agent.get('/tools/camera')).text).not.toContain('the galaxy');
    fs.mkdirSync(folder, { recursive: true });
    fs.writeFileSync(path.join(folder, 'index.html'), '<p>the galaxy</p>');
    fs.writeFileSync(path.join(folder, 'hand.js'), 'one of its threads');
    fs.writeFileSync(path.join(folder, 'site_bg.wasm'), 'the game');
    fs.writeFileSync(path.join(folder, 'site_bg.wasm.br'), brotliCompressSync('the game'));
    const page = await admin.agent.get('/tools/camera?seed=3000');
    expect([page.status, page.text, page.headers['cache-control']]).toEqual([200, '<p>the galaxy</p>', 'no-cache']);
    const FILE = '/assets/tools/galaxy/site_bg.wasm';
    const small = await admin.agent.get(FILE).set('Accept-Encoding', 'gzip, br');
    expect([small.status, small.headers['content-encoding'], small.headers['content-type'], small.headers['cache-control']]).toEqual([200, 'br', 'application/wasm', 'private, no-cache']);
    const whole = await admin.agent.get(FILE).set('Accept-Encoding', 'gzip');
    expect([whole.headers['content-encoding'], whole.headers['content-type'], whole.headers['content-length']]).toEqual([undefined, 'application/wasm', '8']);
    expect((await admin.agent.get('/assets/tools/galaxy/hand.js')).text).toBe('one of its threads');
    for (const visitor of [request(app), player.agent]) {
      expect((await visitor.get('/tools/camera')).headers.location).toBe('/play');
      expect((await visitor.get(FILE).set('Accept-Encoding', 'br')).status).toBe(404);
    }
    // (From another site, its cookie held back: the web app's page, which asks again.)
    const from = await request(app).get('/tools/camera').set('Sec-Fetch-Site', 'cross-site');
    expect([from.status, from.text.includes('the galaxy')]).toEqual([200, false]);
  });

  it("give the current release's page in the place of the one the site was built with, to admins alone; the release itself is open to all", async () => {
    const dataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'releases-'));
    const { app, player, admin } = await setup({ webDir: web.dir, dataDir, releasesKey: line(ours.publicKey) });
    const r = made(1);
    const { ticket } = (await request(app).put('/galaxy/in/list').send(signed(r.list))).body;
    for (const [name, blob] of r.blobs) await request(app).put(`/galaxy/in/files/${name}`).set('Authorization', `Bearer ${ticket}`).set('Content-Type', 'application/octet-stream').send(blob);
    expect((await admin.agent.get('/tools/camera')).text).not.toContain('/galaxy/r/1/');
    await request(app).put('/galaxy/in/now').send(signed({ what: 'order', branch: 'live', now: 1, at: 1 }));
    const theirs = HTML.replaceAll('/assets/tools/galaxy/', '/galaxy/r/1/');
    expect((await admin.agent.get('/tools/camera?seed=3000')).text).toBe(theirs);
    expect((await player.agent.get('/tools/camera')).headers.location).toBe('/play');
    expect((await player.agent.get('/galaxy/play')).text).toBe(theirs);
    fs.rmSync(dataDir, { recursive: true, force: true });
  });

  it("give the page, which holds no tool, to someone following a link from another site: the browser keeps the session's cookie back", async () => {
    const { app, player } = await withWeb();
    expect((await request(app).get('/viewer').set('Sec-Fetch-Site', 'cross-site')).status).toBe(200);
    expect((await request(app).get(CODE).set('Sec-Fetch-Site', 'cross-site')).status).toBe(404);
    expect((await player.agent.get('/viewer').set('Sec-Fetch-Site', 'cross-site')).status).toBe(302);
  });
});
