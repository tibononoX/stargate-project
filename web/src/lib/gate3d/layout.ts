// Our own Milky Way gate's measures (docs/GATE_PLAN.md): the prop's, read off two of the owner's pictures of the show at once (both cameras
// and the gate's shape worked out together, from its circles, the ridges between its symbols and its chevrons: they agree within a
// pixel or two), its chevrons and patterns off a close-up of the show's and photographs of a full-size replica. In radii of the frame's outer edge: x across and y up
// as the top chevron has them, z towards the viewer from the middle of its depth (where the event horizon is). Pure.

/** Symbols on the ring, chevrons on the frame. */
export const SYMBOLS = 39;
export const CHEVRONS = 9;
export const DEG = Math.PI / 180;

/**
 * The frame's outer edge, m: the gate is 6.7 m across (lib/mount.ts RING_METRES); its front, nearer the eye than its middle, then
 * shows as big as today's drawing does.
 */
export const RADIUS = 3.3;

/** How far from the middle each band begins and ends. */
export const BAND = {
  /** The frame, outwards in: a plain edge with its screws, the comb and its arches, a plain band, the scales on the slope down to its lip. */
  outer: 1,
  leaves: [0.938, 0.9787],
  scales: [0.907, 0.9185],
  lip: 0.9045,
  /** The inner rim: small scales on its outer slope, its slots, a row of bricks, the zigzag, its edge: the opening (thin there: nothing of an inner side shows, the owner's rule). */
  rim: 0.8175,
  tiles: [0.8095, 0.8168],
  slots: [0.7885, 0.8068],
  bricks: [0.7843, 0.7865],
  zigzag: [0.7716, 0.7828],
  opening: 0.766,
} as const;

/** How far each part stands towards the viewer; the frame's face leans in: `frame` where its slope begins, `edge` at its outer edge. */
export const RISE = { ring: 0.03, symbol: 0.0346, ridge: 0.0358, tile: 0.0325, rim: 0.038, recess: 0.05, lip: 0.052, frame: 0.0655, edge: 0.073, fin: 0.09, arm: 0.086, wedge: 0.102 } as const;
/** How high the frame's face is, so far from the middle: its bands, then the slope under them. */
export function frameAt(r: number): number {
  const top = BAND.scales[1];
  if (r < top) return RISE.lip + ((RISE.frame - 0.0025 - RISE.lip) * (r - BAND.lip)) / (top - BAND.lip);
  return RISE.frame + ((RISE.edge - RISE.frame) * (r - top)) / (BAND.outer - top);
}

/**
 * How many of each thing goes round a ninth of the gate, or how many degrees one takes, read off the owner's pictures (the show's top
 * chevron from in front, a full-size replica's panels): the frame's arches and scales, one of each halfway between two chevrons; the rim's small
 * scales and its slots, in runs from the seam under the chevron, anticlockwise, a gap with its screw between two (`RUNS`: slots, then gaps).
 */
export const STEP = { arches: 1.07, scales: 2.171 } as const;
export const COUNT = { tiles: 27, slots: 75 } as const;
export const RUNS = [[2, 1], [14, 2], [11, 1], [2, 1], [13, 1], [2, 1], [19, 1], [4, 0]] as const;
/** The rim's zigzag, anticlockwise from that seam: where each corner is (of `ZIGZAG.round`), whether it is out or in; the triangles over its long flats. */
export const ZIGZAG = {
  round: 37.5,
  corners: [
    [0, 0.5], [0.5, 1], [1.5, 0], [2.5, 1], [3.5, 0], [5.5, 0], [6.5, 1], [7.5, 0], [8.5, 1], [9.5, 0], [11.5, 0], [12.5, 1], [13.5, 0], [14.5, 1], [15.5, 0], [16.5, 1], [17.5, 0], [19.5, 0],
    [20.5, 1], [21.5, 0], [22.6, 1], [23.6, 0], [24.7, 1], [25.7, 0], [26.7, 1], [27.7, 0], [28.7, 1], [29.7, 0], [30.7, 1], [31.7, 0], [35.7, 0], [36.7, 1], [37.5, 0.5],
  ],
  triangles: [4.5, 10.5, 18.5, 33, 34.5],
} as const;
/** The screws in the frame's plain edge, degrees from the chevron: after it (clockwise), before it. */
export const SCREWS = { after: [11.13, 13.22, 20], before: [9.21, 10.32, 12.48], at: 0.99 } as const;

