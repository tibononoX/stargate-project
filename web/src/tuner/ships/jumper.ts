// The puddle jumper (the owner's request, 2026-12-10), its drive pods in: Atlantis's little ship, made to go through a gate. Redone from
// scratch on 2026-12-11 on the show's own pictures of the full-size set piece (docs/JUMPER_PLAN.md), then measured on a print model the
// owner gave as accurate (outside the repo), nothing of anyone's model copied. Its hull is one tube, flat under; its nose cut aslant, a
// brow over its face, a cheek standing forward of it either side; its ramp leaning the other way, its roof and the plates beside it running
// on past that as a hood, its pods' housings lower down; its belly a tray hanging under it. Each corner: place, normal, colour, then where it
// is in its own frame and how big that is (m, for glShip.ts's shading of walls), its material, its edges, a number of its own. Pure.

import { along, area2, cells, inset, keepSide, pieces, ribbon, triangles, type Surface } from './relief.ts';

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
 * and back to the roof (so far back), the chin under the lip back to the floor (so far back); its rear, the ramp's plane, leaning out from
 * the floor to the roof (so far); how far the roof runs on past that plane, at the roof's own height.
 */
export type Shape = { long: number; wide: number; tall: number; waist: number; top: number; low: number; keel: number; lip: number; noseRun: number; chinRun: number; rearRun: number; tail: number };
/**
 * Measured on the 3D print model the owner gave as accurate (Thingiverse 1938202, a remix of James Robbins's: its sections put back together
 * outside the repo, at our width): 9.11 m from its nose's rim to its roof's end; its section an ellipse over a waist 1.05 m up and a squarer
 * curve under it, down to a floor 3.16 m wide; its ramp's plane at 61° from the floor. The slope of its nose, one plane at 37° from the
 * floor's front edge to the roof (the face set back in it), is the show's (that model's is 44°; the owner's choice, 2026-12-12), and so is
 * how its roof runs on past the ramp: the set piece's back solved from two frames of the show's clip in the forest (outside the repo), with
 * no shape assumed, has its ramp's plane at 60°, as here, and its roof half a metre past it.
 */
export const SHAPE: Shape = { long: 9.11, wide: 3.61, tall: 2.75, waist: 1.05, top: 2.0, low: 2.5, keel: 1.58, lip: 0, noseRun: 3.6, chinRun: 0, rearRun: 1.54, tail: 0.418 };
/**
 * What hangs under its floor, measured on the print model's floor plates set under its hull (outside the repo), as its maker's picture from
 * below shows them, the card's views of the show's own model from the side and from behind, and its caption (3 m tall). Its sides run on
 * down, the same curve, so far (m); inside them its belly is a shallow tray, its flat bottom so deep under the floor, so wide either side of
 * the middle, and at its top, level with the sides' feet; its rear is in the rear's own plane. Forward of where the two floor plates meet (m;
 * that itself so far forward of the floor's rear edge): where its sides' lower part begins to slope back under the nose, and where at its
 * foot; where the tray's bottom ends, its fore end sloping up and forward from it (so far along for each m up).
 */
const SKIRT = 0.13;
const MEET = 2.839;
const CHIN = { top: 4.04, foot: 3.85 };
const TRAY = { deep: 0.37, half: 1.165, top: 1.32, fore: 3.504, slope: 1.08 };
/** How big it is, its pods in; how far its belly hangs under its floor (y = 0). */
export const JUMPER = { long: SHAPE.long, wide: SHAPE.wide, tall: Number((SHAPE.tall + TRAY.deep).toFixed(2)), hang: TRAY.deep } as const;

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
  // (On the floor, how far round is how far across; its edge, where the side begins, always has one.)
  for (const x of [...keepAcross, s.keel]) if (x > 0 && x <= s.keel) marks.add(x);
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
  // (The floor's edge, where the side begins: the side's way out there, as its next corner gives it.)
  const keel = out.findIndex((c, i) => c.p[1] < 1e-9 && (out[i + 1]?.p[1] ?? 1) >= 1e-9);
  if (keel >= 0 && keel + 1 < out.length) {
    const [dx, dy] = [out[keel + 1]!.p[0] - out[keel]!.p[0], out[keel + 1]!.p[1] - out[keel]!.p[1]];
    const l = Math.hypot(dx, dy) || 1;
    out[keel]!.n = [dy / l, -dx / l];
  }
  return out;
}

/**
 * Its nose: how high and how wide each part of it is are the print model's (the owner gave it as accurate), its depths mapped square to the
 * plane of its nose; its slope and its shapes are the show's, read in four stills of the full-size set piece (51, 54, 63, 64), their cameras
 * and every corner solved together (outside the repo), a corner read in two or three of them in one place, most within 3 cm. Across (m, its
 * port side +) and up that plane from its foot at the floor's front edge (m; some 4.53 m to the roof). The face is set back from the plane,
 * out to the hull's edge.
 * On it the windshield's glass, its head and its foot stepped; its bronze frame round it, standing out a little; under it one pocket sunk in
 * the face in steps, a tongue of the face jutting into it from each side, a slot along its foot; over it, under the brow, a smaller pocket
 * with one tongue. The brow stands forward of it over its top, a cheek either side, from its foot up to beside the windshield's lower third:
 * all three straight along the hull, their fronts in one plane. The line round the face runs from one cheek up and over, under the brow, to
 * the other.
 */
/** How far the face is set back from the plane. */
const SUNK = 0.115;
/**
 * How far forward of the face the brow and the cheeks stand, straight along the hull (m). (So far that the cheeks' tips are the ship's front
 * end: 9.11 m from them to the roof's rear edge.)
 */
const FORWARD = 0.4251;
/** How high the brow begins at the hull's edge: the upper edge of the sides' channel that runs out there (so far round the side, m). */
const BROW_FROM = heightAt(SHAPE, 4.06);
/**
 * The brow is the roof's own plates run on over the face, and the hood at the rear the same past the ramp: their inside lies so deep under the
 * hull's surface (m; `r` m round its side), some 8 cm under the plates themselves, which lie lower towards the sides.
 */
function shellDeep(r: number): number {
  const t = Math.max(0, Math.min(1, (5.1 - r) / 0.8));
  return 0.085 + 0.03 * t * t * (3 - 2 * t);
}
/**
 * The cheeks stand from their foot up to the lower edge of the sides' recess that runs out there; their tip is so high up: under it they slope
 * back to the floor at the face's foot.
 */
const CHEEK_TO = heightAt(SHAPE, 3.12);
const TIP = 0.18;
/** How far from the middle the cheeks' inner edge is on the floor, and at their tip. */
const CHEEK_FOOT = 1.225;
const CHEEK_TIP = 1.33;
/**
 * The port cheek's inner edge on the face (the starboard one the same), from its tip up: its body; a ledge; its lower panel; a ledge; a notch
 * cut further out; its upper panel, up to its top. Its two panels are green (a patina).
 */
