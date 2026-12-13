// The ground of a gate's world for Play in 3D's star system map (ground.ts; the owner's request, 2026-12-13: "show the actual ground of each planet
// in the system map"), made apart from the page: its world's map (given by the page when it has it, the world one is on: else made from its seed as
// the 3D world makes it, worldMap.ts), then the colours of some of its cube's faces as the 3D planet viewer bakes them (system/surfaceTexture.ts
// bakeFace, system/surface.ts), from that map's own cells alone: no finer tiles (that would be some 200 MB and minutes; the system map shows it a few
// hundred pixels across at most), and their smaller copies. With the axes it turns about, on its map (groundFrame.ts), so that it lies on its ball as
// the 3D world lies it under its sky.
import { starSystem } from '@stargate/shared';
import { mipsOf, bakeFace } from '../../system/surfaceTexture.ts';
import { paletteOf } from '../../system/surface.ts';
import { mapAt, type GlobeMap } from '../globeMap.ts';
import type { Placed } from '../place.ts';
import { tunedWorld } from '../tuning.ts';
import { worldMap } from '../worldMap.ts';
import { groundFrame } from './groundFrame.ts';

export type ToGround = { seed: number; side: number; faces: number[]; given: { map: GlobeMap; placed: Placed } | null };
export type FromGround = { faces: { face: number; mips: Uint8ClampedArray[] }[]; frame: number[] };

self.onmessage = (e: MessageEvent<ToGround>) => {
  const { seed, side, faces, given } = e.data;
  const { env, body } = tunedWorld(seed, {});
  const { map, placed } = given ?? worldMap(seed, {});
  const system = { ...starSystem(env, seed), planet: body };
  const palette = paletteOf({ env, seed, body, system, map, tuning: {}, place: placed });
  const made = faces.map((face) => ({
    face,
    mips: mipsOf(
      bakeFace(
        face,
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
  }));
  (self as unknown as Worker).postMessage({ faces: made, frame: groundFrame(placed) } satisfies FromGround, made.flatMap((f) => f.mips.map((t) => t.buffer)));
};
