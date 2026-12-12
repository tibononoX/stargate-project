// The puddle jumper's cockpit (cabin.ts): after the show's film of the set's inside, seen from the windshield and from either side of its seats. From its
// fore end aft: a sill under the window, a lit panel before each of two seats, between them the console, its top sloping down aft to the dialling board; by the
// walls behind them two more seats, each at a desk; a bulkhead, a raised panel either side of its doorway. Down each wall posts whose feet jog twice, between
// them a long lamp, a dark recess, a raised band with a zigzag foot; by the window plaques of a honeycomb. Heights over its floor, m. Pure.
import { COLOURS, MAT, Mesh, add, cross, mul, sub, unit, type Corner, type Light } from './mesh.ts';
import { area2, inset, triangles, type P2, type Surface, type V3 } from './relief.ts';

/**
 * The room it is in: how high its floor is; where its bulkhead stands; how far fore the face's inside is so high up; how far out from its middle its wall is
 * so high up, and where that bends (heights in the hull).
 */
export type Room = { floor: number; bulkhead: number; fore: (y: number) => number; across: (y: number) => number; bends: readonly number[] };

const PALE: V3 = [0.46, 0.455, 0.435];
const HIDE: V3 = [0.27, 0.25, 0.235];
const BLACK: V3 = [0.06, 0.06, 0.065];
const STEEL: V3 = [0.3, 0.315, 0.32];
const CREAM: V3 = [0.95, 0.92, 0.78];
const AMBER: V3 = [0.52, 0.25, 0.12];
const CRYSTAL: V3 = [0.8, 0.9, 0.98];
const WARM: V3 = [1, 0.84, 0.58];

/** Where its things are along it (z), m. */
const SILL = { from: 2.92, to: 2.68, high: 0.74 };
const PANEL = { to: 2.36, high: 0.63 };
const CONSOLE = { half: 0.27, fore: 2.6, high: 1.04, aft: 2.06, low: 0.66, end: 1.53, foot: 0.6 };
export const SEATS: readonly { x: number; z: number }[] = [-1, 1].flatMap((side) => [{ x: side * 0.72, z: 1.5 }, { x: side * 0.8, z: 0.55 }]);
const DESK = { from: 0.34, to: 1.12, x: 1.14, high: 0.66 };
const POSTS = [1.95, 1.2, 0.46];
const POST = { wide: 0.09, proud: 0.035 };
const LAMP = { high: 1.43, long: 0.46, r: 0.055 };

