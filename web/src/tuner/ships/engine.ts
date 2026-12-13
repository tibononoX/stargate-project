// A drive pod's engine and what holds it (pods.ts), after the show's film of the ship folding its pods and the card's view of them from behind: a long upright
// box, dark between white uprights, a light metal shell round its aft end, a cage of pale bars on its head (two frames, one longer, joined by a narrow waist),
// a collar and the nozzle aft of it, its face two upright lights side by side; forward of it two square intakes, cut aslant, dark inside. It is made in two
// halves, one in the other, the one by the hull sliding out once it is up: so it folds in beside the cabin, narrower than the film's. Each part is a closed
// body, made folded, upright, in the hull's own frame, its port side. Pure.
import { COLOURS, MAT, mul, unit, type Mesh } from './mesh.ts';
import { area2, inset, triangles, type P2, type Surface, type V3 } from './relief.ts';

const HULL = COLOURS[MAT.hull]!;
const DARK: V3 = [0.085, 0.09, 0.095];
const STEEL: V3 = [0.4, 0.41, 0.42];
const PALE: V3 = [0.6, 0.62, 0.65];
const WHITE: V3 = [0.78, 0.8, 0.82];
const OLIVE: V3 = [0.17, 0.18, 0.13];
const METAL = MAT.belly;

/** An outline across the ship drawn out along it, from one place to another, its ends closed. */
function prism(mesh: Mesh, outline: readonly P2[], z0: number, z1: number, col: V3, mat: number) {
  const round = area2(outline) > 0 ? outline : [...outline].reverse();
  round.forEach((a, i) => {
    const b = round[(i + 1) % round.length]!;
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
    if (l > 1e-9) mesh.flat([[...a, z0], [...b, z0], [...b, z1], [...a, z1]], [(b[1] - a[1]) / l, -(b[0] - a[0]) / l, 0], col, mat);
  });
  for (const [i, j, k] of triangles(round)) for (const [z, way] of [[z0, -1], [z1, 1]] as const) mesh.flat([i, j, k].map((q): V3 => [...round[q]!, z]), [0, 0, way], col, mat);
}
/** A box's outline, its four corners rounded off so much: low by the hull, low outside, high outside, high by the hull. */
function rounded([x0, x1]: P2, [y0, y1]: P2, r: readonly [number, number, number, number]): P2[] {
  const at: readonly [number, number, number][] = [[x0, y0, 180], [x1, y0, 270], [x1, y1, 0], [x0, y1, 90]];
  return at.flatMap(([x, y, from], i): P2[] => {
    const [cx, cy] = [x + (i === 0 || i === 3 ? r[i]! : -r[i]!), y + (i < 2 ? r[i]! : -r[i]!)];
    if (r[i] === 0) return [[x, y]];
    return [0, 30, 60, 90].map((k): P2 => [cx + r[i]! * Math.cos(((from + k) * Math.PI) / 180), cy + r[i]! * Math.sin(((from + k) * Math.PI) / 180)]);
  });
}

/**
 * One of its halves: across from one side to the other, each part's height (m); how much smaller the one that slides out is all round, so that folded it is
 * inside the other.
 */
type Half = { in: number; out: number; less: number; nozzle: P2; intake: P2; rail: number; waist: number };
const OUTER: Half = { in: 1.13, out: 1.515, less: 0, nozzle: [1.235, 1.5], intake: [1.3, 1.49], rail: 1.445, waist: 1.268 };
const INNER: Half = { in: 1.145, out: 1.5, less: 0.012, nozzle: [1.155, 1.418], intake: [1.31, 1.48], rail: 1.205, waist: 1.382 };
/** Along it (m, forward): its body, the shell round its aft end, the collar, the nozzle; forward of it the neck, the intakes' lips (high, low). */
const BODY = { aft: -1.72, fore: -0.8, low: 0.3, high: 1.085 };
const SHELL = { aft: -2.15, low: 0.42, high: 1.1 };
const COLLAR = { aft: -2.28, low: 0.5, high: 1.05 };
const NOZZLE = { aft: -2.4, low: 0.545, high: 1.08 };
const NECK = { fore: -0.5, low: 0.35, high: 0.96 };
/**
 * How much higher than it is made it lies folded, and as much further aft (m): high enough over the white rams on the piston under it (`stage`; the owner's
 * choice, 2026-12-13: "Raise the folded engine"), its bars as much shorter and pinned as much higher on the panel (pods.ts `BAR`), so that out it is where it was.
 */
