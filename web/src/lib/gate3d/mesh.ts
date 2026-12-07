// Our own gate's faces and engraved lines (docs/GATE_PLAN.md), from its measures (layout.ts): a ninth of the frame and the inner rim with
// its chevron, drawn nine times round, and the symbol ring, which turns. Only what shows from in front. In radii. Pure.
import { seededRandom } from '@stargate/shared/random';
import { ARM, BAND, BLADES, CHEVRONS, COUNT, CUT, DEG, RISE, RUNS, SCREWS, SHOULDER, STEP, SYMBOLS, WEDGE, ZIGZAG, frameAt, polar } from './layout.ts';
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
/** Numbers an engraved line: from, to (x, y), how high, half its width, how light it is against the stone, how fine (1: only where the gate is big enough for it), how high its far end. */
export const LINE = 9;

/** The show's stone, cool and dark; the chevrons' paler steel; what lies deep. */
export const STONE = {
  frame: [0.478, 0.505, 0.552],
  edge: [0.54, 0.567, 0.612],
  ring: [0.45, 0.477, 0.524],
  sign: [0.715, 0.74, 0.765],
  ridge: [0.61, 0.638, 0.668],
  rim: [0.505, 0.537, 0.574],
  wall: [0.43, 0.458, 0.495],
  deep: [0.165, 0.176, 0.195],
  steel: [0.588, 0.613, 0.655],
  dark: [0.36, 0.383, 0.415],
  maze: [0.415, 0.438, 0.48],
  slate: [0.44, 0.455, 0.54],
  blade: [0.5, 0.515, 0.555],
  glass: [0.43, 0.2, 0.17],
  slat: [0.37, 0.225, 0.2],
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
/** The x of a straight edge at a height. */
const edgeAt = ([[x0, y0], [x1, y1]]: readonly [V2, V2], y: number) => mix(x0, x1, (y - y0) / (y1 - y0));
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
    shoulder(b, side);
    maze(b, side);
    arm(b, side);
    wedge(b, side);
  }
  foot(b);
  rim(b);
  return b.done();
}

const scaled = ([x, y]: V2, side: 1 | -1): [number, number] => [x * side, y];
/** Between two angles on one side of the chevron, in order. */
const sided = (side: 1 | -1, a0: number, a1: number): [number, number] => (side > 0 ? [a0, a1] : [-a1, -a0]);
const ring = ([x, y]: V2, r: number, steps = 12): V2[] => Array.from({ length: steps + 1 }, (_, i): V2 => [x + r * Math.sin((i * 2 * Math.PI) / steps), y + r * Math.cos((i * 2 * Math.PI) / steps)]);

/**
 * A scale between its corners (left and right at its top, then at its foot), parted by a curved crest from its top left to its foot's right: one half
 * looks up and right, the other down and left. (One after the other, the rope one sees on the show's gate.)
 */
function scale(b: Build, [tl, tr, br, bl]: readonly [V3, V3, V3, V3], up: number, color: Rgb) {
  const crest = (t: number, out: number, k: number): V3 => {
    const on = (i: 0 | 1 | 2) => mix(tl[i], br[i], t) + (tr[i] - (tl[i] + br[i]) / 2) * out;
    return [on(0), on(1), on(2) + up * k];
  };
  const [c1, c2] = [crest(0.36, 0.14, 0.85), crest(0.7, 0.1, 1)];
  b.face([tr, br, c2, c1, tl], color);
  b.face([bl, tl, c1, c2, br], color);
  b.line([tl, c1, c2], 0, 0.0004, 1.4, 0.2);
}

