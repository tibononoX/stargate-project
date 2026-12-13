// The puddle jumper's inside (jumper.ts): a room (room.ts) narrower than its hull, as the set's is, the hull's pods in their bays either side of it; its
// cockpit (cockpit.ts), seen through the windshield; behind a bulkhead that leans (bulkhead.ts) its aft cabin, seen with its ramp down (ramp.ts), as the
// show's clip of the set piece open in a forest shows it through the camera that filmed it, and the films of the set's inside: padded benches down both sides
// between the posts and on to the bulkhead, three rows of blocks in their backs, over them a raised band, a lamp, the vault; its rear wall with the doorway
// in it. In the hull's own frame, m; heights over its floor, which is level with the ramp's hinge. Pure.
import { detail } from './detail.ts';
import { aftFace, bulkhead, leaf, sidesOf } from './bulkhead.ts';
import { HUNG, LONG, cockpit, zigzag } from './cockpit.ts';
import { COLOURS, MAT, Mesh, add, cross, dot, mul, sub, unit, withHole, type Corner } from './mesh.ts';
import { RAMP, REAR_SUNK, TILE, doorway, rearSurface } from './ramp.ts';
import { inset, keepSide, triangles, type P2, type Surface, type V3 } from './relief.ts';
import { Inside, TRAY, VAULT, bay, ceiling, hung, tubesOf, type Bay, type Half, type Side } from './room.ts';
import { WELL } from './pods.ts';
import { ends, type Shape } from './shape.ts';

/**
 * How thick its skin is round the cabin, m; how far behind the rear's plane the inside of its rear wall is; how far behind the nose's plane the
 * inside of its face is, and lower down, behind the pocket and its slot (from so far up the plane).
 */
const WALL_IN = 0.15;
const REAR_IN = 0.157;
const FACE_IN = 0.2;
const LOW_IN = { to: 1.705, deep: 0.3 };
/**
 * The windshield's rim, seen from inside: from behind its pane its opening flares out round (so far, how deep behind the nose's plane), to a crisp edge
 * standing out of the face's inside, the last of it pale.
 */
const RIM: readonly P2[] = [[0, 0.177], [0.016, 0.212], [0.045, 0.245], [0.081, 0.2632], [0.085, 0.265]];
/** Beside the pods' bays (pods.ts), which begin just behind its walls, its floor goes so far out from its middle, up to so far along the hull (z). */
const BAYS = { out: 1.1, to: 0.6 };
/** How high its floor is in the hull: level with the hinge, so that the ramp, down, carries on from it. */
export const FLOOR = RAMP.hinge[0];
/** So high over it. */
const up = (h: number) => FLOOR + h;

/**
 * Forward of the hinge: its aft cabin's posts, the first where the clip in the forest has it, the others a fifth closer together than in the set, as the
 * cockpit's are; its shells so long. Where the bulkhead is along the ship, its fore face at its doorway's head.
 */
const POSTS = [0.49, 1.206, 1.922] as const;
const SHELL = 0.345;
export const BULKHEAD = RAMP.hinge[1] + 2.36;
/** Its struts' steps, lower than the cockpit's; before the one by the bulkhead its benches stop short, so far. */
const STRUT: P2 = [0.88, 1.16];
const GAP = 0.13;
/**
 * The aft cabin's benches, across from its middle and up from its floor (m), both sides the same, each line up from the aisle and out: a bench's base seen
 * from its end (a toe board, a ledge over it, set back over that, a lip), its seat's front edge and its top; its back's blocks, leaning from one place to
 * another, so many rows, so thick.
 */
const BENCH: readonly P2[] = [[0.5, 0], [0.5, 0.07], [0.48, 0.075], [0.48, 0.15], [0.55, 0.19], [0.55, 0.3], [0.47, 0.33], [0.47, 0.41]];
const SEAT: readonly P2[] = [[0.51, 0.41], [0.5, 0.43], [0.505, 0.455], [0.535, 0.48], [0.6, 0.49], [0.8, 0.492], [0.93, 0.485]];
const BACK = { from: [0.915, 0.49] as P2, to: [0.965, 0.95] as P2, rows: 3, deep: 0.055 };
/** Forward of the hinge (m): where the benches' bases begin; their seats. */
const FROM = { base: 0.45, seats: 0.56 };
/** The handles overhead: so far out from the middle, so long, hung so far down, so thick (half of it). */
const HANDLE = { at: 0.31, long: 0.24, down: 0.075, thick: 0.007 };
const CHROME: V3 = [0.56, 0.56, 0.57];
const LEATHER: V3 = [0.42, 0.4, 0.365];
const PALE: V3 = [0.5, 0.47, 0.41];

