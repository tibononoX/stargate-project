// The puddle jumper (the owner's request, 2026-12-10), its drive pods in: Atlantis's little ship, made to go through a gate. Redone from
// scratch on 2026-12-11 on the show's own pictures of the full-size set piece (docs/JUMPER_PLAN.md), its shape fitted through cameras fitted
// to them and to the owner's card of the screen-used model, nothing of anyone's model copied. Its hull is one tube, flat under, its nose cut
// aslant by its face, a chin under that, its rear leaning the other way. Each corner: place, normal, colour, then where it is in its own
// frame and how big that is (m, for glShip.ts's shading of walls), its material, its edges, a number of its own. Pure.

import { area2, inset, pieces, ribbon, triangles, type Surface } from './relief.ts';

type V3 = [number, number, number];
type P2 = [number, number];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (a: V3): V3 => mul(a, 1 / (Math.hypot(a[0], a[1], a[2]) || 1));

/** Floats a corner. */
export const STRIDE = 16;
/** Materials, as glShip.ts paints them. */
export const MAT = { hull: 0, gap: 1, bezel: 2, glass: 3, cabin: 4, lamp: 5, seat: 6, engine: 7, belly: 8, beacon: 9, floor: 10 } as const;
const COLOURS: Record<number, V3> = {
  // (The set piece's olive grey, as the clips in the forest show it in a plain daylight.)
  [MAT.hull]: [0.31, 0.31, 0.27],
  [MAT.gap]: [0.1, 0.11, 0.09],
  [MAT.bezel]: [0.42, 0.33, 0.2],
  [MAT.glass]: [0.1, 0.11, 0.08],
  [MAT.cabin]: [0.31, 0.3, 0.27],
  [MAT.lamp]: [1, 0.93, 0.62],
  // (The cockpit's seats are a light grey on the set's still through the windshield, 36.)
  [MAT.seat]: [0.4, 0.4, 0.39],
  [MAT.engine]: [0.86, 0.94, 1],
  [MAT.belly]: [0.14, 0.15, 0.15],
  [MAT.beacon]: [1, 0.16, 0.1],
  [MAT.floor]: [0.2, 0.2, 0.19],
};
/** A corner's edges for glShip.ts: none here but walls (`WALL`, darker to their foot); its cell marks are kept for its shader. */
export const EDGE = { none: 0, foot: 1, rim: 2, seam: 3 } as const;
export const SPLIT = 1024;
export const CORNERS = 4096;
export const WALL = -1;

/**
 * Its shape, m: its length from its nose's lip to its roof's rear edge, its width and height (its pods in); how high it is widest; how round
 * its section is over that and under it (a superellipse's power each), how wide it is flat under; its nose's face from its lip (so high) up
 * and back to the roof (so far back), the chin under the lip back to the floor (so far back); its rear leaning out from the floor to the
 * roof (so far).
 */
export type Shape = { long: number; wide: number; tall: number; waist: number; top: number; low: number; keel: number; lip: number; noseRun: number; chinRun: number; rearRun: number };
/**
 * Measured on the 3D print model the owner gave as accurate (Thingiverse 1938202, a remix of James Robbins's: its sections put back together
 * outside the repo, at our width): 9.11 m from its nose's rim to its roof's end; its section an ellipse over a waist 1.05 m up and a squarer
 * curve under it, down to a floor 3.16 m wide; its nose's rim one plane at 44° from the floor's front edge to the roof (the face set back in
 * it); its rear leaning 1.54 m.
 */
export const SHAPE: Shape = { long: 9.11, wide: 3.61, tall: 2.75, waist: 1.05, top: 2.0, low: 2.5, keel: 1.58, lip: 0, noseRun: 2.85, chinRun: 0, rearRun: 1.54 };
/** How big it is, its pods in. */
export const JUMPER = { long: SHAPE.long, wide: SHAPE.wide, tall: SHAPE.tall } as const;

/** Its section, as a superellipse over its waist and another under it, cut flat at the floor: that one's half-height. */
function lowAxis(s: Shape) {
  const a = s.wide / 2;
  return s.waist / Math.pow(1 - Math.pow(Math.min(s.keel / a, 0.999), s.low), 1 / s.low);
}
/** Its half-width so high up. */
export function halfAt(y: number, s: Shape = SHAPE): number {
  const a = s.wide / 2;
  if (y >= s.waist) return a * Math.pow(Math.max(0, 1 - Math.pow((y - s.waist) / (s.tall - s.waist), s.top)), 1 / s.top);
  return a * Math.pow(Math.max(0, 1 - Math.pow((s.waist - y) / lowAxis(s), s.low)), 1 / s.low);
}

/**
 * Its section's right half (its port side, +x), from the middle of its floor round to the middle of its roof: corners some `step` apart along
 * it, each with the way out of it, and how far round it is (m from the floor's middle). Heights in `keep` get a corner of their own.
 */
export function section(s: Shape = SHAPE, step = 0.04, keep: readonly number[] = []): { p: P2; n: P2; s: number }[] {
  const a = s.wide / 2;
  const b = lowAxis(s);
  const fine: P2[] = [];
  for (let k = 0; k <= 200; k++) fine.push([(s.keel * k) / 200, 0]);
  const t0 = Math.asin(Math.pow(Math.min(1, s.waist / b), s.low / 2));
  for (let k = 1; k <= 2000; k++) {
    const t = t0 * (1 - k / 2000);
    fine.push([a * Math.pow(Math.cos(t), 2 / s.low), s.waist - b * Math.pow(Math.sin(t), 2 / s.low)]);
  }
  for (let k = 1; k <= 2000; k++) {
    const t = (k / 2000) * (Math.PI / 2);
    fine.push([a * Math.pow(Math.cos(t), 2 / s.top), s.waist + (s.tall - s.waist) * Math.pow(Math.sin(t), 2 / s.top)]);
  }
  fine[fine.length - 1] = [0, s.tall];
  // (Along it, m; then corners every `step`, and at the heights kept.)
  const along = [0];
  for (let i = 1; i < fine.length; i++) along.push(along[i - 1]! + Math.hypot(fine[i]![0] - fine[i - 1]![0], fine[i]![1] - fine[i - 1]![1]));
  const total = along[along.length - 1]!;
  const marks = new Set<number>();
  const n = Math.max(8, Math.round(total / step));
  for (let k = 0; k <= n; k++) marks.add((total * k) / n);
  for (const y of keep)
    for (let i = 1; i < fine.length; i++) {
      const [p, q] = [fine[i - 1]!, fine[i]!];
      if ((p[1] - y) * (q[1] - y) < 0 || (q[1] === y && p[1] !== y)) marks.add(along[i - 1]! + ((y - p[1]) / (q[1] - p[1])) * (along[i]! - along[i - 1]!));
    }
  const sorted = [...marks].sort((x, y) => x - y).filter((m, i, l) => i === 0 || m - l[i - 1]! > 1e-4);
  const out: { p: P2; n: P2; s: number }[] = [];
  let i = 1;
  for (const m of sorted) {
    while (i < fine.length - 1 && along[i]! < m) i++;
    const t = (m - along[i - 1]!) / (along[i]! - along[i - 1]! || 1);
    out.push({ p: [fine[i - 1]![0] + (fine[i]![0] - fine[i - 1]![0]) * t, fine[i - 1]![1] + (fine[i]![1] - fine[i - 1]![1]) * t], n: [0, 0], s: m });
  }
  // (The way out: square to the chord through its neighbours; straight down on the floor, straight up at the roof's middle.)
  for (let k = 0; k < out.length; k++) {
    const [p, q] = [out[Math.max(0, k - 1)]!.p, out[Math.min(out.length - 1, k + 1)]!.p];
    const [dx, dy] = [q[0] - p[0], q[1] - p[1]];
    const l = Math.hypot(dx, dy) || 1;
    out[k]!.n = out[k]!.p[1] < 1e-9 ? [0, -1] : k === out.length - 1 ? [0, 1] : [dy / l, -dx / l];
  }
  return out;
}