const CHEEK_EDGE: readonly P2[] = [[1.39, 0.7], [1.45, 1.16], [1.465, 1.5], [1.545, 1.525], [1.57, 1.96], [1.75, 1.98], [1.74, 2.13], [1.695, 2.13]];
/** How thick the cheeks are at their top, from the hull's surface in. */
const CHEEK_RIM = 0.115;
/** Which of its edges (each by its first corner, its tip's the first) are its lower panel, its notch and its upper panel. */
const PANELS: Readonly<Record<number, V3>> = { 4: [0.25, 0.28, 0.23], 6: [0.2, 0.25, 0.21], 8: [0.22, 0.29, 0.25] };
/** A quarter of an ellipse from one corner to another, its middle at (cx, cv): corners in order, the first and last left out. */
function corner(cx: number, cv: number, rx: number, rv: number, from: number, to: number, n = 7): P2[] {
  return Array.from({ length: n }, (_, k) => {
    const t = ((from + ((to - from) * (k + 1)) / (n + 1)) * Math.PI) / 180;
    return [cx + rx * Math.cos(t), cv + rv * Math.sin(t)] as P2;
  });
}
const GLASS: readonly P2[] = [
  [-1.08, 2.075], [-0.95, 1.905], [-0.735, 1.905], [-0.675, 1.965], [-0.235, 1.965], [-0.035, 1.825], [0.165, 1.825], [0.265, 1.93], [0.96, 1.93],
  [1.085, 2.075], [1.085, 2.7], ...corner(0.565, 2.7, 0.52, 0.85, 0, 90), [0.565, 3.55], [0.295, 3.55], [0.24, 3.59], [-0.11, 3.59], [-0.235, 3.485],
  [-0.42, 3.485], [-0.55, 3.57], ...corner(-0.55, 2.7, 0.53, 0.87, 90, 180), [-1.08, 2.7],
];
const FRAME: readonly P2[] = [
  [-1.2, 1.96], [-1.03, 1.735], [-0.7, 1.735], [-0.63, 1.785], [-0.29, 1.785], [-0.06, 1.65], [0.215, 1.65], [0.325, 1.745], [0.98, 1.745], [1.21, 1.96],
  [1.21, 2.7], ...corner(0.55, 2.7, 0.66, 1.035, 0, 90), [0.55, 3.735], [-0.08, 3.735], [-0.2, 3.64], [-0.46, 3.64], [-0.55, 3.72],
  ...corner(-0.55, 2.7, 0.65, 1.02, 90, 180), [-1.2, 2.7],
];
const FRAME_UP = 0.045;
/** Under the windshield one pocket sunk so deep in the face, in steps, a tongue of the face jutting into it from each side. */
const POCKET: readonly P2[] = [
  [-1.11, 1.655], [-0.275, 1.655], [-0.155, 1.555], [0.235, 1.555], [0.355, 1.44], [0.575, 1.44], [0.68, 1.56], [1.095, 1.56], [1.215, 1.445],
  [1.215, 1.38], [1.02, 1.38], [0.86, 1.175], [0.5, 1.175], [0.415, 1.065], [-0.155, 1.065], [-0.21, 0.97], [-0.365, 0.97], [-0.33, 0.9], [-0.07, 0.9],
  [-0.015, 0.855], [0.475, 0.855], [0.56, 0.78], [0.98, 0.78], [0.98, 0.7], [0.93, 0.535], [-0.93, 0.535], [-0.96, 0.79], [-1.12, 0.85], [-1.17, 1.17],
  [-0.86, 1.17], [-0.78, 1.265], [-0.11, 1.265], [-0.005, 1.395], [-0.535, 1.395], [-0.6, 1.465], [-1.18, 1.465], [-1.18, 1.545],
];
const POCKET_DEEP = 0.075;
/** Along the pocket's foot a slot, as wide (either side of the middle), from so far up the plane to the pocket, its floor sloping in to so deep. */
const SLOT = { x: 0.93, from: 0.325, to: 0.535, deep: 0.27 };
/** Over the windshield, under the brow, a smaller pocket, not so deep, its upper edge stepped, one tongue jutting into it from starboard. */
const OVER: readonly P2[] = [
  [-0.7, 3.84], [-0.64, 3.925], [-0.47, 3.925], [-0.28, 4.115], [0.24, 4.115], [0.38, 3.95], [0.55, 3.95], [0.63, 3.83], [0.76, 3.78], [0.72, 3.73],
  [0.55, 3.77], [-0.07, 3.77], [-0.19, 3.675], [-0.47, 3.675], [-0.56, 3.75], [-0.72, 3.715], [-0.81, 3.685], [-0.83, 3.71], [-0.74, 3.78], [-0.21, 3.79],
  [-0.13, 3.87], [-0.64, 3.87], [-0.67, 3.84],
];
const OVER_DEEP = 0.05;
/** A smooth line through points (Catmull and Rom's), each stretch of it in so many pieces. */
function smooth(pts: readonly P2[], n = 4): P2[] {
  const at = (i: number) => pts[Math.max(0, Math.min(pts.length - 1, i))]!;
  const out: P2[] = [pts[0]!];
  for (let i = 0; i + 1 < pts.length; i++)
    for (let k = 1; k <= n; k++) {
      const t = k / n;
      const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
      const on = (j: 0 | 1) => 0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t * t * t);
      out.push([on(0), on(1)]);
    }
  return out;
}
/** The line round the face, from the port cheek's lower ledge up and over, under the brow, to the middle (the starboard half the same). */
const EDGE_LINE: readonly P2[] = smooth(
  [[1.465, 1.515], [1.465, 1.73], [1.455, 2.075], [1.435, 2.46], [1.395, 2.84], [1.285, 3.25], [1.07, 3.665], [0.86, 4.02], [0.6, 4.26], [0.3, 4.42], [0, 4.47], [-0.3, 4.42]],
  3,
).slice(0, -3);
/** Where a seam crosses the brow's front, a plate's edge running out at it (so far round, m). */
const BROW_SEAM = 4.405;
/**
 * Its sides and roof, the same on both: plates standing at their own levels on a base sunk so deep under the hull's surface, wide channels
 * between them where the base shows. Their outlines are drawn from the show's two sunlit stills of its set piece, its port side (63) and its
 * starboard (61), both laid flat on our hull through cameras solved together on the corners they share (outside the repo), with the card's
 * view from above for the roof; how deep each lies is measured on the print model the owner gave as accurate. Along them from the hull's rear
 * end at the roof (m) and round them from the floor's middle (m; the floor's edge some 1.58 m round, the roof's middle 5.42), the plates run
 * on past the hull's ends and its foot, to be cut to it.
 */
const SIDE_DEEP = 0.14;
/** How deep the plates along the roof's shoulder lie, the deepest of all. */
const SHOULDER = -0.045;
type SidePlate = { level: number; poly: readonly P2[]; holes?: readonly (readonly P2[])[] };
const SIDE_PLATES: readonly SidePlate[] = [
  // The roof: a tongue from the rear, a long recess along it, and the roof over the nose round its end; the channel between them comes down
  // either side of the tongue and, aft, aslant to the long channel under the roof's shoulder.
  {
    level: 0,
    poly: [
      [-0.2, 5.45], [4.44, 5.45], [4.42, 5.4], [4.25, 4.95], [3.94, 4.95], [3.975, 5.02], [3.965, 5.13], [3.575, 5.13], [3.575, 5.07], [1.455, 5.07],
      [1.455, 4.99], [0.955, 4.99], [0.955, 5.07], [0.375, 5.07], [0.375, 4.95], [-0.2, 4.95],
    ],
  },
  // (Over the hood, where the roof is only so thick, that recess is not so deep.)
  { level: -0.05, poly: [[0.375, 5.07], [0.68, 5.07], [0.68, 4.93], [0.375, 4.93]] },
  { level: 0, poly: [[4.53, 5.45], [9.9, 5.45], [9.9, 4.95], [4.34, 4.95], [4.51, 5.4]] },
  {
    level: -0.02,
    poly: [
      [-0.2, 4.95], [0.375, 4.95], [0.375, 4.93], [3.9, 4.93], [3.94, 4.95], [4.25, 4.95], [4.185, 4.75], [2.55, 4.75], [3.11, 4.47], [-0.2, 4.47],
    ],
  },
  { level: -0.02, poly: [[2.97, 4.65], [4.245, 4.65], [4.34, 4.95], [9.9, 4.95], [9.9, 4.405], [5.605, 4.405], [5.565, 4.47], [3.255, 4.47]] },
  // Between the two long channels, aft and fore of the slanting one that joins them.
  { level: SHOULDER, poly: [[1.47, 4.36], [4.965, 4.36], [4.79, 4.06], [2.105, 4.06]] },
  { level: SHOULDER, poly: [[5.065, 4.36], [5.64, 4.36], [5.605, 4.405], [9.9, 4.405], [9.9, 4.06], [4.9, 4.06]] },
  // Under them, aft: down to the channel over the pod's housing; in it a recess along its foot, a smaller one before it.
  {
    level: SHOULDER,
    poly: [[-0.2, 4.36], [1.31, 4.36], [2.075, 3.92], [4.55, 3.92], [4.6, 3.87], [4.98, 3.87], [4.6, 3.575], [4.045, 3.575], [3.64, 3.17], [-0.2, 3.17]],
    holes: [
      [[1.09, 3.47], [2.67, 3.48], [2.84, 3.33], [1.69, 3.3], [1.69, 3.22], [1.36, 3.22]],
      [[2.92, 3.345], [3.34, 3.345], [3.33, 3.25], [3.2, 3.25]],
    ],
  },
  // The six-sided plate.
  { level: -0.02, poly: [[3.675, 3.12], [4.07, 3.455], [5.1, 3.455], [5.44, 3.12], [5.1, 2.82], [3.955, 2.82]] },
  // Fore, by the nose: the upper one, a recess running into it from the nose, its foot stepping down; the lower one, a recess along its
  // foot, stepping up at the nose; a raised band on it.
  {
    level: 0,
    poly: [
      [5.14, 3.92], [9.9, 3.92], [9.9, 3.42], [5.73, 3.42], [5.645, 3.31], [6.17, 3.31], [6.44, 3.12], [9.9, 3.12], [9.9, 2.44], [7.57, 2.44], [7.425, 2.54],
      [6.505, 2.54], [6.025, 2.83], [5.28, 2.83], [5.57, 3.1], [5.14, 3.575], [4.76, 3.575],
    ],
  },
  {
    level: 0,
    poly: [
      [4.75, 2.73], [5.995, 2.73], [6.45, 2.44], [9.9, 2.44], [9.9, 2.16], [8.01, 2.16], [7.745, 1.95], [7.005, 1.94], [6.995, 1.9], [6.22, 1.9], [6.33, 1.84],
      [9.9, 1.84], [9.9, 1.3], [5.22, 1.3], [5.2, 2.46],
    ],
  },
  {
    level: 0.015,
    poly: [
      [5.51, 2.12], [5.565, 2.24], [6.01, 2.24], [6.04, 2.33], [6.27, 2.33], [6.515, 2.21], [7.405, 2.21], [7.545, 2.1], [6.755, 2.1], [6.675, 1.99], [6.435, 1.99],
      [6.22, 2.12],
    ],
  },
  // The pod's housing, its upper part and its lower, recesses between them; a recess at the lower one's rear edge.
  {
    level: 0,
    poly: [
      [-0.2, 3.0], [3.6, 3.0], [3.9, 2.73], [4.56, 2.73], [5.06, 2.42], [5.07, 2.045], [4.83, 2.045], [4.83, 2.13], [3.94, 2.13], [3.785, 2.225],
      [3.155, 2.225], [3.01, 2.35], [2.19, 2.35], [2.02, 2.25], [-0.2, 2.25],
    ],
  },
  {
    level: -0.02,
    poly: [[-0.2, 2.25], [2.02, 2.25], [2.375, 2.235], [2.91, 2.235], [3.18, 2.045], [5.07, 2.045], [5.1, 1.3], [-0.2, 1.3]],
    holes: [[[1.77, 2.2], [2.01, 2.2], [2.35, 2.0], [2.06, 2.0]]],
  },
  // (Along its foot a ledge, from the rear.)
  { level: -0.004, poly: [[-0.2, 1.58], [3.31, 1.58], [3.38, 1.3], [-0.2, 1.3]] },
];
/** Lines drawn on the plates, each on its own level, so wide: seams on the aft plate and the pod's housing, short ledges low on the housing. */
const SIDE_LINES: readonly { level: number; wide: number; line: readonly P2[] }[] = [
  { level: SHOULDER, wide: 0.016, line: [[0.66, 3.71], [1.655, 3.73], [1.1, 4.15]] },
  { level: 0, wide: 0.014, line: [[1.37, 2.56], [2.14, 2.56], [2.28, 2.65]] },
  { level: 0, wide: 0.014, line: [[3.56, 2.72], [3.69, 2.62]] },
  { level: 0, wide: 0.014, line: [[4.195, 2.64], [4.46, 2.5], [3.73, 2.49], [3.71, 2.46], [3.28, 2.45]] },
  { level: -0.02, wide: 0.014, line: [[3.03, 1.75], [3.445, 1.755]] },
  { level: -0.02, wide: 0.014, line: [[3.545, 1.895], [3.81, 1.9]] },
  { level: -0.02, wide: 0.014, line: [[4.195, 1.87], [4.46, 1.875]] },
  { level: -0.02, wide: 0.014, line: [[4.6, 1.8], [4.9, 1.805]] },
];
/**
 * The pods' housings run on past the rear, their upper part only (the show's stills from in front and its clip from behind): its end, along
 * the hull from its rear end at the roof (m) and how high (m), from the corner of the shell over it to where it stands out furthest; how
 * thick its shell is (the print model's side panels).
 */