export const FOLDED = 0.055;
/** Where the light of each half's nozzle is, shut, for the glow round it (glShip.ts). */
export const LIGHTS = Object.fromEntries(([['engine', OUTER], ['half', INNER]] as const).map(([part, h]) => [part, [(h.nozzle[0] + h.nozzle[1]) / 2, (NOZZLE.low + NOZZLE.high) / 2 + FOLDED, NOZZLE.aft - 0.02 - FOLDED]])) as Record<'engine' | 'half', V3>;
const INTAKE = { low: 0.42, high: 0.9, lips: [-0.04, 0.1] as P2, thick: 0.022, deep: 0.3 };

function part(mesh: Mesh, h: Half) {
  const d = h.less;
  const outer = h === OUTER;
  const high = BODY.high - 2.4 * d;
  // Its body, dark; a lighter lid; the shell round its aft end, four bolts on it.
  prism(mesh, rounded([h.in, h.out], [BODY.low + d, high], outer ? [0, 0.03, 0.07, 0] : [0.03, 0, 0, 0.07]), BODY.aft - 0.02, BODY.fore - d, DARK, METAL);
  const lid: P2 = outer ? [h.in, h.out - 0.06] : [h.in + 0.06, h.out];
  prism(mesh, rounded(lid, [high - 0.01, high + 0.008], [0, 0, 0, 0]), BODY.aft - 0.02, BODY.fore - d - 0.015, mul(STEEL, 0.55), METAL);
  const shell = rounded([h.in + (outer ? 0 : -0.012), h.out + (outer ? 0.012 : 0)], [SHELL.low + d, SHELL.high - 2.4 * d], outer ? [0, 0.03, 0.08, 0] : [0.03, 0, 0, 0.08]);
  prism(mesh, shell, SHELL.aft + d, BODY.aft, STEEL, METAL);
  const face = outer ? h.out + 0.012 : h.in - 0.012;
  const way = outer ? 1 : -1;
  for (const z of [-2.08, -1.79]) for (const y of [0.52, 0.94]) mesh.rod([face - 0.01 * way, y, z], [face + 0.008 * way, y, z], 0.014, mul(STEEL, 0.5), METAL);
  // Its collar; its nozzle, a light ring round a bright face set in it.
  prism(mesh, rounded([h.nozzle[0] + 0.02, h.nozzle[1] - 0.015], [COLLAR.low + d, COLLAR.high - d], [0.03, 0.03, 0.05, 0.05]), COLLAR.aft + d, SHELL.aft + d + 0.01, OLIVE, METAL);
  nozzle(mesh, rounded(h.nozzle, [NOZZLE.low + d, NOZZLE.high - d], [0.035, 0.035, 0.05, 0.05]), NOZZLE.aft + d, COLLAR.aft + d + 0.01);
  // The cage: up its side, over its head; a rail along each frame, the two joined by a waist.
  const top = high + 0.008;
  const bar = (a: P2, b: P2, wide = 0.026) => {
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const n: P2 = [(-(b[1] - a[1]) / l) * (wide / 2), ((b[0] - a[0]) / l) * (wide / 2)];
    const flat: Surface = { at: (x, z, o) => [x, top + o, z], out: () => [0, 1, 0], bends: [] };
    mesh.slab(flat, [[a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]], [b[0] - n[0], b[1] - n[1]], [a[0] - n[0], a[1] - n[1]]], -0.02, 0.016, PALE, METAL);
  };
  const line: readonly P2[] = [[h.rail, -0.83], [h.rail, -1.5], [h.waist, -1.62], [h.waist, -1.7], [h.rail, -1.82], [h.rail, -2.13]];
  for (let k = 0; k + 1 < line.length; k++) bar(line[k]!, line[k + 1]!);
  const middle = outer ? h.in : h.out;
  for (const z of [-0.835, -1.17, -1.495, -1.825, -2.125]) bar([middle, z], [h.rail, z]);
  const side = outer ? h.out : h.in;
  for (const [z, low] of [[-0.83, 0.33], [-1.17, 0.33], [-1.5, 0.33], [-1.69, 0.33]] as const) mesh.box([side - 0.02 * way, low, z - 0.016], [side + 0.014 * way, high - 0.04, z + 0.016], PALE, METAL);
  // Between them: pipes, boxes, four white lamps.
  for (const [y, r, z0, z1, k] of [[0.44, 0.014, -1.68, -0.84, 0.8], [0.5, 0.01, -1.68, -0.84, 0.5], [0.93, 0.012, -1.48, -0.84, 0.6]] as const) mesh.rod([side, y, z0], [side, y, z1], r, mul(STEEL, k), METAL);
  for (const [z0, z1, y0, y1, k] of [[-1.13, -0.9, 0.6, 0.82, 1.6], [-1.46, -1.36, 0.58, 0.86, 2.1], [-1.28, -1.21, 0.62, 0.74, 1.3]] as const) mesh.box([side - 0.01 * way, y0, z0], [side + 0.01 * way, y1, z1], mul(DARK, k), METAL);
  for (const y of [0.6, 0.66, 0.78, 0.84]) mesh.box([side, y - 0.012, -1.325], [side + 0.008 * way, y + 0.012, -1.3], WHITE, METAL);
  // Its neck, ribbed; its intake, hollow, its lip cut aslant.
  prism(mesh, rounded([h.in + 0.03, h.out - 0.025], [NECK.low + d, NECK.high - d], [0.04, 0.04, 0.06, 0.06]), BODY.fore - 0.02, NECK.fore - d, OLIVE, METAL);
  for (const z of [-0.74, -0.64, -0.56]) prism(mesh, rounded([h.in + 0.022, h.out - 0.017], [NECK.low + d - 0.008, NECK.high - d + 0.008], [0.045, 0.045, 0.065, 0.065]), z - 0.012, z + 0.012, mul(OLIVE, 1.45), METAL);
  intake(mesh, h.intake, [INTAKE.low + d, INTAKE.high - d], NECK.fore - d - 0.01, [INTAKE.lips[0] - d, INTAKE.lips[1] - d]);
}

