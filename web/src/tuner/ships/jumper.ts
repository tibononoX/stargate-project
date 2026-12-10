// The puddle jumper (the owner's request, 2026-12-10), its drive pods in: Atlantis's little ship, made to go through a gate. Drawn from the show;
// the pictures the owner gave are of another maker's model, so they only show its sides: nothing of it is measured or traced, and the pattern
// of its plates is ours, in the Ancients' way (long stepped plates, corners cut at 45°). Its hull is one barrel, flat under, its nose cut
// aslant by the windshield's plate; its skin is laid out on a lattice of cells some 9 cm wide (Sheet), each at a level (a plate standing proud,
// a gap sunk in), so every plate is real relief with its walls, and every corner knows which of its cell's edges is a wall's foot, a plate's
// rim or a seam (glShip.ts shades them). Through the glass, its cabin: the seats, the console, its lamps. Each corner: place, normal, colour,
// then where it is in its cell and the cell's size (m), its material, its edges, a number of its own. Pure.

type V3 = [number, number, number];
type P2 = [number, number];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 => mul(a, 1 / (Math.hypot(a[0], a[1], a[2]) || 1));
const mix = (a: V3, b: V3, t: number): V3 => add(a, mul(sub(b, a), t));
/** A number of its own for a thing's number, 0 to 1. */
const own = (n: number) => {
  let h = Math.imul(n ^ 0x9e3779b9, 0x85ebca6b);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

/** Floats a corner. */
export const STRIDE = 16;
/** Materials, as glShip.ts paints them. */
export const MAT = { hull: 0, gap: 1, bezel: 2, glass: 3, cabin: 4, lamp: 5, seat: 6, engine: 7, belly: 8, beacon: 9, floor: 10 } as const;
const COLOURS: Record<number, V3> = {
  [MAT.hull]: [0.5, 0.535, 0.5],
  [MAT.gap]: [0.27, 0.29, 0.27],
  [MAT.bezel]: [0.53, 0.56, 0.52],
  [MAT.glass]: [0.1, 0.11, 0.08],
  [MAT.cabin]: [0.56, 0.52, 0.4],
  [MAT.lamp]: [1, 0.93, 0.62],
  [MAT.seat]: [0.2, 0.19, 0.15],
  [MAT.engine]: [0.86, 0.94, 1],
  [MAT.belly]: [0.14, 0.16, 0.19],
  [MAT.beacon]: [1, 0.16, 0.1],
  [MAT.floor]: [0.2, 0.2, 0.19],
};
/**
 * A corner's edges, as its last float but one carries them: each of its cell's edges (left, right, bottom, top, the diagonal) a kind, in base 4:
 * the foot of a wall, a plate's rim over a drop, a seam between two plates.
 */
export const EDGE = { none: 0, foot: 1, rim: 2, seam: 3 } as const;
/**
 * Added to them: which diagonal its cell is cut along (1 or 2 times `SPLIT`); and, times `CORNERS`, a kind for each of its cell's corners
 * (bottom left, bottom right, top right, top left, in base 4) that a slanted wall goes through, coming from the cells beside it. A wall
 * itself carries `WALL` alone.
 */
export const SPLIT = 1024;
export const CORNERS = 4096;
export const WALL = -1;

/**
 * How big it is, m: made to go through a gate, pods in. Its shape is the owner's pictures' (docs/JUMPER_PLAN.md): a round tube on a low keel,
 * three times as long as it is tall, its nose cut aslant, its rear hatch leaning the same way under the roof's long hood.
 */
export const JUMPER = { long: 8, wide: 3.1, tall: 2.7 } as const;
/** The tube: its radius, how high its axis is; the keel under it: so high, half so wide (where the tube's round side comes down to it). */
const R = JUMPER.wide / 2;
const TALL = JUMPER.tall;
const AXIS = TALL - R;
const KEEL = 0.2;
const KEEL_HALF = Math.sqrt(R * R - (AXIS - KEEL) ** 2);
/** A cell of its skin, m (near enough: each part divides its own size evenly), and a level's height. */
const CELL = 0.0925;
const STEP = 0.04;
const REAR = -JUMPER.long / 2;
const FRONT = JUMPER.long / 2;
/** The nose: its blunt end so high, and where the cut meets the roof, m along (the cut leans some 35° from the ground). */
const LIP = 0.3;
const BROW = FRONT - 3.2;
/** Cells round the tube: half its bottom, a keel's wall, its round; and along it. */
const BOTTOM = 13;
const WALLS = 2;
const ARC = 76;
const NU = 2 * (BOTTOM + WALLS) + ARC;
const NV = 86;
const DZ = JUMPER.long / NV;
/** The first and last corners of the round. */
const ARC0 = BOTTOM + WALLS;
const ARC1 = ARC0 + ARC;
/** How thick the skin is at its rear end, m. */
const SKIN = 0.1;
/** The cabin: its walls so far in from the skin, its floor so high, m. */
const WALL_IN = 0.14;
const FLOOR = 0.5;

/** The nose's cut: a plane from the lip up and back to the roof; `NOSE_UP` runs up it, `NOSE_OUT` looks out of it. */
const NOSE_UP: V3 = unit([0, TALL - LIP, BROW - FRONT]);
const NOSE_OUT: V3 = [0, -NOSE_UP[2], NOSE_UP[1]];
/**
 * The board on it, which holds the windshield, its face in the cut (so its head lies in the roof): so thick behind it; its lattice's middle
 * column, its rows' height, where its row 0 is on its face. Up to
 * its ears (row `EAR`) it is as wide as the tube at its widest, a flat board standing out past the tube's round; above them it is the tube's
 * own cut, a little bigger (`PAST`).
 */
const SLAB = 0.1;
const PAST = 0.03;
const PLATE_MID = 18;
const PLATE_ROWS = 42;
const PLATE_ROW = Math.hypot(TALL - LIP, FRONT - BROW) / PLATE_ROWS;
const PLATE_FOOT: V3 = [0, LIP, FRONT];
const PLATE_ORIGIN = PLATE_FOOT;
const EAR = 25;
const BOARD = R + PAST;
/**
 * The windshield's right half on the board's lattice, from the middle of its foot round to the middle of its head: cells from the board's
 * middle, and up it. Wide at its foot, stepped in to its head, a notch down in the middle of its foot and one in its head.
 */
const WINDOW: readonly P2[] = [[0, 19], [4, 19], [5, 20], [10, 20], [11, 21], [11, 26], [10, 27], [10, 30], [7, 33], [7, 34], [5, 36], [2, 36], [1, 35], [0, 35]];
/** The windshield for glShip.ts, which sets tiles in the frame round it: its outline on the board (m across from the middle, m up it), and the board's frame. */
export const WINDSHIELD = {
  origin: PLATE_ORIGIN,
  up: NOSE_UP,
  outline: [...WINDOW.map(([d, j]): P2 => [d * CELL, j * PLATE_ROW]), ...WINDOW.slice(1, -1).reverse().map(([d, j]): P2 => [-d * CELL, j * PLATE_ROW])],
} as const;

/**
 * The rear. The skin ends leaning: upright at the roof (the hood), then back at a slant down the sides, and steeply under them (two planes:
 * where each is, m along, so high). The hatch is a plane of its own deep under the hood, leaning as the nose does: its foot so far forward.
 */
const sideEnd = (y: number) => REAR + 0.12 + (1.7 - y) * 0.36;
const underEnd = (y: number) => REAR + 0.41 + (0.9 - y) * 1.2;
const HATCH_FOOT: V3 = [0, 0.1, REAR + 1.9];
const HATCH_HEAD: V3 = [0, 2.55, REAR + 0.45];
const HATCH_UP: V3 = unit(sub(HATCH_HEAD, HATCH_FOOT));
const HATCH_OUT: V3 = [0, HATCH_UP[2], -HATCH_UP[1]];
const hatchAt = (y: number) => HATCH_FOOT[2] + ((y - HATCH_FOOT[1]) * (HATCH_HEAD[2] - HATCH_FOOT[2])) / (HATCH_HEAD[1] - HATCH_FOOT[1]);
/** A pod's end at each side of the hatch, its engine's face: from so far out to so far out, so high to so high, m; where it is, m along. */
export const ENGINE = { x: [0.78, 1.28], y: [0.86, 1.52], z: REAR + 0.5 } as const;

type Plane = { n: V3; d: number };
type Corner = { p: V3; n: V3; l: P2 };
const FAR: P2 = [500, 500];

/** A polygon cut by a plane: what is on its `n·p <= d` side. */
function cut(c: readonly Corner[], pl: Plane): Corner[] {
  const out: Corner[] = [];
  for (let i = 0; i < c.length; i++) {
    const [a, b] = [c[i]!, c[(i + 1) % c.length]!];
    const [da, db] = [dot(pl.n, a.p) - pl.d, dot(pl.n, b.p) - pl.d];
    if (da <= 0) out.push(a);
    if ((da < 0 && db > 0) || (da > 0 && db < 0)) {
      const t = da / (da - db);
      out.push({ p: mix(a.p, b.p, t), n: unit(mix(a.n, b.n, t)), l: [a.l[0] + (b.l[0] - a.l[0]) * t, a.l[1] + (b.l[1] - a.l[1]) * t] });
    }
  }
  return out;
}

type How = { size?: P2; edges?: number; seed?: number; clip?: readonly Plane[]; facing?: V3 };
class Mesh {
  out: number[] = [];
  /** A convex polygon, its corners in either order: turned to face `facing` (or its corners' normals). */
  poly(corners: readonly Corner[], col: V3, mat: number, how: How = {}) {
    let c = corners as Corner[];
    for (const pl of how.clip ?? []) {
      c = cut(c, pl);
      if (c.length < 3) return;
    }
    const g: V3 = [0, 0, 0];
    for (let i = 0; i < c.length; i++) {
      const [a, b] = [c[i]!.p, c[(i + 1) % c.length]!.p];
      g[0] += (a[1] - b[1]) * (a[2] + b[2]);
      g[1] += (a[2] - b[2]) * (a[0] + b[0]);
      g[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    if (Math.hypot(g[0], g[1], g[2]) < 1e-10) return;
    const want = how.facing ?? c.reduce<V3>((s, q) => add(s, q.n), [0, 0, 0]);
    if (dot(g, want) < 0) c = [...c].reverse();
    const [su, sv] = how.size ?? [1000, 1000];
    for (let k = 1; k + 1 < c.length; k++) for (const q of [c[0]!, c[k]!, c[k + 1]!]) this.out.push(...q.p, ...q.n, ...col, q.l[0], q.l[1], su, sv, mat, how.edges ?? 0, how.seed ?? 0);
  }
  /** A flat one, facing `n`. */
  flat(points: readonly V3[], n: V3, col: V3, mat: number, how: How = {}) {
    this.poly(points.map((p) => ({ p, n, l: FAR })), col, mat, { ...how, facing: n });
  }
  /** A box between two corners, turned and moved by `to` if given; `open` leaves faces out (-x, +x, -y, +y, -z, +z). */
  box(lo: V3, hi: V3, col: V3, mat: number, to: (p: V3) => V3 = (p) => p, open = '') {
    const at = (x: number, y: number, z: number) => to([x ? hi[0] : lo[0], y ? hi[1] : lo[1], z ? hi[2] : lo[2]]);
    const middle = to(mix(lo, hi, 0.5));
    const faces: [string, V3[]][] = [
      ['-x', [at(0, 0, 0), at(0, 0, 1), at(0, 1, 1), at(0, 1, 0)]],
      ['+x', [at(1, 0, 0), at(1, 1, 0), at(1, 1, 1), at(1, 0, 1)]],
      ['-y', [at(0, 0, 0), at(1, 0, 0), at(1, 0, 1), at(0, 0, 1)]],
      ['+y', [at(0, 1, 0), at(0, 1, 1), at(1, 1, 1), at(1, 1, 0)]],
      ['-z', [at(0, 0, 0), at(0, 1, 0), at(1, 1, 0), at(1, 0, 0)]],
      ['+z', [at(0, 0, 1), at(1, 0, 1), at(1, 1, 1), at(0, 1, 1)]],
    ];
    for (const [name, f] of faces) {
      if (open.includes(name)) continue;
      const n = unit(cross(sub(f[1]!, f[0]!), sub(f[2]!, f[0]!)));
      const out = dot(n, sub(f[0]!, middle)) < 0 ? mul(n, -1) : n;
      this.flat(f, out, col, mat);
    }
  }
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The skin: a lattice of cells, each at its level.

type Half = { level: number; mat: number; tone: number; id: number; gone: boolean };
type Put = { level?: number; raise?: number; mat?: number; tone?: number; id?: number; gone?: boolean };
type Piece = { half: 0 | 1; corners: readonly P2[]; edges: readonly { a: number; b: number; side: number }[] };
// A cell whole, or cut along a diagonal: '/' into its lower right (half 0) and upper left; '\' into its lower left (half 0) and upper right.
// Each piece's edges: which of the cell's (0 left, 1 right, 2 bottom, 3 top, 4 the diagonal).
const WHOLE: Piece = { half: 0, corners: [[0, 0], [1, 0], [1, 1], [0, 1]], edges: [{ a: 0, b: 1, side: 2 }, { a: 1, b: 2, side: 1 }, { a: 2, b: 3, side: 3 }, { a: 3, b: 0, side: 0 }] };
const CUT: readonly (readonly Piece[])[] = [
  [WHOLE],
  [
    { half: 0, corners: [[0, 0], [1, 0], [1, 1]], edges: [{ a: 0, b: 1, side: 2 }, { a: 1, b: 2, side: 1 }, { a: 2, b: 0, side: 4 }] },
    { half: 1, corners: [[0, 0], [1, 1], [0, 1]], edges: [{ a: 0, b: 1, side: 4 }, { a: 1, b: 2, side: 3 }, { a: 2, b: 0, side: 0 }] },
  ],
  [
    { half: 0, corners: [[0, 0], [1, 0], [0, 1]], edges: [{ a: 0, b: 1, side: 2 }, { a: 1, b: 2, side: 4 }, { a: 2, b: 0, side: 0 }] },
    { half: 1, corners: [[1, 0], [1, 1], [0, 1]], edges: [{ a: 0, b: 1, side: 1 }, { a: 1, b: 2, side: 3 }, { a: 2, b: 0, side: 4 }] },
  ],
];
/** Which half of a cell cut so touches its edge (left, right, bottom, top). */
const TOUCHES: readonly (readonly number[])[] = [[0, 0, 0, 0], [1, 0, 0, 1], [0, 1, 0, 1]];

const inside = (poly: readonly P2[], x: number, y: number) => {
  let odd = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [a, b] = [poly[i]!, poly[j]!];
    if (a[1] > y !== b[1] > y && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]) odd = !odd;
  }
  return odd;
};
/** A plate's outline on the lattice: from a corner, so many cells right, left, up, down or aslant ('r12 ur2 u3 ...'); it closes by itself. */
const WAYS: Record<string, P2> = { r: [1, 0], l: [-1, 0], u: [0, 1], d: [0, -1], ur: [1, 1], ul: [-1, 1], dr: [1, -1], dl: [-1, -1] };
export function path(x: number, y: number, moves: string): P2[] {
  const out: P2[] = [[x, y]];
  for (const move of moves.split(' ')) {
    const [, way, n] = /^([a-z]+)(\d+)$/.exec(move) ?? [];
    const d = WAYS[way ?? ''];
    if (!d) throw new Error(`A plate's outline: "${move}"?`);
    x += d[0] * Number(n);
    y += d[1] * Number(n);
    out.push([x, y]);
  }
  const [last, first] = [out[out.length - 1]!, out[0]!];
  if (last[0] === first[0] && last[1] === first[1]) out.pop();
  return out;
}
const rect = (x0: number, y0: number, x1: number, y1: number): P2[] => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
/**
 * An outline made bigger: its straight edges moved out by `by` cells, its slanted ones by `aslant` cells along the lattice (so every corner
 * stays on a lattice point).
 */
export function grown(poly: readonly P2[], by: number, aslant: number): P2[] {
  let area = 0;
  for (let i = 0; i < poly.length; i++) area += poly[i]![0] * poly[(i + 1) % poly.length]![1] - poly[(i + 1) % poly.length]![0] * poly[i]![1];
  const turn = Math.sign(area) || 1;
  // Each edge's line, moved out: a point on it, and its way.
  const lines = poly.map((a, i) => {
    const b = poly[(i + 1) % poly.length]!;
    const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    const out: P2 = [Math.sign(dy) * turn, -Math.sign(dx) * turn];
    const far = dx !== 0 && dy !== 0 ? aslant : by;
    // (A slanted edge moves along x alone: as far as along both, each half as much.)
    return { p: (dx !== 0 && dy !== 0 ? [a[0] + out[0] * far, a[1]] : [a[0] + out[0] * far, a[1] + out[1] * far]) as P2, d: [dx, dy] as P2 };
  });
  return lines.map((l, i) => {
    const m = lines[(i + lines.length - 1) % lines.length]!;
    const det = m.d[0] * l.d[1] - m.d[1] * l.d[0];
    if (Math.abs(det) < 1e-9) return l.p;
    const t = ((l.p[0] - m.p[0]) * l.d[1] - (l.p[1] - m.p[1]) * l.d[0]) / det;
    return [Math.round(m.p[0] + m.d[0] * t), Math.round(m.p[1] + m.d[1] * t)] as P2;
  });
}
/** A rectangle, its corners cut by so many cells. */
const oct = (x0: number, y0: number, x1: number, y1: number, c = 1): P2[] => [[x0 + c, y0], [x1 - c, y0], [x1, y0 + c], [x1, y1 - c], [x1 - c, y1], [x0 + c, y1], [x0, y1 - c], [x0, y0 + c]];

class Sheet {
  readonly halves: Half[];
  readonly split: Uint8Array;
  /** What cuts it. */
  clip: Plane[] = [];
  /** How far down the walls of a hole in it go, and where its panes of glass are (levels; none: no glass). */
  sill = -4;
  glass: number | null = null;
  /** Its own bottom edge (row 0) is a wall down to this level, if given: an end that shows. */
  brink: number | null = null;
  private plates = 100;
  constructor(
    readonly nu: number,
    readonly nv: number,
    /** It goes right round: its last column meets its first. */
    readonly round: boolean,
    /** A lattice point's place, the way it is raised, the way it faces for the cell it is drawn for, and a cell's size, m. */
    readonly at: (i: number, j: number) => V3,
    readonly off: (i: number, j: number) => V3,
    readonly facing: (i: number, j: number, ci: number) => V3,
    readonly size: (ci: number, cj: number) => P2,
  ) {
    this.halves = Array.from({ length: nu * nv * 2 }, () => ({ level: 0, mat: MAT.hull, tone: 1, id: 0, gone: false }));
    this.split = new Uint8Array(nu * nv);
  }

  /** Lays a plate: every cell in the outline (its corners on lattice points, its edges straight or at 45°) is put at a level, of a material. */
  fill(poly: readonly P2[], put: Put) {
    for (let i = 0; i < poly.length; i++) {
      const [a, b] = [poly[i]!, poly[(i + 1) % poly.length]!];
      const [dx, dy] = [Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])];
      if (dx > 1e-9 && dy > 1e-9 && Math.abs(dx - dy) > 1e-9) throw new Error(`A plate's edge is neither straight nor at 45°: ${a} to ${b}`);
    }
    const id = put.id ?? ++this.plates;
    const tone = put.tone ?? 0.94 + 0.12 * own(id);
    const [xs, ys] = [poly.map((p) => p[0]), poly.map((p) => p[1])];
    const [i0, i1] = [Math.max(0, Math.floor(Math.min(...xs))), Math.min(this.nu, Math.ceil(Math.max(...xs)))];
    const [j0, j1] = [Math.max(0, Math.floor(Math.min(...ys))), Math.min(this.nv, Math.ceil(Math.max(...ys)))];
    for (let cj = j0; cj < j1; cj++)
      for (let ci = i0; ci < i1; ci++) {
        const [n, e, s, w] = [inside(poly, ci + 0.5, cj + 0.8), inside(poly, ci + 0.8, cj + 0.5), inside(poly, ci + 0.5, cj + 0.2), inside(poly, ci + 0.2, cj + 0.5)];
        const count = Number(n) + Number(e) + Number(s) + Number(w);
        if (!count) continue;
        const k = cj * this.nu + ci;
        const set = (h: number) => {
          const was = this.halves[k * 2 + h]!;
          this.halves[k * 2 + h] = { level: put.level ?? was.level + (put.raise ?? 0), mat: put.mat ?? was.mat, tone, id, gone: put.gone ?? was.gone };
        };
        const cutAs = (way: number) => {
          if (this.split[k] === way) return;
          if (this.split[k] !== 0) this.halves[k * 2 + 1] = { ...this.halves[k * 2]! };
          this.split[k] = way;
        };
        if (count < 4 && n === w && s === e && n !== s) {
          cutAs(1);
          set(n ? 1 : 0);
        } else if (count < 4 && n === e && s === w && n !== s) {
          cutAs(2);
          set(n ? 1 : 0);
        } else if (count >= 2) {
          set(0);
          set(1);
          const [a, b] = [this.halves[k * 2]!, this.halves[k * 2 + 1]!];
          if (a.level === b.level && a.mat === b.mat && a.gone === b.gone) this.split[k] = 0;
        }
      }
  }

  /** The half of the cell across one of a cell's edges that touches it; none past the sheet's own edge. */
  private across(ci: number, cj: number, side: number): Half | null {
    let [i, j] = [ci + (side === 0 ? -1 : side === 1 ? 1 : 0), cj + (side === 2 ? -1 : side === 3 ? 1 : 0)];
    if (this.round) i = (i + this.nu) % this.nu;
    if (i < 0 || i >= this.nu || j < 0 || j >= this.nv) return null;
    const k = j * this.nu + i;
    // (The edge it touches is the opposite one.)
    return this.halves[k * 2 + TOUCHES[this.split[k]!]![side ^ 1]!]!;
  }

  /** Every piece of every cell that is there: its cell, itself, its half. */
  private *pieces(): Generator<{ ci: number; cj: number; k: number; piece: Piece; half: Half }> {
    for (let cj = 0; cj < this.nv; cj++)
      for (let ci = 0; ci < this.nu; ci++) {
        const k = cj * this.nu + ci;
        for (const piece of CUT[this.split[k]!]!) yield { ci, cj, k, piece, half: this.halves[k * 2 + piece.half]! };
      }
  }

  private corner(ci: number, cj: number, [du, dv]: P2, level: number, [wu, wv]: P2): Corner {
    const [i, j] = [ci + du, cj + dv];
    return { p: add(this.at(i, j), mul(this.off(i, j), level * STEP)), n: this.facing(i, j, ci), l: [du * wu, dv * wv] };
  }

  /** Its cells as triangles: each at its level, a wall wherever one stands over its neighbour, the glass where it is gone. */
  emit(solid: Mesh, glass: Mesh, clip: readonly Plane[] = this.clip) {
    for (const { ci, cj, k, piece, half } of this.pieces()) {
      const size = this.size(ci, cj);
      if (half.gone) {
        if (this.glass !== null) glass.poly(piece.corners.map((c) => this.corner(ci, cj, c, this.glass!, size)), COLOURS[MAT.glass]!, MAT.glass, { clip });
        continue;
      }
      // (What stands proud is a little paler, what is sunk a little darker.)
      const col = mul(COLOURS[half.mat]!, half.tone * (1 + 0.03 * Math.max(-2, Math.min(3, half.level))));
      let edges = this.split[k]! * SPLIT;
      const middle = piece.corners.reduce<V3>((s, c) => add(s, mul(this.corner(ci, cj, c, 0, size).p, 1 / piece.corners.length)), [0, 0, 0]);
      // A slanted wall through one of its corners, from the cells beside it cut that way: its foot or its rim runs on into this cell.
      if (piece === WHOLE)
        for (let c = 0; c < 4; c++) {
          // (Bottom left and top right: cells cut '\'; the other two: '/'. The half of theirs that is across the wall.)
          const [way, other] = [c % 2 === 0 ? 2 : 1, c === 0 ? 0 : c === 1 ? 0 : 1];
          for (const side of [c === 0 || c === 3 ? 0 : 1, c < 2 ? 2 : 3]) {
            let [i, j] = [ci + (side === 0 ? -1 : side === 1 ? 1 : 0), cj + (side === 2 ? -1 : side === 3 ? 1 : 0)];
            if (this.round) i = (i + this.nu) % this.nu;
            if (i < 0 || i >= this.nu || j < 0 || j >= this.nv || this.split[j * this.nu + i] !== way) continue;
            const across = this.halves[(j * this.nu + i) * 2 + other]!;
            const kind = across.gone || across.level < half.level - 0.01 ? EDGE.rim : across.level > half.level + 0.01 ? EDGE.foot : EDGE.none;
            if (kind) {
              edges += kind * 4 ** c * CORNERS;
              break;
            }
          }
        }
      for (const e of piece.edges) {
        const next = e.side === 4 ? this.halves[k * 2 + 1 - piece.half]! : this.across(ci, cj, e.side);
        const brink = !next && e.side === 2 && cj === 0 && this.brink !== null;
        if (!next && !brink) continue;
        const lower = !next || next.gone || next.level < half.level - 0.01;
        edges += (lower ? EDGE.rim : next.level > half.level + 0.01 ? EDGE.foot : next.id !== half.id ? EDGE.seam : EDGE.none) * 4 ** e.side;
        if (!lower) continue;
        // Its wall down to its neighbour (or to the sill of a hole, or down its own brink), facing it.
        const to = !next ? this.brink! : next.gone ? this.sill : next.level;
        const [a, b] = [piece.corners[e.a]!, piece.corners[e.b]!];
        const [a1, b1, b0, a0] = [this.corner(ci, cj, a, half.level, size).p, this.corner(ci, cj, b, half.level, size).p, this.corner(ci, cj, b, to, size).p, this.corner(ci, cj, a, to, size).p];
        const out = sub(mix(this.corner(ci, cj, a, 0, size).p, this.corner(ci, cj, b, 0, size).p, 0.5), middle);
        let n = unit(cross(sub(b1, a1), sub(a0, a1)));
        if (dot(n, out) < 0) n = mul(n, -1);
        const [long, high] = [Math.hypot(...sub(b1, a1)), (half.level - to) * STEP];
        solid.poly([{ p: a1, n, l: [0, high] }, { p: b1, n, l: [long, high] }, { p: b0, n, l: [long, 0] }, { p: a0, n, l: [0, 0] }], col, half.mat, { size: [long, high], edges: WALL, clip, facing: n });
      }
      solid.poly(piece.corners.map((c) => this.corner(ci, cj, c, half.level, size)), col, half.mat, { size, edges, seed: own(k * 2 + piece.half), clip });
    }
  }

  /** Its other side, where it is not gone: one flat face at a level, facing away. */
  back(solid: Mesh, level: number, col: V3, mat: number, clip: readonly Plane[]) {
    for (const { ci, cj, piece, half } of this.pieces()) {
      if (half.gone) continue;
      const c = piece.corners.map((q) => this.corner(ci, cj, q, level, this.size(ci, cj)));
      const n = mul(c[0]!.n, -1);
      solid.poly(c.map((q) => ({ ...q, n, l: FAR })), col, mat, { clip, facing: n });
    }
  }
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The tube's section.

/**
 * The tube's section, a ring of corners from the middle of its bottom, out to the right (+x), up the keel's wall, round the tube and back:
 * where each is, the way each of its faces looks, the way each corner looks (the face's own at a crease) and is pushed out so both its faces
 * move as far.
 */
function ring() {
  const from = -Math.asin((AXIS - KEEL) / R);
  const at: P2[] = [];
  for (let k = 0; k < BOTTOM; k++) at.push([(KEEL_HALF * k) / BOTTOM, 0]);
  for (let k = 0; k < WALLS; k++) at.push([KEEL_HALF, (KEEL * k) / WALLS]);
  for (let k = 0; k <= ARC; k++) {
    const t = from + ((Math.PI - 2 * from) * k) / ARC;
    at.push([R * Math.cos(t), AXIS + R * Math.sin(t)]);
  }
  for (let k = 1; k <= WALLS; k++) at.push([-KEEL_HALF, KEEL * (1 - k / WALLS)]);
  for (let k = 1; k <= BOTTOM; k++) at.push([-KEEL_HALF * (1 - k / BOTTOM), 0]);
  // (The same on both sides, to the last digit.)
  for (let i = 0; i <= NU / 2; i++) {
    const [a, b] = [at[i]!, at[NU - i]!];
    const [x, y] = [(a[0] - b[0]) / 2, (a[1] + b[1]) / 2];
    at[i] = [x, y];
    at[NU - i] = [-x, y];
  }
  // Each face looks out: the ring goes round anticlockwise seen from the front.
  const face: P2[] = [];
  const wide: number[] = [];
  for (let c = 0; c < NU; c++) {
    const [dx, dy] = [at[c + 1]![0] - at[c]![0], at[c + 1]![1] - at[c]![1]];
    const l = Math.hypot(dx, dy);
    face.push([dy / l, -dx / l]);
    wide.push(l);
  }
  const looks: P2[] = [];
  const out: P2[] = [];
  const crease: boolean[] = [];
  for (let i = 0; i <= NU; i++) {
    const [a, b] = [face[(i - 1 + NU) % NU]!, face[i % NU]!];
    const cos = a[0] * b[0] + a[1] * b[1];
    const l = Math.hypot(a[0] + b[0], a[1] + b[1]);
    looks.push([(a[0] + b[0]) / l, (a[1] + b[1]) / l]);
    out.push([(a[0] + b[0]) / (1 + cos), (a[1] + b[1]) / (1 + cos)]);
    crease.push(cos < Math.cos((14 * Math.PI) / 180));
  }
  return { at, face, wide, looks, out, crease };
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The ship.

/** Where its cabin's lamps are overhead, fore and aft, for glShip.ts's light in it. */
export const LAMPS: readonly V3[] = [[0, TALL - WALL_IN - 0.3, FRONT - 3.2], [0, TALL - WALL_IN - 0.3, REAR + 3]];

export type Jumper = {
  /** Its hull and cabin, and its panes of glass (drawn after, see-through): triangles, STRIDE floats a corner. */
  solid: Float32Array;
  glass: Float32Array;
  /** A sphere that holds it. */
  centre: V3;
  radius: number;
};

/** The puddle jumper, its pods in, on its keel at y = 0, its nose towards +z. */
export function makeJumper(): Jumper {
  const solid = new Mesh();
  const glass = new Mesh();
  const r = ring();
  const [up, fore] = [NOSE_UP, NOSE_OUT];
  const nose: Plane = { n: fore, d: dot(fore, PLATE_FOOT) };
  const cutAt = (y: number) => FRONT - ((y - LIP) * (FRONT - BROW)) / (TALL - LIP);
  // The skin's rear end: what is kept is ahead of both leaning planes.
  const sidePlane: Plane = { n: [0, -0.36, -1], d: -(sideEnd(0)) };
  const underPlane: Plane = { n: [0, -1.2, -1], d: -(underEnd(0)) };
  const HULL = COLOURS[MAT.hull]!;
  /** A corner of the ring, pushed in or out by so much, so far along. */
  const ringAt = (i: number, by: number, z: number): V3 => [r.at[i]![0] + by * r.out[i]![0], r.at[i]![1] + by * r.out[i]![1], z];

  // --- The tube and its keel.
  const barrel = new Sheet(
    NU,
    NV,
    true,
    (i, j) => [r.at[i]![0], r.at[i]![1], REAR + j * DZ],
    (i) => [r.out[i]![0], r.out[i]![1], 0],
    (i, _j, ci) => (r.crease[i] ? [r.face[ci]![0], r.face[ci]![1], 0] : [r.looks[i]![0], r.looks[i]![1], 0]),
    (ci) => [r.wide[ci]!, DZ],
  );
  barrel.clip = [nose, sidePlane, underPlane];
  // (Its rear end shows at the roof: the hood's edge, as thick as the skin.)
  barrel.brink = -SKIN / STEP;
  // Laid out on a side seen from outside: `s` cells along from the rear, `q` cells up from the keel's foot (under it: below 0; the keel's
  // wall to 2; the tube's widest about 13; the roof's middle at 40). Both sides the same.
  const side = (poly: readonly P2[], put: Put) => {
    const id = put.id ?? 1000 + 7 * poly.length + Math.round(13 * poly[0]![0] + 131 * poly[0]![1]) + Math.round(1000 * (put.level ?? put.raise ?? 0));
    barrel.fill(poly.map(([s, q]): P2 => [BOTTOM + q, s]), { ...put, id });
    barrel.fill(poly.map(([s, q]): P2 => [NU - BOTTOM - q, s]), { ...put, id });
  };
  const TOP = WALLS + ARC / 2;
  /** How high the skin is, so many cells up a side, and where the nose's cut is there, in cells along. */
  const highAt = (q: number) => r.at[BOTTOM + Math.max(0, Math.min(TOP, q))]![1];
  const cutS = (q: number) => (cutAt(Math.max(LIP, highAt(q))) - REAR) / DZ;
  // Its skin in three lengths and four bands up each side, a seam between any two: under it, its sides to the pods' upper edge, the
  // shell over them, the roof.
  const [lengths, bands] = [[0, 30, 54, NV], [-BOTTOM, WALLS, 20, 30, TOP]];
  for (let a = 0; a < 3; a++) for (let b = 0; b < 4; b++) side(rect(lengths[a]!, bands[b]!, lengths[a + 1]!, bands[b + 1]!), { id: 1 + a * 4 + b, tone: 0.975 + 0.05 * own(77 + a * 4 + b) });
  // The hood's edge over the rear.
  side(rect(0, 20, 2, TOP), { level: 1.5 });
  // Under it: a bay sunk in, its machinery, a keel, two red lamps.
  side([[19, -BOTTOM], [75, -BOTTOM], [75, -4], [74, -3], [20, -3], [19, -4]], { level: -4, mat: MAT.belly, tone: 1 });
  for (const s0 of [23, 51]) {
    side(oct(s0, -11, s0 + 18, -6, 1), { raise: 1.2, tone: 1.25 });
    for (let s = s0 + 2; s < s0 + 16; s += 2) side(rect(s, -10, s + 1, -7), { raise: 1.3, tone: 1.9 });
  }
  side(rect(21, -BOTTOM, 73, -12), { raise: 1.6, tone: 1.5 });
  side(rect(45, -BOTTOM, 47, -12), { raise: 0.3, mat: MAT.beacon, tone: 1 });
  side(path(43, -10, 'r5 ur1 u2 ul1 l5 dl1 d2'), { raise: 2, tone: 1.4 });

  // The drive pods, in: each side's two covers lie flush in the tube's lower side, from its keel up past its widest, a seam round each.
  side([[0, 2], [21, 2], [21, 20], [0, 20]], { tone: 1.02 });
  side([[21, 2], [35, 2], [39, 6], [39, 15], [34, 20], [21, 20]], { tone: 0.97 });
  side(path(3, 5, 'r14 ur2 u2 ul1 l6 dl1 l8'), { raise: 1 });
  side(path(5, 12, 'r6 ur1 r7 u4 ul1 l12 dl1'), { raise: 1 });
  side(rect(8, 14, 16, 16), { raise: -0.6 });
  side(path(24, 5, 'r9 ur3 u2 ul1 l4 dl1 l5 dl1'), { raise: 1 });
  side(path(24, 13, 'r11 ur1 u1 ul3 l8 dl1'), { raise: 1 });

  // Over them, the shell: a belt along its edge, long stepped plates, and the six-sided one, which comes down over the pods' edge.
  side(path(2, 21, 'r21 ur1 ul1 l21'), { level: 1 });
  side(path(3, 25, 'r18 ur2 u2 l6 ul1 l12 dl1'), { level: 1 });
  side(path(27, 27, 'r13 ur1 u2 ul1 l13 dl1 d2'), { level: 1 });
  side(path(44, 25, 'r11 ul4 l6 dl1'), { level: 1 });
  side(path(30, 15, 'r8 ur4 u1 ul4 l8 dl4 d1'), { level: 1.5 });
  side(path(31, 17, 'r6 ur2 u1 ul2 l6 dl2 d1'), { raise: -0.6 });
  // The roof: its spine, a ridge on it.
  side(path(8, TOP - 6, 'r34 ur3 u3 l41 d4 dr2'), { level: 1 });
  side(path(10, TOP - 2, 'r17 ur1 u1 l19 d1'), { raise: 1 });
  // The nose's sides: plates that end aslant, as the cut does.
  const nosePlate = (q0: number, q1: number, s0: number) => {
    const s1 = Math.min(78, Math.floor(Math.min(cutS(q0), cutS(q1) + (q1 - q0))) - 3);
    const top = s1 - (q1 - q0);
    if (top - s0 < 3) return;
    side([[s0 + 1, q0], [s1, q0], [top, q1], [s0 + 1, q1], [s0, q1 - 1], [s0, q0 + 1]], { level: 1 });
    // (A sunk panel in it, where it is big enough.)
    if (q1 - q0 >= 5 && top - s0 >= 6) side([[s0 + 2, q0 + 1], [s1 - 2, q0 + 1], [top, q1 - 1], [s0 + 2, q1 - 1]], { raise: -0.5 });
  };
  nosePlate(4, 8, 42);
  nosePlate(10, 15, 44);
  nosePlate(17, 22, 46);
  barrel.emit(solid, glass);

  // Its rear end where it leans: the skin's thickness, a lip standing a little proud; and its inner side, as far in as the hatch.
  const ahead: Plane = { n: [0, 0, -1], d: -REAR };
  // (What is behind the hatch's plane: under the hood.)
  const hatch: Plane = { n: mul(HATCH_OUT, -1), d: -dot(HATCH_OUT, HATCH_FOOT) };
  const LIP_OUT = 0.065;
  for (let c = 0; c < NU; c++) {
    for (const [end, other] of [[sideEnd, underPlane], [underEnd, sidePlane]] as const) {
      const at = (i: number, by: number): V3 => {
        const p = ringAt(i, by, 0);
        return [p[0], p[1], end(p[1])];
      };
      // (The lip stands proud round the tube, not under the keel.)
      const [o0, o1] = [c >= ARC0 ? LIP_OUT : 0, c < ARC1 ? LIP_OUT : 0];
      const n = unit(cross(sub(at(c + 1, o1), at(c, o0)), sub(at(c, -SKIN), at(c, o0))));
      solid.flat([at(c, c >= ARC0 && c <= ARC1 ? LIP_OUT : 0), at(c + 1, c + 1 >= ARC0 && c + 1 <= ARC1 ? LIP_OUT : 0), at(c + 1, -SKIN), at(c, -SKIN)], n[2] > 0 ? mul(n, -1) : n, mul(HULL, 0.96), MAT.hull, { clip: [other, ahead, nose] });
    }
    if (c < ARC0 || c >= ARC1) continue;
    const inner = (i: number, z: number): Corner => ({ p: ringAt(i, -SKIN, z), n: [-r.looks[i]![0], -r.looks[i]![1], 0], l: FAR });
    solid.poly([inner(c, REAR), inner(c + 1, REAR), inner(c + 1, REAR + 2.2), inner(c, REAR + 2.2)], mul(HULL, 0.74), MAT.hull, { clip: [sidePlane, underPlane, hatch] });
  }

  // --- The board on the nose's cut: as wide as the tube up to its ears, the tube's own cut above them; a band round its edge; in it the
  // windshield in its frame, and under that the nose's plates.
  const cabin: Plane[] = [{ n: [0, -1, 0], d: -FLOOR }];
  for (let c = ARC0; c < ARC1; c++) cabin.push({ n: [r.face[c]![0], r.face[c]![1], 0], d: r.face[c]![0] * r.at[c]![0] + r.face[c]![1] * r.at[c]![1] - WALL_IN });
  const inner: Plane = { n: fore, d: nose.d - 0.09 };
  {
    const [NI, NJ, MID, db, origin] = [36, PLATE_ROWS + 1, PLATE_MID, PLATE_ROW, PLATE_ORIGIN];
    const plate = new Sheet(NI, NJ, false, (i, j) => add(origin, [(i - MID) * CELL, up[1] * j * db, up[2] * j * db]), () => fore, () => fore, () => [CELL, db]);
    plate.sill = -0.09 / STEP;
    plate.glass = -0.02 / STEP;
    /** A place on the board's face: so far across, so far up it, so far out of it. */
    const on = ([a, b]: P2, out = 0): V3 => add(origin, [a, up[1] * b + fore[1] * out, up[2] * b + fore[2] * out]);
    const ear = EAR * db;
    // Its outline, anticlockwise from its foot's right corner: the flat board's side, the ear's step in, then the tube's own cut over the top.
    const arch: P2[] = [];
    const first = Math.asin((LIP + ear * up[1] - AXIS) / R);
    for (let k = 0; k <= 40; k++) {
      const t = first + ((Math.PI - 2 * first) * k) / 40;
      arch.push([(R + PAST) * Math.cos(t), (AXIS + R * Math.sin(t) - LIP) / up[1] + (k === 0 || k === 40 ? 0 : PAST * Math.sin(t))]);
    }
    const outline: P2[] = [[BOARD, 0], [BOARD, ear], ...arch, [-BOARD, ear], [-BOARD, 0]];
    // What cuts its cells: its lower part a rectangle, its upper part the arch.
    const edgeOf = (a: P2, b: P2): Plane => {
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
      const n: V3 = [(b[1] - a[1]) / l, (-(b[0] - a[0]) / l) * up[1], (-(b[0] - a[0]) / l) * up[2]];
      return { n, d: dot(n, on(a)) };
    };
    const low: Plane[] = [edgeOf([BOARD, 0], [BOARD, ear]), edgeOf([-BOARD, ear], [-BOARD, 0]), { n: up, d: dot(up, on([0, ear])) }];
    const high: Plane[] = [{ n: mul(up, -1), d: -dot(up, on([0, ear])) }, ...arch.slice(0, -1).map((a, k) => edgeOf(a, arch[k + 1]!))];
    // Its rim all round, what is under its overhang, and a band along its edge, standing a little proud.
    const [band, proud] = [0.21, 0.03];
    const N = outline.length;
    const inward = outline.map((p, k) => {
      const [a, b] = [outline[(k + N - 1) % N]!, outline[(k + 1) % N]!];
      const n1: P2 = [-(p[1] - a[1]), p[0] - a[0]];
      const n2: P2 = [-(b[1] - p[1]), b[0] - p[0]];
      const [l1, l2] = [Math.hypot(n1[0], n1[1]) || 1, Math.hypot(n2[0], n2[1]) || 1];
      const [u1, u2]: [P2, P2] = [[n1[0] / l1, n1[1] / l1], [n2[0] / l2, n2[1] / l2]];
      const k2 = 1 + u1[0] * u2[0] + u1[1] * u2[1];
      return [p[0] + (band * (u1[0] + u2[0])) / k2, p[1] + (band * (u1[1] + u2[1])) / k2] as P2;
    });
    for (let k = 0; k < N; k++) {
      const [a, b, ai, bi] = [outline[k]!, outline[(k + 1) % N]!, inward[k]!, inward[(k + 1) % N]!];
      const n = edgeOf(a, b).n;
      solid.flat([on(a, proud), on(b, proud), on(b, -SLAB), on(a, -SLAB)], n, mul(HULL, 0.97), MAT.hull);
      solid.poly([{ p: on(a, proud), n: fore, l: [0, 500] }, { p: on(b, proud), n: fore, l: [0, 500] }, { p: on(bi, proud), n: fore, l: [band, 500] }, { p: on(ai, proud), n: fore, l: [band, 500] }], mul(HULL, 1.04), MAT.hull, { size: [band, 1000], edges: EDGE.rim + EDGE.rim * 4, facing: fore });
      solid.flat([on(ai, proud), on(bi, proud), on(bi, 0), on(ai, 0)], mul(n, -1), mul(HULL, 0.85), MAT.hull);
      solid.flat([on(a, -SLAB), on(b, -SLAB), on([0, ear], -SLAB)], mul(fore, -1), mul(HULL, 0.7), MAT.hull);
    }
    const both = (poly: readonly P2[], put: Put) => {
      const id = put.id ?? 2000 + 7 * poly.length + Math.round(13 * poly[0]![0] + 131 * poly[0]![1]);
      plate.fill(poly, { ...put, id });
      plate.fill(poly.map(([i, j]): P2 => [NI - i, j]), { ...put, id });
    };
    plate.fill(rect(0, 0, NI, NJ), { id: 4, tone: 1.02 });
    // The nose's plates: a long trough at its foot, a stepped plate at each side over it.
    plate.fill(oct(9, 3, 27, 8, 1), { level: 1 });
    plate.fill(rect(11, 4, 25, 7), { raise: -1.2 });
    both(path(20, 10, 'r5 ur1 r4 u3 ul1 l3 u1 l5 dl1'), { level: 1 });
    // The window, and its frame round it.
    const window: P2[] = [...WINDOW.map(([d, j]): P2 => [MID + d, j]), ...WINDOW.slice(1, -1).reverse().map(([d, j]): P2 => [MID - d, j])];
    plate.fill(grown(window, 1, 2), { level: 2, mat: MAT.bezel, tone: 1 });
    plate.fill(window, { gone: true });
    plate.emit(solid, glass, low);
    plate.emit(solid, glass, high);
    // Its other side, the cabin's front wall.
    plate.back(solid, plate.sill, COLOURS[MAT.cabin]!, MAT.cabin, cabin);
  }
  // The lip under it: a block as wide as the board, the nose's blunt end.
  solid.box([-BOARD, 0, FRONT - 0.6], [BOARD, LIP + 0.03, FRONT + 0.02], mul(HULL, 0.98), MAT.hull);
  solid.box([-BOARD + 0.3, 0.08, FRONT + 0.02], [BOARD - 0.3, LIP - 0.08, FRONT + 0.045], mul(HULL, 1.05), MAT.hull, undefined, '-z');

  // --- The rear, deep under the hood: the hatch, leaning; a sill at its foot; at each side a pod's end, its engine's face.
  {
    // (Its lattice goes a little past its head: up to the hood's inner side.)
    const [NI, NJ, MID] = [30, 34, 15];
    const row = Math.hypot(HATCH_HEAD[1] - HATCH_FOOT[1], HATCH_HEAD[2] - HATCH_FOOT[2]) / 31;
    const wall = new Sheet(NI, NJ, false, (i, j) => add(HATCH_FOOT, [(i - MID) * CELL, HATCH_UP[1] * j * row, HATCH_UP[2] * j * row]), () => HATCH_OUT, () => HATCH_OUT, () => [CELL, row]);
    for (let c = ARC0; c < ARC1; c++) wall.clip.push({ n: [r.face[c]![0], r.face[c]![1], 0], d: r.face[c]![0] * r.at[c]![0] + r.face[c]![1] * r.at[c]![1] - SKIN + 0.002 });
    wall.clip.push({ n: [0, -1, 0], d: -KEEL });
    wall.fill(rect(0, 0, NI, NJ), { id: 6, tone: 0.99 });
    // The hatch: its door, a border round a sunk panel, a tall plate on it; a six-sided one over it.
    wall.fill(path(8, 2, 'r14 u18 ul4 l6 dl4'), { level: 1 });
    wall.fill(path(10, 4, 'r10 u15 ul3 l4 dl3'), { raise: -0.7 });
    wall.fill(path(12, 6, 'r6 u9 ul2 l2 dl2'), { raise: 0.7 });
    wall.fill(rect(14, 8, 16, 13), { raise: -0.5 });
    wall.fill(path(13, 26, 'r4 ur1 ul1 l4 dl1'), { level: 1 });
    wall.emit(solid, glass);
    // The sill.
    solid.flat([[-KEEL_HALF, KEEL, REAR + 1], [KEEL_HALF, KEEL, REAR + 1], [KEEL_HALF, KEEL, REAR + 2.1], [-KEEL_HALF, KEEL, REAR + 2.1]], [0, 1, 0], mul(HULL, 0.8), MAT.hull, { clip: [underPlane, hatch] });
    // The pods' ends.
    for (const s of [-1, 1]) {
      const [x0, x1] = [Math.min(s * ENGINE.x[0], s * ENGINE.x[1]), Math.max(s * ENGINE.x[0], s * ENGINE.x[1])];
      solid.box([x0 - 0.07, ENGINE.y[0] - 0.07, ENGINE.z], [x1 + 0.07, ENGINE.y[1] + 0.07, hatchAt(ENGINE.y[1] + 0.07)], mul(HULL, 0.92), MAT.hull);
      solid.flat([[x0, ENGINE.y[0], ENGINE.z - 0.01], [x1, ENGINE.y[0], ENGINE.z - 0.01], [x1, ENGINE.y[1], ENGINE.z - 0.01], [x0, ENGINE.y[1], ENGINE.z - 0.01]], [0, 0, -1], COLOURS[MAT.engine]!, MAT.engine);
    }
  }

  // --- The cabin, seen through the glass: its shell, the floor, the wall behind the seats, the benches aft; the seats, the console, the lamps.
  {
    const CABIN = COLOURS[MAT.cabin]!;
    const [z0, z1] = [REAR + 0.3, FRONT + 0.3];
    // (Its rear wall is the hatch's other side.)
    const aft: Plane = { n: HATCH_OUT, d: dot(HATCH_OUT, HATCH_FOOT) - 0.08 };
    const clip = [...cabin, inner, aft];
    const look = (i: number) => (i === ARC0 ? r.face[ARC0]! : i === ARC1 ? r.face[ARC1 - 1]! : r.looks[i]!);
    const shell = (i: number, more: number, z: number): Corner => ({ p: [r.at[i]![0] - (WALL_IN + more) * look(i)[0], r.at[i]![1] - (WALL_IN + more) * look(i)[1], z], n: [-look(i)[0], -look(i)[1], 0], l: FAR });
    for (let c = ARC0; c < ARC1; c++) solid.poly([shell(c, 0, z0), shell(c + 1, 0, z0), shell(c + 1, 0, z1), shell(c, 0, z1)], mul(CABIN, 0.96), MAT.cabin, { clip });
    // Ribs round its walls and roof.
    for (const z of [REAR + 2.4, REAR + 3.4, FRONT - 4.2, FRONT - 3.3]) {
      const [deep, broad] = [0.07, 0.14];
      for (let c = ARC0; c < ARC1; c++) {
        solid.poly([shell(c, deep, z), shell(c + 1, deep, z), shell(c + 1, deep, z + broad), shell(c, deep, z + broad)], mul(CABIN, 0.8), MAT.cabin, { clip });
        for (const [at, n] of [[z, [0, 0, -1]], [z + broad, [0, 0, 1]]] as const) solid.flat([shell(c, 0, at).p, shell(c + 1, 0, at).p, shell(c + 1, deep, at).p, shell(c, deep, at).p], [...n] as V3, mul(CABIN, 0.68), MAT.cabin, { clip });
      }
    }
    solid.flat([[-R, FLOOR, z0], [R, FLOOR, z0], [R, FLOOR, z1], [-R, FLOOR, z1]], [0, 1, 0], COLOURS[MAT.floor]!, MAT.floor, { clip });
    const back = mul(HATCH_OUT, -1);
    solid.flat([-R, R].flatMap((x): V3[] => (x < 0 ? [add(HATCH_FOOT, [x, 0, 0.08]), add(HATCH_HEAD, [x, 0, 0.08])] : [add(HATCH_HEAD, [x, 0, 0.08]), add(HATCH_FOOT, [x, 0, 0.08])])), back, mul(CABIN, 0.9), MAT.cabin, { clip: cabin });
    // The wall behind the seats, a doorway in its middle.
    const [door, lintel, behind] = [0.55, 2.05, FRONT - 4.3];
    for (const [x0, x1, y0] of [[-R, -door, FLOOR], [door, R, FLOOR], [-door, door, lintel]] as const)
      for (const [z, n] of [[behind + 0.05, [0, 0, 1]], [behind - 0.05, [0, 0, -1]]] as const) solid.flat([[x0, y0, z], [x1, y0, z], [x1, TALL, z], [x0, TALL, z]], [...n] as V3, mul(CABIN, 0.92), MAT.cabin, { clip: cabin });
    for (const x of [-door, door]) solid.flat([[x, FLOOR, behind - 0.05], [x, FLOOR, behind + 0.05], [x, lintel, behind + 0.05], [x, lintel, behind - 0.05]], [-Math.sign(x), 0, 0], mul(CABIN, 0.8), MAT.cabin);
    solid.flat([[-door, lintel, behind - 0.05], [door, lintel, behind - 0.05], [door, lintel, behind + 0.05], [-door, lintel, behind + 0.05]], [0, -1, 0], mul(CABIN, 0.8), MAT.cabin);
    // Benches along the walls aft.
    for (const x of [-1, 1]) {
      solid.box([x * 0.88 - 0.22, FLOOR, REAR + 2.2], [x * 0.88 + 0.22, FLOOR + 0.42, behind - 0.3], COLOURS[MAT.seat]!, MAT.seat);
      solid.box([x * 1.14 - 0.08, FLOOR + 0.42, REAR + 2.2], [x * 1.14 + 0.08, FLOOR + 1.0, behind - 0.3], mul(COLOURS[MAT.seat]!, 1.15), MAT.seat);
    }
    // Four seats, two and two: a foot, a cushion, arms, a tall back leaning, its broad shoulders, a headrest.
    const SEAT = COLOURS[MAT.seat]!;
    for (const [x, z] of [[-0.6, FRONT - 2.85], [0.6, FRONT - 2.85], [-0.6, FRONT - 3.7], [0.6, FRONT - 3.7]] as const) {
      const lean = 0.2;
      const tilt = (p: V3): V3 => {
        const [y, d] = [p[1] - (FLOOR + 0.48), p[2] - (z - 0.24)];
        return [p[0], FLOOR + 0.48 + y * Math.cos(lean) + d * Math.sin(lean), z - 0.24 + d * Math.cos(lean) - y * Math.sin(lean)];
      };
      solid.box([x - 0.12, FLOOR, z - 0.16], [x + 0.12, FLOOR + 0.34, z + 0.12], mul(SEAT, 0.8), MAT.seat);
      solid.box([x - 0.27, FLOOR + 0.34, z - 0.28], [x + 0.27, FLOOR + 0.5, z + 0.28], SEAT, MAT.seat);
      for (const s of [-1, 1]) solid.box([x + s * 0.29 - 0.045, FLOOR + 0.5, z - 0.24], [x + s * 0.29 + 0.045, FLOOR + 0.68, z + 0.2], mul(SEAT, 1.1), MAT.seat);
      solid.box([x - 0.25, FLOOR + 0.48, z - 0.32], [x + 0.25, FLOOR + 1.0, z - 0.18], mul(SEAT, 1.1), MAT.seat, tilt);
      solid.box([x - 0.33, FLOOR + 0.9, z - 0.34], [x + 0.33, FLOOR + 1.2, z - 0.19], mul(SEAT, 1.22), MAT.seat, tilt);
      solid.box([x - 0.16, FLOOR + 1.2, z - 0.33], [x + 0.16, FLOOR + 1.44, z - 0.21], mul(SEAT, 1.08), MAT.seat, tilt);
    }
    // The console under the glass, its desk sloping to the pilots, a stand between them; its lit panels.
    const LAMP = COLOURS[MAT.lamp]!;
    // (It stops short of the glass, which leans in over it.)
    const [d0, d1] = [FRONT - 2.35, FRONT - 1.75];
    const desk = (p: V3): V3 => [p[0], p[1] + (p[1] > FLOOR + 0.5 ? (p[2] - d0) * 0.3 : 0), p[2]];
    solid.box([-1.2, FLOOR, d0], [1.2, FLOOR + 0.6, d1], mul(CABIN, 0.55), MAT.cabin, desk);
    solid.box([-0.17, FLOOR, d0 - 0.75], [0.17, FLOOR + 0.48, d0 + 0.05], mul(CABIN, 0.5), MAT.cabin);
    for (const [x0, x1] of [[-1.05, -0.42], [0.42, 1.05]] as const) solid.flat([desk([x0, FLOOR + 0.61, d0 + 0.08]), desk([x1, FLOOR + 0.61, d0 + 0.08]), desk([x1, FLOOR + 0.61, d1 - 0.08]), desk([x0, FLOOR + 0.61, d1 - 0.08])], unit([0, 1, -0.3]), LAMP, MAT.lamp);
    solid.flat([desk([-0.26, FLOOR + 0.61, d0 + 0.06]), desk([0.26, FLOOR + 0.61, d0 + 0.06]), desk([0, FLOOR + 0.61, d1 - 0.06])], unit([0, 1, -0.3]), LAMP, MAT.lamp);
    solid.flat([[-0.12, FLOOR + 0.485, d0 - 0.66], [0.12, FLOOR + 0.485, d0 - 0.66], [0.12, FLOOR + 0.485, d0 - 0.05], [-0.12, FLOOR + 0.485, d0 - 0.05]], [0, 1, 0], mul(LAMP, 0.8), MAT.lamp);
    // The lamps overhead, fore and aft.
    for (const [x, za, zb] of [[-0.42, FRONT - 3.6, FRONT - 3.1], [0.42, FRONT - 3.6, FRONT - 3.1], [-0.4, REAR + 2.5, REAR + 3.5], [0.4, REAR + 2.5, REAR + 3.5]] as const) {
      const y = TALL - WALL_IN - 0.13;
      solid.box([x - 0.12, y, za], [x + 0.12, y + 0.06, zb], mul(CABIN, 0.7), MAT.cabin, undefined, '+y');
      solid.flat([[x - 0.09, y - 0.004, za + 0.04], [x + 0.09, y - 0.004, za + 0.04], [x + 0.09, y - 0.004, zb - 0.04], [x - 0.09, y - 0.004, zb - 0.04]], [0, -1, 0], LAMP, MAT.lamp);
    }
  }

  const data = new Float32Array(solid.out);
  let far = 0;
  const centre: V3 = [0, TALL / 2, 0];
  for (let i = 0; i < data.length; i += STRIDE) far = Math.max(far, Math.hypot(data[i]! - centre[0], data[i + 1]! - centre[1], data[i + 2]! - centre[2]));
  return { solid: data, glass: new Float32Array(glass.out), centre, radius: far };
}