const POD_END: readonly P2[] = [[1.09, 1.3798], [1.135, 1.2], [1.225, 0.95], [1.315, 0.72], [1.35, 0.633]];
const POD_SHELL = 0.1;
/**
 * Its rear, the ramp's face, measured on the print model the owner gave as accurate seen square to it from behind (outside the repo), with
 * the card's view from behind and the show's clip of it flying off: across (m, its port side +) and up the rear from the floor (m). A rim
 * round it; the rear set back in it; the door, its top corners cut, a step in its top edge; on it a plate like a tower, its legs
 * splaying low down; on that its middle standing out further, a notch at its head, a pointed arch cut out between its legs; under the door
 * the slot of the ramp's hinge, a post at each end; slots and lines on the rear each side of the door, not the same on both.
 */
const REAR_RIM = 0.2;
const REAR_SUNK = 0.06;
/** How far out of the rear (set back in its rim) the door stands, the tower on it, and the tower's middle (the print model: some 20, 26, 30 cm). */
const REAR_UP = { door: 0.14, tower: 0.19, middle: 0.23 };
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
  [[1.26, 1.645], [1.26, 2.34], [1.49, 1.97], [1.26, 1.645]],
  [[1.335, 1.525], [1.335, 1.19], [1.466, 1.08], [1.49, 0.94], [1.49, 0.44]],
  [[-1.15, 2.5], [-1.15, 1.12], [-1.277, 1.25], [-1.277, 2.38]],
  [[-1.5, 1.73], [-1.383, 1.57], [-1.383, 1.11], [-1.466, 1.08], [-1.49, 0.42]],
];
/**
 * Its belly, measured on the print model's two floor plates (outside the repo): across (m, its port side +) and along from where the plates
 * meet (m: forward on the fore plate, back on the aft one). On the tray's flat bottom a frame round a field sunk so deep up into it; down
 * the field's middle a spine, not so deep, widening to its full width at its fore end; either side a channel, a block on its outer edge,
 * slats across it fore, rods along it aft; on the spine a block, a ringed disc, two discs, and a bottle-shaped outline either side of where
 * the plates meet, standing to the frame's level.
 */
const BELLY = { half: 1.0075, fore: 3.185, aft: 2.365, deep: 0.13, spine: 0.04 };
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
const AFT_SPINE: readonly P2[] = [[-0.3175, 0], [0.3175, 0], [0.3175, 2.285], [-0.3175, 2.285]];
const AFT_SPINE_END: readonly P2[] = [[-0.2425, 2.285], [0.2425, 2.285], [0.2425, 2.365], [-0.2425, 2.365]];
const AFT_BLOCK: readonly P2[] = [[-1.0075, 1.985], [-0.8175, 1.91], [-0.8175, 0.615], [-1.0025, 0.555]];
const AFT_RODS = { x: 0.3925, r: 0.04, runs: [[0.46, 0.91], [1.02, 1.495], [1.6, 1.975]] as const };
const AFT_DISCS: readonly P2[] = [[0.1225, 1.225], [0.1175, 0.985]];
const AFT_SLATS = [0.245, 0.34];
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
/** The same with several: from the one reaching furthest right on, so that no cut runs through another hole. */
function withHoles(outer: readonly P2[], holes: readonly (readonly P2[])[]): P2[] {
  const right = (h: readonly P2[]) => Math.max(...h.map((p) => p[0]));
  return [...holes].sort((a, b) => right(b) - right(a)).reduce<P2[]>((o, h) => withHole(o, h), [...outer]);
}

