// The puddle jumper's shape (jumper.ts): its size, its section, where its ends are; what its hull, its ramp and its cabin are all built on. In
// metres: its port side +x, up y from its hull's floor, its nose +z, its middle at z = 0. Pure.
import { unit } from './mesh.ts';
import type { P2 } from './relief.ts';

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
export const SKIRT = 0.13;
export const MEET = 2.839;
export const CHIN = { top: 4.04, foot: 3.85 };
export const TRAY = { deep: 0.37, half: 1.165, top: 1.32, fore: 3.504, slope: 1.08 };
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

/** How high its side is so far round from its floor's middle (m). */
export function heightAt(s: Shape, r: number): number {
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
