// The jumper's target marked on its windshield (docs/jumper-plan/13-nav.md phase 2; the owner, 2026-12-14: "Setting target will mark the destination on a
// projected, collimated HUD like Elite dangerous does (so only the glass can display it) so the player can see where the destination is and steer towwards
// it"): collimated, as at infinity, its mark lies where the way to the target from the pilot's eye crosses the windshield's pane (ships/jumper.ts onGlass,
// the pane flat), so that it sits on the target however one's head is; only where the glass is (windshield.ts GLASS), the frame hiding it. Off the glass,
// an arrow on it by its edge, the way to turn. Its words: how far, and at the speed one closes on it how long. Pure, tested (test/jumperNav.test.ts).
import { onGlass } from '../ships/jumper.ts';
import { GLASS } from '../ships/windshield.ts';
import type { Heavens } from './heavens.ts';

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
/** The middle of the glass (its outline's mean). */
export const GLASS_MIDDLE: P2 = [GLASS.reduce((s, p) => s + p[0], 0) / GLASS.length, GLASS.reduce((s, p) => s + p[1], 0) / GLASS.length];
/** The arrow stands so far out from the middle towards the glass's edge (a share of the way). */
export const ARROW_OUT = 0.84;

/** Where a way from the eye (both in the model's frame) crosses the pane's plane, by its reckoning; none if it goes away from it. */
export function plateOf(eye: V3, way: V3): P2 | null {
  const facing = dot(way, PLATE.out);
  if (Math.abs(facing) < 1e-12) return null;
  const t = dot(sub(PLATE.o, eye), PLATE.out) / facing;
  if (t <= 0) return null;
  const q = sub([eye[0] + way[0] * t, eye[1] + way[1] * t, eye[2] + way[2] * t], PLATE.o);
  return [dot(q, PLATE.across), dot(q, PLATE.up)];
}

/** The target's mark: where its way crosses the glass, seen through it (`arrow` none); else on the glass by its edge, `arrow` the way to turn (radians, on the pane: 0 across, a quarter turn up). */
export type Mark = { at: P2; arrow: number | null };
export function markOf(eye: V3, way: V3): Mark {
  const at = plateOf(eye, way);
  if (at && inGlass(at)) return { at, arrow: null };
  // (Which way along the pane: towards where it crosses its plane; behind, as its way leans across it.)
  const [dx, dy] = at ? [at[0] - GLASS_MIDDLE[0], at[1] - GLASS_MIDDLE[1]] : [dot(way, PLATE.across), dot(way, PLATE.up)];
  const turn = Math.atan2(dy, dx);
  // (Where that way meets the glass's edge from its middle, and so far out of the way there.)
  const [ux, uy] = [Math.cos(turn), Math.sin(turn)];
  let reach = Infinity;
  for (let i = 0, j = GLASS.length - 1; i < GLASS.length; j = i++) {
    const [ax, ay] = GLASS[j]!;
    const [bx, by] = GLASS[i]!;
    const [ex, ey] = [bx - ax, by - ay];
    const den = ux * ey - uy * ex;
    if (Math.abs(den) < 1e-12) continue;
    const [wx, wy] = [ax - GLASS_MIDDLE[0], ay - GLASS_MIDDLE[1]];
    const t = (wx * ey - wy * ex) / den;
    const s = (wx * uy - wy * ux) / den;
    if (t > 0 && s >= 0 && s <= 1) reach = Math.min(reach, t);
  }
  const r = (Number.isFinite(reach) ? reach : 0) * ARROW_OUT;
  return { at: [GLASS_MIDDLE[0] + ux * r, GLASS_MIDDLE[1] + uy * r], arrow: turn };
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

const AU_M = 1.495978707e11;
/** How far, said: metres, kilometres, then astronomical units. */
export function farWords(m: number): string {
  if (m < 10_000) return `${Math.round(m).toLocaleString('en')} m`;
  if (m < 0.01 * AU_M) return `${Math.round(m / 1000).toLocaleString('en')} km`;
  return `${(m / AU_M).toFixed(m < 10 * AU_M ? 2 : 1)} AU`;
}
/** How long, said: seconds, minutes, hours, days. */
export function soonWords(s: number): string {
  if (s < 60) return `${Math.max(1, Math.round(s))} s`;
  if (s < 3600) return `${Math.round(s / 60)} min`;
  if (s < 86_400) return `${Math.floor(s / 3600)} h ${Math.round((s % 3600) / 60)} min`;
  return `${Math.round(s / 86_400)} d`;
}
/** The mark's words, on two lines: its name; how far, and at so fast a closing (m/s) how long, nothing of how long while one is not closing on it. */
export const markWords = (name: string, far: number, closing: number): [string, string] => [name, `${farWords(far)}${closing > 1 ? ` · ${soonWords(far / closing)}` : ''}`];
