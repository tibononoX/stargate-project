// The aurora's colours and its strength through time (weather plan, phase 3: aurorae redone). Its light is the air's
// own, as on Earth: oxygen's green line (557.7 nm) brightest low down, about 100 to 150 km up; oxygen's deep red line
// (630 nm) above 200 km, faint; nitrogen's purple-pink fringe along the lower edge in strong displays. A world of
// nitrogen with little oxygen glows blue-violet and pink; one of carbon dioxide a weak orange-red. Its strength comes
// and goes with its star's space weather (shared system.ts), its oval by the planet's field and size. Pure.
import { normalizedGases, seededRandom, spaceWeather, type Environment, type PlanetBody, type Rgb, type StarSystem } from '@stargate/shared';
import { parseColor } from './glPath.ts';

/** The aurora's colours (CSS): its lower edge, its body, its top. */
export type AuroraLook = { low: string; main: string; top: string };

/**
 * The colours of an air's aurora. On a gas giant's moon the hydrogen its giant's magnetosphere rains on it glows too,
 * pink (its red and blue lines): the air's own colours, pinker.
 */
export function auroraColors(env: Environment, giantsMoon = false): AuroraLook {
  const own = airColors(env);
  if (!giantsMoon) return own;
  const pinker = (css: string, t: number) => {
    const [r, g, b] = parseColor(css);
    const ch = (v: number, to: number) => Math.round(255 * v + (to - 255 * v) * t);
    return `rgb(${ch(r, HYDROGEN.r)}, ${ch(g, HYDROGEN.g)}, ${ch(b, HYDROGEN.b)})`;
  };
  return { low: pinker(own.low, 0.5), main: pinker(own.main, 0.28), top: pinker(own.top, 0.6) };
}

/** Hydrogen's glow: a gas giant's own aurorae (lib/glGiant.ts). */
export const HYDROGEN: Rgb = { r: 255, g: 92, b: 158 };

function airColors(env: Environment): AuroraLook {
  const x = normalizedGases(env.atmosphere);
  const o = x.o2 / Math.max(1e-6, x.o2 + x.n2 * 0.25 + x.co2 * 0.5);
  // As photographed: vivid green, the tops violet-magenta (oxygen's red with nitrogen's blue), a pink fringe.
  if (o > 0.4) return { low: 'rgb(255, 80, 190)', main: 'rgb(60, 255, 150)', top: 'rgb(190, 70, 230)' };
  if (x.co2 > 0.5) return { low: 'rgb(255, 120, 80)', main: 'rgb(255, 140, 90)', top: 'rgb(200, 60, 50)' };
  return { low: 'rgb(255, 110, 200)', main: 'rgb(140, 120, 255)', top: 'rgb(230, 100, 220)' };
}

/**
 * The aurora's strength at `now` (server time, ms), 0 to 1: the planet's space weather (shared system.ts
 * `spaceWeather`: its star's storms, as often as the star's activity and cycle say, mostly minor, great ones rare).
 */
export function auroraActivity(system: StarSystem, seed: number, now: number): number {
  return spaceWeather(system, seed, now);
}

/** A breakup's slot (ms): one may start in each. */
const BREAKUP_SLOT = 240_000;

/**
 * How hard the aurora dances at `now` (server time, ms), 0 to 1: in an active display, now and then a breakup (a
 * substorm's onset): it brightens within seconds and its folds and rays race and swirl, then calms over a minute or
 * two. Seeded, the same for every player; rarer and weaker the quieter the night (none below an activity of 0.3).
 */
export function auroraDance(seed: number, now: number, activity: number): number {
  const a = Math.min(1, Math.max(0, activity));
  if (a < 0.3) return 0;
  const slot = Math.floor(now / BREAKUP_SLOT);
  let dance = 0;
  for (let s = slot - 1; s <= slot; s++) {
    const random = seededRandom(Math.imul(seed, 2246822519) ^ Math.imul(s, 3266489917), 92);
    if (random() > 0.15 + 0.5 * (a - 0.3)) continue;
    const start = (s + random() * 0.8) * BREAKUP_SLOT;
    const dt = (now - start) / 1000;
    if (dt < 0) continue;
    // Up in about ten seconds, down over a minute or two.
    const rise = 1 - Math.exp(-dt / 4);
    const fall = Math.exp(-dt / (50 + 70 * random()));
    dance = Math.max(dance, (0.5 + 0.5 * a) * rise * fall * 1.6);
  }
  return Math.min(1, dance);
}

/** Earth's oval when quiet (degrees): the default for a body that has none given. */
const EARTH_OVAL = { equatorward: 64, poleward: 74 };
export const PLANET_RADIUS = 6371;

/** How far a storm pushes the oval's edges towards the equator: the magnetopause pressed in (field lines from nearer in). */
const squeeze = (latitude: number, by: number) => {
  const colat = ((90 - latitude) * Math.PI) / 180;
  const L = 1 / Math.sin(colat) ** 2;
  return 90 - (Math.asin(Math.sqrt(1 / Math.max(1.02, L * by))) * 180) / Math.PI;
};

export type AuroraOval = { near: number; width: number; radius: number; top: number; planet: number };

