// A gas giant in the sky (the owner's request): some planets are moons of one. Rolled from the seed like the
// rest of the sky (its own random stream: nothing else about a planet changes), so every player sees the
// same giant, in the same place at the same moment. How it moves depends on the orbit (`motion`): a moon
// close to its giant is tidally locked (as Earth's Moon is to Earth: its day is its orbit), so the giant
// hangs in the sky, swaying a few degrees each day as the orbit, a little oval, speeds and slows it
// (libration); a moon farther out may turn on its own, and its giant rises and sets, a little later each day
// than the day before. The sun goes round, so the giant shows phases: full when it is opposite the sun.
// Pure: the web app draws it (web/src/features/GasGiant.tsx).
import { bodyAt, seededRandom, skyClock, skyTraits, westIsRight, type Environment } from './environment.js';

export const GIANT_KINDS = ['jovian', 'saturnian', 'ice', 'neptunian'] as const;
export type GiantKind = (typeof GIANT_KINDS)[number];

export const GIANT_LABELS: Record<GiantKind, string> = {
  jovian: 'Banded gas giant (like Jupiter)',
  saturnian: 'Ringed gas giant (like Saturn)',
  ice: 'Pale ice giant (like Uranus)',
  neptunian: 'Deep blue ice giant (like Neptune)',
};

/** The colours of each kind's cloud bands, and of its storm spot and rings (none: it has none). */
export const GIANT_COLORS: Record<GiantKind, { bands: string[]; spot: string | null }> = {
  jovian: { bands: ['#e8d8bc', '#c99a6b', '#f1e6d0', '#b5764a', '#e3c9a0', '#a86a45', '#d8b88e'], spot: '#c0583a' },
  saturnian: { bands: ['#eadcb2', '#d9c48f', '#f0e4c0', '#cdb27a', '#e6d3a3', '#c9a96c'], spot: null },
  ice: { bands: ['#bfe6ea', '#b2dfe5', '#c9ecef', '#a9d8df'], spot: null },
  neptunian: { bands: ['#4a78d8', '#3a63c2', '#5b8ae6', '#2f54ad', '#4f80dc'], spot: '#1f3a80' },
};

/**
 * The colour of each ring material in sunlight, and of its glint: water ice bright and creamy, rock and dust
 * dark and brown, metal grey-bronze with a bright sheen on the side facing the sun.
 */
export const RING_COLORS: Record<RingMaterial, { color: string; sheen: string | null }> = {
  icy: { color: '#e4dccb', sheen: null },
  rocky: { color: '#8a7564', sheen: null },
  metallic: { color: '#9d978c', sheen: '#f2ead8' },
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
  /** Its rings, or none. */
  rings: Rings | null;
  /** How it moves in the sky (`giantNow` places it at a moment). */
  motion: GiantMotion;
};

/**
 * `locked`: the planet keeps one face to it; it hangs at `altitude`/`across`, swaying up to `sway` degrees each
 * planet day (its orbit is its day), `phase` where in that sway it is at the start of a day. `free`: the planet
 * turns on its own; the giant crosses its sky like a moon, on a path at `declination` degrees, once every
 * `orbit` planet days round its giant (so it comes back a little later each day), `offset` where in that
 * path it was at the epoch.
 */
export type GiantMotion =
  | { kind: 'locked'; sway: number; phase: number }
  | { kind: 'free'; orbit: number; declination: number; offset: number };

/** What a ring system is made of, which shows in its colour and its shine. */
export const RING_MATERIALS = ['icy', 'rocky', 'metallic'] as const;
export type RingMaterial = (typeof RING_MATERIALS)[number];

export const RING_LABELS: Record<RingMaterial, string> = {
  icy: 'bright rings of water ice',
  rocky: 'dark rings of rock and dust',
  metallic: 'metallic rings, the debris of a shattered metal-rich moon',
};

/**
 * A ring system: from `inner` to `outer` (units of the giant's radius), how open it looks (minor / major
 * axis), what it is made of, and its ringlets, each from `from` to `to` (shares of the span, gaps between),
 * how dense (opacity) and how bright (shade, times its material's colour).
 */