/** A nozzle: a ring so long round a face set a little in it, bright, what is round that dark. */
function nozzle(mesh: Mesh, outline: readonly P2[], aft: number, fore: number) {
  const round = area2(outline) > 0 ? [...outline] : [...outline].reverse();
  const mouth = inset(round, 0.022);
  const light = inset(round, 0.042);
  const ring = (a: readonly P2[], b: readonly P2[], za: number, zb: number, n: (i: number) => V3, col: V3) =>
    a.forEach((_, i) => {
      const j = (i + 1) % a.length;
      mesh.flat([[...a[i]!, za], [...a[j]!, za], [...b[j]!, zb], [...b[i]!, zb]], n(i), col, METAL);
    });
  const way = (i: number, k: number): V3 => {
    const [a, b] = [round[i]!, round[(i + 1) % round.length]!];
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return [(k * (b[1] - a[1])) / l, (-k * (b[0] - a[0])) / l, 0];
  };
  ring(round, round, aft, fore, (i) => way(i, 1), mul(PALE, 0.95));
  ring(round, mouth, aft, aft, () => [0, 0, -1], PALE);
  ring(mouth, mouth, aft, aft + 0.03, (i) => way(i, -1), mul(STEEL, 0.6));
  ring(mouth, light, aft + 0.03, aft + 0.03, () => [0, 0, -1], mul(STEEL, 0.3));
  // (Its light: how far across and up it each place of it is, 0 to 1 over it, for glShip.ts to have it whiter in the middle.)
  const [xs, ys] = [light.map(([x]) => x), light.map(([, y]) => y)];
  const [x0, y0, w, t] = [Math.min(...xs), Math.min(...ys), Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)];
  for (const tri of triangles(light)) mesh.poly(tri.map((i) => ({ p: [...light[i]!, aft + 0.03] as V3, n: [0, 0, -1] as V3, l: [(light[i]![0] - x0) / w, (light[i]![1] - y0) / t] as P2 })), COLOURS[MAT.engine]!, MAT.engine, { facing: [0, 0, -1], size: [1, 1] });
  for (const [i, j, k] of triangles(round)) mesh.flat([i, j, k].map((q): V3 => [...round[q]!, fore]), [0, 0, 1], mul(STEEL, 0.5), METAL);
}

