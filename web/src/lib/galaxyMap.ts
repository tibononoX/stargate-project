// The galaxy map's workings (the owner's request, 2026-12-07: "a galaxy map that only shows the systems you know (in the
// address book) ... select a system, see some info about it, then zoom into the system map ... smooth UX ... set destination"):
// the systems the address book shows, each where its address says (lib/galaxy/places.ts), the camera over the galaxy, the way
// down from it into a system's own map and back as one movement, what a system's card says. In light years from the galactic
// centre, Earth at x -26,700. Pure, tested (test/galaxyMap.test.ts); lib/glGalaxy.ts draws it, features/GalaxyMap.tsx is
// the page's part.
import { BIOME_LABELS, SURVIVAL_MESSAGES, VARIANT_LABELS, WEATHER_LABELS, gateTemperature, isSeasonal, seasonNow, SEASON_LABELS, skyClock, survival, variantOf, weatherAt, type SystemBodies, type Vec3 } from '@stargate/shared';
import type { Planet } from './api.ts';
import { GALAXY_RADIUS, apart } from './galaxy/system.ts';
import { addressPlace, chartReady } from './galaxy/places.ts';
import { worldOf } from './planetDetails.ts';
import { realmOf } from './realms.ts';
import { focal, project, viewOf, type Insets, type MapCamera, type Shown } from './starMap.ts';
import { systemRows, type CardRow } from './starMapCards.ts';
import { heatColor, type C3 } from './starMapLooks.ts';
import { isCanon, planetClock, searchAddresses, type AddressEntry } from './state.ts';

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a), 0, 1);
  return t * t * (3 - 2 * t);
};

// ------------------------------------------------------------------------------------------ the systems known

export type KnownSystem = {
  entry: AddressEntry;
  id: number;
  name: string;
  at: Vec3;
  /** How far from the planet we are on, light years. */
  far: number;
  /** Its star's colour, 0 to 1. */
  color: C3;
  /** Unreachable from here, or its gate is gone. */
  shut: boolean;
};

const colors = new WeakMap<Planet, C3>();
/** The colour of a planet's sun, as it is drawn. */
export function starColor(planet: Planet): C3 {
  let c = colors.get(planet);
  if (!c) {
    const { star } = worldOf(planet).system;
    const { r, g, b } = heatColor(star.temperature || 9000);
    c = [r / 255, g / 255, b / 255];
    colors.set(planet, c);
  }
  return c;
}

/** Each planet's place and star worked out in the background, a few milliseconds at a time, so the map opens at once; stops when told. */
export function prepareSystems(planets: readonly Planet[], after: number): () => void {
  let next = 0;
  let timer: ReturnType<typeof setTimeout>;
  const work = () => {
    const from = performance.now();
    while (next < planets.length && performance.now() - from < 4) {
      const planet = planets[next++]!;
      addressPlace(planet.address);
      starColor(planet);
    }
    if (next < planets.length) timer = setTimeout(work, 30);
  };
  // (Their places, once the gate system is calibrated.)
  const start = () => {
    if (chartReady()) work();
    else timer = setTimeout(start, 200);
  };
  timer = setTimeout(start, after);
  return () => clearTimeout(timer);
}

/** The address book's entries as systems on the map, the nearest first (the one we are in before all). */
export function knownSystems(entries: readonly AddressEntry[]): KnownSystem[] {
  const here = entries.find((e) => e.kind === 'self');
  const from = (here && addressPlace(here.planet.address)) ?? null;
  return entries
    .flatMap((entry): KnownSystem[] => {
      const { planet } = entry;
      const at = addressPlace(planet.address);
      return at ? [{ entry, id: planet.id, name: planet.name, at: [...at], far: from ? apart(at, from) : 0, color: starColor(planet), shut: entry.kind === 'unreachable' || planet.gone }] : [];
    })
    .sort((a, b) => Number(b.entry.kind === 'self') - Number(a.entry.kind === 'self') || a.far - b.far);
}

