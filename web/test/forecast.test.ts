// The weather to come (lib/forecast.ts): what it tells is what happens.
import { LORE_SEEDS, seededPlanet, skyClock, weatherAt } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { forecast, hasWeather, nextBad, span, weatherWords } from '../src/lib/forecast.ts';

const NOW = 1_765_150_000_000 + 12_345;
const worldOf = (name: string) => {
  const seed = LORE_SEEDS[name]![0]!;
  return { seed, env: seededPlanet(seed) };
};
const worlds = ['P4G-881', 'Hebridan', 'Langara', "Jamala's planet", 'KS7-535', 'Erebus', 'Chulak'].map((name) => ({ name, ...worldOf(name) }));

describe('the forecast', () => {
  it('starts with the weather there is now, each spell from the end of the one before it', () => {
    for (const { name, env, seed } of worlds) {
      const spells = forecast(env, seed, NOW);
      expect(spells[0]!.from, name).toBe(NOW);
      const now = weatherAt(env, seed, NOW);
      expect(spells[0]!.kind, name).toBe(now.kind);
      expect(spells[0]!.temperature, name).toBe(Math.round(now.temperature));
      expect(spells[0]!.night, name).toBe(skyClock(env, seed, NOW).sun.altitude < -2);
      expect(spells.length, name).toBeLessThanOrEqual(9);
      spells.slice(1).forEach((s, i) => {
        expect(s.from, name).toBe(spells[i]!.to);
        expect(s.kind, name).not.toBe(spells[i]!.kind);
      });
    }
  });

  it('comes true: minute by minute the weather told, but for what only passes through', () => {
    let right = 0;
    let all = 0;
    for (const { env, seed } of worlds)
      for (const s of forecast(env, seed, NOW)) {
        if (s.to === null) continue;
        for (let at = s.from; at < s.to; at += 60_000) {
          all++;
          if (weatherAt(env, seed, at).kind === s.kind) right++;
        }
      }
    expect(all).toBeGreaterThan(300);
    expect(right / all).toBeGreaterThan(0.85);
  });

  it('is not cluttered with weathers of a few minutes, storms aside', () => {
    for (const { name, env, seed } of worlds) {
      const spells = forecast(env, seed, NOW, 150, 99);
      spells.slice(1).forEach((s, i) => {
        if (s.to !== null && !s.bad && !spells[i]!.bad) expect(s.to - s.from, `${name}: ${s.words}`).toBeGreaterThanOrEqual(5 * 60_000);
      });
    }
  });

  it('never leaves a storm out, however short, nor makes one longer', () => {
    for (const { name, env, seed } of worlds) {
      const spells = forecast(env, seed, NOW, 150, 99);
      for (let m = 1; m <= 150; m++) {
        const at = Math.floor(NOW / 60_000) * 60_000 + m * 60_000;
        const told = spells.some((s) => s.kind === 'storm' && s.from <= at && (s.to === null || s.to > at));
        expect(told, `${name} +${m}`).toBe(weatherAt(env, seed, at).kind === 'storm');
      }
    }
  });

  it('finds the next bad weather, and none where there is no air', () => {
    const { env, seed } = worldOf('P4G-881');
    const next = nextBad(env, seed, NOW, 24)!;
    expect(next.bad).toBe(true);
    expect(next.from).toBeGreaterThanOrEqual(NOW);
    expect(weatherAt(env, seed, next.from).kind).toBe(next.kind);
    const bare = { ...env, atmosphere: { ...env.atmosphere, pressure: 0 } };
    expect(hasWeather(bare)).toBe(false);
    expect(nextBad(bare, seed, NOW)).toBeNull();
  });

  it("gives the planet's own time, but none where the sun never moves", () => {
    const { env, seed } = worldOf('Langara');
    expect(forecast(env, seed, NOW)[0]!.clock).toMatch(/^\d\d:\d\d$/);
    expect(forecast({ ...env, day: { ...env.day, locked: 40 } }, seed, NOW)[0]!.clock).toBeNull();
  });

  it('is told in plain words', () => {
    expect(weatherWords('storm', 10)).toBe('Thunderstorm');
    expect(weatherWords('storm', 40)).toBe('Violent thunderstorm');
    expect(weatherWords('rain', 40)).toBe('Rain');
    expect([span(20_000), span(12 * 60_000), span(65 * 60_000)]).toEqual(['under a minute', '12 min', '1 h 05']);
  });
});
