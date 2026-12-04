// A gas giant in the sky (the owner's request): some planets are moons of one. Rolled from the seed like the
// rest of the sky (its own random stream: nothing else about a planet changes), so every player sees the
// same giant, in the same place. A moon keeps one face to its giant, so the giant hangs still in the sky;
// the sun goes round, so the giant shows phases through the day: full at midnight, a thin crescent by noon.
// Pure: the web app draws it (web/src/features/GasGiant.tsx).
import { seededRandom, skyClock, skyTraits, westIsRight, type Environment } from './environment.js';

export const GIANT_KINDS = ['jovian', 'saturnian', 'ice', 'neptunian'] as const;
export type GiantKind = (typeof GIANT_KINDS)[number];

export const GIANT_LABELS: Record<GiantKind, string> = {
  jovian: 'Banded gas giant (like Jupiter)',
  saturnian: 'Ringed gas giant (like Saturn)',
  ice: 'Pale ice giant (like Uranus)',
  neptunian: 'Deep blue ice giant (like Neptune)',
};

/** The colours of each kind's cloud bands, and of its storm spot and rings (none: it has none). */
export const GIANT_COLORS: Record<GiantKind, { bands: string[]; spot: string | null; rings: string | null }> = {
  jovian: { bands: ['#e8d8bc', '#c99a6b', '#f1e6d0', '#b5764a', '#e3c9a0', '#a86a45', '#d8b88e'], spot: '#c0583a', rings: null },
  saturnian: { bands: ['#eadcb2', '#d9c48f', '#f0e4c0', '#cdb27a', '#e6d3a3', '#c9a96c'], spot: null, rings: '#d9c79c' },
  ice: { bands: ['#bfe6ea', '#b2dfe5', '#c9ecef', '#a9d8df'], spot: null, rings: '#cfe4e8' },
  neptunian: { bands: ['#4a78d8', '#3a63c2', '#5b8ae6', '#2f54ad', '#4f80dc'], spot: '#1f3a80', rings: null },
};

/** How often a planet is a giant's moon. */
export const GIANT_ODDS = 0.2;

/**
 * How close the planet orbits its giant: far (it looks like a big moon), close (a good part of the sky), or very
 * close (it fills much of the sky, rising from behind the hills).
 */
export const GIANT_ORBITS = ['far', 'close', 'very close'] as const;
export type GiantOrbit = (typeof GIANT_ORBITS)[number];

export const GIANT_ORBIT_LABELS: Record<GiantOrbit, string> = {
  far: 'far: as big as a large moon',
  close: 'close: a good part of the sky',
  'very close': 'very close: it fills much of the sky',
};

/** Its radius in the sky (px on a full-size screen) by orbit, and how often each is rolled. */
const ORBIT_SIZES: Record<GiantOrbit, { size: [number, number]; odds: number }> = {
  far: { size: [45, 120], odds: 0.5 },
  close: { size: [120, 280], odds: 0.3 },
  'very close': { size: [280, 620], odds: 0.2 },
};

export type GasGiant = {
  kind: GiantKind;
  orbit: GiantOrbit;
  /** Its radius in the sky, px on a full-size screen (the sky above the horizon is about 500 px tall). */
  size: number;
  /** Where it hangs: altitude in degrees, and across the sky as a body's `across` (its rightward part, -1 left to 1 right). */
  altitude: number;
  across: number;
  /** The tilt of its bands and rings on the screen, degrees. */
  tilt: number;
  /** Its cloud bands, top to bottom, in units of its radius (-1 to 1): where each starts, and its colour. */
  bands: { from: number; color: string }[];
  /** A storm: centre (units of the radius) and size, or none. */
  spot: { x: number; y: number; w: number; h: number } | null;
  /** Its rings: inner and outer radius (units of its radius) and how open they look (minor / major axis). */
  rings: { inner: number; outer: number; open: number } | null;
};

