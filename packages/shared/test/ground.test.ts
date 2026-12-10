// What lies on the ground (ground.ts): hail, snow, water and its ice by the sun, the warmth, the wind and the air.
import { describe, expect, it } from 'vitest';
import { BARE_GROUND, groundAfter, groundHeat, groundWetness, letsWaterStand, seededPlanet, spellMs, sunlightOn, tearsWater, type Environment, type Ground, type GroundMoment } from '../src/index.js';

const worlds = Array.from({ length: 400 }, (_, i) => ({ seed: i + 1, env: seededPlanet(i + 1) }));
const env: Environment = { ...worlds.find((w) => w.env.biome === 'forest')!.env };
const fair: GroundMoment = { rain: 0, snow: 0, fog: 0, wind: 0.2, hail: 0, temperature: 15, power: 1, cover: 0.2 };
/** The ground some of the planet's hours later, in a moment's weather that lasts. */
const after = (g: Ground, m: Partial<GroundMoment>, hours: number, on = env) => {
  const steps = Math.max(1, Math.round(hours * 8));
  for (let i = 0; i < steps; i++) g = groundAfter(g, on, 1, { ...fair, ...m }, hours / steps / 8);
  return g;
};
const hailed = after(BARE_GROUND, { hail: 0.8, rain: 0.8, lightning: 0.9, wind: 0.6, cover: 1 }, 1.5);
const SUN = { sunlight: 700 };

describe('the sunlight on the ground', () => {
  it('is as much as the star, its height, the air and the clouds let through', () => {
    const at = (altitude: number, w: Parameters<typeof sunlightOn>[1] = {}) => sunlightOn(env, w, altitude);
    expect(at(-2)).toBe(0);
    expect(at(60)).toBeGreaterThan(3 * at(12));
    // A whole overcast takes three quarters of it, a few clouds next to nothing.
    expect(at(60, { cover: 1 }) / at(60)).toBeCloseTo(0.25, 2);
    expect(at(60, { cover: 0.3 }) / at(60)).toBeGreaterThan(0.95);
    expect(at(60, { dust: 0.8 })).toBeLessThan(0.6 * at(60));
    expect(at(60, { eclipse: 1 })).toBe(0);
    expect(sunlightOn({ ...env, star: { ...env.star, insolation: env.star.insolation / 2 } }, {}, 60)).toBeCloseTo(at(60) / 2, 6);
  });
});

describe('the heat the ground trades', () => {
  it('melts hail sooner than snow, which sends the sunlight back; the wind and a warm rain bring more', () => {
    const sunny = groundHeat(env, { ...fair, ...SUN });
    expect(sunny.hail).toBeGreaterThan(sunny.snow + 200);
    expect(groundHeat(env, { ...fair, wind: 0.8 }).hail).toBeGreaterThan(1.5 * groundHeat(env, fair).hail);
    expect(groundHeat(env, { ...fair, rain: 0.8 }).hail).toBeGreaterThan(groundHeat(env, { ...fair, cover: 1 }).hail);
  });

  it('freezes water in a clear still night a little above freezing, not under clouds', () => {
    const night = { ...fair, temperature: 1.5, wind: 0.03 };
    expect(groundHeat(env, { ...night, cover: 0 }).water).toBeLessThan(0);
    expect(groundHeat(env, { ...night, cover: 1 }).water).toBeGreaterThan(0);
  });

  it('dries water faster in a warm, windy, dry or thin air, hardly in the rain; boils it where the air is too thin', () => {
    const dries = (m: Partial<GroundMoment>, on = env) => groundHeat(on, { ...fair, ...m }).dries;
    const thin = (pressure: number): Environment => ({ ...env, atmosphere: { ...env.atmosphere, pressure } });
    expect(dries({ temperature: 30 })).toBeGreaterThan(2 * dries({}));
    expect(dries({ wind: 0.7 })).toBeGreaterThan(1.5 * dries({}));
    expect(dries(SUN)).toBeGreaterThan(dries({}) + 0.3);
    expect(dries({ rain: 0.5 })).toBeLessThan(0.15 * dries({}));
    expect(dries({}, thin(0.1))).toBeGreaterThan(dries({}));
    // (Water at 15 °C boils below 17 mbar.)
    expect(dries({}, thin(0.012))).toBeGreaterThan(5 * dries({}, thin(0.1)));
  });

  it('is bare and dry, never without an answer, on a world hotter than water can be (a ground of NaN was drawn black)', () => {
    const oven: Environment = { ...env, atmosphere: { ...env.atmosphere, pressure: 42 } };
    for (const temperature of [360, 380, 600, 1200]) {
      for (const v of Object.values(groundHeat(oven, { ...fair, temperature }))) expect(v, `${temperature}`).toSatisfy(Number.isFinite);
      expect(after({ ...BARE_GROUND, wet: 1, puddles: 1, filled: 1, snow: 1, hail: 1 }, { temperature }, 8, oven), `${temperature}`).toEqual(BARE_GROUND);
    }
  });
});

