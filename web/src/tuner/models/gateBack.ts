// What the model viewer adds to our own gate (ModelViewer.tsx), to go all round it, after the owner's pictures of the replica: its outer side, where the
// chevrons' lamps and the shoulders go right across, the rough collar between two shoulders; and the ribbed panel that its back has in place of the symbol
// ring. The rest of its back is its front's own pieces, mirrored (lib/gate3d/glGate3d.ts `Round`): the game never shows it, its own shapes are for
// docs/GATE_PLAN.md phase 3. A ninth of it. Pure.
import { seededRandom } from '@stargate/shared/random';
import { BAND, CHEVRONS, DEG, RISE, SHOULDER, WEDGE, polar, ringAt } from '../../lib/gate3d/layout.ts';
import { Build, PART, STONE, type Mesh } from '../../lib/gate3d/mesh.ts';

type V2 = readonly [number, number];
type V3 = readonly [number, number, number];
const HALF = 180 / CHEVRONS;
const SIDES = [-1, 1] as const;

/** How far apart two straight cuts are, about: from each one's ends and middle to the other. */
function apart([a, b]: readonly [V2, V2], [c, d]: readonly [V2, V2]): number {
  const off = ([x, y]: V2, [x0, y0]: V2, [x1, y1]: V2) => {
    const k = Math.min(1, Math.max(0, ((x - x0) * (x1 - x0) + (y - y0) * (y1 - y0)) / ((x1 - x0) ** 2 + (y1 - y0) ** 2)));
    return Math.hypot(x - x0 - k * (x1 - x0), y - y0 - k * (y1 - y0));
  };
  const along = (p: V2, q: V2) => [0, 0.25, 0.5, 0.75, 1].map((k): V2 => [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k]);
  return Math.min(...along(a, b).map((p) => off(p, c, d)), ...along(c, d).map((p) => off(p, a, b)));
}

/** Its outer side. */
export function sideMesh(): Mesh {
  const b = new Build();
  const [edge, deep] = [BAND.outer + 0.004, RISE.edge - 0.011];
  const at = (r: number, a: number, z: number): V3 => [...polar(r, a * DEG), z];
  const round = (r: number, a0: number, a1: number, z: number, color: V3) => {
    const many = Math.ceil((a1 - a0) / 2.5);
    for (let i = 0; i < many; i++) {
      const [u, v] = [a0 + ((a1 - a0) * i) / many, a0 + ((a1 - a0) * (i + 1)) / many];
      const [p, q] = [at(1, u, 0), at(1, v, 0)];
      b.plate([at(r, u, z), at(r, v, z), at(r, v, -z), at(r, u, -z)], [p, q, q, p], color, PART.stone);
    }
  };
  round(edge, -HALF, HALF, deep, STONE.frame);
  // Right across it, from its front to its back: a shoulder's upper side, the wedge and its lamp.
  const across = (p: V3, q: V3, color: V3, to: V3, part: 0 | 5 = PART.stone) => b.face([p, q, [q[0], q[1], -q[2]], [p[0], p[1], -p[2]]], color, part, 0, to);
  for (const s of SIDES) {
    const own = ([x, y, z]: V3): V3 => [x * s, y, z];
    const top = [SHOULDER.tip, ...SHOULDER.back, SHOULDER.top, SHOULDER.corner].map(own);
    top.slice(1).forEach((q, i) => across(top[i]!, q, STONE.frame, [0, 1, 0]));
    across(own(SHOULDER.corner), own(SHOULDER.end), STONE.dark, [-s, 0, 0]);
    const [rail, glass, fold] = [WEDGE.outer[0], WEDGE.lamp[0], WEDGE.outer[1]].map(own) as [V3, V3, V3];
    across(rail, glass, STONE.steel, [0, 1, 0]);
    across(rail, [fold[0], fold[1], rail[2]], STONE.dark, [s, 0, 0]);
    across([0, glass[1], glass[2]], glass, STONE.glass, [0, 1, 0], PART.lamp);
    // A few straight cuts over the shoulder, as on its face.
    for (const [i, u, z0, v, z1] of [[0, 0.5, 0.06, 0.9, -0.02], [1, 0.1, 0.02, 0.8, -0.06], [1, 0.5, 0.06, 0.95, 0], [2, 0.2, -0.05, 0.9, 0.03]] as const) {
      const on = (k: number, z: number): V3 => [top[i]![0] + (top[i + 1]![0] - top[i]![0]) * k, top[i]![1] + (top[i + 1]![1] - top[i]![1]) * k + 0.0008, z];
      b.line([on(u, z0), on(v, z1)], 0, 0.0005, 0.55, 0.3);
    }
  }
  // The collar, between two shoulders: a maze of little bars at eighths of a turn, most of them bent, standing out.
  const [floor, wide, half] = [BAND.outer + 0.0065, 0.042, 0.0028];
  for (const s of SIDES) round(floor, s > 0 ? 12.5 : -HALF, s > 0 ? HALF : -12.5, wide, STONE.dark);
  const random = seededRandom(17, 9);
  const reach = (HALF - 12.5) * DEG;
  for (const s of SIDES) {
    const bars: (readonly [V2, V2])[] = [];
    const corner = ([u, z]: V2, r: number): V3 => at(r, s * (12.5 + u / DEG), z);
    for (let n = 0; n < 2600; n++) {
      const first = Math.floor(random() * 8);
      const step = ([u, z]: V2, way: number, long: number): V2 => [u + long * Math.cos(way * 45 * DEG), z + long * Math.sin(way * 45 * DEG)];
      const a: V2 = [reach * random(), wide * (2 * random() - 1)];
      const way: V2[] = [a, step(a, first, 0.007 + 0.011 * random())];
      if (random() < 0.75) way.push(step(way[1]!, first + (random() < 0.5 ? 2 : -2), 0.007 + 0.009 * random()));
      const cut = way.slice(1).map((q, i) => [way[i]!, q] as const);
      if (way.some(([u, z]) => u < 0 || u > reach - half || Math.abs(z) > wide - half) || cut.some((one) => bars.some((other) => apart(one, other) < 2.75 * half))) continue;
      bars.push(...cut);
      const high = floor + 0.0035 + 0.003 * random();
      for (const [p, q] of cut) {
        const long = Math.hypot(q[0] - p[0], q[1] - p[1]);
        // (Along it and across it, half its width.)
        const [ex, ey] = [((q[0] - p[0]) / long) * half, ((q[1] - p[1]) / long) * half];
        const foot: V2[] = [[p[0] - ey - ex, p[1] + ex - ey], [q[0] - ey + ex, q[1] + ex + ey], [q[0] + ey + ex, q[1] - ex + ey], [p[0] + ey - ex, p[1] - ex - ey]];
        b.face(foot.map((v) => corner(v, high)), STONE.maze, PART.stone, 0, corner([(p[0] + q[0]) / 2, 0], 1));
        const middle = corner([(p[0] + q[0]) / 2, (p[1] + q[1]) / 2], high);
        foot.forEach((v, i) => {
          const next = foot[(i + 1) % 4]!;
          const [p0, p1] = [corner(v, high), corner(next, high)];
          b.face([p0, p1, corner(next, floor), corner(v, floor)], STONE.deep, PART.stone, 0, [(p0[0] + p1[0]) / 2 - middle[0], (p0[1] + p1[1]) / 2 - middle[1], (p0[2] + p1[2]) / 2 - middle[2]]);
        });
      }
    }
  }
  return b.done();
}

