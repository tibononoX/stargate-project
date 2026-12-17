// What the rule of trees and stones is given for a tile of their lattice (web/src/tuner/camera/glLattice.ts): every number its programs are told, taken down as they
// would be told to the card, and the finest tiles of the map it reads.
import { LEVELS, aside, facePoint, TILE_WATER, tileOf, type TileKey, type V3 } from '../../../../web/src/tuner/camera/globeMap.ts';
import { planet } from '../../../../web/src/tuner/camera/globe.ts';
import { landFrom } from '../../../../web/src/tuner/camera/glTerrain.ts';
import { points } from '../../../../web/src/tuner/camera/land.ts';
import { tilesUnder } from '../../../../web/src/tuner/camera/lod.ts';
import { LOOK_COUNT, lookCells, lookPoint } from '../../../../web/src/tuner/camera/look.ts';
import { SEED } from '../../../../web/src/tuner/camera/planet.ts';
import { SHAPE } from '../../../../web/src/tuner/camera/relief.ts';
import { exactOf } from '../../../../web/src/tuner/camera/terrain.ts';
import { FINE } from '../../../../web/src/tuner/camera/thingPlaces.ts';
import { alongOf, CELL, CELLS, TILE, tileFrame } from '../../../../web/src/tuner/camera/treePlaces.ts';
import { inLeaf, readAt } from '../../../../web/src/tuner/camera/treePlacesGlsl.ts';
import { worldMap } from '../../../../web/src/tuner/camera/worldMap.ts';
import type { Out } from './out.ts';

const WHAT = ['trees', 'big', 'small'] as const;

/** The finest tiles of the map under a tile of the lattice (as far round it as its land is read), made and held by the page's own map. */
export function finest(out: Out, face: number, ti: number, tj: number, fine = 1, wider = 0): TileKey[] {
  const { lod, map } = planet();
  const { plan } = worldMap(SEED);
  const round = SHAPE.ring / (0.69 * CELL) + 16 + wider;
  const at = (i: number, k: number) => (alongOf((i * TILE) / fine - round + (k / 4) * (TILE / fine + 2 * round)) + 1) / 2;
  const ways: V3[] = [];
  for (let a = 0; a <= 4; a++)
    for (let c = 0; c <= 4; c++) {
      const q = facePoint(face, at(ti, a), at(tj, c));
      const n = Math.hypot(...q);
      ways.push(aside([q[0] / n, q[1] / n, q[2] / n], map.radiusKm));
    }
  const keys = tilesUnder(LEVELS, ways);
  // (One held from before may be let go for another of them: then made again.)
  for (let n = 0; n < 3 && !lod.holdsAll(keys); n++) for (const key of keys) {
    if (lod.holdsAll([key])) continue;
    if (n) console.log(`${key.level}-${key.face}-${key.i}-${key.j} made again`);
    const water = new Float32Array(TILE_WATER);
    const land = tileOf(plan, map, key, water);
    if (!lod.add(key, land, -Infinity, water)) throw new Error('no room for a tile');
    const name = `places/${SEED}/map/${key.level}-${key.face}-${key.i}-${key.j}`;
    out.raw(`${name}.land`, land);
    out.raw(`${name}.water`, water);
  }
  // (Seen at once, not faded in.)
  lod.tick(0);
  return keys;
}

/** A card that only takes down what it is told. */
function taken(told: Record<string, unknown>) {
  const put = (name: string, v: ArrayLike<number>) => (told[name] = Array.from(v));
  return new Proxy({}, {
    get: (_, how: string) => {
      const m = /^uniform(\d|Matrix\d)(f|i|ui)v?$/.exec(how);
      if (!m) throw new Error(`the card is asked ${how}`);
      return (name: string, ...v: unknown[]) => {
        if (how.startsWith('uniformMatrix')) return put(name, v[1] as number[]);
        return put(name, how.endsWith('v') ? (v[0] as ArrayLike<number>) : (v as number[]));
      };
    },
  }) as unknown as WebGL2RenderingContext;
}
const NAMES = new Proxy({}, { get: (_, name: string) => name }) as Record<string, WebGLUniformLocation>;

/** The numbers told for a tile, for trees, big things and small ones. */
export function given(out: Out, face: number, i: number, j: number, k: number): void {
  const { map, turn, sea, ridges } = planet();
  for (const [what, name] of WHAT.entries()) {
    const fine = what === 2 ? FINE : 1;
    const [ti, tj] = [Math.floor((i * fine) / TILE), Math.floor((j * fine) / TILE)];
    const told: Record<string, unknown> = {};
    const gl = taken(told);
    const keys = finest(out, face, ti, tj, fine);
    const f = tileFrame(face, ti, tj, fine);
    const ways = readAt(face, ti, tj, fine);
    landFrom(gl, NAMES, f.middle, ways[4]!, exactOf(ways, map.radiusKm, turn), 3000);
    const n = Math.hypot(...f.middle);
    const [look, lookIn] = [new Int32Array(3 * LOOK_COUNT), new Float32Array(3 * LOOK_COUNT)];
    lookCells(lookPoint([f.middle[0] / n, f.middle[1] / n, f.middle[2] / n], points.radius), look, lookIn);
    Object.assign(told, {
      u_face: [face], u_first: [ti * TILE, tj * TILE], u_tile: [(ti + 0.5) * TILE, (tj + 0.5) * TILE], u_level: [LEVELS], u_what: [what], u_side: [1 / fine], u_cells: [CELLS * fine],
      u_area: [Math.sqrt(f.metric[0] * f.metric[2] - f.metric[1] ** 2) / (fine * fine)], u_inLeaf: inLeaf(f.at), u_a: f.a, u_b: f.b, u_at: f.at,
      u_lookCell: Array.from(look), u_lookIn: Array.from(lookIn), u_toMap: turn, u_land: [sea, ridges, map.land.lapse / 1000], u_sea: [sea],
    });
    out.parted(`places/${SEED}/${k}.${name}.numbers`, { ti, tj, metric: f.metric, tiles: keys.map((t) => [t.level, t.face, t.i, t.j]), told: Object.fromEntries(Object.entries(told).map(([a, b]) => [a, Array.from(b as number[])])) });
  }
}
