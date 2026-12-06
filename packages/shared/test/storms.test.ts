// How violent a world's weather gets (weather.ts stormPower), and the seasons turning into one another (calendar.ts).
import { describe, expect, it } from 'vitest';
import { STORM_POWER, galeFactor, groundAfter, groundWetness, letsWaterStand, lightningAt, nextLightning, rainRate, seasonNow, seasonTurn, seededPlanet, stormPower, tearsWater, turnMs, weatherAt, windAt, windSpeed, yearOf, type Environment, type Ground } from '../src/index.js';

const worlds = Array.from({ length: 3000 }, (_, i) => ({ seed: i + 1, env: seededPlanet(i + 1) })).filter((w) => w.env.atmosphere.pressure > 0.05);

describe('how violent a world’s weather is', () => {
  it('is ordinary on most worlds, far stronger on a few, the same each time it is asked', () => {
    const powers = worlds.map((w) => stormPower(w.env, w.seed)).sort((a, b) => a - b);
    const at = (q: number) => powers[Math.floor(q * (powers.length - 1))]!;
    expect(at(0)).toBeGreaterThanOrEqual(STORM_POWER[0]);
    expect(at(1)).toBeLessThanOrEqual(STORM_POWER[1]);
    expect(at(0.5)).toBeGreaterThan(0.6);
    expect(at(0.5)).toBeLessThan(1.6);
    expect(at(0.9)).toBeGreaterThan(2);
    expect(at(0.99)).toBeGreaterThan(3.5);
    const { env, seed } = worlds[7]!;
    expect(stormPower({ ...env }, seed)).toBe(stormPower(env, seed));
  });

  it('feeds on the water and the warmth of the air', () => {
    const { env } = worlds.find((w) => w.env.biome === 'jungle')!;
    const with_ = (h2o: number): Environment => ({ ...env, atmosphere: { ...env.atmosphere, gases: { ...env.atmosphere.gases, h2o } } });
    const mean = (h2o: number) => [1, 2, 3, 4, 5, 6, 7, 8].reduce((sum, seed) => sum + stormPower(with_(h2o), seed), 0);
    expect(mean(0.03)).toBeGreaterThan(1.3 * mean(0.004));
  });

  it('rains a few millimetres an hour in a steady rain, some 70 in an ordinary storm, over 200 in the most violent', () => {
    const rain = (r: number, lightning = 0, power = 1) => rainRate({ rain: r, snow: 0, lightning, power });
    expect(rain(0)).toBe(0);
    expect(rain(0.2)).toBeLessThan(1);
    expect(rain(0.8)).toBeGreaterThan(5);
    expect(rain(0.8)).toBeLessThan(15);
    expect(rain(1, 1)).toBeGreaterThan(60);
    expect(rain(1, 1)).toBeLessThan(90);
    expect(rain(1, 1, 5)).toBeGreaterThan(220);
    expect(rain(0.5, 0, 3)).toBeGreaterThan(rain(0.5));
  });

  it('blows harder only in its gales: a fair day’s breeze is the same everywhere', () => {
    expect(windSpeed(0.2, 5)).toBeCloseTo(windSpeed(0.2), 6);
    expect(windSpeed(1)).toBeCloseTo(22, 0);
    expect(windSpeed(1, 5)).toBeGreaterThan(45);
    expect(windSpeed(1, 0.4)).toBeLessThan(windSpeed(1));
    expect(galeFactor(1, 1)).toBe(1);
    const { env, seed } = worlds.find((w) => stormPower(w.env, w.seed) > 3)!;
    const w = { ...weatherAt(env, seed, 0, 'storm'), wind: 1 };
    expect(windAt(env, seed, 0, w).mean).toBeGreaterThan(windAt(env, seed, 0, { ...w, power: 1 }).mean);
  });

  it('flashes oftener where storms are violent, never twice within 900 ms', () => {
    const { env, seed } = worlds[3]!;
    const flashes = (power: number) => {
      const at: number[] = [];
      for (let t = 0; t < 1_200_000; ) {
        const next = nextLightning(env, seed, t, 1, power);
        if (next === null) t += 29_000;
        else (at.push(next), (t = next));
      }
      return at;
    };
    const [mild, fierce] = [flashes(1), flashes(5)];
    expect(fierce.length).toBeGreaterThan(1.8 * mild.length);
    for (const list of [mild, fierce]) for (let i = 1; i < list.length; i++) expect(list[i]! - list[i - 1]!).toBeGreaterThanOrEqual(900);
    expect(lightningAt(env, seed, fierce[0]! + 1, 1, 5).brightness).toBeGreaterThan(0.9);
  });
});

