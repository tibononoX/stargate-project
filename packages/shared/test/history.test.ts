// A world's history and tides (shared history.ts, docs/TERRAIN_RULES.md 3.9 and 3.10, docs/TERRAIN_PLAN.md phase 1).
import { describe, expect, it } from 'vitest';
import { AU_KM, hasWater, historyOf, planetBody, raisersOf, seededPlanet, surfaceTemperature, tidesOf, waterLayer, type History } from '../src/index.js';

const SEEDS = Array.from({ length: 160 }, (_, i) => i + 1);
const historyAt = (seed: number, facts: { coldLand?: boolean; sea?: number; steadied?: boolean } = {}): History => {
  const env = seededPlanet(seed);
  const body = planetBody(env, seed);
  return historyOf(env, seed, { regime: body.regime, gravity: body.gravity, coldLand: facts.coldLand ?? true, sea: facts.sea ?? 0.7, steadied: facts.steadied ?? true });
};

describe("a world's tides", () => {
  it("are Earth's with the Moon and the Sun, a third of them with the Sun alone", () => {
    const earth = { mass: 1, radiusKm: 6371 };
    const [moon, sun] = [{ mass: 0.0123, distanceKm: 384_400 }, { mass: 332_946, distanceKm: AU_KM }];
    expect(tidesOf(earth, [moon, sun])).toBeCloseTo(1, 2);
    expect(tidesOf(earth, [sun])).toBeCloseTo(0.31, 1);
    expect(tidesOf(earth, [])).toBe(0);
    // (A moon twice as near raises eight times its tide.)
    expect(tidesOf(earth, [{ ...moon, distanceKm: 192_200 }])).toBeCloseTo(8 * tidesOf(earth, [moon]), 1);
  });

  it("come from the gate's world's own moons and its sun, never the sun it is locked to", () => {
    let steadied = 0;
    for (const seed of SEEDS.slice(0, 60)) {
      const env = seededPlanet(seed);
      const { raisers, steadied: big } = raisersOf(env, seed);
      expect(raisers.length, String(seed)).toBe(env.moons + (env.day.locked !== undefined ? 0 : 1));
      if (big) steadied++;
    }
    // (Some worlds have a moon big enough to steady their axis, some none.)
    expect(steadied).toBeGreaterThan(0);
    expect(steadied).toBeLessThan(60);
  });
});

describe("a world's history", () => {
  it('has no ice ages without liquid water, nor in a greenhouse, nor once it is frozen for good', () => {
    for (const seed of SEEDS) {
      const env = seededPlanet(seed);
      const h = historyAt(seed);
      const warmth = surfaceTemperature(env);
      if (!hasWater(env)) expect(h.climate, String(seed)).toBe('dry');
      else if (warmth < -5) expect(h.climate, String(seed)).toBe('frozen');
      else if (warmth > 20) expect(h.climate, String(seed)).toBe('greenhouse');
      else expect(h.climate, String(seed)).toBe('icehouse');
      if (h.climate !== 'icehouse') expect([h.iceAges, h.seaFall, h.iceReach], String(seed)).toEqual(['none', 0, 0]);
      // Without land for ice to sit on, never an icehouse.
      expect(historyAt(seed, { coldLand: false }).climate).not.toBe('icehouse');
    }
  });

  it('has its ice ages a step stronger without a big moon, its sea falling 30 to 150 m, never over a twentieth of its water', () => {
    const seen = new Set<string>();
    for (const seed of SEEDS) {
      const h = historyAt(seed);
      if (h.climate !== 'icehouse') continue;
      seen.add(h.iceAges);
      const free = historyAt(seed, { steadied: false });
      expect(['none', 'mild', 'strong'].indexOf(free.iceAges), String(seed)).toBe(Math.min(2, ['none', 'mild', 'strong'].indexOf(h.iceAges) + 1));
      if (h.iceAges === 'none') continue;
      const env = seededPlanet(seed);
      const body = planetBody(env, seed);
      expect(h.seaFall, String(seed)).toBeLessThanOrEqual(150);
      expect(h.seaFall, String(seed)).toBeLessThanOrEqual(Math.max(30, 50 * waterLayer(env, seed, body.regime, body.gravity)) + 0.5);
      expect(h.iceReach).toBeGreaterThanOrEqual(10);
      expect(h.iceReach).toBeLessThanOrEqual(20);
      // (More land over less sea: its sea falls further.)
      expect(historyAt(seed, { sea: 0.4 }).seaFall).toBeGreaterThanOrEqual(historyAt(seed, { sea: 0.9 }).seaFall);
    }
    expect(seen).toEqual(new Set(['none', 'mild', 'strong']));
  });

  it('has its seas high or low by some hundreds of metres only with plates, the same every time', () => {
    let [high, low] = [0, 0];
    for (const seed of SEEDS) {
      const h = historyAt(seed);
      const body = planetBody(seededPlanet(seed), seed);
      if (body.regime !== 'plates' || h.climate === 'dry') expect([h.longSea, h.mayHaveDried], String(seed)).toEqual([0, false]);
      if (h.longSea > 0) high++;
      if (h.longSea < 0) low++;
      expect(Math.abs(h.longSea)).toBeLessThanOrEqual(250);
      expect(historyAt(seed)).toEqual(h);
    }
    expect(high).toBeGreaterThan(0);
    expect(low).toBeGreaterThan(0);
  });
});

describe('a history set by hand (the 3D planet viewer, docs/PLANET_VIEWER_PLAN.md)', () => {
  it('has the ice ages and the seas set, whatever its own draws, and is its own otherwise', () => {
    for (const seed of SEEDS.slice(0, 40)) {
      const env = seededPlanet(seed);
      if (!hasWater(env)) continue;
      const body = planetBody(env, seed);
      const facts = { regime: body.regime, gravity: body.gravity, coldLand: true, sea: 0.7, steadied: true };
      expect(historyOf(env, seed, facts)).toEqual(historyAt(seed));
      const strong = historyOf(env, seed, { ...facts, iceAges: 'strong' });
      expect(strong.iceAges).toBe('strong');
      expect(strong.climate).toBe('icehouse');
      expect(strong.iceReach).toBeGreaterThanOrEqual(15);
      expect(historyOf(env, seed, { ...facts, iceAges: 'none' }).iceAges).toBe('none');
      if (body.regime === 'plates') {
        expect(historyOf(env, seed, { ...facts, longSea: 'high' }).longSea).toBeGreaterThan(0);
        expect(historyOf(env, seed, { ...facts, longSea: 'low' }).longSea).toBeLessThan(0);
        expect(historyOf(env, seed, { ...facts, longSea: 'level' }).longSea).toBe(0);
      }
      // (A world made hot by hand: a greenhouse, no ice ages of its own.)
      expect(historyOf(env, seed, { ...facts, warmth: 40 }).climate).toBe('greenhouse');
      expect(waterLayer(env, seed, body.regime, body.gravity)).toBeGreaterThanOrEqual(0);
    }
  });
});
