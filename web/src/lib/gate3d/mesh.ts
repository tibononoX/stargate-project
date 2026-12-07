// Our own gate's faces and engraved lines (docs/GATE_PLAN.md), from its measures (layout.ts): a ninth of the frame and the inner rim with
// its chevron, drawn nine times round, and the symbol ring, which turns. Only what shows from in front. In radii. Pure.
import { seededRandom } from '@stargate/shared/random';
import { ARM, BAND, BLADES, CHEVRONS, COUNT, CUT, DEG, RISE, SHOULDER, SYMBOLS, WEDGE, frameAt, polar } from './layout.ts';
import { piecesOf, signBox } from './signs.ts';

type V2 = readonly [number, number];
type V3 = readonly [number, number, number];
type Rgb = readonly [number, number, number];

/** What a face is: plain stone, one of the ring's panels or the frame's (patches of patina by its number), a round wall, the shade round a sign, the lamps, the iris's blades, their edges and the shadows they cast on one another. */
export const PART = { stone: 0, panel: 1, frame: 2, wall: 3, under: 4, lamp: 5, slat: 6, blade: 7, edge: 8, cast: 9 } as const;
type Part = (typeof PART)[keyof typeof PART];

/**
 * What moves of a chevron (the top one's, as it locks): its V, its wedge. A corner's part has it in its tens, a line's fineness in its twos.
 */
export const MOVES = { none: 0, arms: 1, wedge: 2 } as const;
/** Numbers a corner: its place, its way out, its colour, its part, its number. */
export const CORNER = 11;
/** Numbers an engraved line: from, to (x, y), how high, half its width, how light it is against the stone, how fine (1: only where the gate is big enough for it). */
export const LINE = 8;

/** The show's stone, cool and dark; the chevrons' paler steel; what lies deep. */
export const STONE = {
  frame: [0.478, 0.51, 0.548],
  edge: [0.53, 0.562, 0.598],
  ring: [0.452, 0.484, 0.522],
  sign: [0.715, 0.74, 0.765],
  ridge: [0.61, 0.638, 0.668],
  rim: [0.505, 0.537, 0.574],
  wall: [0.43, 0.458, 0.495],
  deep: [0.165, 0.176, 0.195],
  steel: [0.68, 0.705, 0.735],
  dark: [0.36, 0.383, 0.415],
  blade: [0.5, 0.515, 0.555],
  glass: [0.37, 0.185, 0.165],
} as const satisfies Record<string, Rgb>;

export type Mesh = { corners: Float32Array; triangles: Uint16Array; lines: Float32Array; count: number };

class Build {
  private corners: number[] = [];
  private triangles: number[] = [];
  private lines: number[] = [];
  /** What is made next moves with this (MOVES). */
  moves: number = MOVES.none;

  private corner(at: V3, out: V3, color: Rgb, part: Part, seed: number) {
    this.corners.push(...at, ...out, ...color, part + 10 * this.moves, seed);
    return this.corners.length / CORNER - 1;
  }

  /** A flat face without hollows, looking towards the viewer, or the way of `to`. */
  face(points: readonly V3[], color: Rgb, part: Part = PART.stone, seed = 0, to: V3 = [0, 0, 1]) {
    // Its way out, from all its corners (two of them may be one: a point where a stroke ends); none made with no area.
    const n = [0, 0, 0];
    points.forEach((p, i) => {
      const q = points[(i + 1) % points.length]!;
      for (const k of [0, 1, 2] as const) n[k]! += (p[(k + 1) % 3]! - q[(k + 1) % 3]!) * (p[(k + 2) % 3]! + q[(k + 2) % 3]!);
    });
    const long = Math.hypot(...n);
    if (long < 1e-9) return;
    const size = long * (n[0]! * to[0] + n[1]! * to[1] + n[2]! * to[2] < 0 ? -1 : 1);
    const out: V3 = [n[0]! / size, n[1]! / size, n[2]! / size];
    const ids = points.map((p) => this.corner(p, out, color, part, seed));
    for (let i = 2; i < ids.length; i++) this.triangles.push(ids[0]!, ids[i - 1]!, ids[i]!);
  }

  /** A flat piece whose way out is given, for all of it or for each corner. */
  plate(points: readonly V3[], out: V3 | readonly V3[], color: Rgb, part: Part) {
    const each = (i: number): V3 => (typeof out[0] === 'number' ? (out as V3) : (out as readonly V3[])[i]!);
    const ids = points.map((p, i) => this.corner(p, each(i), color, part, 0));
    for (let i = 2; i < ids.length; i++) this.triangles.push(ids[0]!, ids[i - 1]!, ids[i]!);
  }