/**
 * What the inside is made in, apart from the hull: `fore` what can be seen through the windshield, the bulkhead and its door shut (the cockpit, the face's
 * inside, the whole floor, the bulkhead's fore face); `aft` the rest, the aft cabin (glShip.ts draws each only from where it can be seen).
 */
export type Rooms = { fore: Mesh; aft: Mesh };
/**
 * The cabin: the face's inside, its floor, the cockpit, the bulkhead, the aft cabin, its rear wall with the doorway in it. `half`: the hull's section, its
 * port half from the middle of its floor; `glass`: the windshield's outline on the face; `leaves`: what the bulkhead's two doors are made in, port and
 * starboard, shut.
 */
export function cabin(rooms: Rooms, s: Shape, half: readonly { p: P2; n: P2; s: number }[], glass: readonly P2[], leaves?: readonly [Mesh, Mesh]) {
  const { fore, aft } = rooms;
  const e = ends(s);
  const IN = COLOURS[MAT.cabin]!;
  // (The skin's inside: the section moved in, over the floor.)
  const arch = half.filter((c) => c.p[1] - c.n[1] * WALL_IN >= FLOOR).map((c): P2 => [c.p[0] - c.n[0] * WALL_IN, c.p[1] - c.n[1] * WALL_IN]);
  const pts: P2[] = [[arch[0]![0], FLOOR], ...arch, ...arch.slice(0, -1).reverse().map(([x, y]): P2 => [-x, y]), [-arch[0]![0], FLOOR]];
  const rear = rearSurface(s);
  const hinge = RAMP.hinge[1];
  const at = (d: number) => hinge + d;
  // Its rear wall, the doorway cut in it; the doorway's sides and head, from the rear's face in to it.
  const v = (y: number) => (y - rear.at(0, 0, -REAR_IN)[1]) / (rear.at(0, 1, 0)[1] - rear.at(0, 0, 0)[1]);
  const way = doorway(v(FLOOR));
  aft.laid(rear, [...pts.map(([x, y]): P2 => [x, v(y)]), way[0]!, ...way.slice(2).reverse(), way[1]!], -REAR_IN, mul(IN, 0.9), MAT.cabin, true);
  aft.wall(rear, way, -REAR_IN, -REAR_SUNK, mul(COLOURS[MAT.deck]!, 0.7), MAT.cabin, true, (i) => i !== 0);
  // The face's inside, the window cut out of it.
  const upFace = unit([0, s.tall - s.lip, -s.noseRun]);
  const surf: Surface = { at: (x, w, h) => [x + e.faceOut[0] * h, s.lip + upFace[1] * w + e.faceOut[1] * h, e.front + upFace[2] * w + e.faceOut[2] * h], out: () => e.faceOut, bends: [] };
  const inner = (deep: number) => pts.filter(([, y]) => y >= s.lip).map(([x, y]): P2 => [x, (y - s.lip + deep * e.faceOut[1]) / upFace[1]]);
  const high = keepSide(inner(FACE_IN), ([, w]) => w - LOW_IN.to);
  const low = keepSide(inner(LOW_IN.deep), ([, w]) => LOW_IN.to - w);
  const flare = RIM.map(([out, deep]) => ({ line: inset(glass, -out), deep }));
  fore.laid(surf, withHole(high, flare[flare.length - 1]!.line), -FACE_IN, mul(IN, 0.5), MAT.cabin, true);
  fore.laid(surf, low, -LOW_IN.deep, mul(IN, 0.9), MAT.cabin, true);
  const wide = Math.max(...low.map(([x]) => x));
  fore.flat([surf.at(-wide, LOW_IN.to, -LOW_IN.deep), surf.at(wide, LOW_IN.to, -LOW_IN.deep), surf.at(wide, LOW_IN.to, -FACE_IN), surf.at(-wide, LOW_IN.to, -FACE_IN)], upFace, mul(IN, 0.9), MAT.cabin);
  // (What is in it keeps behind both, a centimetre into them, so that nothing shows between.)
  const [behindFace, behindRear]: [Half, Half] = [
    { n: e.faceOut, d: dot(e.faceOut, surf.at(0, 0, 0)) - FACE_IN + 0.01 }, { n: rear.out(0, 0), d: dot(rear.out(0, 0), rear.at(0, 0, 0)) - REAR_IN + 0.01 },
  ];
  // The floor, out through the doorway to the hinge; mats full of holes on it, as on the ramp, all along the aft cabin to the bulkhead.
  const level: Surface = { at: (x, z, h) => [x, FLOOR + h, z], out: () => [0, 1, 0], bends: [] };
  const [za, xw, xf] = [e.rearAt(FLOOR) - REAR_IN / e.rearOut[2], way[1]![0], Math.abs(pts[0]![0])];
  const zf = Math.min(e.front + (-LOW_IN.deep - (FLOOR - s.lip) * e.faceOut[1]) / e.faceOut[2], e.chinAt(FLOOR) - WALL_IN);
  // (Cut back under the bench where a pod's piston goes down into its well: pods.ts `WELL`.)
  const port: P2[] = [[xw, hinge], [xw, za], [BAYS.out, za], [BAYS.out, WELL.aft], [WELL.back, WELL.aft], [WELL.back, WELL.fore], [BAYS.out, WELL.fore], [BAYS.out, BAYS.to], [xf, BAYS.to], [xf, zf]];
  fore.laid(level, [...port, ...[...port].reverse().map(([x, z]): P2 => [-x, z])], 0, COLOURS[MAT.floor]!, MAT.floor);
  // (From as far as the coarsest level of detail serves, a few pixels through its windshield: its skin's inside alone, dark, from the rear wall to the face.)
  if (detail() === 3) {
    const [n, d] = [behindFace.n, behindFace.d - 0.01];
    const end = ([x, y]: P2) => Math.min(zf, (d - n[0] * x - n[1] * y) / n[2]);
    for (let i = 0; i + 1 < pts.length; i++) {
      const [a, b] = [pts[i]!, pts[i + 1]!];
      const inward = unit([-(b[1] - a[1]), b[0] - a[0], 0]);
      fore.flat([[a[0], a[1], za], [b[0], b[1], za], [b[0], b[1], end(b)], [a[0], a[1], end(a)]], dot(inward, [-a[0], 1 - a[1], 0]) > 0 ? inward : mul(inward, -1), mul(IN, 0.3), MAT.cabin);
    }
    return;
  }
  // (They run on under the benches, but for the wells there.)
  const [mx, mz] = [2.5 * TILE, aftFace(BULKHEAD, 0) - 0.002];
  const mat: P2[] = [
    [-mx, za + 0.02], [mx, za + 0.02], [mx, WELL.aft], [WELL.back, WELL.aft], [WELL.back, WELL.fore], [mx, WELL.fore], [mx, mz],
    [-mx, mz], [-mx, WELL.fore], [-WELL.back, WELL.fore], [-WELL.back, WELL.aft], [-mx, WELL.aft],
  ];
  aft.laid(level, mat, 0.012, COLOURS[MAT.rubber]!, MAT.rubber, false, (x, z) => [x + 2.5 * TILE, z - za - 0.02]);
  aft.wall(level, mat, 0, 0.012, mul(COLOURS[MAT.rubber]!, 0.5), MAT.cabin);
  // The cockpit, up to the bulkhead; aft of that the cabin's bays, the last one cut short by it as it leans.
  const inside = sidesOf(FLOOR, BULKHEAD);
  const ahead = cockpit(fore, FLOOR, BULKHEAD, { fore: behindFace, aft: inside.fore });
  rim(new Inside(fore, [], ahead.tubes), surf, flare);
  const sides = ([1, -1] as const).map((side): Side => ({ side, floor: FLOOR, wider: () => 0 }));
  const open = { z: [WELL.aft, WELL.fore] as const, up: WELL.high };
  const bays = POSTS.map((post, i): Bay => ({ post: at(post), shell: SHELL, to: i ? at(POSTS[i - 1]!) : at(-1.3), ...(i % 2 === 0 && { strut: STRUT }), open }));
  const last: Bay = { post: at(POSTS[2]) + 0.8, shell: 0.2, to: at(POSTS[2]), wall: at(POSTS[2]) + 1.2, open };
  const mesh = new Inside(aft, [behindRear, inside.aft], sides.flatMap((q) => [...bays.flatMap((b) => tubesOf(q, b)), ...tubesOf(q, { ...last, post: BULKHEAD + 0.1 })]));
  for (const q of sides) for (const b of [...bays, last]) bay(mesh, q, b);
  ceiling(mesh, FLOOR, at(-1.4), BULKHEAD + 0.2, bays);
  // (A handle to hold on to either side between its trays, hung from the black over them, a small box behind it.)
  for (const { post } of bays) {
    const [z, top] = [post - SHELL - 0.195, up(TRAY.over)];
    for (const side of [1, -1]) {
      const [x, reach, low] = [side * HANDLE.at, HANDLE.long / 2, top - HANDLE.down];
      mesh.rod([x, low, z - reach], [x, low, z + reach], HANDLE.thick, CHROME, MAT.cabin);
      for (const end of [z - reach, z + reach]) mesh.box([x - HANDLE.thick, low - HANDLE.thick, end - HANDLE.thick], [x + HANDLE.thick, top, end + HANDLE.thick], CHROME, MAT.cabin);
      mesh.box([x - 0.03, top - 0.022, z - 0.06], [x + 0.03, top, z + 0.06], mul(IN, 0.55), MAT.cabin);
    }
  }
  for (const [x, y, z] of SPOTS.slice(2)) hung(mesh, [x, y, z], up(TRAY.over) - y);
  bulkhead({ fore: ahead, aft: mesh, lining: new Inside(fore, [], [...ahead.tubes, ...mesh.tubes]) }, FLOOR, BULKHEAD);
  // (Its doors, each face lit by the lamps of the room it faces.)
  if (leaves) ([1, -1] as const).forEach((side, k) => leaf({ fore: new Inside(leaves[k]!, [], ahead.tubes), aft: new Inside(leaves[k]!, [], mesh.tubes) }, side, FLOOR, BULKHEAD));
  // At the head of the doorway in the rear a face across it, a centimetre wider than that, down to the ceiling and the vault, which hang lower.
  const head = inset(way, -0.01).slice(2);
  const reach = head[0]![0];
  const k = VAULT.findIndex(([x]) => x < reach);
  const [p, q] = [VAULT[k - 1]!, VAULT[k]!];
  const under: P2[] = [[reach, p[1] + ((q[1] - p[1]) * (p[0] - reach)) / (p[0] - q[0])], ...VAULT.slice(k), [TRAY.half, TRAY.high]];
  const brow: P2[] = [...head, ...under.map(([x, h]): P2 => [-x, v(up(h))]), ...[...under].reverse().map(([x, h]): P2 => [x, v(up(h))])];
  // (Over the ends of what goes a centimetre into the rear wall, which show in the doorway.)
  aft.laid(rear, brow, -REAR_IN + 0.012, mul(IN, 0.55), MAT.cabin);
  aft.laid(rear, brow, -REAR_IN - 0.02, mul(IN, 0.35), MAT.cabin, true);
  aft.wall(rear, brow, -REAR_IN - 0.02, -REAR_IN + 0.012, mul(IN, 0.4), MAT.cabin);

  /** A flat shape across the cabin, facing fore or aft. */
  const cap = (shape: readonly P2[], z: number, way: 1 | -1, col: V3, mat: number) => {
    for (const t of triangles(shape)) mesh.flat(t.map((i): V3 => [shape[i]![0], shape[i]![1], z]), [0, 0, way], col, mat);
  };
  /** A line of one of its sides (up from the aisle and out) drawn out along the cabin, from one place to another, facing its left; smooth if asked. */
  const strip = (side: number, line: readonly P2[], z0: number, z1: number, col: V3, mat: number, smooth = false) => {
    const ways = line.slice(1).map((b, i) => unit([-side * (b[1] - line[i]![1]), b[0] - line[i]![0], 0]));
    const along = line.map((_, i) => unit(add(ways[Math.max(0, i - 1)]!, ways[Math.min(ways.length - 1, i)]!)));
    for (let i = 0; i + 1 < line.length; i++) {
      const [a, b] = [line[i]!, line[i + 1]!];
      const corner = ([x, h]: P2, z: number, n: V3): Corner => ({ p: [side * x, up(h), z], n });
      const [na, nb] = smooth ? [along[i]!, along[i + 1]!] : [ways[i]!, ways[i]!];
      mesh.poly([corner(a, z0, na), corner(b, z0, nb), corner(b, z1, nb), corner(a, z1, na)], col, mat, { facing: ways[i]! });
    }
  };
  for (const q of sides) {
    const { side } = q;
    const put = (line: readonly P2[]): P2[] => line.map(([x, h]): P2 => [side * x, up(h)]);
    // The bench, in two: its base and its ends, what its back's blocks are on (a board leaning as they do, its head level out to the wall); dark between.
    const base: P2[] = [...BENCH, [1.07, 0.41]];
    const rest: P2[] = [[BACK.from[0], 0.41], [BACK.to[0] + 0.002, BACK.to[1] + 0.006], [1.08, BACK.to[1] + 0.006]];
    const parted = at(POSTS[2]);
    for (const [z0, z1] of [[at(FROM.base), parted - GAP], [parted, BULKHEAD + 1]] as const) {
      strip(side, base, z0, z1, mul(IN, 0.95), MAT.cabin);
      strip(side, rest, z0, z1, mul(IN, 0.8), MAT.cabin);
      for (const [z, way] of [[z0, -1], [z1, 1]] as const) {
        // (Where a pod's piston goes down into its well behind the dark between its halves, their ends stop at that dark: pods.ts `WELL`.)
        const well = z > WELL.aft && z < WELL.fore ? [[1.07, WELL.high - FLOOR], [0.64, WELL.high - FLOOR], [0.64, 0]] as P2[] : [[1.07, 0]] as P2[];
        cap(put([...base, ...well]), z, way, mul(IN, 0.8), MAT.cabin);
        cap(put([...rest, [1.08, 0.41]]), z, way, mul(IN, 0.75), MAT.cabin);
      }
    }
    strip(side, [[0.64, 0], [0.64, 0.4], [1.08, 0.4]], parted - GAP, parted, mul(IN, 0.1), MAT.cabin);
    // (A bracket on its aft end, a dark shape like an hourglass cut in it.)
    const end: Surface = { at: (x, h, o) => [side * x, up(h), at(FROM.base) - o], out: () => [0, 0, -1], bends: [] };
    mesh.slab(end, [[0.56, 0.03], [0.94, 0.03], [0.94, 0.4], [0.49, 0.4], [0.49, 0.34], [0.56, 0.31]], 0.002, 0.03, mul(PALE, 0.95), MAT.cabin);
    mesh.laid(end, [[0.63, 0.07], [0.87, 0.07], [0.87, 0.13], [0.81, 0.18], [0.81, 0.26], [0.87, 0.31], [0.87, 0.35], [0.63, 0.35], [0.63, 0.31], [0.69, 0.26], [0.69, 0.18], [0.63, 0.13]], 0.032, mul(IN, 0.16), MAT.cabin);
    const pad = (line: readonly P2[], close: readonly P2[], z0: number, z1: number, col: V3) => {
      strip(side, line, z0, z1, col, MAT.seat, true);
      for (const [z, way] of [[z0, -1], [z1, 1]] as const) cap(put([...line, ...close]), z, way, mul(col, 0.7), MAT.seat);
    };
    // (From post to post, then on to the bulkhead: its last blocks end upright where that leans in over them, its seat runs into it.)
    POSTS.forEach((post, k) => {
      const next = bays[k + 1];
      // (From a strut, or past a post without one, to the next ones' edge, or short of the strut by the bulkhead.)
      const from = at(post) + (bays[k]!.strut ? 0.012 : -0.0115);
      const to = next ? next.post - (next.strut ? GAP : 0.0235) : aftFace(BULKHEAD, BACK.to[1]) - 0.012;
      const middle = (from + to) / 2;
      for (const [z0, z1, s0, s1] of [[from, middle - 0.006, k ? from : at(FROM.seats) - 0.04, middle - 0.006], [middle + 0.006, to, middle + 0.006, next ? to : BULKHEAD + 1]] as const) {
        pad(SEAT, [[0.93, 0.41]], s0, s1, LEATHER);
        for (let r = 0; r < BACK.rows; r++) {
          const place = (t: number): P2 => [BACK.from[0] + (BACK.to[0] - BACK.from[0]) * t, BACK.from[1] + (BACK.to[1] - BACK.from[1]) * t];
          const block = Array.from({ length: 11 }, (_, i): P2 => {
            const t = i / 10;
            const [x, h] = place((r + 0.015 + 0.97 * t) / BACK.rows);
            return [x - BACK.deep * Math.pow(Math.sin(Math.PI * t), 0.38), h];
          });
          pad(block, [], z0, z1, mul(LEATHER, 1.06));
        }
      }
      zigzag(mesh, q, at(post), at(post) + 0.668, !next);
    });
  }
}

