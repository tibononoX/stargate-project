// Our own gate's outer side and its back, for the model viewer (ModelViewer.tsx): the game never shows them, so they stay out of it. Measured on the owner's
// photographs of a full-size replica (2026-12-08; docs/GATE_PLAN.md). Along the edge each chevron is two, one behind the other: the front one's red
// glass, the back one's dark slab, each between its own rails; a pair of shoulder blocks beside them, the collar's maze between the two. The back has no symbols:
// a slanted panel of bars that bends twice on its way down to the rim, the maze right round the V's foot; no lamp, no scales; of the front's own stone, patina and all (the owner's
// request). A ninth of each. Pure.
import { seededRandom } from '@stargate/shared/random';
import { BAND, CHEVRONS, COLLAR, CORNER_CUT, CUT, DEG, RISE, SHOULDER, WEDGE, frameAt, polar, through } from '../../lib/gate3d/layout.ts';
import { Build, PART, arm, foot, frame, plates, raise, rim, shoulder, wedge, type Mesh } from '../../lib/gate3d/mesh.ts';
import { grown } from '../../lib/gate3d/signs.ts';
import { STONE, behind } from '../../lib/gate3d/texture.ts';
import { BACK_PLATES, COLLAR_PLATES, CROOK_PLATES } from './backCarving.ts';

type V2 = readonly [number, number];
type V3 = readonly [number, number, number];
type Side = 1 | -1;
const HALF = 180 / CHEVRONS;
const SIDES = [-1, 1] as const;
const mix = (a: number, b: number, k: number) => a + (b - a) * k;

/** The gate's edge under everything on it; how far from the middle of its depth a shoulder block, a rail of the wedge's begin. */
const EDGE = { core: BAND.outer + 0.004, deep: RISE.edge - 0.011, block: 0.023, rail: COLLAR.wide } as const;
/** The half of it towards the back is the back's stone. */
const own = (stone: number, way: number) => (way > 0 ? stone : behind(stone));
/**
 * Its straight cuts, as the symbol ring's (the owner's request): each right across from the front's edge to the back's, under the maze, all of it over shoulder blocks or all of it over plain
 * stone (a block is higher: it would jump); they begin and end where cuts of the two faces do (carving.ts). Degrees from a chevron, at the front's edge, at the back's.
 */
export const EDGE_CUTS = [[4.07, 11.26], [9.97, 6.16], [16.17, 23.83], [23.69, 16.31], [28.74, 35.93], [33.84, 30.03]] as const;
/** How far out the plain edge is, so far from the middle of the gate's depth: rounded at its sides. */
const edgeAt = through([EDGE.deep, EDGE.core], [RISE.edge - 0.003, BAND.outer + 0.002]);

/** How far out a shoulder block's top is, so far round from its chevron (degrees), and how far from the middle of the gate's depth its outer edge; null: there is none there. */
function blockAt(a: number): { r: number; z: number } | null {
  const ridge: V3[] = [SHOULDER.corner, SHOULDER.top, SHOULDER.back[1], SHOULDER.back[0], SHOULDER.tip];
  const t = Math.tan(a * DEG);
  for (let i = 1; i < ridge.length; i++) {
    const [p, q] = [ridge[i - 1]!, ridge[i]!];
    const k = (t * p[1] - p[0]) / (q[0] - p[0] - t * (q[1] - p[1]));
    if (k >= 0 && k <= 1) return { r: Math.hypot(mix(p[0], q[0], k), mix(p[1], q[1], k)), z: mix(p[2], q[2], k) };
  }
  return null;
}

/** What shows of one of them, piece by piece: on the plain stone, on a shoulder block. */
export function edgeCut(from: number, to: number): V3[][] {
  const pieces: V3[][] = [];
  const many = 1600;
  let [on, last]: [string, V3 | null] = ['', null];
  for (let i = 0; i <= many; i++) {
    const [a, z] = [mix(from, to, i / many), mix(1, -1, i / many) * (RISE.edge - 0.003)];
    const deep = Math.abs(z);
    const block = blockAt(Math.abs(a - 2 * HALF * Math.round(a / (2 * HALF))));
    const there = block ? (deep < block.z && deep > EDGE.block ? 'block' : '') : deep > COLLAR.wide ? 'edge' : '';
    const at: V3 = [...polar((block?.r ?? Math.min(EDGE.core, edgeAt(deep))) + 0.0004, a * DEG), z];
    if (there !== on) {
      if (on && last) pieces.at(-1)!.push(last);
      if (there) pieces.push([at]);
    } else if (there && i % 40 === 0) pieces.at(-1)!.push(at);
    [on, last] = [there, at];
  }
  return pieces;
}