  /** A band round the middle, from (r0, z0) to (r1, z1), between two angles: outwards it looks at the viewer; straight forward, at the middle. */
  band([r0, z0]: V2, [r1, z1]: V2, a0: number, a1: number, color: Rgb, part: Part = PART.stone, seed = 0) {
    const steps = Math.max(1, Math.ceil((a1 - a0) / (2 * DEG)));
    const size = Math.hypot(r1 - r0, z1 - z0);
    const [inward, forward] = [(z1 - z0) / size, (r1 - r0) / size];
    let last: [number, number] | null = null;
    for (let i = 0; i <= steps; i++) {
      const a = a0 + ((a1 - a0) * i) / steps;
      const out: V3 = [-inward * Math.sin(a), -inward * Math.cos(a), forward];
      const ids: [number, number] = [this.corner([...polar(r0, a), z0], out, color, part, seed), this.corner([...polar(r1, a), z1], out, color, part, seed)];
      if (last) this.triangles.push(last[0], last[1], ids[0], ids[0], last[1], ids[1]);
      last = ids;
    }
  }

  line(points: readonly V2[], z: number, half: number, light: number, fine = 0) {
    for (let i = 1; i < points.length; i++) this.lines.push(...points[i - 1]!, points[i]![0], points[i]![1], z, half, light, fine + 2 * this.moves);
  }

  /** A line along an arc. */
  arc(r: number, a0: number, a1: number, z: number, half: number, light: number, fine = 0) {
    const steps = Math.max(1, Math.ceil((a1 - a0) / (2.5 * DEG)));
    this.line(Array.from({ length: steps + 1 }, (_, i) => polar(r, a0 + ((a1 - a0) * i) / steps)), z, half, light, fine);
  }

  done(): Mesh {
    return { corners: new Float32Array(this.corners), triangles: new Uint16Array(this.triangles), lines: new Float32Array(this.lines), count: this.lines.length / LINE };
  }
}

const mix = (a: number, b: number, k: number) => a + (b - a) * k;
/** The x of a straight edge at a height. */
const edgeAt = ([[x0, y0], [x1, y1]]: readonly [V2, V2], y: number) => mix(x0, x1, (y - y0) / (y1 - y0));
/** The angle at which the frame's cut crosses a circle. */
export function cutAngle(r: number): number {
  let y = r;
  for (let i = 0; i < 8; i++) y = Math.sqrt(r * r - edgeAt(CUT, y) ** 2);
  return Math.atan2(edgeAt(CUT, y), y);
}

const HALF = Math.PI / CHEVRONS;

/** A chevron's ninth of the frame and of the inner rim. */
export function sectorMesh(): Mesh {
  const b = new Build();
  for (const side of [-1, 1] as const) {
    frame(b, side);
    chevron(b, side);
  }
  foot(b);
  rim(b);
  return b.done();
}

/** Between two angles on one side of the chevron, in order. */
const sided = (side: 1 | -1, a0: number, a1: number): [number, number] => (side > 0 ? [a0, a1] : [-a1, -a0]);