describe('the hail on the ground', () => {
  it('gathers while it hails, then melts over hours: in the sun soonest, under clouds later, hardly in a cold clear night', () => {
    expect(hailed.hail).toBeGreaterThan(0.4);
    const left = (m: Partial<GroundMoment>, hours: number) => after(hailed, m, hours).hail;
    expect(left(SUN, 1)).toBeGreaterThan(0.1);
    expect(left(SUN, 6)).toBe(0);
    expect(left({ cover: 1, sunlight: 150 }, 3)).toBeGreaterThan(1.3 * left(SUN, 3));
    expect(left({ temperature: 2, cover: 0, wind: 0.1 }, 8)).toBeGreaterThan(0.7 * hailed.hail);
    expect(left({ temperature: 28 }, 2)).toBeLessThan(left({ temperature: 10 }, 2));
    expect(left({ temperature: -10 }, 48)).toBeGreaterThan(0.6 * hailed.hail);
  });

  it('melts into puddles, which dry up in their turn', () => {
    const dry = { ...hailed, puddles: 0, filled: 0, wet: 0 };
    const melted = after(dry, SUN, 4);
    expect(melted.puddles).toBeGreaterThan(0.1);
    expect(melted.wet).toBeGreaterThan(0.3);
    const gone = after(melted, SUN, 24);
    expect([gone.hail, gone.puddles, gone.wet]).toEqual([0, 0, 0]);
  });

  it('never comes or goes at once, on any world, nor does the snow, the ice or the water', () => {
    const seen = { hail: 0, snow: 0 };
    // Each one's biggest step anywhere, and where (an expect at each step was most of the time).
    const steps = { hail: { most: 0, at: '' }, snow: { most: 0, at: '' }, ice: { most: 0, at: '' }, water: { most: 0, at: '' } };
    const step = (k: keyof typeof steps, by: number, seed: number, t: number) => {
      if (!(by <= steps[k].most) && !Number.isNaN(steps[k].most)) steps[k] = { most: by, at: `${k} ${seed} at ${t}` };
    };
    for (const { env: on, seed } of worlds.filter((w) => !['undersea', 'cavern', 'icecave'].includes(w.env.biome)).slice(0, 24)) {
      let last = groundWetness(on, seed, 1.8e12);
      for (let t = 5000; t < 4 * 3_600_000; t += 5000) {
        const g = groundWetness(on, seed, 1.8e12 + t);
        step('hail', Math.abs(g.hail - last.hail), seed, t);
        step('snow', Math.abs(g.snow - last.snow), seed, t);
        if (g.filled > 0.05) step('ice', Math.abs(g.ice - last.ice), seed, t);
        step('water', Math.abs(g.filled - last.filled), seed, t);
        seen.hail = Math.max(seen.hail, g.hail);
        seen.snow = Math.max(seen.snow, g.snow);
        last = g;
      }
    }
    // (In five seconds, up to twenty of the planet's minutes on the shortest day.)
    expect(steps.hail.most, steps.hail.at).toBeLessThan(0.25);
    expect(steps.snow.most, steps.snow.at).toBeLessThan(0.1);
    expect(steps.ice.most, steps.ice.at).toBeLessThan(0.15);
    expect(steps.water.most, steps.water.at).toBeLessThan(0.2);
    expect(seen.hail).toBeGreaterThan(0.4);
    expect(seen.snow).toBeGreaterThan(0.6);
  }, 60_000);

  it('is the same whoever asks: followed for hours, or worked out on arriving', () => {
    const { env: on, seed } = worlds.find((w) => w.env.biome === 'plains')!;
    const end = 1.8e12 + 9 * spellMs(on);
    for (let t = 1.8e12; t < end; t += 7000) groundWetness(on, seed, t);
    const followed = groundWetness(on, seed, end);
    const arrived = groundWetness({ ...on }, seed, end);
    for (const k of ['wet', 'puddles', 'ice', 'snow', 'hail', 'flood'] as const) expect(arrived[k], k).toBeCloseTo(followed[k], 1);
  });
});