/** Its outer side. */
export function sideMesh(): Mesh {
  const b = new Build();
  // The edge itself, under the rest. (Cut where the frame's own edge is, or a crack shows between the two.)
  const steps = (from: number, to: number, many: number) => Array.from({ length: many }, (_, i) => mix(from, to, i / many));
  const ends = [...steps(-HALF, -CORNER_CUT.to, 6), ...steps(-CORNER_CUT.to, CORNER_CUT.to, 10), ...steps(CORNER_CUT.to, HALF, 6), HALF].map((a) => polar(1, a * DEG));
  ends.slice(1).forEach((q, i) => {
    const p = ends[i]!;
    const at = ([x, y]: V2, z: number): V3 => [x * EDGE.core, y * EDGE.core, z];
    const round = [[...p, 0], [...q, 0], [...q, 0], [...p, 0]] as const;
    for (const way of SIDES) b.plate([at(p, 0), at(q, 0), at(q, way * EDGE.deep), at(p, way * EDGE.deep)], round, own(STONE.edge, way), PART.stone);
  });
  for (const [from, to] of EDGE_CUTS) for (const piece of edgeCut(from, to)) b.line(piece, 0, -0.00036, 0.66, 0.3);
  for (const side of SIDES) {
    for (const way of SIDES) {
      block(b, side, way);
      rail(b, side, way);
    }
    collar(b, side);
  }
  // The two chevrons' tops: the front one's glass, lit with its lamps; the back one's slab, a little higher, its end showing over the seam.
  const [[gx, gy, gz], [fx, fy]] = [WEDGE.lamp[0], WEDGE.lamp[1]];
  const high = gy + 0.0013;
  b.face([[-gx, gy, 0], [gx, gy, 0], [gx, gy, gz], [-gx, gy, gz]], STONE.glass, PART.lamp, 0, [0, 1, 0]);
  b.face([[-gx, high, 0], [gx, high, 0], [gx, gy, -gz], [-gx, gy, -gz]], own(STONE.slab, -1), PART.stone, 0, [0, 1, 0]);
  b.face([[-gx, gy, 0.0001], [gx, gy, 0.0001], [gx, high, 0.0001], [-gx, high, 0.0001]], own(STONE.dark, -1));
  // (Their sides, between the rails.)
  for (const side of SIDES)
    for (const way of SIDES) {
      const at = (x: number, y: number, z: number): V3 => [x * side, y, z * way];
      // (The slab's, as high as it is.)
      const up = (z: number) => (way > 0 ? gy : mix(high, gy, z / gz));
      b.face([at(gx, up(0), 0), at(gx, up(EDGE.rail + 0.002), EDGE.rail + 0.002), at(fx, fy, EDGE.rail + 0.002), at(fx, fy, 0)], way > 0 ? STONE.glass : own(STONE.slab, -1), PART.stone, 0, [side, 0, 0]);
    }
  return b.done();
}