export type Rings = {
  inner: number;
  outer: number;
  open: number;
  material: RingMaterial;
  ringlets: { from: number; to: number; opacity: number; shade: number }[];
};

/** Still, exactly where it is placed (the scene viewer's hand-placed giants). */
export const STILL: GiantMotion = { kind: 'locked', sway: 0, phase: 0 };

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
  // The rings rolled here are only kept for how open they look (their draws keep the stream as it was).
  const giant: Omit<GasGiant, 'motion' | 'rings'> & { rings: { inner: number; outer: number; open: number } | null } = {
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
  // Drawn last from the stream, so everything above stays as it was before giants moved and rings varied.
  const motion = giantMotion(orbit, random);
  return { ...giant, motion, rings: ringSystem(kind, giant.rings?.open ?? null, random) };
}

/**
 * A giant's rings, of its own: Saturn's kind always has a broad bright system of many ringlets; an ice giant
 * often a few narrow rings; a banded or deep blue giant sometimes faint dusty ones (Jupiter and Neptune do).
 * Their spans, the number of ringlets, their widths, the gaps between them (a wide one now and then, like
 * Saturn's Cassini division) and their density vary from giant to giant, and so does what they are made of.
 * `open`: how open the rings rolled earlier look, or null when that roll gave none.
 */
function ringSystem(kind: GiantKind, open: number | null, random: () => number): Rings | null {
  const faint = open === null;
  const roll = random();
  if (faint && (kind === 'saturnian' || kind === 'ice' || roll >= 0.35)) return null;
  const pick = (odds: [RingMaterial, number][]) => {
    let r = random();
    for (const [m, w] of odds) if ((r -= w) < 0) return m;
    return odds[0]![0];
  };
  const material = faint
    ? pick([['rocky', 0.85], ['icy', 0.15]])
    : kind === 'saturnian'
      ? pick([['icy', 0.7], ['rocky', 0.15], ['metallic', 0.15]])
      : pick([['icy', 0.4], ['rocky', 0.45], ['metallic', 0.15]]);
  const broad = kind === 'saturnian';
  const inner = broad ? 1.15 + random() * 0.35 : 1.3 + random() * 0.8;
  const outer = inner + (broad ? 0.4 + random() * 1.0 : faint ? 0.1 + random() * 0.4 : 0.08 + random() * 0.45);
  const count = broad ? 3 + Math.floor(random() * 6) : faint ? 1 + Math.floor(random() * 2) : 1 + Math.floor(random() * 4);
  // Widths and gaps as weights, then fitted to the span.
  const parts: { ring: number; gap: number }[] = [];
  for (let i = 0; i < count; i++) {
    const wide = random() < 0.25;
    parts.push({ ring: 0.3 + random(), gap: i === count - 1 ? 0 : wide ? 0.4 + random() * 0.5 : broad ? random() * 0.12 : 0.3 + random() * 1.2 });
  }
  const total = parts.reduce((sum, p) => sum + p.ring + p.gap, 0);
  let at = 0;
  const ringlets = parts.map((p) => {
    const from = at / total;
    at += p.ring;
    const to = at / total;
    at += p.gap;
    const dense = faint ? 0.08 + random() * 0.14 : material === 'rocky' ? 0.3 + random() * 0.4 : 0.45 + random() * 0.5;
    return { from: round3(from), to: round3(to), opacity: round3(dense), shade: round3(0.8 + random() * 0.35) };
  });
  return { inner: round3(inner), outer: round3(outer), open: open ?? round3(0.1 + random() * 0.3), material, ringlets };
}

const round3 = (n: number) => Math.round(n * 1000) / 1000;

/** How often a giant's moon turns on its own instead of keeping one face to it, by orbit: tides lock close moons. */
const FREE_ODDS: Record<GiantOrbit, number> = { 'very close': 0, close: 0.15, far: 0.5 };

