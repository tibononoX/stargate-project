// The ramp in front of Earth's gate and the clamps that hold it, as at Stargate Command (the owner's request, 2026-12-06,
// with pictures of the gate room; no room round them): a deck of steel grating up to the event horizon, a handrail on
// each side with its row of light boxes, three open steel steps down to the floor; beside it, the posts, the arms and
// the base that carry the four red clamps on the ring's edge. Measured as the ground in front of every gate is
// (lib/character/ground.ts), in metres: x to the right from the gate's middle, y up from the floor, z towards the viewer
// from the ring's plane. Seen from in front only: no face is made that can't be seen from there. Drawn by
// lib/glRamp.ts; the experimental character walks on it. Pure.
import { Faces, KIND, hex, plus, unit, type V3 } from './sgcMesh.ts';
import { RING_METRES } from './mount.ts';

/**
 * Its measures, m. Its perspective is the owner's picture's, the gate the ruler: the deck's far edge as wide as the
 * event horizon is where it meets the ring (lib/mount.ts GROUND_LINE), its near edge 2.1 times as wide on the screen and
 * 0.23 of the gate's width lower, its three risers below. Seen from 12 m off as every gate's ground is, that makes it
 * 6.4 m long (`length`) and the eye low, `eye` m over the floor, as the show films it. `top`: the deck's height at the
 * ring, whose lowest point then stands on the floor; `rail`: the handrails' over the deck; `clear`: how far to each side
 * one may walk.
 */
export const RAMP = { half: 1.4, top: 0.42 * 3.35, length: 6.4, rise: 0.2, tread: 0.3, treads: 2, rail: 0.72, clear: 1.28, eye: 1.23 } as const;

/** The deck's near edge, over the first riser. */
const FOOT = RAMP.rise * (RAMP.treads + 1);
export const SLOPE = (FOOT - RAMP.top) / RAMP.length;
/** The deck's height, `z` m in front of the ring. */
export const deckAt = (z: number) => RAMP.top + SLOPE * z;

const COLORS = {
  grating: hex('#3e484b'),
  rim: hex('#9fb0bd'),
  sill: hex('#6d787b'),
  board: hex('#394145'),
  strip: hex('#77838a'),
  bolt: hex('#98a3a8'),
  leg: hex('#2a3033'),
  stringer: hex('#7e8c93'),
  stringerSide: hex('#4a555b'),
  rail: hex('#7489a1'),
  pipe: hex('#8e9aa3'),
  housing: hex('#2c3236'),
  lamp: hex('#f6f9fc'),
  post: hex('#4d585e'),
  postWeb: hex('#414b50'),
  postSide: hex('#343c41'),
  girder: hex('#4b555a'),
  girderEdge: hex('#75828a'),
  girderSide: hex('#333b3f'),
  hole: hex('#1d2225'),
  arm: hex('#5f6b72'),
  cheek: hex('#93a0a8'),
  hose: hex('#9aa5ab'),
  jaw: hex('#b8403f'),
  jawSide: hex('#7d2a2c'),
  jawDeep: hex('#7a2729'),
} as const;

/** The stringers beside the steps open a little towards the viewer: from the deck's corner to the lowest step's end. */
const STRINGER = { out0: 0.06, out1: 0.17, near: 0.02 };
/** The light boxes, end to end under the handrail on its inner side: how many, from where to where along the deck, the joint between two; over the deck, from and to. */
export const LAMPS = { count: 4, from: 0.12, to: 6.24, gap: 0.03, low: 0.47, high: 0.665, inner: 1.33, outer: 1.43 };
const RAIL_X = 1.475;
/** The lower pipe's height over the deck; the posts: down to the deck, or from the light boxes to the pipe. */
const PIPE = 0.26;
const POSTS = { long: [0.1, 3.25, 6.3], short: [1.15, 2.2, 4.3, 5.3] };