function frame(b: Build, side: 1 | -1) {
  const ends: readonly (readonly [number, number, Rgb])[] = [
    [BAND.leaves[1], BAND.outer - 0.002, STONE.edge],
    [BAND.leaves[0], BAND.leaves[1], STONE.frame],
    [BAND.pyramids[1], BAND.leaves[0], STONE.edge],
  ];
  for (const [r0, r1, color] of ends) {
    const [z0, z1] = [frameAt(r0), frameAt(r1)];
    b.band([r0, z0], [r1, z1], ...sided(side, cutAngle(r1), HALF), color, PART.frame, side);
    // (The cut leans: what a band leaves beside it.)
    b.face([[...scaled(polar(r0, cutAngle(r0)), side), z0], [...scaled(polar(r0, cutAngle(r1)), side), z0], [...scaled(polar(r1, cutAngle(r1)), side), z1]], color, PART.frame, side);
  }
  const [l0, l1] = BAND.leaves;
  const [p0, p1] = BAND.pyramids;
  const round = (r: number, half: number, light: number, fine = 0) => b.arc(r, ...sided(side, cutAngle(r), HALF), frameAt(r), half, light, fine);
  // (Behind them all: nothing shows between two.)
  b.band([BAND.lip + 0.002, RISE.frame - 0.006], [BAND.outer, RISE.edge - 0.006], ...sided(side, cutAngle(l0), HALF), STONE.deep);
  // Its outer edge, rounded in two; the grooves each side of the leaves, each with its lit edge.
  b.band([BAND.outer - 0.002, frameAt(BAND.outer)], [BAND.outer + 0.002, RISE.edge - 0.003], ...sided(side, cutAngle(1), HALF), STONE.edge);
  b.band([BAND.outer + 0.002, RISE.edge - 0.003], [BAND.outer + 0.004, RISE.edge - 0.011], ...sided(side, cutAngle(1), HALF), STONE.frame);
  for (const [r, lit] of [[l0, -0.0016], [l1, 0.0016]] as const) {
    round(r, 0.0009, 0.48);
    round(r + lit, 0.0005, 1.35, 0.5);
  }
  round((l0 + p1) / 2 + 0.0035, 0.0005, 0.7, 0.8);
  // The lip over the symbols: its top, its bevel, its wall.
  b.band([BAND.lip + 0.0018, RISE.frame], [p0, frameAt(p0)], ...sided(side, cutAngle(BAND.lip), HALF), STONE.ridge);
  b.band([BAND.lip, RISE.frame - 0.0025], [BAND.lip + 0.0018, RISE.frame], ...sided(side, cutAngle(BAND.lip), HALF), STONE.ridge);
  b.band([BAND.lip, RISE.ring], [BAND.lip, RISE.frame - 0.0025], ...sided(side, cutAngle(BAND.lip), HALF), STONE.dark, PART.wall);
  b.band([p0, frameAt(p0) - 0.003], [p1, frameAt(p1) - 0.003], ...sided(side, cutAngle(p0), HALF), STONE.deep);
  // The row of pyramids (the rope one sees on the show's), a thin rib between two; two leaves over each.
  const from = cutAngle(p1) + 0.25 * DEG;
  const step = (HALF - from) / COUNT.pyramids;
  for (let i = 0; i < COUNT.pyramids; i++) {
    const at = (r: number, a: number, up: number): V3 => [...scaled(polar(r, a), side), frameAt(r) + up];
    const [a0, a1] = [from + (i + 0.06) * step, from + (i + 0.88) * step];
    const corners = [at(p0 + 0.0008, a0, -0.0022), at(p1 - 0.0006, a0, -0.0022), at(p1 - 0.0006, a1, -0.0022), at(p0 + 0.0008, a1, -0.0022)];
    const top = at((p0 + p1) / 2, (a0 + a1) / 2, 0.005);
    corners.forEach((c, j) => b.face([c, corners[(j + 1) % 4]!, top], STONE.ridge));
    const [u0, u1] = [from + (i + 0.915) * step, from + (i + 0.965) * step];
    b.face([at(p0, u0, 0.0012), at(p1, u0, 0.0012), at(p1, u1, 0.0012), at(p0, u1, 0.0012)], STONE.ridge);
  }
  const leaves = COUNT.pyramids * COUNT.leaves;
  const first = cutAngle(l1) + 0.2 * DEG;
  const wide = (HALF - first) / leaves;
  const z = frameAt((l0 + l1) / 2);
  for (let i = 0; i < leaves; i++) {
    const a = first + (i + 0.5) * wide;
    const p = (across: number, up: number): V2 => scaled(polar(mix(l0 + 0.0012, l1 - 0.0012, up), a + across * wide), side);
    const arch = (half: number, tall: number) => [-1, 1].map((s) => [0, 0.3, 0.55, 0.75, 0.9, 1].map((t) => p(s * half * Math.sqrt(1 - t * t * 0.98) * (1 - 0.25 * t), tall * t)));
    for (const l of arch(0.46, 0.64)) b.line(l, z + 0.001, 0.0006, 0.5);
    for (const l of arch(0.25, 0.33)) b.line(l, z + 0.001, 0.0005, 0.55, 0.8);
    b.line([p(0, 0.64), p(0, 1)], z + 0.002, 0.0005, 0.5, 0.4);
    b.line([p(0.1, 0.7), p(0.1, 1)], z + 0.002, 0.0004, 1.3, 1);
    // (The last is also the next ninth's: drawn once.)
    if (i < leaves - 1 || side > 0) b.line([p(0.5, 0.42), p(0.5, 1)], z + 0.002, 0.0006, 0.5);
  }
  // The rings cut in its edge.
  for (const a of [15, 16.1, 18.7]) {
    const c = scaled(polar(0.9905, a * DEG), side);
    for (const [r, light] of [[0.0044, 0.5], [0.0013, 0.35]] as const) b.line(Array.from({ length: 13 }, (_, i): V2 => [c[0] + r * Math.sin((i * Math.PI) / 6), c[1] + r * Math.cos((i * Math.PI) / 6)]), frameAt(0.9905) + 0.0005, 0.0006, light, 0.8);
  }
  shoulder(b, side);
}

