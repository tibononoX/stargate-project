// Our own Milky Way gate's measures (docs/GATE_PLAN.md): the prop's, read off the owner's pictures of the show (four close-ups, one full view)
// and of a full-size replica seen from its side, their cameras and every corner worked out together; how deep the ring and the maze sit, on two
// close-ups of the replica taken low over it (2026-12-08). (Not from anyone's 3D model: the owner's rule.) In radii of the frame's outer edge:
// x across and y up as the top chevron has them, z towards the viewer from the middle of its depth (where the event horizon is). Pure.

/** Symbols on the ring, chevrons on the frame. */
export const SYMBOLS = 39;
export const CHEVRONS = 9;
export const DEG = Math.PI / 180;

/**
 * The frame's outer edge, m: the gate is 6.7 m across (lib/mount.ts RING_METRES); its front, nearer the eye than its middle, then
 * shows as big as today's drawing does.
 */
export const RADIUS = 3.3;

/**
 * How much higher than the art's it stands, in gate sizes (20 cm; the owner's request, 2026-12-08: its stone is thinner, its opening bigger): its opening then goes as deep under the platform as the
 * art's does, and is as wide there as Earth's deck. On the screen it stays where it was, the ground lower (lib/mount.ts GateBox `raised`).
 */
export const RAISED = 22 / 800;

/** How far from the middle each band begins and ends. */
export const BAND = {
  /** The frame, outwards in: a plain edge with its screws, the comb and its arches, a plain band, the scales on the slope down to its lip. */
  outer: 1,
  leaves: [0.944, 0.982],
  scales: [0.9128, 0.9255],
  lip: 0.911,
  /** The inner rim: small scales on its outer slope, its slots, a row of bricks, the zigzag, its edge: the opening. */
  rim: 0.8266,
  tiles: [0.82, 0.8257],
  slots: [0.7987, 0.8172],
  bricks: [0.796, 0.7983],
  zigzag: [0.7856, 0.7947],
  opening: 0.779,
} as const;

/** How far each thing stands towards the viewer; a sign and a ridge, over the ring they are on. */
export const RISE = { inside: 0.014, lip: 0.0455, edge: 0.0715, wedge: 0.0765, symbol: 0.004, ridge: 0.0036 } as const;

/** A slope through places (how far out, how high). */
export const through =
  (...places: readonly (readonly [number, number])[]) =>
  (r: number): number => {
    let i = 1;
    while (i < places.length - 1 && r > places[i]![0]) i++;
    const [[r0, z0], [r1, z1]] = [places[i - 1]!, places[i]!];
    return z0 + ((z1 - z0) * (r - r0)) / (r1 - r0);
  };
/**
 * The gate's face is a shallow cone: thin at the opening, five times as thick at its edge. How high it is, so far from the middle: the rim
 * and the slope behind it, the symbol ring, the slope of the scales, the frame's bands. The ring isn't deep in the frame (the owner's remark): 2.7 cm
 * under its lip, 3.3 cm under the rim's edge.
 */
export const rimAt = through([BAND.opening, RISE.inside], [BAND.tiles[0], 0.034]);
export const tileAt = through([BAND.tiles[0], 0.034], [BAND.rim, 0.029]);
export const ringAt = through([BAND.rim, 0.024], [BAND.lip, 0.0373]);
export const slopeAt = through([BAND.lip, RISE.lip], [BAND.scales[1], 0.0552]);
export const frameAt = through([0.9262, 0.0555], [BAND.outer, RISE.edge]);
/** The maze beside each chevron, sunk under the frame's face, so far out. */
export const mazeAt = through([0.908, 0.0415], [0.985, 0.0595]);

/**
 * The rim of plates, a maze, right round the gate's edge, over the middle of its depth. The owner's measures (2026-12-08): as wide as between a chevron's front rails and its
 * back ones, no wider anywhere, as high as its glass's top. How far out its floor is, how high a plate stands on it (two at most), how far from the middle it
 * goes; how far along the edge from a chevron's middle it begins, then its plates.
 */
