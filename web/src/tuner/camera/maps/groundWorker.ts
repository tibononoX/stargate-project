// The ground of a world for Play in 3D's star system map and its sky (ground.ts; the owner's requests, 2026-12-13: "show the actual ground of each planet
// in the system map"; 2026-12-14: "make every planet in a star system use our planet generation, so it can have its real texture in the sky"), made
// apart from the page. A gate's world's: its map (given by the page when it has it, the world one is on: else made from its seed as the 3D world makes
// it, worldMap.ts). One of its system's other planets': its world of our generation (neighbours.ts), its map made as a gate's world's is, with what it
// reads of its system given (its year, its tides: globeMap.ts MapOrbit), laid from where one would stand on it (`neighbourPlace`). Then the colours of
// some of its cube's faces as the 3D planet viewer bakes them (system/surfaceTexture.ts bakeFace, system/surface.ts), from that map's own cells alone: no
// finer tiles (that would be some 200 MB and minutes; the system map shows it a few hundred pixels across at most), and their smaller copies. With the
// axes it turns about, on its map (groundFrame.ts; `neighbourFrame`), so that it lies on its ball as the 3D world lies it under its sky; and what its faces
// reflect, summed by how much of its ball each texel covers (linear), for its mean (ground.ts).
import { starSystem } from '@stargate/shared';
import { mipsOf, bakeFace } from '../../system/surfaceTexture.ts';
import { paletteOf, type World } from '../../system/surface.ts';
import { reflects } from '../light.ts';
import { CHANNELS, FACE, faceWay, globePlan, mapAt, type GlobeMap } from '../globeMap.ts';
import { discFresh, mapCraters } from '../mapCraters.ts';
import { freshMean, FRESH } from '../relief.ts';
import type { CraterWorld } from '../craters.ts';
import type { Volcano } from '../volcanoes.ts';
import { neighbourOf } from '../neighbours.ts';
import { neighbourFrame, neighbourPlace, worldOfMoon } from '../otherWorld.ts';
import type { Other } from './ground.ts';
import type { Placed } from '../place.ts';
import { tunedWorld } from '../tuning.ts';
import { worldMap } from '../worldMap.ts';
import { groundFrame } from './groundFrame.ts';

/** `relief`: each texel's height in its alpha, as a share of its highest land (a near planet's finer ground, for the sky to light its relief by: phase 7). */
export type ToGround = { seed: number; neighbour: Other; side: number; faces: number[]; given: { map: GlobeMap; placed: Placed } | null; relief?: boolean };
/** Its faces; its frame; what its faces reflect summed by colour, and their texels' share of the ball summed (`light`: four numbers). */
/** `top`: its highest land over its sea, m (with `relief`). */
export type FromGround = { faces: { face: number; mips: Uint8ClampedArray[] }[]; frame: number[]; light: number[]; top?: number };

/**
 * A gate's world, or one of its system's other planets (`neighbour`: its place there), or one of its moons (its id: docs/real-sky-plan/11), as its ground
 * is painted from; how it lies on its ball.
 */
function worldOf(seed: number, neighbour: Other, given: ToGround['given']): { made: World; frame: number[] } {
  const { env, body } = tunedWorld(seed, {});
  const system = { ...starSystem(env, seed), planet: body };
  if (neighbour === null) {
    const { map, placed } = given ?? worldMap(seed, {});
    return { made: { env, seed, body, system, map, tuning: {}, place: placed }, frame: groundFrame(placed) };
  }
  const own = typeof neighbour === 'string' ? worldOfMoon(seed, neighbour) : neighbourOf(system, env, seed, neighbour).own;
  if (!own) throw new Error(`${typeof neighbour === 'string' ? 'moon' : 'planet'} ${neighbour} of ${seed} has no ground`);
  // (Its star the gate's world's: the system's age is its.)
  const { map } = globePlan(own.env, own.seed, own.body, system.star.age, FACE, {}, own.orbit);
  return { made: { env: own.env, seed: own.seed, body: own.body, system, map, tuning: {}, place: neighbourPlace(own.seed) }, frame: neighbourFrame(own.seed) };
}

/** What a face's texels reflect (linear, as surface.ts's colours are written), summed by how much of the ball each covers; and that share summed. */
function lightOf(face: Uint8ClampedArray, side: number, sum: number[]) {
  for (let j = 0; j < side; j++)
    for (let i = 0; i < side; i++) {
      const [a, b] = [(2 * (i + 0.5)) / side - 1, (2 * (j + 0.5)) / side - 1];
      const w = 1 / (1 + a * a + b * b) ** 1.5;
      const o = (j * side + i) * 4;
      for (let c = 0; c < 3; c++) sum[c]! += w * reflects(face[o + c]! / 255);
      sum[3]! += w;
    }
}

/** Its texels as bright as its young craters make its ground (relief.ts FRESH's gain, as on its land: glTrial.ts): on the whole, and its big ones' own. */
function brighten(texels: Uint8ClampedArray, face: number, side: number, f: { list: Volcano[]; mean: number; w: CraterWorld }) {
  const srgb = (c: number) => (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);
  for (let j = 0; j < side; j++)
    for (let i = 0; i < side; i++) {
      const own = f.list.length ? discFresh(faceWay(face, (i + 0.5) / side, (j + 0.5) / side), f.list, f.w) : 0;
      const k = 1 + FRESH.gain * Math.min(1, f.mean + own);
      const o = (j * side + i) * 4;
      for (let c = 0; c < 3; c++) texels[o + c] = Math.round(255 * Math.min(1, srgb(reflects(texels[o + c]! / 255) * k)));
    }
}

self.onmessage = (e: MessageEvent<ToGround>) => {
  const { seed, neighbour, side, faces, given, relief } = e.data;
  const { made, frame } = worldOf(seed, neighbour, given);
  const { map } = made;
  const palette = paletteOf(made);
  const light = [0, 0, 0, 0];
  // (Its highest land over its sea, from its whole map: the same whatever faces this worker bakes.)
  let top = 1;
  if (relief) for (let k = 0; k < map.cells.length; k += CHANNELS) top = Math.max(top, map.cells[k]!);
  const heights = relief ? new Float32Array(side * side) : null;
  const w = map.craters;
  const fresh = w && w.rate > 0 && w.cut < 1e-3 ? { list: mapCraters(w, map.radiusKm).filter((v) => v.age === 0), mean: freshMean(w, map.radiusKm * 1000), w } : null;
  const done = faces.map((face) => {
    const texels = bakeFace(
      face,
      side,
      palette,
      (q, m, w) => {
        mapAt(map.cells, map.size, q, m);
        mapAt(map.wet, map.size, q, w);
      },
      (d, k) => mapAt(map.climate, map.size, d, k),
      null,
      heights,
    );
    // (An airless world's young craters: its big ones' halos and rays, the small ones a texel can't hold on the whole: docs/CRATER_PLAN.md phase 6.)
    if (fresh) brighten(texels, face, side, fresh);
    // (Its height in its alpha, the sea and what is under it 0: after what it reflects is summed, which reads its colours alone.)
    if (heights) for (let t = 0; t < side * side; t++) texels[t * 4 + 3] = Math.round((255 * Math.min(top, Math.max(0, heights[t]!))) / top);
    lightOf(texels, side, light);
    return { face, mips: mipsOf(texels, side) };
  });
  (self as unknown as Worker).postMessage({ faces: done, frame, light, ...(relief ? { top } : {}) } satisfies FromGround, done.flatMap((f) => f.mips.map((t) => t.buffer)));
};