function frame(b: Build, side: 1 | -1) {
  const [l0, l1] = BAND.leaves;
  const [s0, s1] = BAND.scales;
  const step = s1 + 0.0005;
  // Its bands: a plain edge, the comb's, a plain one; (the cut leans: what a band leaves beside it).
  for (const [r0, r1, color] of [[l1, BAND.outer - 0.002, STONE.edge], [l0, l1, STONE.frame], [step, l0, STONE.edge]] as const) {
    const [z0, z1] = [frameAt(r0), frameAt(r1)];
    b.band([r0, z0], [r1, z1], ...sided(side, cutAngle(r1), HALF), color, PART.frame, side);
    b.face([[...scaled(polar(r0, cutAngle(r0)), side), z0], [...scaled(polar(r0, cutAngle(r1)), side), z0], [...scaled(polar(r1, cutAngle(r1)), side), z1]], color, PART.frame, side);
  }
  const round = (r: number, half: number, light: number, fine = 0) => b.arc(r, ...sided(side, cutAngle(r), HALF), frameAt(r), half, light, fine);
  const band = (from: V2, to: V2, color: Rgb, part: Part = PART.stone) => b.band(from, to, ...sided(side, cutAngle(from[0]), HALF), color, part);
  // Its outer edge, rounded in two; past it, the maze all round the gate's side, seen on end.
  band([BAND.outer - 0.002, frameAt(BAND.outer)], [BAND.outer + 0.002, RISE.edge - 0.003], STONE.edge);
  band([BAND.outer + 0.002, RISE.edge - 0.003], [BAND.outer + 0.004, RISE.edge - 0.011], STONE.frame);
  const random = seededRandom(17, side > 0 ? 2 : 3);
  let rough = BAND.outer + 0.011;
  for (let a = 12.5; a < 20; ) {
    const next = Math.min(20, a + 0.2 + 0.55 * random());
    const top = BAND.outer + 0.0085 + 0.0055 * random();
    const corner = (r: number, at: number): V3 => [...scaled(polar(r, at * DEG), side), RISE.recess];
    b.face([corner(BAND.outer, a), corner(rough, a), corner(top, mix(a, next, 0.25)), corner(top, next), corner(BAND.outer, next)], STONE.wall);
    [a, rough] = [next, top];
  }
  // The slope down to the symbols: a step, its scales, its lip, the wall under it.
  band([s1, frameAt(s1 - 0.0001)], [step, RISE.frame], STONE.ridge);
  band([s0, frameAt(s0) - 0.0012], [s1, frameAt(s1 - 0.0001) - 0.0012], STONE.deep);
  band([BAND.lip, RISE.lip], [s0, frameAt(s0)], STONE.ridge);
  band([BAND.lip, RISE.ring], [BAND.lip, RISE.lip], STONE.dark, PART.wall);
  // (One scale halfway to the next chevron, whole; the last, cut off beside the maze.)
  for (let i = side > 0 ? 0 : 1; i < 8; i++) {
    const a = side * (20 - i * STEP.scales);
    const at = (r: number, way: number, more = 0): V3 => {
      const angle = (a + way * (STEP.scales / 2 - 0.13)) * DEG;
      const edge = cutAngle(r) + 0.0008;
      return [...polar(r, side * Math.max(side * angle, edge)), frameAt(Math.min(r, s1 - 0.0001)) + more];
    };
    scale(b, [at(s1 - 0.0004, -1), at(s1 - 0.0004, 1), at(s0 + 0.0004, 1), at(s0 + 0.0004, -1)], 0.0052, STONE.ridge);
    // The rib past it, between two grooves (the middle one's is the next ninth's).
    if (i === 0) continue;
    const rib = (a + side * (STEP.scales / 2)) * DEG;
    for (const [off, half, light] of [[-0.0011, 0.0006, 0.35], [0.0011, 0.0006, 0.35], [0, 0.0006, 1.3]] as const) b.line([polar(s0, rib + off), polar(s1, rib + off)], RISE.frame - 0.002, half, light);
  }
  // The grooves round the comb and over the scales, each with its lit edge; the lip's.
  for (const [r, lit] of [[l0, -0.0014], [l1, 0.0014]] as const) {
    round(r, 0.0008, 0.45);
    round(r + lit, 0.0005, 1.3, 0.5);
  }
  round(step + 0.0004, 0.0006, 0.5);
  round(step + 0.0016, 0.0005, 1.35, 0.4);
  comb(b, side);
  // The screws in its edge, the holes in its plain band, a few straight cuts.
  const z = frameAt(SCREWS.at) + 0.0005;
  for (const a of side > 0 ? SCREWS.after : SCREWS.before) {
    const c = scaled(polar(SCREWS.at, a * DEG), side);
    b.line(ring(c, 0.0048), z, -0.0007, 0.45, 0.4);
    b.line(ring(c, 0.0034), z, -0.0004, 1.25, 1);
    b.line(ring(c, 0.0021, 8), z, -0.0007, 0.4, 0.6);
  }
  for (const a of side > 0 ? [6.2, 12.6] : [11.2, 17.4]) b.line(ring(scaled(polar(0.9295, a * DEG), side), 0.0007, 6), frameAt(0.9295), 0.0007, 0.35, 0.5);
  for (const [r0, r1, from, to, many] of [[l1 + 0.002, 0.996, 8.5, 20, 5], [step + 0.002, l0 - 0.002, 6, 20, 5]] as const)
    for (let i = 0; i < many; i++) {
      const a = mix(from, to, (i + random()) / many);
      b.line([polar(r0, side * a * DEG), polar(r1, side * (a + (random() < 0.5 ? -1 : 1) * (0.8 + 2 * random())) * DEG)].map(([x, y]): V2 => [x, y]), frameAt(r1), 0.0004, 0.6, 0.4);
    }
}