/** A corner: its place, its normal, where it is in its own frame, how much of the day's light reaches it (all of it if not said). */
type Corner = { p: V3; n: V3; l?: P2; lit?: number };
/** How much of the day's light reaches a place on a surface, 0 to 1. */
type Light = (a: number, b: number) => number;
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
        this.out.push(...q.p, ...q.n, ...(q.lit === undefined ? col : mul(col, q.lit)), l[0], l[1], su, sv, mat, how.edges ?? 0, 0);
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
  /** The same, facing out of the surface, as the day's light falls on it (worked out every so far, m). */
  shaded(surf: Surface, poly: readonly P2[], h: number, col: V3, mat: number, light: Light, every = 0.1) {
    for (const piece of cells(triangles(poly).map((t) => t.map((i) => poly[i]!)), every)) {
      const corners = piece.map(([a, b]): Corner => ({ p: surf.at(a, b, h), n: surf.out(a, b), lit: light(a, b) }));
      this.poly(corners, col, mat, { facing: corners[0]!.n });
    }
  }
  /**
   * A wall along an outline on a surface, from one height off it to another, facing away from the outline's inside (or into it); only
   * along the edges `keep` says (each by its first corner).
   */
  wall(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number, inward = false, keep: (i: number) => boolean = () => true) {
    const right = area2(poly) > 0 !== inward;
    for (let i = 0; i < poly.length; i++) {
      if (!keep(i)) continue;
      const line = along(poly[i]!, poly[(i + 1) % poly.length]!, surf.bends);
      for (let k = 0; k + 1 < line.length; k++) this.rise(surf, [line[k]!, line[k + 1]!], [line[k]!, line[k + 1]!], lo, hi, right, col, mat);
    }
  }
  /** A slab: an outline standing on a surface from `lo` to `hi`, its top (as the day's light falls on it, if said) and its walls. */
  slab(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number, light?: Light) {
    if (light) this.shaded(surf, poly, hi, col, mat, light, 0.16);
    else this.laid(surf, poly, hi, col, mat);
    this.wall(surf, poly, lo, hi, mul(col, 0.86), mat);
  }
  /**
   * A wall along a line on a surface, from one height off it to another, facing the line's right (or its left): the line at its foot and at
   * its top (the same, but where the hull's end cuts it at a slant).
   */
  rise(surf: Surface, [a, b]: readonly [P2, P2], [c, d]: readonly [P2, P2], lo: number, hi: number, right: boolean, col: V3, mat: number) {
    const quad = [surf.at(a[0], a[1], lo), surf.at(b[0], b[1], lo), surf.at(d[0], d[1], hi), surf.at(c[0], c[1], hi)];
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
    if (l < 1e-9) return;
    // (The way it faces, in the surface's own two numbers, then in space.)
    const o: P2 = right ? [(b[1] - a[1]) / l, -(b[0] - a[0]) / l] : [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
    const [u, r] = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
    const out = sub(surf.at(u + o[0] * 1e-3, r + o[1] * 1e-3, 0), surf.at(u - o[0] * 1e-3, r - o[1] * 1e-3, 0));
    const square = unit(cross(sub(quad[1]!, quad[0]!), sub(quad[3]!, quad[0]!)));
    const n = dot(square, out) >= 0 ? square : mul(square, -1);
    const tall = Math.abs(hi - lo) || 1;
    this.poly(quad.map((p, k): Corner => ({ p, n, l: [0, k < 2 ? 0 : tall] })), col, mat, { facing: n, size: [1, tall], edges: WALL });
  }
  /**
   * A plate on the hull's side between two levels off it, its top and its walls (out of it along its edges, into its holes), all cut strip
   * by strip to where the hull ends.
   */
  plate(surf: Surface, strips: readonly Strip[], poly: readonly P2[], lo: number, hi: number, col: V3, holes: readonly (readonly P2[])[] = []) {
    // (Which strip a piece of it is on: an edge between two, on the one over it.)
    const strip = (r: number) => strips.find((q) => r >= q.lo - 1e-4 && r < q.hi - 1e-4);
    const middle = (part: readonly P2[]) => part.reduce((m, p) => m + p[1], 0) / part.length;
    const outline = withHoles(poly, holes);
    for (const [i, j, k] of triangles(outline))
      for (const piece of pieces([outline[i]!, outline[j]!, outline[k]!], surf.bends)) {
        const on = strip(middle(piece));
        const corners = on ? on.aft(on.fore(piece, hi, false), hi, false).map(([a, b]): Corner => ({ p: surf.at(a, b, hi), n: surf.out(a, b) })) : [];
        this.poly(corners, col, MAT.hull, { facing: corners.reduce<V3>((m, c) => add(m, c.n), [0, 0, 0]) });
      }
    for (const [ring, into] of [[poly, false] as const, ...holes.map((h) => [h, true] as const)]) {
      const right = area2(ring) > 0 !== into;
      for (let i = 0; i < ring.length; i++) {
        const line = along(ring[i]!, ring[(i + 1) % ring.length]!, surf.bends);
        for (let k = 0; k + 1 < line.length; k++) {
          const part = [line[k]!, line[k + 1]!];
          // (At its rear a wall ends where the plate it bounds does: that strip is on the plate's own side of it.)
          const inward = (right ? 1 : -1) * Math.sign(part[1]![0] - part[0]![0]) * 1e-3;
          const [on, own] = [strip(middle(part)), strip(middle(part) + inward)];
          if (!on || !own) continue;
          // (Over the brow and past the ramp a wall runs on to the end only as deep as the shell is thick, so that nothing of it hangs under it.)
          const thick = -shellDeep(middle(part));
          const tiers: [number, number, boolean][] = on.brow || own.tail ? [[lo, thick, true], [thick, hi, false]] : [[lo, hi, false]];
          for (const [from, to, short] of tiers) {
            const [[a, b], [c, d]] = [from, to].map((h) => own.aft(on.fore(part, h, short), h, short)) as [P2[], P2[]];
            if (a && b && c && d) this.rise(surf, [a, b], [c, d], from, to, right, mul(col, 0.86), MAT.hull);
          }
        }
      }
    }
  }
  /**
   * A groove: a dark line on a surface, lying on what is so far off it; along its lower side (its far side if it runs up and down) a pale
   * lip, the groove's wall that faces up catching the light, as on the set piece's sunlit stills.
   */
  groove(surf: Surface, line: readonly P2[], wide: number, h: number, light: Light = () => 1) {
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
      this.laid(surf, lip, h + 0.003, mul(COLOURS[MAT.hull]!, 1.45 * light((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)), MAT.hull);
    }
  }
}

/** How high its side is so far round from its floor's middle (m). */
function heightAt(s: Shape, r: number): number {
  const fine = section(s, 0.01);
  const k = Math.max(1, fine.findIndex((c) => c.s >= r));
  const [a, b] = [fine[k - 1]!, fine[k]!];
  return a.p[1] + ((b.p[1] - a.p[1]) * (r - a.s)) / (b.s - a.s);
}

/** Its ends: where the nose's face, the chin and the ramp's plane are so high up (z), and the ways out of them; `rear`: the roof's own end. */
export function ends(s: Shape = SHAPE) {
  const had = known.get(s);
  if (had) return had;
  const made = endsOf(s);
  known.set(s, made);
  return made;
}
const known = new WeakMap<Shape, ReturnType<typeof endsOf>>();
function endsOf(s: Shape) {
  const front = s.long / 2;
  const rear = -s.long / 2;
  const faceAt = (y: number) => front - ((y - s.lip) * s.noseRun) / (s.tall - s.lip);
  const chinAt = (y: number) => front - ((s.lip - y) * s.chinRun) / Math.max(s.lip, 1e-6);
  const noseAt = (y: number) => (y >= s.lip ? faceAt(y) : chinAt(y));
  const rearAt = (y: number) => rear + s.tail + ((s.tall - y) * s.rearRun) / s.tall;
  const faceOut = unit([0, s.noseRun, s.tall - s.lip]);
  const chinOut = unit([0, -s.chinRun, s.lip]);
  const rearOut = unit([0, -s.rearRun, -s.tall]);
  return { front, rear, faceAt, chinAt, noseAt, rearAt, faceOut, chinOut, rearOut };
}

/** Which part of the nose a stretch of the hull's section ends in: the brow over the top, a cheek either side, the face between them. */
type NoseZone = 'brow' | 'cheek' | 'face';
function noseZone(a: P2, b: P2): NoseZone {
  if (Math.min(a[1], b[1]) >= BROW_FROM - 1e-6) return 'brow';
  if (Math.max(a[1], b[1]) <= CHEEK_TO + 1e-6 && Math.min(Math.abs(a[0]), Math.abs(b[0])) >= CHEEK_FOOT - 1e-6) return 'cheek';
  return 'face';
}
/**
 * Where the hull ends at the nose so high up (z): at the face, set back from the nose's plane; at the brow's front and the cheeks', straight
 * forward of it; under the cheeks' tip on the slope back to the floor at the face's foot.
 */
function noseEnd(s: Shape, y: number, zone: NoseZone): number {
  const e = ends(s);
  const face = (at: number) => e.front - (SUNK + (at - s.lip) * e.faceOut[1]) / e.faceOut[2];
  if (zone === 'face') return face(y);
  if (zone === 'brow' || y >= TIP) return face(y) + FORWARD;
  const [foot, tip] = [face(0), face(TIP) + FORWARD];
  return foot + ((tip - foot) * y) / TIP;
}
/**
 * Its tail: past the ramp's plane run on the roof, from so far round (m), to an upright end, and either side the plates under its shoulder,
 * from so far round to so far, to an end sloping forward so far for each metre down (40° from the floor: 36 to 42° on the show's clip, its stills
 * and a blueprint), until it meets the ramp's plane over the pods' housings. Between them the channel runs out open: the sky shows through it.
 */
const ROOF_FROM = 4.47;
const WING = { from: 3.17, to: 4.36, lean: 1.192 };
const WING_TOP = heightAt(SHAPE, WING.to);
/** Which part of its rear a stretch of the hull's side ends in (its middle so far round): the roof, the plates beside it, the ramp's plane. */
type TailZone = 'roof' | 'wing' | 'ramp';
const tailZone = (r: number): TailZone => (r > ROOF_FROM ? 'roof' : r > WING.from && r < WING.to ? 'wing' : 'ramp');
/** Where the hull ends at its rear so high up (z). */
function tailEnd(s: Shape, y: number, zone: TailZone): number {
  const e = ends(s);
  return Math.min(e.rearAt(y), zone === 'ramp' ? Infinity : zone === 'roof' ? e.rear : e.rear + (WING_TOP - y) * WING.lean);
}
/** Whether a place is in a polygon. */
function within(poly: readonly P2[], [x, y]: P2): boolean {
  let odd = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [a, b] = [poly[i]!, poly[j]!];
    if (a[1] > y !== b[1] > y && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]) odd = !odd;
  }
  return odd;
}
/** How high the sides' plates begin and end where they run out at the hull's ends: the hull's section has a corner at each. */
const SIDE_STEPS: readonly number[] = [...new Set(SIDE_PLATES.flatMap((pl) => pl.poly.filter(([u]) => u > SHAPE.long || u < 0).map(([, r]) => r)))]
  .filter((r) => r > SHAPE.keel + 1e-6 && r < 5.4)
  .map((r) => heightAt(SHAPE, r));