/**
 * A chevron's right half, (x, y). The V, a slab over the ring: its outer edge, the ridge along it (`RISE.arm`), its inner edge, each from its head to its foot;
 * where its lamps end (y), how many; the frame's cut beside it, what lies between them the maze.
 */
export const ARM = { outer: [[0.0925, 0.9865], [0.0193, 0.854]], ridge: [[0.055, 0.9865], [0.0185, 0.8755]], inner: [[0.0462, 0.9865], [0.0125, 0.8866]], lamps: 0.9185, slats: 6, out: 0.0055, in: 0.0115 } as const;
export const CUT = [[0.1243, 0.994], [0.0698, 0.9025]] as const;
/** The wedge between its arms, from its top, over its fold (it leans back over the gate's edge from there on), to its foot: its outer edge, its lamp's. */
export const WEDGE = { top: 1.028, fold: 0.993, back: 0.8, outer: [[0.0522, 1.028], [0.041, 0.993], [0.0124, 0.8985]], lamp: [[0.0393, 1.0235], [0.032, 0.993], [0.0122, 0.931]], hot: 0.9745 } as const;
/**
 * The shoulder beside it: a thick plate over the frame's edge, leaning back: its tip, the middle and the end of its top, the corner cut off it, its lower edge
 * from beside the wedge to over the V's head (then straight to its tip).
 */
export const SHOULDER = { tip: [0.2415, 0.9785], mid: [0.168, 0.9995], top: [0.0725, 1.0195], corner: [0.066, 1.0175], foot: [0.0568, 0.9925], near: [0.062, 0.9915], low: [0.0935, 0.985] } as const;

/**
 * The iris, as in the owner's clip of the show: twenty blades, each an arc of the ring behind its rim, `inner` to `outer` from the middle, held at its
 * first end (`pivot` from the middle), going anticlockwise for `sweep` degrees, from `taper` on narrowing to a long point. Swung in, their inner
 * edges leave a round hole; shut, the points have gone past the middle and lie on top, a star. Each lies over the next, all round:
 * from `low` at its held end to `high` at its point.
 */
export const BLADES = { count: 20, pivot: 0.87, inner: 0.772, outer: 0.972, sweep: 86.5, taper: 46, low: 0.0065, high: 0.0245 } as const;

/**
 * How open the hole is through the time it takes to shut, read off the clip ten times a second: it rushes in, slows, then shuts.
 * (How much of the time; how much of the opening.)
 */
export const SHUTTING: readonly (readonly [number, number])[] = [
  [0, 1.02], [0.049, 0.89], [0.082, 0.79], [0.115, 0.7], [0.148, 0.63], [0.18, 0.57], [0.213, 0.52], [0.246, 0.475], [0.279, 0.43], [0.311, 0.387], [0.344, 0.348], [0.377, 0.318],
  [0.41, 0.297], [0.475, 0.27], [0.54, 0.251], [0.607, 0.234], [0.672, 0.215], [0.705, 0.203], [0.738, 0.185], [0.803, 0.139], [0.869, 0.084], [0.934, 0.036], [1, -0.005],
];

/** How far the blades have swung in, radians, for a hole so wide (of the opening). */
export function swingFor(hole: number): number {
  // (Swung in, a blade's inner edge is a circle as big, its middle moved by this much.)
  const moved = Math.max(0, BLADES.inner - hole * BAND.opening);
  return 2 * Math.asin(Math.min(1, moved / (2 * BLADES.pivot)));
}

/** A place `r` from the middle, turned `a` radians clockwise from the top. */
export const polar = (r: number, a: number): [number, number] => [r * Math.sin(a), r * Math.cos(a)];
