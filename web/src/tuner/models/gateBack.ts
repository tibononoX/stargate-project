// Our own gate's outer side and its back, for the model viewer (ModelViewer.tsx): the game never shows them, so they stay out of it. Measured on the owner's
// photographs of a full-size replica (2026-12-08; docs/GATE_PLAN.md). Along the edge each chevron is two, one behind the other: the front one's red
// glass, the back one's dark slab, each between its own rails; a pair of shoulder blocks beside them, the collar's maze between the two. The back has no symbols:
// a slanted panel of bars that bends twice on its way down to the rim, the maze right round the V's foot; no lamp, no scales. A ninth of each. Pure.
import { seededRandom } from '@stargate/shared/random';
import { BAND, CHEVRONS, COLLAR, CUT, DEG, RISE, SHOULDER, WEDGE, frameAt, polar, through } from '../../lib/gate3d/layout.ts';
import { Build, PART, STONE, arm, foot, frame, plates, raise, rim, shoulder, wedge, type Mesh } from '../../lib/gate3d/mesh.ts';
import { grown } from '../../lib/gate3d/signs.ts';
import { BACK_PLATES, COLLAR_PLATES, CROOK_PLATES } from './backCarving.ts';

type V2 = readonly [number, number];
type V3 = readonly [number, number, number];
type Side = 1 | -1;
const HALF = 180 / CHEVRONS;
const SIDES = [-1, 1] as const;
const mix = (a: number, b: number, k: number) => a + (b - a) * k;

/** The gate's edge under everything on it; how far from the middle of its depth a shoulder block, a rail of the wedge's, the plain end of the collar begin. */
const EDGE = { core: BAND.outer + 0.004, deep: RISE.edge - 0.011, block: 0.023, rail: 0.0165, end: 0.0215 } as const;
/** The collar's stone: its floor, its plates; how high one stands. */
const PLATED = { floor: [0.285, 0.302, 0.332], plate: [0.365, 0.385, 0.42], tall: 0.0015 } as const;
/** The half of it towards the back is dark, as the back is. */
const dusk = ([r, g, b]: V3, way: number): V3 => (way > 0 ? [r, g, b] : [r * 0.6, g * 0.575, b * 0.55]);

/** Its outer side. */
export function sideMesh(): Mesh {
  const b = new Build();
  // The edge itself, under the rest.
  for (let i = 0; i < 16; i++) {
    const [p, q] = [polar(1, (i / 16 - 0.5) * 2 * HALF * DEG), polar(1, ((i + 1) / 16 - 0.5) * 2 * HALF * DEG)];
    const at = ([x, y]: V2, z: number, r: number = EDGE.core): V3 => [x * r, y * r, z];
    const round = [[...p, 0], [...q, 0], [...q, 0], [...p, 0]] as const;
    b.plate([at(p, -COLLAR.wide, COLLAR.floor), at(q, -COLLAR.wide, COLLAR.floor), at(q, COLLAR.wide, COLLAR.floor), at(p, COLLAR.wide, COLLAR.floor)], round, PLATED.floor, PART.stone);
    for (const way of SIDES) {
      const [z0, z1] = [way * COLLAR.wide, way * EDGE.deep];
      b.plate([at(p, z0), at(q, z0), at(q, z1), at(p, z1)], round, dusk(STONE.frame, way), PART.stone);
      b.face([at(p, z0), at(q, z0), at(q, z0, COLLAR.floor), at(p, z0, COLLAR.floor)], dusk(STONE.dark, way), PART.stone, 0, [0, 0, way]);
    }
  }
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
  b.face([[-gx, high, 0], [gx, high, 0], [gx, gy, -gz], [-gx, gy, -gz]], dusk(STONE.steel, -1), PART.stone, 0, [0, 1, 0]);
  b.face([[-gx, gy, 0.0001], [gx, gy, 0.0001], [gx, high, 0.0001], [-gx, high, 0.0001]], dusk(STONE.dark, -1));
  // (Their sides, between the rails.)
  for (const side of SIDES)
    for (const way of SIDES) {
      const own = (x: number, y: number, z: number): V3 => [x * side, y, z * way];
      b.face([own(gx, gy, 0), own(gx, gy, EDGE.rail + 0.002), own(fx, fy, EDGE.rail + 0.002), own(fx, fy, 0)], way > 0 ? STONE.glass : dusk(STONE.frame, -1), PART.stone, 0, [side, 0, 0]);
    }
  return b.done();
}

