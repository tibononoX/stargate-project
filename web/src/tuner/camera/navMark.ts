// The jumper's target marked on its windshield (docs/jumper-plan/13-nav.md phase 2; the owner, 2026-12-14: "Setting target will mark the destination on a
// projected, collimated HUD like Elite dangerous does (so only the glass can display it) so the player can see where the destination is and steer towwards
// it"): collimated, as at infinity, its mark lies where the way to the target from the pilot's eye crosses the windshield's pane (ships/jumper.ts onGlass,
// the pane flat), so that it sits on the target however one's head is; only where the glass is (windshield.ts GLASS), the frame hiding it. Off the glass
// or out of the view (the glass wraps round far past it), an arrow on the glass out from the view's middle towards it, the way to turn. Its words: how far, and at the speed one closes on it how long. Pure, tested (test/jumperNav.test.ts).
import { lightWords } from './lightWords.ts';
import { onGlass } from '../ships/jumper.ts';
import { GLASS } from '../ships/windshield.ts';
import type { Heavens } from './heavens.ts';
import { GATE_ROW } from './navList.ts';

type V3 = readonly [number, number, number];
type P2 = readonly [number, number];

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** The pane's plane in the jumper's model frame: its outline's origin, its across and its up (each a unit long, square), the way out of it. */
export const PLATE = (() => {
  const o = onGlass(0, 0) as unknown as V3;
  const across = sub(onGlass(1, 0) as unknown as V3, o);
  const up = sub(onGlass(0, 1) as unknown as V3, o);
  return { o, across, up, out: cross(across, up) };
})();
/** A place of the pane (its outline's reckoning) in the model's frame, so far off it (m, towards `side`: + its way out). */
export const plateAt = ([x, v]: P2, off = 0): V3 => [0, 1, 2].map((i) => PLATE.o[i]! + PLATE.across[i]! * x + PLATE.up[i]! * v + PLATE.out[i]! * off) as unknown as V3;