/** An intake: a square tube from its foot to its lip, further forward at its lower edge than at its upper one, so thick, dark a little way in. */
function intake(mesh: Mesh, [x0, x1]: P2, [y0, y1]: P2, aft: number, [high, low]: P2) {
  const lip = (y: number) => low + ((high - low) * (y - y0)) / (y1 - y0);
  const t = INTAKE.thick;
  const out: readonly P2[] = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
  const mouth: readonly P2[] = [[x0 + t, y0 + t], [x1 - t, y0 + t], [x1 - t, y1 - t], [x0 + t, y1 - t]];
  const ways: readonly V3[] = [[0, -1, 0], [1, 0, 0], [0, 1, 0], [-1, 0, 0]];
  const deep = high - INTAKE.deep;
  const front = unit([0, low - high, y1 - y0]);
  ways.forEach((n, i) => {
    const j = (i + 1) % 4;
    const [a, b, c, d] = [out[i]!, out[j]!, mouth[j]!, mouth[i]!];
    // (Dark from its root, then a pale frame round its mouth, standing out of it.)
    const [back, e]: [(y: number) => number, number] = [(y) => lip(y) - 0.05, 0.008];
    const raise = (p: P2): P2 => [p[0] + (p[0] === x0 ? -e : e), p[1] + (p[1] === y0 ? -e : e)];
    const [ra, rb] = [raise(a), raise(b)];
    mesh.flat([[...a, aft], [...b, aft], [...b, back(b[1])], [...a, back(a[1])]], n, mul(STEEL, 0.5), METAL);
    mesh.flat([[...a, back(a[1])], [...b, back(b[1])], [...rb, back(b[1])], [...ra, back(a[1])]], [0, 0, -1], mul(STEEL, 0.5), METAL);
    mesh.flat([[...ra, back(a[1])], [...rb, back(b[1])], [...rb, lip(b[1])], [...ra, lip(a[1])]], n, PALE, METAL);
    mesh.flat([[...ra, lip(a[1])], [...rb, lip(b[1])], [...b, lip(b[1])], [...a, lip(a[1])]], front, PALE, METAL);
    mesh.flat([[...a, lip(a[1])], [...b, lip(b[1])], [...c, lip(c[1])], [...d, lip(d[1])]], front, PALE, METAL);
    mesh.poly([[d, true], [c, true], [c, false], [d, false]].map(([p, front]) => ({ p: [...(p as P2), front ? lip((p as P2)[1]) : deep] as V3, n: mul(n, -1), lit: front ? 0.8 : 0.1 })), mul(STEEL, 0.6), METAL, { facing: mul(n, -1) });
  });
  mesh.flat(mouth.map((p): V3 => [...p, deep]), [0, 0, 1], mul(DARK, 0.25), METAL);
  mesh.flat(out.map((p): V3 => [...p, aft]), [0, 0, -1], mul(STEEL, 0.5), METAL);
}

/** The half by the panel, the rail at its foot that the bars hold it by, a pin for each (`joints`); the half by the hull. */
export function engine(mesh: Mesh, joints: readonly V3[]) {
  part(mesh, OUTER);
  mesh.box([1.45, 0.3, BODY.aft], [1.522, 0.365, -0.45], mul(STEEL, 0.8), METAL);
  for (const [x, y, z] of joints) mesh.rod([1.5, y, z], [x + 0.02, y, z], 0.028, WHITE, METAL);
}
export const half = (mesh: Mesh) => part(mesh, INNER);

/** A bar between two pins, so long: along its own z from the first, flat, its edges cut. */
export function strut(mesh: Mesh, long: number) {
  const line: Surface = { at: (z, y, o) => [o, y, z], out: () => [1, 0, 0], bends: [] };
  const shape: P2[] = [[-0.03, -0.018], [-0.018, -0.032], [long + 0.018, -0.032], [long + 0.03, -0.018], [long + 0.03, 0.018], [long + 0.018, 0.032], [-0.018, 0.032], [-0.03, 0.018]];
  mesh.slab(line, shape, -0.011, 0.011, PALE, METAL);
  mesh.laid(line, shape, -0.011, PALE, METAL, true);
}