/** A shoulder block's top, its end sloping down to the chevron, its wall towards the collar, its tip cut back under it. `way`: the gate's front, 1, or its back. */
function block(b: Build, side: Side, way: Side) {
  const outer = ([x, y, z]: V3): V3 => [x * side, y, z * way];
  const inner = ([x, y]: V3): V3 => [x * side, y, EDGE.block * way];
  const low = ([x, y]: V3): V3 => [(x * side * EDGE.core) / Math.hypot(x, y), (y * EDGE.core) / Math.hypot(x, y), EDGE.block * way];
  const { tip, back, top, corner, end, under } = SHOULDER;
  const ridge: V3[] = [corner, top, back[1], back[0], tip];
  // (Its end is not just over the shoulder's own, which the front draws.)
  const nearer = ([x, y, z]: V3): V3 => [x - side * 0.0003, y + 0.0002, z];
  ridge.slice(1).forEach((q, i) => {
    const p = ridge[i]!;
    b.face([i ? outer(p) : nearer(outer(p)), outer(q), inner(q), i ? inner(p) : nearer(inner(p))], own(STONE.edge, way), PART.stone, 0, [0, 1, 0]);
    b.face([inner(p), inner(q), q === tip ? inner(under) : low(q), low(p)], own(STONE.dark, way), PART.stone, 0, [0, 0, -way]);
  });
  b.face([outer(corner), outer(end), inner(end), inner(corner)].map(nearer), own(STONE.wall, way), PART.stone, 0, [-side, 0.5, 0]);
  b.face([inner(corner), inner(end), low(end), low(corner)], own(STONE.dark, way), PART.stone, 0, [0, 0, -way]);
  b.face([outer(tip), inner(tip), inner(under), outer(under)], own(STONE.dark, way), PART.stone, 0, [side, 0, 0]);
}

/** A rail of the wedge's, over the gate's edge, as far as the gap between the two chevrons. */
function rail(b: Build, side: Side, way: Side) {
  const [[ox, oy, oz], [fx, fy]] = [WEDGE.outer[0], WEDGE.outer[1]];
  const [[gx, gy, gz], [hx, hy]] = [WEDGE.lamp[0], WEDGE.lamp[1]];
  const at = (x: number, y: number, z: number): V3 => [x * side, y, z * way];
  b.face([at(ox, oy, oz), at(gx, gy, gz), at(gx, gy, EDGE.rail), at(ox, oy, EDGE.rail)], own(STONE.steel, way), PART.stone, 0, [0, 1, 0]);
  b.face([at(ox, oy, oz), at(ox, oy, EDGE.rail), at(fx, fy, EDGE.rail), at(fx, fy, oz)], own(STONE.dark, way), PART.stone, 0, [side, 0, 0]);
  b.face([at(ox, oy, EDGE.rail), at(gx, gy, EDGE.rail), at(hx, hy, EDGE.rail), at(fx, fy, EDGE.rail)], own(STONE.wall, way), PART.stone, 0, [0, 0, -way]);
}

/** Plates such as the replica's collar has, the big ones first, and how many tries each kind has to find room; of a unit of `KIND`. */
const KINDS: readonly (readonly [number, readonly V2[]])[] = [
  [200, [[0, 0], [5, 0], [6.4, 1.4], [6.4, 4.2], [4.6, 4.2], [4.6, 2.2], [0, 2.2]]], [200, [[0, 0], [6, 0], [6, 3.6], [4.8, 3.6], [4.8, 1.2], [1.2, 1.2], [1.2, 3.6], [0, 3.6]]], [300, [[0, 0], [4, 0], [4, 2.4], [7, 2.4], [7, 3.6], [2.8, 3.6], [2.8, 1.2], [0, 1.2]]],
  [300, [[0, 0], [7, 0], [7, 1.2], [1.2, 1.2], [1.2, 5], [0, 5]]], [300, [[0, 0], [3.4, 0], [3.4, 3], [2.2, 4.2], [0, 4.2]]], [500, [[0, 0], [6.5, 0], [7.7, 1.2], [0, 1.2]]], [500, [[0, 0], [3, 0], [3, 3], [1.8, 3], [1.8, 1.2], [0, 1.2]]],
  [600, [[0, 0], [2.2, 0], [2.2, 2.2], [0, 2.2]]], [800, [[0, 0], [4, 0], [3, 1], [0, 1]]], [900, [[0, 0], [2, 0], [2, 1], [0, 1]]],
];
const KIND = 0.0024;