/** How far off the hull's surface what lies there is (so far along from the roof's rear end, so far round): a plate, or the channels' floor. */
const levelAt = (at: P2) => SIDE_PLATES.reduce((m, pl) => (pl.level > m && within(pl.poly, at) ? pl.level : m), -SIDE_DEEP);
/**
 * The hull's edge at its nose or at the ramp's plane, its port side, between two heights: the corners of its side there (`flank`, from its foot
 * up), each stretch as far off the hull's surface as what runs out at it, a plate, the floor of a channel between two, or the inside of what
 * runs on past the ramp, so that nothing of that end stands over them or closes a channel.
 */
function sideEdge(s: Shape, flank: readonly { p: P2; n: P2; s: number }[], end: 'nose' | 'rear', lo: number, hi: number): P2[] {
  const out: P2[] = [];
  for (let k = 0; k + 1 < flank.length; k++) {
    const [a, b] = [flank[k]!, flank[k + 1]!];
    if (a.p[1] < lo - 1e-9 || b.p[1] > hi + 1e-9) continue;
    const y = (a.p[1] + b.p[1]) / 2;
    const r = (a.s + b.s) / 2;
    const level = levelAt([(end === 'nose' ? noseEnd(s, y, noseZone(a.p, b.p)) - 0.01 : ends(s).rearAt(y) + 0.01) - ends(s).rear, r]);
    for (const c of [a, b]) {
      const h = end === 'rear' && tailZone(r) !== 'ramp' ? -shellDeep(c.s) : level;
      const q: P2 = [c.p[0] + c.n[0] * h, c.p[1] + c.n[1] * h];
      const last = out[out.length - 1];
      if (!last || Math.hypot(q[0] - last[0], q[1] - last[1]) > 1e-9) out.push(q);
    }
  }
  return out;
}

export type Jumper = {
  /** Its hull and cabin, and its panes of glass (drawn after, see-through): triangles, STRIDE floats a corner. */
  solid: Float32Array;
  glass: Float32Array;
  /** A sphere that holds it. */
  centre: V3;
  radius: number;
};

/**
 * Between each two corners of the section round the hull's side (how far round, m), what is kept of a piece of a plate lying so far off the
 * surface there: up to where the hull ends at its nose (`fore`), from where it ends at its rear (`aft`), as high as that is (lower, the deeper
 * it lies): at the brow's front where it is under the brow (`brow`), at the tail's end where that is (`tail`), or if asked no further than
 * the face and the ramp's plane.
 */
type Strip = { lo: number; hi: number; brow: boolean; tail: boolean; fore: Kept; aft: Kept };
type Kept = (part: readonly P2[], h: number, short: boolean) => P2[];
function hullStrips(s: Shape, flank: readonly { p: P2; n: P2; s: number }[]): Strip[] {
  const e = ends(s);
  return flank.slice(1).map((b, k) => {
    const a = flank[k]!;
    const [nose, tail] = [noseZone(a.p, b.p), tailZone((a.s + b.s) / 2)];
    const keep = (part: readonly P2[], h: number, end: (y: number) => number, sign: number) => {
      const [ua, ub] = [end(a.p[1] + a.n[1] * h) - e.rear, end(b.p[1] + b.n[1] * h) - e.rear];
      return keepSide(part, (p) => sign * ((p[0] - ua) * (b.s - a.s) - (ub - ua) * (p[1] - a.s)));
    };
    return {
      lo: a.s,
      hi: b.s,
      brow: nose === 'brow',
      tail: tail !== 'ramp',
      fore: (part, h, short) => keep(part, h, (y) => (a.p[1] < 0 ? skirtEnd(s, y) : noseEnd(s, y, nose === 'brow' && short ? 'face' : nose)), -1),
      aft: (part, h, short) => keep(part, h, (y) => tailEnd(s, y, short ? 'ramp' : tail), 1),
    };
  });
}

/** Where its sides' lower part, under its floor, ends at the nose so high up (z; `y` under 0): sloping back from the floor to its foot. */
function skirtEnd(s: Shape, y: number): number {
  return ends(s).rearAt(0) + MEET + CHIN.top + ((CHIN.top - CHIN.foot) / SKIRT) * y;
}
/** Its side alone, as `section`'s corners: from the foot of what runs on under its floor's edge up to the middle of its roof. */
function flankOf(s: Shape, half: readonly { p: P2; n: P2; s: number }[]): { p: P2; n: P2; s: number }[] {
  const keel = half.reduce((k, c, i) => (c.p[1] === 0 ? i : k), 0);
  const under: { p: P2; n: P2; s: number }[] = [];
  let last = half[keel]!;
  for (let k = 1; k <= 4; k++) {
    const y = (-SKIRT * k) / 4;
    const p: P2 = [halfAt(y, s), y];
    const n = unit([1, -(halfAt(y + 1e-4, s) - halfAt(y - 1e-4, s)) / 2e-4, 0]);
    last = { p, n: [n[0], n[1]], s: last.s - Math.hypot(p[0] - last.p[0], p[1] - last.p[1]) };
    under.push(last);
  }
  return [...under.reverse(), ...half.slice(keel)];
}

/** The puddle jumper, its pods in, its floor at y = 0 (its belly hangs `JUMPER.hang` under it), its nose towards +z, its port side +x. */
export function makeJumper(s: Shape = SHAPE): Jumper {
  const solid = new Mesh();
  const glass = new Mesh();
  const HULL = COLOURS[MAT.hull]!;
  const e = ends(s);
  const half = section(s, 0.04, [s.lip, TIP, CHEEK_TO, BROW_FROM, ...SIDE_STEPS], [CHEEK_FOOT]);
  // Round the whole section: its port half, then its starboard half back down.
  const ring = [...half, ...half.slice(1, -1).reverse().map((c) => ({ p: [-c.p[0], c.p[1]] as P2, n: [-c.n[0], c.n[1]] as P2, s: 0 }))];
  const N = ring.length;
  // --- The tube, from the rear's cut to the nose's: the base its sides' plates stand on, sunk under its surface, dark in the channels
  // between them. (To the face at the nose, forward to the cheeks' front where they are; under the brow to the face, the plates over it
  // reaching on to the brow.) The floor is the belly's.
  const BASE = mul(HULL, 0.62);
  const sunk = (c: { p: P2; n: P2 }): { p: P2; n: P2 } => ({ p: [c.p[0] - c.n[0] * SIDE_DEEP, c.p[1] - c.n[1] * SIDE_DEEP], n: c.n });
  for (let i = 0; i < N; i++) {
    const [a, b] = [ring[i]!, ring[(i + 1) % N]!];
    if (a.p[1] === 0 && b.p[1] === 0) continue;
    // (Higher up the cheeks are thinner than it is sunk, and no channel runs out at their front.)
    const zone = noseZone(a.p, b.p) === 'cheek' && Math.max(a.p[1], b.p[1]) < 0.7 ? 'cheek' : 'face';
    const [p, q] = [sunk(a), sunk(b)];
    const at = (c: { p: P2; n: P2 }, z: number): Corner => ({ p: [c.p[0], c.p[1], z], n: [c.n[0], c.n[1], 0] });
    solid.poly([at(p, e.rearAt(p.p[1])), at(q, e.rearAt(q.p[1])), at(q, noseEnd(s, q.p[1], zone)), at(p, noseEnd(s, p.p[1], zone))], BASE, MAT.hull);
  }
  // (The same under its floor's edge, down to its side's foot.)
  const flank = flankOf(s, half);
  for (const side of [1, -1])
    for (let i = 0; i + 1 < flank.length && flank[i]!.p[1] < 0; i++) {
      const [a, b] = [flank[i]!, flank[i + 1]!];
      const [p, q] = [sunk(a), sunk(b)];
      const at = (c: { p: P2; n: P2 }, z: number): Corner => ({ p: [side * c.p[0], c.p[1], z], n: [side * c.n[0], c.n[1], 0] });
      solid.poly([at(p, e.rearAt(p.p[1])), at(q, e.rearAt(q.p[1])), at(q, skirtEnd(s, b.p[1])), at(p, skirtEnd(s, a.p[1]))], BASE, MAT.hull);
      // (At its foot straight down to the sides' flat underside, whose other face a channel running down to it shows.)
      if (i > 0) continue;
      const [x, y0] = a.p;
      const [za, zb] = [e.rearAt(y0), skirtEnd(s, y0)];
      const q0 = p.p;
      solid.flat([[side * q0[0], q0[1], e.rearAt(q0[1])], [side * q0[0], q0[1], zb], [side * q0[0], y0, zb], [side * q0[0], y0, za]], [side, 0, 0], BASE, MAT.hull);
      solid.flat([[side * q0[0], y0, za], [side * x, y0, za], [side * x, y0, zb], [side * q0[0], y0, zb]], [0, 1, 0], BASE, MAT.hull);
      // (And at its rear end the rear's other face, which shows over that underside's edge from low down in front.)
      solid.flat([[side * q0[0], q0[1], e.rearAt(q0[1])], [side * q0[0], y0, za], [side * x, y0, za]], mul(e.rearOut, -1), BASE, MAT.hull);
    }
  face(solid, glass, s, flank);
  belly(solid, s, flank);
  sides(solid, s, flank);
  rear(solid, s, ring, flank);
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
 * How much of the day's light reaches a place on one of its flat ends (its way out `out`; `place`: where a place on it is across and up, `at`
 * how far along the hull it is so high up) past what runs on beyond it, straight along the hull (`walls`: lines round the hull's section,
 * across and up, m, each with where it ends so high up, z): the share of what comes from all round before it, the ground's a third as strong
 * as the sky's, that they don't hide; a little comes back off them.
 */