/** What its back has where its front has the symbols (made as if seen from in front: mirrored with the rest). */
export function panelMesh(): Mesh {
  const b = new Build();
  const [r0, r1] = [BAND.rim - 0.002, BAND.lip + 0.004];
  b.band([r0, ringAt(r0)], [r1, ringAt(r1)], -HALF * DEG, HALF * DEG, STONE.ring, PART.stone);
  const place = (r: number, a: number, up = 0.0003): V3 => [...polar(r, a * DEG), ringAt(r) + up];
  const raised = (a0: number, a1: number, from: number, to: number, up: number, color: V3) => {
    b.face([place(from, a0, up), place(from, a1, up), place(to, a1, up), place(to, a0, up)], color);
    for (const [a, way] of [[a0, -1], [a1, 1]] as const) b.face([place(from, a, up), place(to, a, up), place(to, a, 0), place(from, a, 0)], STONE.deep, PART.stone, 0, [way, 0, 0]);
    for (const [r, way] of [[from, -1], [to, 1]] as const) b.face([place(r, a0, up), place(r, a1, up), place(r, a1, 0), place(r, a0, 0)], STONE.deep, PART.stone, 0, [0, way, 0]);
  };
  const ribs = 0.846;
  for (const s of SIDES) {
    // The ribs: a flat bar split down its middle, a block at its head and one at its foot, two thin ridges past it.
    for (let i = 0; i < 5; i++) {
      const a = s * (18.55 - i * 2.75);
      const span = (u: number, v: number): [number, number] => [Math.min(a + s * u, a + s * v), Math.max(a + s * u, a + s * v)];
      raised(...span(-0.75, 0.75), ribs + 0.002, r1 - 0.013, 0.002, STONE.frame);
      raised(...span(-0.42, 0.42), r1 - 0.021, r1 - 0.008, 0.0042, STONE.edge);
      raised(...span(-0.35, 0.5), ribs + 0.003, ribs + 0.013, 0.0038, STONE.edge);
      for (const u of [-1.05, -1.4, -1.75]) raised(...span(u - 0.09, u + 0.09), ribs + 0.002, r1 - 0.011, 0.0022, STONE.frame);
      b.groove([place(ribs + 0.014, a, 0.0024), place(r1 - 0.022, a, 0.0024)], 0, 0.0006, 0.4);
    }
    // The panel beside the chevron, a triangle in its frame, scratched straight.
    const corner = (x: number, y: number): V3 => [s * x, y, ringAt(Math.hypot(x, y)) + 0.0003];
    const frame = [corner(0.0755, 0.9), corner(0.0875, 0.9), corner(0.0845, 0.8505), corner(0.041, 0.8535)];
    b.groove([...frame, frame[0]!], 0, 0.0011, 0.35, 0, 1.4);
    for (const [x0, y0, x1, y1] of [[0.08, 0.89, 0.05, 0.858], [0.0855, 0.875, 0.06, 0.8545], [0.0845, 0.862, 0.07, 0.889]] as const) b.line([corner(x0, y0), corner(x1, y1)], 0, 0.0004, 0.6, 0.4);
  }
  b.arc(ribs, -HALF * DEG, HALF * DEG, ringAt(ribs), 0.0007, 0.4);
  b.arc(r1 - 0.006, -HALF * DEG, HALF * DEG, ringAt(r1 - 0.006), 0.0007, 0.4);
  // The row of tabs over the rim.
  for (let i = 0; i < 24; i++) raised(-HALF + (i + 0.2) * (40 / 24), -HALF + (i + 0.72) * (40 / 24), BAND.rim + 0.002, ribs - 0.003, 0.0016, STONE.frame);
  return b.done();
}