describe('the water on the ground', () => {
  const rained = after(BARE_GROUND, { rain: 0.8, cover: 1 }, 16);

  it('freezes in the cold hour by hour, not at once, and thaws in the sun', () => {
    expect(rained.puddles).toBeGreaterThan(0.8);
    expect(rained.ice).toBe(0);
    const cold = { temperature: -7, cover: 0 };
    const [first, then] = [after(rained, cold, 0.5), after(rained, cold, 6)];
    expect(first.ice).toBeGreaterThan(0);
    expect(first.ice).toBeLessThan(0.5);
    expect(then.ice).toBe(1);
    // Frozen it stays, as full as it was.
    expect(after(then, cold, 48).puddles).toBeGreaterThan(0.85 * first.puddles);
    const thaw = after(then, { temperature: 5, sunlight: 400 }, 0.5);
    expect(thaw.ice).toBeLessThan(1);
    expect(thaw.ice).toBeGreaterThan(0.3);
    expect(after(then, { temperature: 5, sunlight: 400 }, 4).ice).toBe(0);
  });

  it('soaks at once into sand, stays in a swamp', () => {
    const left = (biome: Environment['biome']) => after(rained, {}, 4, { ...env, biome }).puddles;
    expect(left('beach')).toBeLessThan(0.3);
    expect(left('swamp')).toBeGreaterThan(left('forest'));
  });

  it('is blown away by a hurricane, and no puddle fills until the wind has calmed and it rains again; ice is fast', () => {
    const storm = { rain: 1, wind: 1, power: 4, cover: 1 };
    expect(tearsWater(storm)).toBe(true);
    const blown = after(rained, storm, 4);
    expect([blown.puddles, blown.blown]).toEqual([0, true]);
    expect(blown.filled).toBeGreaterThan(0.8);
    // The gale after it: too strong still for water to stand.
    const gale = { rain: 1, wind: 0.65, power: 1, cover: 1 };
    expect([tearsWater(gale), letsWaterStand(gale)]).toEqual([false, false]);
    expect(after(blown, gale, 8).puddles).toBe(0);
    expect(after(blown, {}, 8)).toMatchObject({ blown: false, puddles: 0 });
    expect(after(blown, { rain: 0.8, cover: 1 }, 8).puddles).toBeGreaterThan(0.5);
    // A flood is too deep to go.
    expect(after(rained, storm, 32).flood).toBeGreaterThan(0.2);
    const frozen = after(rained, { temperature: -10 }, 8);
    expect(after(frozen, { wind: 1, power: 5, temperature: -10 }, 1)).toMatchObject({ blown: false });
  });

  it('is a Titan’s methane where that rains: never ice', () => {
    expect(after(rained, { temperature: -180, liquid: 'methane' }, 24).ice).toBe(0);
  });
});
