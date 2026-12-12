// The puddle jumper's cabin (jumper.ts): its cockpit, seen through the windshield, as the set's still through the windshield's opening shows it (36);
// behind a bulkhead its aft cabin, seen with its ramp down (ramp.ts), as the show's clip of the set piece open in a forest shows it, its benches,
// posts and ledges put in space through the camera that filmed them: padded benches down both sides, a vault on ribs, a lamp at each rib's foot,
// light bars overhead. In the hull's own frame, m; heights over its floor, which is level with the ramp's hinge. Pure.
import { COLOURS, MAT, Mesh, add, cross, dot, mul, sub, unit, withHole, type Corner } from './mesh.ts';
import { RAMP, REAR_SUNK, TILE, doorway, rearSurface } from './ramp.ts';
import { area2, inset, keepSide, triangles, type P2, type Surface, type V3 } from './relief.ts';
import { SHAPE, ends, type Shape } from './shape.ts';

/**
 * How thick its skin is round the cabin, m; how far behind the rear's plane the inside of its rear wall is; how far behind the nose's plane the
 * inside of its face is, and lower down, behind the pocket and its slot (from so far up the plane).
 */
const WALL_IN = 0.15;
const REAR_IN = 0.157;
export const FACE_IN = 0.2;
const LOW_IN = { to: 1.705, deep: 0.3 };
/** How high its floor is in the hull: level with the hinge, so that the ramp, down, carries on from it. */
export const FLOOR = RAMP.hinge[0];
/** So high over it. */
const up = (h: number) => FLOOR + h;

/**
 * The cockpit's lit things and where they are: the dialling keys in rows; small keys; six-sided panels down the walls, blue-violet and pale (aft
 * of the console's front, m; up from the floor, m; across, m); the screens either side of the doorway; how far aft of the console's front the
 * bulkhead stands, m, how thick it is, and its doorway.
 */
const KEYS: V3 = [0.95, 0.9, 0.82];
const PANEL_BLUE: V3 = [0.42, 0.4, 1];
const PANEL_PALE: V3 = [0.86, 0.85, 0.76];
const SCREEN: V3 = [0.74, 0.77, 0.74];
const STARBOARD_PANELS: readonly { aft: number; up: number; r: number; blue: boolean }[] = [
  { aft: 0.75, up: 0.9, r: 0.13, blue: true },
  { aft: 1.15, up: 0.95, r: 0.17, blue: false },
  { aft: 1.6, up: 1.1, r: 0.16, blue: true },
  { aft: 2.0, up: 1.0, r: 0.17, blue: false },
  { aft: 1.9, up: 1.5, r: 0.1, blue: true },
];
const PORT_PANELS: readonly { aft: number; up: number; r: number; blue: boolean }[] = [
  { aft: 0.8, up: 0.95, r: 0.15, blue: false },
  { aft: 1.2, up: 0.9, r: 0.15, blue: true },
  { aft: 1.6, up: 1.05, r: 0.17, blue: false },
  { aft: 2.0, up: 1.1, r: 0.14, blue: true },
  { aft: 1.85, up: 1.53, r: 0.1, blue: true },
];
const BULKHEAD = { aft: 2.3, thick: 0.1, half: 0.46, top: 2.15 };

/**
 * The aft cabin, across from its middle and up from its floor (m), both sides the same, each line up from the aisle and out: a bench's base seen
 * from its end (a toe board, a ledge over it, set back over that, a lip), its seat's front edge and its top, its back leaning from one place to
 * another, three rolls in it, so thick; over it the side's lining, leaning out to a ledge.
 */