/** The block on the frame's edge beside the chevron: its face towards the viewer, its long bevel along the top, the corner cut off it, its foot's dark line. */
function shoulder(b: Build, side: 1 | -1) {
  const z = RISE.plate;
  const p = ([x, y]: V2, up = 0): V3 => [x * side, y, z + up];
  const { top, cut, foot, tip } = SHOULDER;
  const angle = Math.atan2(tip[0], tip[1]);
  const first = Math.atan2(foot[0], foot[1]);
  // (Its foot goes along the frame's edge.)
  const along = Array.from({ length: 7 }, (_, i) => polar(mix(Math.hypot(...foot), Math.hypot(...tip), i / 6), mix(first, angle, i / 6)));
  // The edge between its face and its bevel, as straight as its top.
  const fold = (t: number): V2 => [mix(top[0] - 0.004, tip[0], t), mix(top[1] - 0.0085, tip[1], t)];
  const near: V2 = [cut[0] + 0.004, cut[1] - 0.0075];
  for (let i = 0; i < 6; i++) b.face([p(fold(i / 6), 0.005 * (1 - i / 6)), p(fold((i + 1) / 6), 0.005 * (1 - (i + 1) / 6)), p(along[i + 1]!, 0.001), p(along[i]!, 0.001)], STONE.frame, PART.frame, 2 * side);
  b.face([p(near, 0.005), p(fold(0), 0.005), p(foot, 0.001)], STONE.frame, PART.frame, 2 * side);
  b.face([p(top, -0.009), p(tip), p(fold(0), 0.005)], STONE.steel);
  b.face([p(top, -0.009), p(fold(0), 0.005), p(near, 0.005), p(cut, -0.009)], STONE.ridge, PART.stone, 0, [-side, 1, 1]);
  b.face([p(cut, -0.009), p(near, 0.005), p(foot, 0.001), p([foot[0] - 0.003, foot[1]], -0.012)], STONE.dark, PART.stone, 0, [-side, 0, 0.4]);
  b.line(along.map((q): V2 => scaled([q[0], q[1] - 0.0012], side)), RISE.edge + 0.0045, 0.0013, 0.3);
  b.line([scaled(fold(0), side), scaled(fold(0.5), side)], z + 0.0045, 0.0004, 1.5, 0.3);
  // Cuts across it.
  for (const [u, v] of [[0.1, 1], [0.2, 0], [0.38, 3]] as const) b.line([scaled(fold(u), side), scaled(along[v]!, side)], z + 0.005, 0.0004, 0.7, 0.6);
}

const scaled = ([x, y]: V2, side: 1 | -1): [number, number] => [x * side, y];