/** The giant this planet orbits, or null (most planets). */
export function gasGiant(seed: number): GasGiant | null {
  const random = seededRandom(seed, 72);
  if (random() >= GIANT_ODDS) return null;
  const kind = GIANT_KINDS[Math.floor(random() * GIANT_KINDS.length)]!;
  const colors = GIANT_COLORS[kind];
  const bands: GasGiant['bands'] = [];
  // Narrow and wide bands, more of them on a banded giant than on a smooth ice giant.
  const count = kind === 'ice' ? 4 : kind === 'neptunian' ? 7 : 11;
  let at = -1;
  for (let i = 0; i < count && at < 1; i++) {
    bands.push({ from: at, color: colors.bands[Math.floor(random() * colors.bands.length)]! });
    at += (2 / count) * (0.5 + random());
  }
  const ringed = kind === 'saturnian' || (kind === 'ice' && random() < 0.6);
  const roll = random();
  const orbit: GiantOrbit = roll < ORBIT_SIZES.far.odds ? 'far' : roll < ORBIT_SIZES.far.odds + ORBIT_SIZES.close.odds ? 'close' : 'very close';
  const [lo, hi] = ORBIT_SIZES[orbit].size;
  const size = lo + random() * (hi - lo);
  return {
    kind,
    orbit,
    size,
    // A small giant hangs well above the hills; a huge one has its centre low, rising from behind them.
    altitude: orbit === 'very close' ? 4 + random() * 22 : orbit === 'close' ? 10 + random() * 30 : 16 + random() * 38,
    across: (random() * 2 - 1) * 0.75,
    tilt: (random() * 2 - 1) * (kind === 'ice' ? 60 : 22),
    bands,
    spot: colors.spot ? { x: (random() - 0.5) * 0.8, y: 0.2 + random() * 0.3, w: 0.16 + random() * 0.12, h: 0.08 + random() * 0.05 } : null,
    rings: ringed ? (kind === 'saturnian' ? { inner: 1.25, outer: 2.1 + random() * 0.3, open: 0.18 + random() * 0.22 } : { inner: 1.5, outer: 1.75, open: 0.12 + random() * 0.3 }) : null,
  };
}

/** The giant's overall colour (its bands averaged by their height), 0-255: the colour of the light it casts. */
export function giantColor(giant: GasGiant): { r: number; g: number; b: number } {
  const sum = { r: 0, g: 0, b: 0 };
  let total = 0;
  giant.bands.forEach((band, i) => {
    const to = Math.min(1, giant.bands[i + 1]?.from ?? 1);
    const w = Math.max(0, to - band.from);
    const n = parseInt(band.color.slice(1), 16);
    sum.r += ((n >> 16) & 255) * w;
    sum.g += ((n >> 8) & 255) * w;
    sum.b += (n & 255) * w;
    total += w;
  });
  return total > 0 ? { r: sum.r / total, g: sum.g / total, b: sum.b / total } : { r: 200, g: 200, b: 200 };
}

type Vec = [number, number, number];

/** The sun's direction, in the frame the sky is drawn in: x to the right (west in the north, east in the south), y up, z ahead (the meridian, towards the equator). */
function sunVector(env: Environment, seed: number, now: number): Vec {
  const clock = skyClock(env, seed, now);
  const hour = (clock.phase - 0.5) * 2 * Math.PI;
  const decl = (skyTraits(seed, env.moons).declination * Math.PI) / 180;
  const lat = (env.day.latitude * Math.PI) / 180;
  const up = Math.sin(lat) * Math.sin(decl) + Math.cos(lat) * Math.cos(decl) * Math.cos(hour);
  const north = Math.cos(lat) * Math.sin(decl) - Math.sin(lat) * Math.cos(decl) * Math.cos(hour);
  // The gate looks towards the equator: south in the north, north in the south.
  return [Math.cos(decl) * Math.sin(hour) * westIsRight(env.day.latitude), up, lat >= 0 ? -north : north];
}

/** The giant's direction in the same frame (`across` is its rightward part, as a body's: `Body.across`). */
function giantVector(giant: GasGiant): Vec {
  const alt = (giant.altitude * Math.PI) / 180;
  const up = Math.sin(alt);
  // Drawn where its `across` says; never more to the right than its altitude leaves room for.
  const right = Math.max(-Math.cos(alt), Math.min(Math.cos(alt), giant.across));
  return [right, up, Math.sqrt(Math.max(0, 1 - right * right - up * up))];
}

/**
 * How the giant is lit at `now`: the lit fraction of its disc (0 new, 1 full), and the direction of the sun
 * from it on the screen (radians, 0 to the right, y down), which its lit side faces.
 */
export function giantPhase(giant: GasGiant, env: Environment, seed: number, now: number): { lit: number; toward: number } {
  const s = sunVector(env, seed, now);
  const g = giantVector(giant);
  const cos = s[0] * g[0] + s[1] * g[1] + s[2] * g[2];
  return { lit: (1 - cos) / 2, toward: Math.atan2(-(s[1] - g[1]), s[0] - g[0]) };
}
