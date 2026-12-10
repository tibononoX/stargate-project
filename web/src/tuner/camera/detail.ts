// How far Play in 3D's land is drawn in detail (the owner's request, 2026-12-10: sliders for its levels of detail): its quality against its speed, set
// in its panel and saved with the camera's numbers (src/defaults/camera.ts, under `detail`). Only what its land is; its trees' wait for their own style
// (docs/BACKLOG.md), and its far land's ring and its flat look from 3,000 m up for its planet terrain to come (docs/PLANET_TERRAIN_PLAN.md). Pure.
import kept from '../../defaults/camera.ts';
import { saved } from '../../lib/saved.ts';
import { PIECE } from './land.ts';

export type Detail = {
  /** How far round whom its near land is made piece by piece, m: its ground in 2 m triangles, what stands on it. */
  near: number;
  /** How far its grass blades are drawn, m: past 56 m in rings of bigger cells (turf.ts `ringOf`). */
  grass: number;
  /** How far its map's finer levels reach, times their own (lod.ts `REACH`, 40 of each level's cells). */
  levels: number;
};
export const DETAIL_DEFAULTS: Detail = saved({ detail: { near: 270, grass: 56, levels: 1 } }, kept).detail;
/** What each may be set to: min, max, step. Its finer levels no farther than their slots hold (lod.ts `SLOTS`), nor nearer than its first view waits for. */
export const DETAIL_RANGES: Record<keyof Detail, readonly [number, number, number]> = { near: [200, 2000, 10], grass: [30, 1000, 2], levels: [0.5, 2, 0.05] };

/**
 * What follows from how far its near land goes (`near`, m, round whom it is made: the piece's middle within it), as it was set by hand for 270 m:
 *  - `sure`: how far it is there all round, whatever piece is at its edge;
 *  - `ground`: from where to where its ground's fine detail (its grass, earth and litter) gives way to the far land's colours, from the eye: within
 *    `sure`, with room for the eye standing behind whom it follows;
 *  - `trees`: from where to where the far trees grow in, round whom, as the near ones stop;
 *  - `hidden`: how far the far land's mesh is left out under it once it is all made, its middle no more than 80 m off (glTrial.ts `farLand`);
 *  - `under`: how far the far land's mesh is sunk under it, from that mesh's middle, made again once whom it follows is 45 m off;
 *  - `fine`: how far the far land's mesh reads the near land's own bumps.
 */
export function nearOf(near: number) {
  const sure = near - PIECE / Math.SQRT2;
  const end = near - 35;
  return {
    sure,
    ground: [(end * 130) / 235, end] as const,
    trees: [near - 45, near - 8] as const,
    hidden: Math.max(0, near - 120),
    under: near + PIECE / Math.SQRT2 + 45,
    fine: Math.max(700, near + PIECE / Math.SQRT2 + 45 + 100),
  };
}
