// A world's geology (shared geology.ts, docs/TERRAIN_RULES.md): its crust's regime, its bedrock, its tides, its spin, its
// air's cooling with height, how high its ranges stand, how much of it is sea, its gate's warmth by its axis's tilt.
import { describe, expect, it } from 'vitest';
import {
  ATMOSPHERE_PRESETS,
  IO_TIDES,
  gateTemperature,
  globeLand,
  hasWater,
  lapseRate,
  peakHeight,
  planetBody,
  rockOf,
  seededPlanet,
  seededWorld,
  spinOf,
  starSystem,
  tidalHeat,
  variantOf,
  type Environment,
} from '../src/index.js';

const SEEDS = Array.from({ length: 1500 }, (_, i) => i + 1);
const worlds = SEEDS.map((seed) => {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  return { seed, env, system, body: system.planet };
});

describe('how a crust moves', () => {
  it('moves in plates only where there is water (no water, no plates), so never on a Titan or an airless rock', () => {
    const plates = worlds.filter((w) => w.body.regime === 'plates');
    expect(plates.length).toBeGreaterThan(SEEDS.length / 2);
    for (const w of plates) {
      expect(hasWater(w.env)).toBe(true);
      expect(w.body.tectonics).toBe(true);
    }
    for (const w of worlds.filter((w) => w.env.atmosphere.pressure < 0.003)) expect(w.body.regime).not.toBe('plates');
    for (const w of worlds.filter((w) => w.env.biome === 'ice' && w.env.atmosphere.gases.ch4 > 0.01)) expect(w.body.regime).toBe('ice');
  });

  it('is dead on a world whose core has frozen (but for a crust of ice)', () => {
    for (const w of worlds.filter((w) => w.body.core === 'solid')) expect(['dead', 'ice']).toContain(w.body.regime);
  });

  it('is Earth\'s, plates, on Earth', () => {
    const earth = starSystem({ ...seededPlanet(1), world: 'earth' }, 1).planet;
    expect(earth.regime).toBe('plates');
    expect(earth.dayHours).toBeCloseTo(23.93, 1);
  });
});

describe('the tides', () => {
  it("heat a moon as hard as Io only on a volcanic hell, never on a living world; a planet of its own not at all", () => {
    const io = worlds.filter((w) => tidalHeat(w.env, w.seed) >= IO_TIDES);
    expect(io.length).toBeGreaterThan(0);
    for (const w of io) {
      expect(w.env.biome).toBe('volcanic');
      expect(w.body.regime).toBe('heatpipe');
      expect(w.body.life).not.toBe('complex');
    }
    for (const w of worlds.filter((w) => !w.system.giant)) expect(tidalHeat(w.env, w.seed)).toBe(0);
  });
});

describe('the bedrock', () => {
  it('is what the crust can make: granite and slate only with plates, limestone only where seas stood, sandstone only with air', () => {
    for (const w of worlds) {
      const rock = rockOf(w.env, w.seed);
      if (rock === 'granite' || rock === 'slate') expect(w.body.regime).toBe('plates');
      if (rock === 'limestone') expect(hasWater(w.env)).toBe(true);
      if (rock === 'sandstone') expect(w.env.atmosphere.pressure).toBeGreaterThanOrEqual(0.003);
    }
  });

  it('has no stone pillars on an airless world: nothing carved them', () => {
    for (const w of worlds.filter((w) => w.env.atmosphere.pressure < 0.003)) expect(variantOf(w.env, w.seed)).not.toBe('pillars');
  });
});

describe('the spin', () => {
  it('is its own, apart from the game day: most worlds 10 to 60 hours, a locked one its year, a giant\'s moon its orbit', () => {
    for (const w of worlds) {
      expect(w.body.dayHours).toBeGreaterThan(0);
      if (w.system.orbit.locked) expect(w.body.dayHours).toBeCloseTo(w.system.orbit.periodDays * 24, -1);
    }
    const free = worlds.filter((w) => !w.system.orbit.locked && !w.system.giant).map((w) => w.body.dayHours);
    expect(free.filter((h) => h >= 10 && h <= 60).length / free.length).toBeGreaterThan(0.9);
    expect(spinOf(5, false, 365, 'very close').hours).toBeLessThanOrEqual(96);
  });
});