/** Straight cuts over a shoulder block's top: from, to, each how far from its end by the chevron, how far from its outer edge in (0 to 1). */
const BLOCK_CUTS = [[0.0255, 0, 0.001, 0.97], [0.001, 0.7, 0.08, 0.78], [0.04, 0.71, 0.025, 0.42], [0.052, 0, 0.098, 1], [0.09, 0.1, 0.165, 0.9], [0.112, 1, 0.142, 0]] as const;

/** A shoulder block's top, its end sloping down to the chevron, its wall towards the collar, its tip cut back under it. `way`: the gate's front, 1, or its back. */
function block(b: Build, side: Side, way: Side) {
  const own = ([x, y, z]: V3): V3 => [x * side, y, z * way];
  const inner = ([x, y]: V3): V3 => [x * side, y, EDGE.block * way];
  const low = ([x, y]: V3): V3 => [(x * side * EDGE.core) / Math.hypot(x, y), (y * EDGE.core) / Math.hypot(x, y), EDGE.block * way];
  const { tip, back, top, corner, end } = SHOULDER;
  const ridge: V3[] = [corner, top, back[1], back[0], tip];
  ridge.slice(1).forEach((q, i) => {
    const p = ridge[i]!;
    b.face([own(p), own(q), inner(q), inner(p)], dusk(STONE.edge, way), PART.stone, 0, [0, 1, 0]);
    b.face([inner(p), inner(q), low(q), low(p)], dusk(STONE.dark, way), PART.stone, 0, [0, 0, -way]);
  });
  const nearer = ([x, y, z]: V3): V3 => [x - side * 0.0003, y, z];
  b.face([own(corner), own(end), inner(end), inner(corner)].map(nearer), dusk(STONE.wall, way), PART.stone, 0, [-side, 0.5, 0]);
  b.face([inner(corner), inner(end), low(end), low(corner)], dusk(STONE.dark, way), PART.stone, 0, [0, 0, -way]);
  const [x, y] = polar(EDGE.core, 12.6 * DEG);
  b.face([own(tip), inner(tip), [x * side, y, EDGE.block * way], [x * side, y, EDGE.deep * way]], dusk(STONE.dark, way), PART.stone, 0, [side, 0, 0]);
  // So far along its top, so far in from its outer edge.
  const on = (along: number, across: number): V3 => {
    let i = 1;
    let left = along;
    const long = (n: number) => Math.hypot(ridge[n]![0] - ridge[n - 1]![0], ridge[n]![1] - ridge[n - 1]![1]);
    while (i < ridge.length - 1 && left > long(i)) left -= long(i++);
    const [p, q, k] = [ridge[i - 1]!, ridge[i]!, left / long(i)];
    return [mix(p[0], q[0], k) * side, mix(p[1], q[1], k) + 0.0008, mix(mix(p[2], q[2], k), EDGE.block, across) * way];
  };
  for (const [u0, v0, u1, v1] of BLOCK_CUTS) b.line(Array.from({ length: 7 }, (_, i) => on(mix(u0, u1, i / 6), mix(v0, v1, i / 6))), 0, -0.0005, 0.5, 0.2);
}

