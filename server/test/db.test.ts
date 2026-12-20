import { GLYPHS, checkAddress, seededAddress } from '@stargate/shared';
import Database from 'better-sqlite3';
import { describe, expect, it } from 'vitest';
import { migrate, openDatabase, type Db } from '../src/db/database.js';
import { MIGRATIONS } from '../src/db/migrations.js';
import { createRepositories, toPlanetInfo, type NewPlanet } from '../src/db/repositories.js';

const fresh = () => openDatabase(':memory:');

/** Seeds are unique: each new planet gets the next one. */
let seeds = 0;
const planet = (over: Partial<NewPlanet> = {}): NewPlanet => ({
  name: 'Earth',
  seed: seeds++,
  frontColor: 'rgba(1,1,1,1)',
  midColor: 'rgba(2,2,2,1)',
  skyColor: 'rgba(3,3,3,1)',
  gateAddress: 'bZEjKc',
  pooGlyphId: 1,
  dialMode: 'earth',
  ownerId: null,
  ...over,
});

function withEarthAndUser(db: Db) {
  const repos = createRepositories(db);
  const earth = repos.planets.create(planet({ id: 1, hasIris: true, alarm: true }));
  const user = repos.users.create({
    username: 'Hammond',
    email: 'Hammond@Example.test',
    passwordHash: '$argon2id$x',
    createdAt: '2026-12-03T10:00:00.000Z',
    currentPlanetId: earth.id,
  });
  return { repos, earth, user };
}