/** A cushion standing on a surface: an outline, from `lo` to `hi` off it, its upper edge round by so much, its underside shut. */
function pad(mesh: Mesh, surf: Surface, outline: readonly P2[], lo: number, hi: number, round: number, col: V3) {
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
  const rings = ([[0, lo, 0], [0, hi - round, 0.15], [0.3, hi - 0.3 * round, 0.7], [1, hi, 1]] as const).map(([by, h, tilt]) => {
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
  mesh.laid(surf, outline, lo, mul(col, 0.6), MAT.seat, true);
  for (const t of triangles(top)) mesh.poly(t.map((i) => ({ p: surf.at(top[i]![0], top[i]![1], hi), n: up[i]! })), col, MAT.seat, { facing: up[0]! });
}

/** One seat, its back's foot at `x`, `z`: a shell, the pads of its back and its cushion, a roll at its head between black brackets, two arms on posts. */
function seat(mesh: Mesh, floor: number, x: number, z: number) {
  const lean = 0.2;
  const [c, s] = [Math.cos(lean), Math.sin(lean)];
  const back: Surface = { at: (a, b, h) => [x + a, floor + 0.44 + b * c + h * s, z - b * s + h * c], out: () => [0, s, c], bends: [] };
  const cushion: Surface = { at: (a, b, h) => [x + a, floor + 0.36 + b * 0.08 + h, z + b], out: () => unit([0, 1, -0.08]), bends: [] };
  const both = (poly: readonly P2[]): P2[][] => [poly.map(([a, b]): P2 => [a, b]), poly.map(([a, b]): P2 => [-a, b])];
  const block = (lo: V3, hi: V3, col: V3) => {
    const level: Surface = { at: (a, b, h) => [a, h, b], out: () => [0, 1, 0], bends: [] };
    const foot: P2[] = [[lo[0], lo[2]], [hi[0], lo[2]], [hi[0], hi[2]], [lo[0], hi[2]]];
    mesh.slab(level, foot, lo[1], hi[1], col, MAT.seat);
    mesh.laid(level, foot, lo[1], mul(col, 0.6), MAT.seat, true);
  };
  // Its shell behind, its foot.
  const shell: P2[] = [[-0.2, -0.06], [0.2, -0.06], [0.24, 0.2], [0.21, 0.34], [0.28, 0.46], [0.28, 0.64], [0.2, 0.74], [-0.2, 0.74], [-0.28, 0.64], [-0.28, 0.46], [-0.21, 0.34], [-0.24, 0.2]];
  mesh.slab(back, shell, -0.035, 0.01, mul(BLACK, 1.6), MAT.seat);
  mesh.laid(back, shell, -0.035, mul(BLACK, 1.8), MAT.seat, true);
  block([x - 0.2, floor + 0.3, z - 0.02], [x + 0.2, floor + 0.37, z + 0.44], mul(BLACK, 1.5));
  block([x - 0.1, floor, z + 0.08], [x + 0.1, floor + 0.3, z + 0.32], mul(BLACK, 1.5));
  // Its back: down the middle a strip, wider over the shoulders; either side of it bolsters in pairs and a wing.
  pad(mesh, back, [[-0.06, 0], [0.06, 0], [0.07, 0.36], [0.13, 0.48], [0.14, 0.66], [-0.14, 0.66], [-0.13, 0.48], [-0.07, 0.36]], 0, 0.055, 0.02, HIDE);
  for (const p of both([[0.075, 0], [0.18, -0.02], [0.23, 0.06], [0.235, 0.19], [0.16, 0.24], [0.085, 0.2]])) pad(mesh, back, p, 0, 0.1, 0.04, PALE);
  for (const p of both([[0.09, 0.22], [0.17, 0.255], [0.23, 0.22], [0.215, 0.32], [0.14, 0.35], [0.09, 0.33]])) pad(mesh, back, p, 0, 0.085, 0.03, PALE);
  for (const p of both([[0.09, 0.365], [0.2, 0.36], [0.28, 0.46], [0.285, 0.63], [0.22, 0.71], [0.155, 0.67], [0.15, 0.5]])) pad(mesh, back, p, 0, 0.095, 0.04, PALE);
  pad(mesh, back, [[-0.14, 0.7], [0.14, 0.7], [0.17, 0.78], [0.16, 0.87], [0.1, 0.88], [0.07, 0.84], [-0.07, 0.84], [-0.1, 0.88], [-0.16, 0.87], [-0.17, 0.78]], -0.02, 0.1, 0.045, HIDE);
  for (const p of both([[0.15, 0.72], [0.215, 0.74], [0.215, 0.84], [0.15, 0.86]])) pad(mesh, back, p, -0.035, 0.05, 0.015, BLACK);
  // Its cushion the same way.
  pad(mesh, cushion, [[-0.065, 0.02], [0.065, 0.02], [0.08, 0.46], [-0.08, 0.46]], 0, 0.06, 0.02, HIDE);
  for (const p of both([[0.08, 0.02], [0.22, 0.04], [0.245, 0.2], [0.235, 0.4], [0.18, 0.49], [0.095, 0.48]])) pad(mesh, cushion, p, 0, 0.085, 0.035, PALE);
  // Its arms.
  const arm: Surface = { at: (a, b, h) => [x + a, floor + 0.62 + h, z + b], out: () => [0, 1, 0], bends: [] };
  for (const p of both([[0.27, 0.02], [0.34, 0.02], [0.365, 0.12], [0.36, 0.28], [0.32, 0.34], [0.28, 0.31], [0.265, 0.16]])) pad(mesh, arm, p, 0, 0.04, 0.015, BLACK);
  for (const side of [1, -1]) block([x + side * 0.31 - 0.02, floor + 0.3, z + 0.08], [x + side * 0.31 + 0.02, floor + 0.625, z + 0.16], BLACK);
}

/** One side's wall as a surface: along the cabin (z), up from its floor (m), into the cabin. */
export function wallOf(side: 1 | -1, { floor, across, bends }: Pick<Room, 'floor' | 'across' | 'bends'>): Surface {
  return {
    at: (z, h, o) => [side * (across(floor + h) - o), floor + h, z],
    out: (_z, h) => unit([-side, (across(floor + h + 0.01) - across(floor + h - 0.01)) / 0.02, 0]),
    bends: bends.map((y) => y - floor),
  };
}
/** A post on that: from so high up down to the floor, its foot jogging aft twice (or straight down). */
export function post(mesh: Mesh, wall: Surface, z: number, top: number, jogs: boolean) {
  const [a, b, j] = [z - POST.wide / 2, z + POST.wide / 2, 0.11];
  const line: P2[] = jogs
    ? [[a, top], [a, 1.12], [a - j, 1.12 - j], [a - j, 0.72], [a - 2 * j, 0.72 - j], [a - 2 * j, 0.02], [b - 2 * j, 0.02], [b - 2 * j, 0.68 - j], [b - j, 0.68], [b - j, 1.08 - j], [b, 1.08], [b, top]]
    : [[a, 0.02], [b, 0.02], [b, top], [a, top]];
  mesh.slab(wall, line, 0.004, POST.proud, STEEL, MAT.cabin);
}

/** The cockpit, in the room there is for it. */
export function cockpit(mesh: Mesh, room: Room) {
  const { floor, fore, across } = room;
  const IN = COLOURS[MAT.cabin]!;
  const GAP: V3 = [0.035, 0.034, 0.03];
  const flat = (high: number): Surface => ({ at: (x, z, h) => [x, floor + high + h, z], out: () => [0, 1, 0], bends: [] });
  const bar = (surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number = MAT.cabin) => mesh.slab(surf, poly, lo, hi, col, mat);
  const rect = (a0: number, a1: number, b0: number, b1: number): P2[] => [[a0, b0], [a1, b0], [a1, b1], [a0, b1]];
  const six = (a: number, b: number, r: number, turn = 0): P2[] => Array.from({ length: 6 }, (_, k): P2 => [a + r * Math.cos((k * Math.PI) / 3 + turn), b + r * Math.sin((k * Math.PI) / 3 + turn)]);
  // --- Before the seats: the sill under the window, a lit panel sloping down from it either side of the console, round buttons and crystals on it, a hand grip
  // each; the boards under them.
  const wide = 1.36;
  bar(flat(0), rect(-wide, wide, SILL.to, SILL.from), 0, SILL.high, mul(IN, 0.9));
  for (const side of [1, -1]) {
    const tilt = (SILL.high - PANEL.high) / (SILL.to - PANEL.to);
    const top: Surface = { at: (x, z, h) => [side * x, floor + PANEL.high + (z - PANEL.to) * tilt + h, z], out: () => unit([0, 1, -tilt]), bends: [] };
    const [x0, x1] = [CONSOLE.half + 0.03, 1.16];
    bar(flat(0), rect(side * x0, side * x1, PANEL.to, SILL.to), PANEL.high - 0.14, PANEL.high - 0.002, mul(IN, 0.7));
    mesh.laid(top, rect(x0, x1, PANEL.to, SILL.to), 0.004, mul(CREAM, 0.95), MAT.lamp);
    mesh.wall(top, rect(x0, x1, PANEL.to, SILL.to), -0.1, 0.004, mul(IN, 0.7), MAT.cabin);
    bar(top, [[x0 + 0.08, PANEL.to + 0.03], [x1 - 0.2, PANEL.to + 0.03], [x1 - 0.28, PANEL.to + 0.17], [x0 + 0.16, PANEL.to + 0.17]], 0, 0.012, AMBER, MAT.lamp);
    for (let k = 0; k < 7; k++) bar(top, six(x0 + 0.08 + k * 0.11, PANEL.to + 0.235 + 0.03 * (k % 2), 0.026), 0, 0.03, k % 3 === 1 ? AMBER : CRYSTAL, MAT.lamp);
    bar(top, rect(x1 - 0.13, x1 - 0.05, PANEL.to + 0.06, PANEL.to + 0.24), 0, 0.03, mul(STEEL, 0.8));
    mesh.rod([side * (x1 - 0.09), floor + PANEL.high + 0.05, PANEL.to + 0.15], [side * (x1 - 0.09), floor + PANEL.high + 0.13, PANEL.to + 0.07], 0.018, STEEL, MAT.cabin);
  }
  // --- The console between them: its sides, its fore end, its top sloping down aft, pale, a dark stepped plate on it with a dial of crystal; the dialling
  // board: its keys in rows, each split in two, one blue at its end.
  const { half, high, low, end, foot } = CONSOLE;
  const profile: P2[] = [[CONSOLE.fore, 0], [CONSOLE.fore, high - 0.06], [CONSOLE.fore - 0.05, high], [CONSOLE.aft, low], [end, foot], [end, 0]];
  for (const side of [1, -1]) {
    const cheek: Surface = { at: (z, h, o) => [side * (half + o), floor + h, z], out: () => [side, 0, 0], bends: [] };
    mesh.laid(cheek, profile, 0, mul(STEEL, 0.85), MAT.cabin);
    mesh.slab(cheek, [[2.5, 0.2], [2.5, 0.8], [2.15, 0.56], [1.75, 0.5], [1.75, 0.2]], 0, 0.012, mul(STEEL, 0.95), MAT.cabin);
  }
  const over = (a: P2, b: P2): Surface => {
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const [dz, dh] = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
    return { at: (x, d, o) => [x, floor + a[1] + dh * d + Math.abs(dz) * o, a[0] + dz * d + dh * o], out: () => [0, Math.abs(dz), dh], bends: [] };
  };
  for (let k = 0; k + 1 < profile.length; k++) {
    const [a, b] = [profile[k]!, profile[k + 1]!];
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const n: V3 = unit([0, a[0] - b[0], b[1] - a[1]]);
    mesh.flat([[-half, floor + a[1], a[0]], [half, floor + a[1], a[0]], [half, floor + b[1], b[0]], [-half, floor + b[1], b[0]]], n, k === 2 ? mul(CREAM, 0.6) : mul(STEEL, k === 0 ? 0.75 : 0.6), k === 2 ? MAT.lamp : MAT.cabin);
    if (k === 2) {
      const top = over(a, b);
      bar(top, [[-0.2, 0.1], [0.2, 0.1], [0.2, l - 0.2], [0.13, l - 0.13], [0.13, l - 0.06], [-0.13, l - 0.06], [-0.13, l - 0.13], [-0.2, l - 0.2]], 0, 0.012, mul(BLACK, 1.5));
      bar(top, six(0, l * 0.45, 0.12), 0.012, 0.028, AMBER, MAT.lamp);
      bar(top, six(0, l * 0.45, 0.095, 0.5), 0.028, 0.05, CRYSTAL, MAT.lamp);
      bar(top, six(0, l * 0.45, 0.05), 0.05, 0.07, mul(STEEL, 0.6));
    }
    if (k === 3) {
      const top = over(a, b);
      bar(top, rect(-half + 0.02, half - 0.02, 0.02, l - 0.015), 0, 0.012, mul(BLACK, 1.2));
      const [rows, across_, deep] = [4, 3, (l - 0.05) / 4];
      for (let r = 0; r < rows; r++)
        for (let q = 0; q < across_; q++) {
          const w = (2 * half - 0.07) / across_;
          const [x0, d0] = [-half + 0.035 + w * q, 0.028 + deep * r];
          const last = r === rows - 1 && q === 1;
          const [x1, d1] = [x0 + w - 0.008, d0 + deep - 0.008];
          if (last) bar(top, rect(x0, x1, d0, d1), 0.012, 0.03, [0.25, 0.5, 0.95], MAT.lamp);
          else for (const t of [[[x0, d0], [x1 - 0.008, d0], [x0, d1 - 0.006]], [[x1, d0 + 0.006], [x1, d1], [x0 + 0.008, d1]]] as P2[][]) bar(top, t, 0.012, 0.028, AMBER, MAT.lamp);
        }
    }
  }
  for (const { x, z } of SEATS) seat(mesh, floor, x, z);

  // --- The walls.
  for (const side of [1, -1] as const) {
    const wall = wallOf(side, room);
    // Each bay lit by its lamp: the wall round that the brighter the nearer it is.
    const lampAt = (z: number) => z - POST.wide / 2 - 0.04 - LAMP.long / 2;
    const glow: Light = (z, h) => {
      let l = 0.75;
      for (const at of POSTS.slice(0, 2)) {
        const [dz, dh] = [Math.max(0, Math.abs(z - lampAt(at)) - LAMP.long / 2), h - LAMP.high];
        l += 1.5 / (1 + 22 * (dz * dz + dh * dh));
      }
      return l;
    };
    mesh.shaded(wall, rect(POSTS[2]!, POSTS[0]!, 0.02, 1.6), 0.004, mul(IN, 0.95), MAT.cabin, glow, 0.12);
    const raised = (poly: readonly P2[], proud: number, dim = 1) => {
      const [mz, mh] = [poly.reduce((m, p) => m + p[0], 0) / poly.length, poly.reduce((m, p) => m + p[1], 0) / poly.length];
      bar(wall, poly, 0.004, proud, mul(IN, dim * 0.95 * glow(mz, mh)));
    };
    const dark = (poly: readonly P2[]) => mesh.laid(wall, poly, 0.008, GAP, MAT.cabin);
    for (const [k, at] of POSTS.entries()) {
      const [a, b, top] = [at - POST.wide / 2, at + POST.wide / 2, 1.62];
      post(mesh, wall, at, top, k < 2);
      // (And on over the vault to its middle, as far as there is one.)
      const roof = Math.max(...room.bends);
      const line = room.bends.filter((y) => y >= floor + top - 0.03).map((y): P2 => [y === roof ? 0 : across(y), y]);
      const inner = line.map(([x, y], q): P2 => {
        const [p, r] = [line[Math.max(0, q - 1)]!, line[Math.min(line.length - 1, q + 1)]!];
        const l = Math.hypot(r[0] - p[0], r[1] - p[1]);
        return q === line.length - 1 ? [0, y - 0.03] : [x - (0.03 * (r[1] - p[1])) / l, y + (0.03 * (r[0] - p[0])) / l];
      });
      for (let q = 0; q + 1 < line.length; q++) {
        if (fore(line[q + 1]![1]) < b + 0.06) break;
        const on = ([x, y]: P2, z: number): V3 => [side * x, y, z];
        const [p, r, p1, r1] = [line[q]!, line[q + 1]!, inner[q]!, inner[q + 1]!];
        mesh.flat([on(p1, a), on(r1, a), on(r1, b), on(p1, b)], unit([-side * (r[1] - p[1]), r[0] - p[0], 0]), mul(STEEL, 0.9), MAT.cabin);
        for (const [z, way] of [[a, -1], [b, 1]] as const) mesh.flat([on(p, z), on(r, z), on(r1, z), on(p1, z)], [0, 0, way], mul(STEEL, 0.6), MAT.cabin);
      }
      if (k === 2) continue;
      // Its lamp, half round, the dark recess beside that, the raised band under them, its foot a zigzag, short slanted bars on it.
      const [z1, z0] = [a - 0.04, a - 0.04 - LAMP.long];
      // (A little off the wall, which leans in over it.)
      const c = wall.at(0, LAMP.high, 0.028);
      const round = Array.from({ length: 8 }, (_, q) => (q / 7) * Math.PI);
      for (let q = 0; q + 1 < round.length; q++) {
        const at = (t: number, z: number): Corner => ({ p: [c[0] - side * LAMP.r * Math.sin(t), c[1] + LAMP.r * Math.cos(t), z], n: [-side * Math.sin(t), Math.cos(t), 0] });
        mesh.poly([at(round[q]!, z0), at(round[q + 1]!, z0), at(round[q + 1]!, z1), at(round[q]!, z1)], mul(WARM, 0.75 + 0.25 * Math.sin((round[q]! + round[q + 1]!) / 2)), MAT.lamp);
      }
      for (const [z, way] of [[z0, -1], [z1, 1]] as const) mesh.flat(round.map((t): V3 => [c[0] - side * LAMP.r * Math.sin(t), c[1] + LAMP.r * Math.cos(t), z]), [0, 0, way], mul(STEEL, 0.7), MAT.cabin);
      const next = POSTS[k + 1]! + POST.wide / 2;
      dark(rect(next + 0.03, z0 - 0.015, LAMP.high - 0.05, LAMP.high + 0.1));
      raised([[next + 0.02, 1.33], [next + 0.02, 1.2], [next + 0.1, 1.2], [next + 0.2, 1.08], [next + 0.3, 1.21], [next + 0.4, 1.21], [next + 0.52, 1.07], [next + 0.62, 1.2], [a - 0.02, 1.2], [a - 0.02, 1.33]], 0.02, 0.95);
      for (const z of [next + 0.06, a - 0.12]) dark([[z, 1.14], [z + 0.016, 1.14], [z + 0.08, 1.28], [z + 0.064, 1.28]].map(([p, q]): P2 => [p!, q! - 0.17]));
    }
    // By the window: a slanting step, plaques of a honeycomb each in a stepped border.
    const first = POSTS[0]! + POST.wide / 2;
    raised([[first + 0.02, 1.2], [first + 0.02, 1.05], [first + 0.12, 1.2]], 0.014, 0.9);
    raised([[first + 0.02, 0.96], [first + 0.22, 1.2], [first + 0.3, 1.2], [first + 0.42, 1.06], [first + 0.36, 0.96]], 0.014, 0.9);
    for (const plaque of [[[first + 0.04, 0.5], [first + 0.3, 0.5], [first + 0.37, 0.6], [first + 0.25, 0.8], [first + 0.04, 0.8]], [[first + 0.42, 0.62], [first + 0.56, 0.55], [first + 0.66, 0.68], [first + 0.6, 0.86], [first + 0.46, 0.86], [first + 0.36, 0.76]]] as P2[][]) {
      raised(plaque, 0.016, 1.1);
      raised(inset(plaque, 0.022), 0.026, 1.2);
      const field = inset(plaque, 0.045);
      mesh.laid(wall, field, 0.028, mul(IN, 0.55), MAT.cabin);
      const [lo, hi] = [[0, 1].map((q) => Math.min(...field.map((p) => p[q]!))), [0, 1].map((q) => Math.max(...field.map((p) => p[q]!)))];
      const r = 0.017;
      for (let i = 0; lo[0]! + i * r * 1.75 < hi[0]!; i++)
        for (let h = 0; lo[1]! + h * r * 2 < hi[1]!; h++) {
          const cell = six(lo[0]! + i * r * 1.75, lo[1]! + (h + (i % 2) / 2) * r * 2, r * 0.86);
          if ((i * 7 + h * 5) % 6 !== 0 && cell.every((p) => holds(field, p))) bar(wall, cell, 0.028, 0.034, mul(IN, 1.0));
        }
    }
    // The desk of the seat aft: its top a board lit amber, things on it, an upright panel behind, a pale lamp along that.
    const out = across(floor + DESK.high) - 0.01;
    bar(flat(0), rect(side * DESK.x, side * out, DESK.from, DESK.to), DESK.high - 0.05, DESK.high, mul(IN, 0.95));
    mesh.laid(flat(DESK.high), rect(side * DESK.x, side * out, DESK.from, DESK.to), -0.05, mul(IN, 0.5), MAT.cabin, true);
    bar(flat(DESK.high), rect(side * (DESK.x + 0.03), side * (out - 0.06), DESK.from + 0.04, DESK.to - 0.05), 0, 0.008, AMBER, MAT.lamp);
    for (const [dx, z, w] of [[0.1, 0.5, 0.1], [0.12, 0.72, 0.16], [0.09, 0.93, 0.06]] as const) bar(flat(DESK.high), rect(side * (DESK.x + dx), side * (DESK.x + dx + 0.12), z, z + w), 0.008, 0.03, CRYSTAL, MAT.lamp);
    raised(rect(DESK.from + 0.02, DESK.to - 0.02, DESK.high + 0.02, DESK.high + 0.3), 0.02, 1.05);
    mesh.laid(wall, rect(DESK.from + 0.06, DESK.to - 0.06, DESK.high + 0.23, DESK.high + 0.275), 0.023, mul(CREAM, 0.85), MAT.lamp);
    // --- The bulkhead's raised panel beside its doorway.
    const board: Surface = { at: (x, h, o) => [side * x, floor + h, room.bulkhead + o], out: () => [0, 0, 1], bends: [] };
    const step: P2[] = [[0.6, 0.14], [0.9, 0.14], [0.9, 0.3], [0.76, 0.46], [0.76, 0.82], [0.88, 0.96], [0.88, 1.24], [0.8, 1.32], [0.8, 1.6], [0.66, 1.82], [0.66, 1.0], [0.56, 0.88], [0.56, 0.48], [0.6, 0.42]];
    bar(board, step, 0.002, 0.016, mul(IN, 0.98));
    mesh.slab(board, inset(step, 0.02), 0.016, 0.024, mul(IN, 1.08), MAT.cabin);
  }
  // Over it, aft, where the roof still is: a stepped frame with two bars of light.
  const y = Math.max(...room.bends) - 0.12;
  const under: Surface = { at: (x, z, h) => [x, y - h, z], out: () => [0, -1, 0], bends: [] };
  const z = room.bulkhead + 0.27;
  bar(under, [[-0.46, z - 0.1], [-0.36, z - 0.16], [0.36, z - 0.16], [0.46, z - 0.1], [0.46, z + 0.1], [0.36, z + 0.16], [-0.36, z + 0.16], [-0.46, z + 0.1]], -0.03, 0, mul(IN, 0.8));
  for (const side of [-1, 1]) for (const k of [-0.07, 0.07]) mesh.laid(under, rect(side * 0.03, side * 0.36, z + k - 0.02, z + k + 0.02), 0.003, [1, 0.94, 0.82], MAT.lamp);
}

/** Whether a convex polygon holds a place. */
function holds(poly: readonly P2[], p: P2): boolean {
  const turn = area2(poly) > 0 ? 1 : -1;
  return poly.every((a, i) => {
    const b = poly[(i + 1) % poly.length]!;
    return turn * ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) >= 0;
  });
}
