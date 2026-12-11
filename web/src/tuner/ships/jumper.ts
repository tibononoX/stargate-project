// The puddle jumper (the owner's request, 2026-12-10), its drive pods in: Atlantis's little ship, made to go through a gate. Drawn from the
// screen-used model, the owner's card of it: its shape fitted to the card's views, its plates traced on them (docs/JUMPER_PLAN.md); the
// owner's pictures of another maker's model only where the card is silent, in the Ancients' way (long stepped plates, corners cut at 45°),
// nothing of anyone's model copied. Its hull is one barrel, flat under, its nose cut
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
  // (The screen-used model's own grey olive, as the owner's card shows it: its red as strong as its green, its blue a little less; the
  // warm sun of our world adds a little yellow. Its cockpit grey, as seen through its windshield on the card.)
  [MAT.hull]: [0.3, 0.34, 0.3],
  [MAT.gap]: [0.11, 0.13, 0.1],
  [MAT.bezel]: [0.33, 0.36, 0.31],
  [MAT.glass]: [0.1, 0.11, 0.08],
  [MAT.cabin]: [0.31, 0.32, 0.3],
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
 * How big it is, m, its pods in: the screen-used model's own size, as the owner's card of it gives it (docs/JUMPER_PLAN.md). Made to go
 * through a gate: a round tube, flat under, its nose cut aslant, its rear leaning the same way.
 */
export const JUMPER = { long: 8.6, wide: 3.6, tall: 2.7 } as const;
/** A level's height: what a plate stands proud by, m. */
const STEP = 0.04;
/** The tube under its plates: half as wide, and as tall (its size is over its plates). */
const HALF = JUMPER.wide / 2 - STEP;
const TALL = JUMPER.tall - STEP;
/**
 * Its section and its ends were fitted to the card's views (docs/JUMPER_PLAN.md): this mesh drawn through a camera fitted to each of the
 * card's pictures, its outline against theirs, the cameras and these numbers fitted together. Widest a little under half way up (`WAIST`);
 * over that an arch, as round as an ellipse on the card (`SHARP`: 2 is one, more is squarer); under it the lower part of an ellipse `LOW`
 * tall, cut off flat at the ground some three fifths as wide as the ship.
 */
const WAIST = 1.23;
const SHARP = 2.0;
const LOW = 1.48;
const KEEL_HALF = HALF * Math.sqrt(1 - (WAIST / LOW) ** 2);
/** A cell of its skin, m (near enough: each part divides its own size evenly). */
const CELL = 0.0925;
const REAR = -JUMPER.long / 2;
const FRONT = JUMPER.long / 2;
/**
 * The nose: its lip so high, the foremost edge; over it the cut runs so far back to the roof (some 29° from the ground); under it, the
 * chin, so far back to the ground. The rear: its face runs so far forward to the ground (some 68°). Fitted as the section was, the card's
 * window, the nose's tip and the chin's foot read as marks too; but the card's views fit the rear as well at any lean from 1 m to 1.5 m,
 * its pod hiding the rear's foot from the side: the lean is the maker's model's (the owner: its back "looks right"), which the card's
 * own drive pods, their rear ends as upright, agree with.
 */
const LIP = 0.52;
const NOSE_RUN = 3.81;
const CHIN_RUN = 0.41;
const REAR_RUN = 1.06;
/** Cells round the tube: half its bottom, its round; and along it. */
const BOTTOM = 12;
const ARC = 92;
const NU = 2 * BOTTOM + ARC;
const NV = 93;
const DZ = JUMPER.long / NV;
/** The first and last corners of the round. */
const ARC0 = BOTTOM;
const ARC1 = ARC0 + ARC;
/** How far in the rear's face is under the skin's edge, m (the skin as thick there as round the nose: `SKIN_T`). */
const INSET = 0.1;
/** The cabin: its walls so far in from the skin, its floor so high, m. */
const WALL_IN = 0.14;
const FLOOR = 0.35;

/** The nose's cut: a plane from the lip up and back to the roof; `NOSE_UP` runs up it, `NOSE_OUT` looks out of it. */
const NOSE_UP: V3 = unit([0, TALL - LIP, -NOSE_RUN]);
const NOSE_OUT: V3 = [0, -NOSE_UP[2], NOSE_UP[1]];
/**
 * The nose's face, in the cut, on a lattice twice as fine as the hull's (the bars over its window are a few cm): its cells' width, its
 * middle column, its rows (row 0 at the lip, the last at the roof) and their height, where its row 0 is at its middle.
 */
const FACE_CELL = CELL / 2;
const PLATE_MID = 42;
const PLATE_ROWS = 88;
const PLATE_ROW = Math.hypot(TALL - LIP, NOSE_RUN) / PLATE_ROWS;
const PLATE_ORIGIN: V3 = [0, LIP, FRONT];
/**
 * The windshield, on the nose's face, read off the card's front view and its view from above through their fitted cameras
 * (docs/JUMPER_PLAN.md), both agreeing: 2.3 m wide, its sides upright, its foot straight across but dipping in its middle (its dip's sides
 * at 45°), its head one sweep from side to side, a squarish arch (a superellipse, `WINDOW_ROUND`). In the face's cells and rows: its sides
 * so far from the middle, its foot's row, its dip so many rows deeper so far each side of the middle, its arch from its sides' row to its
 * middle's. Its outline is smooth, not on the lattice (the card's is): its frame and its glass are their own.
 */
const WINDOW_HALF = 24.25;
const WINDOW_FOOT = 40.5;
const WINDOW_DIP = 3;
const WINDOW_DIP_HALF = 7;
const WINDOW_SHOULDER = 57.5;
const WINDOW_HEAD = 70.5;
const WINDOW_ROUND = 3;
/**
 * Its frame all round it, m wide, its front as high as the cut, standing over the face set back under it (a ring round the window, the
 * owner's outlines on render 37), its outer side rounded down to the face over so much more, m.
 */
const BEZEL = 0.14;
const FLANK = 0.07;
/** Down its sides the rounded side is broader, filling the face out to the rim (render 37's cowl), so much more there, m. */
const FLANK_SIDE = 0.12;
/** Its outline, anticlockwise from the middle of its foot: m across from the middle, m up the face. */
const WINDOW: readonly P2[] = (() => {
  const right: P2[] = [[0, WINDOW_FOOT - WINDOW_DIP], [WINDOW_DIP_HALF, WINDOW_FOOT - WINDOW_DIP], [WINDOW_DIP_HALF + WINDOW_DIP, WINDOW_FOOT], [WINDOW_HALF - 1, WINDOW_FOOT]];
  // (Its arch from its side up to its middle; the foot's corner cut by a cell.)
  for (let k = 0; k < 24; k++) {
    const t = (k / 24) * (Math.PI / 2);
    right.push([WINDOW_HALF * Math.cos(t) ** (2 / WINDOW_ROUND), WINDOW_SHOULDER + (WINDOW_HEAD - WINDOW_SHOULDER) * Math.sin(t) ** (2 / WINDOW_ROUND)]);
  }
  right.splice(4, 0, [WINDOW_HALF, WINDOW_FOOT + 1]);
  right.push([0, WINDOW_HEAD]);
  const m = right.map(([x, j]): P2 => [x * FACE_CELL, j * PLATE_ROW]);
  return [...m, ...m.slice(1, -1).reverse().map(([x, s]): P2 => [-x, s])];
})();
/** The windshield for glShip.ts, which sets tiles in the frame round it: its outline on the nose's face (m across from the middle, m up it), and the face's frame. */
export const WINDSHIELD = { origin: PLATE_ORIGIN, up: NOSE_UP, outline: WINDOW } as const;
/**
 * How thick the hull's skin is where the nose's cut shows it, its rim round the face, and how far that stands forward of the face, m. Down
 * each side, from the lip up to the window's foot (`SHOULDER`, a row of the face), a strip stands further forward, wider than the skin,
 * squared at its top, a joint across it (`JOINT`), a notch in its inner side near its top (`NOTCH`, rows) (the card from the front and from
 * above; the owner: "missing the forward extrusion visible on the reference"). No further out: the card's side view has its outline there.
 */
