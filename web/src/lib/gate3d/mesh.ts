// Our own gate's faces and engraved lines (docs/GATE_PLAN.md), from its measures (layout.ts): a ninth of the frame and the inner rim with
// its chevron, drawn nine times round, and the symbol ring, which turns. Only what shows from in front; its back is made of some of the same pieces
// (src/tuner/models/gateBack.ts). In radii. Pure.
import { seededRandom } from '@stargate/shared/random';
import { FRAME_CUTS, PLATES, RING_CUTS, SHOULDER_CUTS } from './carving.ts';
import { ARM, BAND, BLADES, CHEVRONS, COLLAR, CORNER_CUT, COUNT, CUT, DEG, INSIDE, RISE, RUNS, SCREWS, SHOULDER, STEP, SYMBOLS, WEDGE, ZIGZAG, frameAt, mazeAt, polar, rimAt, ringAt, slopeAt, tileAt } from './layout.ts';
import { ringArea, triangulate } from '../triangulate.ts';
import { grown, signOf, type Edge as SignEdge } from './signs.ts';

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
/** Numbers an engraved line: from, to (x, y), how high, half its width, how light it is against the stone, how fine (1: only where the gate is big enough for it), how high its far end. */
export const LINE = 9;
/** Added to how light a line is: a groove's far side, drawn just past it, on the side the light falls on. */
export const LIT = 10;

/** The show's stone, cool and dark; the chevrons' paler steel; what lies deep. */
export const STONE = {
  frame: [0.478, 0.505, 0.552],
  edge: [0.54, 0.567, 0.612],
  ring: [0.45, 0.477, 0.524],
  sign: [0.6, 0.628, 0.664],
  ridge: [0.61, 0.638, 0.668],
  rim: [0.505, 0.537, 0.574],
  wall: [0.43, 0.458, 0.495],
  deep: [0.165, 0.176, 0.195],
  steel: [0.588, 0.613, 0.655],
  dark: [0.36, 0.383, 0.415],
  plate: [0.46, 0.486, 0.532],
  floor: [0.437, 0.462, 0.505],
  slate: [0.44, 0.455, 0.54],
  blade: [0.5, 0.515, 0.555],
  glass: [0.43, 0.2, 0.17],
  slat: [0.37, 0.225, 0.2],
} as const satisfies Record<string, Rgb>;

export type Mesh = { corners: Float32Array; triangles: Uint16Array; lines: Float32Array; count: number };

