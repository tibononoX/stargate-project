// Play in 3D's star map's clock (src/tuner/camera/maps/mapSpeeds.ts), counted from real life as its world's is (the owner, 2026-12-17), and its cards' rounds and days.
import { seededPlanet, starSystem, systemBodies } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { REAL } from '../src/tuner/camera/dayClock.ts';
import { bodyCard } from '../src/tuner/camera/lightWords.ts';
import { fromNow, runOn, speedsOf, speedWords } from '../src/tuner/camera/maps/mapSpeeds.ts';
import { modelOf } from '../src/lib/starMapScene.ts';

const T0 = 1.8e12;
const maps = [3000, 7, 13].map((seed) => {
  const env = seededPlanet(seed);
  return systemBodies(starSystem(env, seed), env, seed);
});

describe("the star map's clock in Play in 3D", () => {
  it("runs at so much real time a second, whatever its world's clock does; live, with it", () => {
    for (const clock of [0, REAL, 60 * REAL]) {
      let [offset, live] = [0, 0];
      for (let i = 0; i < 100; i++) [offset, live] = [runOn(offset, 3600, 10, 10 * clock), runOn(live, 1, 10, 10 * clock)];
      // (A second at an hour a second: its moment an hour of life on.)
      expect((offset + 1000 * clock) / REAL).toBeCloseTo(3_600_000, 3);
      expect(live).toBe(0);
    }
    expect(fromNow(3_600_000 * REAL)).toBe('In 1 h');
    expect(fromNow(0)).toBe('Now');
  });

  it('offers each way, up to its slowest planet going round in some seconds, said in words', () => {
    for (const map of maps) {
      const { layout } = modelOf(map, T0);
      const speeds = speedsOf(layout);
      expect(speeds).toEqual([...speeds].sort((a, b) => a - b));
      expect(speeds).toContain(1);
      expect(speeds[0]).toBe(-speeds.at(-1)!);
      const slowest = Math.max(...layout.items.filter((i) => i.body.role === 'planet').map((i) => i.body.orbit!.hours * 60 * 3600));
      expect(slowest / speeds.at(-1)!).toBeGreaterThanOrEqual(4);
      expect(slowest / speeds.at(-1)!).toBeLessThan(45);
    }
    expect([1, 0, 3600, -10 * 365.25 * 86_400, 365.25 * 86_400].map(speedWords)).toEqual(['Live', 'Stopped', '1 h a second', 'Back 10 years a second', '1 year a second']);
  });

  it('says on its cards how long a day and a round take in life, nothing "in the game"', () => {
    for (const map of maps) {
      for (const id of map.byId.keys()) for (const { value } of bodyCard(map, id, T0).rows) expect(value).not.toContain('in the game');
      const day = bodyCard(map, map.gate.id, T0).rows.find((r) => r.label === 'Its day')!.value;
      if (map.env.day.locked === undefined && map.env.day.minutes < 48) expect(parseFloat(day)).toBeCloseTo(map.env.day.minutes, 0);
    }
  });
});