/**
 * What holds the panel to the hull, a broad flat piston (the owner's word and pictures, 2026-12-13): rails pinned under the cabin's bench, turning on the hull's
 * pin, and so many lengths, one in another, each a little thinner and narrower than the one before, so that drawn out they step down from the hull to the
 * panel, a collar round each one's outer end. The first slides along the rails, open over it, so that its end comes out past the hull's edge, a box round it
 * there; the second, past it, carries the show's two white rams, one by each edge (the card's view of its model from behind, the film's end on from the
 * ship's side), which shut lie in two slots along the first's top; on the last the eye of the carriage's pin. Each made along its own x from the hull's pin (y
 * square to it, z along the ship), as long as the way between the pins is shut (`long`), its middle so far along (`z`); `k` from 1, by the hull.
 */
export const STAGES = 3;
/**
 * The rams (the owner's word, 2026-12-13: "their arms have stuff on top"): so far either way of the second length's middle, how thick, along it from where to
 * where (out, mid-way between the hull and the panel, as on the card: pods.ts `SHARES`), a dark band round the middle of each, a white clamp in that; the
 * slots in the first length's top they lie in shut, so wide either way of them, from so far along it.
 */
export const RAMS = { at: 0.36, r: 0.028, from: 0.365, to: 0.705, band: 0.055, clamp: 0.01 } as const;
const SLOT = { wide: 0.035, from: 0.345 } as const;
/** The box round the first length's end, by the hull's edge once out ("the root of the arm ... looks bigger"): from where to where along it, how far beyond its sides and under its foot. */
export const HEAD = { from: 0.5, to: 0.715, side: 0.032, under: 0.03 } as const;
/** Across the first length's top, from one side to the other: what is left of it either side of its slots (across the ship from its middle). */
const slotted = (w: number): P2[] => [[-w, -RAMS.at - SLOT.wide], [SLOT.wide - RAMS.at, RAMS.at - SLOT.wide], [RAMS.at + SLOT.wide, w]];
/**
 * The first length's half thickness and half width (thick and broad enough to look as if it could hold an engine: the owner's word, 2026-12-13); how much
 * less each next one's are; where its body starts and stops short of either pin (the last's further, its web alone going on to its eye, between the
 * carriage's lugs); its collar; how thick its top and its foot are, and how far its side is sunk between them.
 */