type Screen = { line: readonly P2[]; end: (y: number) => number };
function daylight(out: V3, place: (a: number, b: number) => P2, at: (y: number) => number, walls: readonly Screen[]): Light {
  const rise = unit(cross([1, 0, 0], out));
  const WAYS = 64;
  // (Ways spread evenly as light falls on it.)
  const ways = Array.from({ length: WAYS }, (_, k) => {
    const [r, a] = [Math.sqrt((k + 0.5) / WAYS), k * 2.399963];
    const d = add(add([r * Math.cos(a), 0, 0], mul(rise, r * Math.sin(a))), mul(out, Math.sqrt(1 - r * r)));
    return { d, bright: d[1] > 0 ? 1 : 0.35 };
  });
  const all = ways.reduce((m, w) => m + w.bright, 0);
  const sign = Math.sign(out[2]);
  const parts = walls.flatMap(({ line, end }) => line.slice(1).map((b, i) => ({ a: line[i]!, b, end })));
  const known = new Map<number, number>();
  return (x, v) => {
    const key = Math.round(Math.abs(x) * 1e4) * 1e6 + Math.round(v * 1e4);
    const had = known.get(key);
    if (had !== undefined) return had;
    // (From a centimetre in off the walls' own feet.)
    const [px, py] = place(Math.abs(x), v);
    const l = Math.hypot(px, py - 1.4) || 1;
    const [x0, y0] = [px - (0.01 * px) / l, py - (0.01 * (py - 1.4)) / l];
    const z0 = at(y0);
    let seen = 0;
    for (const { d, bright } of ways) {
      const hidden = parts.some(({ a, b, end }) => {
        // (Hidden where the way crosses a wall before that ends: the wall's ends either side of the way, and the crossing ahead on it.)
        const [pa, pb] = [d[0] * (a[1] - y0) - d[1] * (a[0] - x0), d[0] * (b[1] - y0) - d[1] * (b[0] - x0)];
        if (pa > 0 === pb > 0) return false;
        const k = pa / (pa - pb);
        const [cx, cy] = [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
        const t = Math.abs(d[0]) > Math.abs(d[1]) ? (cx - x0) / d[0] : (cy - y0) / d[1];
        return t > 0 && sign * (end(cy) - z0 - t * d[2]) > 0;
      });
      if (!hidden) seen += bright;
    }
    const lit = 0.14 + (0.86 * seen) / all;
    known.set(key, lit);
    return lit;
  };
}

/**
 * The nose: the face set back from the nose's plane out to the hull's edge, the windshield and its frame, the pocket under it and its slot,
 * the one over it, the line round the face; the brow over it; the cheeks either side, standing forward of it along the hull. `flank`: the
 * side's corners, from its foot up. Its edge is the sides' own all the way up (`sideEdge`): their channels run out at it, open.
 */
function face(solid: Mesh, glass: Mesh, s: Shape, flank: readonly { p: P2; n: P2; s: number }[]) {
  const e = ends(s);
  const up = unit([0, s.tall - s.lip, -s.noseRun]);
  const out = e.faceOut;
  const surf: Surface = { at: (x, v, h) => [x + out[0] * h, s.lip + up[1] * v + out[1] * h, e.front + up[2] * v + out[2] * h], out: () => out, bends: [] };
  // (On the face and forward along the hull from it: the cheeks and the brow.)
  const along: Surface = { at: (x, v, h) => add(surf.at(x, v, -SUNK), [0, 0, h]), out: () => out, bends: [] };
  const HULL = COLOURS[MAT.hull]!;
  // A place of the section on the face (across, up it).
  const flat = ([x, y]: P2): P2 => [x, (y - s.lip + SUNK * out[1]) / up[1]];
  const mirror = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [-x, v]);
  const turn = (pts: readonly P2[]): P2[] => [...pts].reverse();
  /** An outline's port half, from the middle round to the middle, closed by the same on the other side. */
  const whole = (port: readonly P2[]): P2[] => [...port, ...turn(mirror(port)).filter(([x]) => x < -1e-9)];
  const floor = flat([0, 0])[1];
  const tip = flat([0, TIP])[1];
  const edge = (lo: number, hi: number) => sideEdge(s, flank, 'nose', lo, hi);
  // The brow's front, its port half from its end to the middle: its outer edge, the roof's own plates'; its inner one, as deep as it is thick.
  const lid = edge(BROW_FROM, s.tall).map(flat);
  const inside = flank
    .filter((c) => c.p[1] >= BROW_FROM - 1e-9)
    .map(({ p, n, s }) => ({ at: flat([p[0] - n[0] * shellDeep(s), p[1] - n[1] * shellDeep(s)]), n }));
  const lip = inside.map((c) => c.at);
  // A cheek's inner edge on the face, from its tip up to its top (that square to the hull's surface, as the recess's wall beside it is).
  const high = flank.find((c) => Math.abs(c.p[1] - CHEEK_TO) < 1e-6)!;
  const inner: P2[] = [[CHEEK_TIP, tip], ...CHEEK_EDGE, flat([high.p[0] - high.n[0] * CHEEK_RIM, high.p[1] - high.n[1] * CHEEK_RIM])];
  // The face: from the floor's middle out to the port cheek, up its inner edge, up the hull's edge to the brow, along its inside to the
  // middle; the same to starboard; the frame's opening, the pocket with its slot and the one over the windshield cut out of it.
  const poly = whole([[0, floor], [CHEEK_FOOT, floor], ...inner, ...edge(CHEEK_TO, BROW_FROM).map(flat), ...lip]);
  const slotAt = POCKET.findIndex((p) => p[0] === SLOT.x && p[1] === SLOT.to);
  const hole: P2[] = [...POCKET.slice(0, slotAt + 1), [SLOT.x, SLOT.from], [-SLOT.x, SLOT.from], ...POCKET.slice(slotAt + 1)];
  // (Darker the more of the sky the brow and the cheeks hide from it.)
  const place = (x: number, v: number): P2 => [x, surf.at(x, v, -SUNK)[1]];
  const stands = [lip.filter((_, k) => k % 3 === 0 || k === lip.length - 1), inner].map((line) => line.map(([x, v]) => place(x, v)));
  const light = daylight(out, place, (y) => noseEnd(s, y, 'face'), [...stands, ...stands.map(mirror)].map((line) => ({ line, end: (y) => noseEnd(s, y, 'brow') })));
  solid.shaded(surf, withHoles(poly, [FRAME, hole, OVER]), -SUNK, HULL, MAT.hull, light);
  // The frame standing on it, the glass behind.
  const BRONZE = COLOURS[MAT.bezel]!;
  solid.laid(surf, withHole(FRAME, GLASS), -SUNK + FRAME_UP, BRONZE, MAT.bezel);
  solid.wall(surf, FRAME, -SUNK, -SUNK + FRAME_UP, mul(BRONZE, 0.8), MAT.bezel);
  solid.wall(surf, GLASS, -FACE_IN - 0.03, -SUNK + FRAME_UP, mul(BRONZE, 0.7), MAT.bezel, true);
  glass.laid(surf, GLASS, -SUNK - 0.05, COLOURS[MAT.glass]!, MAT.glass);
  // The pockets, their walls but where the slot opens under the one; the slot, its floor sloping in, dark.
  solid.shaded(surf, OVER, -SUNK - OVER_DEEP, mul(HULL, 0.97), MAT.hull, light);
  OVER.forEach(([x, v], i) => {
    const [x1, v1] = OVER[(i + 1) % OVER.length]!;
    solid.wall(surf, OVER, -SUNK - OVER_DEEP, -SUNK, mul(HULL, 0.8 * light((x + x1) / 2, (v + v1) / 2)), MAT.hull, true, (k) => k === i);
  });
  solid.shaded(surf, POCKET, -SUNK - POCKET_DEEP, mul(HULL, 0.97), MAT.hull, light);
  solid.wall(surf, POCKET, -SUNK - POCKET_DEEP, -SUNK, mul(HULL, 0.8), MAT.hull, true, (i) => i !== slotAt);
  const P = (x: number, v: number, h: number) => surf.at(x, v, h);
  const [sx, s0, s1] = [SLOT.x, SLOT.from, SLOT.to];
  const slope = unit(cross(sub(P(sx, s0, -SUNK), P(-sx, s0, -SUNK)), sub(P(-sx, s1, -SLOT.deep), P(-sx, s0, -SUNK))));
  solid.flat([P(-sx, s0, -SUNK), P(sx, s0, -SUNK), P(sx, s1, -SLOT.deep), P(-sx, s1, -SLOT.deep)], dot(slope, out) > 0 ? slope : mul(slope, -1), COLOURS[MAT.gap]!, MAT.gap);
  solid.flat([P(-sx, s1, -SLOT.deep), P(sx, s1, -SLOT.deep), P(sx, s1, -SUNK - POCKET_DEEP), P(-sx, s1, -SUNK - POCKET_DEEP)], mul(up, -1), mul(HULL, 0.45), MAT.hull);
  for (const side of [-1, 1]) solid.flat([P(side * sx, s0, -SUNK), P(side * sx, s1, -SLOT.deep), P(side * sx, s1, -SUNK)], [-side, 0, 0], mul(HULL, 0.5), MAT.hull);
  // The brow: its front, from one end over the top to the other, a seam across it where the roof's shoulder begins; its inside, straight back
  // along the hull to the face, dark: hardly any of the sky reaches in under it. (Its ends are the roof's own walls, run on to its front.)
  solid.laid(along, [...lid, ...turn(mirror(lid)).slice(1), ...mirror(lip), ...turn(lip).slice(1)], FORWARD, mul(HULL, 1.03), MAT.hull);
  for (const side of [1, -1]) {
    const back = (c: (typeof inside)[number], h: number): Corner => ({ p: along.at(side * c.at[0], c.at[1], h), n: [-side * c.n[0], -c.n[1], 0], l: [0, h] });
    for (let k = 0; k + 1 < inside.length; k++) {
      const [a, b] = [inside[k]!, inside[k + 1]!];
      solid.poly([back(a, 0), back(b, 0), back(b, FORWARD), back(a, FORWARD)], mul(HULL, 0.55), MAT.hull, { size: [1, FORWARD], edges: WALL });
    }
    const seam = flank.find((c) => c.s > BROW_SEAM - 1e-3)!;
    const across = [0.006 - SHOULDER, shellDeep(seam.s) - 0.004].map((d): P2 => flat([side * (seam.p[0] - seam.n[0] * d), seam.p[1] - seam.n[1] * d]));
    solid.groove(along, across, 0.012, FORWARD);
  }
  // The cheeks: their front, cut where the sides' channel runs out at it; their inner side, its two panels green, its top; under their tip
  // the slope back to the floor, and what is left of their inner side over that. The line round the face from each up and over.
  const port = edge(TIP, CHEEK_TO).map(flat);
  const under = edge(0, TIP);
  for (const side of [1, -1]) {
    const sided = (pts: readonly P2[]) => (side > 0 ? [...pts] : mirror(pts));
    const cheek = sided([...inner, ...turn(port)]);
    solid.laid(along, cheek, FORWARD, mul(HULL, 1.03), MAT.hull);
    for (let i = 0; i < inner.length; i++) {
      const col = PANELS[i];
      solid.wall(along, cheek, 0, FORWARD, col ?? mul(HULL, 0.92), MAT.hull, false, (k) => k === i);
    }
    const z = (y: number) => noseEnd(s, y, 'cheek');
    const [foot, at]: [V3, V3] = [[side * CHEEK_FOOT, 0, z(0)], [side * CHEEK_TIP, TIP, z(TIP)]];
    const back = surf.at(side * CHEEK_TIP, tip, -SUNK);
    const n = unit(cross(sub(at, foot), sub(back, foot)));
    solid.flat([foot, back, at], n[0] * side < 0 ? n : mul(n, -1), mul(HULL, 0.92), MAT.hull);
    solid.flat([foot, ...under.map(([x, y]): V3 => [side * x, y, z(y)]), at], unit([0, z(0) - z(TIP), TIP]), mul(HULL, 0.9), MAT.hull);
    solid.groove(surf, sided(EDGE_LINE), 0.016, -SUNK, light);
  }
}