describe('the air cooling with height', () => {
  it("is Earth's 6.5 °C a km under Earth's air and gravity, gentler under a low gravity, none without air", () => {
    const earth: Environment = { biome: 'forest', detail: 0.6, mount: 'ramp', ...seededWorld(3, 'forest'), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };
    expect(lapseRate(earth, 1)).toBeCloseTo(6.5, 0);
    expect(lapseRate(earth, 0.38)).toBeLessThan(3);
    expect(lapseRate({ ...earth, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }, 1)).toBe(0);
  });
});

describe('the land of the whole globe', () => {
  it('stands as high as 1 over g: Mars some 24 km, Earth some 9', () => {
    expect(peakHeight(1)).toBeCloseTo(9, 0);
    expect(peakHeight(0.38)).toBeGreaterThan(22);
  });

  it('is its own on every world (its noise salted by its seed), its sea a result of its water', () => {
    const lands = worlds.slice(0, 200).map((w) => globeLand(w.env, w.seed, w.body, w.system.star.age));
    expect(new Set(lands.map((l) => l.salt)).size).toBeGreaterThan(190);
    for (const [i, l] of lands.entries()) {
      expect(l.sea).toBeGreaterThanOrEqual(0);
      expect(l.sea).toBeLessThanOrEqual(1);
      if (!hasWater(worlds[i]!.env) && l.regime !== 'ice') expect(l.sea).toBe(0);
    }
    const wet = lands.filter((l) => l.regime === 'plates').map((l) => l.sea).sort((a, b) => a - b);
    const middle = wet[Math.floor(wet.length / 2)]!;
    expect(middle).toBeGreaterThan(0.4);
    expect(middle).toBeLessThan(0.85);
  });
});

describe("the gate's warmth", () => {
  it('spreads from the equator to the poles as the tilt makes it: even at 54°, the poles warmest past it', () => {
    const env: Environment = { biome: 'forest', detail: 0.6, mount: 'ramp', ...seededWorld(3, 'forest') };
    const at = (latitude: number, tilt: number) => gateTemperature({ ...env, day: { ...env.day, latitude } }, tilt);
    expect(at(0, 23.44) - at(70, 23.44)).toBeGreaterThan(20);
    expect(Math.abs(at(0, 54.7) - at(70, 54.7))).toBeLessThan(1);
    expect(at(70, 85)).toBeGreaterThan(at(0, 85));
  });

  it('reads the planet\'s own tilt where its system is known', () => {
    for (const w of worlds.slice(0, 50)) expect(w.system.orbit.tilt).toBeGreaterThanOrEqual(0);
    expect(planetBody(worlds[0]!.env, worlds[0]!.seed).regime).toBe(worlds[0]!.body.regime);
  });
});

describe('its water set by hand (the 3D planet viewer)', () => {
  it('fills more of its land the more of it there is, the same as drawn when it is its own', () => {
    const wet = worlds.filter((w) => w.body.regime === 'plates').slice(0, 20);
    for (const w of wet) {
      const own = globeLand(w.env, w.seed, w.body, w.system.star.age);
      expect(globeLand(w.env, w.seed, w.body, w.system.star.age, undefined)).toEqual(own);
      const less = globeLand(w.env, w.seed, w.body, w.system.star.age, 0.5);
      const more = globeLand(w.env, w.seed, w.body, w.system.star.age, 8);
      expect(less.sea).toBeLessThan(more.sea);
      expect(globeLand(w.env, w.seed, w.body, w.system.star.age, 0).sea).toBe(0);
    }
  });
});