describe('the seasons turning', () => {
  const { env, seed } = worlds.find((w) => w.env.biome === 'forest' && w.env.day.locked === undefined && yearOf(w.env, w.seed).tilt > 15 && seasonNow(w.env, w.seed, 0) !== null)!;
  const year = yearOf(env, seed).hours * 3_600_000;

  it('takes a few of the planet’s days, the new look coming in smoothly from none to all of it', () => {
    expect(turnMs(env, seed)).toBeLessThanOrEqual(year / 20 + 1);
    let turning = 0;
    let last = seasonTurn(env, seed, 0);
    const step = year / 6000;
    for (let t = step; t < year; t += step) {
      const now = seasonTurn(env, seed, t);
      expect(now.share).toBeGreaterThanOrEqual(0);
      expect(now.share).toBeLessThanOrEqual(1);
      // What shows never jumps: the old look's share plus the new one's, season by season.
      const shows = (s: typeof now, season: typeof now.to) => (s.from === season ? 1 - s.share : 0) + (s.to === season ? s.share : 0);
      for (const season of ['spring', 'summer', 'autumn', 'winter'] as const) expect(Math.abs(shows(now, season) - shows(last, season))).toBeLessThan(0.2);
      if (now.from !== now.to && now.share > 0 && now.share < 1) turning++;
      last = now;
    }
    expect(turning).toBeGreaterThan(0);
  });
});

describe('the hail on the ground', () => {
  const env: Environment = { ...worlds.find((w) => w.env.biome === 'forest')!.env };
  const bare: Ground = { wet: 0, puddles: 0, snow: 0, hail: 0, flood: 0, filled: 0, blown: false };
  const weather = { rain: 0, snow: 0, fog: 0, wind: 0.2, hail: 0, temperature: 15, power: 1 };
  const after = (g: Ground, w: Partial<typeof weather>, spells: number) => {
    for (let t = 0; t < spells; t += 0.02) g = groundAfter(g, env, 1, { ...weather, ...w }, 0.02);
    return g;
  };

  it('gathers while it hails, melts into puddles in the warmth, and they dry up in their turn', () => {
    const hailed = after(bare, { hail: 0.8 }, 0.3);
    expect(hailed.hail).toBeGreaterThan(0.9);
    const melting = after(hailed, {}, 1.5);
    expect(melting.hail).toBeLessThan(0.3);
    expect(melting.puddles).toBeGreaterThan(0.2);
    expect(melting.wet).toBeGreaterThan(0.4);
    const dry = after(melting, {}, 12);
    expect(dry.hail).toBeLessThan(0.01);
    expect(dry.puddles).toBeLessThan(0.02);
    expect(dry.wet).toBeLessThan(0.02);
    // Faster the warmer, and in the rain.
    expect(after(hailed, { temperature: 28 }, 0.5).hail).toBeLessThan(after(hailed, { temperature: 8 }, 0.5).hail);
    expect(after(hailed, { rain: 0.6 }, 0.5).hail).toBeLessThan(after(hailed, {}, 0.5).hail);
  });

  it('stays in a frost, and so do the puddles, frozen; a thaw lets them go', () => {
    const melting = after(after(bare, { hail: 0.8 }, 0.3), {}, 0.8);
    const frozen = after(melting, { temperature: -10 }, 6);
    expect(frozen.hail).toBeGreaterThan(0.6 * melting.hail);
    expect(frozen.puddles).toBeGreaterThan(0.75 * melting.puddles);
    expect(after(frozen, {}, 10).puddles).toBeLessThan(0.05);
    // Ice isn't blown away, water is.
    expect(after(melting, { wind: 1, power: 5, temperature: -10 }, 0.1)).toMatchObject({ blown: false });
    expect(after(melting, { wind: 1, power: 5 }, 0.1)).toMatchObject({ blown: true, puddles: 0 });
  });

  it('leaves the puddles a hurricane blew away empty until the wind has calmed and it rains again', () => {
    const rained = after(bare, { rain: 0.8 }, 2);
    expect(rained.puddles).toBeGreaterThan(0.8);
    const storm = { rain: 1, wind: 1, power: 4 };
    expect(tearsWater(storm)).toBe(true);
    const blown = after(rained, storm, 0.5);
    expect([blown.puddles, blown.blown]).toEqual([0, true]);
    expect(blown.filled).toBeGreaterThan(0.8);
    // The gale after it: too strong still for water to stand.
    const gale = { rain: 1, wind: 0.65, power: 1 };
    expect([tearsWater(gale), letsWaterStand(gale)]).toEqual([false, false]);
    expect(after(blown, gale, 1).puddles).toBe(0);
    expect(after(blown, {}, 1)).toMatchObject({ blown: false, puddles: 0 });
    expect(after(blown, { rain: 0.8 }, 1).puddles).toBeGreaterThan(0.5);
    // A flood is too deep to go.
    expect(after(rained, { ...storm }, 4).flood).toBeGreaterThan(0.2);
  });

  it('lies after a hailstorm on a world that has them, gone in fair weather', () => {
    const seen = worlds.slice(0, 60).map((w) => Math.max(...Array.from({ length: 60 }, (_, i) => groundWetness(w.env, w.seed, 1.8e12 + i * 600_000).hail)));
    expect(seen.some((h) => h > 0.5)).toBe(true);
    expect(seen.some((h) => h === 0)).toBe(true);
  }, 20_000);
});