/** The maze right round the gate's edge, between the rails and the blocks: its plain end by the chevron, the replica's own plates, then others of the same kinds, turned by eighths, wherever there is room. */
function collar(b: Build, side: Side) {
  const on = ([u, z]: V2, up: number): V3 => [...polar(COLLAR.floor + up, (side * u) / COLLAR.floor), z];
  const [cell, reach, wide] = [0.0008, HALF * DEG * COLLAR.floor, COLLAR.wide - 0.0006];
  // Its plain end, as high as its highest plates; then its floor; the walls of both, down to the gate's edge.
  const down = EDGE.core - COLLAR.floor;
  const many = 12;
  const ends = [COLLAR.from, COLLAR.plates - 0.001, ...Array.from({ length: many }, (_, i) => mix(COLLAR.plates - 0.001, reach, (i + 1) / many))];
  ends.slice(1).forEach((u, i) => {
    const [was, up, stone] = [ends[i]!, i ? 0 : 2 * COLLAR.tall, i ? STONE.collarFloor : STONE.collarPlate];
    const out: V3 = [...polar(1, (side * (was + u)) / 2 / COLLAR.floor), 0];
    b.face([on([was, -COLLAR.wide], up), on([u, -COLLAR.wide], up), on([u, COLLAR.wide], up), on([was, COLLAR.wide], up)], stone, PART.stone, 0, out);
    for (const way of SIDES) b.face([on([was, way * COLLAR.wide], up), on([u, way * COLLAR.wide], up), on([u, way * COLLAR.wide], down), on([was, way * COLLAR.wide], down)], STONE.collarFloor, PART.stone, 0, [0, 0, way]);
  });
  for (const [u, low, way] of [[ends[0]!, down, -side], [ends[1]!, 0, side]] as const) b.face([on([u, -COLLAR.wide], low), on([u, COLLAR.wide], low), on([u, COLLAR.wide], 2 * COLLAR.tall), on([u, -COLLAR.wide], 2 * COLLAR.tall)], STONE.collarFloor, PART.stone, 0, [way, 0, 0]);
  const edge = (at: readonly V2[]) => ({ hole: false, at: at.map(([x, y]): [number, number] => [x, y]) });
  const lay = (level: number, at: readonly V2[]) => {
    const u = at.reduce((sum, v) => sum + v[0] / at.length, 0);
    raise(b, [edge(at)], on, { low: (level - 1) * COLLAR.tall, high: level * COLLAR.tall, fine: 0.0005, bevel: 0.0001, edge: 0 }, STONE.collarPlate, [...polar(1, (side * u) / COLLAR.floor), 0]);
  };
  // What is taken already, in little squares.
  const taken = new Set<number>();
  const square = (x: number, y: number) => Math.floor(x / cell) * 1000 + Math.floor(y / cell) + 500;
  const squares = (plate: readonly V2[]) => {
    const at = grown(edge(plate), 0.0006).at;
    const [us, zs] = [at.map((v) => v[0]), at.map((v) => v[1])];
    const all: number[] = [];
    for (let i = Math.floor(Math.min(...us) / cell); i <= Math.max(...us) / cell; i++)
      for (let j = Math.floor(Math.min(...zs) / cell); j <= Math.max(...zs) / cell; j++) {
        const [x, y] = [(i + 0.5) * cell, (j + 0.5) * cell];
        let within = false;
        at.forEach(([ax, ay], n) => {
          const [bx, by] = at[(n + 1) % at.length]!;
          if (ay > y !== by > y && x < ax + ((bx - ax) * (y - ay)) / (by - ay)) within = !within;
        });
        if (within) all.push(square(x, y));
      }
    return all;
  };
  // (On the other side of the chevron, turned half round.)
  for (const [level = 1, ...xy] of COLLAR_PLATES) {
    // (Made to fit.)
    const at = Array.from({ length: xy.length / 2 }, (_, i): V2 => [COLLAR.plates + (0.68 * (xy[2 * i]! - 633)) / 10000, (-side * 0.68 * xy[2 * i + 1]!) / 10000]);
    lay(level, at);
    if (level === 1) squares(at).forEach((n) => taken.add(n));
  }
  const random = seededRandom(17, side > 0 ? 8 : 9);
  KINDS.forEach(([tries, shape], kind) => {
    for (let n = 0; n < tries; n++) {
      const [turn, flip] = [Math.floor(random() * 8) * 45 * DEG, random() < 0.5 ? -KIND : KIND];
      const u = mix(COLLAR.plates, reach, random());
      const z = wide * (2 * random() - 1);
      const put = ([x, y]: V2): V2 => {
        const [dx, dy] = [(x - 2.5) * flip, (y - 1.5) * KIND];
        return [u + dx * Math.cos(turn) - dy * Math.sin(turn), z + dx * Math.sin(turn) + dy * Math.cos(turn)];
      };
      const at = shape.map(put);
      if (at.some(([x, y]) => x < COLLAR.plates || x > reach - 0.0006 || Math.abs(y) > wide || taken.has(square(x, y)))) continue;
      const under = squares(at);
      if (under.some((c) => taken.has(c))) continue;
      under.forEach((c) => taken.add(c));
      lay(1, at);
      // (A bar on some of the broad ones.)
      if (kind === 0) lay(2, ([[0.7, 0.6], [4.6, 0.6], [4.6, 1.5], [0.7, 1.5]] as const).map(put));
      if (kind === 4) lay(2, ([[0.7, 0.7], [2.6, 0.7], [2.6, 2.4], [1.7, 2.4], [1.7, 1.6], [0.7, 1.6]] as const).map(put));
    }
  });
}

