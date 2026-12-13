// How far Play in 3D's land is drawn in detail (the owner's request, 2026-12-10: sliders for its levels of detail): its quality against its speed, set
// in its panel and saved with the camera's numbers (src/defaults/camera.ts, under `detail`): its land's, its grass's, its trees', its rocks' and plants'; its
// planet terrain's (docs/PLANET_TERRAIN_PLAN.md phase 8) are here too, their code's own quadtree.ts TERRAIN_DEFAULTS. Pure.
import kept from '../../defaults/camera.ts';
import { saved } from '../../lib/saved.ts';
import { PIECE } from './land.ts';

export type Detail = {
  /**
   * How far round whom its ground has its fine look, m, where that gives way to the far land's. Its ground itself is the planet terrain's
   * (docs/PLANET_TERRAIN_PLAN.md phase 5); with ?terrain=old, its own 2 m triangles, made piece by piece so far.
   */
  near: number;
  /** How far its grass is drawn, m: blades to 32 m, then pictures of tufts on cards, melting into the ground towards the end (turf.ts, grassCards.ts). */
  grass: number;
  /**
   * How far its trees are drawn one by one, km (glWoods.ts; docs/land-up-close-plan/12-the-trees.md): 3, 5, 6.5 and 8 km from Low to Ultra (the owner's choice,
   * 2026-12-13, for performance; 10 km before, where a tree is about a pixel high), its grass 200, 500, 750 and 1000 m; past it their
   * woods are painted in their colour. The graphics card holds them all: 64 MB at 10 km, as much of the memory beside it, twice and a quarter that at 15.
   */
  trees: number;
  /**
   * How far its rocks, bushes and logs are drawn one by one, km (glThings.ts; docs/land-up-close-plan/13-rocks-bushes-and-flowers.md), each no farther than it is
   * about a pixel wide; what is smaller (ferns, stones, flowers) to 250 m, whatever this says.
   */
  things: number;
  /** How far its map's finer levels reach, times their own (lod.ts `REACH`, 40 of each level's cells). */
  levels: number;
  /** The planet terrain (docs/PLANET_TERRAIN_PLAN.md phase 8): a piece splits into four once the eye is nearer than K times its side (quadtree.ts). */
  K: number;
  /** As fine as can be this far round one, m, whatever K (quadtree.ts rangesOf). */
  finest: number;
  /** How much of each piece's range it takes to turn into its parent (quadtree.ts rangesOf). */
  morph: number;
  /** How many of its pieces are made a beat, at most (glTerrain.ts prepare). */
  work: number;
  /** How many pieces the graphics card holds (glTerrain.ts: its atlases, PIECE_BYTES a piece). */
  memory: number;
  /** How far round the ground under one the land casts its own shadow, km (0: none; glTrial.ts landShade). */
  shadow: number;
  /**
   * How far round one the ground's relief is seen in depth, m (0: none; glTrial.ts GROUND_LAY, docs/land-up-close-plan/16 phase 2): its textures' stones,
   * grit and ripples standing out and hiding what lies behind them as one moves. Some ten more reads of its textures a pixel within it.
   */
  parallax: number;
  /** How strong the sun's light through the gaps of what stands before it is, % (0: none; sunShafts.ts). */
  shafts: number;
  /**
   * Whether the relief finer than its pieces lights the far land pixel by pixel (1; 0: not; glTrial.ts finerGlsl): from high up most of the land's
   * cost on the graphics card (4 of 7 ms from 30 km on the owner's, phase 8), its look the whole way out.
   */
  relief: number;
  /**
   * How the land is coloured from high up, over `BARE` (glTrial.ts; docs/land-up-close-plan/08-each-pixel-once.md): 0 as it always was, a pixel
   * coloured again for each of its triangles and each of the card's four samples; 1 once at one sample a pixel, laid into the view (landOnce.ts);
   * 2 its colour worked out once a pixel, from what its triangles leave (G), the edges' squares as before. Under 3 km: 0, whatever it is set to.
   * 2 by default, 1 in Low (the owner's choice, 2026-12-11: from 10 km up at 1920 by 1080 the land took 23 ms, 9.6 so).
   */
  once: number;
  /** Its edges, so coloured (`once` 1 or 2): 0 the card's own four samples, each taking the nearest pixel's colour of its own land; 1 a smoothing filter. */
  edges: number;
  /**
   * How much of the window's resolution the view is drawn at, along each side (1: all; 0.75: some 56 % of its pixels), the browser stretching it to the
   * window (docs/FRAME_RATE_PLAN.md phase 6: the graphics card's time goes most to the pixels). Softer below 1. 1 but in Low.
   */
  scale: number;
};
export const DETAIL_DEFAULTS: Detail = saved({ detail: { near: 270, grass: 750, trees: 6.5, things: 3, levels: 1, K: 4, finest: 200, morph: 0.3, work: 16, memory: 1024, shadow: 40, parallax: 10, shafts: 100, relief: 1, once: 2, edges: 0, scale: 1 } }, kept).detail;
/** What each may be set to: min, max, step. Its finer levels no farther than their slots hold (lod.ts `SLOTS`), nor nearer than its first view waits for. */
export const DETAIL_RANGES: Record<keyof Detail, readonly [number, number, number]> = {
  near: [200, 2000, 10],
  grass: [30, 1000, 2],
  trees: [1, 15, 0.5],
  things: [0.5, 6, 0.5],
  levels: [0.5, 2, 0.05],
  K: [2, 8, 0.1],
  finest: [100, 500, 10],
  morph: [0.1, 0.5, 0.05],
  work: [4, 64, 1],
  memory: [256, 1024, 256],
  shadow: [0, 60, 5],
  parallax: [0, 20, 1],
  shafts: [0, 100, 5],
  relief: [0, 1, 1],
  once: [0, 2, 1],
  edges: [0, 1, 1],
  scale: [0.5, 1, 0.05],
};
/**
 * Its presets, quality against speed (the planet terrain's numbers; High its code's own): Low for a weak graphics card (fewer and coarser pieces, no
 * land shadow, half the memory, no finer relief pixel by pixel, the land from 3 km up at one sample a pixel, the view drawn at 75 %), Ultra for
 * a strong one. Low held 256 pieces till 2026-12-12 (the owner's choice: 512), too few for its own distances even in a face's middle (quadtree.ts shareFor).
 */