/**
 * Its face, measured on the print model the owner gave as accurate, seen square to its face (outside the repo), and on the show's stills
 * of the set piece (54 in front, 52 and 51 aside): across (m, its port side +) and up the face from its foot on the floor (m; the face
 * some 3.95 m long). The rim round it so wide, the face set back in it so far; the windshield's glass, its upper corners rounded, a block
 * hanging from its head left of the middle, its foot stepped; its bronze frame round it, standing out a little; under it a band, a plate
 * from each side stepping across, a bar along the foot; inside the rim's top a step; fins down the starboard edge and blocks on the port
 * edge (the show's stills: the print model has smaller ones), their faces green.
 */
const RIM = 0.22;
const SUNK = 0.1;
/** Where the measures start up our face: the set-back face's own foot, so far up it from the rim's (SUNK under our face's plane). */
const FACE_FOOT = 0.104;
const lift = (pts: readonly P2[]): P2[] => pts.map(([x, v]) => [x, v + FACE_FOOT]);
/** A quarter of an ellipse from one corner to another, its middle at (cx, cv): corners in order, the first and last left out. */
function corner(cx: number, cv: number, rx: number, rv: number, from: number, to: number, n = 7): P2[] {
  return Array.from({ length: n }, (_, k) => {
    const t = ((from + ((to - from) * (k + 1)) / (n + 1)) * Math.PI) / 180;
    return [cx + rx * Math.cos(t), cv + rv * Math.sin(t)] as P2;
  });
}
const GLASS: readonly P2[] = lift([
  [-1.07, 1.7], [-0.995, 1.55], [-0.66, 1.55], [-0.6, 1.6], [-0.08, 1.6], [0, 1.49], [0.3, 1.49], [0.36, 1.6], [1, 1.6], [1.07, 1.69],
  [1.07, 2.45], ...corner(0.7, 2.45, 0.37, 0.56, 0, 90), [0.7, 3.01], [-0.08, 3.01], [-0.145, 2.9], [-0.49, 2.9], [-0.54, 3.01], [-0.69, 3.01],
  ...corner(-0.69, 2.42, 0.38, 0.59, 90, 180), [-1.07, 2.42],
]);
const FRAME: readonly P2[] = lift([
  [-1.195, 1.6], [-1.06, 1.395], [-0.605, 1.395], [-0.545, 1.468], [-0.145, 1.468], [-0.067, 1.318], [0.36, 1.318], [0.42, 1.445], [1.05, 1.445],
  [1.195, 1.6], [1.195, 2.45], ...corner(0.74, 2.45, 0.455, 0.69, 0, 90), [0.74, 3.14], [-0.15, 3.14], [-0.21, 3.02], [-0.4, 3.02], [-0.46, 3.14],
  [-0.68, 3.14], ...corner(-0.68, 2.45, 0.515, 0.69, 90, 180), [-1.195, 2.45],
]);
const FRAME_UP = 0.045;
/** The plates under the windshield, standing out of the face so far: the band under the frame, a plate from each side, the bar. */
const FACE_PLATES: readonly { poly: readonly P2[]; up: number; tone: number }[] = ([
  {
    poly: [
      [-1.25, 1.24], [-1.18, 1.31], [-0.14, 1.31], [-0.08, 1.21], [0.37, 1.21], [0.4, 1.11], [0.57, 1.11], [0.615, 1.21], [1.1, 1.21], [1.21, 1.11],
      [1.21, 1.6], [1.195, 1.6], [1.05, 1.445], [0.42, 1.445], [0.36, 1.318], [-0.067, 1.318], [-0.145, 1.468], [-0.545, 1.468], [-0.605, 1.395],
      [-1.06, 1.395], [-1.195, 1.6], [-1.25, 1.6],
    ],
    up: 0.035,
    tone: 1.04,
  },
  {
    poly: [[-1.25, 0.81], [-1.04, 0.81], [-0.99, 0.89], [-0.25, 0.89], [-0.16, 0.99], [-0.5, 0.99], [-0.575, 1.1], [-1.25, 1.1]],
    up: 0.035,
    tone: 1.02,
  },
  {
    poly: [
      [1.04, 0.43], [0.67, 0.43], [0.605, 0.52], [0.2, 0.52], [0.15, 0.595], [-0.31, 0.595], [-0.39, 0.675], [-0.225, 0.675], [-0.11, 0.755],
      [0.39, 0.755], [0.45, 0.84], [0.9, 0.84], [0.96, 0.95], [1.21, 0.95], [1.21, 0.43],
    ],
    up: 0.035,
    tone: 1.02,
  },
  { poly: [[-1.04, 0.16], [1.04, 0.16], [1.04, 0.33], [-1.04, 0.33]], up: 0.045, tone: 1.1 },
] as { poly: readonly P2[]; up: number; tone: number }[]).map((p) => ({ ...p, poly: lift(p.poly) }));
/** The face's other lines: down the left from the left plate to the bar. */
const FACE_LINES: readonly (readonly P2[])[] = [lift([[-1.225, 0.81], [-1.225, 0.48], [-1.125, 0.48], [-1.04, 0.36], [-1.04, 0.16]])];
/** Inside the rim's top, a step: so deep down the face from the rim, down to so far up the face at its ends. */
const TOP_STEP = { deep: 0.09, from: 3.07 + FACE_FOOT, up: 0.05 };
/** Down the starboard edge two fins, on the port edge two blocks: where up the face, how far in from the edge, how far they stand out. */
const FINS: readonly { side: -1 | 1; v: readonly [number, number]; deep: number; out: number }[] = [
  { side: -1, v: [2.0, 2.53], deep: 0.09, out: 0.16 },
  { side: -1, v: [1.25, 1.91], deep: 0.09, out: 0.18 },
  { side: 1, v: [2.04, 2.42], deep: 0.16, out: 0.12 },
  { side: 1, v: [1.68, 1.98], deep: 0.16, out: 0.1 },
];
const GREEN: V3 = [0.22, 0.29, 0.25];
/**
 * Its sides, the same on both, measured on the print model the owner gave as accurate, laid flat on our own hull (outside the repo), and
 * checked on the show's stills from either side (63, 61, 51): along it from its rear end (m) and round it from the floor's middle (m; the
 * floor's edge some 1.58 m round, the roof's middle 5.42). Grooves (dark lines, so wide): the long lines under the roof's shoulder and along
 * the waist, the pod's housing (its top edge diving aft, its rear end aslant), the chevrons by the nose, the lines low down.
 */