/** The comb: a bar between two arches, one down to each arch's top and on to the little one's inside it; each a groove with its lit edge. */
function comb(b: Build, side: 1 | -1) {
  const [l0, l1] = BAND.leaves;
  const z = frameAt(l1);
  const outer: readonly V2[] = [[0.452, 0], [0.442, 0.16], [0.405, 0.34], [0.325, 0.49], [0.2, 0.6], [0.085, 0.665], [0, 0.69]];
  const inner: readonly V2[] = [[0.3, 0], [0.288, 0.11], [0.225, 0.22], [0.11, 0.295], [0, 0.315]];
  for (let i = side > 0 ? 0 : 1; i < 14; i++) {
    const a = side * (20 - i * STEP.arches);
    const at = ([across, up]: V2): V2 => polar(mix(l0 + 0.0008, l1 - 0.0008, up), (a + across * STEP.arches) * DEG);
    // (Beside the frame's cut, as much of each as it leaves.)
    const whole = i < 12;
    const there = ([x, y]: V2) => whole || Math.atan2(Math.abs(x), y) > cutAngle(Math.hypot(x, y)) + 0.0012;
    const groove = (points: readonly V2[], half: number, light: number, fine: number) => {
      const on = points.map(at);
      for (let k = 1; k < on.length; k++) {
        const ends: [V2, V2] = [on[k - 1]!, on[k]!];
        const kept = ends.map(there);
        if (!kept[0] && !kept[1]) continue;
        if (kept[0] !== kept[1]) {
          let [inside, outside] = kept[0] ? ends : [ends[1], ends[0]];
          for (let n = 0; n < 10; n++) {
            const half_: V2 = [(inside[0] + outside[0]) / 2, (inside[1] + outside[1]) / 2];
            if (there(half_)) inside = half_;
            else outside = half_;
          }
          ends[kept[0] ? 1 : 0] = inside;
        }
        b.line(ends, z, half, light, fine);
      }
    };
    for (const s of [-1, 1]) {
      groove(outer.map(([x, y]): V2 => [s * x, y]), -0.00068, 0.42, 0);
      groove(inner.map(([x, y]): V2 => [s * x, y]), -0.0006, 0.46, 0.3);
      groove(outer.slice(1).map(([x, y]): V2 => [s * x - 0.07, y - 0.03]), -0.00045, 1.28, 0.8);
    }
    groove([[0.03, 0.05], [0.03, 0.22]], 0.0021, 1.2, 0.4);
    for (const x of [0, 0.5]) {
      groove([[x, 1], [x, x ? 0 : 0.315]], 0.00062, 0.42, 0);
      groove([[x + 0.085, 1], [x + 0.085, 0.72]], 0.00045, 1.28, 0.6);
    }
  }
}