/** How high the back's panel is, so far out: level at its head, then down, then steeper to the rim, which stands over it; its two bends. The rim there; the maze's floor, so high up (y). */
const panelAt = through([0.8192, 0.0215], [0.84, 0.0313], [0.904, 0.048], [0.9209, 0.0476]);
const BENDS = [0.84, 0.904];
const backRimAt = through([BAND.opening, RISE.inside], [BAND.tiles[0], 0.0276]);
const backMazeAt = through([0.848, 0.0262], [0.908, 0.0405], [0.985, 0.0597]);
/** The panel: its foot and head; its end beside the maze, from where the maze ends under the V; how deep its grooves are; the channel over its head, how high its floor is. */
const PANEL = { foot: 0.8192, head: 0.9209, end: [[0.0319, 0.8486], [0.0769, 0.92]], groove: 0.0028, channel: 0.0425 } as const;

/** Where, round the gate (degrees), something is, so far out: always there, or along a straight line, from its inner end. */
type Way = (r: number) => number;
const still = (a: number): Way => () => a;
const along =
  ([x0, y0]: V2, [x1, y1]: V2): Way =>
  (r) => {
    const [dx, dy] = [x1 - x0, y1 - y0];
    const [d, m] = [dx * dx + dy * dy, x0 * dx + y0 * dy];
    const k = (Math.sqrt(Math.max(0, m * m - d * (x0 * x0 + y0 * y0 - r * r))) - m) / d;
    return Math.atan2(x0 + k * dx, y0 + k * dy) / DEG;
  };
const spoke = (r0: number, a0: number, r1: number, a1: number): Way => along(polar(r0, a0 * DEG), polar(r1, a1 * DEG));

/** What stands of a piece of the panel over it (`up`), how far down its walls go, its stone; which of its walls show: towards the chevron, away from it, at its foot, at its head. */
type Slab = { up?: number; deep?: number; stone?: number; walls?: readonly [boolean, boolean, boolean, boolean] };
/** A piece of the panel between two ways and two circles, bent where the panel is. */
function slab(b: Build, side: Side, from: Way, to: Way, r0: number, r1: number, { up = 0, deep = PANEL.groove, stone = STONE.panel, walls = [true, true, true, true] }: Slab = {}) {
  const rs = [r0, ...BENDS.filter((r) => r > r0 + 1e-4 && r < r1 - 1e-4), r1];
  // (Round the gate, in short lengths: `k`, 0 to 1, from one way to the other.)
  const many = Math.max(1, Math.ceil(Math.max(...rs.map((r) => to(r) - from(r))) / 1.6));
  const on = (r: number, k: number, more: number): V3 => [...polar(r, side * mix(from(r), to(r), k) * DEG), panelAt(r) + more];
  const at = (r: number, way: Way, more: number) => on(r, way === from ? 0 : 1, more);
  rs.slice(1).forEach((r, i) => {
    const s = rs[i]!;
    for (let n = 0; n < many; n++) b.face([on(s, n / many, up), on(s, (n + 1) / many, up), on(r, (n + 1) / many, up), on(r, n / many, up)], stone, PART.frame, side);
    if (walls[0]) b.face([at(s, from, up), at(r, from, up), at(r, from, -deep), at(s, from, -deep)], STONE.dark, PART.stone, 0, [-side, 0, 0]);
    if (walls[1]) b.face([at(s, to, up), at(r, to, up), at(r, to, -deep), at(s, to, -deep)], STONE.dark, PART.stone, 0, [side, 0, 0]);
  });
  for (const [r, way, shows] of [[r0, -1, walls[2]], [r1, 1, walls[3]]] as const) for (let n = 0; shows && n < many; n++) b.face([on(r, n / many, up), on(r, (n + 1) / many, up), on(r, (n + 1) / many, -deep), on(r, n / many, -deep)], STONE.dark, PART.stone, 0, [0, way, 0]);
}