/** Whether a place of the pane is within its glass (its outline, even-odd). */
export function inGlass([x, y]: P2, glass: readonly P2[] = GLASS): boolean {
  let inside = false;
  for (let i = 0, j = glass.length - 1; i < glass.length; j = i++) {
    const [xi, yi] = glass[i]!;
    const [xj, yj] = glass[j]!;
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}
/**
 * Off the view, its arrow stands so far out from the view's middle towards the target, a share of the view's half (radians); in the view, the target's mark
 * shown as far out as this share of it.
 */
export const ARROW_AT = 0.45;
export const SEEN_TO = 0.92;
/** How wide its mark is to the eye, its ticks and all, a share of the view's half: so as big on the screen however wide the view (its words some 2 % of it). */
export const MARK_SHARE = 0.14;

/** Where a way from the eye (both in the model's frame) crosses the pane's plane, by its reckoning; none if it goes away from it. */
export function plateOf(eye: V3, way: V3): P2 | null {
  const facing = dot(way, PLATE.out);
  if (Math.abs(facing) < 1e-12) return null;
  const t = dot(sub(PLATE.o, eye), PLATE.out) / facing;
  if (t <= 0) return null;
  const q = sub([eye[0] + way[0] * t, eye[1] + way[1] * t, eye[2] + way[2] * t], PLATE.o);
  return [dot(q, PLATE.across), dot(q, PLATE.up)];
}

const unit = (v: V3): V3 => {
  const n = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
/** So far round from `a` towards `b` (both a unit long), radians; straight behind, towards `up`. */
function turned(a: V3, b: V3, by: number, up: V3): V3 {
  const along = dot(a, b);
  let side = sub(b, [a[0] * along, a[1] * along, a[2] * along]);
  if (Math.hypot(...side) < 1e-6) side = sub(up, [a[0] * dot(a, up), a[1] * dot(a, up), a[2] * dot(a, up)]);
  const n = unit(side);
  return [a[0] * Math.cos(by) + n[0] * Math.sin(by), a[1] * Math.cos(by) + n[1] * Math.sin(by), a[2] * Math.cos(by) + n[2] * Math.sin(by)];
}

/**
 * The target's mark, seen from `eye` looking along `look` with a view so wide (`half`: radians from its middle to its nearer edge), all in the jumper's
 * model frame: where its way crosses the glass while that is in the view (`arrow` none); else an arrow on the glass, out from the view's middle towards
 * the target, so it is always where one looks (`arrow` its way on the pane: radians, 0 across, a quarter turn up). None, if one looks at no glass there.
 */
export type Mark = { at: P2; arrow: number | null };
export function markOf(eye: V3, way: V3, look: V3, half: number): Mark | null {
  const [to, ahead] = [unit(way), unit(look)];
  const at = plateOf(eye, to);
  if (at && inGlass(at) && Math.acos(Math.min(1, Math.max(-1, dot(to, ahead)))) < half * SEEN_TO) return { at, arrow: null };
  // (Out from the view's middle towards it: where that crosses the glass, and the way it goes on there.)
  const up = PLATE.up;
  const [near, far] = [plateOf(eye, turned(ahead, to, half * ARROW_AT * 0.85, up)), plateOf(eye, turned(ahead, to, half * ARROW_AT, up))];
  if (!near || !far || !inGlass(far)) return null;
  return { at: far, arrow: Math.atan2(far[1] - near[1], far[0] - near[0]) };
}

/**
 * Where the body of the map's `id` is, and its radius (m; from the planet's middle, in its land's frame, as heavens.ts has them: the moons as the sky draws
 * them, so its mark is where one sees it); `radius` the planet's own. None, if the sky has it nowhere.
 */
export function targetOf(h: Heavens, id: string, radius: number): { at: V3; radius: number } | null {
  const scaled = (w: V3, k: number): V3 => [w[0] * k, w[1] * k, w[2] * k];
  if (id === h.home.id) return { at: [0, 0, 0], radius };
  if (id === h.sunId) return { at: scaled(h.sun, h.sunFar), radius: h.sunRadius * h.sunFar };
  if (h.giant?.id === id) return { at: h.giant.at, radius: h.giant.radius };
  const sun = h.suns.find((s) => s.id === id);
  if (sun) return { at: scaled(sun.way, sun.far), radius: sun.radius * sun.far };
  const planet = h.planets.find((p) => p.id === id);
  if (planet) return { at: scaled(planet.way, planet.far), radius: planet.radius };
  const moon = [...h.moons, ...h.planets.flatMap((p) => p.moons)].find((m) => m.id === id);
  return moon ? { at: moon.at, radius: moon.radius } : null;
}

/**
 * The same of a row of the nav (navList.ts): a body, or the gate: where it stands (`gate`: its middle, m from the planet's middle) on the page's own world, else
 * its world (`gateWorld`, its map's id), seen from another.
 */
export const rowAt = (h: Heavens, id: string, radius: number, gate: V3 | null, gateWorld: string): { at: V3; radius: number } | null =>
  id !== GATE_ROW ? targetOf(h, id, radius) : gate ? { at: gate, radius: 0 } : targetOf(h, gateWorld, radius);
/** How far it is from a place (m): to its ground, the page's own world's as high as it is under that place (`under`: m over it), another's its radius off. */
export const farTo = (b: { at: V3; radius: number }, from: V3, under: number): number =>
  b.radius > 0 && Math.hypot(...b.at) === 0 ? Math.max(0, under) : Math.max(0, Math.hypot(...sub(b.at, from)) - b.radius);

/** How far, said: metres, kilometres, then as far as light goes (lightWords.ts). */
export const farWords = (m: number): string => (m < 10_000 ? `${Math.round(m).toLocaleString('en')} m` : lightWords(m));
/** How long, said: seconds, minutes, hours, days. */
export function soonWords(s: number): string {
  if (s < 60) return `${Math.max(1, Math.round(s))} s`;
  if (s < 3600) return `${Math.round(s / 60)} min`;
  if (s < 86_400) return `${Math.floor(s / 3600)} h ${Math.round((s % 3600) / 60)} min`;
  return `${Math.round(s / 86_400)} d`;
}
/** The mark's words, on two lines: its name; how far, and at so fast a closing (m/s) how long, nothing of how long while one is not closing on it. */
export const markWords = (name: string, far: number, closing: number): [string, string] => [name, `${farWords(far)}${closing > 1 ? ` · ${soonWords(far / closing)}` : ''}`];