const SIDE_GROOVES: readonly (readonly P2[])[] = [
  [[4.245, 4.65], [4.245, 4.75], [4.925, 4.75], [5.195, 5.4]],
  [[4.245, 4.65], [4.975, 4.65], [5.285, 5.4]],
  [[0.105, 4.47], [6.275, 4.47], [6.335, 4.34], [5.285, 4.34], [5.115, 4.08], [6.715, 4.08]],
  [[0.145, 4.33], [1.265, 4.33], [1.915, 3.92], [4.845, 3.92], [4.555, 3.58], [4.215, 3.58], [3.955, 3.55], [3.815, 3.34], [3.435, 3.34], [3.365, 3.43]],
  [[0.795, 3.52], [1.925, 3.52], [1.925, 3.58], [2.515, 3.58], [2.935, 3.3], [4.515, 3.3]],
  [[0.855, 3.34], [1.925, 3.34], [1.925, 3.46], [2.485, 3.46], [2.815, 3.26]],
  [[0.135, 3.26], [2.795, 3.26], [3.335, 2.83], [4.505, 2.82], [4.925, 2.42], [4.385, 1.83]],
  [[4.215, 3.46], [5.115, 3.46], [5.515, 3.13], [5.115, 2.82]],
  [
    [4.995, 3.92], [4.715, 3.58], [5.195, 3.58], [5.735, 3.11], [5.315, 2.82], [6.195, 2.82], [6.475, 2.57], [7.545, 2.57], [7.665, 2.44], [6.415, 2.44],
    [6.145, 2.69], [4.975, 2.69], [5.385, 2.3], [4.795, 1.64],
  ],
  [[5.825, 2.99], [6.015, 3.13], [7.405, 3.13]],
  [[5.825, 2.99], [6.825, 2.99], [7.025, 2.82], [7.715, 2.82]],
  [[1.715, 2.63], [2.435, 2.63], [2.625, 2.47], [3.435, 2.47], [3.605, 2.33], [4.435, 2.33]],
  [[1.715, 2.63], [1.875, 2.47], [2.415, 2.47], [2.605, 2.28], [4.435, 2.28]],
  [[0.915, 2.7], [2.815, 2.7], [2.985, 2.57]],
  [[3.195, 2.75], [3.985, 2.75]],
  [[3.365, 2.65], [4.055, 2.65]],
  [[0.385, 2.51], [1.525, 2.51], [2.575, 1.7]],
  [[0.815, 2.51], [1.195, 1.7]],
  [[5.555, 2.25], [5.955, 2.25], [6.035, 2.33], [6.275, 2.33], [6.415, 2.2], [7.835, 2.2], [7.905, 2.12], [6.505, 2.12]],
  [[5.555, 2.25], [5.645, 2.15], [6.115, 2.15], [6.285, 2.01], [6.525, 2.01], [6.615, 2.12]],
  [[6.735, 2.03], [8.265, 2.03], [8.335, 2.08], [8.695, 2.08]],
  [[5.885, 1.7], [6.005, 1.85], [6.715, 1.85], [6.815, 1.97]],
  [[5.885, 1.7], [8.715, 1.7]],
  [[2.625, 1.92], [2.715, 1.83], [3.295, 1.83], [3.385, 1.95], [4.265, 1.95]],
];
const SIDE_GROOVE = 0.065;
/**
 * Its rear, the ramp's face, measured on the print model the owner gave as accurate seen square to it from behind (outside the repo), with
 * the card's view from behind and the show's clip of it flying off: across (m, its port side +) and up the rear from the floor (m). The rim
 * round it in pieces; the rear set back in it; the door, its top corners cut, a step in its top edge; on it a plate like a tower, its legs
 * splaying low down; on that its middle standing out further, a notch at its head, a pointed arch cut out between its legs; under the door
 * the slot of the ramp's hinge, a post at each end; slots and lines on the rear each side of the door, not the same on both.
 */
const REAR_RIM = 0.17;
const REAR_SUNK = 0.06;
/** How far out of the rear (set back in its rim) the door stands, the tower on it, and the tower's middle (the print model: some 20, 26, 30 cm). */
const REAR_UP = { door: 0.14, tower: 0.19, middle: 0.23 };
/** Where the rear's rim is cut into pieces: across at its top's two ends, and up each side. */
const REAR_GAPS: readonly ((p: P2) => boolean)[] = [(p) => Math.abs(Math.abs(p[0]) - 0.95) < 0.05 && p[1] > 2.4, (p) => Math.abs(p[1] - 2.02) < 0.05];
const DOOR: readonly P2[] = [
  [-0.84, 0.16], [0.84, 0.16], [0.84, 2.61], [0.585, 2.89], [0.235, 2.89], [0.22, 2.83], [-0.22, 2.83], [-0.235, 2.89], [-0.585, 2.89], [-0.84, 2.61],
];
const TOWER: readonly P2[] = [
  [-0.617, 0.18], [0.617, 0.18], [0.617, 0.55], [0.533, 0.7], [0.533, 2.43], [0.367, 2.65], [-0.367, 2.65], [-0.533, 2.43], [-0.533, 0.7], [-0.617, 0.55],
];
const TOWER_MIDDLE: readonly P2[] = [
  [-0.493, 0.407], [-0.41, 0.407], [-0.41, 0.317], [-0.16, 0.317], [-0.16, 0.867], [0, 1.067], [0.16, 0.867], [0.16, 0.317], [0.41, 0.317],
  [0.41, 0.407], [0.493, 0.407], [0.493, 0.95], [0.317, 1.133], [0.317, 2.35], [0.16, 2.517], [0.16, 2.367], [-0.16, 2.367], [-0.16, 2.517],
  [-0.323, 2.35], [-0.323, 1.133], [-0.493, 0.95],
];
const HINGE: readonly P2[] = [[-0.77, 0.02], [0.77, 0.02], [0.77, 0.14], [-0.77, 0.14]];
const HINGE_POSTS: readonly (readonly P2[])[] = [[[-0.84, 0.06], [-0.77, 0.06], [-0.77, 0.16], [-0.84, 0.16]], [[0.77, 0.06], [0.84, 0.06], [0.84, 0.16], [0.77, 0.16]]];
/** Slots in the rear beside the door (dark, in a raised frame), and lines. */
const REAR_SLOTS: readonly (readonly P2[])[] = [[[1.333, 0.967], [1.433, 0.967], [1.433, 1.267], [1.333, 1.267]], [[-1.43, 0.4], [-1.35, 0.4], [-1.35, 0.7], [-1.43, 0.7]]];
const REAR_LINES: readonly (readonly P2[])[] = [
  [[1.5, 1.87], [1.267, 1.567], [1.267, 0.6]],
  [[1.267, 2.2], [1.45, 2.5]],
  [[-1.14, 1.07], [-1.14, 2.47]],
  [[-1.367, 1.5], [-1.483, 1.65], [-1.483, 2.1]],
];
/** The plates that stand out of its sides (so far): along the roof's side, a band under it, the six-sided plate over the pod's slot. */
const SIDE_PLATES: readonly { poly: readonly P2[]; up: number }[] = [
  {
    poly: [[0.375, 4.93], [4.655, 4.93], [4.735, 5.02], [4.735, 5.13], [4.245, 5.13], [4.245, 5.07], [1.455, 5.07], [1.455, 4.99], [0.955, 4.99], [0.955, 5.07], [0.375, 5.07]],
    up: 0.025,
  },
  { poly: [[1.575, 4.33], [5.145, 4.33], [4.965, 4.06], [1.925, 4.06]], up: 0.025 },
  { poly: [[2.865, 2.96], [3.115, 3.12], [4.245, 3.12], [4.465, 2.96], [4.245, 2.8], [3.115, 2.8]], up: 0.035 },
];

