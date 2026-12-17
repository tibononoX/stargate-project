// The kept worlds' maps, whole: what web/test/terrainStored.test.ts keeps but sums of. Their first level, all their finer levels are made from, a few finer tiles.
import { seededPlanet, starSystem } from '@stargate/shared';
import { FACE, globePlan, levelSize, TILE, TILE_WATER, tileOf, type TileKey } from '../../../../web/src/tuner/camera/globeMap.ts';
import { digestOf } from '../../../../web/src/tuner/camera/mapDigest.ts';
import type { Out } from './out.ts';
import { given, planes } from './tiles.ts';

/** As the stored copy has it: small, its rules the same at any size. */
const SMALL = 32;

export function map(out: Out, seed: number, size = SMALL): void {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const { map, plan } = globePlan(env, seed, system.planet, system.star.age, size);
  const name = `maps/${seed}${size === SMALL ? '' : `-${size}`}`;
  out.parted(name, { map, plan });
  planes(out, name, plan, map);
  const keys: TileKey[] = [];
  if (size === SMALL) {
    const digest = digestOf(seed, size);
    out.parted(`${name}/digest`, digest);
    // (The tiles the stored copy sums: `face 1, 10, 13` of level 2.)
    for (const [what, at] of Object.entries(digest.world)) {
      const [level, where] = [/tile, level (\d)/.exec(what), /^face (\d), (\d+), (\d+)$/.exec(String(at))];
      if (level && where) keys.push({ level: Number(level[1]), face: Number(where[1]), i: Number(where[2]), j: Number(where[3]) });
    }
  }
  // (And one of each level on each face, so that no corner of the cube goes unseen.)
  for (let face = 0; face < 6; face++) {
    const level = 1 + (face % 4);
    const last = levelSize(level) / TILE - 1;
    keys.push({ level, face, i: Math.floor((last * (face + 1)) / 7), j: face % 2 ? last : 0 });
  }
  for (const key of keys) {
    // (Its water as it is seen, then the three rivers beside each cell.)
    const water = new Float32Array(TILE_WATER);
    const tile = tileOf(plan, map, key, water);
    const at = `${name}/tile-${key.level}-${key.face}-${key.i}-${key.j}`;
    out.raw(`${at}.land`, tile);
    out.raw(`${at}.water`, water);
    given(out, at, plan, map, key);
  }
}
export const WHOLE = FACE;
