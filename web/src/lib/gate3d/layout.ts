// Our own Milky Way gate's measures (docs/GATE_PLAN.md): the prop's, read off two of the owner's pictures of the show at once (both cameras
// and the gate's shape worked out together, from its circles, the ridges between its symbols and its chevrons: they agree within a
// pixel or two), its small patterns off a photograph of a full-size replica. In radii of the frame's outer edge: x across and y up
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
  /** The frame, outwards in: a plain edge with its rings, the leaves, a plain band, the row of pyramids, its inner lip. */
  outer: 1,
  leaves: [0.942, 0.981],
  pyramids: [0.907, 0.9255],
  lip: 0.9025,
  /** The inner rim: its tiles, its slots, the zigzag down to the opening. */
  rim: 0.818,
  tiles: [0.8065, 0.8155],
  slots: [0.7835, 0.8025],
  zigzag: [0.7625, 0.779],
  opening: 0.7575,
} as const;

/** How far each part stands towards the viewer; the frame's face leans in: `frame` at its lip, `edge` at its outer edge. */
export const RISE = { ring: 0.03, symbol: 0.0346, ridge: 0.0358, rim: 0.038, recess: 0.052, frame: 0.064, edge: 0.073, plate: 0.077, arm: 0.084, wedge: 0.093 } as const;
/** How high the frame's face is, so far from the middle. */
export const frameAt = (r: number) => RISE.frame + ((RISE.edge - RISE.frame) * (r - BAND.lip)) / (BAND.outer - BAND.lip);

/** How many of each thing a chevron's ninth of the frame has: pyramids on each side of it, leaves to a pyramid; on the rim, tiles and slots. */
export const COUNT = { pyramids: 7, leaves: 2, tiles: 26, slots: 72 } as const;

/** A chevron's right half, (x, y): the V's outer and inner edge from its top to its foot; where its lamps end (y); the frame's cut beside it. */
export const ARM = { outer: [[0.093, 0.988], [0.0222, 0.855]], inner: [[0.05, 0.988], [0.0125, 0.877]], lamps: 0.9165, slats: 6, flat: 0.34 } as const;
export const CUT = [[0.1165, 1], [0.0715, BAND.lip]] as const;
/** The wedge between its arms: its outer edge, its lamp's, its stud's foot, the line it folds back from (its lamp shines past it). */
export const WEDGE = { top: 1.027, outer: [[0.0478, 1.027], [0.0112, 0.8835]], lamp: [[0.041, 1.021], [0.0345, 0.98], [0.0095, 0.914]], stud: 0.8925, fold: 0.98 } as const;
/** The shoulder beside it, a block standing on the frame's outer edge: its top corner, the corner cut off it, its foot by the chevron; its tip, on the edge. */
export const SHOULDER = { top: [0.0825, 1.0205], cut: [0.0695, 1.0115], foot: [0.0675, 0.9945], tip: [0.2415, 0.9712] } as const;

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