/** A rail of the wedge's, over the gate's edge, as far as the gap between the two chevrons. */
function rail(b: Build, side: Side, way: Side) {
  const [[ox, oy, oz], [fx, fy]] = [WEDGE.outer[0], WEDGE.outer[1]];
  const [[gx, gy, gz], [hx, hy]] = [WEDGE.lamp[0], WEDGE.lamp[1]];
  const at = (x: number, y: number, z: number): V3 => [x * side, y, z * way];
  b.face([at(ox, oy, oz), at(gx, gy, gz), at(gx, gy, EDGE.rail), at(ox, oy, EDGE.rail)], dusk(STONE.steel, way), PART.stone, 0, [0, 1, 0]);
  b.face([at(ox, oy, oz), at(ox, oy, EDGE.rail), at(fx, fy, EDGE.rail), at(fx, fy, oz)], dusk(STONE.dark, way), PART.stone, 0, [side, 0, 0]);
  b.face([at(ox, oy, EDGE.rail), at(gx, gy, EDGE.rail), at(hx, hy, EDGE.rail), at(fx, fy, EDGE.rail)], dusk(STONE.wall, way), PART.stone, 0, [0, 0, -way]);
}

/** Plates such as the replica's collar has, the big ones first, and how many tries each kind has to find room; of a unit of `KIND`. */
const KINDS: readonly (readonly [number, readonly V2[]])[] = [
  [200, [[0, 0], [5, 0], [6.4, 1.4], [6.4, 4.2], [4.6, 4.2], [4.6, 2.2], [0, 2.2]]], [200, [[0, 0], [6, 0], [6, 3.6], [4.8, 3.6], [4.8, 1.2], [1.2, 1.2], [1.2, 3.6], [0, 3.6]]], [300, [[0, 0], [4, 0], [4, 2.4], [7, 2.4], [7, 3.6], [2.8, 3.6], [2.8, 1.2], [0, 1.2]]],
  [300, [[0, 0], [7, 0], [7, 1.2], [1.2, 1.2], [1.2, 5], [0, 5]]], [300, [[0, 0], [3.4, 0], [3.4, 3], [2.2, 4.2], [0, 4.2]]], [500, [[0, 0], [6.5, 0], [7.7, 1.2], [0, 1.2]]], [500, [[0, 0], [3, 0], [3, 3], [1.8, 3], [1.8, 1.2], [0, 1.2]]],
  [600, [[0, 0], [2.2, 0], [2.2, 2.2], [0, 2.2]]], [800, [[0, 0], [4, 0], [3, 1], [0, 1]]], [900, [[0, 0], [2, 0], [2, 1], [0, 1]]],
];
const KIND = 0.0024;