describe('migrations', () => {
  it('apply once, in a fresh database, and are recorded', () => {
    const db = fresh();
    const rows = db.prepare('SELECT version, name FROM schema_migrations').all();
    expect(rows).toEqual(MIGRATIONS.map((m) => ({ version: m.version, name: m.name })));
    expect(migrate(db)).toEqual([]);
  });

  it('migrate a version 1 database (production) without touching its planets: they have no environment yet', () => {
    const db = new Database(':memory:');
    migrate(db, MIGRATIONS.slice(0, 1));
    db.prepare(
      `INSERT INTO planets (id, name, seed, front_color, mid_color, sky_color, gate_address, poo_glyph_id, dial_mode)
       VALUES (2, 'Abydos', 12487, 'tan', 'beige', 'skyblue', 'aGOfLd', 40, 'dhd')`,
    ).run();
    expect(migrate(db)).toEqual([2, 3, 4, 5, 6, 7, 8]);
    const abydos = createRepositories(db).planets.findById(2)!;
    // A built-in planet keeps its canon address (migration 5).
    expect(abydos).toMatchObject({ name: 'Abydos', seed: 12487, frontColor: 'tan', environment: null, gateAddress: 'aGOfLd', pooGlyphId: 40 });
  });

  it('give a planet that shares its seed with an older one a new seed, then keep every seed unique', () => {
    const db = new Database(':memory:');
    migrate(db, MIGRATIONS.slice(0, 3));
    const insert = db.prepare(
      `INSERT INTO planets (id, name, seed, front_color, mid_color, sky_color, gate_address, poo_glyph_id, dial_mode)
       VALUES (?, ?, ?, 'tan', 'beige', 'skyblue', ?, 40, 'dhd')`,
    );
    insert.run(2, 'Abydos', 12487, 'aGOfLd');
    insert.run(7, 'Copy', 12487, 'BCDEFG');
    insert.run(9, 'Other', 5, 'HIJKLM');
    expect(migrate(db)).toEqual([4, 5, 6, 7, 8]);
    const repos = createRepositories(db);
    expect(repos.planets.findById(2)!.seed).toBe(12487);
    expect(repos.planets.findById(9)!.seed).toBe(5);
    const moved = repos.planets.findById(7)!.seed;
    expect(moved).toBeGreaterThanOrEqual(1_000_000);
    expect(repos.planets.isSeedTaken(5)).toBe(true);
    expect(repos.planets.isSeedTaken(5, 9)).toBe(false);
    expect(() => insert.run(10, 'Third', 5, 'NOPQRS')).toThrow(/UNIQUE constraint failed: planets.seed/);
  });

  it("give every planet but the built-in ones its seed's gate address, unique, in the order they were made", () => {
    const db = new Database(':memory:');
    migrate(db, MIGRATIONS.slice(0, 4));
    const insert = db.prepare(
      `INSERT INTO planets (id, name, seed, front_color, mid_color, sky_color, gate_address, poo_glyph_id, dial_mode, owner_id)
       VALUES (?, ?, ?, 'tan', 'beige', 'skyblue', ?, ?, 'dhd', NULL)`,
    );
    insert.run(1, 'Earth', 0, 'bZEjKc', 1);
    insert.run(2, 'Abydos', 12487, 'aGOfLd', 40);
    insert.run(5, 'Chulak', 77, 'BCDEFG', 26);
    // One already holding the address another's seed draws: it moves first, and the other draws again.
    insert.run(6, 'Squatter', 78, seededAddress(77).address, 26);
    expect(migrate(db)).toEqual([5, 6, 7, 8]);
    const repos = createRepositories(db);
    expect(repos.planets.findById(1)).toMatchObject({ gateAddress: 'bZEjKc', pooGlyphId: 1 });
    expect(repos.planets.findById(2)).toMatchObject({ gateAddress: 'aGOfLd', pooGlyphId: 40 });
    const chulak = repos.planets.findById(5)!;
    expect({ address: chulak.gateAddress, poo: chulak.pooGlyphId }).toEqual(seededAddress(77));
    const squatter = repos.planets.findById(6)!;
    expect(squatter.gateAddress).toBe(seededAddress(78, (a) => a === chulak.gateAddress || a === 'bZEjKc' || a === 'aGOfLd').address);
    for (const p of [chulak, squatter]) expect(checkAddress(p.gateAddress, p.pooGlyphId)).toEqual([]);
  });

  it("give every gate a point of origin of its own, but the worlds whose the show tells, their addresses as they were", () => {
    const db = new Database(':memory:');
    migrate(db, MIGRATIONS.slice(0, 7));
    const insert = db.prepare(
      `INSERT INTO planets (id, name, seed, front_color, mid_color, sky_color, gate_address, poo_glyph_id, dial_mode, lore)
       VALUES (?, ?, ?, 'tan', 'beige', 'skyblue', ?, ?, 'dhd', ?)`,
    );
    insert.run(1, 'Earth', 0, 'bZEjKc', 1, null);
    insert.run(2, 'Abydos', 12487, 'aGOfLd', 40, 'Abydos');
    insert.run(3, 'Tollan', 3, 'FgakKR', 2, 'Tollan (planet)');
    insert.run(5, 'Chulak', 77, 'IBWOkT', 7, 'Chulak');
    insert.run(6, 'Dakara', 78, 'PbCHgD', 26, 'Dakara');
    insert.run(7, 'Froid-3', 79, 'MNOPQR', 26, null);
    db.prepare("INSERT INTO hidden_gates VALUES ('STUVWX', 5, 12)").run();
    expect(migrate(db)).toEqual([8]);
    expect(createRepositories(db).planets.list().map((p) => [p.id, p.gateAddress, p.pooGlyphId])).toEqual([
      [1, 'bZEjKc', 1], [2, 'aGOfLd', 40], [3, 'FgakKR', 2], [5, 'IBWOkT', 7], [6, 'PbCHgD', 41], [7, 'MNOPQR', 41],
    ]);
    expect(db.prepare('SELECT poo_glyph_id AS poo FROM hidden_gates').all()).toEqual([{ poo: 41 }]);
    expect(db.pragma('foreign_key_check')).toEqual([]);
  });

  it('refuse a database that is newer than the code', () => {
    const db = fresh();
    db.prepare("INSERT INTO schema_migrations VALUES (999, 'from the future', '2030-01-01')").run();
    expect(() => migrate(db)).toThrow(/migration 999/);
  });

  it('roll back a migration that fails', () => {
    const db = openDatabase(':memory:', []);
    expect(() => migrate(db, [{ version: 1, name: 'broken', sql: 'CREATE TABLE a (x); SELECT nope FROM nowhere;' }])).toThrow();
    expect(db.prepare("SELECT count(*) AS n FROM sqlite_master WHERE name = 'a'").get()).toEqual({ n: 0 });
    expect(db.prepare('SELECT count(*) AS n FROM schema_migrations').get()).toEqual({ n: 0 });
  });

  it('seed the glyph table with exactly the shared catalog', () => {
    expect(createRepositories(fresh()).glyphs.list()).toEqual(
      GLYPHS.map((g) => ({ id: g.id, letter: g.letter, label: g.label, ringSlot: g.ringSlot, exclusive: g.exclusive })),
    );
  });

  it('turn foreign keys and WAL on (WAL only for files)', () => {
    const db = fresh();
    expect(db.pragma('foreign_keys', { simple: true })).toBe(1);
  });
});