const PLATE = { thick: 0.046, thinner: 0.005, wide: 0.45, narrower: 0.055, from: 0.025, short: 0.03, last: 0.085, collar: 0.045, lip: 0.013, sunk: 0.012 } as const;
/** A length's half thickness and half width, and where its body stops along it, so long between the pins. */
export const plateOf = (k: number, long: number) => ({ thick: PLATE.thick - PLATE.thinner * (k - 1), wide: PLATE.wide - PLATE.narrower * (k - 1), from: PLATE.from, to: long - (k === STAGES ? PLATE.last : PLATE.short) });
const block = (mesh: Mesh, z: number, x0: number, x1: number, y0: number, y1: number, z0: number, z1: number, c: V3, mat: number = MAT.hull) => mesh.box([x0, y0, z + z0], [x1, y1, z + z1], c, mat);
/** A rib across the channel down a length's side, its face at `side` along the ship, so high either way of the middle: its face and its sides only, the rest against the length. */
const rib = (mesh: Mesh, side: number, x: number, high: number, way: 1 | -1, c: V3) => {
  const [face, foot, wide] = [side, side - way * (PLATE.sunk + 0.002), 0.016];
  mesh.flat([[x, -high, face], [x + wide, -high, face], [x + wide, high, face], [x, high, face]], [0, 0, way], c, MAT.hull);
  for (const [at, n] of [[x, -1], [x + wide, 1]] as const) mesh.flat([[at, -high, foot], [at, -high, face], [at, high, face], [at, high, foot]], [n, 0, 0], mul(c, 0.86), MAT.hull);
};
export function stage(mesh: Mesh, k: number, { z, long }: { z: number; long: number }) {
  const { thick: t, wide: w, from, to } = plateOf(k, long);
  const col = mul(HULL, 1.12 - 0.025 * k);
  // (A beam: its top and its foot full width, its sides sunk between them, a rib across each every so far; a band round its outer end. The first's top and
  // band open over the rams' slots from so far along; the box round its end hides its ribs there.)
  const [first, band] = [k === 1, mul(HULL, 1.3 - 0.025 * k)];
  const open = first ? SLOT.from : to;
  block(mesh, z, from, to, -t, t - PLATE.lip, PLATE.sunk - w, w - PLATE.sunk, col);
  block(mesh, z, from, to, -t, PLATE.lip - t, -w, w, col);
  block(mesh, z, from, open, t - PLATE.lip, t, -w, w, col);
  for (let x = from + 0.07; x < to - PLATE.collar - 0.03; x += 0.14) {
    if (first && x + 0.016 > HEAD.from) continue;
    for (const way of [-1, 1] as const) rib(mesh, z + way * w, x, t - PLATE.lip, way, mul(col, 0.9));
  }
  if (!first) block(mesh, z, to - PLATE.collar, to, -t - 0.006, t + 0.006, -w - 0.01, w + 0.01, band);
  else {
    for (const [z0, z1] of slotted(w)) block(mesh, z, open, to, t - PLATE.lip, t, z0, z1, col);
    for (const [z0, z1] of slotted(w + 0.01)) block(mesh, z, to - PLATE.collar, to, -t - 0.006, t + 0.006, z0, z1, band);
    for (const way of [-1, 1]) block(mesh, z, to - PLATE.collar, to, -t - 0.006, t - PLATE.lip, way * RAMS.at - SLOT.wide, way * RAMS.at + SLOT.wide, band);
    // (The box round its end: a cheek beyond each side, a plate under its foot, paler.)
    const pale = mul(HULL, 1.45);
    for (const way of [-1, 1]) block(mesh, z, HEAD.from, HEAD.to, -t - HEAD.under, t + 0.004, way > 0 ? w + 0.002 : -w - HEAD.side, way > 0 ? w + HEAD.side : -w - 0.002, pale);
    block(mesh, z, HEAD.from, HEAD.to, -t - HEAD.under, -t - 0.002, -w - 0.002, w + 0.002, pale);
  }
  if (k === 2) {
    // (The rams lying on it, sunk a little in it, each a dark band round its middle and a white clamp in that, the clamp's foot on it.)
    const middle = (RAMS.from + RAMS.to) / 2;
    for (const way of [-1, 1]) {
      const [at, y] = [z + way * RAMS.at, t + RAMS.r - 0.003];
      mesh.rod([RAMS.from, y, at], [RAMS.to, y, at], RAMS.r, WHITE, METAL);
      mesh.rod([middle - RAMS.band, y, at], [middle + RAMS.band, y, at], RAMS.r + 0.0015, mul(DARK, 1.6), METAL);
      mesh.rod([middle - RAMS.clamp, y, at], [middle + RAMS.clamp, y, at], RAMS.r + 0.003, WHITE, METAL);
      block(mesh, z, middle - RAMS.clamp, middle + RAMS.clamp, t - 0.002, y, way * RAMS.at - RAMS.r - 0.003, way * RAMS.at + RAMS.r + 0.003, mul(WHITE, 0.9), METAL);
    }
  }
  // (The last one's eye round the panel's pin, a web to it.)
  if (k === STAGES) {
    block(mesh, z, to - 0.02, long - 0.018, -0.02, 0.02, -0.19, 0.19, mul(STEEL, 0.9), METAL);
    mesh.rod([long, 0, z - 0.19], [long, 0, z + 0.19], 0.024, mul(STEEL, 0.9), METAL);
  }
}
/** Its rails: a wall either side of the first length, a flange under each of its edges, their eye round the hull's pin. */
/**
 * How far short of the panel's pin the rails stop: shorter than the first length, so that, the piston sloping its most while the panel goes out, they pass
 * over the bay's floor, and shut short of the box round its end.
 */
export const RAILS_SHORT = 0.3;
export function rails(mesh: Mesh, { z, long }: { z: number; long: number }) {
  const { thick: t, wide: w } = plateOf(1, long);
  const to = long - RAILS_SHORT;
  for (const way of [-1, 1]) {
    block(mesh, z, 0, to, -t - 0.006, t + 0.001, way * (w + 0.003), way * (w + 0.02), mul(HULL, 0.9));
    block(mesh, z, 0.03, to, -t - 0.006, -t - 0.001, way * (w - 0.025), way * (w + 0.003), mul(HULL, 0.9));
  }
  mesh.rod([0, 0, z - w - 0.02], [0, 0, z + w + 0.02], 0.026, mul(STEEL, 0.9), METAL);
}