export class Build {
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
  plate(points: readonly V3[], out: V3 | readonly V3[], color: Rgb, part: Part, seed = 0) {
    const each = (i: number): V3 => (typeof out[0] === 'number' ? (out as V3) : (out as readonly V3[])[i]!);
    const ids = points.map((p, i) => this.corner(p, each(i), color, part, seed));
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

  /** A line through some places, at a height, or each at its own (along a curve, half its width is made negative: its pieces then don't overlap, which would show). */
  line(points: readonly (V2 | V3)[], z: number, half: number, light: number, fine = 0) {
    for (let i = 1; i < points.length; i++) {
      const [[x0, y0, z0 = z], [x1, y1, z1 = z]] = [points[i - 1]!, points[i]!];
      this.lines.push(x0, y0, x1, y1, z0, half, light, fine + 2 * this.moves, z1);
    }
  }

  /** A groove, dark, its far side catching the light. */
  groove(points: readonly (V2 | V3)[], z: number, half: number, light: number, fine = 0, lit = 1.3) {
    this.line(points, z, half, light, fine);
    this.line(points, z, Math.sign(half) * 0.00045, LIT + lit, Math.min(1, fine + 0.4));
  }

  /** A line along an arc. */
  arc(r: number, a0: number, a1: number, z: number, half: number, light: number, fine = 0) {
    const steps = Math.max(1, Math.ceil((a1 - a0) / (2.5 * DEG)));
    this.line(Array.from({ length: steps + 1 }, (_, i) => polar(r, a0 + ((a1 - a0) * i) / steps)), z, -half, light, fine);
  }

  done(): Mesh {
    return { corners: new Float32Array(this.corners), triangles: new Uint16Array(this.triangles), lines: new Float32Array(this.lines), count: this.lines.length / LINE };
  }
}

const mix = (a: number, b: number, k: number) => a + (b - a) * k;
/** A straight edge: two places, (x, y) and what else is known of them. */
type Edge = readonly [readonly [number, number, ...number[]], readonly [number, number, ...number[]]];
/** The x of a straight edge at a height. */
const edgeAt = ([[x0, y0], [x1, y1]]: Edge, y: number) => mix(x0, x1, (y - y0) / (y1 - y0));
/** The place on it there, as high as it is. */
const on = ([a, b]: readonly [V3, V3], y: number): V3 => {
  const k = (y - a[1]) / (b[1] - a[1]);
  return [mix(a[0], b[0], k), y, mix(a[2], b[2], k)];
};
/** The angle at which the frame's cut crosses a circle. */
export function cutAngle(r: number): number {
  let y = r;
  for (let i = 0; i < 12; i++) y = Math.sqrt(r * r - edgeAt(CUT, y) ** 2);
  return Math.atan2(edgeAt(CUT, y), y);
}

const HALF = Math.PI / CHEVRONS;

/** A chevron's ninth of the frame and of the inner rim. */
export function sectorMesh(): Mesh {
  const b = new Build();
  for (const side of [-1, 1] as const) {
    frame(b, side);
    scales(b, side);
    shoulder(b, side);
    maze(b, side);
    arm(b, side);
    wedge(b, side);
  }
  foot(b);
  rim(b);
  inside(b);
  return b.done();
}

const scaled = ([x, y]: readonly [number, number, ...number[]], side: 1 | -1): [number, number] => [x * side, y];
/** Where the frame's bands end and the slope of its scales begins. */
const STEP_AT = BAND.scales[1] + 0.0006;
/** The same place on one side of the chevron or the other, so much nearer the viewer. */
const mirrored = ([x, y, z]: V3, side: 1 | -1, up = 0): V3 => [x * side, y, z + up];
/** A place on a slope, so high over it. */
const laid = ([x, y]: V2, slope: (r: number) => number, up = 0): V3 => [x, y, slope(Math.hypot(x, y)) + up];
/** A straight cut over a slope, from place to place, in short pieces. */
const straight = (from: V2, to: V2, slope: (r: number) => number): V3[] => {
  const steps = Math.max(1, Math.ceil(Math.hypot(to[0] - from[0], to[1] - from[1]) / 0.03));
  return Array.from({ length: steps + 1 }, (_, i): V3 => laid([mix(from[0], to[0], i / steps), mix(from[1], to[1], i / steps)], slope, 0.0002));
};
/** Between two angles on one side of the chevron, in order. */
const sided = (side: 1 | -1, a0: number, a1: number): [number, number] => (side > 0 ? [a0, a1] : [-a1, -a0]);
const ring = ([x, y]: V2, r: number, steps = 12): V2[] => Array.from({ length: steps + 1 }, (_, i): V2 => [x + r * Math.sin((i * 2 * Math.PI) / steps), y + r * Math.cos((i * 2 * Math.PI) / steps)]);

/** A scale's crest, across and up: from its top left, level, down to its foot's right, level again. */
const CREST: readonly V2[] = [[0.2, 0.965], [0.38, 0.79], [0.54, 0.5], [0.7, 0.2], [0.85, 0.04]];
/**
 * A scale between its corners (left and right at its top, then at its foot), parted by its crest: one half looks up and right, the other down
 * and left. (One after the other, the rope one sees on the show's gate.)
 */
function scale(b: Build, [tl, tr, br, bl]: readonly [V3, V3, V3, V3], up: number, color: Rgb) {
  const crest = CREST.map(([u, v]): V3 => {
    const at = (i: 0 | 1 | 2) => mix(mix(bl[i], br[i], u), mix(tl[i], tr[i], u), v);
    return [at(0), at(1), at(2) + up * Math.sin(Math.PI * u) ** 0.6];
  });
  b.face([tr, br, ...[...crest].reverse(), tl], color);
  b.face([bl, tl, ...crest, br], color);
  b.line([tl, ...crest], 0, -0.0004, 1.4, 0.2);
}

/** The frame's bands beside a chevron (`back`: the gate's back's). */
export function frame(b: Build, side: 1 | -1, back = false) {
  const [l0, l1] = BAND.leaves;
  const step = STEP_AT;
  const top = BAND.outer - 0.0015;
  const from = CORNER_CUT.to * DEG;
  // Its plain edge's way out, at an angle.
  const [falls, wide] = [frameAt(top) - frameAt(l1), top - l1];
  const size = Math.hypot(falls, wide);
  const out = (a: number): V3 => [(-falls * Math.sin(a)) / size, (-falls * Math.cos(a)) / size, wide / size];
  const place = (r: number, a: number): V3 => [...polar(r, a), frameAt(r)];
  // Its bands: a plain edge, the comb's, a plain one; (the cut leans: what a band leaves beside it).
  b.band([l1, frameAt(l1)], [top, frameAt(top)], ...sided(side, from, HALF), STONE.edge, PART.frame, side);
  for (const [r0, r1, color] of [[l0, l1, STONE.frame], [step, l0, STONE.edge]] as const) {
    b.band([r0, frameAt(r0)], [r1, frameAt(r1)], ...sided(side, cutAngle(r1), HALF), color, PART.frame, side);
    b.face([place(r0, side * cutAngle(r0)), place(r0, side * cutAngle(r1)), place(r1, side * cutAngle(r1))], color, PART.frame, side);
  }
  // (Its corner by the chevron, cut straight.)
  const corner = (a: number) => Math.min(top, CORNER_CUT.y / Math.cos(a));
  const first = cutAngle(l1);
  const last = Math.atan2(CUT[0][0], CUT[0][1]);
  b.plate([place(l1, side * first), place(corner(last), side * last), place(l1, side * last)], out(side * last), STONE.edge, PART.frame, side);
  for (let i = 0; i < 3; i++) {
    const [a0, a1] = [side * mix(last, from, i / 3), side * mix(last, from, (i + 1) / 3)];
    b.plate([place(l1, a0), place(corner(a0), a0), place(corner(a1), a1), place(l1, a1)], [out(a0), out(a0), out(a1), out(a1)], STONE.edge, PART.frame, side);
  }
  const over = ([x, y, z]: V3): V3 => [x, y + 0.0035, z - 0.003];
  const [c0, c1] = [place(corner(last), side * last), place(corner(from), side * from)];
  b.face([c0, c1, over(c1), over(c0)], STONE.edge, PART.stone, 0, [0, 1, 1]);
  const round = (r: number, half: number, light: number, fine = 0) => b.arc(r, ...sided(side, cutAngle(r), HALF), frameAt(Math.max(r, step)), half, light, fine);
  // Its outer edge, rounded in two; past it, the collar's first plates, seen on end; what is behind the cut corner, dark.
  b.band([top, frameAt(top)], [BAND.outer + 0.002, RISE.edge - 0.003], ...sided(side, from, HALF), STONE.edge);
  b.band([BAND.outer + 0.002, RISE.edge - 0.003], [BAND.outer + 0.004, RISE.edge - 0.011], ...sided(side, from, HALF), STONE.frame);
  b.face([[0.05 * side, 0.98, 0.044], [0.2 * side, 0.965, 0.044], [0.2 * side, 0.992, 0.044], [0.05 * side, 1.004, 0.044]], STONE.deep);
  const random = seededRandom(back ? 18 : 17, side > 0 ? 2 : 3);
  for (let a = 12.5; a < 20; ) {
    const next = Math.min(20, a + 0.25 + 0.6 * random());
    const high = COLLAR.floor + (random() < 0.3 ? 0 : 0.0012 + 0.0028 * random());
    const at = (r: number, angle: number, z: number = COLLAR.wide): V3 => [...scaled(polar(r, angle * DEG), side), z];
    b.face([at(BAND.outer, a), at(high, a), at(high, next), at(BAND.outer, next)], STONE.wall);
    b.face([at(high, a), at(high, next), at(high, next, COLLAR.wide - 0.006), at(high, a, COLLAR.wide - 0.006)], STONE.wall, PART.stone, 0, [0, 1, 0]);
    a = next;
  }
  // The grooves round the comb and over the scales, each with its lit edge.
  for (const r of [l0, l1, step + 0.0004]) {
    round(r, 0.0006, 0.42);
    round(r, 0.00045, LIT + 1.3, 0.4);
  }
  comb(b, side);
  // The screws in its edge, the holes in its plain band, the straight cuts.
  for (const a of side > 0 ? SCREWS.after : SCREWS.before) {
    const c = scaled(polar(SCREWS.at, a * DEG), side);
    for (const [r, steps, half, fine] of [[0.0043, 14, 0.0006, 0.3], [0.0021, 10, 0.0006, 0.5]] as const) b.groove(ring(c, r, steps).map((q) => laid(q, frameAt, 0.0003)), 0, -half, 0.42, fine);
  }
  for (const a of side > 0 ? [6.2, 12.6] : [11.2, 17.4]) b.line(ring(scaled(polar(0.933, a * DEG), side), 0.0007, 6).map((q) => laid(q, frameAt)), 0, 0.0007, 0.35, 0.5);
  for (const [a0, r0, a1, r1] of FRAME_CUTS) if (a0 * side > 0) b.groove(straight(polar(r0, a0 * DEG), polar(r1, a1 * DEG), frameAt), 0, -0.00045, 0.5, 0.2, 1.25);
}

/** The slope from the frame down to the symbols: a step, its scales, its lip, the wall under it. */
function scales(b: Build, side: 1 | -1) {
  const [s0, s1] = BAND.scales;
  // (The cut leans: what a band leaves beside it.)
  const band = (at0: V2, at1: V2, color: Rgb, part: Part = PART.stone) => {
    const [a0, a1] = [side * cutAngle(at0[0]), side * cutAngle(at1[0])];
    b.band(at0, at1, ...sided(side, cutAngle(at1[0]), HALF), color, part);
    if (at1[0] - at0[0] > 0.0002) b.face([[...polar(at0[0], a0), at0[1]], [...polar(at0[0], a1), at0[1]], [...polar(at1[0], a1), at1[1]]], color, part);
  };
  band([s1, slopeAt(s1)], [STEP_AT, frameAt(STEP_AT)], STONE.ridge);
  band([s0, slopeAt(s0) - 0.0012], [s1, slopeAt(s1) - 0.0012], STONE.deep);
  band([BAND.lip, RISE.lip], [s0, slopeAt(s0)], STONE.ridge);
  band([BAND.lip, ringAt(BAND.lip) - 0.002], [BAND.lip, RISE.lip], STONE.wall, PART.wall);
  // (One scale halfway to the next chevron, whole; the last, cut off beside the maze.)
  for (let i = side > 0 ? 0 : 1; i < 8; i++) {
    const a = side * (20 - i * STEP.scales);
    const at = (r: number, way: number): V3 => {
      const angle = (a + way * (STEP.scales / 2 - 0.13)) * DEG;
      return [...polar(r, side * Math.max(side * angle, cutAngle(r) + 0.0008)), slopeAt(r)];
    };
    scale(b, [at(s1 - 0.0004, -1), at(s1 - 0.0004, 1), at(s0 + 0.0004, 1), at(s0 + 0.0004, -1)], 0.0042, STONE.ridge);
    // The rib past it, between two grooves (the middle one's is the next ninth's).
    if (i === 0) continue;
    const rib = (a + side * (STEP.scales / 2)) * DEG;
    for (const [off, half, light] of [[-0.0012, 0.0004, 0.5], [0.0012, 0.0004, 0.5], [0, 0.0006, 1.4]] as const) b.line([laid(polar(s0, rib + off), slopeAt, 0.0012), laid(polar(s1, rib + off), slopeAt, 0.0012)], 0, half, light);
  }
}

/** The comb: a bar between two arches, one down to each arch's top and on to the little one's inside it; each a groove with its lit edge. */
function comb(b: Build, side: 1 | -1) {
  const [l0, l1] = BAND.leaves;
  const outer: readonly V2[] = [[0.452, 0], [0.442, 0.16], [0.405, 0.34], [0.325, 0.49], [0.2, 0.6], [0.085, 0.665], [0, 0.69]];
  const inner: readonly V2[] = [[0.3, 0], [0.288, 0.11], [0.225, 0.22], [0.11, 0.295], [0, 0.315]];
  for (let i = side > 0 ? 0 : 1; i < 14; i++) {
    const a = side * (20 - i * STEP.arches);
    const at = ([across, up]: V2): V2 => polar(mix(l0 + 0.0008, l1 - 0.0008, up), (a + across * STEP.arches) * DEG);
    // (Beside the frame's cut, as much of each as it leaves.)
    const whole = i < 12;
    const there = ([x, y]: V2) => whole || Math.atan2(Math.abs(x), y) > cutAngle(Math.hypot(x, y)) + 0.0012;
    const groove = (points: readonly V2[], half: number, light: number, fine: number) => {
      const places = points.map(at);
      for (let k = 1; k < places.length; k++) {
        const ends: [V2, V2] = [places[k - 1]!, places[k]!];
        const kept = ends.map(there);
        if (!kept[0] && !kept[1]) continue;
        if (kept[0] !== kept[1]) {
          let [inside, outside] = kept[0] ? ends : [ends[1], ends[0]];
          for (let n = 0; n < 10; n++) {
            const between: V2 = [(inside[0] + outside[0]) / 2, (inside[1] + outside[1]) / 2];
            if (there(between)) inside = between;
            else outside = between;
          }
          ends[kept[0] ? 1 : 0] = inside;
        }
        b.groove(ends.map((q) => laid(q, frameAt, 0.0002)), 0, half, light, fine);
      }
    };
    for (const s of [-1, 1]) {
      groove(outer.map(([x, y]): V2 => [s * x, y]), -0.00058, 0.4, 0);
      groove(inner.map(([x, y]): V2 => [s * x, y]), -0.00052, 0.44, 0.3);
    }
    for (const x of [0, 0.5]) groove([[x, 1], [x, x ? 0 : 0.315]], 0.00055, 0.4, 0);
  }
}

/** How far along a shoulder its back edge bends, from its front edge's end by the chevron. */
const BEND = (SHOULDER.back[1][0] - SHOULDER.low[0]) / (SHOULDER.tip[0] - SHOULDER.low[0]);
/** The shoulder beside the chevron: its face, leaning back over the gate's edge, the corner cut off it towards the wedge, the wall under its straight front edge, cut back at its tip. */
export function shoulder(b: Build, side: 1 | -1) {
  const { low, tip, back, top, corner, end } = SHOULDER;
  const p = (at: V3, up = 0) => mirrored(at, side, up);
  const deep = ([x, y]: V3, z = 0.035): V3 => [x * side, y, z];
  b.face([p(low), p(tip), p(back[0]), p(back[1]), p(top)], STONE.edge);
  b.face([p(low), p(top), p(corner), p(end)], STONE.ridge, PART.stone, 0, [-side, 0.4, 1]);
  b.face([p(end), p(corner), deep(corner), deep(end)], STONE.deep, PART.stone, 0, [-side, 0, 0]);
  b.face([p(low), p(tip), deep(tip), deep(low)], STONE.dark, PART.stone, 0, [0, -1, 0]);
  b.face([p(low), p(end), deep(end), deep(low)], STONE.dark, PART.stone, 0, [0, -1, 0]);
  // Between its end and the wedge, further back: the collar's plain end.
  b.face(([[0.0525, 1], [0.0525, 1.0133], [0.0625, 1.0133], [0.0625, 1]] as const).map(([x, y]): V3 => [x * side, y, 0.0214]), STONE.dark);
  // Its worn edges; the cuts across it.
  b.line([p(low), p(tip)], 0, 0.0005, 1.45, 0.2);
  b.line([p(low), p(top)], 0, 0.0004, 1.35, 0.4);
  const across = (t: number, up: number): V3 => p([mix(low[0], tip[0], t), mix(mix(low[1], tip[1], t), t < BEND ? mix(top[1], back[1][1], t / BEND) : mix(back[1][1], tip[1], ((t - BEND) / (1 - BEND)) ** 1.25), up), mix(low[2], tip[2], t) + 0.0004]);
  (side > 0 ? SHOULDER_CUTS.right : SHOULDER_CUTS.left).forEach(([t0, u0, t1, u1], i) => {
    b.groove([across(t0, u0), across(t1, u1)], 0, 0.00045, 0.5, 0.2, 1.25);
    if (i === 0) b.line([across(t0, u0), p([mix(end[0], corner[0], 0.75), mix(end[1], corner[1], 0.75), mix(end[2], corner[2], 0.75) + 0.0006])], 0, -0.00045, 0.5, 0.2);
  });
}

/** What lies sunk beside the V, between it and the frame's cut: the maze. */
function maze(b: Build, side: 1 | -1) {
  const p = (x: number, y: number, up = 0): V3 => [x * side, y, mazeAt(y) + up];
  const [[cx, cy], [dx, dy]] = CUT;
  // (It goes on a little under the V, up to the shoulder; what is further under them is dark.)
  const under = 0.007;
  const [vx, wx] = [edgeAt(ARM.outer, cy) - under, edgeAt(ARM.outer, dy) - under];
  const end = dy + 0.004;
  b.face([[0, 1.002, 0.048], [0.054 * side, 1.0005, 0.048], p(vx + 0.002, cy, -0.003), p(wx + 0.001, dy, -0.001), p(0, end, -0.001)], STONE.deep);
  b.face([p(vx, cy), p(vx, SHOULDER.low[1]), p(cx + 0.003, SHOULDER.low[1]), p(cx, cy), p(dx, dy), p(wx, dy)], STONE.floor);
  // The frame's end over it; its own, over the symbols.
  const profile = [[BAND.outer - 0.006, frameAt], [BAND.leaves[1], frameAt], [0.963, frameAt], [BAND.leaves[0], frameAt], [BAND.scales[1] + 0.0006, frameAt], [BAND.scales[1], slopeAt], [BAND.lip, slopeAt]] as const;
  const edge = profile.map(([r, slope]): V3 => [...polar(r, side * cutAngle(r)), slope(r)]);
  // (The wall between leans, most of all halfway down, left of the chevron more than right of it.)
  const foot = edge.map(([x, y]): V3 => p(side * x - 0.001 - (side > 0 ? 0.0015 : 0.0055) * Math.sin((Math.PI * (cy - y)) / (cy - dy)), y));
  edge.slice(1).forEach((q, i) => b.face([edge[i]!, q, foot[i + 1]!, foot[i]!], STONE.dark, PART.stone, 0, [-side, 0, 0]));
  b.face([p(0, end), p(dx, dy), [dx * side, dy, 0.028], [0, end, 0.028]], STONE.deep, PART.stone, 0, [0, -1, 0]);
  b.line(edge, 0, 0.0005, 1.4, 0.2);
  plates(b, side > 0 ? PLATES.right : PLATES.left, mazeAt);
}

/** How high a plate stands over what it is on: 3 mm. */
const PLATE = 0.0009;
/** Flat plates standing out of a floor (carving.ts): one high, or two. `flip`: the other way round. */
export function plates(b: Build, list: readonly (readonly number[])[], floor: (y: number) => number, flip: 1 | -1 = 1) {
  for (const [level = 1, ...xy] of list) {
    const edge = { hole: false, at: Array.from({ length: xy.length / 2 }, (_, i): V2 => [(flip * xy[2 * i]!) / 10000, xy[2 * i + 1]! / 10000]) };
    raise(b, [edge], ([x, y], up) => [x, y, floor(y) + up], { low: (level - 1) * PLATE, high: level * PLATE, fine: 0.0003, bevel: 0.0001, edge: 0.0002 }, STONE.plate);
  }
}

/** Half of the V: a slab over the ring, leaning as the gate does, its broad side falling away outwards from a ridge, the other down to the wedge; its slats, a lamp between two (none on the gate's back). */
export function arm(b: Build, side: 1 | -1, lamps = true) {
  b.moves = MOVES.arms;
  const { outer, ridge, inner } = ARM;
  // Across it at a height: its outer edge, its ridge, its inner edge, so much sunk.
  const across = (y: number, low = 0, more = 0) => {
    const [o, m, i] = [on(outer, y), on(ridge, y), on(inner, y)];
    return { o: mirrored([o[0] + more, y, o[2] - low], side), m: mirrored([m[0], y, m[2] - low], side), i: mirrored([i[0] - more, y, i[2] - low], side) };
  };
  // (Its own thickness: more at its head.)
  const under = ([x, y, z]: V3, thick = 0.003 + 0.035 * (y - outer[1][1])): V3 => [x, y, z - thick];
  const walls = (o0: V3, o1: V3, i0: V3, i1: V3, color: Rgb) => {
    b.face([o0, o1, under(o1), under(o0)], color, PART.stone, 0, [side, -0.5, 0]);
    b.face([i0, i1, under(i1, 0.012), under(i0, 0.012)], STONE.deep, PART.stone, 0, [-side, 0, 0]);
  };
  const worn = (points: readonly V3[], light = 1.45) => b.line(points, 0, 0.00045, light, 0.2);
  const piece = (y0: number, y1: number, lamp: boolean) => {
    const [u, d] = [across(y0, lamp ? 0.0014 : 0, lamp ? 0 : 0.0004), across(y1, lamp ? 0.0014 : 0, lamp ? 0 : 0.0004)];
    const [color, part] = !lamp ? ([STONE.steel, PART.stone] as const) : lamps ? ([STONE.slat, PART.slat] as const) : ([STONE.frame, PART.stone] as const);
    b.face([u.o, u.m, d.m, d.o], color, part, side);
    b.face([u.m, u.i, d.i, d.m], color, part, side);
    walls(u.o, d.o, u.i, d.i, lamp ? STONE.deep : STONE.dark);
    if (lamp) return;
    worn([u.m, d.m], 1.35);
    // (A slat's own thickness, over the lamp below it.)
    b.face([d.o, d.m, under(d.m, 0.0015), under(d.o, 0.0015)], STONE.deep, PART.stone, 0, [0, -1, 0]);
    b.face([d.m, d.i, under(d.i, 0.0015), under(d.m, 0.0015)], STONE.deep, PART.stone, 0, [0, -1, 0]);
  };
  const [head, end] = [outer[0][1], ARM.lamps];
  const slat = (head - end) / ARM.slats;
  for (let i = 0; i < ARM.slats; i++) {
    const y = head - i * slat;
    piece(y, y - slat / 2, false);
    piece(y - slat / 2, y - slat, true);
  }
  // Solid from there to its foot; its foot, half of it: its face falling away to the edge, a slope up from the wedge.
  const u = across(end);
  const [o, m, i] = [mirrored(outer[1], side), mirrored(ridge[1], side), mirrored(inner[1], side)];
  const middle = ([, y, z]: V3): V3 => [0, y, z];
  b.face([u.o, u.m, m, o], STONE.steel);
  b.face([u.m, u.i, i, m], STONE.steel);
  b.face([m, o, middle(o), middle(m)], STONE.steel);
  b.face([i, m, middle(m), middle(i)], STONE.steel);
  walls(u.o, o, u.i, i, STONE.dark);
  b.face([o, middle(o), under(middle(o)), under(o)], STONE.dark, PART.stone, 0, [0, -1, 0]);
  // The edges that wear bright; a few scratches.
  worn([u.m, m, middle(m)], 1.35);
  worn([m, o], 1.3);
  worn([u.o, o, middle(o)]);
  const scratch = (k: number, y: number): V3 => {
    const { o: a, m: c } = across(y);
    return [mix(c[0], a[0], k), y, mix(c[2], a[2], k)];
  };
  for (const [k0, k1, y0, y1] of side > 0 ? ([[0.2, 0.9, 0.925, 0.912], [0.45, 0.8, 0.906, 0.898]] as const) : ([[0.8, 0.3, 0.916, 0.903]] as const)) b.line([scratch(k0, y0), scratch(k1, y1)], 0, 0.0003, 0.72, 1);
  b.moves = MOVES.none;
}

/** Half of the wedge: a deep block, a broad rail each side of the big lamp, level then sloping in to it, folded back over the gate's edge; the stud in the hollow at its crook, the spike under it. `under`: how high what it stands on is. */
export function wedge(b: Build, side: 1 | -1, lamps = true, under: (y: number) => number = mazeAt) {
  b.moves = MOVES.wedge;
  const p = (at: V3) => mirrored(at, side);
  const middle = ([, y, z]: V3, up = 0): V3 => [0, y, z + up];
  const floor = ([x, y]: V3): V3 => [x, y, under(y)];
  const [glass, shines] = lamps ? ([STONE.glass, PART.lamp] as const) : ([STONE.frame, PART.stone] as const);
  const [top, fold, end] = [p(WEDGE.outer[0]), p(WEDGE.outer[1]), p(WEDGE.outer[2])];
  const [glassTop, glassFold, glassEnd] = [p(WEDGE.lamp[0]), p(WEDGE.lamp[1]), p(WEDGE.lamp[2])];
  const hollow = p(WEDGE.hollow);
  // Where a rail begins to slope in to the lamp.
  const turn = ([gx, gy]: V3, [ox, oy, oz]: V3): V3 => [mix(gx, ox, 0.3), mix(gy, oy, 0.3), oz];
  const [turnTop, turnFold] = [turn(glassTop, top), turn(glassFold, fold)];
  b.face([top, turnTop, turnFold, fold], STONE.steel);
  b.face([fold, turnFold, hollow, end], STONE.steel);
  b.face([hollow, end, middle(end), middle(hollow)], STONE.steel);
  b.face([turnTop, glassTop, glassFold, turnFold], STONE.steel, PART.stone, 0, [-side, 0, 1]);
  b.face([turnFold, glassFold, glassEnd, hollow], STONE.steel, PART.stone, 0, [-side, 0, 1]);
  b.face([hollow, glassEnd, middle(glassEnd, -0.002), middle(hollow, -0.003)], STONE.dark, PART.stone, 0, [0, 1, 1]);
  b.face([middle(glassTop), glassTop, glassFold, middle(glassFold)], glass, shines);
  b.face([middle(glassFold), glassFold, glassEnd, middle(glassEnd)], glass, shines, 1);
  for (const [a, c] of [[top, fold], [fold, end]] as const) b.face([a, c, floor(c), floor(a)], STONE.dark, PART.stone, 0, [side, -0.3, 0]);
  b.face([end, middle(end), floor(middle(end)), floor(end)], STONE.dark, PART.stone, 0, [0, -1, 0]);
  // The stud, an arrowhead from the lamp's foot to its tip; the spike, the same, on the wall under it.
  const [peak, tip] = [p([0, 0.9345, 0.0715]), p([0, 0.921, 0.0655])];
  b.face([peak, p([0.0088, 0.9355, 0.065]), p([0.0075, 0.927, 0.065]), tip], STONE.slate);
  b.face([peak, p([0.0088, 0.9355, 0.065]), p([0, 0.937, 0.065])], STONE.ridge, PART.stone, 0, [0, 1, 0.3]);
  b.face([p([0, 0.91, 0.0605]), p([0.0065, 0.91, 0.053]), p([0, 0.8985, 0.053])], STONE.slate);
  // The edges that wear bright.
  const worn = (points: readonly V3[], light = 1.45) => b.line(points, 0, 0.00045, light, 0.2);
  worn([turnTop, turnFold, hollow, middle(hollow)]);
  worn([top, fold, end, middle(end)], 1.35);
  worn([fold, turnFold], 1.3);
  b.moves = MOVES.none;
}

/** The notch down the V's foot, dark, its far side lit. */
export function foot(b: Build) {
  b.moves = MOVES.arms;
  const [, y0, z0] = ARM.ridge[1];
  const [, y1, z1] = ARM.outer[1];
  b.line([[-0.0005, y0 + 0.002, z0 - 0.002], [-0.0005, y0, z0], [-0.0005, y1, z1]], 0, 0.0014, 0.3);
  b.line([[0.0013, y0, z0], [0.0013, y1, z1]], 0, 0.0005, 1.5);
  b.moves = MOVES.none;
}

/** The inner rim (`at`: how high it is, so far out), the small scales on its outer slope but on the gate's back. */
export function rim(b: Build, at: (r: number) => number = rimAt, back = false) {
  const [a0, a1] = [-HALF, HALF];
  const [t0, t1] = BAND.tiles;
  const place = (r: number, a: number): V3 => laid(polar(r, a), at);
  b.band([BAND.opening, at(BAND.opening)], [t0, at(t0)], a0, a1, STONE.rim);
  b.arc(BAND.opening + 0.0006, a0, a1, at(BAND.opening), 0.0005, 1.35, 0.2);
  // Its outer slope, down to the symbols: small scales, a groove between two.
  if (!back) {
    b.band([t0, tileAt(t0) - 0.0006], [BAND.rim, tileAt(BAND.rim) - 0.0006], a0, a1, STONE.dark);
    b.band([t1, tileAt(t1)], [BAND.rim, tileAt(BAND.rim)], a0, a1, STONE.ridge);
    b.arc(BAND.rim + 0.0004, a0, a1, ringAt(BAND.rim), 0.0005, 0.5);
  }
  const tile = (2 * HALF) / COUNT.tiles;
  for (let i = 0; !back && i < COUNT.tiles; i++) {
    const a = a0 + (i + 0.5) * tile;
    const own = (r: number, way: number): V3 => laid(polar(r, a + way * 0.45 * tile), tileAt);
    scale(b, [own(t1, -1), own(t1, 1), own(t0 + 0.0004, 1), own(t0 + 0.0004, -1)], 0.0026, STONE.rim);
    b.line([laid(polar(t0, a + tile / 2), tileAt), laid(polar(t1, a + tile / 2), tileAt)], 0, 0.0008, 0.35);
  }
  b.arc(t0, a0, a1, at(t0), 0.0006, 0.5);
  b.arc(t0 - 0.0012, a0, a1, at(t0), 0.0004, 1.35, 0.4);
  // The slots, hollow, each in its outline, its foot catching the light; the screws between two runs. From the seam under the chevron, anticlockwise.
  const [s0, s1] = BAND.slots;
  const pitch = (2 * HALF) / COUNT.slots;
  let n = 0;
  for (const [slots, gaps] of RUNS) {
    for (let i = 0; i < slots; i++, n++) {
      const a = -(n + 0.5) * pitch;
      const on = (across: number, r: number): V3 => place(r, a + across * pitch);
      const end = 0.0034;
      const cap = (r: number, way: 1 | -1): V3[] => [0, 1, 2, 3, 4].map((k) => on(-way * 0.44 * Math.cos((k * Math.PI) / 4), r + way * end * Math.sin((k * Math.PI) / 4)));
      b.line([...cap(s1 - end, 1), ...cap(s0 + end, -1), on(-0.44, s1 - end)], 0, -0.00035, 0.5, 0.8);
      b.line([on(0, s0 + 0.0032), on(0, s1 - 0.0034)], 0, 0.0017, 0.4);
      b.line([on(0.14, s0 + 0.003), on(0.14, s1 - 0.005)], 0, 0.0004, 1.22, 1);
      b.line([on(-0.14, s0 + 0.0022), on(0.14, s0 + 0.0022)], 0, 0.0005, 1.45, 0.3);
    }
    for (let i = 0; i < gaps; i++, n++) {
      const c = polar((s0 + s1) / 2 + 0.0015, -(n + 0.5) * pitch);
      for (const [r, steps, half, light, fine] of [[0.0026, 10, 0.0005, 0.42, 0.5], [0.0009, 6, 0.0006, 0.4, 0.8]] as const) b.line(ring(c, r, steps).map((q) => laid(q, at)), 0, -half, light, fine);
    }
  }
  // The seam; the row of bricks, one to a slot.
  b.line([place(BAND.opening, 0), place(t0, 0)], 0, 0.0005, 0.35);
  const [k0, k1] = BAND.bricks;
  for (const r of [k0, k1]) b.arc(r, a0, a1, at(r), 0.00035, 0.5, 0.6);
  for (let i = 0; i < COUNT.slots; i++) b.line([place(k0, a0 + i * pitch), place(k1, a0 + i * pitch)], 0, 0.00045, 0.45, 0.7);
  // The zigzag, two grooves with a worn edge between; the triangles over its flats, one in the other.
  const [g0, g1] = BAND.zigzag;
  const zig = (t: number, r: number): V3 => place(r, (-t / ZIGZAG.round) * 2 * HALF);
  for (const [down, half, light, fine] of [[0, 0.0007, 0.4, 0], [0.0033, 0.0006, 0.45, 0.2], [0.00165, 0.0005, 1.3, 0.3]] as const) b.line(ZIGZAG.corners.map(([t, up]) => zig(t, mix(g0, g1, up) - down)), 0, half, light, fine);
  for (const t of ZIGZAG.triangles)
    for (const [k, half, light, fine] of [[1, 0.0005, 0.42, 0.2], [0.42, 0.0004, 0.45, 0.7]] as const) {
      const mid = g1 - 0.003;
      const [l, r, d] = [zig(t - 0.52 * k, mid + 0.0024 * k), zig(t + 0.52 * k, mid + 0.0024 * k), zig(t, mid - 0.005 * k)];
      b.line([l, r, d, l], 0, half, light, fine);
    }
}

/** The opening's inner side, looking at the gate's middle (PART.wall, 1: what of it is behind the event horizon goes while the gate is open). */
function inside(b: Build) {
  const { lip, channel, rail, block, deep, bars, gap, notch } = INSIDE;
  // (How far round, in degrees; how far back or forward, how deep: from one to the other.)
  const piece = (a0: number, a1: number, [z0, d0]: V2, [z1, d1]: V2, color: Rgb) => {
    const steps = Math.ceil((a1 - a0) / 2.6);
    for (let i = 0; i < steps; i++) {
      const [u, v] = [mix(a0, a1, i / steps) * DEG, mix(a0, a1, (i + 1) / steps) * DEG];
      const at = (a: number, z: number, d: number): V3 => [...polar(BAND.opening + d, a), z];
      b.face([at(u, z0, d0), at(v, z0, d0), at(v, z1, d1), at(u, z1, d1)], color, PART.wall, 1, [-Math.sin(u), -Math.cos(u), 0]);
    }
  };
  piece(-20, 20, [-channel, deep], [channel, deep], STONE.dark);
  for (const s of [-1, 1]) {
    piece(-20, 20, [s * lip, 0], [s * RISE.inside, 0], STONE.ridge);
    piece(-20, 20, [s * channel, deep], [s * lip, 0], STONE.wall);
  }
  let a = -20;
  bars.forEach((long, i) => {
    piece(a, a + long, [-rail, deep * 0.3], [rail, deep * 0.3], STONE.rim);
    for (const s of [-1, 1]) piece(a, a + long, [s * rail, deep * 0.3], [s * (rail + 0.0007), deep], STONE.wall);
    // (A notch in the front lip, or the back one.)
    const s = i % 4 === 0 ? 1 : -1;
    if (long > 4) piece(a + long / 2 - notch / 2, a + long / 2 + notch / 2, [s * (lip + 0.0004), -0.0001], [s * (RISE.inside - 0.0009), -0.0001], STONE.deep);
    a += long;
    const middle = a + gap[0] / 2;
    piece(middle - gap[1] / 2, middle + gap[1] / 2, [-block, deep * 0.15], [block, deep * 0.15], STONE.ridge);
    a += gap[0];
  });
}

/** A blade's edges so far along it (degrees): an arc of the ring, then a long point. */
export function bladeEdges(along: number): [number, number] {
  const { inner, outer, sweep, taper } = BLADES;
  const t = Math.max(0, (along - taper) / (sweep - taper));
  // (What of it goes past the middle, shut, is hooked the way it swirls.)
  const near = inner + HOOK * Math.max(0, (t - 0.45) / 0.55) ** 2;
  return [near, near + (outer - inner) * (1 - t ** 1.8)];
}
const HOOK = 0.0864;

/**
 * A blade of the iris, open, held at the top, going anticlockwise: its face, lit by where it is held (the iris bulges towards the viewer: bright at its
 * top, dark at its foot), its point turned more to the viewer, a thin bright bevel along both edges, and what it keeps in the dark: a seam all along it, the
 * shadow it casts on the next, deeper towards its point, a gap that widens from the middle of the star out.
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
    // (How far it falls is in its way out's third number; `past`: how far past the middle, shut.)
    const past = (j: number) => Math.max(0, (alongAt(j) - 64) / (sweep - 64));
    const fall = 0.0035 + 0.004 * ((i + 0.5) / steps) + 0.004 * past(i + 0.5);
    b.plate([at(n0 - 0.0012, i, -0.0005), at(f0 + 0.0012, i, -0.0005), at(f1 + 0.0012, i + 1, -0.0005), at(n1 - 0.0012, i + 1, -0.0005)], [0, 0, fall], STONE.deep, PART.cast, past(i + 1) > 0 ? 1 : 0);
    // (The gap lies on the point before it, hardly lower than it; how far it opens, as the star forms, is in its way out.)
    const gap = (j: number): V3 => {
      const [x, y] = polar(-0.0155 * past(j) ** 1.2 * Math.min(1, 5 * (1 - past(j))), -alongAt(j) * DEG);
      return [x, y, 0];
    };
    if (past(i + 1) > 0) b.plate([at(n0, i, 0.0001), at(n0, i, 0.0001), at(n1, i + 1, 0.0001), at(n1, i + 1, 0.0001)], [gap(i), [0, 0, 0], [0, 0, 0], gap(i + 1)], STONE.deep, PART.cast, 2);
  }
  return b.done();
}

/**
 * A sign's unit, how far from the middle it is; how much narrower its top is than it, how far past it its bevel's foot and the shade round it go, in its own units;
 * a plate that has room for it (`room`, the size of the circle that fits in it) is the ring's own stone but for its worn edge, so broad.
 */
export const SIGN = { unit: 0.0008, at: 0.8683, fine: 0.95, bevel: 0.35, edge: 1.1, worn: 3.4, room: 6.4 } as const;

/** The three ridges between two panels, from and to how far out: they stop short of the rim and of the lip. */
const RIDGE = [BAND.rim + 0.0045, BAND.lip - 0.002] as const;
/** The symbol ring, the sign of slot 0 at the top; `letters`: each slot's, clockwise. */
export function ringMesh(letters: string): Mesh {
  const b = new Build();
  const step = (2 * Math.PI) / SYMBOLS;
  // The straight cuts, under the signs and the ridges.
  for (let g = 0; g < SYMBOLS / 3; g++)
    for (const [u0, v0, u1, v1] of RING_CUTS) {
      const at = (u: number, v: number) => polar(mix(BAND.rim, BAND.lip, v), ((g % 2 ? -1 - u : u) + 3 * g + 0.5) * step);
      b.groove(straight(at(u0, v0), at(u1, v1), ringAt), 0, -0.00045, 0.46, 0.1, 1.25);
    }
  for (let i = 0; i < SYMBOLS; i++) {
    const a = i * step;
    b.band([BAND.rim - 0.002, ringAt(BAND.rim - 0.002)], [BAND.lip + 0.004, ringAt(BAND.lip + 0.004)], a - step / 2, a + step / 2, STONE.ring, PART.panel, i);
    // Three ridges between two panels.
    const edge = a + step / 2;
    const turned = (x: number, r: number, up: number): V3 => {
      const [s, c] = [Math.sin(edge), Math.cos(edge)];
      return [x * c + r * s, r * c - x * s, ringAt(r) + up];
    };
    for (const x of [-0.0044, 0, 0.0044]) {
      const [r0, r1, half, lean, z] = [...RIDGE, 0.001, 0.0005, 0];
      const across: V3 = [Math.cos(edge), -Math.sin(edge), 0];
      const away: V3 = [-across[0], -across[1], 0];
      b.face([turned(x - half, r0, RISE.ridge), turned(x + half, r0, RISE.ridge), turned(x + half, r1, RISE.ridge), turned(x - half, r1, RISE.ridge)], STONE.ridge);
      b.face([turned(x - half, r0, RISE.ridge), turned(x - half, r1, RISE.ridge), turned(x - half - lean, r1, z), turned(x - half - lean, r0, z)], STONE.frame, PART.stone, 0, away);
      b.face([turned(x + half, r0, RISE.ridge), turned(x + half, r1, RISE.ridge), turned(x + half + lean, r1, z), turned(x + half + lean, r0, z)], STONE.frame, PART.stone, 0, across);
    }
    for (const x of [-0.007, -0.0022, 0.0022, 0.007]) b.line([turned(x, RIDGE[0], 0), turned(x, RIDGE[1], 0)], 0, 0.0008, 0.45);
    sign(b, letters[i]!, a, i);
  }
  return b.done();
}

/** What stands out of the stone: from how high, to how high; how much narrower its top is than it, how far past it its bevel's foot and the shade round it go. */
type Relief = { low: number; high: number; fine: number; bevel: number; edge: number };
/** A piece standing out of the stone: the shade round it, its bevels, its top. `at`: where a place of it is, so high. */
export function raise(b: Build, edges: readonly SignEdge[], at: (q: V2, up: number) => V3, { low, high, fine, bevel, edge }: Relief, color: Rgb, to: V3 = [0, 0, 1]) {
  if (edge) flat(b, edges, edge, (q) => at(q, low + Math.min(0.0005, (high - low) / 3)), STONE.deep, PART.under, high - low < 0.002 ? 1 : 0, to);
  flat(b, edges, -fine, (q) => at(q, high), color, PART.stone, 0, to);
  for (const e of edges) {
    const [top, foot] = [grown(e, -fine).at, grown(e, bevel).at];
    top.forEach((q, i) => {
      const j = (i + 1) % top.length;
      b.face([at(q, high), at(top[j]!, high), at(foot[j]!, low), at(foot[i]!, low)], STONE.frame, PART.stone, 0, to);
    });
  }
}

/** A flat piece within some edges, so much broader. */
function flat(b: Build, edges: readonly SignEdge[], by: number, at: (q: V2) => V3, color: Rgb, part: Part, seed = 0, to: V3 = [0, 0, 1]) {
  const t = triangulate(edges.map((e) => turnedAs(grown(e, by).at.flat(), e)));
  for (let i = 0; i < t.length; i += 6) b.face([at([t[i]!, t[i + 1]!]), at([t[i + 2]!, t[i + 3]!]), at([t[i + 4]!, t[i + 5]!])], color, part, seed, to);
}

/** A raised sign: each of its pieces whole, as high as the others, so one sees one. */
function sign(b: Build, letter: string, a: number, panel: number) {
  const [s, c] = [Math.sin(a), Math.cos(a)];
  const at = ([x, y]: V2, up: number): V3 => {
    const [u, r] = [x * SIGN.unit, SIGN.at - y * SIGN.unit];
    return [u * c + r * s, r * c - u * s, ringAt(r) + up];
  };
  for (const edges of signOf(letter)) {
    raise(b, edges, at, { low: 0.0003, high: RISE.symbol, fine: SIGN.fine, bevel: SIGN.bevel, edge: SIGN.edge }, STONE.sign);
    if (roomIn(edges) > SIGN.room) flat(b, edges, -SIGN.worn, (q) => at(q, RISE.symbol + 0.0002), STONE.ring, PART.panel, panel);
  }
}

/** About how big a circle fits in a piece of a sign (a bar's is half its width). */
function roomIn(edges: readonly SignEdge[]): number {
  const long = edges.reduce((sum, { at }) => sum + at.reduce((all, [x, y], i) => all + Math.hypot(at[(i + 1) % at.length]![0] - x, at[(i + 1) % at.length]![1] - y), 0), 0);
  return Math.abs(edges.reduce((sum, { at, hole }) => sum + (hole ? -1 : 1) * Math.abs(ringArea(at.flat())), 0)) / long;
}

/** An edge's corners in the order the triangles are cut by: a hole's the other way round from what it is in. */
function turnedAs(ring: number[], { hole }: SignEdge): number[] {
  const out: number[] = [];
  if (ringArea(ring) > 0 !== hole) return ring;
  for (let i = ring.length - 2; i >= 0; i -= 2) out.push(ring[i]!, ring[i + 1]!);
  return out;
}