const BENCH: readonly P2[] = [[0.5, 0], [0.5, 0.07], [0.48, 0.075], [0.48, 0.15], [0.55, 0.19], [0.55, 0.3], [0.47, 0.33], [0.47, 0.41]];
const SEAT: readonly P2[] = [[0.51, 0.41], [0.5, 0.43], [0.505, 0.455], [0.535, 0.48], [0.6, 0.49], [0.8, 0.492], [1.0, 0.485]];
const BACK = { from: [0.99, 0.49] as P2, to: [1.05, 0.935] as P2, rolls: 3, deep: 0.055 };
const LINING: readonly P2[] = [[1.0, 0.41], [1.07, 0.95], [1.3, 1.49]];
/** The board that ends them aft: its edge to the aisle. */
const BOARD: readonly P2[] = [[0.92, 0.41], [0.95, 0.935], [1.01, 0.965], [1.1, 1.2], [1.14, 1.2], [1.25, 1.49], [1.25, 1.56]];
/** Forward of the hinge (m): where the benches' bases begin, the board from and to, how wide a seat is. */
const FROM = { base: 0.45, board: 0.6, seats: 0.665 };
const SEAT_WIDE = 0.4;
/** The vault's ribs: the first so far forward of the hinge, then so far apart, so wide, so far proud of the skin; their feet on ledges so high up. */
const RIBS = { from: 0.2, apart: 0.885, wide: 0.46, proud: 0.12, foot: 1.57, ledge: [1.49, 1.58] as const };
const LEATHER: V3 = [0.37, 0.335, 0.3];
const PALE: V3 = [0.5, 0.47, 0.41];
const LAMP: V3 = [1, 0.8, 0.5];
const BAR: V3 = [1, 0.93, 0.8];

/**
 * The cabin: its walls the skin's inside, its floor, the cockpit, the bulkhead, the aft cabin, its rear wall with the doorway in it. `half`: the
 * hull's section, its port half from the middle of its floor; `glass`: the windshield's outline on the face. (The cockpit's ceiling lights are
 * left out: they are on the face's inside, which nothing outside can see through the glass.)
 */
