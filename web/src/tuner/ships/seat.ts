// A seat of the puddle jumper's cockpit (cockpit.ts), drawn from close up in the show's first film of the set's inside, through the camera that took it: a
// back like a shield, pale, cupped, a dark field down its middle that narrows to a strip, a cushion over each shoulder and one at each hip, plain (the owner's
// request, 2026-12-13: "Simplify the seats, the cushion's details are too much"); at its head a dark roll with a notch in it, between black brackets;
// behind it all a black shell; its cushion the same way, its arms on posts. The set's are small (their heads come up to one's shoulders): ours are as much
// bigger as `GROWN` (the owner, 2026-12-14: "The 4 cockpit seats are a little bit too small for a human"), across, along and up from the cushion, the
// cushion as high. Pure.
import { detail } from './detail.ts';
import { MAT, add, mul, sub, unit, type Corner, type Mesh } from './mesh.ts';
import { area2, inset, triangles, type P2, type Surface, type V3 } from './relief.ts';

const PALE: V3 = [0.46, 0.455, 0.435];
const HIDE: V3 = [0.205, 0.192, 0.19];
const BLACK: V3 = [0.06, 0.06, 0.065];
/** Its back's cushions, the port one of each pair, across it and up it from its seat (m): at its hip, under the shield; over its shoulder, in the shield. */
export const HIP: readonly P2[] = [[0.03, 0.012], [0.17, 0.014], [0.188, 0.045], [0.2, 0.09], [0.198, 0.14], [0.183, 0.18], [0.155, 0.205], [0.132, 0.19], [0.098, 0.163], [0.06, 0.148], [0.03, 0.142]];
export const SHOULDER: readonly P2[] = [
  [0.03, 0.178], [0.067, 0.183], [0.105, 0.205], [0.14, 0.235], [0.163, 0.27], [0.174, 0.31], [0.175, 0.35], [0.168, 0.385], [0.145, 0.404], [0.108, 0.407],
  [0.097, 0.375], [0.096, 0.348], [0.072, 0.316], [0.064, 0.272], [0.041, 0.242], [0.024, 0.222],
];
/** How high its cushion is over the floor, its head's top, m; half as wide as it is at its hips: the set's, before `GROWN`. */
export const SEAT = { high: 0.5, top: 0.97, half: 0.215 };
/** How much bigger than the set's it is: across and along from its back's foot, and up from its cushion (what is under that is as high as it was). */
export const GROWN = 1.15;

/** An outline, its corners cut: rounder. */
const rounded = (shape: readonly P2[]): P2[] =>
  shape.flatMap((a, i) => {
    const b = shape[(i + 1) % shape.length]!;
    return [0.24, 0.76].map((t): P2 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
  });
/**
 * A cushion standing on a surface: an outline, from `lo` to `hi` off it, its upper edge round by so much, its underside shut (unless it lies all within
 * what it stands on: `shut` false); its corners cut, if it is soft. (What stands on another reaches deep into it: an underside just under what the sun
 * lights would speckle it with shadow.)
 */
function pad(mesh: Mesh, surf: Surface, shape: readonly P2[], lo: number, hi: number, round: number, col: V3, soft = true, shut = true) {
  // (Further away, as from the coarser levels of detail, its corners are not cut and its round edge is in one step.)
  const outline = soft && detail() === 0 ? rounded(shape) : shape;
  const n = outline.length;
  const turn = area2(outline) > 0 ? 1 : -1;
  const way = (i: number): P2 => {
    const [a, b] = [outline[(i + n) % n]!, outline[(i + 1) % n]!];
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return [(turn * (b[1] - a[1])) / l, (-turn * (b[0] - a[0])) / l];
  };
  // (Each corner's way out sideways, as both its edges give it; then rings up it, the last its top's edge.)
  const side = outline.map((p, i): V3 => {
    const [u, w] = [way(i - 1), way(i)];
    const o: P2 = [u[0] + w[0], u[1] + w[1]];
    return unit(sub(surf.at(p[0] + o[0] * 1e-3, p[1] + o[1] * 1e-3, 0), surf.at(p[0] - o[0] * 1e-3, p[1] - o[1] * 1e-3, 0)));
  });
  const up = outline.map((p) => surf.out(p[0], p[1]));
  const steps: readonly (readonly [number, number, number])[] = detail() === 0 ? [[0, lo, 0], [0, hi - round, 0.15], [0.3, hi - 0.3 * round, 0.7], [1, hi, 1]] : [[0, lo, 0], [0, hi - round, 0.15], [1, hi, 1]];
  const rings = steps.map(([by, h, tilt]) => {
    const line = by ? inset(outline, round * by) : outline;
    return line.map((p, i): Corner => ({ p: surf.at(p[0], p[1], h), n: unit(add(mul(side[i]!, 1 - tilt), mul(up[i]!, tilt))) }));
  });
  for (let r = 0; r + 1 < rings.length; r++)
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n;
      const quad = [rings[r]![i]!, rings[r]![j]!, rings[r + 1]![j]!, rings[r + 1]![i]!];
      mesh.poly(quad, r === 0 ? mul(col, 0.8) : col, MAT.seat, { facing: quad.reduce<V3>((m, c) => add(m, c.n), [0, 0, 0]) });
    }
  const top = inset(outline, round);
  if (shut) mesh.laid(surf, outline, lo, mul(col, 0.6), MAT.seat, true);
  for (const t of triangles(top)) mesh.poly(t.map((i) => ({ p: surf.at(top[i]![0], top[i]![1], hi), n: up[i]! })), col, MAT.seat, { facing: up[0]! });
}

