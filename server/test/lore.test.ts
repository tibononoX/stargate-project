// The canon worlds in the database (db/lore.ts, migration 6): added once, canon addresses first, the canon world
// winning a name or an address over a player's planet, the built-in Abydos and Tollan given their canon seeds.
import { describe, expect, it } from 'vitest';
import { LORE_SEEDS, LORE_WORLDS, checkAddress, originGlyph } from '@stargate/shared';
import { seedBuiltinPlanets } from '../src/db/builtins.js';
import { openDatabase } from '../src/db/database.js';
import { ensureLorePlanets } from '../src/db/lore.js';
import { createRepositories } from '../src/db/repositories.js';

const fresh = () => {
  const db = openDatabase(':memory:');
  const repos = createRepositories(db);
  return { db, repos };
};

describe('the canon worlds at startup', () => {
  it('wait for the built-in planets: none added to an empty database', () => {
    const { repos } = fresh();
    expect(ensureLorePlanets(repos).added).toEqual([]);
    expect(repos.planets.count()).toBe(0);
  });

  it('are all added once, each with its canon seed, a dialable address of its own, the built-in ones claimed', () => {
    const { repos } = fresh();
    seedBuiltinPlanets(repos);
    const report = ensureLorePlanets(repos);
    // Abydos and Tollan are the built-in planets.
    expect(report.added.length).toBe(LORE_WORLDS.length - 2);
    expect(report.skipped).toEqual([]);
    const planets = repos.planets.list();
    expect(planets.length).toBe(3 + report.added.length);
    expect(new Set(planets.map((p) => p.gateAddress)).size).toBe(planets.length);
    for (const p of planets.filter((p) => p.lore !== null)) {
      expect(LORE_SEEDS[p.lore!], p.name).toContain(p.seed);
      expect(checkAddress(p.gateAddress, p.pooGlyphId, { allowExclusivePoo: p.lore === 'Abydos' }), p.name).toEqual([]);
      expect(p.ownerId).toBeNull();
      // (The show's point of origin where it tells one, else its own: as migration 8 gives them.)
      expect(p.pooGlyphId, p.name).toBe(originGlyph(LORE_WORLDS.find((w) => w.name === p.lore), p.gateAddress));
    }
    expect(repos.planets.findById(2)!.lore).toBe('Abydos');
    expect(repos.planets.findById(3)!.lore).toBe('Tollan (planet)');
    expect(repos.planets.findByName('Chulak')!.gateAddress).toBe('IBWOkT');
    expect(repos.planets.findByName('Vorash')!.gone).toBe(true);
    expect(repos.planets.findByName('Tollana')!.gone).toBe(true);
    expect(repos.planets.findByName('Chulak')!.gone).toBe(false);
    // The built-in Abydos, destroyed in canon: its gate gone too; Tollan is not.
    expect(report.gone).toEqual(['Abydos']);
    expect(repos.planets.findById(2)!.gone).toBe(true);
    expect(repos.planets.findById(3)!.gone).toBe(false);
    // Run again: nothing changes.
    const again = ensureLorePlanets(repos);
    expect([again.added, again.reseeded, again.renamed, again.readdressed, again.gone]).toEqual([[], [], [], [], []]);
  });

  it('give an imported Abydos and Tollan their canon seeds, keeping their canon addresses', () => {
    const { db, repos } = fresh();
    seedBuiltinPlanets(repos);
    // As the old database had them.
    db.prepare('UPDATE planets SET seed = 12487 WHERE id = 2').run();
    db.prepare('UPDATE planets SET seed = 5268 WHERE id = 3').run();
    const report = ensureLorePlanets(repos);
    expect(report.reseeded.sort()).toEqual(['Abydos', 'Tollan (planet)']);
    expect(repos.planets.findById(2)!.seed).toBe(LORE_SEEDS.Abydos![0]);
    expect(repos.planets.findById(2)!.gateAddress).toBe('aGOfLd');
    expect(repos.planets.findById(3)!.gateAddress).toBe('FgakKR');
  });

  it('claim an imported Abydos and Tollan (brought in after the migrations) as the canon ones, never adding twins', () => {
    const { db, repos } = fresh();
    seedBuiltinPlanets(repos);
    db.prepare('UPDATE planets SET lore = NULL').run();
    const report = ensureLorePlanets(repos);
    expect(report.renamed).toEqual([]);
    expect(repos.planets.findById(2)!.lore).toBe('Abydos');
    expect(repos.planets.findById(3)!.lore).toBe('Tollan (planet)');
    expect(repos.planets.list().filter((p) => p.name.startsWith('Abydos'))).toHaveLength(1);
  });

  it("let a canon world win its name and its canon address over a player's planet", () => {
    const { repos } = fresh();
    seedBuiltinPlanets(repos);
    const named = repos.planets.create({ name: 'chulak', seed: 4242, frontColor: 'a', midColor: 'b', skyColor: 'c', gateAddress: 'BCDEFG', pooGlyphId: 30, dialMode: 'dhd', ownerId: null });
    const addressed = repos.planets.create({ name: 'Somewhere', seed: 4243, frontColor: 'a', midColor: 'b', skyColor: 'c', gateAddress: 'IBWOkT', pooGlyphId: 30, dialMode: 'dhd', ownerId: null });
    const report = ensureLorePlanets(repos);
    expect(report.renamed).toEqual([{ id: named.id, from: 'chulak', to: 'chulak (renamed)' }]);
    expect(report.readdressed).toEqual([addressed.id]);
    expect(repos.planets.findById(addressed.id)!.gateAddress).not.toBe('IBWOkT');
    const chulak = repos.planets.findByName('Chulak')!;
    expect(chulak.lore).toBe('Chulak');
    expect(chulak.gateAddress).toBe('IBWOkT');
  });
});