function chevron(b: Build, side: 1 | -1) {
  const p = (x: number, y: number, z: number): V3 => [x * side, y, z];
  // What lies beside and behind it, deep, cut with a maze of short strokes.
  const deep = RISE.recess;
  const [[cx, cy], [dx, dy]] = CUT;
  b.face([p(0, 1.004, deep), p(0.062, 1.0025, deep), p(cx, cy - 0.0035, deep), p(dx, dy, deep), p(0, dy, deep)], STONE.deep);
  b.face([p(cx, cy - 0.006, RISE.edge), p(dx, dy, RISE.frame), p(dx, dy, deep), p(cx, cy - 0.006, deep)], STONE.frame, PART.stone, 0, [-side, 0, 0]);
  b.face([p(0, dy, deep), p(dx, dy, deep), p(dx, dy, RISE.ring), p(0, dy, RISE.ring)], STONE.deep, PART.stone, 0, [0, -1, 0]);
  const gap = (k: number, t: number): V2 => {
    const y = mix(dy + 0.003, 0.985, t);
    return [mix(edgeAt(ARM.outer, y), edgeAt(CUT, y), k) * side, y];
  };
  for (let i = 0; i < 9; i++) {
    const t = i / 9;
    const way = i % 2 ? 1 : -1;
    b.line([gap(0.5 - 0.36 * way, t + 0.01), gap(0.5 - 0.36 * way, t + 0.06), gap(0.5 + 0.1 * way, t + 0.075), gap(0.5 + 0.1 * way, t + 0.1), gap(0.5 + 0.38 * way, t + 0.085)], deep + 0.0005, 0.0009, 1.36, 0.2);
    b.line([gap(0.5 + 0.4 * way, t + 0.01), gap(0.5 + 0.4 * way, t + 0.05), gap(0.5 - 0.05 * way, t + 0.03)], deep + 0.0005, 0.0007, 1.28, 0.5);
  }
  b.moves = MOVES.arms;
  // Its arm: flat outside with a bevelled edge, sloping in towards the wedge; its slats, a lamp between two; then solid to its foot.
  const [outer, inner] = [ARM.outer, ARM.inner];
  const z = RISE.arm;
  const [fall, bevel] = [0.013, 0.0024];
  const at = (y: number) => {
    const [o, i] = [edgeAt(outer, y), edgeAt(inner, y)];
    return { o, e: o - bevel, m: mix(i, o, ARM.flat), i };
  };
  const arm = (y0: number, y1: number, low: number, color: Rgb, part: Part) => {
    const [u, d] = [at(y0), at(y1)];
    const top = z - low;
    b.face([p(u.e, y0, top), p(u.m, y0, top), p(d.m, y1, top), p(d.e, y1, top)], color, part, side);
    b.face([p(u.m, y0, top), p(u.i, y0, top - fall), p(d.i, y1, top - fall), p(d.m, y1, top)], color, part, side);
    b.face([p(u.o, y0, top - bevel), p(u.e, y0, top), p(d.e, y1, top), p(d.o, y1, top - bevel)], part === PART.slat ? STONE.dark : color, PART.stone, 0, [side, -0.5, 1]);
    b.face([p(u.o, y0, top - bevel), p(d.o, y1, top - bevel), p(d.o, y1, deep), p(u.o, y0, deep)], STONE.dark, PART.stone, 0, [side, -0.5, 0]);
    b.face([p(u.i, y0, top - fall), p(d.i, y1, top - fall), p(d.i, y1, deep), p(u.i, y0, deep)], STONE.deep, PART.stone, 0, [-side, 0, 0]);
    // (A slat's own thickness, over the lamp below it.)
    if (part === PART.stone) b.face([p(d.e, y1, top), p(d.m, y1, top), p(d.m, y1, top - 0.005), p(d.e, y1, top - 0.005)], STONE.dark, PART.stone, 0, [0, -1, 0]);
  };
  const [head, end] = [outer[0][1], ARM.lamps];
  const slat = (head - end) / ARM.slats;
  for (let i = 0; i < ARM.slats; i++) {
    const y = head - i * slat;
    arm(y, y - slat * 0.5, 0, STONE.steel, PART.stone);
    arm(y - slat * 0.5, y - slat, 0.0045, STONE.glass, PART.slat);
  }
  const [ix, iy] = inner[1];
  const [fx, fy] = outer[1];
  arm(end, iy, 0, STONE.steel, PART.stone);
  // The foot, half of it: its top, its slope up to the wedge, its bevelled edge, its walls.
  const [k, sill] = [at(iy), fy + bevel];
  const fe = fx - bevel * 0.6;
  b.face([p(k.m, iy, z), p(k.e, iy, z), p(fe, sill, z), p(0, sill, z), p(0, iy - 0.0085, z)], STONE.steel);
  b.face([p(0, iy, z - fall), p(ix, iy, z - fall), p(k.m, iy, z), p(0, iy - 0.0085, z)], STONE.steel);
  b.face([p(k.o, iy, z - bevel), p(k.e, iy, z), p(fe, sill, z), p(fx, fy, z - bevel)], STONE.steel, PART.stone, 0, [side, -0.5, 1]);
  b.face([p(0, sill, z), p(fe, sill, z), p(fx, fy, z - bevel), p(0, fy, z - bevel)], STONE.steel, PART.stone, 0, [0, -0.5, 1]);
  b.face([p(k.o, iy, z - bevel), p(fx, fy, z - bevel), p(fx, fy, RISE.ring), p(k.o, iy, RISE.ring)], STONE.dark, PART.stone, 0, [side, -0.5, 0]);
  b.face([p(0, fy, z - bevel), p(fx, fy, z - bevel), p(fx, fy, RISE.ring), p(0, fy, RISE.ring)], STONE.dark, PART.stone, 0, [0, -1, 0]);

  b.moves = MOVES.wedge;
  // The wedge: a rail each side of the big lamp, bevelled, folded back over the frame's edge.
  const w = RISE.wedge;
  const back = (y: number) => (y > WEDGE.fold ? (y - WEDGE.fold) * 0.45 : 0);
  const rail = ([x0, y0]: V2, [x1, y1]: V2, [x2, y2]: V2, [x3, y3]: V2) => {
    const [e1, e2] = [x1 - 0.002, x2 - 0.002];
    b.face([p(x0, y0, w - back(y0)), p(e1, y1, w - back(y1)), p(e2, y2, w - back(y2)), p(x3, y3, w - back(y3))], STONE.steel);
    b.face([p(e1, y1, w - back(y1)), p(x1, y1, w - 0.0025 - back(y1)), p(x2, y2, w - 0.0025 - back(y2)), p(e2, y2, w - back(y2))], STONE.steel, PART.stone, 0, [side, -0.3, 1]);
    b.face([p(x1, y1, w - 0.0025 - back(y1)), p(x2, y2, w - 0.0025 - back(y2)), p(x2, y2, deep), p(x1, y1, deep)], STONE.dark, PART.stone, 0, [side, -0.3, 0]);
    b.face([p(x0, y0, w - back(y0)), p(x3, y3, w - back(y3)), p(x3, y3, w - 0.007 - back(y3)), p(x0, y0, w - 0.007 - back(y0))], STONE.deep, PART.stone, 0, [-side, 0, 0]);
  };
  const [[tx, ty], [bx], [lx, ly]] = WEDGE.lamp;
  const bend = edgeAt(WEDGE.outer, WEDGE.fold);
  rail([tx, ty], WEDGE.outer[0], [bend, WEDGE.fold], [bx, WEDGE.fold]);
  rail([bx, WEDGE.fold], [bend, WEDGE.fold], [edgeAt(WEDGE.outer, ly), ly], [lx, ly]);
  const g = w - 0.006;
  b.face([p(0, ty - 0.002, g - back(ty)), p(tx, ty - 0.002, g - back(ty)), p(bx, WEDGE.fold, g), p(0, WEDGE.fold, g)], STONE.glass, PART.lamp);
  b.face([p(0, WEDGE.fold, g), p(bx, WEDGE.fold, g), p(lx, ly, g), p(0, ly, g)], STONE.glass, PART.lamp, 1);
  // Its foot, the stud on it, the small one under it.
  const [wx, wy] = WEDGE.outer[1];
  b.face([p(0, ly, w), p(edgeAt(WEDGE.outer, ly), ly, w), p(wx, wy + 0.002, w), p(0, wy + 0.002, w)], STONE.steel);
  b.face([p(0, wy + 0.002, w), p(wx, wy + 0.002, w), p(wx, wy, w - 0.003), p(0, wy, w - 0.003)], STONE.steel, PART.stone, 0, [0, -0.5, 1]);
  b.face([p(0, wy, w - 0.003), p(wx, wy, w - 0.003), p(wx, wy, deep), p(0, wy, deep)], STONE.dark, PART.stone, 0, [0, -1, 0]);
  b.face([p(edgeAt(WEDGE.outer, ly), ly, w), p(wx, wy, w - 0.003), p(wx, wy, deep), p(edgeAt(WEDGE.outer, ly), ly, deep)], STONE.dark, PART.stone, 0, [side, -0.3, 0]);
  const stud = p(0, 0.9065, w + 0.008);
  b.face([p(0, 0.9185, w - 0.004), p(0.0078, 0.9115, w), stud], STONE.steel);
  b.face([p(0.0078, 0.9115, w), p(0, WEDGE.stud, w), stud], STONE.ridge);
  b.face([p(0.0048, wy - 0.0005, 0.079), p(0, wy - 0.0085, 0.075), p(0, wy - 0.0005, 0.085)], STONE.ridge);

  // The edges that wear bright, and a few scratches on the steel.
  b.moves = MOVES.arms;
  const worn = (from: V2, to: V2, up: number, light = 1.5) => b.line([scaled(from, side), scaled(to, side)], up, 0.0004, light, 0.3);
  worn([at(end).m, end], [k.m, iy], z);
  worn([k.m, iy], [0, iy - 0.0085], z);
  worn([at(head).e, head], [k.e, iy], z, 1.3);
  worn([k.e, iy], [fe, sill], z);
  worn([fe, sill], [0, sill], z);
  for (const [a, c, y0, y1] of [[0.2, 0.9, 0.911, 0.898], [0.75, 0.15, 0.905, 0.889], [0.35, 0.8, 0.893, 0.884]] as const) b.line([scaled([mix(at(y0).m, at(y0).e, a), y0], side), scaled([mix(at(y1).m, at(y1).e, c), y1], side)], z, 0.0003, 0.72, 1);
  b.moves = MOVES.wedge;
  worn([bend - 0.002, WEDGE.fold], [edgeAt(WEDGE.outer, ly) - 0.002, ly], w);
  b.moves = MOVES.none;
}