describe('constraints', () => {
  it('emails are unique ignoring case; usernames are not unique', () => {
    const { repos, earth } = withEarthAndUser(fresh());
    const again = { passwordHash: 'h', createdAt: '2026-12-03T10:00:00.000Z', currentPlanetId: earth.id };
    expect(() => repos.users.create({ ...again, username: 'Other', email: 'hammond@example.TEST' })).toThrow(/UNIQUE/);
    expect(() => repos.users.create({ ...again, username: 'Hammond', email: 'other@example.test' })).not.toThrow();
  });

  it('planet names are unique ignoring case and must be trimmed; addresses are case-sensitive', () => {
    const { repos } = withEarthAndUser(fresh());
    expect(() => repos.planets.create(planet({ name: 'EARTH', gateAddress: 'MNOPQR', pooGlyphId: 2 }))).toThrow(/UNIQUE/);
    expect(() => repos.planets.create(planet({ name: ' Chulak', gateAddress: 'MNOPQR', pooGlyphId: 2 }))).toThrow(/CHECK/);
    // "bZEjKc" is taken, "BzeJkC" is a different address.
    expect(() => repos.planets.create(planet({ name: 'Chulak', gateAddress: 'bZEjKc', pooGlyphId: 2 }))).toThrow(/UNIQUE/);
    expect(repos.planets.create(planet({ name: 'Chulak', gateAddress: 'BzeJkC', pooGlyphId: 2 })).id).toBe(2);
    expect(repos.planets.isAddressTaken('BzeJkC')).toBe(true);
    expect(repos.planets.isAddressTaken('bzejkc')).toBe(false);
    expect(repos.planets.isNameTaken('chulak')).toBe(true);
  });

  it('references must exist: glyphs at once, the current planet at commit', () => {
    const { repos, user } = withEarthAndUser(fresh());
    expect(() => repos.planets.create(planet({ name: 'X', gateAddress: 'MNOPQR', pooGlyphId: 99 }))).toThrow(/FOREIGN KEY/);
    expect(() =>
      repos.transaction(() => repos.users.setCurrentPlanet(user.id, 404)),
    ).toThrow(/FOREIGN KEY/);
    expect(repos.users.findById(user.id)?.currentPlanetId).toBe(1);
  });

  it('a player owns at most one planet', () => {
    const { repos, user } = withEarthAndUser(fresh());
    repos.planets.create(planet({ name: 'A', gateAddress: 'MNOPQR', pooGlyphId: 2, ownerId: user.id }));
    expect(() => repos.planets.create(planet({ name: 'B', gateAddress: 'STUVWX', pooGlyphId: 2, ownerId: user.id }))).toThrow(
      /UNIQUE/,
    );
    expect(repos.planets.findByOwner(user.id)?.name).toBe('A');
  });
});