const SKIN_T = 0.135;
const RIM_PROUD = 0.02;
/**
 * The face, its window, frame and glass with it, lean back a little more than the cut: none behind it at the lip, so far behind it (m)
 * at a row of the face, more over the window; the rim stands that much higher over it (the owner's outlines on render 37 and the print:
 * a cowl round the window, the far side's rim two fins). Set back straight back, so the card's front view sees all of it where it was;
 * the card's outline of the nose is the rim's crest, its views fit any depth of the face behind it.
 */
const RECESS = 0.15;
const RECESS_ROW = 55;
/**
 * Over the top the rim stands further forward, a hood, from a row of the face up: the card's side view fits it best from the window's head,
 * 0.2 m out (its nose's outline 0.0234 off, against 0.0265 at 0.09 m from row 65), render 37's cowl over the window, its end a hook.
 */
const HOOD = 70;
const HOOD_PROUD = 0.2;
/**
 * Beside the window, from a row of the face (its foot) up to the hood, the rim stands so far forward: no more than below it, the card's
 * outline of the nose 7% further off at 0.06 m, 14% at 0.1 m. Its inner part cut away from one row to another, down to the face, its outer
 * part left (so much of it, a share of the skin): the rim's inner side, seen across the face, two fins (render 37 and the print).
 */
const COWL = 37;
const COWL_PROUD = 0.02;
const GAP: readonly [number, number] = [52, 56];
const GAP_LEFT = 0.3;
const STRIP = 0.22;
const STRIP_PROUD = 0.18;
const SHOULDER = 37;
const JOINT = 14;
const NOTCH: readonly [number, number, number] = [33, 35, 0.09];
/**
 * A channel sunk along the inside of the strips, so many of the face's cells wide, from the lip up to a row a little above them (the card's
 * dark gap there). Round the top the card's dark arc is the hood's shade, not a channel: on the lattice a channel there would show steps.
 */
const CHANNEL = 4;
const CHANNEL_END = 48;

