// The hidden worlds (db/hidden.ts): drawn once into the database, made planets as they are dialled, known to who has been there.
import { checkAddress, glyphById, LORE_PLANETS } from '@stargate/shared';
import request from 'supertest';
import { describe, expect, it } from 'vitest';
import { designation, ensureHiddenGates, hiddenWorldAt, MILKY_WAY_GATES } from '../src/db/hidden.js';
import { ensureLorePlanets } from '../src/db/lore.js';
import { hashToken } from '../src/auth/sessions.js';
import { TokenBucket } from '../src/realtime/rateLimit.js';
import { testApp } from './helpers.js';

const rows = (db: ReturnType<typeof testApp>['db']) => db.prepare<[], { address: string; seed: number; poo_glyph_id: number }>('SELECT * FROM hidden_gates').all();

describe('the hidden gates', () => {
  it('are as many as the Milky Way has, the canon worlds that answer among them, quickly, and once', () => {
    const { db, repos } = testApp();
    ensureLorePlanets(repos);
    const t = performance.now();
    const { added, dropped } = ensureHiddenGates(repos);
    expect(performance.now() - t).toBeLessThan(8000);
    const answering = repos.planets.list().filter((p) => !p.gone).length;
    expect([added, dropped]).toEqual([MILKY_WAY_GATES - answering, 0]);
    expect(repos.hiddenGates.count() + answering).toBe(21_376);
    const before = rows(db);
    expect(ensureHiddenGates(repos)).toEqual({ added: 0, dropped: 0 });
    expect(rows(db)).toEqual(before);
    // Real addresses, their own seeds (none the sign-up's dice roll), and Earth can be dialled back from every one.
    const earth = repos.planets.findById(1)!.gateAddress;
    for (const g of before) {
      expect(checkAddress(g.address, g.poo_glyph_id)).toEqual([]);
      expect(g.seed).toBeGreaterThan(1_000_000);
      expect(earth).not.toContain(glyphById(g.poo_glyph_id)!.letter);
    }
  }, 20_000);

  it('are no two servers’ the same: nothing in the code tells them', () => {
    const [a, b] = [testApp(), testApp()];
    ensureHiddenGates(a.repos, 60);
    ensureHiddenGates(b.repos, 60);
    const first = new Set(rows(a.db).map((g) => g.address));
    expect(rows(b.db).some((g) => first.has(g.address))).toBe(false);
  });

  it('give way to a planet that has taken an address or a seed, and are filled up again', () => {
    const { db, repos } = testApp();
    ensureHiddenGates(repos, 40);
    const [one, two] = rows(db);
    db.prepare('UPDATE planets SET gate_address = ? WHERE id = 2').run(one!.address);
    db.prepare('UPDATE planets SET seed = ? WHERE id = 3').run(two!.seed);
    const count = repos.hiddenGates.count();
    expect(ensureHiddenGates(repos, 40)).toEqual({ added: 2, dropped: 2 });
    expect(repos.hiddenGates.count()).toBe(count);
  });

  it('keep their address and seed from new planets', () => {
    const { db, repos } = testApp();
    ensureHiddenGates(repos, 10);
    const gate = rows(db)[0]!;
    expect([repos.planets.isAddressTaken(gate.address), repos.planets.isSeedTaken(gate.seed)]).toEqual([true, true]);
    expect([repos.planets.isAddressTaken('MNOPQR'), repos.planets.isSeedTaken(gate.seed + 1)]).toEqual([false, false]);
  });

  it('become a planet the first time they are dialled, the same one after that, with a designation', () => {
    const { db, repos } = testApp();
    ensureHiddenGates(repos, 10);
    const gate = rows(db)[0]!;
    const count = repos.hiddenGates.count();
    const planet = hiddenWorldAt(repos, gate.address)!;
    expect(planet).toMatchObject({ seed: gate.seed, gateAddress: gate.address, pooGlyphId: gate.poo_glyph_id, hidden: true, ownerId: null, lore: null, dialMode: 'dhd' });
    expect(planet.name).toMatch(/^P[2-9][A-Z]-\d{3}$/);
    expect(hiddenWorldAt(repos, gate.address)).toEqual(planet);
    expect(repos.hiddenGates.count()).toBe(count - 1);
    // Found or not, it counts among the Milky Way's.
    expect(ensureHiddenGates(repos, 10)).toEqual({ added: 0, dropped: 0 });
    expect(hiddenWorldAt(repos, 'MNOPQR')).toBeUndefined();
    expect(hiddenWorldAt(repos, repos.planets.findById(2)!.gateAddress)).toBeUndefined();
  });

  it('take no name of a planet or a canon world', () => {
    const canon = new Set(LORE_PLANETS.map((p) => p.name));
    const taken = new Set<string>();
    for (let i = 0; i < 3000; i++) {
      const name = designation((n) => taken.has(n));
      expect(taken.has(name) || canon.has(name)).toBe(false);
      taken.add(name);
    }
  });
});