function giantMotion(orbit: GiantOrbit, random: () => number): GiantMotion {
  const free = random() < FREE_ODDS[orbit];
  // An orbit a little oval (eccentricity 0.01 to 0.05) sways a locked giant by about twice that, in radians.
  const sway = 2 * (0.01 + random() * 0.04) * (180 / Math.PI);
  const phase = random();
  if (!free) return { kind: 'locked', sway: Math.round(sway * 100) / 100, phase: Math.round(phase * 1000) / 1000 };
  return { kind: 'free', orbit: Math.round((4 + random() * 16) * 10) / 10, declination: Math.round((random() * 50 - 25) * 10) / 10, offset: Math.round(random() * 1000) / 1000 };
}

/**
 * Where the giant is at `now` (server time, ms): the same giant, its `altitude` and `across` for that moment.
 * Every player on the planet sees it in the same place.
 */
export function giantNow(giant: GasGiant, env: Environment, now: number): GasGiant {
  const days = now / (env.day.minutes * 60_000) + env.day.offset;
  const m = giant.motion;
  if (m.kind === 'locked') {
    if (m.sway === 0) return giant;
    // Libration: mostly from side to side (the orbit's speed), a little up and down (its tilt), a quarter
    // of a day apart: a small loop each day.
    const a = 2 * Math.PI * (days + m.phase);
    const cos = Math.cos((giant.altitude * Math.PI) / 180);
    return { ...giant, altitude: giant.altitude + 0.35 * m.sway * Math.cos(a), across: giant.across + ((m.sway * Math.PI) / 180) * cos * Math.sin(a) };
  }
  return { ...giant, ...bodyAt(freeHour(m, env, now), m.declination, env.day.latitude) };
}

/** How long a free giant takes to come back to the same place in the sky, in planet days (null: it hangs still). */
export function giantCycle(giant: GasGiant): number | null {
  return giant.motion.kind === 'free' ? 1 / (1 - 1 / giant.motion.orbit) : null;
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
  return direction((clock.phase - 0.5) * 2 * Math.PI, skyTraits(seed, env.moons).declination, env.day.latitude);
}

/** A direction from its hour angle (radians) and declination (degrees), at the gate's latitude, in that frame. */
function direction(hour: number, declination: number, latitude: number): Vec {
  const decl = (declination * Math.PI) / 180;
  const lat = (latitude * Math.PI) / 180;
  const up = Math.sin(lat) * Math.sin(decl) + Math.cos(lat) * Math.cos(decl) * Math.cos(hour);
  const north = Math.cos(lat) * Math.sin(decl) - Math.sin(lat) * Math.cos(decl) * Math.cos(hour);
  // The gate looks towards the equator: south in the north, north in the south.
  return [Math.cos(decl) * Math.sin(hour) * westIsRight(latitude), up, lat >= 0 ? -north : north];
}

/** A free giant's hour angle at `now` (radians). */
function freeHour(m: Extract<GiantMotion, { kind: 'free' }>, env: Environment, now: number): number {
  const days = now / (env.day.minutes * 60_000) + env.day.offset;
  // It goes round the sky once a day less once an orbit (as Earth's Moon comes back later each day).
  const turns = days * (1 - 1 / m.orbit) + m.offset;
  return (turns - Math.floor(turns)) * 2 * Math.PI - Math.PI;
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
 * from it on the screen (radians, 0 to the right, y down), which its lit side faces. `giant`: where it is at
 * that moment (`giantNow`).
 */
export function giantPhase(giant: GasGiant, env: Environment, seed: number, now: number): { lit: number; toward: number } {
  const s = sunVector(env, seed, now);
  // A free giant may be behind the view: its direction from its own path, not from where it is drawn.
  const g = giant.motion.kind === 'free' ? direction(freeHour(giant.motion, env, now), giant.motion.declination, env.day.latitude) : giantVector(giant);
  const cos = s[0] * g[0] + s[1] * g[1] + s[2] * g[2];
  return { lit: (1 - cos) / 2, toward: Math.atan2(-(s[1] - g[1]), s[0] - g[0]) };
}