/**
 * The small lamps hung overhead, each a beam straight down: the cockpit's two by the bulkhead, then two by the ramp, which throw two arches of light on it
 * while it is shut (on the set's films; their places and how wide their beams are from those arches' edges, read on the mat's own tiles).
 */
export const SPOTS: readonly V3[] = [
  ...[1, -1].map((side): V3 => [side * HUNG.x, up(HUNG.high), BULKHEAD + HUNG.d]), ...[1, -1].map((side): V3 => [side * 0.36, up(1.95), RAMP.hinge[1] - 0.7]),
];

/** The windshield's rim from inside: from line to line round it, smooth where those are; from its edge back to the face's inside. */
function rim(mesh: Inside, surf: Surface, flare: readonly { line: readonly P2[]; deep: number }[]) {
  const n = flare[0]!.line.length;
  const on = (i: number, k: number) => surf.at(...flare[k]!.line[i % n]!, -flare[k]!.deep);
  const ways = flare.slice(1).map((_, k) => Array.from({ length: n }, (_e, i) => {
    const [a, b, c] = [on(i, k), on(i + 1, k), on(i, k + 1)];
    const way = unit(cross(sub(b, a), sub(c, a)));
    // (Into the cabin.)
    return dot(way, surf.out(0, 0)) > 0 ? mul(way, -1) : way;
  }));
  // (A corner's normal: its own edge's, and the next one's unless the line turns there.)
  const corner = (e: number, i: number, k: number): Corner => {
    const of = (edge: number) => unit([ways[k - 1], ways[k]].flatMap((w) => (w ? [w[edge % n]!] : [])).reduce(add));
    const [own, beside] = [of(e), of(i === e ? e + n - 1 : e + 1)];
    return { p: on(i, k), n: dot(own, beside) > 0.86 ? unit(add(own, beside)) : own };
  };
  const [last, IN] = [flare[flare.length - 1]!, COLOURS[MAT.cabin]!];
  for (let e = 0; e < n; e++) for (let k = 0; k + 1 < flare.length; k++) mesh.poly([corner(e, e, k), corner(e, e + 1, k), corner(e, e + 1, k + 1), corner(e, e, k + 1)], mul(IN, k + 2 < flare.length ? 1.1 : 1.6), MAT.cabin, { facing: ways[k]![e]! });
  mesh.wall(surf, last.line, -last.deep, -FACE_IN, mul(IN, 0.4), MAT.cabin);
}

/** Where its cabin's lamps are overhead, fore and aft, for glShip.ts's light in it. */
export const LAMPS: readonly V3[] = [[0, FLOOR + 1.9, BULKHEAD + LONG * 0.3], [0, FLOOR + 1.9, RAMP.hinge[1] + POSTS[1]]];
