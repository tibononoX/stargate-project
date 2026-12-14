// The puddle jumper's dashboard (cockpit.ts), under its window: its fore side, which is what shows through the windshield, after the owner's video of it pushed
// in on (2026-12-12), its corners put in space through that shot's four cameras: in the middle a hump with a plate of seven lit slots sloping to the window,
// ridges down either side of it; on either hand a deck in steps, fins across it, rows of slots, a block. Its aft side after the first film: a console
// between the two seats, its top cream, the dialling board at its end, and before each seat a lit desk (what is on them: controls.ts). Heights over its
// floor, m. Pure.
import { DIMMERS, middleDesk, portDesk, starboardDesk } from './controls.ts';
import { COLOURS, MAT, mul, unit, type Mesh } from './mesh.ts';
import { area2, inset, type P2, type Surface, type V3 } from './relief.ts';

const PAINT: V3 = [0.315, 0.36, 0.415];
const DARK: V3 = [0.045, 0.048, 0.05];
const CREAM: V3 = [0.86, 0.79, 0.62];
const AMBER: V3 = [0.42, 0.2, 0.1];
const CRYSTAL: V3 = [0.62, 0.71, 0.8];
const LIGHT: V3 = [0.72, 0.84, 0.88];
const BLACK: V3 = [0.07, 0.07, 0.07];
/** Where it is along the cabin, forward of the bulkhead (m): the board's end, where it meets the cream top; that's crest; the dashboard's aft edge, its front. */
export const DASH = { board: 1.94, top: 2.26, cream: 2.4, crest: 2.662, aft: 2.505, front: 2.99, keys: 0.79 } as const;

/** Drawn out across it: a closed outline from its side (along, up), from one place to another (x). */
function prism(mesh: Mesh, floor: number, line: readonly P2[], x0: number, x1: number, col: V3, mat: number, cols?: (i: number) => V3) {
  const turn = area2(line) > 0 ? 1 : -1;
  line.forEach((a, i) => {
    const b = line[(i + 1) % line.length]!;
    const n = unit([0, -turn * (b[0] - a[0]), turn * (b[1] - a[1])]);
    mesh.flat([[x0, floor + a[1], a[0]], [x1, floor + a[1], a[0]], [x1, floor + b[1], b[0]], [x0, floor + b[1], b[0]]], n, cols?.(i) ?? col, mat);
  });
  for (const [x, way] of [[Math.min(x0, x1), -1], [Math.max(x0, x1), 1]] as const) mesh.laid({ at: (z, h) => [x, floor + h, z], out: () => [1, 0, 0], bends: [] }, line, 0, mul(col, 0.8), mat, way < 0);
}
/** The face of it between two places of an outline (along, up): across it, from the first to the second, out of it. */
function face(floor: number, a: P2, b: P2): Surface & { long: number } {
  const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const [dz, dh] = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
  // (Its way out: up, or fore where it stands upright.)
  const n: V3 = dz >= 0 ? [0, dz, -dh] : [0, -dz, dh];
  return { at: (x, d, o) => [x, floor + a[1] + dh * d + n[1] * o, a[0] + dz * d + n[2] * o], out: () => n, bends: [], long };
}
/** The port seat's desk: its surface, and where a place on it (controls.ts) is on that surface. */
function portDeskOn(floor: number, from: number) {
  const z = (d: number) => from + d;
  const top = face(floor, [z(2.23), 0.8], [z(DASH.aft), 0.935]);
  const x0 = 0.25;
  return { top, put: ([a, b]: P2): P2 => [x0 + 0.005 + a * 0.985, 0.012 + (b * (top.long - 0.02)) / 0.29], off: 0.0074 };
}
/** Its dimmers in its own frame (cockpit.ts `from` the bulkhead): each its top's middle, its way out, its way across the desk (its pointer's zero). */
export function dimmersAt(floor: number, from: number): { at: V3; out: V3; across: V3 }[] {
  const { top, put, off } = portDeskOn(floor, from);
  return DIMMERS.at.map(([a, b]) => {
    const [x, d] = put([a, b]);
    const at = top.at(x, d, off + DIMMERS.high + 0.0005);
    const next = top.at(x + 0.01, d, off + DIMMERS.high + 0.0005);
    return { at, out: top.out(x, d), across: unit([next[0] - at[0], next[1] - at[1], next[2] - at[2]]) };
  });
}
const rect = (a0: number, a1: number, b0: number, b1: number): P2[] => [[a0, b0], [a1, b0], [a1, b1], [a0, b1]];
const six = (a: number, b: number, r: number, turn = 0): P2[] => Array.from({ length: 6 }, (_, k): P2 => [a + r * Math.cos((k * Math.PI) / 3 + turn), b + r * Math.sin((k * Math.PI) / 3 + turn)]);