/**
 * The rear: in the ramp's plane the rim round it, the ramp's face set in it, the door and the plates on it, the hinge's slot, the slots and
 * lines; under it the sides' and the tray's own ends, in its plane too; past it the tail. `ring`: the hull's section all round; `flank`: its
 * port side, from its foot up. The rim's edge is the sides' own (`sideEdge`): their channels run out at it, open.
 */
function rear(solid: Mesh, s: Shape, ring: readonly { p: P2 }[], flank: readonly { p: P2; n: P2; s: number }[]) {
  const e = ends(s);
  const up = unit([0, s.tall, -s.rearRun]);
  const surf: Surface = {
    at: (x, v, h) => [x + e.rearOut[0] * h, up[1] * v + e.rearOut[1] * h, e.rearAt(0) + up[2] * v + e.rearOut[2] * h],
    out: () => e.rearOut,
    bends: [],
  };
  const HULL = COLOURS[MAT.hull]!;
  // The tail: the roof's and the side plates' own ends, between what they lie at and their inside; that inside, straight back along the hull from
  // the ramp's plane, dark as the brow's.
  const screens: Screen[] = [];
  const lean = unit([0, -WING.lean, -1]);
  for (const [zone, lo, hi] of [['roof', ROOF_FROM, Infinity], ['wing', WING.from, WING.to]] as const) {
    const run = flank.filter((c) => c.s > lo - 1e-3 && c.s < hi + 1e-3);
    const end = (y: number) => tailEnd(s, y, zone);
    for (const side of [1, -1]) {
      const place = (c: (typeof run)[number], h: number): P2 => [side * (c.p[0] + c.n[0] * h), c.p[1] + c.n[1] * h];
      for (let k = 0; k + 1 < run.length; k++) {
        const [a, b] = [run[k]!, run[k + 1]!];
        const level = levelAt([end((a.p[1] + b.p[1]) / 2) + 0.01 - e.rear, (a.s + b.s) / 2]);
        const far = (c: (typeof run)[number], h: number): V3 => [...place(c, h), end(place(c, h)[1])];
        solid.flat([far(a, level), far(b, level), far(b, -shellDeep(b.s)), far(a, -shellDeep(a.s))], zone === 'roof' ? [0, 0, -1] : lean, mul(HULL, 1.03), MAT.hull);
        const inside = (c: (typeof run)[number], t: 0 | 1): Corner => {
          const [x, y] = place(c, -shellDeep(c.s));
          return { p: [x, y, t ? end(y) : e.rearAt(y)], n: [-side * c.n[0], -c.n[1], 0], l: [0, t] };
        };
        solid.poly([inside(a, 0), inside(b, 0), inside(b, 1), inside(a, 1)], mul(HULL, 0.55), MAT.hull, { size: [1, 1], edges: WALL });
      }
      screens.push({ line: run.filter((_, k) => k % 3 === 0 || k === run.length - 1).map((c) => place(c, -shellDeep(c.s))), end });
    }
  }
  const light = daylight(e.rearOut, (x, v) => [x, up[1] * v], e.rearAt, screens);
  const flat = ([x, y]: P2): P2 => [x, y / up[1]];
  const inner = inset(ring.map((c) => flat(c.p)), REAR_RIM);
  // (From the tray's foot up its port side to the middle of the roof, and down the other.)
  const port = [[TRAY.half, -TRAY.deep] as P2, [TRAY.top, -SKIRT] as P2, flank[0]!.p, ...sideEdge(s, flank, 'rear', -SKIRT, s.tall)].map(flat);
  solid.shaded(surf, withHole([...port, ...port.map(([x, v]): P2 => [-x, v]).reverse().filter(([x]) => x < -1e-9)], inner), 0, HULL, MAT.hull, light, 0.16);
  solid.wall(surf, inner, -REAR_SUNK, 0, mul(HULL, 0.8), MAT.hull, true);
  solid.groove(surf, [...inner, inner[0]!], 0.03, -REAR_SUNK, light);
  // The rear, set back; the door on it, the tower on the door, its middle on the tower.
  solid.shaded(surf, inner, -REAR_SUNK, mul(HULL, 0.97), MAT.hull, light, 0.16);
  solid.slab(surf, DOOR, -REAR_SUNK, -REAR_SUNK + REAR_UP.door, mul(HULL, 1.02), MAT.hull, light);
  solid.groove(surf, [...DOOR, DOOR[0]!], 0.025, -REAR_SUNK, light);
  solid.slab(surf, TOWER, -REAR_SUNK + REAR_UP.door, -REAR_SUNK + REAR_UP.tower, mul(HULL, 1.05), MAT.hull, light);
  solid.slab(surf, TOWER_MIDDLE, -REAR_SUNK + REAR_UP.tower, -REAR_SUNK + REAR_UP.middle, mul(HULL, 1.08), MAT.hull, light);
  // (A dark line round the foot of each, as round the face's plates.)
  solid.groove(surf, [...TOWER, TOWER[0]!], 0.02, -REAR_SUNK + REAR_UP.door, light);
  solid.groove(surf, [...TOWER_MIDDLE, TOWER_MIDDLE[0]!], 0.02, -REAR_SUNK + REAR_UP.tower, light);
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

/**
 * Under its floor: the nose's underside, from the face's and the cheeks' feet back to where the sides' lower part slopes down from it
 * (`flank`: the side's corners, from its foot up); the tray between the sides' feet, down to its flat bottom; the relief in that.
 */
function belly(solid: Mesh, s: Shape, flank: readonly { p: P2 }[]) {
  const e = ends(s);
  const HULL = COLOURS[MAT.hull]!;
  const UNDER = COLOURS[MAT.belly]!;
  const meet = e.rearAt(0) + MEET;
  const [zf, zs] = [noseEnd(s, 0, 'face'), skirtEnd(s, 0)];
  const DOWN: V3 = [0, -1, 0];
  const level = (y: number): Surface => ({ at: (x, z, h) => [x, y - h, z], out: () => DOWN, bends: [] });
  solid.laid(level(0), [[-s.keel, zs], [s.keel, zs], [s.keel, zf], [-s.keel, zf]], 0, mul(HULL, 0.9), MAT.hull);
  // The sides' lower part ends in one slope across, back to its foot; its underside, flat, in to the tray.
  const low = flank.filter((c) => c.p[1] <= 0).map((c) => c.p);
  const across = [...low, ...low.map(([x, y]): P2 => [-x, y]).reverse()].map(([x, y]): V3 => [x, y, skirtEnd(s, y)]);
  solid.flat(across, unit([0, CHIN.foot - CHIN.top, SKIRT]), mul(HULL, 0.95), MAT.hull);
  const D = TRAY.deep;
  const tray = (y: number) => meet + TRAY.fore + TRAY.slope * (y + D);
  const [x0, y0] = low[0]!;
  const [za, zb] = [e.rearAt(y0), skirtEnd(s, y0)];
  for (const side of [1, -1])
    solid.flat([[side * x0, y0, za], [side * x0, y0, zb], [side * TRAY.top, y0, tray(y0)], [side * TRAY.top, y0, za]], DOWN, mul(HULL, 0.8), MAT.hull);
  solid.flat([[-x0, y0, zb], [x0, y0, zb], [TRAY.top, y0, tray(y0)], [-TRAY.top, y0, tray(y0)]], DOWN, mul(HULL, 0.8), MAT.hull);
  // The tray: its sides, its fore end (its rear is the rear's), its flat bottom.
  for (const side of [1, -1]) {
    const n = unit([side * (y0 + D), TRAY.half - TRAY.top, 0]);
    solid.flat([[side * TRAY.top, y0, za], [side * TRAY.top, y0, tray(y0)], [side * TRAY.half, -D, tray(-D)], [side * TRAY.half, -D, e.rearAt(-D)]], n, HULL, MAT.hull);
  }
  solid.flat([[-TRAY.top, y0, tray(y0)], [TRAY.top, y0, tray(y0)], [TRAY.half, -D, tray(-D)], [-TRAY.half, -D, tray(-D)]], unit([0, -TRAY.slope, 1]), HULL, MAT.hull);
  const floor = level(-D);
  const [zr, zt] = [e.rearAt(-D), tray(-D)];
  const outline: P2[] = [[-TRAY.half, zr], [TRAY.half, zr], [TRAY.half, zt], [-TRAY.half, zt]];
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
    solid.laid(floor, withHoles(poly, holes), 0, mul(UNDER, 1.4), MAT.belly);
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
      const y = BELLY.deep - AFT_RODS.r - D;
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

/**
 * Its sides' and roof's plates on their sunk base, both sides the same, cut to the hull's ends and its foot; its pods' housings past its rear.
 * `flank`: the side's corners from its foot up to the middle of the roof.
 */
function sides(solid: Mesh, s: Shape, flank: readonly { p: P2; n: P2; s: number }[]) {
  const e = ends(s);
  const strips = hullStrips(s, flank);
  const round = (r: number) => {
    let k = 1;
    while (k < flank.length - 1 && flank[k]!.s < r) k++;
    const [a, b] = [flank[k - 1]!, flank[k]!];
    const t = Math.max(0, Math.min(1, (r - a.s) / (b.s - a.s || 1)));
    const n = unit([a.n[0] + (b.n[0] - a.n[0]) * t, a.n[1] + (b.n[1] - a.n[1]) * t, 0]);
    return { x: a.p[0] + (b.p[0] - a.p[0]) * t, y: a.p[1] + (b.p[1] - a.p[1]) * t, n };
  };
  // (How far round the section is the hull's side so high up.)
  const rAt = (y: number) => {
    let k = 1;
    while (k < flank.length - 1 && flank[k]!.p[1] < y) k++;
    const [a, b] = [flank[k - 1]!, flank[k]!];
    return a.s + ((y - a.p[1]) / (b.p[1] - a.p[1] || 1)) * (b.s - a.s);
  };
  const HULL = COLOURS[MAT.hull]!;
  const foot = flank[0]!.s;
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
      bends: flank.map((c) => c.s),
    };
    for (const pl of SIDE_PLATES) {
      const poly = pl.poly.map(([u, r]): P2 => [u, Math.max(r, foot)]);
      solid.plate(surf, strips, poly, -SIDE_DEEP, pl.level, mul(HULL, pl.level > 0 ? 1.04 : 1), pl.holes);
    }
    for (const { level, wide, line } of SIDE_LINES) solid.groove(surf, line, wide, level);
    // The pod's housing past the rear: from its end to the rear's cut (where that is at each depth), the outside of its shell, its inside, its
    // edges (none along the cut, where it runs into the hull).
    const [top, bottom] = [POD_END[0]![1], POD_END[POD_END.length - 1]![1]];
    const CUT = 8;
    const shell = (h: number): P2[] => [
      ...Array.from({ length: CUT + 1 }, (_, k): P2 => {
        const r = rAt(top + ((bottom - top) * k) / CUT);
        const q = round(r);
        return [e.rearAt(q.y + q.n[1] * h) - e.rear, r];
      }),
      ...[...POD_END].reverse().map(([u, y]): P2 => [u, rAt(y)]),
    ];
    const [skin, lining] = [shell(0), shell(-POD_SHELL)];
    solid.laid(surf, skin, 0, HULL, MAT.hull);
    solid.laid(surf, lining, -POD_SHELL, mul(HULL, 0.75), MAT.hull, true);
    const last = skin.length - 1;
    solid.wall(surf, skin, -POD_SHELL, 0, mul(HULL, 0.86), MAT.hull, false, (i) => i > CUT && i < last);
    for (const [i, j] of [[CUT, CUT + 1], [last, 0]] as const) solid.rise(surf, [lining[i]!, lining[j]!], [skin[i]!, skin[j]!], -POD_SHELL, 0, area2(skin) > 0, mul(HULL, 0.86), MAT.hull);
  }
}