/** The systems a search keeps (the address book's own search: a name, or an address). */
export function searched(systems: readonly KnownSystem[], query: string): KnownSystem[] {
  if (!query.trim()) return [...systems];
  const found = new Set(searchAddresses(systems.map((s) => s.entry), query));
  return systems.filter((s) => found.has(s.entry));
}

/** A distance across the galaxy, to three figures: "300 light years", "12,400 light years". */
export const lightYears = (ly: number) => `${(ly < 10 ? Number(ly.toFixed(1)) : Number(Math.round(ly).toPrecision(3))).toLocaleString('en')} light years`;
export const shortLightYears = (ly: number) => lightYears(ly).replace('light years', 'ly');

// ------------------------------------------------------------------------------------------ what a system's card says

/** A system's card: what its gate's world is and is like right now, its sun, how far it is and how one gets there. */
export function systemCard(system: KnownSystem, map: SystemBodies, now: number): { kind: string; rows: CardRow[] } {
  const { entry, far } = system;
  const { planet } = entry;
  const { env } = map;
  const rows: CardRow[] = [];
  const row = (label: string, value: string) => rows.push({ label, value });
  if (entry.kind !== 'self') row('Distance', lightYears(far));
  if (planet.gone) row('Gate', `Gone. ${planet.goneWhy ?? 'Dialling it fails.'}`);
  else if (entry.kind === 'oneWay') row('Route', 'One-way: no dialling back from there');
  else if (entry.kind === 'unreachable') row('Route', 'None from here: your point of origin is in its address');
  // (Earth's land is never drawn: its gate is at Stargate Command.)
  if (planet.alarm) row('World', 'Earth, the gate deep under Cheyenne Mountain');
  else {
    const season = isSeasonal(env.biome) ? seasonNow(env, planet.seed, now) : null;
    const look = isSeasonal(env.biome) ? (season ? SEASON_LABELS[season].toLowerCase() : null) : VARIANT_LABELS[variantOf(env, planet.seed)].toLowerCase();
    row('World', `${BIOME_LABELS[env.biome].replace(/ \(.*\)$/, '')}${look ? `, ${look}` : ''}; ${Math.round(gateTemperature(env))} °C at the gate`);
    const clock = skyClock(env, planet.seed, now);
    const weather = WEATHER_LABELS[weatherAt(env, planet.seed, now).kind].toLowerCase();
    row('There now', `${planetClock(clock.hour)}, ${realmOf(env) ? `${weather} above` : weather}`);
  }
  const problems = planet.alarm ? [] : survival(env, map.system.planet.gravity);
  row('People', problems.length === 0 ? 'Can live there unprotected' : `Need a suit: ${SURVIVAL_MESSAGES[problems[0]!]}${problems.length > 1 ? ` and ${problems.length - 1} more` : ''}`);
  rows.push(...systemRows(map.system).filter((r) => r.label === 'Star' || r.label === 'Stars' || r.label === 'Companion'));
  const planets = map.bodies.filter((b) => b.role === 'planet').length;
  const moons = map.bodies.filter((b) => b.role === 'moon').length;
  row('Planets', `${planets}${moons ? `, with ${moons} big moon${moons > 1 ? 's' : ''}` : ''}`);
  return { kind: entry.kind === 'self' ? 'You are here' : isCanon(planet) ? 'A world of the series' : planet.hidden ? 'A hidden world you found' : "A player's planet", rows };
}

// ------------------------------------------------------------------------------------------ the camera

/** The whole galaxy seen from Earth's side, Earth in front: always, so one learns where things are. */
export const HOME_YAW = Math.PI;
/** How near and how far it looks, light years. */
export const NEAREST = 110;
/** How far round the centre the stars are worth showing. */
const EDGE = 46_000;

