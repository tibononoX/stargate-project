// Where the player is on Play in 3D's star system map, out in space too (the owner, 2026-12-14: "it needs to show you where you are at all times, now in
// the star system too. It also will need to tell you which planet you are 'referenced' in"). The 3D view says where the eye is from the body whose pull
// holds it (space.ts frameOf: that body's id on the map, and where from its middle, in the system's axes, m); the map draws it where its readable scale
// has that place. Near a body, as its moons are spread round it: each real distance from it drawn as its moons' orbits are, its ground on its drawn
// edge, out to the edge of its pull drawn at the edge of its room (`spreadOf`). Out in the next body's pull (the system's middle, or the giant a world
// goes round), as that one spreads what goes round it (`layout.radial`: as the planets are); but within a body's room there, kept at its edge on the
// side it is, and eased from there to where it is as it leaves the room: so the mark never jumps as one pull hands it to the next, nor dives back into
// a planet the readable scale draws nearer than its room. At true scale, where it is. Pure, tested (test/mapYou.test.ts).
import { AU_KM, type Vec3 } from '@stargate/shared';
import type { MapItem, MapLayout } from '../../../lib/starMap.ts';

/** Where the player is: the body whose pull holds the eye (its id on the map), where from its middle (m, the system's axes); how far each body's pull holds (m, by id). */
export type YouInSpace = { of: string; at: readonly [number, number, number]; spheres: Readonly<Record<string, number>> };

const AU_M = AU_KM * 1000;
const plus = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const minus = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const times = (a: Vec3, k: number): Vec3 => [a[0] * k, a[1] * k, a[2] * k];
const length = (a: Vec3) => Math.hypot(a[0], a[1], a[2]);
const unit = (a: Vec3): Vec3 => times(a, 1 / (length(a) || 1));
const smooth = (a: number, b: number, x: number) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** A length between its readable and its true drawing (`truth` 0 to 1), as the map eases its bodies' (lib/starMap.ts `between`, copied: the 2D game keeps its own). */
const between = (a: number, b: number, t: number) => (t <= 0 ? a : t >= 1 ? b : Math.exp(Math.log(Math.max(1e-12, a)) + (Math.log(Math.max(1e-12, b)) - Math.log(Math.max(1e-12, a))) * t));

/** How far out a body's room is drawn, readable (scene units): past its rings and its moons, twice its own size at least. Where the edge of its pull is drawn. */
export const roomOf = (it: MapItem) => Math.max(it.cell * 1.15, it.size * 2);

/**
 * A body's readable spread: real distances from its middle (AU), each with how far from it the map draws it (scene units), outward: its middle, its
 * edge, each of its moons' orbits, the edge of its pull (`sphere`, AU) at the edge of its room. Each farther drawn no nearer.
 */
export function spreadOf(layout: MapLayout, index: number, sphere: number): [number, number][] {
  const it = layout.items[index]!;
  const knots: [number, number][] = [
    [0, 0],
    [it.real, it.size],
  ];
  const moons = layout.items.filter((m) => m.parent === index && m.body.orbit).sort((a, b) => a.body.orbit!.distance - b.body.orbit!.distance);
  for (const m of moons) knots.push([m.body.orbit!.distance, m.ring]);
  const last = knots[knots.length - 1]!;
  knots.push([Math.max(sphere, last[0] * 1.5), Math.max(roomOf(it), last[1] * 1.1)]);
  for (let k = 1; k < knots.length; k++) knots[k] = [Math.max(knots[k]![0], knots[k - 1]![0] * (1 + 1e-9) + 1e-15), Math.max(knots[k]![1], knots[k - 1]![1])];
  return knots;
}
/** A real distance (AU) as the spread draws it; past its last, at its last (the edge of the room). */
export function spreadAt(knots: readonly (readonly [number, number])[], d: number): number {
  for (let k = 1; k < knots.length; k++) {
    const [a, b] = [knots[k - 1]!, knots[k]!];
    if (d <= b[0]) return a[1] + ((b[1] - a[1]) * (Math.max(d, a[0]) - a[0])) / (b[0] - a[0]);
  }
  return knots[knots.length - 1]![1];
}