/** The shoulder beside the chevron: its face leaning back over the gate's edge, the corner cut off it, its thick lower edge, the dark under it. */
function shoulder(b: Build, side: 1 | -1) {
  const p = ([x, y]: V2, z: number): V3 => [x * side, y, z];
  const { tip, mid, top, corner, foot: end, near, low } = SHOULDER;
  const z = RISE.fin;
  const over = z - 0.028;
  b.face([p(near, z), p(low, z), p(tip, z - 0.005), p(mid, over + 0.006), p(top, over)], STONE.edge);
  b.face([p(near, z), p(top, over), p(corner, over - 0.002), p(end, z - 0.006)], STONE.ridge, PART.stone, 0, [-side, 0.4, 1]);
  b.face([p(end, z - 0.006), p(corner, over - 0.002), p(corner, RISE.recess), p(end, RISE.recess)], STONE.deep, PART.stone, 0, [-side, 0, 0]);
  // Its lower edge's thickness, cut back at its tip.
  b.face([p(low, z), p(tip, z - 0.005), p([tip[0] - 0.02, tip[1] + 0.001], RISE.recess), p(low, RISE.edge - 0.004)], STONE.dark, PART.stone, 0, [0, -1, 0.2]);
  b.face([p(near, z), p(low, z), p(low, RISE.edge - 0.004), p(near, RISE.recess)], STONE.dark, PART.stone, 0, [0, -1, 0.2]);
  // What it keeps in the dark of the frame's edge; its worn edge; the cuts across it.
  const under = (t: number, down: number): V3 => {
    const [x, y] = [mix(low[0], tip[0], t), mix(low[1], tip[1], t) - down];
    return [x * side, y, frameAt(Math.hypot(x, y)) + 0.0004];
  };
  b.face([under(0, 0), under(0.64, 0), under(0.3, 0.0034), under(0, 0.0036)], STONE.deep);
  b.line([p(near, z), p(low, z), p(tip, z - 0.005)], z, 0.0005, 1.5, 0.2);
  b.line([p(near, z), p(top, over)], z, 0.0004, 1.35, 0.4);
  const on = ([t, up]: V2): V3 => p([mix(low[0], tip[0], t), mix(mix(low[1], tip[1], t), mix(1.0155, tip[1], t), up)], mix(z, over, up * (1 - t)) - 0.005 * t);
  for (const [u, v] of [[[0.02, 0.1], [0.3, 0.95]], [[0.16, 0.95], [0.34, 0.1]], [[0.1, 0.6], [0.7, 0.4]], [[0.5, 0.1], [0.62, 0.95]]] as const) b.line([on(u), on(v)], z, 0.0004, 0.62, 0.4);
}

/** What lies deep beside the V, between it and the frame's cut: a maze of short strokes standing on it. */
function maze(b: Build, side: 1 | -1) {
  const p = (x: number, y: number, z: number): V3 => [x * side, y, z];
  const deep = RISE.recess;
  const [[cx, cy], [dx, dy]] = CUT;
  // How far from the V the dark round it goes.
  const dark = 0.0032;
  const [vx, wx] = [edgeAt(ARM.outer, cy) + dark, edgeAt(ARM.outer, dy) + dark];
  b.face([p(0, 1.004, deep), p(0.062, 1.0025, deep), p(vx, cy, deep), p(wx, dy, deep), p(0, dy + 0.002, deep)], STONE.deep);
  b.face([p(vx, cy, deep), p(cx, cy, deep), p(dx, dy, deep), p(wx, dy, deep)], STONE.maze);
  // The frame's end over it; its own, over the symbols.
  const profile = [0.998, BAND.leaves[1], BAND.leaves[0], BAND.scales[1] + 0.0005, BAND.scales[1] - 0.0001, BAND.lip + 0.0001];
  b.face([[...scaled(polar(0.998, cutAngle(0.998)), side), deep], ...profile.map((r): V3 => [...scaled(polar(r, cutAngle(r)), side), frameAt(r)]), [...scaled(polar(BAND.lip, cutAngle(BAND.lip)), side), deep]], STONE.dark, PART.stone, 0, [-side, 0, 0]);
  b.face([p(0, dy + 0.002, deep), p(dx, dy, deep), p(dx, dy, RISE.ring), p(0, dy + 0.002, RISE.ring)], STONE.deep, PART.stone, 0, [0, -1, 0]);
  b.line(profile.map((r): V3 => [...scaled(polar(r, cutAngle(r)), side), frameAt(r)]), 0, 0.0005, 1.4, 0.2);
  const strokes: readonly (readonly V2[])[][] = [
    [[[0.1, 0.12], [0.1, 0.88], [0.62, 0.88]], [[0.45, 0.12], [0.45, 0.5], [0.9, 0.5]]],
    [[[0.1, 0.2], [0.5, 0.2], [0.5, 0.75], [0.9, 0.75]]],
    [[[0.12, 0.88], [0.12, 0.15], [0.85, 0.15], [0.85, 0.6], [0.48, 0.6]]],
    [[[0.1, 0.3], [0.45, 0.65], [0.9, 0.65]], [[0.5, 0.15], [0.88, 0.15]]],
    [[[0.1, 0.12], [0.88, 0.5], [0.1, 0.88]], [[0.1, 0.4], [0.35, 0.5]]],
    [[[0.15, 0.15], [0.15, 0.6], [0.5, 0.88]], [[0.5, 0.15], [0.5, 0.45], [0.88, 0.75]]],
  ];
  const random = seededRandom(5, side > 0 ? 4 : 6);
  const [rows, columns] = [13, 2];
  for (let i = 0; i < rows; i++)
    for (let j = 0; j < columns; j++) {
      const turns = Math.floor(random() * 4);
      const flip = random() < 0.5;
      const spot = ([x, y]: V2): V2 => {
        let [u, v] = [flip ? 1 - x : x, y];
        for (let n = 0; n < turns; n++) [u, v] = [v, 1 - u];
        const h = mix(dy + 0.007, 0.986, (i + v) / rows) - (j + u - 1) * 0.005;
        return [mix(edgeAt(ARM.outer, h) + dark + 0.0006, edgeAt(CUT, h) - 0.0012, (j + u) / columns) * side, h];
      };
      for (const stroke of strokes[Math.floor(random() * strokes.length)]!) {
        const on = stroke.map(spot);
        b.line(on, deep, 0.0013, 0.42);
        b.line(on, deep + 0.0003, 0.0007, 1.38);
      }
    }
}