/** The whole galaxy in the room there is: nearly from above in a tall box, lower in a wide one. */
export function homeCamera(width: number, height: number, insets: Insets): { camera: MapCamera; center: { x: number; y: number } } {
  const room = { w: Math.max(40, width - insets.left - insets.right), h: Math.max(40, height - insets.top - insets.bottom) };
  const pitch = clamp(Math.asin(clamp((1.04 * room.h) / room.w, 0.5, 0.95)), 0.72, 1.25);
  const box = (distance: number) => {
    const view = viewOf({ target: [0, 0, 0], yaw: HOME_YAW, pitch, distance }, width, height, { x: 0, y: 0 });
    const points = Array.from({ length: 48 }, (_, k) => project(view, [EDGE * Math.cos((k / 24) * Math.PI), EDGE * Math.sin((k / 24) * Math.PI), 0]));
    if (points.some((p) => p.depth < distance * 0.05)) return null;
    const [xs, ys] = [points.map((p) => p.x), points.map((p) => p.y)];
    return { x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) };
  };
  let [lo, hi] = [EDGE, EDGE * 40];
  for (let i = 0; i < 36; i++) {
    const mid = Math.sqrt(lo * hi);
    const b = box(mid);
    if (b && b.x1 - b.x0 <= room.w && b.y1 - b.y0 <= room.h) hi = mid;
    else lo = mid;
  }
  const b = box(hi)!;
  return { camera: { target: [0, 0, 0], yaw: HOME_YAW, pitch, distance: hi }, center: { x: insets.left + room.w / 2 - (b.x0 + b.x1) / 2, y: insets.top + room.h / 2 - (b.y0 + b.y1) / 2 } };
}

/** What the camera looks at, held in the galaxy: the farther back it is, the nearer the centre (the whole galaxy: the centre itself). */
export function heldTarget(target: Vec3, distance: number, home: number): Vec3 {
  const most = GALAXY_RADIUS * (1 - smooth(0.45, 1, distance / home));
  const far = Math.hypot(target[0], target[1]);
  const k = far > most ? most / far : 1;
  const high = 9000 * Math.min(1, most / 20_000);
  return [target[0] * k, target[1] * k, clamp(target[2], -high, high)];
}

/** What is looked at once the camera is `by` times as far, what is at `pivot` staying where it is on the screen. */
export const zoomedTarget = (target: Vec3, pivot: Vec3, by: number): Vec3 => [pivot[0] + (target[0] - pivot[0]) * by, pivot[1] + (target[1] - pivot[1]) * by, pivot[2] + (target[2] - pivot[2]) * by];

/** The place in the galaxy's plane (at that height) under a point of the screen; null over its horizon, or too far. */
export function planeUnder(view: ReturnType<typeof viewOf>, x: number, y: number, height = 0): Vec3 | null {
  const [a, b] = [(x - view.cx) / view.f, (view.cy - y) / view.f];
  const way = [0, 1, 2].map((i) => view.right[i]! * a + view.up[i]! * b - view.back[i]!) as Vec3;
  const t = (height - view.eye[2]) / way[2];
  if (!(t > 0)) return null;
  const at: Vec3 = [view.eye[0] + way[0] * t, view.eye[1] + way[1] * t, height];
  return Math.hypot(at[0], at[1]) < GALAXY_RADIUS * 1.15 ? at : null;
}

/** What the camera must look at for `pivot` to be at that point of the screen: moved along the galaxy's plane; as it was, if there is no such way. */
export function keptUnder(camera: MapCamera, width: number, height: number, center: { x: number; y: number }, pivot: Vec3, at: { x: number; y: number }): Vec3 {
  const under = planeUnder(viewOf(camera, width, height, center), at.x, at.y, pivot[2]);
  if (!under) return camera.target;
  const [x, y] = [pivot[0] - under[0], pivot[1] - under[1]];
  return Math.hypot(x, y) < 1.5 * camera.distance ? [camera.target[0] + x, camera.target[1] + y, camera.target[2]] : camera.target;
}

/** How far back the camera stands once a system is picked: nearer if it was far, the way from here to it (`far`) in the room there is. */
export const pickDistance = (from: number, far: number, width: number, height: number, insets: Insets) =>
  Math.min(from, Math.max(2600, (far * focal(height)) / (0.42 * Math.max(60, Math.min(width - insets.left - insets.right, 1.4 * (height - insets.top - insets.bottom))))));