describe('repositories', () => {
  it('map rows to camelCase and back', () => {
    const { repos, earth, user } = withEarthAndUser(fresh());
    expect(repos.users.findByEmail('hammond@example.test')).toEqual(user);
    expect(user).toMatchObject({ role: 'user', currentPlanetId: 1 });
    expect(repos.planets.findById(1)).toEqual(earth);
    expect(earth).toMatchObject({ hasIris: true, alarm: true, ownerId: null });
    expect(toPlanetInfo(earth)).toEqual({ id: 1, address: 'bZEjKc', poo: 1, dialMode: 'earth', hasIris: true });
    expect(repos.users.findById(404)).toBeUndefined();
  });

  it('sessions: valid until they expire, removed with their user', () => {
    const db = fresh();
    const { repos, user } = withEarthAndUser(db);
    const s = { tokenHash: 'h1', userId: user.id, createdAt: '2026-12-03T10:00:00.000Z', expiresAt: '2026-12-10T10:00:00.000Z' };
    repos.sessions.create(s);
    repos.sessions.create({ ...s, tokenHash: 'h2', expiresAt: '2026-12-04T10:00:00.000Z' });
    expect(repos.sessions.findValid('h1', '2026-12-05T00:00:00.000Z')).toEqual(s);
    expect(repos.sessions.findValid('h2', '2026-12-05T00:00:00.000Z')).toBeUndefined();
    expect(repos.sessions.deleteExpired('2026-12-05T00:00:00.000Z')).toBe(1);
    repos.sessions.delete('h1');
    expect(repos.sessions.findValid('h1', '2026-12-05T00:00:00.000Z')).toBeUndefined();

    repos.sessions.create({ ...s, tokenHash: 'h3' });
    db.prepare('DELETE FROM users WHERE id = ?').run(user.id);
    expect(db.prepare('SELECT count(*) AS n FROM sessions').get()).toEqual({ n: 0 });
  });

  it('password resets: used once, valid for their hour, counted per account, removed with their user', () => {
    const db = fresh();
    const { repos, user } = withEarthAndUser(db);
    const r = { tokenHash: 'r1', userId: user.id, createdAt: '2026-12-03T10:00:00.000Z', expiresAt: '2026-12-03T11:00:00.000Z' };
    repos.passwordResets.create(r);
    repos.passwordResets.create({ ...r, tokenHash: 'r2', createdAt: '2026-12-03T10:30:00.000Z', expiresAt: '2026-12-03T11:30:00.000Z' });
    expect(repos.passwordResets.countSince(user.id, '2026-12-03T10:10:00.000Z')).toBe(1);
    expect(repos.passwordResets.countSince(user.id, '2026-12-03T09:00:00.000Z')).toBe(2);
    expect(repos.passwordResets.findValid('r1', '2026-12-03T10:59:00.000Z')).toBe(user.id);
    expect(repos.passwordResets.findValid('r1', '2026-12-03T11:00:00.000Z')).toBeUndefined();
    expect(repos.passwordResets.consume('r1', '2026-12-03T11:00:00.000Z')).toBeUndefined(); // expired
    expect(repos.passwordResets.consume('r2', '2026-12-03T11:00:00.000Z')).toBe(user.id);
    expect(repos.passwordResets.consume('r2', '2026-12-03T11:00:00.000Z')).toBeUndefined(); // once
    expect(repos.passwordResets.deleteExpired('2026-12-03T11:00:00.000Z')).toBe(1);

    repos.passwordResets.create({ ...r, tokenHash: 'r3' });
    repos.passwordResets.create({ ...r, tokenHash: 'r4' });
    expect(repos.passwordResets.deleteForUser(user.id)).toBe(2);
    repos.passwordResets.create({ ...r, tokenHash: 'r5' });
    db.prepare('DELETE FROM users WHERE id = ?').run(user.id);
    expect(db.prepare('SELECT count(*) AS n FROM password_resets').get()).toEqual({ n: 0 });
  });
});

describe('built-in planets', () => {
  it('seed an empty database once', async () => {
    const { seedBuiltinPlanets } = await import('../src/db/builtins.js');
    const repos = createRepositories(fresh());
    expect(seedBuiltinPlanets(repos)).toBe(3);
    expect(seedBuiltinPlanets(repos)).toBe(0);
    expect(repos.planets.list().map((p) => [p.id, p.name, p.hasIris])).toEqual([
      [1, 'Earth', true],
      [2, 'Abydos', false],
      [3, 'Tollan', false],
    ]);
  });
});