function ramp(b: Faces) {
  const { half, length, rail, rise, tread, treads } = RAMP;
  const on = (x: number, z: number, up = 0): V3 => [x, deckAt(z) + up, z];
  const square = unit([0, 1, -SLOPE]);
  const level: V3 = [0, 1, 0];

  // Its legs, seen between the steps.
  const leg = length - 0.5;
  for (const x of [-1.26, -0.5, 0.5, 1.26]) b.face([[x - 0.05, 0, leg], [x + 0.05, 0, leg], [x + 0.05, deckAt(leg) - 0.05, leg], [x - 0.05, deckAt(leg) - 0.05, leg]], COLORS.leg);

  // The deck: its grating, a thin rim along each side, a sill at the ring and one over the steps.
  const edge = half - 0.035;
  b.face([on(-edge, 0), on(edge, 0), on(edge, length), on(-edge, length)], COLORS.grating, KIND.grating, square);
  for (const s of [-1, 1]) b.face([on(s * edge, 0, 0.008), on(s * half, 0, 0.008), on(s * half, length, 0.008), on(s * edge, length, 0.008)], COLORS.rim, KIND.steel, square);
  for (const [z0, z1] of [[0, 0.1], [length - 0.05, length]] as const) b.face([on(-half, z0, 0.01), on(half, z0, 0.01), on(half, z1, 0.01), on(-half, z1, 0.01)], COLORS.sill, KIND.steel, square);

  // A board across: its front, the thin strip of its top that shows.
  const board = (w: number, top: number, z: number, deep: number) => {
    b.face([[-w, top, z - deep], [w, top, z - deep], [w, top, z], [-w, top, z]], COLORS.strip, KIND.steel, level);
    b.face([[-w, top - 0.12, z], [w, top - 0.12, z], [w, top, z], [-w, top, z]], COLORS.board);
  };
  // Under the deck's edge, with its bolts; then each step, open behind.
  b.face([[-half, FOOT - 0.12, length], [half, FOOT - 0.12, length], [half, FOOT + 0.01, length], [-half, FOOT + 0.01, length]], COLORS.board);
  for (const x of [-1.22, -0.61, 0, 0.61, 1.22]) b.disc([x, FOOT - 0.06, length + 0.004], 0.013, COLORS.bolt, 10);
  const near = length + treads * tread;
  board(half + 0.02, FOOT - rise, length + tread, tread - 0.03);
  board(half + STRINGER.out1, FOOT - 2 * rise, near + STRINGER.near, tread - 0.03);

  for (const s of [-1, 1]) {
    // The stringer beside the steps, sloping down with them: its top, its inner side; the lowest step's foot.
    const [a0, a1] = [s * (half - 0.01), s * (half + STRINGER.out0)];
    const [b0, b1] = [s * (half + 0.03), s * (half + STRINGER.out1)];
    const low = FOOT - 2 * rise;
    b.face([[a0, FOOT, length - 0.02], [a1, FOOT, length - 0.02], [b1, low, near], [b0, low, near]], COLORS.stringer);
    b.face([[a0, FOOT, length - 0.02], [b0, low, near], [b0, low - 0.16, near], [a0, FOOT - 0.16, length - 0.02]], COLORS.stringerSide);
    b.face([[b0 - s * 0.04, 0, near + 0.018], [b1, 0, near + 0.018], [b1, low - 0.1, near + 0.018], [b0 - s * 0.1, low - 0.1, near + 0.018]], COLORS.board);

    // The rail: its posts, the pipe along the deck, the handrail, round at its near end, with its joints.
    const x = s * RAIL_X;
    for (const z of POSTS.long) b.tube([on(x, z, -0.02), on(x, z, rail)], 0.021, COLORS.rail, 10);
    for (const z of POSTS.short) b.tube([on(x, z, PIPE), on(x, z, rail)], 0.018, COLORS.pipe, 10);
    b.tube([on(x, POSTS.long[0]!, PIPE), on(x, POSTS.long.at(-1)!, PIPE)], 0.025, COLORS.pipe, 12);
    b.tube([on(x, 0.04, rail), on(x, length, rail)], 0.034, COLORS.rail, 16);
    for (const z of [2.2, 4.3, length - 0.03]) b.tube([on(x, z - 0.03, rail), on(x, z + 0.03, rail)], 0.041, COLORS.rail, 16);

    // The light boxes: each its pane, the joint after it, then what closes the last (the farthest first: their light is
    // drawn without a depth).
    const { count, from, to, gap, low: l, high: h, inner, outer } = LAMPS;
    const long = (to - from + gap) / count - gap;
    const side: V3 = [-s, 0, 0];
    for (let i = 0; i < count; i++) {
      const z0 = from + i * (long + gap);
      const z1 = z0 + long;
      b.face([on(s * inner, z0, l), on(s * inner, z1, l), on(s * inner, z1, h), on(s * inner, z0, h)], COLORS.lamp, KIND.lamp, side);
      if (i < count - 1) b.face([on(s * inner, z1, l), on(s * inner, z1 + gap, l), on(s * inner, z1 + gap, h), on(s * inner, z1, h)], COLORS.housing, KIND.steel, side);
    }
    b.face([on(s * inner, to, l), on(s * outer, to, l), on(s * outer, to, h), on(s * inner, to, h)], COLORS.housing);
    for (const up of [l + 0.055, h - 0.055]) b.disc(plus(on(s * (inner + 0.05), to, up), [0, 0, 0.004]), 0.02, COLORS.bolt, 12);
  }
}

