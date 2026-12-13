// A planet's map (src/tuner/camera/globeMap.ts, docs/TERRAIN_RULES.md): its plates, seas and climates from its own data, still; the gate placed on it.
import { describe, expect, it } from 'vitest';
import { seededPlanet, seededRandom, starSystem } from '@stargate/shared';
import { CHANNELS, faceWay, globeMap, globeSteps, mapAt, onMap, toMap, wayFace, type GlobeMap, type V3 } from '../src/tuner/camera/globeMap.ts';
import { dangersOf, drawnOf, placeGate } from '../src/tuner/camera/place.ts';

const maps = new Map<number, GlobeMap>();
/** A world's map, small, made once. */
function mapOf(seed: number) {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  if (!maps.has(seed)) maps.set(seed, globeMap(env, seed, system.planet, system.star.age, 48));
  return { env, system, body: system.planet, map: maps.get(seed)! };
}
const cells = (map: GlobeMap) => Array.from({ length: map.cells.length / CHANNELS }, (_, c) => Array.from(map.cells.subarray(c * CHANNELS, (c + 1) * CHANNELS)));
const dot = (a: readonly number[], b: readonly number[]) => a.reduce((s, v, i) => s + v * b[i]!, 0);

describe('a planet’s map', () => {
  it('lays its cells out as a cube map does, and finds them again', () => {
    for (let f = 0; f < 6; f++)
      for (const [s, t] of [[0.1, 0.2], [0.5, 0.5], [0.93, 0.61]]) {
        const [face, s2, t2] = wayFace(faceWay(f, s!, t!));
        expect([face, s2, t2].map((v) => Number(v.toFixed(6)))).toEqual([f, s, t]);
      }
  });

  it('draws its plates’ count, centres and weights on stream 2002, each one’s pole of motion on 2003: a draw added to one never moves the other', () => {
    const seed = 3000;
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    const { steps } = globeSteps(env, seed, system.planet, system.star.age, 16);
    const [centres, poles] = [seededRandom(seed, 2002), seededRandom(seed, 2003)];
    const sphere = (r: () => number) => {
      const z = 2 * r() - 1;
      const a = 2 * Math.PI * r();
      return [Math.sqrt(1 - z * z) * Math.cos(a), z, Math.sqrt(1 - z * z) * Math.sin(a)];
    };
    // (Stream 2002's first draw is its land's noise's salt, geology.ts globeLand; its second the plates' count.)
    centres();
    const majors = Math.min(16, Math.max(3, Math.round(7 * system.planet.radius ** 2 * (0.7 + 0.7 * centres()))));
    expect(steps.plates).toHaveLength(2 * majors);
    steps.plates.forEach((p, i) => {
      expect(p.at).toEqual(sphere(centres));
      if (i < majors) centres();
      const pole = sphere(poles);
      const speed = 0.5 + poles();
      expect(p.spin).toEqual(pole.map((c) => c * speed));
    });
  });

  it('is the same every time, for everyone', () => {
    const { env, body } = mapOf(3000);
    const again = globeMap(env, 3000, body, starSystem(env, 3000).star.age, 48);
    expect(again.cells).toEqual(maps.get(3000)!.cells);
  });

  it('has as much sea as its water fills, more where its seas stand high for now, less where they stand low, and none on a dry world', () => {
    const phases = [3000, 78, 68, 261].map((seed) => {
      const { map } = mapOf(seed);
      const all = cells(map);
      // (Its continents' low middles flooded, or the inner part of its shelves laid bare: TERRAIN_RULES 2.14.)
      const more = all.filter((c) => c[0]! <= 0).length / all.length - map.land.sea;
      const { longSea } = map.history;
      if (longSea === 0) expect(Math.abs(more), String(seed)).toBeLessThan(0.03);
      else expect(more * Math.sign(longSea), String(seed)).toBeGreaterThan(0.01);
      expect(Math.abs(more), String(seed)).toBeLessThan(0.16);
      return Math.sign(longSea);
    });
    expect(new Set(phases).size).toBe(3);
    // (A dead, dry world: land all over.)
    const { map } = mapOf(161);
    expect(cells(map).every((c) => c[0]! >= 0)).toBe(true);
  });

  it('raises ranges where its plates meet, as high as its gravity lets them, and deep ocean floors', () => {
    const { map } = mapOf(3000);
    const all = cells(map);
    const highest = Math.max(...all.map((c) => c[0]!));
    expect(highest).toBeGreaterThan(map.land.peak * 0.5);
    expect(highest).toBeLessThan(map.land.peak * 2);
    expect(all.filter((c) => c[3]! > 0.5).length).toBeGreaterThan(10);
    expect(Math.min(...all.map((c) => c[0]!))).toBeLessThan(-3000);
  });

  it('is warm at its equator and cold at its poles, cooler up its mountains, rainy at its equator and dry in its deserts’ belt', () => {
    const { map } = mapOf(78);
    const at = (lat: number) => mapAt(map.cells, map.size, [Math.cos((lat * Math.PI) / 180), Math.sin((lat * Math.PI) / 180), 0]);
    const lows = (lat: number) => {
      const row = Array.from({ length: 72 }, (_, i) => {
        const a = (i / 72) * 2 * Math.PI;
        const r = Math.cos((lat * Math.PI) / 180);
        return mapAt(map.cells, map.size, [r * Math.cos(a), Math.sin((lat * Math.PI) / 180), r * Math.sin(a)]);
      });
      return { warmth: row.reduce((s, c) => s + c[1]!, 0) / row.length, rain: row.reduce((s, c) => s + c[2]!, 0) / row.length };
    };
    expect(lows(0).warmth).toBeGreaterThan(lows(70).warmth + 15);
    expect(lows(0).rain).toBeGreaterThan(lows(28).rain * 1.5);
    expect(at(0)[1]).toBeDefined();
    // Higher, colder: by its own lapse rate.
    const all = cells(map).filter((c) => c[0]! > 0);
    const [low, high] = [all.filter((c) => c[0]! < 300), all.filter((c) => c[0]! > 2500)];
    if (high.length) expect(Math.min(...high.map((c) => c[1]!))).toBeLessThan(Math.max(...low.map((c) => c[1]!)));
  });

  it("turns the gate's land onto the map where its gate stands: a turn, its up the place, the pole its sky turns about the map's", () => {
    for (const seed of [3000, 68, 99]) {
      const { env, system, map } = mapOf(seed);
      const place = placeGate(map, env, seed, system.planet.gravity, dangersOf(env, system), drawnOf(map));
      const turn = toMap(place, place.latitude);
      // Its ways: a turn, the gate's up its place.
      const columns = [0, 1, 2].map((i) => turn.slice(i * 3, i * 3 + 3));
      for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) expect(dot(columns[i]!, columns[j]!)).toBeCloseTo(i === j ? 1 : 0, 6);
      onMap(turn, [0, 1, 0]).forEach((v, i) => expect(v).toBeCloseTo(place.up[i]!, 6));
      // The pole the sky turns its stars about (glSky360.ts: below the horizon in front, turned with the view), the map's.
      const lat = (Math.abs(place.latitude) * Math.PI) / 180;
      const f = place.facing;
      const pole: V3 = [-Math.sin(f) * Math.cos(lat), -Math.sin(lat), -Math.cos(f) * Math.cos(lat)];
      onMap(turn, pole).forEach((v, i) => expect(v).toBeCloseTo([0, place.latitude < 0 ? 1 : -1, 0][i]!, 6));
    }
  });
});