/** The rear's face: a plane from the ground up and back to the roof's end; `REAR_UP` runs up it, `REAR_OUT` looks out of it (back and down). */
const REAR_FOOT: V3 = [0, 0, REAR + REAR_RUN];
const REAR_UP: V3 = unit([0, TALL, -REAR_RUN]);
const REAR_OUT: V3 = [0, REAR_UP[2], -REAR_UP[1]];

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
  /** A box between two corners, turned and moved by `to` if given; `open` leaves faces out (-x, +x, -y, +y, -z, +z); `clip` cuts it. */
  box(lo: V3, hi: V3, col: V3, mat: number, to: (p: V3) => V3 = (p) => p, open = '', clip: readonly Plane[] = []) {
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
      this.flat(f, out, col, mat, { clip });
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
  const out = trail(x, y, moves);
  const [last, first] = [out[out.length - 1]!, out[0]!];
  if (last[0] === first[0] && last[1] === first[1]) out.pop();
  return out;
}
/** The same, left open: a line carved along the lattice. */
export function trail(x: number, y: number, moves: string): P2[] {
  const out: P2[] = [[x, y]];
  for (const move of moves.split(' ')) {
    const [, way, n] = /^([a-z]+)(\d+)$/.exec(move) ?? [];
    const d = WAYS[way ?? ''];
    if (!d) throw new Error(`A plate's outline: "${move}"?`);
    x += d[0] * Number(n);
    y += d[1] * Number(n);
    out.push([x, y]);
  }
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
  private plates = 100;
  /** The lattice edges a line is carved along: `h i j` from (i, j) to the right, `v i j` from (i, j) up, `d i j` cell (i, j)'s diagonal. */
  private readonly carved = new Set<string>();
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

  /**
   * Carves a line along the lattice, from point to point (each step straight or at 45°): a seam there, whatever lies on each side. After
   * every plate is laid: a cell it crosses aslant is cut along that diagonal.
   */
  carve(points: readonly P2[]) {
    for (let n = 0; n + 1 < points.length; n++) {
      const [a, b] = [points[n]!, points[n + 1]!];
      const [dx, dy] = [Math.sign(b[0] - a[0]), Math.sign(b[1] - a[1])];
      const steps = Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1]));
      if (dx && dy && Math.abs(b[0] - a[0]) !== Math.abs(b[1] - a[1])) throw new Error(`A carved line is neither straight nor at 45°: ${a} to ${b}`);
      for (let k = 0; k < steps; k++) {
        const [x, y] = [a[0] + dx * k, a[1] + dy * k];
        const [i, j] = [Math.min(x, x + dx), Math.min(y, y + dy)];
        if (j < 0 || j >= this.nv + (dy ? 0 : 1) || i < 0 || i >= this.nu + (dx ? 0 : 1)) continue;
        if (!dy) this.carved.add(`h ${i} ${j}`);
        else if (!dx) this.carved.add(`v ${this.round ? i % this.nu : i} ${j}`);
        else {
          const [cell, way] = [j * this.nu + i, dx * dy > 0 ? 1 : 2];
          if (this.split[cell] !== 0 && this.split[cell] !== way) continue;
          if (this.split[cell] === 0) this.halves[cell * 2 + 1] = { ...this.halves[cell * 2]! };
          this.split[cell] = way;
          this.carved.add(`d ${i} ${j}`);
        }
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
      // A slanted wall through one of its corners, from the cells beside it cut that way: its foot, its rim or its groove runs on into this cell.
      if (piece === WHOLE)
        for (let c = 0; c < 4; c++) {
          // (Bottom left and top right: cells cut '\'; the other two: '/'. The half of theirs that is across the wall.)
          const [way, other] = [c % 2 === 0 ? 2 : 1, c === 0 ? 0 : c === 1 ? 0 : 1];
          for (const side of [c === 0 || c === 3 ? 0 : 1, c < 2 ? 2 : 3]) {
            let [i, j] = [ci + (side === 0 ? -1 : side === 1 ? 1 : 0), cj + (side === 2 ? -1 : side === 3 ? 1 : 0)];
            if (this.round) i = (i + this.nu) % this.nu;
            if (i < 0 || i >= this.nu || j < 0 || j >= this.nv || this.split[j * this.nu + i] !== way) continue;
            const across = this.halves[(j * this.nu + i) * 2 + other]!;
            // (A groove carved along their diagonal runs on through this corner as well, unbroken.)
            const kind = across.gone || across.level < half.level - 0.01 ? EDGE.rim : across.level > half.level + 0.01 ? EDGE.foot : this.carved.has(`d ${i} ${j}`) ? EDGE.seam : EDGE.none;
            if (kind) {
              edges += kind * 4 ** c * CORNERS;
              break;
            }
          }
        }
      for (const e of piece.edges) {
        const next = e.side === 4 ? this.halves[k * 2 + 1 - piece.half]! : this.across(ci, cj, e.side);
        if (!next) continue;
        const lower = next.gone || next.level < half.level - 0.01;
        const right = this.round ? (ci + 1) % this.nu : ci + 1;
        const line = this.carved.has(e.side === 0 ? `v ${ci} ${cj}` : e.side === 1 ? `v ${right} ${cj}` : e.side === 2 ? `h ${ci} ${cj}` : e.side === 3 ? `h ${ci} ${cj + 1}` : `d ${ci} ${cj}`);
        edges += (lower ? EDGE.rim : next.level > half.level + 0.01 ? EDGE.foot : line || next.id !== half.id ? EDGE.seam : EDGE.none) * 4 ** e.side;
        if (!lower) continue;
        // Its wall down to its neighbour (or to the sill of a hole), facing it.
        const to = next.gone ? this.sill : next.level;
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

/** How wide the tube is, from its middle, so high: its section's outline. */
export function halfAt(y: number): number {
  if (y >= WAIST) return HALF * Math.max(0, 1 - ((y - WAIST) / (TALL - WAIST)) ** SHARP) ** (1 / SHARP);
  return HALF * Math.sqrt(Math.max(0, 1 - ((WAIST - y) / LOW) ** 2));
}

/**
 * The tube's section, a ring of corners from the middle of its bottom, out to the right (+x), round the tube and back: where each is, the
 * way each of its faces looks, the way each corner looks (the face's own at a crease) and is pushed out so both its faces move as far.
 */
function ring() {
  // Its right half from the bottom's corner up to the roof's middle, fine; then the other half; at even steps along itself.
  const FINE = 3000;
  const dense: P2[] = [];
  const from = Math.asin(WAIST / LOW);
  for (let k = 0; k < FINE; k++) {
    const t = from * (1 - k / FINE);
    dense.push([HALF * Math.cos(t), WAIST - LOW * Math.sin(t)]);
  }
  for (let k = 0; k <= FINE; k++) {
    const t = ((Math.PI / 2) * k) / FINE;
    dense.push([HALF * Math.cos(t) ** (2 / SHARP), WAIST + (TALL - WAIST) * Math.sin(t) ** (2 / SHARP)]);
  }
  for (let k = dense.length - 2; k >= 0; k--) dense.push([-dense[k]![0], dense[k]![1]]);
  const along = [0];
  for (let k = 1; k < dense.length; k++) along.push(along[k - 1]! + Math.hypot(dense[k]![0] - dense[k - 1]![0], dense[k]![1] - dense[k - 1]![1]));
  const total = along[along.length - 1]!;
  const arc: P2[] = [];
  for (let k = 0, at = 0; k <= ARC; k++) {
    const want = (total * k) / ARC;
    while (at < dense.length - 2 && along[at + 1]! < want) at++;
    const t = (want - along[at]!) / (along[at + 1]! - along[at]! || 1);
    arc.push([dense[at]![0] + (dense[at + 1]![0] - dense[at]![0]) * t, dense[at]![1] + (dense[at + 1]![1] - dense[at]![1]) * t]);
  }
  const at: P2[] = [];
  for (let k = 0; k < BOTTOM; k++) at.push([(KEEL_HALF * k) / BOTTOM, 0]);
  at.push(...arc);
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

/**
 * The skin's lattice on a side, for whoever lays plates on it or checks them: so many cells along from the rear (each so long, m), so many
 * up from the bottom's corner to the roof's middle, and how high each of those is, m.
 */
export function sideLattice(): { along: number; cell: number; rear: number; up: number; heights: number[] } {
  const r = ring();
  return { along: NV, cell: DZ, rear: REAR, up: ARC / 2, heights: Array.from({ length: ARC / 2 + 1 }, (_, q) => r.at[BOTTOM + q]![1]) };
}

/**
 * A line through lattice points made of level, plumb and 45° steps alone: between two points that are none of those, aslant first, then
 * straight. No two points alike in a row.
 */
export function stepped(points: readonly P2[], closed = false): P2[] {
  const out: P2[] = [];
  const n = points.length;
  for (let k = 0; k < (closed ? n : n - 1); k++) {
    const [a, b] = [points[k]!, points[(k + 1) % n]!];
    out.push(a);
    const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    const m = Math.min(Math.abs(dx), Math.abs(dy));
    if (m > 0 && Math.abs(dx) !== Math.abs(dy)) out.push([a[0] + Math.sign(dx) * m, a[1] + Math.sign(dy) * m]);
  }
  if (!closed) out.push(points[n - 1]!);
  const kept = out.filter((p, k) => k === 0 || p[0] !== out[k - 1]![0] || p[1] !== out[k - 1]![1]);
  if (closed && kept.length > 1 && kept[0]![0] === kept[kept.length - 1]![0] && kept[0]![1] === kept[kept.length - 1]![1]) kept.pop();
  return kept;
}

/** How far forward the nose's cut is, so high (under the lip, the chin's); how far back the rear's. */
const noseAt = (y: number) => (y >= LIP ? FRONT - ((y - LIP) * NOSE_RUN) / (TALL - LIP) : FRONT - CHIN_RUN * (1 - y / LIP));
const rearAt = (y: number) => REAR + REAR_RUN * (1 - y / TALL);
/** How high the cabin's lamps hang; how far behind the nose's cut the fore ones are (the cut leans over them). */
const LAMP_Y = TALL - WALL_IN - 0.2;
const LAMP_BACK = 0.75;
/** Where its cabin's lamps are overhead, fore and aft, for glShip.ts's light in it. */
export const LAMPS: readonly V3[] = [[0, LAMP_Y - 0.15, noseAt(LAMP_Y) - LAMP_BACK - 0.35], [0, LAMP_Y - 0.15, -1.6]];

export type Jumper = {
  /** Its hull and cabin, and its panes of glass (drawn after, see-through): triangles, STRIDE floats a corner. */
  solid: Float32Array;
  glass: Float32Array;
  /** A sphere that holds it. */
  centre: V3;
  radius: number;
};

/** The puddle jumper, its pods in, on the ground at y = 0, its nose towards +z. */
export function makeJumper(): Jumper {
  const solid = new Mesh();
  const glass = new Mesh();
  const r = ring();
  const [up, fore] = [NOSE_UP, NOSE_OUT];
  // Its two cuts: what is kept is behind the nose's and ahead of the rear's.
  const nose: Plane = { n: fore, d: dot(fore, PLATE_ORIGIN) };
  const rear: Plane = { n: REAR_OUT, d: dot(REAR_OUT, REAR_FOOT) };
  // (Under the lip the chin runs back to the ground: a third cut.)
  const under: V3 = unit([0, -CHIN_RUN, LIP]);
  const chin: Plane = { n: under, d: dot(under, PLATE_ORIGIN) };
  const cutAt = noseAt;
  const HULL = COLOURS[MAT.hull]!;
  /** A corner of the ring, pushed in or out by so much. */
  const ringAt = (i: number, by: number): P2 => [r.at[i]![0] + by * r.out[i]![0], r.at[i]![1] + by * r.out[i]![1]];

  // --- The tube.
  const barrel = new Sheet(
    NU,
    NV,
    true,
    (i, j) => [r.at[i]![0], r.at[i]![1], REAR + j * DZ],
    (i) => [r.out[i]![0], r.out[i]![1], 0],
    (i, _j, ci) => (r.crease[i] ? [r.face[ci]![0], r.face[ci]![1], 0] : [r.looks[i]![0], r.looks[i]![1], 0]),
    (ci) => [r.wide[ci]!, DZ],
  );
  barrel.clip = [nose, chin, rear];
  // Laid out on a side seen from outside: `s` cells along from the rear, `q` cells up from the bottom's corner (under it: below 0; the
  // roof's middle at `TOP`). Both sides the same.
  const side = (poly: readonly P2[], put: Put) => {
    const id = put.id ?? 1000 + 7 * poly.length + Math.round(13 * poly[0]![0] + 131 * poly[0]![1]) + Math.round(1000 * (put.level ?? put.raise ?? 0));
    barrel.fill(poly.map(([s, q]): P2 => [BOTTOM + q, s]), { ...put, id });
    barrel.fill(poly.map(([s, q]): P2 => [NU - BOTTOM - q, s]), { ...put, id });
  };
  const TOP = ARC / 2;
  side(rect(0, 0, NV, TOP), { id: 1, tone: 1 });
  side(rect(0, -BOTTOM, NV, 0), { id: 2, tone: 0.98 });
  // Under it: a bay sunk in, its machinery, a keel, two red lamps.
  side([[22, -BOTTOM], [84, -BOTTOM], [84, -5], [83, -4], [23, -4], [22, -5]], { level: -3, mat: MAT.belly, tone: 1 });
  for (const s0 of [27, 56]) {
    side(oct(s0, -11, s0 + 24, -6, 1), { raise: 1, tone: 1.25 });
    for (let s = s0 + 2; s < s0 + 22; s += 2) side(rect(s, -10, s + 1, -7), { raise: 1, tone: 1.9 });
  }
  side(rect(24, -BOTTOM, 82, 1 - BOTTOM), { raise: 1.3, tone: 1.5 });
  side(rect(52, -BOTTOM, 54, 1 - BOTTOM), { raise: 0.3, mat: MAT.beacon, tone: 1 });
  side(path(52, -10, 'r3 ur1 u2 ul1 l3 dl1 d2'), { raise: 1.6, tone: 1.4 });

  // What is carved along its sides is the screen-used model's, read off the owner's card: its side view laid flat on this lattice through
  // its fitted camera, each line where the card shows it, to a cell or so (docs/JUMPER_PLAN.md); over the shoulder, its view from above.
  // (The maker's model of the owner's other pictures has its own pattern, some 0.9 m lower and 0.7 m further forward: not this one.)
  // Its pods in: each drive pod's outer face closes its bay, flush with the hull, as the card shows that face with the pod out: from the
  // rear to half way, from 0.45 m up to the waist and over it, its fore end cut back twice at 45°, its rounded top a band of its own.
  side([[0, 8], [48, 8], [48, 14], [43, 19], [33, 19], [30, 22], [0, 22]], { tone: 1.02 });
  side([[0, 19], [33, 19], [30, 22], [0, 22]], { tone: 1.05 });
  // The six-sided plate over the pod's fore end, long, a point fore and aft, a rim round it.
  side([[31, 28], [34, 31], [47, 31], [50, 28], [47, 25], [34, 25]], { level: 1 });
  side([[32, 28], [34, 30], [47, 30], [49, 28], [47, 26], [34, 26]], { raise: -0.5 });
  // Ahead of the pod, low on the nose: a long plate standing proud (its top catches the light on the card), stepping up over the pod's
  // fore end, a slot sunk along it to the nose.
  side([[48, 6], [NV, 6], [NV, 17], [59, 17], [58, 18], [55, 18], [54, 17], [48, 17]], { level: 1, tone: 0.975 });
  side(rect(57, 11, NV, 12), { level: -1, mat: MAT.gap, tone: 1 });
  // The roof and the upper sides, read off the card's view from above laid flat on this lattice through its fitted camera: a slot each side
  // of its middle, 0.4 m out, from the rear to a little past half way, a block at its fore end turning in.
  side(rect(4, TOP - 5, 39, TOP - 4), { level: -1, mat: MAT.gap, tone: 1 });
  side(path(34, TOP - 4, 'r5 u3 l4 dl1 d2'), { level: 1 });
  const carved: P2[][] = [
    // The side's: a line along its middle from the rear to the six-sided plate's rear point, and on from ahead of its fore point to the
    // nose; the plate's foot carried forward, stepping down, to the nose; one across the pod's face; one along the foot of the side.
    [[0, 28], [31, 28]],
    [[55, 28], [NV, 28]],
    [[47, 25], [60, 25], [64, 21], [NV, 21]],
    [[14, 14], [21, 14], [23, 12], [36, 12]],
    [[0, 6], [NV, 6]],
    // The card's view from above: a long line 0.7 m out from the middle, nearly the whole length, branching out a sixth of the way along and
    // running on to the nose; a U round the slots' fore ends, its arms cut aslant at their rear; a crossbar ahead of it; a line along each
    // side over the six-sided plate, stepping in at its fore end; a notched plate at each rear corner; a tab beside each slot.
    [[1, 36], [53, 36]],
    [[15, 36], [18, 33], [40, 33], [41, 32], [57, 32]],
    [[24, 40], [27, 37]],
    [[25, 39], [39, 39], [43, 43], [43, TOP]],
    [[42, 32], [46, 36]],
    [[44, 34], [46, 36]],
    [[4, 31], [7, 31]],
    [[6, 33], [9, 33], [12, 30]],
    [[9, 43], [13, 43]],
  ];
  for (const line of carved) {
    barrel.carve(line.map(([x, y]): P2 => [BOTTOM + y, x]));
    barrel.carve(line.map(([x, y]): P2 => [NU - BOTTOM - y, x]));
  }
  barrel.emit(solid, glass);

  // --- The nose's face, in the cut: a band round its edge; in it the windshield in its frame, and under that the nose's plates.
  const cabin: Plane[] = [{ n: [0, -1, 0], d: -FLOOR }];
  for (let c = ARC0; c < ARC1; c++) cabin.push({ n: [r.face[c]![0], r.face[c]![1], 0], d: r.face[c]![0] * r.at[c]![0] + r.face[c]![1] * r.at[c]![1] - WALL_IN });
  // (The face leans back more than the cut: so much further back for each metre up it.)
  const tilt = RECESS / (RECESS_ROW * PLATE_ROW * fore[2]);
  const foreIn = unit([0, tilt - up[2], up[1]]);
  const inner: Plane = { n: foreIn, d: dot(foreIn, PLATE_ORIGIN) - 0.09 };
  const chinIn: Plane = { n: under, d: chin.d - 0.09 };
  {
    const [NI, NJ, MID, db, origin] = [2 * PLATE_MID, PLATE_ROWS + 1, PLATE_MID, PLATE_ROW, PLATE_ORIGIN];
    const plate = new Sheet(NI, NJ, false, (i, j) => add(origin, [(i - MID) * FACE_CELL, up[1] * j * db, (up[2] - tilt) * j * db]), () => fore, () => fore, () => [FACE_CELL, db]);
    plate.sill = -0.09 / STEP;
    plate.glass = -0.02 / STEP;
    /** A place on the face: so far across, so far up it, so far out of it. */
    const on = ([a, b]: P2, out = 0): V3 => add(origin, [a, up[1] * b + fore[1] * out, up[2] * b + fore[2] * out]);
    /** The same place on the face itself, set back. */
    const onF = (p: P2, out = 0): V3 => add(on(p, out), [0, 0, -tilt * p[1]]);
    /** Where a place on the tube's section (or within its skin) meets the face: across it, and up it. */
    const onFace = ([x, y]: P2): P2 => [x, (y - LIP) / up[1]];
    // Its outline, anticlockwise from its foot's right corner: the tube's own cut.
    const outline: P2[] = [[halfAt(LIP), 0]];
    for (let i = ARC0; i <= ARC1; i++) if (r.at[i]![1] > LIP + 1e-6) outline.push(onFace(r.at[i]!));
    outline.push([-halfAt(LIP), 0]);
    const N = outline.length;
    const edgeOf = (a: P2, b: P2): Plane => {
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
      const n: V3 = [(b[1] - a[1]) / l, (-(b[0] - a[0]) / l) * up[1], (-(b[0] - a[0]) / l) * up[2]];
      return { n, d: dot(n, on(a)) };
    };
    plate.clip = outline.map((a, k) => {
      const { n } = edgeOf(a, outline[(k + 1) % N]!);
      return { n, d: dot(n, onF(a)) };
    });
    // Its rim: the hull's skin where the cut shows it (`SKIN_T` thick, so the band is twice as wide over the window as at its sides, where the
    // cut crosses the skin aslant), standing forward of the face (the card; the owner: "extruded a little forward"). Each corner of the
    // outline and the skin's inner side under it; along the lip, a band as high as the skin is thick.
    const skinIn = (i: number) => onFace(ringAt(i, -SKIN_T));
    const pairs: [P2, P2][] = [];
    for (let i = ARC0; i <= ARC1; i++) {
      const [o, n] = [onFace(r.at[i]!), skinIn(i)];
      if (o[1] > 1e-6 && n[1] > SKIN_T) pairs.push([o, n]);
    }
    /** Where the skin's inner side crosses the band over the lip, on a side. */
    const lipIn = (side: number): P2 => {
      // the skin's inner side where it crosses the band over the lip
      for (let i = side > 0 ? ARC0 : ARC1; side > 0 ? i < ARC1 : i > ARC0; i += side > 0 ? 1 : -1) {
        const [a, b] = [skinIn(i), skinIn(i + (side > 0 ? 1 : -1))];
        if ((a[1] - SKIN_T) * (b[1] - SKIN_T) <= 0 && Math.abs(b[1] - a[1]) > 1e-9) return [a[0] + ((b[0] - a[0]) * (SKIN_T - a[1])) / (b[1] - a[1]), SKIN_T];
      }
      return [side * (halfAt(LIP) - SKIN_T), SKIN_T];
    };
    // (Closed along the lip: its two corners, and the band over it.)
    const ring_: [P2, P2][] = [[[halfAt(LIP), 0], lipIn(1)], ...pairs, [[-halfAt(LIP), 0], lipIn(-1)]];
    const rimSide = (a: P2, b: P2, n: V3, col: V3, from: number, to: number) => solid.flat([on(a, from), on(b, from), on(b, to), on(a, to)], n, col, MAT.hull);
    const proudAt = (j: number) => (j >= HOOD ? HOOD_PROUD : j >= COWL ? COWL_PROUD : RIM_PROUD);
    const proudOf = (a: P2, b: P2) => proudAt((a[1] + b[1]) / 2 / db);
    const gapped = (a: P2, b: P2) => (a[1] + b[1]) / 2 / db > GAP[0] && (a[1] + b[1]) / 2 / db < GAP[1];
    const left = (o: P2, n: P2): P2 => [o[0] + (n[0] - o[0]) * GAP_LEFT, o[1] + (n[1] - o[1]) * GAP_LEFT];
    for (let k = 0; k < ring_.length; k++) {
      const [[a, ai], [b, bi]] = [ring_[k]!, ring_[(k + 1) % ring_.length]!];
      // (Down the sides, the strips stand over it; along the lip, it runs on under their feet.)
      if (k !== ring_.length - 1 && Math.max(a[1], b[1]) <= SHOULDER * db + 1e-9) continue;
      // its outer side, its front, its inner side down to the face
      const proud = proudOf(a, b);
      const cut = k !== ring_.length - 1 && gapped(a, b);
      const [ai_, bi_] = cut ? [left(a, ai), left(b, bi)] : [ai, bi];
      rimSide(a, b, edgeOf(a, b).n, mul(HULL, 0.97), proud, -0.02);
      solid.poly([{ p: on(a, proud), n: fore, l: [0, 500] }, { p: on(b, proud), n: fore, l: [0, 500] }, { p: on(bi_, proud), n: fore, l: [SKIN_T, 500] }, { p: on(ai_, proud), n: fore, l: [SKIN_T, 500] }], mul(HULL, 1.04), MAT.hull, { size: [SKIN_T, 1000], edges: EDGE.rim + EDGE.rim * 4, facing: fore });
      solid.flat([on(ai_, proud), on(bi_, proud), onF(bi_), onF(ai_)], edgeOf(bi_, ai_).n, mul(HULL, cut ? 0.7 : 0.82), MAT.hull);
      // (Where the gap begins or ends, the rim's end across its inner part, from its front down to the face.)
      const following = ring_[(k + 2) % ring_.length]!;
      if (k + 1 < ring_.length - 1 && gapped(b, following[0]) !== cut) {
        const way = unit(sub(on(cut ? following[0] : a, 0), on(b, 0)));
        solid.flat([on(left(b, bi), proud), on(bi, proud), onF(bi), onF(left(b, bi))], cut ? way : mul(way, -1), mul(HULL, 0.88), MAT.hull);
      }
      // Where the hood begins, its end squared across the rim, facing down along it.
      const after = ring_[(k + 2) % ring_.length]!;
      const next = proudOf(b, after[0]);
      if (k !== ring_.length - 1 && next !== proud) solid.flat([on(b, proud), on(bi, proud), on(bi, next), on(b, next)], unit(sub(on(next > proud ? a : after[0], 0), on(b, 0))), mul(HULL, 0.9), MAT.hull);
    }
    // The strip down each side, in two pieces parted by its joint: its front, its outer side (the hull's own, run on), its inner side down
    // into the channel, a notch cut in that near its top; its foot on the lip's band, its head squared across, facing up the face.
    const sunk = -1.5 * STEP;
    for (const side of [-1, 1]) {
      const wide = (j: number) => (j > NOTCH[0] && j < NOTCH[1] ? STRIP - NOTCH[2] : STRIP);
      const edge = (j: number, w = wide(j)): [P2, P2] => {
        const s = j * db;
        const x = side * halfAt(LIP + s * up[1]);
        return [[x, s], [x - side * w, s]];
      };
      for (const [j0, j1] of [[0, JOINT], [JOINT + 0.3, SHOULDER]] as const) {
        const rows = [j0, ...Array.from({ length: Math.ceil(j1) - Math.floor(j0) + 1 }, (_, k) => Math.floor(j0) + k).filter((j) => j > j0 && j < j1), ...NOTCH.slice(0, 2).filter((j) => j > j0 && j < j1), j1].sort((a, b) => a - b);
        for (let k = 0; k + 1 < rows.length; k++) {
          const [ja, jb] = [rows[k]!, rows[k + 1]!];
          const w = wide((ja + jb) / 2);
          const [[o0, n0], [o1, n1]] = [edge(ja, w), edge(jb, w)];
          solid.poly([{ p: on(o0, STRIP_PROUD), n: fore, l: [0, 500] }, { p: on(o1, STRIP_PROUD), n: fore, l: [0, 500] }, { p: on(n1, STRIP_PROUD), n: fore, l: [w, 500] }, { p: on(n0, STRIP_PROUD), n: fore, l: [w, 500] }], mul(HULL, 1.04), MAT.hull, { size: [w, 1000], edges: EDGE.rim + EDGE.rim * 4, facing: fore });
          rimSide(o0, o1, (side > 0 ? edgeOf(o0, o1) : edgeOf(o1, o0)).n, mul(HULL, 0.97), STRIP_PROUD, -0.02);
          solid.flat([on(n0, STRIP_PROUD), on(n1, STRIP_PROUD), onF(n1, sunk), onF(n0, sunk)], (side > 0 ? edgeOf(n1, n0) : edgeOf(n0, n1)).n, mul(HULL, 0.8), MAT.hull);
          // (Where the notch begins or ends, its end across it.)
          if (k + 2 < rows.length && wide((jb + rows[k + 2]!) / 2) !== w) {
            const [a, b] = [edge(jb, STRIP)[1], edge(jb, STRIP - NOTCH[2])[1]];
            solid.flat([on(a, STRIP_PROUD), on(b, STRIP_PROUD), onF(b, sunk), onF(a, sunk)], w < STRIP ? up : mul(up, -1), mul(HULL, 0.9), MAT.hull);
          }
        }
        const [[oa, na], [ob, nb]] = [edge(j0), edge(j1)];
        solid.flat([on(oa, j0 === 0 ? RIM_PROUD : -0.02), j0 === 0 ? on(na, RIM_PROUD) : onF(na, sunk), on(na, STRIP_PROUD), on(oa, STRIP_PROUD)], mul(up, -1), mul(HULL, 0.85), MAT.hull);
        solid.flat([on(ob, -0.02), onF(nb, sunk), on(nb, STRIP_PROUD), on(ob, STRIP_PROUD)], up, mul(HULL, 0.95), MAT.hull);
      }
    }
    plate.fill(rect(0, 0, NI, NJ), { id: 4, tone: 1.02 });
    // The channel along the strips' inner edge and a little above them along the rim's: the cells inside that edge within its width of it.
    {
      const top = SHOULDER * db;
      const right: P2[] = [];
      for (let j = 0; j <= SHOULDER; j += 0.5) right.push([halfAt(LIP + j * db * up[1]) - STRIP, j * db]);
      for (const [, n] of pairs) if (n[0] > 0 && n[1] > top) right.push(n);
      right.sort((p, q) => p[1] - q[1]);
      const edgeLine: P2[] = [...right, ...right.slice().reverse().map(([x, s]): P2 => [-x, s])];
      const region: P2[] = [[right[0]![0], 0], ...edgeLine, [-right[0]![0], 0]];
      const far = (x: number, s: number) => {
        let d = Infinity;
        for (let k = 0; k + 1 < edgeLine.length; k++) {
          const [a, b] = [edgeLine[k]!, edgeLine[k + 1]!];
          const [ex, es] = [b[0] - a[0], b[1] - a[1]];
          const t = Math.max(0, Math.min(1, ((x - a[0]) * ex + (s - a[1]) * es) / (ex * ex + es * es || 1)));
          d = Math.min(d, Math.hypot(x - a[0] - ex * t, s - a[1] - es * t));
        }
        return d;
      };
      for (let cj = 0; cj < NJ; cj++)
        for (let ci = 0; ci < NI; ci++) {
          const [x, s] = [(ci + 0.5 - MID) * FACE_CELL, (cj + 0.5) * db];
          if (cj >= CHANNEL_END) continue;
          const width = CHANNEL * FACE_CELL;
          // (The cells the strip's edge crosses are taken whole, so its inner side stands in the channel.)
          if (far(x, s) < width && (inside(region, x, s) || far(x, s) < FACE_CELL * 0.75)) plate.fill(rect(ci, cj, ci + 1, cj + 1), { level: -1.5, id: 7, tone: 0.92 });
        }
    }
    // All the rest read off the card's view from above laid flat on this lattice, cell by cell (docs/JUMPER_PLAN.md), their places across
    // checked on its front view. Over the window, in the brow: a long six-sided bar across its middle, a short one over its left, a broad
    // plate over that, narrower at its top.
    plate.fill(path(MID - 13, 75, 'dr1 r24 ur1 ul1 l24 dl1'), { level: 1 });
    plate.fill(path(MID - 10, 77, 'dr1 r7 ur1 ul1 l7 dl1'), { level: 1 });
    plate.fill(path(MID - 6, 78, 'r13 ul2 l9 dl2'), { level: 0.6 });
    // The window: its frame and its glass their own, smooth (the lattice's steps would show on it), the face cut away under the frame.
    /** An outline moved out by so much, m (or by so much for the way a corner looks out), each corner along the middle of its two edges' ways out. */
    const moved = (poly: readonly P2[], by: number | ((m: P2) => number)): P2[] =>
      poly.map((p, i) => {
        const [a, b] = [poly[(i + poly.length - 1) % poly.length]!, poly[(i + 1) % poly.length]!];
        const way = (q: P2, w: P2): P2 => {
          const l = Math.hypot(w[0] - q[0], w[1] - q[1]) || 1;
          return [(w[1] - q[1]) / l, -(w[0] - q[0]) / l];
        };
        const [n1, n2] = [way(a, p), way(p, b)];
        const l = Math.hypot(n1[0] + n2[0], n1[1] + n2[1]) || 1;
        const m: P2 = [(n1[0] + n2[0]) / l, (n1[1] + n2[1]) / l];
        const k = (typeof by === 'number' ? by : by(m)) / Math.max(0.5, m[0] * n1[0] + m[1] * n1[1]);
        return [p[0] + m[0] * k, p[1] + m[1] * k];
      });
    const hole = moved(WINDOW, BEZEL / 2);
    for (let cj = 0; cj < NJ; cj++)
      for (let ci = 0; ci < NI; ci++) if (inside(hole, (ci + 0.5 - MID) * FACE_CELL, (cj + 0.5) * db)) plate.fill(rect(ci, cj, ci + 1, cj + 1), { gone: true });
    // Its frame: its front (glShip.ts sets its tiles in it), its outer side rounded down to the face (a quarter of an ellipse, in steps),
    // its inner side down to the sill.
    const [rim, frame, n] = [moved(WINDOW, BEZEL), COLOURS[MAT.bezel]!, WINDOW.length];
    const round = [0, 1, 2, 3, 4].map((k) => (k / 4) * (Math.PI / 2));
    /** On its rounded side, so far round (0 at its front, a right angle at the face): between the cut's level and the face's. */
    const flankAt = (p: P2, a: number): V3 => mix(onF(p), on(p), Math.cos(a));
    const flank = (m: P2) => FLANK + FLANK_SIDE * Math.max(0, Math.abs(m[0]) - 0.3) / 0.7;
    const rings = round.map((a) => moved(WINDOW, (m: P2) => BEZEL + flank(m) * Math.sin(a)));
    for (let i = 0; i < n; i++) {
      const [g0, g1, o0, o1] = [WINDOW[i]!, WINDOW[(i + 1) % n]!, rim[i]!, rim[(i + 1) % n]!];
      solid.poly([{ p: on(o0), n: fore, l: [0, 500] }, { p: on(o1), n: fore, l: [0, 500] }, { p: on(g1), n: fore, l: [BEZEL, 500] }, { p: on(g0), n: fore, l: [BEZEL, 500] }], frame, MAT.bezel, { size: [BEZEL, 1000], edges: EDGE.rim + EDGE.rim * 4, facing: fore });
      const out = edgeOf(o0, o1).n;
      const wide = flank([out[0], Math.hypot(out[1], out[2]) * Math.sign(dot(out, up) || 1)]);
      const tall = Math.max(0.02, tilt * ((o0[1] + o1[1]) / 2) * fore[2]);
      const turned = (a: number) => unit(add(mul(out, Math.sin(a) / wide), mul(fore, Math.cos(a) / tall)));
      for (let k = 0; k + 1 < round.length; k++) {
        const [a, b] = [round[k]!, round[k + 1]!];
        const [ra, rb] = [rings[k]!, rings[k + 1]!];
        solid.poly([{ p: flankAt(ra[i]!, a), n: turned(a), l: FAR }, { p: flankAt(rb[i]!, b), n: turned(b), l: FAR }, { p: flankAt(rb[(i + 1) % n]!, b), n: turned(b), l: FAR }, { p: flankAt(ra[(i + 1) % n]!, a), n: turned(a), l: FAR }], mul(frame, 0.95), MAT.bezel, { facing: turned((a + b) / 2) });
      }
      solid.flat([on(g0), on(g1), onF(g1, plate.sill * STEP), onF(g0, plate.sill * STEP)], edgeOf(g1, g0).n, mul(frame, 0.75), MAT.bezel);
    }
    // Its glass, a little bigger than the opening (its edge under the frame): from its middle out, in two rings.
    plate.glass = null;
    const pane = moved(WINDOW, 0.04);
    const middle: P2 = [0, ((WINDOW_FOOT + WINDOW_HEAD) / 2) * db];
    const halfway = pane.map(([x, s]): P2 => [x / 2, (s + middle[1]) / 2]);
    const pane_ = (p: P2): Corner => ({ p: onF(p, -0.02), n: fore, l: FAR });
    for (let i = 0; i < pane.length; i++) {
      const k = (i + 1) % pane.length;
      glass.poly([pane_(pane[i]!), pane_(pane[k]!), pane_(halfway[k]!), pane_(halfway[i]!)], COLOURS[MAT.glass]!, MAT.glass, { facing: fore });
      glass.poly([pane_(halfway[i]!), pane_(halfway[k]!), pane_(middle)], COLOURS[MAT.glass]!, MAT.glass, { facing: fore });
    }
    // At its foot, a trough sunk across it.
    plate.fill(rect(MID - 20, 4, MID + 20, 10), { level: -1.5, tone: 0.9 });
    // Under the window, its plates lie flush, parted by grooves: the broad band under the window, a notch in its top, stepping down to
    // the right, a tongue under its left; the left plate's edge down to the trough; the band over the trough; a short one between. Not the
    // same on both sides, as on the card.
    for (const line of [
      [[22, 24], [24, 26], [38, 26], [41, 29], [30, 29], [28, 31], [15, 31], [15, 34], [17, 36], [35, 36], [40, 31], [47, 31], [50, 28], [55, 28], [58, 31], [67, 31], [69, 29], [69, 27], [65, 27], [61, 23], [52, 23], [51, 22], [37, 22]],
      stepped([[16, 24], [16, 18], [18, 16], [19, 16], [22, 10]]),
      [[33, 19], [36, 19]],
      [[33, 17], [40, 17], [42, 15], [52, 15], [54, 13], [63, 13], [63, 11], [62, 10]],
      [[MID + 6, 79], [MID + 10, 79]],
    ] as P2[][])
      plate.carve(line);
    plate.emit(solid, glass);
    // Its other side, the cabin's front wall.
    plate.back(solid, plate.sill, COLOURS[MAT.cabin]!, MAT.cabin, cabin);
  }
  // The chin under the lip: the tube's own section cut by the chin's plane, one flat face.
  {
    const at = (x: number, y: number): V3 => [x, y, cutAt(y)];
    const right: V3[] = [];
    for (let i = ARC0 + 1; r.at[i]![1] < LIP; i++) right.push(at(r.at[i]![0], r.at[i]![1]));
    const face = [at(-KEEL_HALF, 0), at(KEEL_HALF, 0), ...right, at(halfAt(LIP), LIP), at(-halfAt(LIP), LIP), ...right.map(([x, y, z]): V3 => [-x, y, z]).reverse()];
    solid.flat(face, under, mul(HULL, 0.9), MAT.hull);
  }

  // --- The rear: one face leaning back, a little way in under the skin's edge; the hatch in its middle, a plate at each side.
  {
    const deep = INSET / -REAR_OUT[2];
    for (let c = 0; c < NU; c++) {
      const at = (i: number, by: number, more = 0): V3 => {
        const [x, y] = ringAt(i, by);
        return [x, y, rearAt(y) + more];
      };
      solid.flat([at(c, 0), at(c + 1, 0), at(c + 1, -SKIN_T), at(c, -SKIN_T)], REAR_OUT, mul(HULL, 1.02), MAT.hull, { clip: [nose] });
      solid.flat([at(c, -SKIN_T), at(c + 1, -SKIN_T), at(c + 1, -SKIN_T, deep), at(c, -SKIN_T, deep)], [-r.face[c]![0], -r.face[c]![1], 0], mul(HULL, 0.78), MAT.hull);
    }
    const [NI, NJ, MID] = [42, 36, 21];
    const row = Math.hypot(TALL, REAR_RUN) / 35;
    const origin = add(REAR_FOOT, mul(REAR_OUT, -INSET));
    const wall = new Sheet(NI, NJ, false, (i, j) => add(origin, [(i - MID) * CELL, REAR_UP[1] * j * row, REAR_UP[2] * j * row]), () => REAR_OUT, () => REAR_OUT, () => [CELL, row]);
    for (let c = 0; c < NU; c++) wall.clip.push({ n: [r.face[c]![0], r.face[c]![1], 0], d: r.face[c]![0] * r.at[c]![0] + r.face[c]![1] * r.at[c]![1] - SKIN_T + 0.002 });
    const both = (poly: readonly P2[], put: Put) => {
      const id = put.id ?? 3000 + 7 * poly.length + Math.round(13 * poly[0]![0] + 131 * poly[0]![1]);
      wall.fill(poly, { ...put, id });
      wall.fill(poly.map(([i, j]): P2 => [NI - i, j]), { ...put, id });
    };
    wall.fill(rect(0, 0, NI, NJ), { id: 6, tone: 0.99 });
    // As the card shows it from behind, laid flat on this lattice (docs/JUMPER_PLAN.md): the hatch some 2 m wide, up to the lintel over
    // it, its corners cut; on it an arch sunk a little, a narrower arch standing in that, a small plate over them; beside it, a plate each
    // side, parted where the pods' arms come out when they are out.
    wall.fill(oct(MID - 10, 2, MID + 10, 26, 2), { level: 1 });
    wall.fill(path(MID - 6, 3, 'r12 u17 ul2 l8 dl2 d17'), { raise: -0.6 });
    wall.fill(path(MID - 3, 5, 'r6 u11 ul1 l4 dl1 d11'), { raise: 0.6 });
    wall.fill(rect(MID - 2, 23, MID + 2, 25), { raise: 0.5 });
    both(path(MID + 12, 3, 'r5 u6 l5 d6'), { level: 1 });
    both(path(MID + 12, 12, 'r6 u11 ul2 l4 d13'), { level: 1 });
    // Over the hatch, an arched lintel standing proud, the light catching it; over that, up to the roof's end, a recess in shade, two small
    // lamps in it (the card's view from behind).
    wall.fill(rect(0, 29, NI, NJ), { level: -2, tone: 0.62 });
    wall.fill([[10, 26], [14, 30], [28, 30], [32, 26], [30, 26], [28, 28], [14, 28], [12, 26]], { level: 2, tone: 1.12 });
    for (const x of [MID - 5, MID + 4]) wall.fill(rect(x, 32, x + 1, 33), { level: -1.5, mat: MAT.lamp, tone: 1 });
    wall.emit(solid, glass);
  }

  // --- The cabin, seen through the glass: its shell, the floor, the wall behind the seats, the benches aft; the seats, the console, the lamps.
  {
    const CABIN = COLOURS[MAT.cabin]!;
    const [z0, z1] = [REAR, FRONT + 0.3];
    // (Its rear wall is the hatch's other side.)
    const aft: Plane = { n: REAR_OUT, d: rear.d - INSET - 0.08 };
    const clip = [...cabin, inner, chinIn, aft];
    const look = (i: number) => (i === ARC0 ? r.face[ARC0]! : i === ARC1 ? r.face[ARC1 - 1]! : r.looks[i]!);
    const shell = (i: number, more: number, z: number): Corner => ({ p: [r.at[i]![0] - (WALL_IN + more) * look(i)[0], r.at[i]![1] - (WALL_IN + more) * look(i)[1], z], n: [-look(i)[0], -look(i)[1], 0], l: FAR });
    for (let c = ARC0; c < ARC1; c++) solid.poly([shell(c, 0, z0), shell(c + 1, 0, z0), shell(c + 1, 0, z1), shell(c, 0, z1)], mul(CABIN, 0.96), MAT.cabin, { clip });
    // Ribs round its walls and roof.
    for (const z of [-2.6, -1.7, -0.8, 1, 2]) {
      const [deep, broad] = [0.07, 0.14];
      for (let c = ARC0; c < ARC1; c++) {
        solid.poly([shell(c, deep, z), shell(c + 1, deep, z), shell(c + 1, deep, z + broad), shell(c, deep, z + broad)], mul(CABIN, 0.8), MAT.cabin, { clip });
        for (const [at, n] of [[z, [0, 0, -1]], [z + broad, [0, 0, 1]]] as const) solid.flat([shell(c, 0, at).p, shell(c + 1, 0, at).p, shell(c + 1, deep, at).p, shell(c, deep, at).p], [...n] as V3, mul(CABIN, 0.68), MAT.cabin, { clip });
      }
    }
    solid.flat([[-HALF, FLOOR, z0], [HALF, FLOOR, z0], [HALF, FLOOR, z1], [-HALF, FLOOR, z1]], [0, 1, 0], COLOURS[MAT.floor]!, MAT.floor, { clip });
    const within = (x: number, y: number): V3 => [x, y, rearAt(y) + (INSET + 0.08) / -REAR_OUT[2]];
    solid.flat([within(-HALF, 0), within(HALF, 0), within(HALF, TALL), within(-HALF, TALL)], mul(REAR_OUT, -1), mul(CABIN, 0.9), MAT.cabin, { clip: cabin });
    // The wall behind the seats, a doorway in its middle.
    const [door, lintel, behind] = [0.52, 2.2, 0.1];
    for (const [x0, x1, y0] of [[-HALF, -door, FLOOR], [door, HALF, FLOOR], [-door, door, lintel]] as const)
      for (const [z, n] of [[behind + 0.05, [0, 0, 1]], [behind - 0.05, [0, 0, -1]]] as const) solid.flat([[x0, y0, z], [x1, y0, z], [x1, TALL, z], [x0, TALL, z]], [...n] as V3, mul(CABIN, 0.92), MAT.cabin, { clip: cabin });
    for (const x of [-door, door]) solid.flat([[x, FLOOR, behind - 0.05], [x, FLOOR, behind + 0.05], [x, lintel, behind + 0.05], [x, lintel, behind - 0.05]], [-Math.sign(x), 0, 0], mul(CABIN, 0.8), MAT.cabin);
    solid.flat([[-door, lintel, behind - 0.05], [door, lintel, behind - 0.05], [door, lintel, behind + 0.05], [-door, lintel, behind + 0.05]], [0, -1, 0], mul(CABIN, 0.8), MAT.cabin);
    // Benches along the walls aft.
    for (const x of [-1, 1]) {
      solid.box([x * 1.02 - 0.2, FLOOR, REAR + REAR_RUN + 0.6], [x * 1.02 + 0.2, FLOOR + 0.42, behind - 0.3], COLOURS[MAT.seat]!, MAT.seat);
      solid.box([x * 1.28 - 0.07, FLOOR + 0.42, REAR + REAR_RUN + 0.6], [x * 1.28 + 0.07, FLOOR + 0.95, behind - 0.3], mul(COLOURS[MAT.seat]!, 1.15), MAT.seat);
    }
    // Four seats, two and two: a foot, a cushion, arms, a tall back leaning, its broad shoulders, a headrest.
    const SEAT = COLOURS[MAT.seat]!;
    for (const [x, z] of [[-0.55, 1.4], [0.55, 1.4], [-0.55, 0.62], [0.55, 0.62]] as const) {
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
    // The console under the glass, as the card shows it through the window: a broad desk sloping to the pilots, its lit panels left and
    // right, a tall column in its middle, lit on its top; a stand between the seats.
    const LAMP = COLOURS[MAT.lamp]!;
    // (It runs forward under the glass to the nose's own wall, which cuts it.)
    const [d0, d1, top] = [1.85, 3.8, FLOOR + 1.0];
    const desk = (p: V3): V3 => [p[0], p[1] + (p[1] > FLOOR + 0.5 ? (p[2] - d0) * 0.12 : 0), p[2]];
    solid.box([-1.35, FLOOR, d0], [1.35, top, d1], mul(CABIN, 0.7), MAT.cabin, desk, '', [inner, chinIn]);
    solid.box([-0.24, FLOOR, d0 + 0.15], [0.24, top + 0.5, d0 + 0.8], mul(CABIN, 0.62), MAT.cabin, undefined, '', [inner]);
    solid.flat([[-0.2, top + 0.505, d0 + 0.2], [0.2, top + 0.505, d0 + 0.2], [0.2, top + 0.505, d0 + 0.75], [-0.2, top + 0.505, d0 + 0.75]], [0, 1, 0], LAMP, MAT.lamp, { clip: [inner] });
    solid.flat([[-0.2, top + 0.1, d0 + 0.145], [0.2, top + 0.1, d0 + 0.145], [0.2, top + 0.42, d0 + 0.145], [-0.2, top + 0.42, d0 + 0.145]], [0, 0, -1], mul(LAMP, 0.85), MAT.lamp);
    for (const [x0, x1] of [[-1.2, -0.36], [0.36, 1.2]] as const) solid.flat([desk([x0, top + 0.01, d0 + 0.1]), desk([x1, top + 0.01, d0 + 0.1]), desk([x1, top + 0.01, d0 + 0.85]), desk([x0, top + 0.01, d0 + 0.85])], unit([0, 1, -0.12]), LAMP, MAT.lamp, { clip: [inner] });
    solid.box([-0.17, FLOOR, d0 - 0.75], [0.17, FLOOR + 0.5, d0 - 0.02], mul(CABIN, 0.5), MAT.cabin);
    solid.flat([[-0.12, FLOOR + 0.505, d0 - 0.66], [0.12, FLOOR + 0.505, d0 - 0.66], [0.12, FLOOR + 0.505, d0 - 0.08], [-0.12, FLOOR + 0.505, d0 - 0.08]], [0, 1, 0], mul(LAMP, 0.8), MAT.lamp);
    // The lamps overhead, fore and aft.
    const fore = noseAt(LAMP_Y) - LAMP_BACK;
    for (const [x, za, zb] of [[-0.5, fore - 0.7, fore], [0.5, fore - 0.7, fore], [-0.5, -2.2, -0.9], [0.5, -2.2, -0.9]] as const) {
      const y = LAMP_Y;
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