/** A polygon with a hole in it as one outline, through a cut from the hole's corner furthest right to the outline's nearest corner. */
function withHole(outer: readonly P2[], hole: readonly P2[]): P2[] {
  const o = area2(outer) > 0 ? [...outer] : [...outer].reverse();
  const h = area2(hole) > 0 ? [...hole].reverse() : [...hole];
  let hi = 0;
  for (let i = 1; i < h.length; i++) if (h[i]![0] > h[hi]![0]) hi = i;
  let oi = 0;
  let best = Infinity;
  for (let i = 0; i < o.length; i++) {
    if (o[i]![0] < h[hi]![0]) continue;
    const d = Math.hypot(o[i]![0] - h[hi]![0], o[i]![1] - h[hi]![1]);
    if (d < best) [best, oi] = [d, i];
  }
  const ring = [...h.slice(hi), ...h.slice(0, hi + 1)];
  return [...o.slice(0, oi + 1), ...ring, ...o.slice(oi)];
}

type Corner = { p: V3; n: V3; l?: P2 };
const FAR: P2 = [500, 500];
class Mesh {
  out: number[] = [];
  /** A convex polygon, wound to be seen from where `facing` points (or its corners' normals). */
  poly(c: readonly Corner[], col: V3, mat: number, how: { facing?: V3; size?: P2; edges?: number } = {}) {
    if (c.length < 3) return;
    const g: V3 = [0, 0, 0];
    for (let i = 0; i < c.length; i++) {
      const [a, b] = [c[i]!.p, c[(i + 1) % c.length]!.p];
      g[0] += (a[1] - b[1]) * (a[2] + b[2]);
      g[1] += (a[2] - b[2]) * (a[0] + b[0]);
      g[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    if (Math.hypot(g[0], g[1], g[2]) < 1e-12) return;
    const want = how.facing ?? c.reduce<V3>((s, q) => add(s, q.n), [0, 0, 0]);
    const cc = dot(g, want) < 0 ? [...c].reverse() : c;
    const [su, sv] = how.size ?? [1000, 1000];
    for (let k = 1; k + 1 < cc.length; k++)
      for (const q of [cc[0]!, cc[k]!, cc[k + 1]!]) {
        const l = q.l ?? FAR;
        this.out.push(...q.p, ...q.n, ...col, l[0], l[1], su, sv, mat, how.edges ?? 0, 0);
      }
  }
  /** A flat one, facing `n`. */
  flat(points: readonly V3[], n: V3, col: V3, mat: number) {
    this.poly(points.map((p) => ({ p, n })), col, mat, { facing: n });
  }
  /** A polygon laid on a surface so far off it, facing out of it (or into it). */
  laid(surf: Surface, poly: readonly P2[], h: number, col: V3, mat: number, inward = false) {
    for (const [i, j, k] of triangles(poly))
      for (const piece of pieces([poly[i]!, poly[j]!, poly[k]!], surf.bends)) {
        const corners = piece.map(([a, b]): Corner => {
          const n = surf.out(a, b);
          return { p: surf.at(a, b, h), n: inward ? mul(n, -1) : n };
        });
        this.poly(corners, col, mat, { facing: corners.reduce<V3>((m, c) => add(m, c.n), [0, 0, 0]) });
      }
  }
  /** A wall along an outline on a surface, from one height off it to another, facing away from the outline's inside (or into it). */
  wall(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number, inward = false) {
    const ccw = area2(poly) > 0;
    for (let i = 0; i < poly.length; i++) {
      const [a, b] = [poly[i]!, poly[(i + 1) % poly.length]!];
      const quad = [surf.at(a[0], a[1], lo), surf.at(b[0], b[1], lo), surf.at(b[0], b[1], hi), surf.at(a[0], a[1], hi)];
      // (Out of an anticlockwise outline: to the right of each edge; square to the wall as it stands, which may lean.)
      const along = sub(surf.at(b[0], b[1], 0), surf.at(a[0], a[1], 0));
      const rise = sub(surf.at(a[0], a[1], hi), surf.at(a[0], a[1], lo));
      let out = unit(cross(along, surf.out(a[0], a[1])));
      if (!ccw) out = mul(out, -1);
      if (inward) out = mul(out, -1);
      const square = unit(cross(along, rise));
      if (Math.hypot(...rise) > 1e-9) out = dot(square, out) >= 0 ? square : mul(square, -1);
      const tall = Math.abs(hi - lo) || 1;
      this.poly(quad.map((p, k): Corner => ({ p, n: out, l: [0, k < 2 ? 0 : tall] })), col, mat, { facing: out, size: [1, tall], edges: WALL });
    }
  }
  /** A slab: an outline standing on a surface from `lo` to `hi`, its top and its walls. */
  slab(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number) {
    this.laid(surf, poly, hi, col, mat);
    this.wall(surf, poly, lo, hi, mul(col, 0.86), mat);
  }
  /**
   * A groove: a dark line on a surface, lying on what is so far off it; along its lower side (its far side if it runs up and down) a pale
   * lip, the groove's wall that faces up catching the light, as on the set piece's sunlit stills.
   */
  groove(surf: Surface, line: readonly P2[], wide: number, h: number) {
    for (const quad of ribbon(line, wide / 2)) this.laid(surf, quad, h + 0.003, COLOURS[MAT.gap]!, MAT.gap);
    for (let i = 0; i + 1 < line.length; i++) {
      const [a, b] = [line[i]!, line[i + 1]!];
      const [du, dv] = [b[0] - a[0], b[1] - a[1]];
      const l = Math.hypot(du, dv) || 1;
      // (Square to the line, towards its lower side: lower in b, or further along in a for a line running up and down.)
      let [nu, nv] = [-dv / l, du / l];
      if (Math.abs(dv) < Math.abs(du) ? nv > 0 : nu < 0) [nu, nv] = [-nu, -nv];
      const [o, w] = [wide / 2, Math.min(0.012, wide * 0.25)];
      const lip: P2[] = [
        [a[0] + nu * o, a[1] + nv * o],
        [b[0] + nu * o, b[1] + nv * o],
        [b[0] + nu * (o + w), b[1] + nv * (o + w)],
        [a[0] + nu * (o + w), a[1] + nv * (o + w)],
      ];
      this.laid(surf, lip, h + 0.003, mul(COLOURS[MAT.hull]!, 1.45), MAT.hull);
    }
  }
}

/** Its ends: where the nose's face, the chin and the rear are so high up (z), and the ways out of them. */
export function ends(s: Shape = SHAPE) {
  const front = s.long / 2;
  const rear = -s.long / 2;
  const faceAt = (y: number) => front - ((y - s.lip) * s.noseRun) / (s.tall - s.lip);
  const chinAt = (y: number) => front - ((s.lip - y) * s.chinRun) / Math.max(s.lip, 1e-6);
  const noseAt = (y: number) => (y >= s.lip ? faceAt(y) : chinAt(y));
  const rearAt = (y: number) => rear + ((s.tall - y) * s.rearRun) / s.tall;
  const faceOut = unit([0, s.noseRun, s.tall - s.lip]);
  const chinOut = unit([0, -s.chinRun, s.lip]);
  const rearOut = unit([0, -s.rearRun, -s.tall]);
  return { front, rear, faceAt, chinAt, noseAt, rearAt, faceOut, chinOut, rearOut };
}

export type Jumper = {
  /** Its hull and cabin, and its panes of glass (drawn after, see-through): triangles, STRIDE floats a corner. */
  solid: Float32Array;
  glass: Float32Array;
  /** A sphere that holds it. */
  centre: V3;
  radius: number;
};

/** The puddle jumper, its pods in, on the ground at y = 0, its nose towards +z, its port side +x. */
export function makeJumper(s: Shape = SHAPE): Jumper {
  const solid = new Mesh();
  const glass = new Mesh();
  const HULL = COLOURS[MAT.hull]!;
  const e = ends(s);
  const half = section(s, 0.04, [s.lip]);
  void half;
  // Round the whole section: its port half, then its starboard half back down.
  const ring = [...half, ...half.slice(1, -1).reverse().map((c) => ({ p: [-c.p[0], c.p[1]] as P2, n: [-c.n[0], c.n[1]] as P2, s: 0 }))];
  const N = ring.length;
  // --- The tube, from the rear's cut to the nose's.
  for (let i = 0; i < N; i++) {
    const [a, b] = [ring[i]!, ring[(i + 1) % N]!];
    const at = (c: typeof a, z: number): Corner => ({ p: [c.p[0], c.p[1], z], n: [c.n[0], c.n[1], 0] });
    solid.poly([at(a, e.rearAt(a.p[1])), at(b, e.rearAt(b.p[1])), at(b, e.noseAt(b.p[1])), at(a, e.noseAt(a.p[1]))], HULL, MAT.hull);
  }
  // --- Its ends: the nose's face over the lip, the chin under it, the rear.
  const cap = (keep: (y: number) => boolean, z: (y: number) => number, n: V3, col: V3 = HULL) => {
    const pts = ring.filter((c) => keep(c.p[1])).map((c): V3 => [c.p[0], c.p[1], z(c.p[1])]);
    const mid = mul(pts.reduce<V3>((m, p) => add(m, p), [0, 0, 0]), 1 / pts.length);
    for (let i = 0; i < pts.length; i++) solid.flat([mid, pts[i]!, pts[(i + 1) % pts.length]!], n, col, MAT.hull);
  };
  face(solid, glass, s, ring.map((c) => c.p));
  sides(solid, s, half);
  rear(solid, s, ring.map((c) => c.p));
  cabin(solid, s, half);
  // (The chin under the lip, dark as on the set piece: in the shade of the lip, its plates and slots.)
  cap((y) => y <= s.lip + 1e-9, e.chinAt, e.chinOut, COLOURS[MAT.belly]!);

  const solidF = new Float32Array(solid.out);
  const glassF = new Float32Array(glass.out);
  // (A sphere round it all.)
  let lo: V3 = [Infinity, Infinity, Infinity];
  let hi: V3 = [-Infinity, -Infinity, -Infinity];
  for (let k = 0; k < solidF.length; k += STRIDE) {
    lo = [Math.min(lo[0], solidF[k]!), Math.min(lo[1], solidF[k + 1]!), Math.min(lo[2], solidF[k + 2]!)];
    hi = [Math.max(hi[0], solidF[k]!), Math.max(hi[1], solidF[k + 1]!), Math.max(hi[2], solidF[k + 2]!)];
  }
  const centre = mul(add(lo, hi), 0.5);
  let radius = 0;
  for (let k = 0; k < solidF.length; k += STRIDE) radius = Math.max(radius, Math.hypot(solidF[k]! - centre[0], solidF[k + 1]! - centre[1], solidF[k + 2]! - centre[2]));
  return { solid: solidF, glass: glassF, centre, radius };
}

/** The nose's face: the rim round it, the face set back in it, the windshield and its frame, the grooves, the hood, the fins and blocks. */
function face(solid: Mesh, glass: Mesh, s: Shape, ring: readonly P2[]) {
  const e = ends(s);
  const up = unit([0, s.tall - s.lip, -s.noseRun]);
  const surf: Surface = {
    at: (x, v, h) => [x + e.faceOut[0] * h, s.lip + up[1] * v + e.faceOut[1] * h, e.front + up[2] * v + e.faceOut[2] * h],
    out: () => e.faceOut,
    bends: [],
  };
  const HULL = COLOURS[MAT.hull]!;
  // Its outline: the section over the lip, up the face.
  const outline = ring.filter((p) => p[1] >= s.lip - 1e-9).map(([x, y]): P2 => [x, (y - s.lip) / up[1]]);
  const inner = inset(outline, RIM);
  // The rim, flush with the cut; its inner side down to the face, set back in it.
  for (let i = 0; i < outline.length; i++) {
    const k = (i + 1) % outline.length;
    solid.laid(surf, [outline[i]!, outline[k]!, inner[k]!, inner[i]!], 0, mul(HULL, 1.04), MAT.hull);
  }
  solid.wall(surf, inner, -SUNK, 0, mul(HULL, 0.8), MAT.hull, true);
  solid.groove(surf, [...inner, inner[0]!], 0.035, -SUNK);
  // Inside the rim's top, a step: the rim's inner edge and a band under it, standing out of the face.
  const top = (p: P2) => p[1] >= TOP_STEP.from;
  const step: P2[] = [...inner.filter(top).sort((p, q) => q[0] - p[0]), ...inset(outline, RIM + TOP_STEP.deep).filter(top).sort((p, q) => p[0] - q[0])];
  if (step.length > 3) solid.slab(surf, step, -SUNK, -SUNK + TOP_STEP.up, mul(HULL, 0.98), MAT.hull);
  // The face, the frame's opening cut out of it; the frame standing on it, the glass behind.
  solid.laid(surf, withHole(inner, FRAME), -SUNK, HULL, MAT.hull);
  solid.laid(surf, withHole(FRAME, GLASS), -SUNK + FRAME_UP, COLOURS[MAT.bezel]!, MAT.bezel);
  solid.wall(surf, FRAME, -SUNK, -SUNK + FRAME_UP, mul(COLOURS[MAT.bezel]!, 0.8), MAT.bezel);
  solid.wall(surf, GLASS, -SUNK - 0.12, -SUNK + FRAME_UP, mul(COLOURS[MAT.bezel]!, 0.7), MAT.bezel, true);
  glass.laid(surf, GLASS, -SUNK - 0.05, COLOURS[MAT.glass]!, MAT.glass);
  // The plates under it, each with a dark line round its foot; the face's other lines.
  for (const pl of FACE_PLATES) {
    solid.slab(surf, pl.poly, -SUNK, -SUNK + pl.up, mul(HULL, pl.tone), MAT.hull);
    solid.groove(surf, [...pl.poly, pl.poly[0]!], 0.02, -SUNK);
  }
  for (const line of FACE_LINES) solid.groove(surf, line, 0.03, -SUNK);
  // The fins and blocks: the rim's edge between two heights up the face, standing out.
  const ahead: Surface = { at: (x, v, h) => add(surf.at(x, v, 0), [0, 0, h]), out: () => e.faceOut, bends: [] };
  for (const f of FINS) {
    const edge = outline.filter(([x, v]) => Math.sign(x) === f.side && v >= f.v[0] && v <= f.v[1]);
    if (edge.length < 2) continue;
    const back = inset(outline, f.deep).filter(([x, v]) => Math.sign(x) === f.side && v >= f.v[0] && v <= f.v[1]);
    const poly: P2[] = [...edge, ...back.reverse()];
    solid.slab(ahead, poly, 0, f.out, GREEN, MAT.hull);
  }
}

/** The rear: the rim round it in pieces, the ramp's face set in it, the door and the plates on it, the hinge's slot, the slots and lines. */
function rear(solid: Mesh, s: Shape, ring: readonly P2[]) {
  const e = ends(s);
  const up = unit([0, s.tall, -s.rearRun]);
  const surf: Surface = {
    at: (x, v, h) => [x + e.rearOut[0] * h, up[1] * v + e.rearOut[1] * h, e.rearAt(0) + up[2] * v + e.rearOut[2] * h],
    out: () => e.rearOut,
    bends: [],
  };
  const HULL = COLOURS[MAT.hull]!;
  const outline = ring.map(([x, y]): P2 => [x, y / up[1]]);
  const inner = inset(outline, REAR_RIM);
  // The rim, in pieces: the gaps between them down to the rear.
  for (let i = 0; i < outline.length; i++) {
    const k = (i + 1) % outline.length;
    const quad: P2[] = [outline[i]!, outline[k]!, inner[k]!, inner[i]!];
    const mid: P2 = [(outline[i]![0] + outline[k]![0]) / 2, (outline[i]![1] + outline[k]![1]) / 2];
    const gap = REAR_GAPS.some((g) => g(mid)) && mid[1] > 0.3;
    solid.laid(surf, quad, gap ? -REAR_SUNK : 0, gap ? COLOURS[MAT.gap]! : mul(HULL, 1.04), gap ? MAT.gap : MAT.hull);
  }
  solid.wall(surf, inner, -REAR_SUNK, 0, mul(HULL, 0.8), MAT.hull, true);
  solid.groove(surf, [...inner, inner[0]!], 0.03, -REAR_SUNK);
  // The rear, set back; the door on it, the tower on the door, its middle on the tower.
  solid.laid(surf, inner, -REAR_SUNK, mul(HULL, 0.97), MAT.hull);
  solid.slab(surf, DOOR, -REAR_SUNK, -REAR_SUNK + REAR_UP.door, mul(HULL, 1.02), MAT.hull);
  solid.groove(surf, [...DOOR, DOOR[0]!], 0.025, -REAR_SUNK);
  solid.slab(surf, TOWER, -REAR_SUNK + REAR_UP.door, -REAR_SUNK + REAR_UP.tower, mul(HULL, 1.05), MAT.hull);
  solid.slab(surf, TOWER_MIDDLE, -REAR_SUNK + REAR_UP.tower, -REAR_SUNK + REAR_UP.middle, mul(HULL, 1.08), MAT.hull);
  // (A dark line round the foot of each, as round the face's plates.)
  solid.groove(surf, [...TOWER, TOWER[0]!], 0.02, -REAR_SUNK + REAR_UP.door);
  solid.groove(surf, [...TOWER_MIDDLE, TOWER_MIDDLE[0]!], 0.02, -REAR_SUNK + REAR_UP.tower);
  // The hinge's slot under the door, dark, a post at each end.
  solid.laid(surf, HINGE, -REAR_SUNK + 0.002, COLOURS[MAT.gap]!, MAT.gap);
  for (const post of HINGE_POSTS) solid.slab(surf, post, -REAR_SUNK, -REAR_SUNK + REAR_UP.door, mul(HULL, 0.9), MAT.hull);
  // Beside the door: slots in raised frames, lines.
  for (const slot of REAR_SLOTS) {
    const frame = inset(slot, -0.02);
    solid.slab(surf, frame, -REAR_SUNK, -REAR_SUNK + 0.025, mul(HULL, 1.06), MAT.hull);
    solid.laid(surf, slot, -REAR_SUNK + 0.027, COLOURS[MAT.gap]!, MAT.gap);
  }
  for (const line of REAR_LINES) solid.groove(surf, line, 0.03, -REAR_SUNK);
}

/** Its sides' grooves and plates, laid on the tube round its section, both sides the same. */
function sides(solid: Mesh, s: Shape, half: readonly { p: P2; n: P2; s: number }[]) {
  const e = ends(s);
  const round = (r: number) => {
    let k = 1;
    while (k < half.length - 1 && half[k]!.s < r) k++;
    const [a, b] = [half[k - 1]!, half[k]!];
    const t = Math.max(0, Math.min(1, (r - a.s) / (b.s - a.s || 1)));
    const n = unit([a.n[0] + (b.n[0] - a.n[0]) * t, a.n[1] + (b.n[1] - a.n[1]) * t, 0]);
    return { x: a.p[0] + (b.p[0] - a.p[0]) * t, y: a.p[1] + (b.p[1] - a.p[1]) * t, n };
  };
  const HULL = COLOURS[MAT.hull]!;
  for (const side of [1, -1]) {
    const surf: Surface = {
      at: (u, r, h) => {
        const q = round(r);
        return [side * (q.x + q.n[0] * h), q.y + q.n[1] * h, e.rear + u];
      },
      out: (_u, r) => {
        const q = round(r);
        return [side * q.n[0], q.n[1], 0];
      },
      bends: half.map((c) => c.s),
    };
    // (Only where the hull is: between the rear and the nose's rim at each height, a little in from both; lines cut where they leave it.)
    const inside = (u: number, r: number) => {
      const y = round(r).y;
      return u >= ((s.tall - y) * s.rearRun) / s.tall + 0.08 && u <= s.long - (y * s.noseRun) / s.tall - 0.3;
    };
    for (const line of SIDE_GROOVES) {
      // (Each segment kept whole where both ends are in, cut where it crosses out: the crossing found by halving.)
      const cross = (p: P2, q: P2) => {
        let [lo, hi] = [0, 1];
        for (let k = 0; k < 20; k++) {
          const m = (lo + hi) / 2;
          if (inside(p[0] + (q[0] - p[0]) * m, p[1] + (q[1] - p[1]) * m) === inside(p[0], p[1])) lo = m;
          else hi = m;
        }
        const t = inside(p[0], p[1]) ? lo : hi;
        return [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t] as P2;
      };
      let run: P2[] = inside(line[0]![0], line[0]![1]) ? [line[0]!] : [];
      for (let i = 0; i + 1 < line.length; i++) {
        const [a, b] = [line[i]!, line[i + 1]!];
        const [ina, inb] = [inside(a[0], a[1]), inside(b[0], b[1])];
        if (ina && inb) run.push(b);
        else if (ina) {
          run.push(cross(a, b));
          if (run.length > 1) solid.groove(surf, run, SIDE_GROOVE, 0);
          run = [];
        } else if (inb) run = [cross(a, b), b];
      }
      if (run.length > 1) solid.groove(surf, run, SIDE_GROOVE, 0);
    }
    for (const pl of SIDE_PLATES) solid.slab(surf, side > 0 ? pl.poly : [...pl.poly].reverse(), -0.01, pl.up, mul(HULL, 1.05), MAT.hull);
  }
}

/** How thick its skin is round the cabin, m; how high the cabin's floor is. */
const WALL_IN = 0.15;
const FLOOR = 0.35;

/**
 * The cockpit's lit things and where they are, as the set's still through the windshield's opening shows them (36): the dialling keys
 * in rows; small keys; six-sided panels down the walls, blue-violet and pale (aft of the console's front, m; up from the ground, m;
 * across, m); the screens either side of the doorway; how far aft of the console's front the bulkhead stands, m.
 */
const KEYS: V3 = [0.95, 0.9, 0.82];
const PANEL_BLUE: V3 = [0.42, 0.4, 1];
const PANEL_PALE: V3 = [0.86, 0.85, 0.76];
const SCREEN: V3 = [0.74, 0.77, 0.74];
const STARBOARD_PANELS: readonly { aft: number; up: number; r: number; blue: boolean }[] = [
  { aft: 0.75, up: 1.25, r: 0.13, blue: true },
  { aft: 1.15, up: 1.3, r: 0.17, blue: false },
  { aft: 1.6, up: 1.45, r: 0.16, blue: true },
  { aft: 2.0, up: 1.35, r: 0.17, blue: false },
  { aft: 1.9, up: 1.85, r: 0.1, blue: true },
];
const PORT_PANELS: readonly { aft: number; up: number; r: number; blue: boolean }[] = [
  { aft: 0.8, up: 1.3, r: 0.15, blue: false },
  { aft: 1.2, up: 1.25, r: 0.15, blue: true },
  { aft: 1.6, up: 1.4, r: 0.17, blue: false },
  { aft: 2.0, up: 1.45, r: 0.14, blue: true },
  { aft: 1.85, up: 1.88, r: 0.1, blue: true },
];
const BULKHEAD = 2.3;

/**
 * The cabin, seen through the windshield: its walls the skin's inside, its floor; the cockpit as the set's still through the windshield's
 * opening shows it (36): the console under the glass, two seats behind it, lit panels down its walls, a bulkhead behind them with a
 * doorway and two screens. (Its ceiling's lights are left out: they are on the face's inside, which nothing outside can see through the
 * glass.)
 */
function cabin(solid: Mesh, s: Shape, half: readonly { p: P2; n: P2; s: number }[]) {
  const e = ends(s);
  const IN = COLOURS[MAT.cabin]!;
  // (The skin's inside: the section moved in, over the floor; from the rear's inside to the face's.)
  const arch = half.filter((c) => c.p[1] - c.n[1] * WALL_IN >= FLOOR).map((c): P2 => [c.p[0] - c.n[0] * WALL_IN, c.p[1] - c.n[1] * WALL_IN]);
  const pts: P2[] = [[arch[0]![0], FLOOR], ...arch, ...arch.slice(0, -1).reverse().map(([x, y]): P2 => [-x, y]), [-arch[0]![0], FLOOR]];
  const fore = (y: number) => Math.min(e.front + (-WALL_IN - (y - s.lip) * e.faceOut[1]) / e.faceOut[2], e.chinAt(y) - WALL_IN);
  const aft = (y: number) => e.rearAt(y) + WALL_IN * 1.2;
  for (let i = 0; i + 1 < pts.length; i++) {
    const [a, b] = [pts[i]!, pts[i + 1]!];
    const n = unit([-(b[1] - a[1]), b[0] - a[0], 0]);
    const inward: V3 = [-n[0], -n[1], 0];
    solid.flat([[a[0], a[1], aft(a[1])], [b[0], b[1], aft(b[1])], [b[0], b[1], fore(b[1])], [a[0], a[1], fore(a[1])]], dot(inward, [-(a[0] + b[0]) / 2, 1.4 - (a[1] + b[1]) / 2, 0]) > 0 ? inward : mul(inward, -1), IN, MAT.cabin);
  }
  // Its two ends, seen from inside: the rear wall; the face's inside, the window cut out of it.
  const ring = pts.map(([x, y]): V3 => [x, y, aft(y)]);
  const mid = mul(ring.reduce<V3>((m, p) => add(m, p), [0, 0, 0]), 1 / ring.length);
  for (let i = 0; i < ring.length; i++) solid.flat([mid, ring[i]!, ring[(i + 1) % ring.length]!], mul(e.rearOut, -1), mul(IN, 0.9), MAT.cabin);
  const up = unit([0, s.tall - s.lip, -s.noseRun]);
  const surf: Surface = { at: (x, v, h) => [x + e.faceOut[0] * h, s.lip + up[1] * v + e.faceOut[1] * h, e.front + up[2] * v + e.faceOut[2] * h], out: () => e.faceOut, bends: [] };
  const inner = pts.filter(([, y]) => y >= s.lip).map(([x, y]): P2 => [x, (y - s.lip) / up[1]]);
  solid.laid(surf, withHole(inner, GLASS), -WALL_IN, mul(IN, 0.9), MAT.cabin, true);
  // The floor.
  const zf = fore(FLOOR);
  const za = aft(FLOOR);
  const xf = Math.abs(pts[0]![0]);
  solid.flat([[-xf, FLOOR, za], [xf, FLOOR, za], [xf, FLOOR, zf], [-xf, FLOOR, zf]], [0, 1, 0], COLOURS[MAT.floor]!, MAT.floor);
  const box = (lo: V3, hi: V3, col: V3, mat: number) => {
    const c = (x: number, y: number, z: number): V3 => [x ? hi[0] : lo[0], y ? hi[1] : lo[1], z ? hi[2] : lo[2]];
    const faces: [V3[], V3][] = [
      [[c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)], [-1, 0, 0]], [[c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)], [1, 0, 0]],
      [[c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)], [0, 1, 0]], [[c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)], [0, -1, 0]],
      [[c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)], [0, 0, -1]], [[c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)], [0, 0, 1]],
    ];
    for (const [f, n] of faces) solid.flat(f, n, col, mat);
  };
  const DARK = mul(IN, 0.55);
  // The console under the window, the cabin's width: in its middle a raised block, its top the dialling keys lit in rows; small lit
  // keys either side.
  const desk = fore(1.15) - 0.05;
  box([-1.2, FLOOR, desk - 0.55], [1.2, 1.05, desk], mul(IN, 0.8), MAT.cabin);
  box([-0.32, 1.05, desk - 0.5], [0.32, 1.13, desk - 0.06], DARK, MAT.cabin);
  for (let k = 0; k < 5; k++) {
    const z = desk - 0.45 + k * 0.08;
    solid.flat([[-0.27, 1.135, z], [0.27, 1.135, z], [0.27, 1.135, z + 0.05], [-0.27, 1.135, z + 0.05]], [0, 1, 0], KEYS, MAT.lamp);
  }
  for (const side of [-1, 1])
    for (const [k, x] of [0.52, 0.72, 0.92].entries()) {
      const z = desk - 0.36 + (k % 2) * 0.12;
      solid.flat([[side * (x - 0.07), 1.055, z], [side * (x + 0.07), 1.055, z], [side * (x + 0.07), 1.055, z + 0.1], [side * (x - 0.07), 1.055, z + 0.1]], [0, 1, 0], k === 1 ? PANEL_PALE : PANEL_BLUE, MAT.lamp);
    }
  // Two grey seats behind it, their backs high, a headrest and two arms each.
  const SEAT = COLOURS[MAT.seat]!;
  for (const x of [-0.6, 0.6]) {
    const z = desk - 1.2;
    box([x - 0.2, FLOOR, z - 0.45], [x + 0.2, 0.62, z - 0.05], mul(SEAT, 0.6), MAT.seat);
    box([x - 0.27, 0.62, z - 0.5], [x + 0.27, 0.78, z], SEAT, MAT.seat);
    box([x - 0.27, 0.78, z - 0.62], [x + 0.27, 1.45, z - 0.48], SEAT, MAT.seat);
    box([x - 0.15, 1.45, z - 0.6], [x + 0.15, 1.66, z - 0.5], mul(SEAT, 1.1), MAT.seat);
    for (const a of [-1, 1]) box([x + a * 0.27 - (a > 0 ? 0 : 0.07), 0.78, z - 0.5], [x + a * 0.27 + (a > 0 ? 0.07 : 0), 0.96, z - 0.06], mul(SEAT, 0.8), MAT.seat);
  }
  // Down each wall six-sided panels glowing, blue-violet and pale, where the face leaves wall enough over them.
  const across = (y: number) => {
    for (let i = 1; i < arch.length; i++) {
      const [a, b] = [arch[i - 1]!, arch[i]!];
      if ((a[1] - y) * (b[1] - y) <= 0 && a[1] !== b[1]) return a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]);
    }
    return arch[0]![0];
  };
  for (const [side, panels] of [[-1, STARBOARD_PANELS], [1, PORT_PANELS]] as const)
    for (const pl of panels) {
      const [z, y, r] = [desk - pl.aft, pl.up, pl.r];
      if (z + r + 0.05 > fore(y + r)) continue;
      const x = side * (Math.min(across(y - r), across(y + r)) - 0.02);
      const hex = (rr: number, dx: number) =>
        Array.from({ length: 6 }, (_, k): V3 => [x - side * dx, y + rr * Math.sin((k * Math.PI) / 3), z + rr * Math.cos((k * Math.PI) / 3)]);
      solid.flat(hex(r + 0.035, 0), [-side, 0, 0], DARK, MAT.cabin);
      solid.flat(hex(r, 0.006), [-side, 0, 0], pl.blue ? PANEL_BLUE : PANEL_PALE, MAT.lamp);
    }
  // Behind the seats a bulkhead across the cabin, a doorway in its middle (the rest of the cabin dark behind it), a lit screen either side.
  const zb = desk - BULKHEAD;
  const wall: Surface = { at: (x, y, h) => [x, y, zb + h], out: () => [0, 0, 1], bends: [] };
  const DOOR_IN = { half: 0.42, top: 2.0 };
  solid.laid(wall, [[DOOR_IN.half, FLOOR], ...pts, [-DOOR_IN.half, FLOOR], [-DOOR_IN.half, DOOR_IN.top], [DOOR_IN.half, DOOR_IN.top]], 0, mul(IN, 0.85), MAT.cabin);
  for (const side of [-1, 1]) {
    const [x0, x1] = [side * 0.58, side * 1.06];
    const frame: P2[] = [[x0, 1.46], [x1, 1.46], [x1, 1.92], [x0, 1.92]];
    const screen: P2[] = [[x0 + side * 0.04, 1.5], [x1 - side * 0.04, 1.5], [x1 - side * 0.04, 1.88], [x0 + side * 0.04, 1.88]];
    solid.laid(wall, side > 0 ? frame : [...frame].reverse(), 0.01, DARK, MAT.cabin);
    solid.laid(wall, side > 0 ? screen : [...screen].reverse(), 0.016, SCREEN, MAT.lamp);
  }
}

/** Where its cabin's lamps are overhead, fore and aft, for glShip.ts's light in it. */
export const LAMPS: readonly V3[] = [[0, SHAPE.tall - 0.45, 1.0], [0, SHAPE.tall - 0.45, -1.8]];
/** The windshield for glShip.ts's tiles round it: the face's foot (the lip's middle), the way up the face, the glass's outline on it. */
export const WINDSHIELD = { origin: [0, SHAPE.lip, SHAPE.long / 2] as V3, up: unit([0, SHAPE.tall - SHAPE.lip, -SHAPE.noseRun]), outline: GLASS as P2[] } as const;
