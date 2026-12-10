// How violent a world's weather gets (weather.ts stormPower), and the seasons turning into one another (calendar.ts).
import { describe, expect, it } from 'vitest';
import { BIOMES, STORM_POWER, galeFactor, lightningAt, nextLightning, rainRate, seasonNow, seasonTurn, seededPlanet, stormPower, systemMs, turnMs, weatherAt, windAt, windSpeed, yearOf, type Environment, type Weather } from '../src/index.js';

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
    expect(fierce.length).toBeGreaterThan(1.6 * mild.length);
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

describe('the weather from one moment to the next', () => {
  const parts = (w: Weather) => ({ cover: w.cover, rain: w.rain, snow: w.snow, fog: w.fog, dust: w.dust, ash: w.ash, wind: w.wind, dark: w.dark, lightning: w.lightning, hail: w.hail, anvil: w.anvil, ...w.layers });
  // Two worlds of every biome.
  const some = BIOMES.flatMap((biome) => worlds.filter((w) => w.env.biome === biome).slice(0, 2));

  it('changes over a minute or two, never at once, in every biome', () => {
    // Each part's biggest step anywhere, and where (an expect for each part at each step was most of the time).
    const worst = new Map<string, { by: number; at: string }>();
    const step = (k: string, by: number, at: string) => {
      const was = worst.get(k)?.by ?? 0;
      if (!(by <= was) && !Number.isNaN(was)) worst.set(k, { by, at });
    };
    for (const { env, seed } of some) {
      let last = weatherAt(env, seed, 1.8e12);
      for (let t = 5000; t < Math.min(3_600_000, systemMs(env)); t += 5000) {
        const w = weatherAt(env, seed, 1.8e12 + t);
        const was = parts(last);
        for (const [k, v] of Object.entries(parts(w))) step(k, Math.abs(v - was[k as keyof typeof was]), `${env.biome} ${seed} ${k}`);
        step('temperature', Math.abs(w.temperature - last.temperature), `${env.biome} ${seed}`);
        last = w;
      }
    }
    expect(worst.size).toBeGreaterThan(1);
    for (const [k, { by, at }] of worst) expect(by, at).toBeLessThan(k === 'temperature' ? 1 : 0.14);
  }, 60_000);

  it('holds together: rain only from a closed sky, lightning in the rain, dust in a dry wind, snow in the cold', () => {
    for (const { env, seed } of some) {
      for (let t = 0; t < 2 * systemMs(env); t += 180_000) {
        const w = weatherAt(env, seed, 1.8e12 + t);
        const at = `${env.biome} ${seed} ${t}`;
        if (w.rain + w.snow > 0.1) {
          expect(w.cover, at).toBeGreaterThan(0.75);
          expect(w.layers.low, at).toBeGreaterThan(0.55);
          expect(w.dust, at).toBeLessThan(0.3);
        }
        if (w.lightning > 0.1) expect(w.rain + w.snow, at).toBeGreaterThan(0.15);
        if (w.hail > 0.1) expect(w.temperature, at).toBeLessThan(38);
        if (w.snow > 0.1) expect(w.temperature, at).toBeLessThan(3);
        if (w.rain > 0.1 && w.liquid === 'water') expect(w.temperature, at).toBeGreaterThan(-3);
        if (w.fog > 0.5) expect(windSpeed(w.wind, w.power), at).toBeLessThan(10);
      }
    }
  }, 60_000);

  it('leaves a storm’s anvil overhead for a while as it moves off, not before it nor on a fair day', () => {
    const { env, seed } = worlds.find((w) => w.env.biome === 'jungle' && w.env.day.locked === undefined)!;
    const all = Array.from({ length: 6000 }, (_, i) => weatherAt(env, seed, 1.8e12 + i * 60_000));
    const under = all.flatMap((w, i) => (w.anvil > 0.5 ? [i] : []));
    expect(under.length).toBeGreaterThan(10);
    expect(under.length).toBeLessThan(0.25 * all.length);
    // The sky was closed within the hours before, and is opening.
    const spell = Math.round(systemMs(env) / 60_000 / 4);
    const wetter = under.filter((i) => i >= spell && Math.max(...all.slice(i - spell, i).map((w) => w.rain)) > all[i]!.rain);
    expect(wetter.length).toBeGreaterThan(0.8 * under.filter((i) => i >= spell).length);
    for (const w of all) if (w.cover < 0.1) expect(w.anvil).toBeLessThan(0.1);
  });

  it('is cooler under the rain than before it, most in a storm', () => {
    const { env, seed } = worlds.find((w) => w.env.biome === 'jungle')!;
    const all = Array.from({ length: 2000 }, (_, i) => weatherAt(env, seed, 1.8e12 + i * 60_000));
    const mean = (list: Weather[]) => list.reduce((sum, w) => sum + w.temperature, 0) / list.length;
    const dry = mean(all.filter((w) => w.rain < 0.02));
    expect(mean(all.filter((w) => w.rain > 0.5))).toBeLessThan(dry - 1);
  });
});
