// The puddle jumper (the owner's request, 2026-12-10), its drive pods in: Atlantis's little ship, made to go through a gate. Redone from
// scratch on 2026-12-11 on the show's own pictures of the full-size set piece (docs/JUMPER_PLAN.md), then measured on a print model the
// owner gave as accurate (outside the repo), nothing of anyone's model copied. Its hull is one tube, flat under; its nose cut aslant, a
// brow over its face, cheeks low either side, the face set back between them; its rear leaning the other way, its pods' housings running
// on past it; its belly sunk in a frame. Each corner: place, normal, colour, then where it is in its own frame and how big that is (m, for
// glShip.ts's shading of walls), its material, its edges, a number of its own. Pure.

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
 * it, each with the way out of it, and how far round it is (m from the floor's middle). Heights in `keep` get a corner of their own, and
 * so do places across its floor in `keepAcross`.
 */
export function section(s: Shape = SHAPE, step = 0.04, keep: readonly number[] = [], keepAcross: readonly number[] = []): { p: P2; n: P2; s: number }[] {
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
  // (On the floor, how far round is how far across.)
  for (const x of keepAcross) if (x > 0 && x < s.keel) marks.add(x);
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
 * Its nose, measured on the print model the owner gave as accurate, its depths mapped square to the plane of its nose (outside the repo),
 * and on the show's stills of the set piece (54 in front, 52 and 51 aside): across (m, its port side +) and up that plane from its foot at
 * the floor's front edge (m; some 3.96 m to the roof). The plane is its brow's and its cheeks': the brow over the top stands in it, the
 * cheeks low down either side stand out of it; the face is set back from it, out to the hull's edge between them. On the face the
 * windshield's glass, its upper corners rounded, a block hanging from its head left of the middle, its foot stepped; its bronze frame round
 * it, standing out a little; under it one pocket sunk in the face in steps, a tongue of the face jutting into it from each side, a slot
 * along its foot; a line round the face some 25 cm in from the hull's edge; two fins down the starboard edge, two green blocks on the port
 * edge (the show's stills: the print model has none).
 */
/** How far the face is set back from the plane; how far out of the plane the brow's front is (behind it: under 0). */
const SUNK = 0.115;
const BROW_UP = -0.02;
/** How far the cheeks stand forward of the face, along the hull (their front some 17 cm off the face). */
const CHEEK_RUN = 0.245;
/** How high the brow begins at the hull's edge, and the cheeks end on it; how far from the middle the cheeks' foot is on the floor. */
const BROW_FROM = 2.265;
const CHEEK_TO = 1.185;
const CHEEK_FOOT = 1.225;
/** The windshield's and its frame's measures start up the plane at the set-back face's own foot (read before the face's depth was). */
const FACE_FOOT = (SUNK * SHAPE.noseRun) / (SHAPE.tall - SHAPE.lip);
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
const FRAME_UP = 0.025;
/** Under the windshield one pocket sunk so deep in the face, in steps, a tongue of the face jutting into it from each side. */
const POCKET: readonly P2[] = [
  [-1.18, 1.44], [-0.145, 1.44], [-0.085, 1.34], [0.365, 1.34], [0.39, 1.24], [0.58, 1.24], [0.62, 1.34], [1.1, 1.34], [1.2, 1.245], [1.2, 1.09],
  [0.955, 1.09], [0.89, 0.985], [0.44, 0.985], [0.38, 0.895], [-0.125, 0.895], [-0.225, 0.82], [-0.4, 0.82], [-0.33, 0.72], [0.145, 0.72],
  [0.195, 0.645], [0.6, 0.645], [0.66, 0.555], [1.035, 0.555], [1.035, 0.455], [-1.035, 0.455], [-1.035, 0.505], [-1.12, 0.625], [-1.215, 0.625],
  [-1.215, 0.93], [-1.03, 0.93], [-0.99, 1.01], [-0.245, 1.01], [-0.15, 1.125], [-0.49, 1.125], [-0.57, 1.245], [-1.24, 1.245], [-1.24, 1.37],
];
const POCKET_DEEP = 0.028;
/** Along the pocket's foot a slot, as wide (either side of the middle), from so far up the plane to the pocket, its floor sloping in to so deep. */
const SLOT = { x: 1.035, from: 0.335, to: 0.455, deep: 0.215 };
/** The brow's foot across the face, from its port end to the middle (the starboard half the same). */
const BROW_FOOT: readonly P2[] = [[1.14, 3.18], [1.0, 3.345], [0.85, 3.5], [0.6, 3.685], [0.44, 3.77], [0.28, 3.825], [0.14, 3.858], [0, 3.87]];
/**
 * The port cheek's inner edge on the face (the starboard one the same), from its foot on the floor up to the hull's edge: a slant, a step
 * out, up, a notch where its body ends and its top begins, its top.
 */
const CHEEK_EDGE: readonly P2[] = [
  [1.33, 0.381], [1.41, 0.596], [1.52, 1.021], [1.62, 1.041], [1.635, 1.251], [1.635, 1.501], [1.735, 1.521], [1.73, 1.586], [1.69, 1.586], [1.68, 1.816],
];
/** The line round the face, from the port cheek over the top to the middle (the starboard half the same). */
const EDGE_LINE: readonly P2[] = [
  [1.515, 1.05], [1.55, 1.3], [1.55, 1.55], [1.52, 1.9], [1.47, 2.2], [1.4, 2.5], [1.335, 2.7], [1.25, 2.9], [1.155, 3.05], [1, 3.255], [0.8, 3.455],
  [0.6, 3.595], [0.4, 3.7], [0.2, 3.77], [0, 3.795],
];
/**
 * Down the starboard edge two fins, on the port edge two green blocks (the show's stills): where up the plane (its edge's, as if the face
 * were not set back), how far in from the edge, how far forward along the hull they stand.
 */
const FINS: readonly { side: -1 | 1; v: readonly [number, number]; deep: number; out: number }[] = [
  { side: -1, v: [2.0, 2.53], deep: 0.09, out: 0.16 },
  { side: -1, v: [1.75, 1.91], deep: 0.09, out: 0.18 },
  { side: 1, v: [2.04, 2.42], deep: 0.16, out: 0.12 },
  { side: 1, v: [1.75, 1.98], deep: 0.16, out: 0.1 },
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
/**
 * The pods' housings run on past the rear, low down either side (the print model: 0.5 to 0.67 m past it from the housing's top down to
 * 0.9 m up, 0.25 to 0.33 m past it under that): their end, along the hull from its rear end at the roof (m) and how high (m), from the
 * housing's top down to the floor's edge; how thick their shell is.
 */
const POD_END: readonly P2[] = [
  [0.135, 1.632], [0.141, 1.6], [0.181, 1.4], [0.238, 1.2], [0.317, 1.0], [0.366, 0.9], [0.366, 0.875], [0.831, 0.875], [0.961, 0.6], [1.064, 0.4], [1.208, 0],
];
const POD_SHELL = 0.1;
/**
 * Its belly, measured on the print model's two floor plates (outside the repo): across (m, its port side +) and along from where the plates
 * meet (m: forward on the fore plate, back on the aft one), that so far forward of the floor's rear edge. A frame round a field sunk so deep
 * up into the hull; down the field's middle a spine, not so deep, widening to its full width at its fore end; either side a channel, a
 * block on its outer edge, slats across it fore, rods along it aft; on the spine a block, a ringed disc, two discs, and a bottle-shaped
 * outline either side of where the plates meet, standing to the frame's level.
 */
const BELLY = { meet: 3.257, half: 1.0075, fore: 3.185, aft: 2.785, deep: 0.13, spine: 0.04 };
const FORE_SPINE: readonly P2[] = [
  [-0.3175, 0], [0.3175, 0], [0.3175, 2.505], [0.5275, 2.505], [1.0075, 2.94], [1.0075, 3.185], [-1.0075, 3.185], [-1.0075, 2.94], [-0.5275, 2.505], [-0.3175, 2.505],
];
const FORE_BLOCK: readonly P2[] = [[-1.0075, 1.415], [-0.6625, 1.535], [-0.6625, 2.32], [-1.0075, 2.51]];
const FORE_BLOCK_UP = 0.065;
const FORE_SLATS = [0.148, 0.38, 0.63, 0.856, 1.09, 1.34, 1.565, 1.82, 2.05, 2.3];
const FORE_BOTTLE: readonly P2[] = [
  [-0.2025, 1.515], [-0.1775, 1.515], [-0.1775, 1.085], [-0.0425, 0.99], [0.0425, 0.99], [0.1725, 1.085], [0.1725, 1.515], [0.1975, 1.515], [0.1975, 1.07],
  [0.0675, 0.98], [0.0675, 0.88], [0.1275, 0.73], [0.1275, 0.045], [-0.1275, 0.045], [-0.1275, 0.735], [-0.0675, 0.885], [-0.0675, 0.98], [-0.2025, 1.075],
];
const FORE_BOTTLE_HOLES: readonly (readonly P2[])[] = [
  [[-0.0425, 0.885], [0.0425, 0.88], [0.0975, 0.73], [0.0975, 0.44], [-0.0975, 0.44], [-0.0975, 0.735]],
  [[-0.0975, 0.2], [0.0975, 0.2], [0.0975, 0.25], [-0.0975, 0.25]],
];
const FORE_BOX: readonly P2[] = [[-0.1725, 2.17], [0.1425, 2.17], [0.1425, 2.375], [-0.1725, 2.375]];
const FORE_DISC = { at: [0, 1.7475] as P2, r: 0.1635, ring: [0.195, 0.2225] as const };
const AFT_SPINE: readonly P2[] = [[-0.3175, 0], [0.3175, 0], [0.3175, 2.69], [-0.3175, 2.69]];
const AFT_SPINE_END: readonly P2[] = [[-0.2425, 2.69], [0.2425, 2.69], [0.2425, 2.785], [-0.2425, 2.785]];
const AFT_BLOCK: readonly P2[] = [[-1.0075, 2.335], [-0.8175, 2.25], [-0.8175, 0.725], [-1.0025, 0.655]];
const AFT_RODS = { x: 0.3925, r: 0.04, runs: [[0.54, 1.07], [1.2, 1.76], [1.88, 2.325]] as const };
const AFT_DISCS: readonly P2[] = [[0.1225, 1.44], [0.1175, 1.16]];
const AFT_SLATS = [0.29, 0.4];
const AFT_BOTTLE: readonly P2[] = [
  [-0.1725, 0.77], [0.1375, 0.77], [0.1275, 0.425], [0.0675, 0.275], [0.0675, 0.175], [0.1975, 0.085], [0.1975, 0], [0.1725, 0], [0.1725, 0.07], [0.0425, 0.165],
  [-0.0425, 0.165], [-0.0675, 0.15], [-0.1775, 0.07], [-0.1775, 0], [-0.2025, 0], [-0.2025, 0.08], [-0.0675, 0.175], [-0.0675, 0.27], [-0.1275, 0.42],
  [-0.1275, 0.61], [-0.1725, 0.61],
];
const AFT_BOTTLE_HOLE: readonly P2[] = [[-0.0975, 0.56], [0.0975, 0.56], [0.0975, 0.425], [0.0375, 0.27], [-0.0425, 0.27], [-0.0975, 0.42]];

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
  /**
   * A wall along an outline on a surface, from one height off it to another, facing away from the outline's inside (or into it); only
   * along the edges `keep` says (each by its first corner).
   */
  wall(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number, inward = false, keep: (i: number) => boolean = () => true) {
    const ccw = area2(poly) > 0;
    for (let i = 0; i < poly.length; i++) {
      if (!keep(i)) continue;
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

/** Which part of the nose a stretch of the hull's section ends in: the brow over the top, the cheeks low down either side, the face. */
type NoseZone = 'brow' | 'cheek' | 'face';
function noseZone(a: P2, b: P2): NoseZone {
  if (Math.min(a[1], b[1]) >= BROW_FROM - 1e-6) return 'brow';
  if (Math.max(a[1], b[1]) <= CHEEK_TO + 1e-6 && Math.min(Math.abs(a[0]), Math.abs(b[0])) >= CHEEK_FOOT - 1e-6) return 'cheek';
  return 'face';
}
/** Where the hull ends at the nose so high up (z): at the face, set back from the nose's plane; the cheeks forward of it; the brow in it. */
function noseEnd(s: Shape, y: number, zone: NoseZone): number {
  const e = ends(s);
  const h = zone === 'brow' ? BROW_UP : -SUNK;
  return e.front + (h - (y - s.lip) * e.faceOut[1]) / e.faceOut[2] + (zone === 'cheek' ? CHEEK_RUN : 0);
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
  const half = section(s, 0.04, [s.lip, CHEEK_TO, BROW_FROM], [CHEEK_FOOT]);
  // Round the whole section: its port half, then its starboard half back down.
  const ring = [...half, ...half.slice(1, -1).reverse().map((c) => ({ p: [-c.p[0], c.p[1]] as P2, n: [-c.n[0], c.n[1]] as P2, s: 0 }))];
  const N = ring.length;
  // --- The tube, from the rear's cut to the nose's: to the face, forward to the cheeks' front where they are, to the brow's where it is.
  for (let i = 0; i < N; i++) {
    const [a, b] = [ring[i]!, ring[(i + 1) % N]!];
    const at = (c: typeof a, z: number): Corner => ({ p: [c.p[0], c.p[1], z], n: [c.n[0], c.n[1], 0] });
    // (The floor is the belly's.)
    if (a.p[1] === 0 && b.p[1] === 0) continue;
    const zone = noseZone(a.p, b.p);
    solid.poly([at(a, e.rearAt(a.p[1])), at(b, e.rearAt(b.p[1])), at(b, noseEnd(s, b.p[1], zone)), at(a, noseEnd(s, a.p[1], zone))], HULL, MAT.hull);
  }
  face(solid, glass, s, ring.map((c) => c.p));
  belly(solid, s);
  sides(solid, s, half);
  rear(solid, s, ring.map((c) => c.p));
  cabin(solid, s, half);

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

/**
 * The nose: the face set back from the nose's plane out to the hull's edge, the windshield and its frame, the pocket under it and its slot,
 * the line round the face; the brow over it; the cheeks low down either side, standing forward of the face along the hull; the fins and
 * blocks. `ring`: the hull's section all round (the tube ends where `noseEnd` says, as these do).
 */
function face(solid: Mesh, glass: Mesh, s: Shape, ring: readonly P2[]) {
  const e = ends(s);
  const up = unit([0, s.tall - s.lip, -s.noseRun]);
  const out = e.faceOut;
  const surf: Surface = { at: (x, v, h) => [x + out[0] * h, s.lip + up[1] * v + out[1] * h, e.front + up[2] * v + out[2] * h], out: () => out, bends: [] };
  // (On the face and forward along the hull from it: the cheeks, the fins.)
  const along: Surface = { at: (x, v, h) => add(surf.at(x, v, -SUNK), [0, 0, h]), out: () => out, bends: [] };
  const HULL = COLOURS[MAT.hull]!;
  // A corner of the section on the plane where it is so far off it (across, up).
  const onPlane = ([x, y]: P2, h: number): P2 => [x, (y - s.lip - h * out[1]) / up[1]];
  const at = (i: number, h: number) => onPlane(ring[i]!, h);
  const n = ring.length;
  const near = (a: number, b: number) => Math.abs(a - b) < 1e-6;
  // (The corners where the face meets the cheeks on the floor and at the hull's edge, and the brow: port, then starboard.)
  const find = (side: number, y: number, x?: number) =>
    ring.findIndex((p) => Math.sign(p[0]) === side && (x === undefined ? near(p[1], y) : p[1] === 0 && near(Math.abs(p[0]), x)));
  const [iF, iC, iT, jT, jC, jF] = [find(1, 0, CHEEK_FOOT), find(1, CHEEK_TO), find(1, BROW_FROM), find(-1, BROW_FROM), find(-1, CHEEK_TO), find(-1, 0, CHEEK_FOOT)];
  if (Math.min(iF, iC, iT, jT, jC, jF) < 0) throw new Error('the section has no corner where the nose needs one');
  const mirror = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [-x, v]);
  const foot: P2[] = [...BROW_FOOT, ...mirror(BROW_FOOT.slice(0, -1)).reverse()];
  // The face: from the floor's middle round its port side (the cheek's inner edge, the hull's edge up to the brow), under the brow, down
  // its starboard side; the frame's opening and the pocket with its slot cut out of it.
  const poly: P2[] = [];
  for (let i = 0; i <= iF; i++) poly.push(at(i, -SUNK));
  poly.push(...CHEEK_EDGE);
  for (let i = iC; i <= iT; i++) poly.push(at(i, -SUNK));
  poly.push(at(iT, BROW_UP), ...foot, at(jT, BROW_UP));
  for (let i = jT; i <= jC; i++) poly.push(at(i, -SUNK));
  poly.push(...mirror(CHEEK_EDGE).reverse());
  for (let i = jF; i < n; i++) poly.push(at(i, -SUNK));
  const slotAt = POCKET.findIndex((p) => near(p[0], SLOT.x) && near(p[1], SLOT.to));
  const hole: P2[] = [...POCKET.slice(0, slotAt + 1), [SLOT.x, SLOT.from], [-SLOT.x, SLOT.from], ...POCKET.slice(slotAt + 1)];
  solid.laid(surf, withHole(withHole(poly, FRAME), hole), -SUNK, HULL, MAT.hull);
  // The frame standing on it, the glass behind.
  solid.laid(surf, withHole(FRAME, GLASS), -SUNK + FRAME_UP, COLOURS[MAT.bezel]!, MAT.bezel);
  solid.wall(surf, FRAME, -SUNK, -SUNK + FRAME_UP, mul(COLOURS[MAT.bezel]!, 0.8), MAT.bezel);
  solid.wall(surf, GLASS, -SUNK - 0.12, -SUNK + FRAME_UP, mul(COLOURS[MAT.bezel]!, 0.7), MAT.bezel, true);
  glass.laid(surf, GLASS, -SUNK - 0.05, COLOURS[MAT.glass]!, MAT.glass);
  // The pocket, its walls but where the slot opens under it; the slot, its floor sloping in, dark.
  solid.laid(surf, POCKET, -SUNK - POCKET_DEEP, mul(HULL, 0.97), MAT.hull);
  solid.wall(surf, POCKET, -SUNK - POCKET_DEEP, -SUNK, mul(HULL, 0.8), MAT.hull, true, (i) => i !== slotAt);
  const P = (x: number, v: number, h: number) => surf.at(x, v, h);
  const [sx, s0, s1] = [SLOT.x, SLOT.from, SLOT.to];
  const slope = unit(cross(sub(P(sx, s0, -SUNK), P(-sx, s0, -SUNK)), sub(P(-sx, s1, -SLOT.deep), P(-sx, s0, -SUNK))));
  const DARK = COLOURS[MAT.gap]!;
  solid.flat([P(-sx, s0, -SUNK), P(sx, s0, -SUNK), P(sx, s1, -SLOT.deep), P(-sx, s1, -SLOT.deep)], dot(slope, out) > 0 ? slope : mul(slope, -1), DARK, MAT.gap);
  solid.flat([P(-sx, s1, -SLOT.deep), P(sx, s1, -SLOT.deep), P(sx, s1, -SUNK - POCKET_DEEP), P(-sx, s1, -SUNK - POCKET_DEEP)], mul(up, -1), mul(HULL, 0.45), MAT.hull);
  for (const side of [-1, 1]) solid.flat([P(side * sx, s0, -SUNK), P(side * sx, s1, -SLOT.deep), P(side * sx, s1, -SUNK)], [-side, 0, 0], mul(HULL, 0.5), MAT.hull);
  // The line round the face.
  solid.groove(surf, [...EDGE_LINE, ...mirror(EDGE_LINE.slice(0, -1)).reverse()], 0.025, -SUNK);
  // The brow: over the top from one end to the other on the hull's edge, its ends and its foot standing on the face. (At each end, where
  // the hull steps back from the brow to the face, a facet closing it.)
  const brow: P2[] = [];
  for (let i = iT; i <= jT; i++) brow.push(at(i, BROW_UP));
  brow.push(...[...foot].reverse());
  const top = jT - iT + 1;
  solid.laid(surf, brow, BROW_UP, mul(HULL, 1.04), MAT.hull);
  solid.wall(surf, brow, -SUNK, BROW_UP, mul(HULL, 0.8), MAT.hull, false, (i) => i >= top - 1);
  for (const i of [iT, jT]) {
    const q = at(i, BROW_UP);
    solid.flat([surf.at(q[0], q[1], BROW_UP), surf.at(...at(i, -SUNK), -SUNK), surf.at(q[0], q[1], -SUNK)], [Math.sign(ring[i]![0]), 0, 0], mul(HULL, 0.7), MAT.hull);
  }
  // The cheeks: from the hull's edge, low down, to their inner edge, standing forward along the hull; only their inner edge has a wall
  // (the hull runs on round their outer edge and under them).
  for (const [from, to, edge] of [[iF, iC, [...CHEEK_EDGE].reverse()], [jC, jF, mirror(CHEEK_EDGE)]] as const) {
    const cheek: P2[] = [];
    for (let i = from; i <= to; i++) cheek.push(at(i, -SUNK));
    const rim = cheek.length;
    cheek.push(...edge);
    solid.laid(along, cheek, CHEEK_RUN, mul(HULL, 1.03), MAT.hull);
    solid.wall(along, cheek, 0, CHEEK_RUN, mul(HULL, 0.86), MAT.hull, false, (i) => i >= rim - 1);
  }
  // The fins and blocks: the hull's edge between two heights, standing forward along the hull from the face.
  const outline = ring.map((p) => onPlane(p, -SUNK));
  for (const f of FINS) {
    const keep = ([x, v]: P2) => Math.sign(x) === f.side && v - FACE_FOOT >= f.v[0] && v - FACE_FOOT <= f.v[1];
    const edge = outline.filter(keep);
    if (edge.length < 2) continue;
    const back = inset(outline, f.deep).filter(keep);
    solid.slab(along, [...edge, ...back.reverse()], 0, f.out, f.side > 0 ? GREEN : mul(HULL, 1.02), MAT.hull);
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

/** Its floor and the belly's relief in it, from the rear's cut to the face's and, under the cheeks, to theirs. */
function belly(solid: Mesh, s: Shape) {
  const e = ends(s);
  const HULL = COLOURS[MAT.hull]!;
  const UNDER = COLOURS[MAT.belly]!;
  // (Across and along, so far up into the hull: its way out is down.)
  const floor: Surface = { at: (x, z, h) => [x, -h, z], out: () => [0, -1, 0], bends: [] };
  const [zr, zf, zc] = [e.rearAt(0), noseEnd(s, 0, 'face'), noseEnd(s, 0, 'cheek')];
  const outline: P2[] = [[-s.keel, zr], [s.keel, zr], [s.keel, zc], [CHEEK_FOOT, zc], [CHEEK_FOOT, zf], [-CHEEK_FOOT, zf], [-CHEEK_FOOT, zc], [-s.keel, zc]];
  const meet = zr + BELLY.meet;
  const field: P2[] = [[-BELLY.half, meet - BELLY.aft], [BELLY.half, meet - BELLY.aft], [BELLY.half, meet + BELLY.fore], [-BELLY.half, meet + BELLY.fore]];
  solid.laid(floor, withHole(outline, field), 0, HULL, MAT.hull);
  solid.wall(floor, field, -BELLY.deep, 0, mul(UNDER, 0.9), MAT.belly, true);
  solid.laid(floor, field, -BELLY.deep, UNDER, MAT.belly);
  // Each plate's outlines to the floor's own: forward from where they meet on the fore plate, back on the aft one.
  const fore = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [x, meet + v]);
  const aft = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [x, meet - v]);
  const mirror = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [-x, v]);
  const raise = (poly: readonly P2[], up: number, col: V3) => solid.slab(floor, poly, -BELLY.deep, -BELLY.deep + up, col, MAT.belly);
  const SPINE = mul(UNDER, 1.25);
  raise(fore(FORE_SPINE), BELLY.deep - BELLY.spine, SPINE);
  raise(aft(AFT_SPINE), BELLY.deep - BELLY.spine, SPINE);
  raise(aft(AFT_SPINE_END), BELLY.deep - 0.104, SPINE);
  for (const m of [(p: readonly P2[]) => [...p], mirror]) {
    raise(fore(m(FORE_BLOCK)), BELLY.deep - FORE_BLOCK_UP, mul(UNDER, 1.15));
    raise(aft(m(AFT_BLOCK)), BELLY.deep - BELLY.spine, mul(UNDER, 1.15));
  }
  // On the spine, standing to the frame's level: the block, the ringed disc, the two discs, the bottles with their pockets.
  const onSpine = (poly: readonly P2[], holes: readonly (readonly P2[])[] = []) => {
    solid.laid(floor, holes.reduce<P2[]>((o, h) => withHole(o, h), [...poly]), 0, mul(UNDER, 1.4), MAT.belly);
    solid.wall(floor, poly, -BELLY.spine, 0, mul(UNDER, 1.1), MAT.belly);
    for (const h of holes) solid.wall(floor, h, -BELLY.spine, 0, mul(UNDER, 1.0), MAT.belly, true);
  };
  const circle = ([cx, cz]: P2, r: number, n = 24): P2[] => Array.from({ length: n }, (_, k): P2 => [cx + r * Math.cos((2 * Math.PI * k) / n), cz + r * Math.sin((2 * Math.PI * k) / n)]);
  onSpine(fore(FORE_BOX));
  onSpine(fore(FORE_BOTTLE), FORE_BOTTLE_HOLES.map(fore));
  onSpine(aft(AFT_BOTTLE), [aft(AFT_BOTTLE_HOLE)]);
  const discAt = fore([FORE_DISC.at])[0]!;
  onSpine(circle(discAt, FORE_DISC.r));
  onSpine(circle(discAt, FORE_DISC.ring[1]), [circle(discAt, FORE_DISC.ring[0])]);
  for (const d of aft(AFT_DISCS)) onSpine(circle(d, 0.1));
  // Slats across the channels, dark; the rods along the aft ones, by the spine.
  for (const side of [-1, 1]) {
    for (const v of FORE_SLATS) solid.groove(floor, fore([[side * 0.43, v], [side * 0.64, v]]), 0.025, -BELLY.deep);
    for (const v of AFT_SLATS) solid.groove(floor, aft([[side * 0.4, v], [side * 0.69, v]]), 0.03, -BELLY.deep);
    for (const [a, b] of AFT_RODS.runs) {
      const x = side * AFT_RODS.x;
      const y = BELLY.deep - AFT_RODS.r;
      rod(solid, [x, y, meet - b], [x, y, meet - a], AFT_RODS.r, mul(UNDER, 1.3));
    }
  }
}

/** A rod from one end to the other along z, so thick: eight faces round it, its ends closed. */
function rod(solid: Mesh, a: V3, b: V3, r: number, col: V3) {
  const n = 8;
  const ring = (k: number): [number, number] => [Math.cos((2 * Math.PI * k) / n), Math.sin((2 * Math.PI * k) / n)];
  for (let k = 0; k < n; k++) {
    const [p, q] = [ring(k), ring(k + 1)];
    const at = (c: [number, number], z: number): Corner => ({ p: [a[0] + r * c[0], a[1] + r * c[1], z], n: [c[0], c[1], 0] });
    solid.poly([at(p, a[2]), at(q, a[2]), at(q, b[2]), at(p, b[2])], col, MAT.belly);
  }
  for (const [z, dir] of [[a[2], -1], [b[2], 1]] as const)
    solid.flat(Array.from({ length: n }, (_, k): V3 => [a[0] + r * ring(k)[0], a[1] + r * ring(k)[1], z]), [0, 0, dir], mul(col, 0.85), MAT.belly);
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
  // (How far round the section is the hull's side so high up: from the floor's edge.)
  const keel = half.reduce((k, c, i) => (c.p[1] === 0 ? i : k), 0);
  const rAt = (y: number) => {
    if (y <= 0) return half[keel]!.s;
    let k = keel + 1;
    while (k < half.length - 1 && half[k]!.p[1] < y) k++;
    const [a, b] = [half[k - 1]!, half[k]!];
    return a.s + ((y - a.p[1]) / (b.p[1] - a.p[1] || 1)) * (b.s - a.s);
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
    // The pod's housing past the rear: from its end to the rear's cut, the outside of its shell running on from the hull's, its inside,
    // its edges (none along the cut, where it runs into the hull).
    const steps = 16;
    const along: { p: P2; cut: boolean }[] = [];
    for (let k = 0; k <= steps; k++) {
      const y = POD_END[0]![1] * (1 - k / steps);
      along.push({ p: [((s.tall - y) * s.rearRun) / s.tall, rAt(y)], cut: true });
    }
    for (const [u, y] of [...POD_END].reverse()) along.push({ p: [u, rAt(y)], cut: false });
    if (side < 0) along.reverse();
    const pod = along.map((c) => c.p);
    const edge = (i: number) => !(along[i]!.cut && along[(i + 1) % along.length]!.cut);
    solid.laid(surf, pod, 0, HULL, MAT.hull);
    solid.laid(surf, pod, -POD_SHELL, mul(HULL, 0.75), MAT.hull, true);
    solid.wall(surf, pod, -POD_SHELL, 0, mul(HULL, 0.86), MAT.hull, false, edge);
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