/** Half of the V: a slab over the ring, its broad side falling away outwards from a ridge, the other down to the wedge; its slats, a lamp between two. */
function arm(b: Build, side: 1 | -1) {
  b.moves = MOVES.arms;
  const p = (x: number, y: number, z: number): V3 => [x * side, y, z];
  const z = RISE.arm;
  const at = (y: number, more = 0) => ({ o: edgeAt(ARM.outer, y) + more, m: edgeAt(ARM.ridge, y), i: edgeAt(ARM.inner, y) - more });
  const [zo, zi, under] = [z - ARM.out, z - ARM.in, z - 0.019];
  const walls = (o0: V2, o1: V2, i0: V2, i1: V2, low: number, color: Rgb, part: Part) => {
    b.face([p(...o0, zo - low), p(...o1, zo - low), p(...o1, under), p(...o0, under)], color, part, side, [side, -0.5, 0]);
    b.face([p(...i0, zi - low), p(...i1, zi - low), p(...i1, under - 0.006), p(...i0, under - 0.006)], STONE.deep, PART.stone, 0, [-side, 0, 0]);
  };
  const piece = (y0: number, y1: number, low: number, color: Rgb, part: Part) => {
    const [u, d] = part === PART.slat ? [at(y0), at(y1)] : [at(y0, 0.0009), at(y1, 0.0009)];
    b.face([p(u.o, y0, zo - low), p(u.m, y0, z - low), p(d.m, y1, z - low), p(d.o, y1, zo - low)], color, part, side);
    b.face([p(u.m, y0, z - low), p(u.i, y0, zi - low), p(d.i, y1, zi - low), p(d.m, y1, z - low)], color, part, side);
    walls([u.o, y0], [d.o, y1], [u.i, y0], [d.i, y1], low, part === PART.slat ? STONE.deep : STONE.dark, PART.stone);
    if (part === PART.slat) return;
    // (A slat's own thickness, over the lamp below it.)
    const thick = 0.0034;
    b.face([p(d.o, y1, zo), p(d.m, y1, z), p(d.m, y1, z - thick), p(d.o, y1, zo - thick)], STONE.dark, PART.stone, 0, [0, -1, 0]);
    b.face([p(d.m, y1, z), p(d.i, y1, zi), p(d.i, y1, zi - thick), p(d.m, y1, z - thick)], STONE.deep, PART.stone, 0, [0, -1, 0]);
  };
  const [head, end] = [ARM.outer[0][1], ARM.lamps];
  const slat = (head - end) / ARM.slats;
  for (let i = 0; i < ARM.slats; i++) {
    const y = head - i * slat;
    piece(y, y - slat * 0.52, 0, STONE.steel, PART.stone);
    piece(y - slat * 0.52, y - slat, 0.0032, STONE.slat, PART.slat);
  }
  // Solid from there to its foot; its foot, half of it: level across, its face falling away to the edge, a slope up from the wedge.
  const [u, o, m, i] = [at(end), ARM.outer[1], ARM.ridge[1], ARM.inner[1]];
  b.face([p(u.o, end, zo), p(u.m, end, z), p(...m, z), p(...o, zo)], STONE.steel);
  b.face([p(u.m, end, z), p(u.i, end, zi), p(...i, zi), p(...m, z)], STONE.steel);
  b.face([p(...m, z), p(...o, zo), p(0, o[1], zo), p(0, m[1], z)], STONE.steel);
  b.face([p(...i, zi), p(...m, z), p(0, m[1], z), p(0, i[1], zi)], STONE.steel);
  walls([u.o, end], o, [u.i, end], i, 0, STONE.dark, PART.stone);
  b.face([p(...o, zo), p(0, o[1], zo), p(0, o[1], under), p(...o, under)], STONE.dark, PART.stone, 0, [0, -1, 0]);
  // The edges that wear bright; a few scratches.
  const worn = (points: readonly V3[], light = 1.45) => b.line(points, z, 0.00045, light, 0.2);
  worn([p(u.m, end, z), p(...m, z), p(0, m[1], z)]);
  worn([p(...m, z), p(...o, zo)], 1.3);
  worn([p(u.o - 0.0003, end, zo), p(o[0] - 0.0003, o[1] + 0.0003, zo), p(0, o[1] + 0.0003, zo)]);
  for (let n = 0; n < ARM.slats; n++) {
    const y = head - n * slat - 0.0003;
    const a = at(y);
    b.line([p(a.o, y, zo), p(a.m, y, z), p(a.i, y, zi)], z, 0.0004, 1.35, 0.4);
  }
  const face = (k: number, y: number): V3 => p(mix(at(y).m, at(y).o, k), y, mix(z, zo, k));
  for (const [a, c, y0, y1] of [[0.2, 0.9, 0.911, 0.898], [0.75, 0.15, 0.905, 0.889], [0.35, 0.8, 0.893, 0.88]] as const) b.line([face(a, y0), face(c, y1)], z, 0.0003, 0.72, 1);
  b.moves = MOVES.none;
}