/** The ring's radius, and how high its middle is: its lowest point is on the floor. */
const R = RING_METRES / 2;
/** The posts that carry the clamps: where they stand, in the ring's radii from its middle; what stands on the floor beside the ring. */
const POST = { from: 1.33, to: 1.395, high: 9.5 };
export const BASE = { from: 0.83 * R, to: 1.41 * R, near: 0.34 };
/** The clamps that hold the ring, degrees from its top. */
const CLAMPS = { upper: 57, lower: 94.5 };

/**
 * What holds the gate, on each side (the owner's pictures of the gate room, and of a model of it): a tall post, an arm
 * from it with its hoses to the upper clamp, a bent one on the base to the lower clamp, and the base, with the cradle the
 * ring rests in. Laid out in the ring's radii from its middle, as seen from in front: `u` outwards, `v` down.
 */
function holders(b: Faces) {
  for (const s of [-1, 1]) {
    const at = (u: number, v: number, z = 0): V3 => [s * R * u, R * (1 - v), z];
    const flat = (points: readonly (readonly [number, number])[], z: number) => points.map(([u, v]) => at(u, v, z));
    /** A piece cut from plate, its front at `z`, `deep` m thick. */
    const plate = (points: readonly (readonly [number, number])[], z: number, deep: number, color: keyof typeof COLORS, sides: keyof typeof COLORS) => b.prism(flat(points, z), deep, COLORS[color], COLORS[sides]);
    const rod = (points: readonly (readonly [number, number])[], z: number, r: number, color: keyof typeof COLORS) => b.tube(flat(points, z), r, COLORS[color], 10, [0, 0, 1]);
    /** A hose hanging between two points: `sag` how far it hangs, outwards and down. */
    const hose = (a: readonly [number, number], c: readonly [number, number], sag: readonly [number, number], z: number, r = 0.022) => {
      const m = [(a[0] + c[0]) / 2 + sag[0] * 2, (a[1] + c[1]) / 2 + sag[1] * 2] as const;
      rod(Array.from({ length: 15 }, (_, i) => [0, 1].map((k) => (1 - i / 14) ** 2 * a[k]! + 2 * (i / 14) * (1 - i / 14) * m[k]! + (i / 14) ** 2 * c[k]!) as unknown as [number, number]), z, r, 'hose');
    };

    // The post.
    b.prism([at(POST.from, 1), at(POST.to, 1), [s * R * POST.to, POST.high, 0], [s * R * POST.from, POST.high, 0]], 0.22, COLORS.post, COLORS.postSide);
    b.face([at(POST.from + 0.02, 1, 0.003), at(POST.to - 0.02, 1, 0.003), [s * R * (POST.to - 0.02), POST.high, 0.003], [s * R * (POST.from + 0.02), POST.high, 0.003]], COLORS.postWeb);

    // The upper arm: a box girder, its ribs, its round holes, the stays it hangs from, the shoulder under its end.
    plate([[1.345, -1.035], [0.805, -1.035], [0.805, -0.955], [1.205, -0.8], [1.345, -0.8]], 0.12, 0.36, 'girder', 'girderSide');
    b.face(flat([[1.345, -1.035], [0.805, -1.035], [0.805, -1.02], [1.345, -1.02]], 0.124), COLORS.girderEdge);
    for (const [u, v] of [[1.204, -0.8], [1.07, -0.852], [0.94, -0.903], [0.811, -0.953]] as const) b.face(flat([[u - 0.006, -1.02], [u + 0.006, -1.02], [u + 0.006, v], [u - 0.006, v]], 0.124), COLORS.girderEdge);
    for (const u of [1.272, 1.137, 1.005]) b.disc(at(u, -0.945, 0.124), 0.037 * R, COLORS.hole);
    for (const [u, v] of [[0.95, -1.42], [0.925, -1.5]] as const) rod([[u - 0.02, -1.035], [u + 0.42, v]], 0, 0.011, 'hose');
    plate([[0.945, -0.9], [0.805, -0.95], [0.765, -0.82], [0.8, -0.765], [0.85, -0.765], [0.905, -0.68], [0.955, -0.715], [0.93, -0.8]], 0.06, 0.24, 'arm', 'girderSide');
    hose([1.272, -0.945], [0.95, -0.66], [0.04, 0.1], 0.15);
    hose([1.137, -0.945], [0.955, -0.69], [0.03, 0.05], 0.16);
    hose([1.3, -0.8], [0.99, -0.58], [0.05, 0.075], 0.02, 0.016);

    // The lower one: bent up from the base to its clamp, with its struts; the clamp's motor behind it.
    rod([[1.2, 0.69], [1.2, 0.24], [1.135, 0.13]], 0.02, 0.07, 'arm');
    rod([[1.245, 0.46], [1.31, 0.7]], 0.04, 0.05, 'arm');
    rod([[1.17, 0.49], [1.07, 0.67]], 0.04, 0.026, 'arm');
    plate([[1.15, 0.435], [1.275, 0.435], [1.275, 0.48], [1.15, 0.495]], 0.12, 0.1, 'girder', 'girderSide');
    b.disc(at(1.205, 0.085, 0.04), 0.055 * R, COLORS.girder);
    b.disc(at(1.205, 0.085, 0.044), 0.034 * R, COLORS.arm);
    hose([1.215, 0.13], [1.29, 0.7], [0.045, 0.02], 0.06);

    // A clamp: the red jaw on the ring's edge, ribbed, the plate that carries it.
    for (const degrees of [CLAMPS.upper, CLAMPS.lower]) {
      const a = (degrees * Math.PI) / 180;
      /** `out` radii from the ring's middle, `along` its edge. */
      const on = (out: number, along: number): [number, number] => [out * Math.sin(a) + along * Math.cos(a), -out * Math.cos(a) + along * Math.sin(a)];
      const box = (o0: number, o1: number, a0: number, a1: number) => [on(o0, a0), on(o1, a0), on(o1, a1), on(o0, a1)];
      plate(box(1.095, 1.13, -0.1, 0.1), 0.2, 0.3, 'arm', 'girderSide');
      plate(box(0.968, 1.1, -0.086, 0.086), 0.26, 0.34, 'jaw', 'jawSide');
      for (let i = 0; i < 4; i++)
        for (const [o0, o1] of [[0.981, 1.036], [1.05, 1.088]] as const) {
          const a0 = -0.076 + i * 0.0393;
          b.face(flat(box(o0, o1, a0, a0 + 0.031), 0.264), COLORS.jawDeep);
        }
    }

    // The base: a box girder on its feet, its holes; the cheeks of the cradle the ring rests in (its rollers are behind the rails).
    for (const u of [1.27, 1.12]) {
      plate([[u, 0.85], [u + 0.055, 0.85], [u + 0.005, 1], [u - 0.05, 1]], 0.2, 0.1, 'arm', 'girderSide');
      b.disc(at(u + 0.003, 0.925, 0.204), 0.016 * R, COLORS.hole);
    }
    plate([[1.345, 0.7], [0.965, 0.65], [0.965, 0.87], [1.345, 0.87]], 0.26, 0.5, 'girder', 'girderSide');
    b.face(flat([[1.345, 0.7], [0.965, 0.65], [0.965, 0.664], [1.345, 0.714]], 0.264), COLORS.girderEdge);
    b.face(flat([[1.345, 0.857], [0.965, 0.857], [0.965, 0.87], [1.345, 0.87]], 0.264), COLORS.girderEdge);
    for (const [u, v] of [[1.225, 0.698], [1.1, 0.682]] as const) b.face(flat([[u - 0.006, v], [u + 0.006, v], [u + 0.006, 0.857], [u - 0.006, 0.857]], 0.264), COLORS.girderEdge);
    for (const u of [1.163, 1.035]) b.disc(at(u, 0.772, 0.264), 0.04 * R, COLORS.hole);
    plate([[0.965, 0.6], [0.995, 0.64], [0.985, 1], [0.925, 1]], 0.3, 0.12, 'cheek', 'girderSide');
    plate([[0.965, 0.6], [0.99, 0.628], [0.66, 0.965], [0.6, 0.965]], 0.1, 0.1, 'cheek', 'girderSide');
  }
}

/** The whole of it, and the floor it stands on, last, for the shade it makes there. */
export type RampMesh = { corners: Float32Array; triangles: Uint16Array; /** How many of the triangles' corners are the ramp's: the floor's come last. */ solid: number };
function build(): RampMesh {
  const b = new Faces([0, RAMP.eye, 12]);
  holders(b);
  ramp(b);
  const solid = b.triangles.length;
  const r = Math.max(FOOTPRINT.half, BASE.to) + SHADE_REACH;
  const near = FOOTPRINT.near + SHADE_REACH;
  b.face([[-r, 0, -1.5], [r, 0, -1.5], [r, 0, near], [-r, 0, near]], [0, 0, 0], KIND.floor, [0, 1, 0]);
  return { corners: new Float32Array(b.corners), triangles: new Uint16Array(b.triangles), solid };
}

/** How far on the floor its shade goes, m. */
export const SHADE_REACH = 0.9;
/** What stands on the floor, half its width and its near end: the shade starts there. */
export const FOOTPRINT = { half: RAMP.half + STRINGER.out1, near: RAMP.length + RAMP.treads * RAMP.tread + STRINGER.near };

let made: RampMesh | null = null;
export const rampMesh = (): RampMesh => (made ??= build());