/** All of it: `floor` how high its floor is, `from` where the bulkhead's face is. */
export function dash(mesh: Mesh, floor: number, from: number) {
  const IN = COLOURS[MAT.cabin]!;
  const z = (d: number) => from + d;
  // --- Its fore side. A deck in steps, down to a plate that runs on under the window's foot.
  const steps: P2[] = [[z(DASH.aft), 0.5], [z(DASH.aft), 0.946], [z(2.515), 0.955], [z(2.702), 0.955], [z(2.708), 0.936], [z(2.825), 0.925], [z(2.833), 0.9], [z(2.838), 0.877], [z(2.898), 0.865], [z(2.9), 0.846], [z(DASH.front), 0.838], [z(3.31), 0.74], [z(3.31), 0.5]];
  const slot = (a: P2, b: P2, x: number, wide = 0.0055, from_ = 0, to = 1) => {
    const on = face(floor, a, b);
    mesh.laid(on, rect(x - wide / 2, x + wide / 2, on.long * from_, on.long * to), 0.0008, DARK, MAT.gap);
  };
  for (const side of [1, -1]) {
    const X = (x: number) => side * x;
    prism(mesh, floor, steps, X(0.2), X(1.33), PAINT, MAT.cabin, (i) => mul(PAINT, i === 2 || i === 4 || i === 8 ? 1 : i === 9 || i === 10 ? 1.08 : 0.88));
    // (Eight slots, one after another down each of its steps; two apart by the fins.)
    for (let k = 0; k < 8; k++) {
      const x = X(0.452 + 0.02 * k);
      slot(steps[2]!, steps[3]!, x, 0.0045, 0.12);
      // (From a little under each step's edge: the line lies off it, and would show over that from aft.)
      slot(steps[3]!, steps[4]!, x, 0.0055, 0.12);
      slot(steps[5]!, steps[6]!, x, 0.0055, 0.12);
      slot(steps[7]!, steps[8]!, x, 0.0055, 0.05, 0.95);
    }
    for (const x of [0.33, 0.383]) for (const [a, b] of [[5, 6], [7, 8]] as const) slot(steps[a]!, steps[b]!, X(x), 0.007, 0.12, 0.95);
    // Three fins across its deck, the dark between them; the hollow beside the hump.
    for (const [a, b] of [[0.309, 0.345], [0.357, 0.391], [0.404, 0.438]] as const) prism(mesh, floor, [[z(2.53), 0.86], [z(2.53), 0.95], [z(2.545), 0.985], [z(2.675), 0.985], [z(2.765), 0.947], [z(2.815), 0.92], [z(2.815), 0.86]], X(a), X(b), mul(PAINT, 1.04), MAT.cabin);
    for (const [a, b] of [[0.345, 0.357], [0.391, 0.404]] as const) mesh.laid(face(floor, steps[2]!, steps[3]!), rect(X(a), X(b), 0.02, 0.18), 0.002, DARK, MAT.gap);
    mesh.laid(face(floor, steps[2]!, steps[3]!), [[X(0.243), 0.09], [X(0.262), 0.06], [X(0.297), 0.075], [X(0.297), 0.16], [X(0.243), 0.17]], 0.002, DARK, MAT.gap);
    // A block outboard of the slots, and a lower one beyond it to the wall.
    prism(mesh, floor, [[z(2.49), 0.84], [z(2.49), 0.965], [z(2.505), 0.979], [z(2.712), 0.979], [z(2.75), 0.948], [z(2.8), 0.915], [z(2.8), 0.84]], X(0.632), X(0.78), mul(PAINT, 1.02), MAT.cabin);
    prism(mesh, floor, [[z(2.49), 0.84], [z(2.49), 0.965], [z(2.505), 0.979], [z(2.68), 0.979], [z(2.73), 0.935], [z(2.78), 0.915], [z(2.78), 0.84]], X(0.792), X(1.33), PAINT, MAT.cabin);
    // Cuts in the plate at its foot, as of writing.
    const plate = face(floor, steps[9]!, steps[10]!);
    for (let k = 0; k < 22; k++) {
      const x = 0.225 + k * 0.034;
      const [tall, at] = [0.03 + 0.03 * ((k * 5) % 3 === 0 ? 1 : 0), 0.012 + 0.012 * ((k * 7) % 3)];
      mesh.laid(plate, rect(X(x), X(x + 0.0035), at, at + tall), 0.001, mul(PAINT, 0.35), MAT.gap);
      if (k % 4 === 1) mesh.laid(plate, rect(X(x), X(x + 0.02), at, at + 0.0035), 0.001, mul(PAINT, 0.35), MAT.gap);
    }
  }
  // The hump in the middle: its slope to the window, on it a plate of seven slots of light, four screws, ridges down either side.
  const hump: P2[] = [[z(DASH.crest), 0.7], [z(DASH.crest), 0.99], [z(2.755), 0.99], [z(2.868), 0.868], [z(2.871), 0.846], [z(2.871), 0.7]];
  const low: P2[] = [[z(DASH.crest), 0.7], [z(DASH.crest), 0.965], [z(2.72), 0.965], [z(2.85), 0.85], [z(2.95), 0.842], [z(2.95), 0.7]];
  prism(mesh, floor, hump, -0.114, 0.114, mul(PAINT, 0.86), MAT.cabin);
  prism(mesh, floor, low, -0.205, 0.205, mul(PAINT, 0.95), MAT.cabin);
  prism(mesh, floor, [[z(2.84), 0.8], [z(2.84), 0.868], [z(2.882), 0.866], [z(2.888), 0.843], [z(2.888), 0.8]], -0.155, 0.155, mul(PAINT, 1.12), MAT.cabin);
  const slope = face(floor, [z(2.755), 0.992], [z(2.868), 0.87]);
  mesh.slab(slope, rect(-0.1, 0.1, -0.004, slope.long - 0.004), -0.03, 0.014, mul(PAINT, 0.78), MAT.cabin);
  for (let k = 0; k < 7; k++) mesh.laid(slope, rect(-0.073, 0.073, 0.024 + k * 0.0145, 0.0295 + k * 0.0145), 0.0155, CREAM, MAT.lamp);
  for (const x of [-0.088, 0.088]) for (const d of [0.012, slope.long - 0.018]) mesh.slab(slope, six(x, d, 0.004), 0.014, 0.017, mul(PAINT, 1.5), MAT.cabin);
  for (const side of [1, -1])
    for (const [a, b, by] of [[0.118, 0.137, 0.004], [0.158, 0.18, -0.008]] as const) {
      prism(mesh, floor, [[z(DASH.crest), 0.988 + by], [z(2.752), 0.988 + by], [z(2.862), 0.87 + by], [z(2.862), 0.77], [z(DASH.crest), 0.77]], side * a, side * b, mul(PAINT, 1.02), MAT.cabin);
    }

  // --- Its aft side. Before each seat a lit panel sloping down from the dashboard's edge, round buttons on it, crystals, a hand grip; the box under it.
  for (const side of [1, -1]) {
    const [near, far]: [P2, P2] = [[z(2.23), 0.8], [z(DASH.aft), 0.935]];
    const top = face(floor, near, far);
    const X = (x: number) => side * x;
    const [x0, x1] = [0.25, 1.0];
    prism(mesh, floor, [[z(2.235), 0.64], [z(2.22), 0.78], near, far, [z(DASH.aft), 0.64]], X(0.21), X(1.17), mul(IN, 0.75), MAT.cabin);
    const on = (x: number, y: number): P2 => [X(x0 + x), y];
    mesh.slab(top, rect(X(x0), X(x1), 0.012, top.long - 0.008), 0, 0.006, mul(PAINT, 0.8), MAT.cabin);
    mesh.laid(top, rect(X(x0 + 0.01), X(x1 - 0.01), 0.02, top.long - 0.016), 0.0072, LIGHT, MAT.lamp);
    (side > 0 ? portDesk : starboardDesk)(mesh, top, ([a, b]) => [X(x0 + 0.005 + a * 0.985), 0.012 + b * (top.long - 0.02) / 0.29], 0.0074);
  }
  // The console between the seats: its cream top up to the hump; its foot.
  const top: [P2, P2] = [[z(DASH.cream), 0.915], [z(DASH.crest), 0.988]];
  const W = 0.19;
  prism(mesh, floor, [[z(DASH.top), 0], [z(DASH.top), 0.72], [z(DASH.cream) - 0.01, 0.885], top[0], top[1], [z(DASH.crest), 0]], -W - 0.01, W + 0.01, mul(IN, 0.72), MAT.cabin);
  const cream = face(floor, ...top);
  mesh.laid(cream, rect(-W + 0.008, W - 0.008, 0.006, cream.long - 0.004), 0.002, mul(CREAM, 0.98), MAT.lamp);
  middleDesk(mesh, cream, ([a, b]) => [-a, 0.008 + (b * (cream.long - 0.014)) / 0.26], 0.0022);
  // The dialling board, narrower to its end: keys of amber crystal in rows, each split in two, one blue at the end.
  const wide = (d: number) => 0.085 + (0.235 - 0.085) * ((d - DASH.board) / (DASH.top - DASH.board));
  const plan = (d: number, by: number): [P2, P2] => [[-wide(d) + by, z(d)], [wide(d) - by, z(d)]];
  const flat: Surface = { at: (x, along, o) => [x, floor + o, along], out: () => [0, 1, 0], bends: [] };
  const board = (a: number, b: number, by: number): P2[] => [plan(a, by)[0], plan(a, by)[1], plan(b, by)[1], plan(b, by)[0]];
  mesh.slab(flat, board(DASH.board, DASH.top + 0.06, 0), DASH.keys - 0.05, DASH.keys, mul(PAINT, 0.9), MAT.cabin);
  mesh.laid(flat, board(DASH.board, DASH.top + 0.06, 0), DASH.keys - 0.05, mul(PAINT, 0.5), MAT.cabin, true);
  mesh.slab(flat, board(DASH.board + 0.04, DASH.top + 0.06, 0.035), 0, DASH.keys - 0.05, mul(IN, 0.7), MAT.cabin);
  mesh.laid(flat, board(DASH.board + 0.012, DASH.top - 0.002, 0.014), DASH.keys + 0.002, mul(BLACK, 1.3), MAT.cabin);
  const [rows, across] = [4, 3];
  const on = (r: number, q: number): P2 => {
    const d = DASH.board + 0.018 + ((DASH.top - DASH.board - 0.026) * r) / rows;
    const w = wide(d) - 0.018;
    return [-w + (2 * w * q) / across, z(d)];
  };
  for (let r = 0; r < rows; r++)
    for (let q = 0; q < across; q++) {
      const cell = [on(r, q), on(r, q + 1), on(r + 1, q + 1), on(r + 1, q)];
      // (Each of clear glass, its colour in it.)
      const key = (shape: readonly P2[], col: V3) => {
        mesh.slab(flat, inset(shape, 0.003), DASH.keys + 0.002, DASH.keys + 0.016, mul(CRYSTAL, 0.8), MAT.lamp);
        mesh.laid(flat, inset(shape, 0.0055), DASH.keys + 0.0166, col, MAT.lamp);
      };
      if (r === 0 && q === 1) key(cell, [0.08, 0.33, 0.62]);
      else for (const t of [[0, 1, 2], [0, 2, 3]]) key(t.map((k) => cell[k]!), AMBER);
    }
}