function foot(b: Build) {
  b.moves = MOVES.arms;
  b.line([[0, ARM.inner[1][1] - 0.004], [0, ARM.outer[1][1] + 0.0005]], RISE.arm + 0.0006, 0.0011, 0.35);
  b.moves = MOVES.none;
}

function rim(b: Build) {
  const z = RISE.rim;
  const [a0, a1] = [-HALF, HALF];
  const bevel = BAND.zigzag[1] + 0.003;
  b.band([BAND.opening, z - 0.007], [bevel, z], a0, a1, STONE.rim);
  b.band([bevel, z], [BAND.rim, z], a0, a1, STONE.rim);
  const [s0, s1] = BAND.slots;
  // Its outer edge, down to the symbols; the opening's wall, what is in front of the event horizon (the rest when nothing fills the gate).
  b.band([BAND.rim, z], [BAND.rim + 0.001, RISE.ring], a0, a1, STONE.edge);
  b.band([BAND.opening, 0], [BAND.opening, z - 0.007], a0, a1, STONE.wall, PART.wall);
  b.band([BAND.opening, -z], [BAND.opening, 0], a0, a1, STONE.wall, PART.wall, 1);
  const [t0, t1] = BAND.tiles;
  b.arc(t0, a0, a1, z, 0.0007, 0.48);
  b.arc(t0 - 0.0014, a0, a1, z, 0.0004, 1.35, 0.5);
  b.arc(s0 - 0.0022, a0, a1, z, 0.0005, 0.6, 0.6);
  for (let i = 0; i < COUNT.tiles; i++) {
    const a = a0 + ((i + 0.5) / COUNT.tiles) * (a1 - a0);
    b.line([polar(t0, a), polar(t1 + 0.002, a)], z, 0.0008, 0.5);
    b.line([polar(t0, a + 0.1 * DEG), polar(t1, a + 0.1 * DEG)], z, 0.0004, 1.3, 0.8);
  }
  // The slots, in runs, a small ring between two runs.
  for (let i = 0; i < COUNT.slots; i++) {
    const a = a0 + ((i + 0.5) / COUNT.slots) * (a1 - a0);
    if (i % 18 === 9) {
      const c = polar((s0 + s1) / 2, a);
      b.line(Array.from({ length: 7 }, (_, j): V2 => [c[0] + 0.0026 * Math.sin((j * Math.PI) / 3), c[1] + 0.0026 * Math.cos((j * Math.PI) / 3)]), z, 0.0008, 0.45, 1);
    } else {
      b.line([polar(s0, a), polar(s1, a)], z, 0.0014, 0.46);
      b.line([polar(s0 + 0.001, a + 0.12 * DEG), polar(s1 - 0.001, a + 0.12 * DEG)], z, 0.0004, 1.3, 1);
    }
  }
  b.arc(bevel, a0, a1, z, 0.0007, 0.55, 0.3);
  // The zigzag on the slope down to the opening.
  const [g0, g1] = BAND.zigzag;
  const zig = [0, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 0];
  b.line(
    zig.map((up, i) => polar(mix(g0, g1 - 0.001, up), a0 + (i / (zig.length - 1)) * (a1 - a0))),
    z - 0.0005,
    0.0009,
    0.48,
    0.3,
  );
}