export function cabin(solid: Mesh, s: Shape, half: readonly { p: P2; n: P2; s: number }[], glass: readonly P2[]) {
  const e = ends(s);
  const IN = COLOURS[MAT.cabin]!;
  // (The skin's inside: the section moved in, over the floor; from the rear wall's inside to the face's.)
  const moved = (deep: number, over: number) => half.filter((c) => c.p[1] - c.n[1] * deep >= over).map((c): P2 => [c.p[0] - c.n[0] * deep, c.p[1] - c.n[1] * deep]);
  const arch = moved(WALL_IN, FLOOR);
  const pts: P2[] = [[arch[0]![0], FLOOR], ...arch, ...arch.slice(0, -1).reverse().map(([x, y]): P2 => [-x, y]), [-arch[0]![0], FLOOR]];
  /** How far out from the middle the skin's inside is so high up. */
  const across = (y: number) => {
    for (let i = 1; i < arch.length; i++) {
      const [a, b] = [arch[i - 1]!, arch[i]!];
      if ((a[1] - y) * (b[1] - y) <= 0 && a[1] !== b[1]) return a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]);
    }
    return arch[0]![0];
  };
  const rear = rearSurface(s);
  const fore = (y: number) => Math.min(e.front + (-FACE_IN - (y - s.lip) * e.faceOut[1]) / e.faceOut[2], e.chinAt(y) - WALL_IN);
  const aft = (y: number) => e.rearAt(y) - REAR_IN / e.rearOut[2];
  const desk = fore(up(0.8)) - 0.05;
  const zb = desk - BULKHEAD.aft;
  const aisle = zb - BULKHEAD.thick;
  const hinge = RAMP.hinge[1];
  // The skin's inside: darker in the aft cabin, darkest by the doorway, low down. (It runs on a little past the floor, the rear wall and the face's
  // inside, so that no sun gets in between.)
  const PAST = 0.04;
  const [a0, a1] = [arch[0]!, arch[1]!];
  const foot = a0[0] - ((a1[0] - a0[0]) * (a0[1] - FLOOR + PAST)) / (a1[1] - a0[1]);
  const shell: P2[] = [[foot, FLOOR - PAST], ...pts.slice(1, -1), [-foot, FLOOR - PAST]];
  for (let i = 0; i + 1 < shell.length; i++) {
    const [a, b] = [shell[i]!, shell[i + 1]!];
    const n = unit([-(b[1] - a[1]), b[0] - a[0], 0]);
    const inward: V3 = dot(n, [-(a[0] + b[0]) / 2, 1.4 - (a[1] + b[1]) / 2, 0]) > 0 ? n : mul(n, -1);
    const low = (a[1] + b[1]) / 2 < up(RIBS.ledge[0]);
    const board = hinge + FROM.board;
    const spans: [(y: number) => number, (y: number) => number, number][] = [
      [(y) => aft(y) - PAST, () => board, low ? 0.4 : 0.8], [() => board, () => aisle, 0.8], [() => aisle, (y) => fore(y) + PAST, 1],
    ];
    for (const [z0, z1, lit] of spans) solid.flat([[a[0], a[1], z0(a[1])], [b[0], b[1], z0(b[1])], [b[0], b[1], z1(b[1])], [a[0], a[1], z1(a[1])]], inward, mul(IN, lit), MAT.cabin);
  }
  // Its rear wall, the doorway cut in it; the doorway's sides and head, from the rear's face in to it.
  const v = (y: number) => (y - rear.at(0, 0, -REAR_IN)[1]) / (rear.at(0, 1, 0)[1] - rear.at(0, 0, 0)[1]);
  const way = doorway(v(FLOOR));
  solid.laid(rear, [...pts.map(([x, y]): P2 => [x, v(y)]), way[0]!, ...way.slice(2).reverse(), way[1]!], -REAR_IN, mul(IN, 0.9), MAT.cabin, true);
  solid.wall(rear, way, -REAR_IN, -REAR_SUNK, mul(COLOURS[MAT.deck]!, 0.7), MAT.cabin, true, (i) => i !== 0);
  // The face's inside, the window cut out of it.
  const upFace = unit([0, s.tall - s.lip, -s.noseRun]);
  const surf: Surface = { at: (x, w, h) => [x + e.faceOut[0] * h, s.lip + upFace[1] * w + e.faceOut[1] * h, e.front + upFace[2] * w + e.faceOut[2] * h], out: () => e.faceOut, bends: [] };
  const inner = (deep: number) => pts.filter(([, y]) => y >= s.lip).map(([x, y]): P2 => [x, (y - s.lip + deep * e.faceOut[1]) / upFace[1]]);
  const high = keepSide(inner(FACE_IN), ([, w]) => w - LOW_IN.to);
  const low = keepSide(inner(LOW_IN.deep), ([, w]) => LOW_IN.to - w);
  solid.laid(surf, withHole(high, glass), -FACE_IN, mul(IN, 0.9), MAT.cabin, true);
  solid.laid(surf, low, -LOW_IN.deep, mul(IN, 0.9), MAT.cabin, true);
  const wide = Math.max(...low.map(([x]) => x));
  solid.flat([surf.at(-wide, LOW_IN.to, -LOW_IN.deep), surf.at(wide, LOW_IN.to, -LOW_IN.deep), surf.at(wide, LOW_IN.to, -FACE_IN), surf.at(-wide, LOW_IN.to, -FACE_IN)], upFace, mul(IN, 0.9), MAT.cabin);
  // The floor, out through the doorway to the hinge; a mat full of holes on it by the doorway, as on the ramp.
  const level: Surface = { at: (x, z, h) => [x, FLOOR + h, z], out: () => [0, 1, 0], bends: [] };
  const [zf, za, xf, xw] = [fore(FLOOR), aft(FLOOR), Math.abs(pts[0]![0]), way[1]![0]];
  solid.laid(level, [[-xw, hinge], [xw, hinge], [xw, za], [xf, za], [xf, zf], [-xf, zf], [-xf, za], [-xw, za]], 0, COLOURS[MAT.floor]!, MAT.floor);
  const mat: P2[] = [[-2.5 * TILE, za + 0.02], [2.5 * TILE, za + 0.02], [2.5 * TILE, za + 0.02 + 2 * TILE], [-2.5 * TILE, za + 0.02 + 2 * TILE]];
  solid.laid(level, mat, 0.012, COLOURS[MAT.rubber]!, MAT.rubber, false, (x, z) => [x + 2.5 * TILE, z - za - 0.02]);
  solid.wall(level, mat, 0, 0.012, mul(COLOURS[MAT.rubber]!, 0.5), MAT.cabin);
  const box = (lo: V3, hi: V3, col: V3, mat: number) => {
    const c = (x: number, y: number, z: number): V3 => [x ? hi[0] : lo[0], y ? hi[1] : lo[1], z ? hi[2] : lo[2]];
    const faces: [V3[], V3][] = [
      [[c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)], [-1, 0, 0]], [[c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)], [1, 0, 0]],
      [[c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)], [0, 1, 0]], [[c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)], [0, -1, 0]],
      [[c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)], [0, 0, -1]], [[c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)], [0, 0, 1]],
    ];
    for (const [f, n] of faces) solid.flat(f, n, col, mat);
  };
  const DARK = mul(IN, 0.55);
  // The console under the window, the cabin's width: in its middle a raised block, its top the dialling keys lit in rows; small lit
  // keys either side.
  box([-1.2, FLOOR, desk - 0.55], [1.2, up(0.7), desk], mul(IN, 0.8), MAT.cabin);
  box([-0.32, up(0.7), desk - 0.5], [0.32, up(0.78), desk - 0.06], DARK, MAT.cabin);
  for (let k = 0; k < 5; k++) {
    const z = desk - 0.45 + k * 0.08;
    const y = up(0.785);
    solid.flat([[-0.27, y, z], [0.27, y, z], [0.27, y, z + 0.05], [-0.27, y, z + 0.05]], [0, 1, 0], KEYS, MAT.lamp);
  }
  for (const side of [-1, 1])
    for (const [k, x] of [0.52, 0.72, 0.92].entries()) {
      const z = desk - 0.36 + (k % 2) * 0.12;
      const y = up(0.705);
      solid.flat([[side * (x - 0.07), y, z], [side * (x + 0.07), y, z], [side * (x + 0.07), y, z + 0.1], [side * (x - 0.07), y, z + 0.1]], [0, 1, 0], k === 1 ? PANEL_PALE : PANEL_BLUE, MAT.lamp);
    }
  // Two grey seats behind it, their backs high, a headrest and two arms each.
  const GREY = COLOURS[MAT.seat]!;
  for (const x of [-0.6, 0.6]) {
    const z = desk - 1.2;
    box([x - 0.2, FLOOR, z - 0.45], [x + 0.2, up(0.27), z - 0.05], mul(GREY, 0.6), MAT.seat);
    box([x - 0.27, up(0.27), z - 0.5], [x + 0.27, up(0.43), z], GREY, MAT.seat);
    box([x - 0.27, up(0.43), z - 0.62], [x + 0.27, up(1.1), z - 0.48], GREY, MAT.seat);
    box([x - 0.15, up(1.1), z - 0.6], [x + 0.15, up(1.31), z - 0.5], mul(GREY, 1.1), MAT.seat);
    for (const a of [-1, 1]) box([x + a * 0.27 - (a > 0 ? 0 : 0.07), up(0.43), z - 0.5], [x + a * 0.27 + (a > 0 ? 0.07 : 0), up(0.61), z - 0.06], mul(GREY, 0.8), MAT.seat);
  }
  // Down each wall six-sided panels glowing, blue-violet and pale, where the face leaves wall enough over them.
  for (const [side, panels] of [[-1, STARBOARD_PANELS], [1, PORT_PANELS]] as const)
    for (const pl of panels) {
      const [z, y, r] = [desk - pl.aft, up(pl.up), pl.r];
      if (z + r + 0.05 > fore(y + r)) continue;
      const x = side * (Math.min(across(y - r), across(y + r)) - 0.02);
      const hex = (rr: number, dx: number) =>
        Array.from({ length: 6 }, (_, k): V3 => [x - side * dx, y + rr * Math.sin((k * Math.PI) / 3), z + rr * Math.cos((k * Math.PI) / 3)]);
      solid.flat(hex(r + 0.035, 0), [-side, 0, 0], DARK, MAT.cabin);
      solid.flat(hex(r, 0.006), [-side, 0, 0], pl.blue ? PANEL_BLUE : PANEL_PALE, MAT.lamp);
    }
  // Behind the seats a bulkhead across the cabin, a doorway in its middle to the aft cabin, a lit screen either side.
  const wall: Surface = { at: (x, y, h) => [x, y, zb + h], out: () => [0, 0, 1], bends: [] };
  const [hw, head] = [BULKHEAD.half, up(BULKHEAD.top)];
  const shut: P2[] = [[hw, FLOOR], ...pts, [-hw, FLOOR], [-hw, head], [hw, head]];
  solid.laid(wall, shut, 0, mul(IN, 0.85), MAT.cabin);
  solid.laid(wall, shut, -BULKHEAD.thick, mul(IN, 0.95), MAT.cabin, true);
  for (const side of [-1, 1]) solid.flat([[side * hw, FLOOR, aisle], [side * hw, FLOOR, zb], [side * hw, head, zb], [side * hw, head, aisle]], [-side, 0, 0], mul(PALE, 0.8), MAT.cabin);
  solid.flat([[-hw, head, aisle], [hw, head, aisle], [hw, head, zb], [-hw, head, zb]], [0, -1, 0], mul(IN, 0.7), MAT.cabin);
  for (const side of [-1, 1]) {
    const [x0, x1] = [side * 0.58, side * 1.06];
    const frame: P2[] = [[x0, up(1.11)], [x1, up(1.11)], [x1, up(1.57)], [x0, up(1.57)]];
    solid.laid(wall, side > 0 ? frame : [...frame].reverse(), 0.01, DARK, MAT.cabin);
    solid.laid(wall, inset(side > 0 ? frame : [...frame].reverse(), 0.04), 0.016, SCREEN, MAT.lamp);
  }
  // --- The aft cabin.
  const at = (d: number) => hinge + d;
  /** A flat shape across the cabin, facing fore or aft, as much of it as is inside the skin (as if it ran on into it). */
  const cap = (shape: readonly P2[], z: number, way: 1 | -1, col: V3, mat: number) => {
    const turned = area2(pts) > 0 ? pts : [...pts].reverse();
    for (const t of triangles(shape)) {
      let piece = t.map((i) => shape[i]!) as P2[];
      for (let i = 0; i < turned.length && piece.length; i++) {
        const [a, b] = [turned[i]!, turned[(i + 1) % turned.length]!];
        piece = keepSide(piece, (p) => (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]));
      }
      solid.flat(piece.map(([x, y]): V3 => [x, y, z]), [0, 0, way], col, mat);
    }
  };
  /** A line of one of its sides (up from the aisle and out) drawn out along the cabin, from one place to another, facing its left; smooth if asked. */
  const strip = (side: number, line: readonly P2[], z0: number, z1: number, col: V3, mat: number, smooth = false) => {
    const ways = line.slice(1).map((b, i) => unit([-side * (b[1] - line[i]![1]), b[0] - line[i]![0], 0]));
    const along = line.map((_, i) => unit(add(ways[Math.max(0, i - 1)]!, ways[Math.min(ways.length - 1, i)]!)));
    for (let i = 0; i + 1 < line.length; i++) {
      const [a, b] = [line[i]!, line[i + 1]!];
      const corner = ([x, h]: P2, z: number, n: V3): Corner => ({ p: [side * x, up(h), z], n });
      const [na, nb] = smooth ? [along[i]!, along[i + 1]!] : [ways[i]!, ways[i]!];
      solid.poly([corner(a, z0, na), corner(b, z0, nb), corner(b, z1, nb), corner(a, z1, na)], col, mat, { facing: ways[i]! });
    }
  };
  const LINED = mul(IN, 1.05);
  for (const side of [1, -1]) {
    const put = (line: readonly P2[]): P2[] => line.map(([x, h]): P2 => [side * x, up(h)]);
    const skin = (h: number): P2 => [across(up(h)), h];
    // The bench: its base and its end, its seats, its back's rolls.
    strip(side, [...BENCH, skin(0.41)], at(FROM.base), aisle, mul(IN, 0.95), MAT.cabin);
    cap(put([...BENCH, [1.8, 0.41], [1.8, 0]]), at(FROM.base), -1, mul(IN, 0.8), MAT.cabin);
    const seats = Math.floor((aisle - at(FROM.seats)) / SEAT_WIDE);
    const each = (aisle - at(FROM.seats)) / seats;
    for (let k = 0; k < seats; k++) {
      const [z0, z1] = [at(FROM.seats) + each * k + 0.007, at(FROM.seats) + each * (k + 1) - 0.007];
      const pad = (line: readonly P2[], close: readonly P2[], col: V3) => {
        strip(side, line, z0, z1, col, MAT.seat, true);
        for (const [z, way] of [[z0, -1], [z1, 1]] as const) cap(put([...line, ...close]), z, way, mul(col, 0.7), MAT.seat);
      };
      pad(SEAT, [[1.0, 0.41]], LEATHER);
      for (let r = 0; r < BACK.rolls; r++) {
        const place = (t: number): P2 => [BACK.from[0] + (BACK.to[0] - BACK.from[0]) * t, BACK.from[1] + (BACK.to[1] - BACK.from[1]) * t];
        const roll = Array.from({ length: 9 }, (_, i): P2 => {
          const t = i / 8;
          const [x, h] = place((r + 0.02 + 0.96 * t) / BACK.rolls);
          return [x - BACK.deep * Math.pow(Math.sin(Math.PI * t), 0.6), h];
        });
        pad(roll, [], mul(LEATHER, 1.08));
      }
    }
    // Over it the side's lining out to its ledge, two lines in it; the board that ends them aft, dark behind, its edge pale.
    strip(side, [...LINING, skin(1.49)], at(FROM.board) + 0.02, aisle, LINED, MAT.cabin);
    const board = at(FROM.board);
    cap(put([...BOARD, [1.8, 1.56], [1.8, 0.41]]), board, -1, mul(IN, 0.35), MAT.cabin);
    cap(put([...BOARD, [1.8, 1.56], [1.8, 0.41]]), board + 0.05, 1, mul(IN, 0.6), MAT.cabin);
    strip(side, [...BOARD, skin(1.56)], board, board + 0.05, PALE, MAT.cabin);
  }
  // The vault: the skin's inside, ribs proud of it from one side over to the other, each foot on a ledge, a lamp in its front; light bars overhead
  // between them.
  const [proud, flush] = [moved(WALL_IN + RIBS.proud, 0), moved(WALL_IN, 0)];
  const feet = proud.findIndex((p) => p[1] >= up(RIBS.foot));
  const last = proud.length - 1;
  for (let d: number = RIBS.from; at(d) < aisle - 0.1; d += RIBS.apart) {
    const [z0, z1] = [at(d), Math.min(at(d + RIBS.wide), aisle)];
    for (const side of [1, -1]) {
      const put = ([x, y]: P2, z: number): V3 => [side * x, y, z];
      for (let k = feet; k < last; k++) {
        const [a, b, c, f] = [proud[k]!, proud[k + 1]!, flush[flush.length - 1 - (last - k)]!, flush[flush.length - 1 - (last - k - 1)]!];
        const n = unit(cross(sub(put(b, z0), put(a, z0)), [0, 0, 1]));
        solid.flat([put(a, z0), put(b, z0), put(b, z1), put(a, z1)], dot(n, put(a, 0)) < 0 ? n : mul(n, -1), LINED, MAT.cabin);
        for (const [z, way] of [[z0, -1], [z1, 1]] as const) if (z < aisle - 1e-6) solid.flat([put(a, z), put(b, z), put(f, z), put(c, z)], [0, 0, way], mul(IN, 0.5), MAT.cabin);
      }
      const x = proud[feet]![0] - 0.05;
      const [lo, hi] = RIBS.ledge;
      const [x0, x1] = [side * x, side * across(up(hi))];
      box([Math.min(x0, x1), up(lo), z0], [Math.max(x0, x1), up(hi), z1], mul(PALE, 0.9), MAT.cabin);
      solid.flat([[x0 - side * 0.003, up(lo) + 0.018, z0 + 0.05], [x0 - side * 0.003, up(lo) + 0.018, z1 - 0.05], [x0 - side * 0.003, up(hi) - 0.018, z1 - 0.05], [x0 - side * 0.003, up(hi) - 0.018, z0 + 0.05]], [-side, 0, 0], LAMP, MAT.lamp);
    }
    // (Over the rear wall's side of the first too.)
    const gaps = [at(d + RIBS.wide + (RIBS.apart - RIBS.wide) / 2), ...(d === RIBS.from ? [at(d - 0.25)] : [])];
    for (const z of gaps) {
      if (z > aisle - 0.15) continue;
      const y = flush[flush.length - 1]![1] - 0.07;
      box([-0.36, y, z - 0.13], [0.36, y + 0.03, z + 0.13], mul(IN, 0.6), MAT.cabin);
      for (const side of [-1, 1])
        for (const k of [-0.075, 0.075]) solid.flat([[side * 0.03, y - 0.003, z + k - 0.02], [side * 0.33, y - 0.003, z + k - 0.02], [side * 0.33, y - 0.003, z + k + 0.02], [side * 0.03, y - 0.003, z + k + 0.02]], [0, -1, 0], BAR, MAT.lamp);
    }
  }
}

/** Where its cabin's lamps are overhead, fore and aft, for glShip.ts's light in it. */
export const LAMPS: readonly V3[] = [[0, SHAPE.tall - 0.45, 0.7], [0, SHAPE.tall - 0.45, -1.5]];