/** Half of the wedge: a deep block, a broad rail each side of the big lamp, level then sloping in to it, folded back over the gate's edge; the stud at its crook, the spike under it. */
function wedge(b: Build, side: 1 | -1) {
  b.moves = MOVES.wedge;
  const p = ([x, y]: V2, low = 0): V3 => [x * side, y, RISE.wedge - low - Math.max(0, y - WEDGE.fold) * WEDGE.back];
  const floor = ([x, y]: V2): V3 => [x * side, y, RISE.recess];
  const [top, fold, end] = WEDGE.outer;
  const [glassTop, glassFold, glassEnd] = WEDGE.lamp;
  // Across a rail: its outer edge, where it begins to slope, the lamp.
  const across = (o: V2, g: V2) => [o, [mix(g[0], o[0], 0.45), mix(g[1], o[1], 0.45)] as V2, g] as const;
  const crook: V2 = [edgeAt([fold, end], glassEnd[1]), glassEnd[1]];
  const rows = [across(top, glassTop), across(fold, glassFold), across(crook, glassEnd)] as const;
  const sunk = 0.0055;
  for (const i of [0, 1] as const) {
    const [[o0, e0, g0], [o1, e1, g1]] = [rows[i], rows[i + 1]!];
    b.face([p(o0), p(e0), p(e1), p(o1)], STONE.steel);
    b.face([p(e0), p(g0, sunk), p(g1, sunk), p(e1)], STONE.steel, PART.stone, 0, [-side, 0, 1]);
    b.face([p(o0), p(o1), floor(o1), floor(o0)], STONE.dark, PART.stone, 0, [side, -0.3, 0]);
  }
  b.face([p([0, glassTop[1]], sunk), p(glassTop, sunk), p(glassFold, sunk), p([0, glassFold[1]], sunk)], STONE.glass, PART.lamp);
  b.face([p([0, glassFold[1]], sunk), p(glassFold, sunk), p(glassEnd, sunk), p([0, glassEnd[1]], sunk)], STONE.glass, PART.lamp, 1);
  // Its foot: the rails meeting round a hollow, the wall under it and its niche.
  const bottom = rows[2][1];
  const hollow: V2 = [0, 0.9105];
  b.face([p(bottom), p(crook), p(end), p([0, end[1]]), p(hollow)], STONE.steel);
  b.face([p(bottom), p(glassEnd, sunk), p([0, 0.9165], sunk), p(hollow)], STONE.dark, PART.stone, 0, [-side, 1, 1]);
  b.face([p([0, glassEnd[1]], sunk), p(glassEnd, sunk), p([0, 0.9165], sunk)], STONE.dark);
  b.face([p(end), p([0, end[1]]), floor([0, end[1]]), floor(end)], STONE.dark, PART.stone, 0, [0, -1, 0]);
  b.face([p(crook), p(end), floor(end), floor(crook)], STONE.dark, PART.stone, 0, [side, -0.3, 0]);
  // The stud, a shield with a ridge down it under its little roof; the spike.
  const [peak, point] = [p([0, 0.927], -0.006), p([0, 0.9122], -0.0015)];
  b.face([peak, p([0.0084, 0.9282], 0.003), p([0.0076, 0.9215], 0.003), point], STONE.slate);
  b.face([p([0, 0.9322], 0.003), p([0.0084, 0.9282], 0.003), peak], STONE.ridge);
  const spike = end[1] - 0.0006;
  b.face([[0, spike, RISE.wedge - 0.008], [0.0058 * side, spike, RISE.wedge - 0.016], [0, spike - 0.0098, RISE.wedge - 0.018]], STONE.slate);
  // The edges that wear bright.
  const worn = (points: readonly V2[], light = 1.45) => b.line(points.map((q) => p(q)), 0, 0.00045, light, 0.2);
  worn([rows[0][1], rows[1][1], bottom, hollow]);
  worn([[top[0] - 0.0004, top[1]], fold, end, [0, end[1]]], 1.35);
  worn([fold, rows[1][1]], 1.3);
  b.moves = MOVES.none;
}