/** One, its back's foot at `x`, `z` on a floor so high, facing fore. */
export function seat(mesh: Mesh, floor: number, x: number, z: number) {
  const lean = 0.2;
  const [c, s] = [Math.cos(lean), Math.sin(lean)];
  const foot = floor + SEAT.high;
  // (All of it as drawn for the set's size, then made `GROWN` times as big: across and along from its back's foot, up from its cushion.)
  const big = ([px, py, pz]: V3): V3 => [x + (px - x) * GROWN, py > foot ? foot + (py - foot) * GROWN : py, z + (pz - z) * GROWN];
  const grown = (f: Surface): Surface => ({ ...f, at: (a, b, h) => big(f.at(a, b, h)) });
  // (Its back's plane, up it from the cushion; the same cupped: its sides come fore; its shell behind.)
  const plane: Surface = { at: (a, b, h) => [x + a, foot + b * c + h * s, z + h * c - b * s], out: () => [0, s, c], bends: [] };
  const flat = grown(plane);
  const past = (a: number) => Math.max(0, Math.abs(a) - 0.07);
  const back = grown({
    at: (a, b, h) => plane.at(a, b, h + 2 * past(a) ** 2),
    out: (a) => unit([-Math.sign(a) * 4 * past(a), s, c]), bends: [],
  });
  const behind = grown({ at: (a, b, h) => plane.at(a, b, -0.045 - h), out: () => [0, -s, -c], bends: [] });
  const cushion = grown({ at: (a, b, h) => [x + a, foot - 0.07 + b * 0.08 + h, z + b], out: () => unit([0, 1, -0.08]), bends: [] });
  const both = (poly: readonly P2[]): P2[][] => [poly.map(([a, b]): P2 => [a, b]), poly.map(([a, b]): P2 => [-a, b])];
  const whole = (half: readonly P2[]): P2[] => [...half, ...[...half].reverse().map(([a, b]): P2 => [-a, b])];
  const block = (lo: V3, hi: V3, col: V3) => mesh.box(big(lo), big(hi), col, MAT.seat);
  const twice = (poly: readonly P2[], hi: number, round: number, col: V3, surf = back, lo = -0.035, shut = true) => both(poly).forEach((p) => pad(mesh, surf, p, lo, hi, round, col, true, shut));

  // Its shell behind, what it stands on.
  const shield: P2[] = whole([[0.02, 0.158], [0.06, 0.166], [0.1, 0.183], [0.137, 0.211], [0.167, 0.25], [0.184, 0.295], [0.188, 0.342], [0.18, 0.388], [0.15, 0.414], [0.06, 0.42]]);
  const hips: P2[] = whole([[0.06, 0.168], [0.1, 0.195], [0.138, 0.22], [0.165, 0.219], [0.195, 0.187], [0.211, 0.142], [0.213, 0.09], [0.2, 0.04], [0.18, 0], [0.05, -0.02]]);
  pad(mesh, behind, inset(shield, -0.006), 0, 0.045, 0.035, mul(BLACK, 1.5));
  pad(mesh, behind, inset(hips, -0.004), -0.005, 0.04, 0.03, mul(BLACK, 1.5));
  block([x - 0.15, foot - 0.13, z - 0.02], [x + 0.15, foot - 0.07, z + 0.37], mul(BLACK, 1.5));
  block([x - 0.07, floor + 0.03, z + 0.1], [x + 0.07, foot - 0.13, z + 0.26], mul(BLACK, 1.5));
  block([x - 0.17, floor, z + 0.02], [x + 0.17, floor + 0.03, z + 0.36], mul(BLACK, 1.8));
  // The hips, the shield over them, the dark field down both; a cushion at each hip, under the shield, and one over each shoulder, along the dark field.
  // (These four on them, all within them: their undersides never seen.)
  pad(mesh, back, hips, -0.05, 0.004, 0.012, PALE);
  pad(mesh, back, whole([[0.016, -0.02], [0.016, 0.17]]), -0.035, 0.0075, 0.003, HIDE, false, false);
  twice(HIP, 0.042, 0.016, PALE, back, -0.035, false);
  pad(mesh, back, shield, -0.05, 0.016, 0.014, PALE);
  pad(mesh, back, whole([[0.014, 0.15], [0.0155, 0.221], [0.0515, 0.266], [0.061, 0.315], [0.088, 0.35], [0.086, 0.372]]), -0.03, 0.0205, 0.004, HIDE, false, false);
  twice(SHOULDER, 0.05, 0.02, PALE, back, -0.035, false);
  // Its head: a roll, its ears up, the notch between them; the brackets that hold it.
  pad(mesh, flat, whole([[0.095, 0.362], [0.103, 0.39], [0.103, 0.45], [0.088, 0.474], [0.06, 0.475], [0.05, 0.458], [0.036, 0.441]]), -0.03, 0.075, 0.032, HIDE);
  for (const p of both([[0.095, 0.398], [0.148, 0.404], [0.148, 0.437], [0.095, 0.437]])) pad(mesh, flat, p, -0.035, 0.03, 0.006, BLACK, false);
  for (const p of both([[0.066, 0.452], [0.116, 0.448], [0.116, 0.484], [0.08, 0.494]])) pad(mesh, flat, p, -0.05, -0.002, 0.006, BLACK, false);
  // Its cushion the same way, its arms on their posts.
  pad(mesh, cushion, [[-0.04, 0.005], [0.04, 0.005], [0.075, 0.3], [0.07, 0.4], [-0.07, 0.4], [-0.075, 0.3]], -0.03, 0.05, 0.015, HIDE);
  twice([[0.048, 0.006], [0.15, 0.02], [0.182, 0.1], [0.185, 0.27], [0.165, 0.38], [0.12, 0.42], [0.078, 0.41], [0.083, 0.3]], 0.066, 0.03, PALE, cushion, -0.03);
  const arm = grown({ at: (a, b, h) => [x + a, foot + 0.155 + h, z + b], out: () => [0, 1, 0], bends: [] });
  twice([[0.212, 0.0], [0.252, 0.0], [0.277, 0.08], [0.272, 0.2], [0.247, 0.25], [0.217, 0.235], [0.205, 0.12]], 0.026, 0.01, BLACK, arm, 0);
  twice([[0.205, 0.17], [0.235, 0.16], [0.245, 0.2], [0.23, 0.245], [0.205, 0.235]], 0.004, 0.008, mul(BLACK, 1.3), arm, -0.028);
  for (const side of [1, -1]) block([x + side * 0.225, foot - 0.1, z + 0.07], [x + side * 0.25, foot + 0.16, z + 0.13], BLACK);
  for (const side of [1, -1]) block([x + side * 0.14, foot - 0.12, z + 0.07], [x + side * 0.25, foot - 0.09, z + 0.13], BLACK);
}