export const COLLAR = { floor: 1.0197, tall: 0.0015, wide: 0.0165, from: 0.0425, plates: 0.0555 } as const;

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
export const SCREWS = { after: [11.13, 13.22, 20], before: [9.21, 10.32, 12.48], at: 0.9915 } as const;

/**
 * The opening's inner side, our own design after the glimpse of it in the show: between two lips a sunken channel; down its middle a rail, in bars of
 * uneven lengths (`bars`, degrees, once round a ninth), a block across between two (`gap`, the block's own length); a notch in one lip or the other
 * beside the long ones. How far from the middle of the gate's depth each thing goes; how deep the channel is.
 */
export const INSIDE = { lip: 0.0108, channel: 0.0101, rail: 0.0029, block: 0.0079, deep: 0.0012, bars: [5.2, 2.9, 6.6, 2.9, 4.1, 2.9, 7.7], gap: [1.1, 0.5], notch: 1.1 } as const;

/**
 * A chevron's right half, (x, y, how high). The V, a slab over the ring, leaning as the gate's face does: its outer edge, the ridge along it, its
 * inner edge, each from its head to its foot; where its lamps end (y), how many.
 */
export const ARM = {
  outer: [[0.0934, 0.994, 0.069], [0.02, 0.8726, 0.0395]],
  ridge: [[0.0543, 0.994, 0.0712], [0.0187, 0.8907, 0.0475]],
  inner: [[0.046, 0.994, 0.0675], [0.0137, 0.8975, 0.0465]],
  lamps: 0.9285,
  slats: 6,
} as const;
/** The frame's end beside it, what lies between them the maze; the frame's corner there is cut straight, at this height, as far round as this (degrees). */
export const CUT = [[0.1181, 0.9851], [0.0716, 0.908]] as const;
export const CORNER_CUT = { y: 0.9851, to: 9.85 } as const;
/**
 * The wedge between its arms, from its top, over its fold (it leans back over the gate's edge from there on), to its foot: its outer edge, its lamp's; the corner of the
 * hollow at its crook; where its lamp shines from (y). Below its fold it leans just as the V does, standing a little over it (the owner's request, 2026-12-08).
 */
export const WEDGE = {
  outer: [[0.0502, 1.0265, 0.0645], [0.0402, 1.0008, RISE.wedge], [0.0123, 0.9102, 0.0557]],
  lamp: [[0.0389, 1.0225, 0.0635], [0.031, 1.0005, 0.0745], [0.011, 0.9397, 0.0606]],
  hollow: [0.0078, 0.92, 0.0582],
  hot: 0.981,
} as const;
/** The shoulder beside it, a thick plate over the frame's edge, its face flat: its front edge straight, from `low` to its tip; its back edge, curved, from its tip to `top`; the corner cut off it towards the wedge, from `end` to `corner`; `under`: where its tip, cut back, comes down to the gate's edge. */
export const SHOULDER = {
  low: [0.0671, 0.9955, 0.067],
  tip: [0.243, 0.9868, 0.064],
  back: [[0.205, 0.9952, 0.065], [0.118, 1.0122, 0.0665]],
  top: [0.0719, 1.0169, 0.067],
  corner: [0.0645, 1.0179, 0.0635],
  end: [0.0555, 1.0016, 0.0606],
  under: [0.219, 0.9797, 0.047],
} as const;

/**
 * The iris, as in the owner's clip of the show: twenty blades, each an arc of the ring behind its rim, `inner` to `outer` from the middle, held at its
 * first end (`pivot` from the middle), going anticlockwise for `sweep` degrees, from `taper` on narrowing to a long point. Swung in, their inner
 * edges leave a round hole; shut, the points have gone past the middle and lie on top, a star. Each lies over the next, all round:
 * from `low` at its held end to `high` at its point.
 */
export const BLADES = { count: 20, pivot: 0.8847, inner: 0.785, outer: 0.9884, sweep: 86.5, taper: 46, low: 0.002, high: 0.0113 } as const;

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