/**
 * Where the map draws the player (scene units), from where its bodies really are now (`real`, AU from the system's middle) and where it draws them
 * (`places`, lib/starMapScene.ts placesAt, as eased to `truth`): null if the body that holds the eye is not on the map.
 */
export function youPlace(layout: MapLayout, real: ReadonlyMap<string, Vec3>, places: readonly Vec3[], truth: number, you: YouInSpace): Vec3 | null {
  const index = layout.byId.get(you.of);
  const from = real.get(you.of);
  if (index === undefined || !from) return null;
  /** Where it is, AU from the system's middle. */
  const at = plus(from, times(you.at as Vec3, 1 / AU_M));
  const sphereOf = (i: number) => (you.spheres[layout.items[i]!.body.id] ?? 0) / AU_M;
  /** Drawn in a body's own pull: as its spread has it, from where it is drawn. */
  const within = (i: number): Vec3 => {
    const rel = minus(at, real.get(layout.items[i]!.body.id)!);
    const d = length(rel);
    return plus(places[i]!, times(unit(rel), between(spreadAt(spreadOf(layout, i, sphereOf(i)), d), d * layout.scale, truth)));
  };
  const it = layout.items[index]!;
  // In a star's: as the planets are, from the system's middle. In a planet's or a giant's: as its spread has it.
  const star = !!it.body.star;
  let drawn: Vec3 = star ? times(unit(at), between(layout.radial(length(at)), length(at) * layout.scale, truth)) : within(index);
  // In a room of what goes round the body that holds it (a planet round the middle, the world round its giant) that has a pull of its own: kept at its
  // edge on the side it is, eased to where it is drawn over a room's width more.
  let best: { i: number; r: number; o: Vec3; edge: number } | null = null;
  layout.items.forEach((c, i) => {
    if (i === index || c.body.star || !(sphereOf(i) > 0) || (star ? c.parent >= 0 : c.parent !== index)) return;
    const o = minus(drawn, places[i]!);
    const edge = between(roomOf(c), sphereOf(i) * layout.scale, truth);
    const r = length(o) / edge;
    if (r < 2 && (!best || r < best.r)) best = { i, r, o, edge };
  });
  if (best) {
    const { i, r, o } = best as { i: number; r: number; o: Vec3 };
    const rel = minus(at, real.get(layout.items[i]!.body.id)!);
    const kept = times(unit(rel), between(roomOf(layout.items[i]!), length(rel) * layout.scale, truth));
    const w = smooth(1, 2, r);
    drawn = plus(places[i]!, plus(times(kept, 1 - w), times(o, w)));
  }
  return drawn;
}

/** How far in from the room's edge a mark is kept, px. */
export const PIN = 16;
/**
 * A mark kept in sight (px, on the map's box, `room` what its panels leave of it, lib/starMap.ts insetsOf): where it is, if it is in the room; else on
 * the room's edge on the way to it from the room's middle (behind the eye, the other way), which way it lies told (radians, clockwise from the right).
 */
export function pinned(x: number, y: number, depth: number, room: { width: number; height: number; top: number; right: number; bottom: number; left: number }): { x: number; y: number; off: boolean; turn: number } {
  const [x0, x1, y0, y1] = [room.left + PIN, room.width - room.right - PIN, room.top + PIN, room.height - room.bottom - PIN];
  if (depth > 0 && x >= x0 && x <= x1 && y >= y0 && y <= y1) return { x, y, off: false, turn: 0 };
  const [cx, cy] = [(x0 + x1) / 2, (y0 + y1) / 2];
  const [dx, dy] = depth > 0 ? [x - cx, y - cy] : [cx - x, cy - y];
  const k = Math.min((x1 - x0) / 2 / Math.max(1e-9, Math.abs(dx)), (y1 - y0) / 2 / Math.max(1e-9, Math.abs(dy)));
  return dx === 0 && dy === 0 ? { x: cx, y: y1, off: true, turn: Math.PI / 2 } : { x: cx + dx * k, y: cy + dy * k, off: true, turn: Math.atan2(dy, dx) };
}