/** A thin cut in the panel, between two places (degrees, how far out), so high over it. */
function cut(b: Build, side: Side, a0: number, r0: number, a1: number, r1: number, up = 0, half = 0.0004, light = 0.55) {
  const [p, q] = [polar(r0, side * a0 * DEG), polar(r1, side * a1 * DEG)];
  const points = Array.from({ length: 9 }, (_, i): V3 => {
    const [x, y] = [mix(p[0], q[0], i / 8), mix(p[1], q[1], i / 8)];
    return [x, y, panelAt(Math.hypot(x, y)) + up + 0.0003];
  });
  b.groove(points, 0, -half, light, 0.2, 1.16);
}

/** Half of what the back has where the front has its symbols. */
function panel(b: Build, side: Side) {
  const { foot: r0, head: r1, end } = PANEL;
  const maze = along(end[0], end[1]);
  // What shows between its bars; the channel over its head, under the frame.
  slab(b, side, maze, still(HALF), 0.8487, r1, { up: -PANEL.groove, stone: STONE.groove, walls: [false, false, false, false] });
  slab(b, side, still(0), still(HALF), r0, 0.8487, { up: -PANEL.groove, stone: STONE.groove, walls: [false, false, false, false] });
  const ahead = BAND.scales[1] + 0.0006;
  for (let i = 0; i < 6; i++) {
    const [a, c] = [mix(maze(r1), HALF, i / 6), mix(maze(r1), HALF, (i + 1) / 6)];
    const at = (r: number, angle: number, z: number): V3 => [...polar(r, side * angle * DEG), z];
    b.face([at(r1 - 0.0005, a, PANEL.channel), at(r1 - 0.0005, c, PANEL.channel), at(ahead, c, PANEL.channel), at(ahead, a, PANEL.channel)], STONE.dark);
    b.face([at(ahead, a, PANEL.channel), at(ahead, c, PANEL.channel), at(ahead, c, frameAt(ahead)), at(ahead, a, frameAt(ahead))], STONE.wall, PART.stone, 0, [0, -1, 0]);
  }
  // The triangle beside the maze, sunk in its frame; under it and the maze, down to the rim, a ledge with its row of tabs.
  const out = 5.44;
  const slope = spoke(0.844, 2.6, 0.9141, 4.98);
  slab(b, side, maze, slope, 0.8487, 0.9141, { walls: [false, true, false, false] });
  slab(b, side, still(5), still(out), 0.844, 0.9141, { walls: [true, true, false, false] });
  slab(b, side, maze, still(out), 0.9141, r1, { walls: [false, true, true, true] });
  slab(b, side, slope, still(5), 0.844, 0.9141, { up: -0.002, stone: STONE.wall, walls: [false, false, false, false] });
  // (It and the other sunken plate: a dark line right round; two cuts across, from side to side.)
  const round = (one: Way, other: Way, s0: number, s1: number) => {
    const rs = [s0, ...BENDS.filter((r) => r > s0 && r < s1), s1];
    const at = (r: number, k: number): V3 => [...polar(r, side * mix(one(r), other(r), k) * DEG), panelAt(r) + 0.0003];
    b.line([...rs.map((r) => at(r, 0)), at(s1, 0.5), ...[...rs].reverse().map((r) => at(r, 1)), at(s0, 0.5), at(s0, 0)], 0, 0.0005, 0.42, 0.1);
  };
  const across = (one: Way, r: number, other: Way, s: number, up = -0.002, half = 0.0003, light = 0.62) => cut(b, side, one(r), r, other(s), s, up, half, light);
  round(slope, still(5), 0.844, 0.9141);
  across(slope, 0.853, still(5), 0.887);
  across(slope, 0.88, still(5), 0.854);
  slab(b, side, still(0), still(out), r0, 0.844, { walls: [false, true, false, true] });
  b.face([[0, 0.8488, panelAt(0.8488)], [side * end[0][0], end[0][1], panelAt(0.8492)], [...polar(0.844, side * 2.6 * DEG), panelAt(0.844)], [0, 0.844, panelAt(0.844)]], STONE.panel, PART.frame, side);
  b.face([[side * end[0][0], end[0][1], panelAt(0.8492)], [...polar(0.8487, side * slope(0.8487) * DEG), panelAt(0.8487)], [...polar(0.844, side * 2.6 * DEG), panelAt(0.844)]], STONE.panel, PART.frame, side);
  for (const a of [0.9, 2.1, 3.35, 4.58]) slab(b, side, still(a - 0.29), still(a + 0.29), r0, 0.838, { up: 0.0013, deep: 0, stone: STONE.edge, walls: [true, true, false, true] });
  // Five bars, each with a plate at its head, a line down from it to another at its foot; before each, two thin ridges.
  for (const a of [6.51, 8.06, 9.65, 11.28, 12.91]) {
    slab(b, side, still(a - 0.47), still(a + 0.56), r0, r1 - 0.0012, { walls: [true, true, false, true] });
    slab(b, side, still(a - 0.3), still(a + 0.3), 0.904, r1, { up: 0.0016, deep: 0.002, stone: STONE.edge });
    slab(b, side, still(a - 0.1), still(a + 0.5), r0, 0.8375, { up: 0.0013, deep: 0, stone: STONE.edge, walls: [true, true, false, true] });
    cut(b, side, a, 0.9042, a + 0.2, 0.8373, 0, 0.0005, 0.4);
    for (const [u, v] of [[-0.97, -0.84], [-0.77, -0.65]] as const) slab(b, side, still(a + u), still(a + v), r0, r1 - 0.005, { stone: STONE.edge, walls: [true, true, false, true] });
  }
  for (const [u, v] of [[13.56, 13.7], [13.79, 13.93]] as const) slab(b, side, still(u), still(v), r0, r1 - 0.005, { stone: STONE.edge, walls: [true, true, false, true] });
  // Halfway to the next chevron: a framed plate, two slanted rails, and between its rails and theirs a broad one, its round head under a hood.
  const lane = (k: number): Way => spoke(r0, mix(16.2, 17.1, k), r1, mix(18, 19, k));
  const [near, far] = [spoke(0.8505, 14.75, 0.9148, 14.45), spoke(0.8505, 15.95, 0.9148, 17.55)];
  slab(b, side, still(14.07), near, 0.8505, 0.9148, { walls: [true, true, false, false] });
  slab(b, side, far, lane(0), 0.8505, 0.9148, { walls: [true, true, false, false] });
  slab(b, side, still(14.07), lane(0), 0.9148, r1);
  slab(b, side, still(14.07), lane(0), r0, 0.8505, { walls: [true, true, false, true] });
  slab(b, side, near, far, 0.8505, 0.9148, { up: -0.002, stone: STONE.wall, walls: [false, false, false, false] });
  round(near, far, 0.8505, 0.9148);
  across(near, 0.856, far, 0.906);
  across(near, 0.899, far, 0.865);
  for (const [u, v] of [[0.1, 0.46], [0.56, 0.92]] as const) slab(b, side, lane(u), lane(v), r0, r1 - 0.001, { stone: STONE.edge, walls: [true, true, false, true] });
  slab(b, side, lane(1.04), still(HALF), r0, 0.897, { walls: [true, false, false, true] });
  slab(b, side, spoke(0.897, 19.28, 0.9015, 19.4), still(HALF), 0.897, 0.9015, { walls: [true, false, false, true] });
  slab(b, side, spoke(0.9015, 19.4, 0.905, 19.72), still(HALF), 0.9015, 0.905, { walls: [true, false, false, true] });
  slab(b, side, still(19.12), still(HALF), 0.9125, r1, { up: 0.0035, stone: STONE.edge, walls: [true, false, true, true] });
  // (Its cuts go right across it, over the next ninth's half of it.)
  const beyond: Way = (r) => 2 * HALF - lane(1.04)(r);
  if (side > 0) {
    across(lane(1.04), 0.834, beyond, 0.868, 0, 0.0004, 0.55);
    across(lane(1.04), 0.886, beyond, 0.852, 0, 0.0004, 0.55);
  }
  // The wall round the rim, which stands over the panel's foot.
  for (let i = 0; i < 8; i++) {
    const [p, q] = [polar(1, (side * HALF * i * DEG) / 8), polar(1, (side * HALF * (i + 1) * DEG) / 8)];
    const at = ([x, y]: V2, z: number): V3 => [x * BAND.tiles[0], y * BAND.tiles[0], z];
    const [low, high] = [panelAt(r0) - PANEL.groove, backRimAt(BAND.tiles[0])];
    b.plate([at(p, low), at(q, low), at(q, high), at(p, high)], [[...p, 0], [...q, 0], [...q, 0], [...p, 0]], STONE.wall, PART.stone);
  }
  // The maze's floor, its walls: the frame's end over it, the channel's, the panel's; under the V's foot, the ledge's.
  const cutAt = (y: number) => mix(CUT[1][0], CUT[0][0], (y - CUT[1][1]) / (CUT[0][1] - CUT[1][1]));
  const wide = (y: number) => (y > 0.921 ? cutAt(y) : mix(end[0][0], end[1][0], (y - end[0][1]) / (end[1][1] - end[0][1])));
  const high = (x: number, y: number) => (y > 0.9222 ? frameAt(Math.hypot(x, y)) : y > 0.918 ? PANEL.channel : panelAt(Math.hypot(x, y)));
  const ys = [0.8487, 0.87, 0.9005, 0.908, 0.9179, 0.9181, 0.9209, 0.9211, 0.9221, 0.9223, 0.95, 0.9851, 0.9985];
  ys.slice(1).forEach((y, i) => {
    const under = ys[i]!;
    const at = (v: number, z?: number): V3 => [side * wide(v), v, z ?? backMazeAt(v)];
    b.face([[0, under, backMazeAt(under)], at(under), at(y), [0, y, backMazeAt(y)]], STONE.floor);
    if (y < 0.986) b.face([at(under), at(y), at(y, high(wide(y), y)), at(under, high(wide(under), under))], STONE.dark, PART.stone, 0, [-side, 0, 0]);
  });
  b.face([[0, 0.8488, backMazeAt(0.8488)], [side * end[0][0], end[0][1], backMazeAt(0.8488)], [side * end[0][0], end[0][1], panelAt(0.8492)], [0, 0.8488, panelAt(0.8488)]], STONE.dark, PART.stone, 0, [0, 1, 0]);
  plates(b, BACK_PLATES, backMazeAt, side < 0 ? 1 : -1);
  b.line([...[r0, 0.84, 0.8487].map((r): V3 => [0, r, panelAt(r) + 0.0003]), ...[0.8489, 0.908, 0.93].map((r): V3 => [0, r, backMazeAt(r) + 0.0003])], 0, 0.0006, 0.35);
}

/** Its back, as one sees it from behind (glGate3d.ts turns it to its place). */
export function backMesh(): Mesh {
  const b = new Build();
  for (const side of SIDES) {
    frame(b, side);
    shoulder(b, side);
    arm(b, side, false);
    wedge(b, side, false, backMazeAt);
    panel(b, side);
  }
  plates(b, CROOK_PLATES, backMazeAt);
  foot(b);
  rim(b, backRimAt, true);
  return b.done();
}
