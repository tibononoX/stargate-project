// A few worlds' maps against a stored copy (docs/TERRAIN_RULES.md section 9: "another compares it with a stored copy of a few worlds' maps, so a change
// that moves the land says so"; src/tuner/camera/mapDigest.ts). A change of the rules that is meant to move the land stores its copy anew:
//   npx.cmd vitest run web/test/terrainStored.test.ts -u
// and says in its commit which worlds moved and why. One that was not meant to has moved every player's world.
import { REGIMES } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { digestOf, sumOf, type MapDigest } from '../src/tuner/camera/mapDigest.ts';

/**
 * Every regime, small (32 cells a face; the game's first level is 96): the 3D world's own (plates), a giant's moon kneaded by its tides (plates,
 * more heat), an Io (lava everywhere), a lid that floods over, a still lid, a dead world, an ice crust; and one with one face for ever to its sun.
 */
const WORLDS = [3000, 114, 41, 6, 86, 161, 107, 66];
/** Each made once a file. */
const made = new Map<number, MapDigest>();
const first = (seed: number) => made.get(seed) ?? made.set(seed, digestOf(seed)).get(seed)!;

describe('a few worlds’ maps, against their stored copy', () => {
  it('sums a set of numbers as they are kept: another number, another sum', () => {
    expect(sumOf(new Float32Array([1, 2, 3]))).toBe(sumOf(new Float32Array([1, 2, 3])));
    expect(sumOf(new Float32Array([1, 2, 3]))).not.toBe(sumOf(new Float32Array([1, 2, 3.0000002])));
    expect(sumOf(new Float32Array([1, 2, 3]))).not.toBe(sumOf(new Float32Array([2, 1, 3])));
    expect(sumOf(new Float32Array(0))).toBe('811c9dc5');
  });

  it.each(WORLDS)('makes seed %i the same land as its stored copy', (seed) => {
    expect(first(seed)).toMatchSnapshot();
  });

  it('stores a world of every regime, each with land, and its volcanoes of its regime’s kind', () => {
    const regimes = WORLDS.map((seed) => first(seed).world.regime);
    expect(new Set(regimes)).toEqual(new Set(REGIMES));
    for (const seed of WORLDS) expect(first(seed).world['land, cells'], String(seed)).toBeGreaterThan(0);
    expect(first(3000).world.volcanoes).toMatch(/shield/);
    expect(first(41).world.volcanoes).toMatch(/^[0-9]+ patera$/);
    expect(first(86).world.volcanoes).toMatch(/giant/);
    expect(first(107).world.volcanoes).toBe('none');
    // Its finer levels' own things are in the copy: fans, lake districts and marks of deep time on some world at least, a tile of each.
    for (const name of ['a fan’s tile, level 3', 'a lake district’s tile, level 3', 'a mark of deep time’s tile, level 3'])
      expect(WORLDS.some((seed) => first(seed).world[name] !== 'none'), name).toBe(true);
  });
});
