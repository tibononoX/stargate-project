// The ground of a gate's world for Play in 3D's star system map (ground.ts; the owner's request, 2026-12-13: "show the actual ground of each planet
// in the system map"), made apart from the page: its world's map made from its seed as the 3D world makes it (worldMap.ts), then its ground's colours
// a face of a cube at a time as the 3D planet viewer bakes them (system/surfaceTexture.ts bakeFace, system/surface.ts), from that map's own cells
// alone: no finer tiles (that would be some 200 MB and minutes; the system map shows it a few hundred pixels across at most), and their smaller
// copies. With the axes it turns about, on its map (heavens.ts `gateBasis`), so that it lies on its ball as the 3D world lies it under its sky.
import { starSystem } from '@stargate/shared';
import { mipsOf, bakeFace } from '../../system/surfaceTexture.ts';
import { paletteOf } from '../../system/surface.ts';
import { mapAt } from '../globeMap.ts';
import { groundFrame } from './groundFrame.ts';
import { tunedWorld } from '../tuning.ts';
import { worldMap } from '../worldMap.ts';

export type ToGround = { seed: number; side: number };
export type FromGround = { seed: number; side: number; faces: Uint8ClampedArray[][]; frame: number[] };

self.onmessage = (e: MessageEvent<ToGround>) => {
  const { seed, side } = e.data;
  const { env, body } = tunedWorld(seed, {});
  const { map, placed } = worldMap(seed, {});
  const system = { ...starSystem(env, seed), planet: body };
  const palette = paletteOf({ env, seed, body, system, map, tuning: {}, place: placed });
  const faces = [0, 1, 2, 3, 4, 5].map((f) =>
    mipsOf(
      bakeFace(
        f,
        side,
        palette,
        (q, m, w) => {
          mapAt(map.cells, map.size, q, m);
          mapAt(map.wet, map.size, q, w);
        },
        (d, k) => mapAt(map.climate, map.size, d, k),
      ),
      side,
    ),
  );
  const frame = groundFrame(placed);
  (self as unknown as Worker).postMessage({ seed, side, faces, frame } satisfies FromGround, faces.flatMap((f) => f.map((t) => t.buffer)));
};
