// What of our own gate is under the pointer, in the 3D model viewer: the first face a line from the eye meets, and the stone it is of (lib/gate3d/texture.ts). Pure.
import { CHEVRONS, DEG } from '../../lib/gate3d/layout.ts';
import { CORNER, type Mesh } from '../../lib/gate3d/mesh.ts';
import { STONE_NAMES, type Stone } from '../../lib/gate3d/texture.ts';

type V3 = readonly [number, number, number];
/** From where, which way; in the gate's radii. */
export type Ray = { from: V3; way: V3 };
export type Pieces = { sector: Mesh; ring: Mesh; side: Mesh; back: Mesh };

/** How far along a line a mesh is first met, and what it is of there; nothing nearer than `least`. */
function meets({ corners, triangles }: Mesh, { from: [ox, oy, oz], way: [dx, dy, dz] }: Ray, least: number): { far: number; stone: number } | null {
  let found: { far: number; stone: number } | null = null;
  let best = Infinity;
  for (let i = 0; i < triangles.length; i += 3) {
    const [a, b, c] = [triangles[i]! * CORNER, triangles[i + 1]! * CORNER, triangles[i + 2]! * CORNER];
    const [ax, ay, az] = [corners[a]!, corners[a + 1]!, corners[a + 2]!];
    const [ux, uy, uz] = [corners[b]! - ax, corners[b + 1]! - ay, corners[b + 2]! - az];
    const [vx, vy, vz] = [corners[c]! - ax, corners[c + 1]! - ay, corners[c + 2]! - az];
    const [px, py, pz] = [dy * vz - dz * vy, dz * vx - dx * vz, dx * vy - dy * vx];
    const det = ux * px + uy * py + uz * pz;
    if (Math.abs(det) < 1e-14) continue;
    const [tx, ty, tz] = [ox - ax, oy - ay, oz - az];
    const u = (tx * px + ty * py + tz * pz) / det;
    if (u < 0 || u > 1) continue;
    const [qx, qy, qz] = [ty * uz - tz * uy, tz * ux - tx * uz, tx * uy - ty * ux];
    const v = (dx * qx + dy * qy + dz * qz) / det;
    if (v < 0 || u + v > 1) continue;
    const far = (vx * qx + vy * qy + vz * qz) / det;
    if (far < least || far >= best) continue;
    best = far;
    found = { far, stone: corners[a + 6]! };
  }
  return found;
}

/** The line as a piece turned so far (radians, clockwise) has it; `behind`: the gate's back, whose z is the other way. */
function turnedTo({ from, way }: Ray, a: number, behind = false): Ray {
  const [c, s] = [Math.cos(a), Math.sin(a)];
  const to = ([x, y, z]: V3): V3 => [x * c - y * s, y * c + x * s, behind ? -z : z];
  return { from: to(from), way: to(way) };
}

/** The stone a line meets first, the symbol ring turned so far (degrees), its iris shut or not; null: none. */
export function stoneAt(ray: Ray, { sector, ring, side, back }: Pieces, turned = 0, shut = false, least = 0.02): Stone | null {
  let best: { far: number; stone: number } | null = null;
  const take = (found: typeof best) => {
    if (found && (!best || found.far < best.far)) best = found;
  };
  for (let i = 0; i < CHEVRONS; i++) {
    const a = (i * 2 * Math.PI) / CHEVRONS;
    const own = turnedTo(ray, a);
    take(meets(sector, own, least));
    take(meets(side, own, least));
    take(meets(back, turnedTo(ray, a, true), least));
  }
  take(meets(ring, turnedTo(ray, turned * DEG), least));
  if (shut) {
    const far = (0.008 - ray.from[2]) / ray.way[2];
    if (far > least && Math.hypot(ray.from[0] + far * ray.way[0], ray.from[1] + far * ray.way[1]) < 0.78) take({ far, stone: STONE_NAMES.indexOf('blade') });
  }
  return best && STONE_NAMES[Math.round((best as { stone: number }).stone) % STONE_NAMES.length]!;
}