/** A blade's edges so far along it (degrees): an arc of the ring, then a long point. */
export function bladeEdges(along: number): [number, number] {
  const { inner, outer, sweep, taper } = BLADES;
  const t = Math.max(0, (along - taper) / (sweep - taper));
  const near = inner + 0.024 * Math.max(0, (t - 0.55) / 0.45) ** 2;
  return [near, near + (outer - inner) * (1 - t ** 1.55)];
}

/**
 * A blade of the iris, open, held at the top, going anticlockwise: its face, lit by where it is held (the iris bulges towards the viewer: bright at its
 * top, dark at its foot), its point turned more to the viewer, a thin bright bevel along both edges, and the shadow it casts on the
 * next, deeper towards its point.
 */
export function bladeMesh(): Mesh {
  const b = new Build();
  const { sweep, low, high } = BLADES;
  const steps = 30;
  const alongAt = (i: number) => mix(-3, sweep, i / steps);
  const at = (r: number, i: number, up = 0): V3 => [...polar(r, -alongAt(i) * DEG), mix(low, high, Math.max(0, alongAt(i)) / sweep) + up];
  const leaning = (k: number, a: number): V3 => {
    const [x, y] = polar(k, a * DEG);
    const n = Math.hypot(k, 1);
    return [x / n, y / n, 1 / n];
  };
  // From where it is held (what shows of it, shut, is a little further round) to its point, gently.
  const facing = (i: number): V3 => {
    const t = Math.min(1, Math.max(0, (alongAt(i) - 40) / 34));
    const k = t * t * (3 - 2 * t);
    const [a, c] = [polar(1, -26 * DEG), polar(0.3, 165 * DEG)];
    const [x, y] = [mix(a[0], c[0], k), mix(a[1], c[1], k)];
    const n = Math.hypot(x, y, 1);
    return [x / n, y / n, 1 / n];
  };
  const bevel = 0.0042;
  for (let i = 0; i < steps; i++) {
    const [[n0, f0], [n1, f1]] = [bladeEdges(alongAt(i)), bladeEdges(alongAt(i + 1))];
    const [w0, w1] = [Math.min(bevel, (f0 - n0) / 3), Math.min(bevel, (f1 - n1) / 3)];
    b.plate([at(n0 + w0, i), at(f0 - w0, i), at(f1 - w1, i + 1), at(n1 + w1, i + 1)], [facing(i), facing(i), facing(i + 1), facing(i + 1)], STONE.blade, PART.blade);
    // (Their own way out: from the blade, across it.)
    b.plate([at(n0, i), at(n0 + w0, i), at(n1 + w1, i + 1), at(n1, i + 1)], leaning(-0.9, -alongAt(i + 0.5)), STONE.blade, PART.edge);
    b.plate([at(f0 - w0, i), at(f0, i), at(f1, i + 1), at(f1 - w1, i + 1)], leaning(0.9, -alongAt(i + 0.5)), STONE.blade, PART.edge);
    // (How far it falls is in its way out's third number.)
    const fall = (j: number) => 0.0035 + 0.0065 * Math.max(0, j / steps);
    b.plate([at(n0 - 0.001, i, -0.0005), at(f0 + 0.001, i, -0.0005), at(f1 + 0.001, i + 1, -0.0005), at(n1 - 0.001, i + 1, -0.0005)], [0, 0, fall(i + 0.5)], STONE.deep, PART.cast);
  }
  return b.done();
}