/** The notch down the V's foot, dark, its far side lit. */
function foot(b: Build) {
  b.moves = MOVES.arms;
  const [from, to] = [ARM.ridge[1][1], ARM.outer[1][1] + 0.0004];
  const [z0, z1] = [RISE.arm + 0.0002, RISE.arm - ARM.out + 0.0002];
  b.line([[-0.0004, from + 0.002, z0 - 0.002], [-0.0004, from, z0], [-0.0004, to, z1]], z0, 0.0014, 0.3);
  b.line([[0.0014, from - 0.001, z0], [0.0014, to, z1]], z0, 0.0005, 1.5);
  b.moves = MOVES.none;
}

function rim(b: Build) {
  const z = RISE.rim;
  const [a0, a1] = [-HALF, HALF];
  const [t0, t1] = BAND.tiles;
  b.band([BAND.opening, z], [t0, z], a0, a1, STONE.rim);
  b.arc(BAND.opening + 0.0006, a0, a1, z, 0.0005, 1.35, 0.2);
  // Its outer slope, down to the symbols: small scales, a groove between two.
  const slope = (r: number) => mix(z, RISE.tile, (r - t0) / (BAND.rim - t0));
  b.band([t0, z - 0.0006], [BAND.rim, RISE.tile - 0.0006], a0, a1, STONE.dark);
  b.band([t1, slope(t1)], [BAND.rim, RISE.tile], a0, a1, STONE.ridge);
  b.band([BAND.rim, RISE.tile], [BAND.rim + 0.0004, RISE.ring], a0, a1, STONE.dark);
  const tile = (2 * HALF) / COUNT.tiles;
  for (let i = 0; i < COUNT.tiles; i++) {
    const a = a0 + (i + 0.5) * tile;
    const at = (r: number, way: number): V3 => [...polar(r, a + way * 0.45 * tile), slope(r)];
    scale(b, [at(t1, -1), at(t1, 1), at(t0 + 0.0004, 1), at(t0 + 0.0004, -1)], 0.0032, STONE.rim);
    b.line([polar(t0, a + tile / 2), polar(t1, a + tile / 2)], z - 0.0005, 0.0008, 0.35);
  }
  b.arc(t0, a0, a1, z, 0.0006, 0.5);
  b.arc(t0 - 0.0012, a0, a1, z, 0.0004, 1.35, 0.4);
  // The slots, hollow, each in its outline, its foot catching the light; the screws between two runs. From the seam under the chevron, anticlockwise.
  const [s0, s1] = BAND.slots;
  const pitch = (2 * HALF) / COUNT.slots;
  let n = 0;
  for (const [slots, gaps] of RUNS) {
    for (let i = 0; i < slots; i++, n++) {
      const a = -(n + 0.5) * pitch;
      const at = (across: number, r: number): V2 => polar(r, a + across * pitch);
      const end = 0.0029;
      const cap = (r: number, way: 1 | -1): V2[] => [0, 1, 2, 3, 4].map((k) => at(-way * 0.41 * Math.cos((k * Math.PI) / 4), r + way * end * Math.sin((k * Math.PI) / 4)));
      b.line([...cap(s1 - end, 1), ...cap(s0 + end, -1), at(-0.41, s1 - end)], z, -0.00035, 0.5, 0.8);
      b.line([at(0, s0 + 0.0032), at(0, s1 - 0.0032)], z, 0.0017, 0.4);
      b.line([at(0.14, s0 + 0.003), at(0.14, s1 - 0.005)], z, 0.0004, 1.22, 1);
      b.line([at(-0.14, s0 + 0.0022), at(0.14, s0 + 0.0022)], z, 0.0005, 1.45, 0.3);
    }
    for (let i = 0; i < gaps; i++, n++) {
      const c = polar((s0 + s1) / 2 - 0.0005, -(n + 0.5) * pitch);
      b.line(ring(c, 0.0026, 10), z, -0.0005, 0.42, 0.5);
      b.line(ring(c, 0.0009, 6), z, -0.0006, 0.4, 0.8);
    }
  }
  // The seam; the row of bricks, one to a slot.
  b.line([polar(BAND.opening, 0), polar(t0, 0)], z, 0.0005, 0.35);
  const [k0, k1] = BAND.bricks;
  for (const r of [k0, k1]) b.arc(r, a0, a1, z, 0.00035, 0.5, 0.6);
  for (let i = 0; i < COUNT.slots; i++) b.line([polar(k0, a0 + i * pitch), polar(k1, a0 + i * pitch)], z, 0.00045, 0.45, 0.7);
  // The zigzag, two grooves with a worn edge between; the triangles over its flats, one in the other.
  const [g0, g1] = BAND.zigzag;
  const zig = (t: number, r: number): V2 => polar(r, (-t / ZIGZAG.round) * 2 * HALF);
  for (const [down, half, light, fine] of [[0, 0.0007, 0.4, 0], [0.0021, 0.0006, 0.45, 0.2], [0.00105, 0.0004, 1.4, 0.3]] as const)
    b.line(ZIGZAG.corners.map(([t, up]) => zig(t, mix(g0 + 0.002, g1, up) - down)), z, half, light, fine);
  for (const t of ZIGZAG.triangles)
    for (const [k, half, light, fine] of [[1, 0.0005, 0.42, 0.2], [0.42, 0.0004, 0.45, 0.7]] as const) {
      const mid = g1 - 0.0025;
      const [l, r, d] = [zig(t - 0.46 * k, mid + 0.0025 * k), zig(t + 0.46 * k, mid + 0.0025 * k), zig(t, mid - 0.0043 * k)];
      b.line([l, r, d, l], z, half, light, fine);
    }
}

/** A blade's edges so far along it (degrees): an arc of the ring, then a long point. */
export function bladeEdges(along: number): [number, number] {
  const { inner, outer, sweep, taper } = BLADES;
  const t = Math.max(0, (along - taper) / (sweep - taper));
  // (What of it goes past the middle, shut, is hooked the way it swirls.)
  const near = inner + HOOK * Math.max(0, (t - 0.45) / 0.55) ** 2;
  return [near, near + (outer - inner) * (1 - t ** 1.8)];
}
const HOOK = 0.085;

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

/** How big a sign may be, and how far from the middle it is; how much finer its strokes' tops are than the SVG's, its dark edge and its bevel, in its own units. */
export const SIGN = { wide: 0.086, tall: 0.0615, most: 0.00079, at: 0.8595, fine: 1.1, edge: 2.8, bevel: 0.9 } as const;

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
  const tops = piecesOf(letter, -SIGN.fine, true);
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