/**
 * The auroral oval seen from the gate, as lib/glAurora.ts draws it: a ring round the magnetic pole whose nearest
 * curtain is `near` km in front of the gate (negative: the gate is under the oval, its first curtains behind and
 * overhead), the band `width` km deep beyond it, the curtains' tops `top` km up (their feet are about 100 km up), on a
 * planet `planet` km in radius. None (null) on a world with no magnetic field.
 *
 * The oval is the planet's own (shared system.ts: by its field and its star's wind; Earth's 64° to 74° when quiet), a
 * storm pressing it towards the equator (Earth's equatorward edge to about 50°); a degree of latitude is the planet's
 * own size. The view faces the equator, so a real oval would mostly hang behind the viewer: it is put in front instead,
 * as far off as the gate is from it. Far from it, a low band along the horizon (the planet's curve hides its feet, then
 * all but its red tops); near it, an arc; under it, curtains across the zenith, their rays meeting overhead. A gas
 * giant's moon is in its giant's magnetosphere, whose particles rain on it everywhere: by its strength alone.
 */
export function auroraOval(activity: number, latitude: number, giant = false, body?: Pick<PlanetBody, 'oval' | 'radiusKm'>): AuroraOval | null {
  const a = Math.min(1, Math.max(0, activity));
  const top = 230 + 300 * a;
  const planet = body?.radiusKm ?? PLANET_RADIUS;
  const degree = (planet * Math.PI) / 180;
  if (giant) return { near: 420 - 470 * a, width: 300 + 700 * a, radius: 3000, top, planet };
  const oval = body ? body.oval : EARTH_OVAL;
  if (!oval) return null;
  const lat = Math.abs(latitude);
  const edge = squeeze(oval.equatorward, 1 - 0.54 * a);
  const poleward = squeeze(oval.poleward, 1 - 0.2 * a);
  // Beyond the oval towards the pole, the same as short of it (the band then lies towards the equator: in front).
  // (Never capped nearer than it is: a cap of 2,400 km put a storm's tops, seen from 2,600 km, over every gate.)
  const near = lat > poleward ? (lat - poleward) * degree : (edge - lat) * degree;
  // The ring's radius is its edge's distance from the magnetic pole: wide, gentle arcs.
  return { near, width: Math.max(1, poleward - edge) * degree, radius: (90 - edge) * degree, top, planet };
}

/**
 * The curtains' distances in front of the gate (km, negative behind), at most five, within the oval's band: round the
 * gate when it is under the oval (one overhead, others behind and ahead: an aurora all over the sky), else from the
 * band's near edge (the bright arcs crowd there), more thinly beyond.
 */
export function auroraCurtains(oval: { near: number; width: number }): number[] {
  const { near, width } = oval;
  const inside = near < 0 && near + width > 0;
  const steps = inside ? [40, -230, 300, 640, -560] : [0, 150, 360, 680, 1100].map((v) => near + v);
  const out: number[] = [];
  for (const d of steps) {
    const v = Math.min(near + width, Math.max(near, d));
    if (out.every((o) => Math.abs(o - v) > 60)) out.push(v);
  }
  return out;
}

/** How far in front of the gate the nearest curtain hangs, km (negative: behind, the gate under the oval). */
export const auroraDistance = (activity: number, latitude: number, giant = false, body?: Pick<PlanetBody, 'oval' | 'radiusKm'>) => auroraOval(activity, latitude, giant, body)?.near ?? Infinity;

/**
 * The height over the ground (km) of the line of sight at `elevation` degrees, `distance` km away along the ground:
 * it climbs with its slope, and more as the planet's surface curves away under it.
 */
export function sightHeight(elevation: number, distance: number, planet = PLANET_RADIUS): number {
  return Math.tan((elevation * Math.PI) / 180) * distance + (distance * distance) / (2 * planet);
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/**
 * How much the aurora lights the land, in full Moons (a full Moon high up = 1; lib/atmosphere.ts adds it as it adds
 * moonlight). Real aurorae light the ground about as a quarter to a full Moon when bright and overhead (snow turns
 * green under them), a quiet arc low on the horizon next to nothing. By its strength (as lib/glAurora.ts draws it,
 * a breakup brighter still) and by how much of the sky it fills: all of it overhead, less the farther off it hangs,
 * none once its tops sink behind the planet's curve.
 */
export function auroraGlow(oval: AuroraOval, activity: number, dance = 0): number {
  const bright = 0.12 * (0.8 + 1.4 * clamp01(activity)) * (1 + 1.2 * clamp01(dance));
  const place = oval.near <= 0 ? 1 : 1 / (1 + (oval.near / 350) ** 1.6);
  const horizon = Math.sqrt(2 * oval.planet * oval.top);
  return bright * place * clamp01((horizon - oval.near) / (0.3 * horizon));
}

/** The colour of the aurora's light on the land: its body's, with a little of its tops'. */
export function auroraLightColor(look: AuroraLook): Rgb {
  const main = parseColor(look.main);
  const top = parseColor(look.top);
  const mix = (c: 0 | 1 | 2) => Math.round(255 * (0.82 * main[c]! + 0.18 * top[c]!));
  return { r: mix(0), g: mix(1), b: mix(2) };
}