/** How big a sign may be, and how far from the middle it is; its dark edge and its bevel, in its own units. */
export const SIGN = { wide: 0.094, tall: 0.0665, most: 0.00086, at: 0.8595, edge: 3.5, bevel: 1.6 } as const;

/** The symbol ring, the sign of slot 0 at the top; `letters`: each slot's, clockwise. */
export function ringMesh(letters: string): Mesh {
  const b = new Build();
  const step = (2 * Math.PI) / SYMBOLS;
  const random = seededRandom(39, 1);
  const z = RISE.ring;
  for (let i = 0; i < SYMBOLS; i++) {
    const a = i * step;
    b.band([BAND.rim - 0.004, z], [BAND.lip + 0.006, z], a - step / 2, a + step / 2, STONE.ring, PART.panel, i);
    // Straight cuts across the panel.
    for (let j = 0; j < 5; j++) {
      const [u, v] = [random() - 0.5, random() - 0.5];
      b.line([polar(BAND.rim + 0.002, a + u * 0.86 * step), polar(BAND.lip, a + v * 0.86 * step)], z + 0.0002, 0.0004, 0.74, 0.4);
    }
    // Three ridges between two panels.
    const edge = a + step / 2;
    const turned = (x: number, r: number, up: number): V3 => {
      const [s, c] = [Math.sin(edge), Math.cos(edge)];
      return [x * c + r * s, r * c - x * s, up];
    };
    for (const x of [-0.0044, 0, 0.0044]) {
      const [r0, r1, half, lean] = [BAND.rim + 0.003, BAND.lip + 0.003, 0.0012, 0.0008];
      const across: V3 = [Math.cos(edge), -Math.sin(edge), 0];
      const away: V3 = [-across[0], -across[1], 0];
      b.face([turned(x - half, r0, RISE.ridge), turned(x + half, r0, RISE.ridge), turned(x + half, r1, RISE.ridge), turned(x - half, r1, RISE.ridge)], STONE.ridge);
      b.face([turned(x - half, r0, RISE.ridge), turned(x - half, r1, RISE.ridge), turned(x - half - lean, r1, z), turned(x - half - lean, r0, z)], STONE.frame, PART.stone, 0, away);
      b.face([turned(x + half, r0, RISE.ridge), turned(x + half, r1, RISE.ridge), turned(x + half + lean, r1, z), turned(x + half + lean, r0, z)], STONE.frame, PART.stone, 0, across);
    }
    for (const x of [-0.0074, 0.0074]) b.line([turned(x, BAND.rim + 0.002, 0), turned(x, BAND.lip, 0)].map(([u, v]): V2 => [u, v]), z + 0.0002, 0.0008, 0.5);
    sign(b, letters[i]!, a);
  }
  return b.done();
}

/** A raised sign: the shade round it, its bevels, its top (strokes that cross melt together: each hides the others' bevels). */
function sign(b: Build, letter: string, a: number) {
  const box = signBox(letter);
  const k = Math.min(SIGN.most, SIGN.wide / box.w, SIGN.tall / box.h);
  const [s, c] = [Math.sin(a), Math.cos(a)];
  const at = ([x, y]: V2, up: number): V3 => {
    const [u, r] = [(x - box.x - box.w / 2) * k, SIGN.at - (y - box.y - box.h / 2) * k];
    return [u * c + r * s, r * c - u * s, up];
  };
  const tops = piecesOf(letter, 0, true);
  const feet = piecesOf(letter, SIGN.bevel, true);
  const shade = piecesOf(letter, SIGN.edge, true);
  tops.forEach((t, n) => {
    const f = feet[n]!;
    const e = shade[n]!;
    const many = t.left.length;
    const quad = (p: V2, q: V2, u: V2, v: V2, up: number, low: number, color: Rgb, part: Part, to?: V3) => b.face([at(p, up), at(q, up), at(u, low), at(v, low)], color, part, 0, to);
    for (let i = 0; i < (t.loop ? many : many - 1); i++) {
      const j = (i + 1) % many;
      // (A block's two sides meet in one point at its end: a triangle.)
      quad(e.left[i]!, e.left[j]!, e.right[j]!, e.right[i]!, RISE.ring + 0.0007, RISE.ring + 0.0007, STONE.deep, PART.under);
      quad(t.left[i]!, t.left[j]!, t.right[j]!, t.right[i]!, RISE.symbol, RISE.symbol, STONE.sign, PART.stone);
      for (const part of ['left', 'right'] as const) quad(t[part][i]!, t[part][j]!, f[part][j]!, f[part][i]!, RISE.symbol, RISE.ring + 0.001, STONE.frame, PART.stone);
    }
    if (!t.loop) for (const i of [0, many - 1]) quad(t.left[i]!, t.right[i]!, f.right[i]!, f.left[i]!, RISE.symbol, RISE.ring + 0.001, STONE.frame, PART.stone);
  });
}