describe('who knows them', () => {
  function found() {
    const t = testApp({ config: { superAdmin: 2 } });
    ensureHiddenGates(t.repos, 10);
    const planet = hiddenWorldAt(t.repos, rows(t.db)[0]!.address)!;
    const account = (username: string) => {
      const user = t.repos.users.create({ username, email: `${username}@example.test`, passwordHash: 'x', createdAt: '2026-12-03T12:00:00.000Z', currentPlanetId: 1 });
      t.repos.sessions.create({ tokenHash: hashToken(username), userId: user.id, createdAt: '2026-12-03T12:00:00.000Z', expiresAt: '2099-01-01T00:00:00.000Z' });
      return { user, cookie: `sg_session=${username}` };
    };
    const list = async (cookie = '') => (await request(t.app).get('/api/planets').set('Cookie', cookie)).body.planets as { id: number; hidden: boolean }[];
    return { ...t, planet, account, list };
  }

  it('only the accounts that have been there, once each; not a guest, not the super admin', async () => {
    const t = found();
    const [jack, boss] = [t.account('jack'), t.account('boss')];
    expect(boss.user.id).toBe(2);
    expect(t.repos.discoveries.add(jack.user.id, t.planet.id, '2026-12-03T12:00:00.000Z')).toBe(true);
    expect(t.repos.discoveries.add(jack.user.id, t.planet.id, '2026-12-04T12:00:00.000Z')).toBe(false);
    expect((await t.list(jack.cookie)).find((p) => p.id === t.planet.id)).toMatchObject({ hidden: true, address: t.planet.gateAddress });
    for (const cookie of ['', boss.cookie]) {
      expect((await t.list(cookie)).some((p) => p.hidden)).toBe(false);
      expect((await request(t.app).get(`/api/planets/${t.planet.id}`).set('Cookie', cookie)).status).toBe(404);
    }
    expect((await request(t.app).get(`/api/planets/${t.planet.id}`).set('Cookie', jack.cookie)).status).toBe(200);
    expect((await request(t.app).put(`/api/planets/${t.planet.id}`).set('Cookie', boss.cookie).send({})).status).toBe(404);
  });

  it('goes with the account', () => {
    const t = found();
    const { user } = t.account('jack');
    t.repos.discoveries.add(user.id, t.planet.id, '2026-12-03T12:00:00.000Z');
    t.db.prepare('DELETE FROM users WHERE id = ?').run(user.id);
    expect(t.repos.discoveries.has(user.id, t.planet.id)).toBe(false);
  });
});

it('a bucket says whether it has any left without taking one', () => {
  let now = 0;
  const b = new TokenBucket(2, 1, () => now);
  expect([b.ready, b.ready, b.take(), b.take(), b.ready, b.take()]).toEqual([true, true, true, true, false, false]);
  now = 1000;
  expect(b.ready).toBe(true);
});