export const PRESETS = {
  Low: { near: 200, grass: 200, trees: 3, things: 1, K: 2.5, finest: 120, morph: 0.3, work: 8, memory: 512, shadow: 0, parallax: 0, shafts: 0, relief: 0, once: 1, edges: 0, scale: 0.75 },
  Medium: { near: 230, grass: 500, trees: 5, things: 2, K: 3, finest: 160, morph: 0.3, work: 12, memory: 512, shadow: 25, parallax: 6, shafts: 100, relief: 1, once: 2, edges: 0, scale: 1 },
  High: { near: 270, grass: 750, trees: 6.5, things: 3, K: 4, finest: 200, morph: 0.3, work: 16, memory: 1024, shadow: 40, parallax: 10, shafts: 100, relief: 1, once: 2, edges: 0, scale: 1 },
  Ultra: { near: 400, grass: 1000, trees: 8, things: 5, K: 6, finest: 300, morph: 0.3, work: 32, memory: 1024, shadow: 60, parallax: 15, shafts: 100, relief: 1, once: 2, edges: 0, scale: 1 },
} as const satisfies Record<string, Partial<Detail>>;
/** The terrain's own numbers among them, as quadtree.ts has them. */
export const lodOf = (d: Detail) => ({ K: d.K, finest: d.finest, morph: d.morph });

/**
 * What follows from how far its near land goes (`near`, m, round whom it is made: the piece's middle within it), as it was set by hand for 270 m:
 *  - `sure`: how far it is there all round, whatever piece is at its edge;
 *  - `ground`: from where to where its ground's fine detail (its grass, earth and litter) gives way to the far land's colours, from the eye: within
 *    `sure`, with room for the eye standing behind whom it follows;
 *  - `hidden`: how far the far land's mesh is left out under it once it is all made, its middle no more than 80 m off (glTrial.ts `farLand`);
 *  - `under`: how far the far land's mesh is sunk under it, from that mesh's middle, made again once whom it follows is 45 m off;
 *  - `fine`: how far the far land's mesh reads the near land's own bumps.
 * (`hidden`, `under` and `fine` are the old ring mesh's alone, ?terrain=old: the planet terrain is the ground at one's feet, sunk under nothing.)
 */
export function nearOf(near: number) {
  const sure = near - PIECE / Math.SQRT2;
  const end = near - 35;
  return {
    sure,
    ground: [(end * 130) / 235, end] as const,
    hidden: Math.max(0, near - 120),
    under: near + PIECE / Math.SQRT2 + 45,
    fine: Math.max(700, near + PIECE / Math.SQRT2 + 45 + 100),
  };
}