/** The system under the pointer, or -1: the nearest within `slack` px; among close ones, the one that matters (`main`: where we are, what is picked, the destination). */
export function systemUnder(shown: readonly Shown[], x: number, y: number, slack: number, main: (index: number) => boolean): number {
  let best = -1;
  let least = Infinity;
  shown.forEach((s, i) => {
    if (s.show < 0.5 || s.depth <= 0) return;
    const off = Math.hypot(s.x - x, s.y - y) - s.r;
    if (off > slack) return;
    const score = off - (main(i) ? 7 : 0);
    if (score < least) [least, best] = [score, i];
  });
  return best;
}

/** The system an arrow key goes to: the nearest that way on the screen, or -1. */
export function toward(shown: readonly Shown[], from: number, dx: number, dy: number): number {
  const at = shown[from];
  if (!at) return -1;
  let best = -1;
  let least = Infinity;
  shown.forEach((s, i) => {
    if (i === from || s.show < 0.5 || s.depth <= 0) return;
    const [x, y] = [s.x - at.x, s.y - at.y];
    const along = x * dx + y * dy;
    const off = Math.abs(x * dy - y * dx);
    if (along < 1 || off > along * 1.2) return;
    const score = along + 2 * off;
    if (score < least) [least, best] = [score, i];
  });
  return best;
}

/** A round length for the scale under the map, at so many px a light year. */
export function scaleBar(px: number): { ly: number; width: number } {
  const most = 92 / px;
  const ten = 10 ** Math.floor(Math.log10(most));
  const ly = [5, 2, 1].map((k) => k * ten).find((v) => v <= most)!;
  return { ly, width: ly * px };
}

// ------------------------------------------------------------------------------------------ into a system and back

/** How long the way down takes, and the way back up, ms. */
export const DIVE_MS = 1500;
export const CLIMB_MS = 1250;
/** How near the galaxy's camera ends up, light years: among the next stars. */
const DEEP = 0.4;
/** How small the system starts, against how it is shown in the end. */
const SMALL = 70;

/** A system's map as it is shown at one end of the way: its camera, where its middle is on the screen, its scale, its moment. */
export type SystemShot = { camera: MapCamera; center: { x: number; y: number }; truth: number; now: number };

/**
 * The way from the galaxy (`u` 0) down into a system (1), or back: the galaxy's camera falls to the system's star, the next
 * stars streaming by; past halfway the system opens out of that star, the galaxy fading round it. One movement either way:
 * turned back halfway, it goes back along the same way.
 */
export function diveAt(u: number, from: { camera: MapCamera; center: { x: number; y: number } }, at: Vec3, to: SystemShot) {
  const t = clamp(u, 0, 1);
  // (Slow off, fast through the void, slow in.)
  const s = t * t * (3 - 2 * t);
  const down = clamp(s / 0.74, 0, 1);
  const distance = from.camera.distance * Math.pow(DEEP / from.camera.distance, down);
  const left = clamp((distance - DEEP) / (from.camera.distance - DEEP), 0, 1);
  const mix = (a: number, b: number) => a + (b - a) * s;
  const pitch = mix(from.camera.pitch, to.camera.pitch);
  // (A little turn on the way; the system turns with it, and ends as its own map shows it.)
  const turn = 0.5 * s;
  const open = clamp((s - 0.46) / 0.54, 0, 1);
  return {
    galaxy: { target: zoomedTarget(from.camera.target, at, left), yaw: from.camera.yaw + turn, pitch, distance } as MapCamera,
    system: { ...to.camera, yaw: to.camera.yaw + turn - 0.5, pitch, distance: to.camera.distance * Math.pow(SMALL, 1 - open) } as MapCamera,
    center: { x: mix(from.center.x, to.center.x), y: mix(from.center.y, to.center.y) },
    /** How much shows: the galaxy, the system's star in place of its mark, its planets and orbits, the sky round it. */
    galaxyShow: 1 - smooth(0.56, 0.86, s),
    star: smooth(0.42, 0.5, s),
    appear: smooth(0.56, 0.86, s),
    sky: smooth(0.3, 0.8, s),
    /** The mark of the system gone to: growing into its star, then giving way to it once it is there. */
    mark: smooth(0, 0.44, s),
    markShow: 1 - smooth(0.5, 0.6, s),
  };
}