/** The collar between the blocks, right round the gate's edge: its plain end by the chevron, the replica's own plates, then others of the same kinds, turned by eighths, wherever there is room. */
function collar(b: Build, side: Side) {
  const on = ([u, z]: V2, up: number): V3 => [...polar(COLLAR.floor + up, (side * u) / COLLAR.floor), z];
  const [u0, u1, high] = [0.0525, 0.0625, 0.0048];
  const box = (z: number): [V3, V3, V3, V3] => [on([u0, z], 0), on([u0, z], high), on([u1, z], high), on([u1, z], 0)];
  const [p, q] = [box(-EDGE.end), box(EDGE.end)];
  ([[0, 1, [-side, 0, 0]], [1, 2, [0, 1, 0]], [2, 3, [side, 0, 0]]] as const).forEach(([i, j, to]) => b.face([p[i], p[j], q[j], q[i]], PLATED.plate, PART.stone, 0, to));
  for (const [end, way] of [[p, -1], [q, 1]] as const) b.face(end, PLATED.floor, PART.stone, 0, [0, 0, way]);
  const edge = (at: readonly V2[]) => ({ hole: false, at: at.map(([x, y]): [number, number] => [x, y]) });
  const lay = (level: number, at: readonly V2[]) => {
    const u = at.reduce((sum, v) => sum + v[0] / at.length, 0);
    raise(b, [edge(at)], on, { low: (level - 1) * PLATED.tall, high: level * PLATED.tall, fine: 0.0005, bevel: 0.0001, edge: 0 }, PLATED.plate, [...polar(1, (side * u) / COLLAR.floor), 0]);
  };
  // What is taken already, in little squares.
  const [cell, reach] = [0.0008, HALF * DEG * COLLAR.floor];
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
    const at = Array.from({ length: xy.length / 2 }, (_, i): V2 => [xy[2 * i]! / 10000, (-side * xy[2 * i + 1]!) / 10000]);
    lay(level, at);
    if (level === 1) squares(at).forEach((n) => taken.add(n));
  }
  const random = seededRandom(17, side > 0 ? 8 : 9);
  KINDS.forEach(([tries, shape], kind) => {
    for (let n = 0; n < tries; n++) {
      const [turn, flip] = [Math.floor(random() * 8) * 45 * DEG, random() < 0.5 ? -KIND : KIND];
      const u = mix(u1, reach, random());
      // (Past the shoulders' tips the collar shows right across.)
      const wide = u > 0.235 ? COLLAR.wide - 0.0068 : 0.029;
      const z = wide * (2 * random() - 1);
      const put = ([x, y]: V2): V2 => {
        const [dx, dy] = [(x - 2.5) * flip, (y - 1.5) * KIND];
        return [u + dx * Math.cos(turn) - dy * Math.sin(turn), z + dx * Math.sin(turn) + dy * Math.cos(turn)];
      };
      const at = shape.map(put);
      if (at.some(([x, y]) => x < u1 + 0.001 || x > reach - 0.0006 || Math.abs(y) > wide || taken.has(square(x, y)))) continue;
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
const GROOVE: V3 = [0.23, 0.244, 0.268];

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
type Slab = { up?: number; deep?: number; color?: V3; walls?: readonly [boolean, boolean, boolean, boolean] };
/** A piece of the panel between two ways and two circles, bent where the panel is. */
function slab(b: Build, side: Side, from: Way, to: Way, r0: number, r1: number, { up = 0, deep = PANEL.groove, color = STONE.frame, walls = [true, true, true, true] }: Slab = {}) {
  const rs = [r0, ...BENDS.filter((r) => r > r0 + 1e-4 && r < r1 - 1e-4), r1];
  // (Round the gate, in short lengths: `k`, 0 to 1, from one way to the other.)
  const many = Math.max(1, Math.ceil(Math.max(...rs.map((r) => to(r) - from(r))) / 1.6));
  const on = (r: number, k: number, more: number): V3 => [...polar(r, side * mix(from(r), to(r), k) * DEG), panelAt(r) + more];
  const at = (r: number, way: Way, more: number) => on(r, way === from ? 0 : 1, more);
  rs.slice(1).forEach((r, i) => {
    const s = rs[i]!;
    for (let n = 0; n < many; n++) b.face([on(s, n / many, up), on(s, (n + 1) / many, up), on(r, (n + 1) / many, up), on(r, n / many, up)], color);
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
  slab(b, side, maze, still(HALF), 0.8487, r1, { up: -PANEL.groove, color: GROOVE, walls: [false, false, false, false] });
  slab(b, side, still(0), still(HALF), r0, 0.8487, { up: -PANEL.groove, color: GROOVE, walls: [false, false, false, false] });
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
  slab(b, side, slope, still(5), 0.844, 0.9141, { up: -0.002, color: STONE.wall, walls: [false, false, false, false] });
  for (const [a0, s0, a1, s1] of [[2.9, 0.8455, 4.95, 0.889], [4.95, 0.8465, 3.7, 0.873], [4.4, 0.8445, 4.8, 0.902], [3.2, 0.8445, 4.95, 0.871], [4.95, 0.857, 3.45, 0.866], [4.95, 0.879, 4.15, 0.886]] as const) cut(b, side, a0, s0, a1, s1, -0.002, 0.0003, 0.62);
  slab(b, side, still(0), still(out), r0, 0.844, { walls: [false, true, false, true] });
  b.face([[0, 0.8488, panelAt(0.8488)], [side * end[0][0], end[0][1], panelAt(0.8492)], [...polar(0.844, side * 2.6 * DEG), panelAt(0.844)], [0, 0.844, panelAt(0.844)]], STONE.frame);
  b.face([[side * end[0][0], end[0][1], panelAt(0.8492)], [...polar(0.8487, side * slope(0.8487) * DEG), panelAt(0.8487)], [...polar(0.844, side * 2.6 * DEG), panelAt(0.844)]], STONE.frame);
  for (const a of [0.9, 2.1, 3.35, 4.58]) slab(b, side, still(a - 0.29), still(a + 0.29), r0, 0.838, { up: 0.0013, deep: 0, color: STONE.edge, walls: [true, true, false, true] });
  // Five bars, each with a plate at its head, a line down from it to another at its foot; before each, two thin ridges.
  for (const a of [6.51, 8.06, 9.65, 11.28, 12.91]) {
    slab(b, side, still(a - 0.47), still(a + 0.56), r0, r1 - 0.0012, { walls: [true, true, false, true] });
    slab(b, side, still(a - 0.3), still(a + 0.3), 0.904, r1, { up: 0.0016, deep: 0.002, color: STONE.edge });
    slab(b, side, still(a - 0.1), still(a + 0.5), r0, 0.8375, { up: 0.0013, deep: 0, color: STONE.edge, walls: [true, true, false, true] });
    cut(b, side, a, 0.9035, a + 0.2, 0.838, 0, 0.0005, 0.4);
    for (const [u, v] of [[-0.97, -0.84], [-0.77, -0.65]] as const) slab(b, side, still(a + u), still(a + v), r0, r1 - 0.005, { color: STONE.edge, walls: [true, true, false, true] });
  }
  for (const [u, v] of [[13.56, 13.7], [13.79, 13.93]] as const) slab(b, side, still(u), still(v), r0, r1 - 0.005, { color: STONE.edge, walls: [true, true, false, true] });
  // Halfway to the next chevron: a framed plate, two slanted rails, and between its rails and theirs a broad one, its round head under a hood.
  const lane = (k: number): Way => spoke(r0, mix(16.2, 17.1, k), r1, mix(18, 19, k));
  const [near, far] = [spoke(0.8505, 14.75, 0.9148, 14.45), spoke(0.8505, 15.95, 0.9148, 17.55)];
  slab(b, side, still(14.07), near, 0.8505, 0.9148, { walls: [true, true, false, false] });
  slab(b, side, far, lane(0), 0.8505, 0.9148, { walls: [true, true, false, false] });
  slab(b, side, still(14.07), lane(0), 0.9148, r1);
  slab(b, side, still(14.07), lane(0), r0, 0.8505, { walls: [true, true, false, true] });
  slab(b, side, near, far, 0.8505, 0.9148, { up: -0.002, color: STONE.wall, walls: [false, false, false, false] });
  for (const [a0, s0, a1, s1] of [[14.8, 0.853, 17.2, 0.911], [14.55, 0.903, 16.1, 0.858], [14.6, 0.89, 16.9, 0.9135], [14.75, 0.872, 16.4, 0.867]] as const) cut(b, side, a0, s0, a1, s1, -0.002, 0.0003, 0.62);
  for (const [u, v] of [[0.1, 0.46], [0.56, 0.92]] as const) slab(b, side, lane(u), lane(v), r0, r1 - 0.001, { color: STONE.edge, walls: [true, true, false, true] });
  slab(b, side, lane(1.04), still(HALF), r0, 0.897, { walls: [true, false, false, true] });
  slab(b, side, spoke(0.897, 19.28, 0.9015, 19.4), still(HALF), 0.897, 0.9015, { walls: [true, false, false, true] });
  slab(b, side, spoke(0.9015, 19.4, 0.905, 19.72), still(HALF), 0.9015, 0.905, { walls: [true, false, false, true] });
  slab(b, side, still(19.12), still(HALF), 0.9125, r1, { up: 0.0035, color: STONE.edge, walls: [true, false, true, true] });
  for (const [a0, s0, a1, s1] of side > 0 ? ([[17.9, 0.852, 20, 0.885], [18.6, 0.83, 19.4, 0.89]] as const) : ([[17.6, 0.835, 20, 0.862], [18.9, 0.888, 20, 0.848]] as const)) cut(b, side, a0, s0, a1, s1);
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
    frame(b, side, true);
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