/**
 * How thick its skin is round the cabin, m; how far behind the nose's plane the inside of its face is, and lower down, behind the pocket and
 * its slot (from so far up the plane); how high the cabin's floor is.
 */
const WALL_IN = 0.15;
const FACE_IN = 0.2;
const LOW_IN = { to: 1.705, deep: 0.3 };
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
  const fore = (y: number) => Math.min(e.front + (-FACE_IN - (y - s.lip) * e.faceOut[1]) / e.faceOut[2], e.chinAt(y) - WALL_IN);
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
  const inner = (deep: number) => pts.filter(([, y]) => y >= s.lip).map(([x, y]): P2 => [x, (y - s.lip + deep * e.faceOut[1]) / up[1]]);
  const high = keepSide(inner(FACE_IN), ([, v]) => v - LOW_IN.to);
  const low = keepSide(inner(LOW_IN.deep), ([, v]) => LOW_IN.to - v);
  solid.laid(surf, withHole(high, GLASS), -FACE_IN, mul(IN, 0.9), MAT.cabin, true);
  solid.laid(surf, low, -LOW_IN.deep, mul(IN, 0.9), MAT.cabin, true);
  const wide = Math.max(...low.map(([x]) => x));
  solid.flat([surf.at(-wide, LOW_IN.to, -LOW_IN.deep), surf.at(wide, LOW_IN.to, -LOW_IN.deep), surf.at(wide, LOW_IN.to, -FACE_IN), surf.at(-wide, LOW_IN.to, -FACE_IN)], up, mul(IN, 0.9), MAT.cabin);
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
export const LAMPS: readonly V3[] = [[0, SHAPE.tall - 0.45, 0.7], [0, SHAPE.tall - 0.45, -1.5]];
/** The windshield for glShip.ts's tiles round it: the face's foot (the lip's middle), the way up the face, the glass's outline on it. */
export const WINDSHIELD = { origin: [0, SHAPE.lip, SHAPE.long / 2] as V3, up: unit([0, SHAPE.tall - SHAPE.lip, -SHAPE.noseRun]), outline: GLASS as P2[] } as const;
