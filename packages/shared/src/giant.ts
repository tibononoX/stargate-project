// A gas giant in the sky (the owner's request): some planets are moons of one. Rolled from the seed like the
// rest of the sky (its own random stream: nothing else about a planet changes), so every player sees the
// same giant, in the same place at the same moment. How it moves depends on the orbit (`motion`): a moon
// close to its giant is tidally locked (as Earth's Moon is to Earth: its day is its orbit), so the giant
// hangs in the sky, swaying a few degrees each day as the orbit, a little oval, speeds and slows it
// (libration); a moon farther out may turn on its own, and its giant rises and sets, a little later each day
// than the day before. The sun goes round, so the giant shows phases: full when it is opposite the sun.
// Pure: the web app draws it (web/src/features/GasGiant.tsx).
import { sunDeclination } from './calendar.js';
import { toHsl } from './color.js';
import { bodyAt, seededRandom, skyClock, westIsRight, type Environment, type GiantChoice } from './environment.js';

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
  /** The storm's colour when its kind has none of its own (a storm chosen by hand); else GIANT_COLORS. */
  spotColor?: string;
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
  return rollGiant(seed, null);
}

/** The orbit a giant of this size in the sky is on. */
export function orbitOfSize(size: number): GiantOrbit {
  return size >= ORBIT_SIZES['very close'].size[0] ? 'very close' : size >= ORBIT_SIZES.close.size[0] ? 'close' : 'far';
}

/**
 * `forced`: a giant chosen by hand (a world set by hand), there whatever the seed says; each part it gives replaces
 * the rolled one, the rolls themselves unchanged (changing one part leaves the others as they were).
 */
function rollGiant(seed: number, forced: GiantChoice | null): GasGiant | null {
  const random = seededRandom(seed, 72);
  if (random() >= GIANT_ODDS && !forced) return null;
  const rolledKind = GIANT_KINDS[Math.floor(random() * GIANT_KINDS.length)]!;
  const kind = forced?.kind ?? rolledKind;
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
  const rolledOrbit: GiantOrbit = roll < ORBIT_SIZES.far.odds ? 'far' : roll < ORBIT_SIZES.far.odds + ORBIT_SIZES.close.odds ? 'close' : 'very close';
  const orbit = forced?.size !== undefined ? orbitOfSize(forced.size) : rolledOrbit;
  const [lo, hi] = ORBIT_SIZES[orbit].size;
  const rolledSize = lo + random() * (hi - lo);
  const size = forced?.size ?? rolledSize;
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
  const rolled: GasGiant = { ...giant, motion, rings: ringSystem(kind, giant.rings?.open ?? null, random) };
  return forced ? chosenParts(rolled, forced, seed) : rolled;
}

/** A giant's parts chosen by hand over the rolled ones (rings or a storm it lacks rolled from a stream of their own). */
function chosenParts(giant: GasGiant, choice: GiantChoice, seed: number): GasGiant {
  const out: GasGiant = { ...giant };
  if (choice.tilt !== undefined) out.tilt = choice.tilt;
  if (choice.color !== undefined) out.bands = giant.bands.map((b) => ({ ...b, color: tinted(b.color, choice.color!) }));
  if (choice.storm === false) out.spot = null;
  if (choice.storm === true && !out.spot) {
    const r = seededRandom(seed, 74);
    out.spot = { x: (r() - 0.5) * 0.8, y: 0.2 + r() * 0.3, w: 0.16 + r() * 0.12, h: 0.08 + r() * 0.05 };
  }
  if (out.spot && !GIANT_COLORS[out.kind].spot) out.spotColor = shade(out.bands[Math.floor(out.bands.length / 2)]?.color ?? '#888888', 0.65);
  if (choice.rings === 'none') out.rings = null;
  else if (choice.rings) {
    const base = giant.rings ?? ringSystem(out.kind, choice.rings.open ?? 0.25, seededRandom(seed, 73))!;
    out.rings = {
      ...base,
      material: choice.rings.material ?? base.material,
      open: choice.rings.open ?? base.open,
      outer: choice.rings.width !== undefined ? round3(base.inner + choice.rings.width) : base.outer,
    };
  }
  return out;
}

const hex2 = (n: number) => Math.round(Math.max(0, Math.min(255, n))).toString(16).padStart(2, '0');
const rgbOf = (hex: string) => {
  const n = parseInt(hex.slice(1), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};

/** `color` darkened (k < 1) or lightened. */
function shade(color: string, k: number): string {
  const { r, g, b } = rgbOf(color);
  return `#${hex2(r * k)}${hex2(g * k)}${hex2(b * k)}`;
}

/** A band's colour in `to`'s hue and saturation, keeping its own lightness (its place in the banding). */
function tinted(band: string, to: string): string {
  const { l } = toHsl(rgbOf(band));
  const { h, s } = toHsl(rgbOf(to));
  // HSL to RGB.
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
  const m = l - c / 2;
  const [r, g, b] = h < 60 ? [c, x, 0] : h < 120 ? [x, c, 0] : h < 180 ? [0, c, x] : h < 240 ? [0, x, c] : h < 300 ? [x, 0, c] : [c, 0, x];
  return `#${hex2((r + m) * 255)}${hex2((g + m) * 255)}${hex2((b + m) * 255)}`;
}

/** The giant a planet's sky shows: the one its world sets by hand (or none), otherwise the seed's. */
export function planetGiant(seed: number, environment: Environment | null | undefined): GasGiant | null {
  if (environment?.world === 'earth') return null;
  const chosen = environment?.world === 'chosen' ? environment.giant : undefined;
  if (chosen === undefined) return gasGiant(seed);
  return chosen === 'none' ? null : rollGiant(seed, chosen);
}

/**
 * A giant's rings, of its own: Saturn's kind always has a broad bright system of many ringlets; an ice giant
 * often a few narrow rings; a banded or deep blue giant sometimes faint dusty ones (Jupiter and Neptune do).
 * Their spans, the number of ringlets, their widths, the gaps between them (a wide one now and then, like
 * Saturn's Cassini division) and their density vary from giant to giant, and so does what they are made of.
 * `open`: how open the rings rolled earlier look, or null when that roll gave none.
 */
export function ringSystem(kind: GiantKind, open: number | null, random: () => number): Rings | null {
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

/**
 * A giant's clouds by the light it gets (Sudarsky's classes): ammonia ice when it gets little (Jupiter's, Saturn's),
 * water when it is temperate (a giant in its sun's habitable zone, bright and white), none when it is hot (clear: its
 * air's own blue).
 */
export type GiantClouds = 'ammonia' | 'water' | 'clear';

/**
 * What a giant's air is made of and how it hangs (the owner's request, 2026-12-06: "the gas giant's atmosphere ...
 * varying thickness, colours depending on the giant's composition"). Its mass and size by its kind (a Jupiter's,
 * a Saturn's, an ice giant's), so its gravity; its clouds by the light it gets; its warmth from that light, their
 * brightness and its own heat; its scale height from the warmth, the gravity and the weight of its gas, so how high its air reaches
 * against its size (an ice giant's, small and light, reaches the highest); the methane in it, swallowing the red
 * (an ice giant's cyan); its upper haze, made from that methane by its sun's ultraviolet (thick round a hot star,
 * thin round a red dwarf), in the colour of its grains; now and then a haze layer floating above the rest
 * (Titan's, Jupiter's). Seeded from a stream of its own (nothing else about a world changes); `star`: its sun's
 * surface (K) and the light the giant gets (Earth's = 1).
 */
export type GiantAtmosphere = {
  /** Its mass and radius, Jupiter's = 1; its gravity at the cloud tops (m/s²). */
  mass: number;
  radius: number;
  gravity: number;
  /** Its effective temperature (K): its sun's light and its own heat. */
  temperature: number;
  clouds: GiantClouds;
  /** Its gas's mean molar mass (g/mol), its scale height (km) and that height over its radius. */
  molar: number;
  scaleHeight: number;
  height: number;
  /** The methane in its air, a share (Jupiter's 0.002, Uranus's 0.023). */
  methane: number;
  /** Its upper haze: how thick (optical depth), the colour its grains scatter, how fine they are (0 coarse: forward and white; 1 fine: wider and bluer). */
  haze: { depth: number; color: { r: number; g: number; b: number }; fine: number };
  /** A haze layer floating above the rest: how high and how thick (its own scale heights over the main haze), how dense against it; or none. */
  layer: { at: number; width: number; depth: number } | null;
};

/** Each kind's: its mass (Jupiter's) and how it varies, the methane and molar mass of its air, its own heat (K, at its mass). */
const KIND_AIR: Record<GiantKind, { mass: [number, number]; at: number; methane: number; molar: number; heat: number }> = {
  jovian: { mass: [0.4, 3], at: 1, methane: 0.0021, molar: 2.3, heat: 99 },
  saturnian: { mass: [0.15, 0.6], at: 0.3, methane: 0.0045, molar: 2.25, heat: 77 },
  ice: { mass: [0.035, 0.07], at: 0.046, methane: 0.023, molar: 2.64, heat: 32 },
  neptunian: { mass: [0.04, 0.09], at: 0.054, methane: 0.019, molar: 2.6, heat: 53 },
};
/** Jupiter's radius (km) and its gravity (m/s²) at a radius and mass of 1. */
const JUPITER_KM = 71_492;
const JUPITER_G = 24.79;
/** The gas constant (J/(mol K)). */
const R_GAS = 8.314;
/** The tholins' colour, the reddish-brown grains ultraviolet makes of methane (Titan's haze), as they scatter forward. */
const THOLIN = { r: 222, g: 160, b: 96 };
/** Its clouds' Bond albedo, by kind (Sudarsky): its warmth depends on it. */
const CLOUD_ALBEDO: Record<GiantClouds, number> = { ammonia: 0.34, water: 0.75, clear: 0.12 };

/** The radius (Jupiter's) of a giant of its kind and mass: a Jupiter's hardly changes with its mass, a Saturn's grows with it, an ice giant's a little. */
function giantRadius(kind: GiantKind, mass: number): number {
  if (kind === 'jovian') return Math.pow(mass, -0.04);
  if (kind === 'saturnian') return 0.843 * Math.pow(mass / 0.299, 0.17);
  return 0.35 * Math.pow(mass / 0.05, 0.1);
}

export function giantAtmosphere(giant: GasGiant, seed: number, star: { temperature: number; starlight: number }): GiantAtmosphere {
  const random = seededRandom(seed, 75);
  const k = KIND_AIR[giant.kind];
  const [lo, hi] = k.mass;
  const mass = Math.exp(Math.log(lo) + random() * (Math.log(hi) - Math.log(lo)));
  const metal = random();
  const heat = k.heat * Math.pow(mass / k.at, 0.3) * (0.8 + 0.4 * random());
  const hazeRoll = random();
  const fine = 0.25 + 0.5 * random();
  const layerRoll = random();
  const layerAt = random();
  const layerWidth = random();
  const layerDepth = random();
  const radius = giantRadius(giant.kind, mass);
  const gravity = (JUPITER_G * mass) / (radius * radius);
  // Its warmth: its sun's light on it (as bright as its clouds let it be) and its own heat from within.
  const light = Math.max(0, star.starlight);
  const warmth = (albedo: number) => Math.pow(Math.pow(278.3 * Math.pow(light, 0.25) * Math.pow(1 - albedo, 0.25), 4) + Math.pow(heat, 4), 0.25);
  // Its clouds by the light it gets (Sudarsky's classes go by it): its warmth then with their albedo and its own heat.
  const irradiated = 278.3 * Math.pow(light, 0.25) * Math.pow(1 - CLOUD_ALBEDO.ammonia, 0.25);
  const clouds: GiantClouds = irradiated < 170 ? 'ammonia' : irradiated < 330 ? 'water' : 'clear';
  const temperature = warmth(CLOUD_ALBEDO[clouds]);
  const molar = k.molar + (metal - 0.5) * 0.1;
  // How high its air reaches: the scale height where its haze hangs (a little cooler than its effective warmth).
  const scaleHeight = (R_GAS * 0.9 * temperature) / ((molar / 1000) * gravity) / 1000;
  const methane = k.methane * (0.6 + 0.9 * metal);
  // Its sun's ultraviolet on it, the Sun's on Jupiter-at-Earth's-distance = 1: steeply more round a hotter star.
  const uv = light * Math.min(8, Math.max(0.08, Math.pow(star.temperature / 5778, 4)));
  // The haze its methane makes in that ultraviolet; a hot giant's clear air makes little.
  const made = 0.28 * Math.pow(uv, 0.35) * Math.pow(methane / 0.0021, 0.15) * (0.6 + 0.8 * hazeRoll) * (clouds === 'clear' ? 0.3 : 1);
  const depth = Math.min(0.9, made);
  // Its grains brown more as they pile up (a thin haze over white clouds stays pale).
  const brown = Math.min(1, depth / 0.6);
  const color = { r: Math.round(255 + (THOLIN.r - 255) * brown), g: Math.round(255 + (THOLIN.g - 255) * brown), b: Math.round(255 + (THOLIN.b - 255) * brown) };
  // A haze layer floating above the rest, more often where much haze is made.
  const layer = layerRoll < 0.2 + 0.3 * Math.min(1, uv / 2) ? { at: round3(3.2 + 1.2 * layerAt), width: round3(0.35 + 0.3 * layerWidth), depth: round3(0.15 + 0.25 * layerDepth) } : null;
  return {
    mass: round3(mass),
    radius: round3(radius),
    gravity: Math.round(gravity * 100) / 100,
    temperature: Math.round(temperature),
    clouds,
    molar: round3(molar),
    scaleHeight: Math.round(scaleHeight * 10) / 10,
    height: Number((scaleHeight / (radius * JUPITER_KM)).toPrecision(3)),
    methane: Number(methane.toPrecision(3)),
    haze: { depth: round3(depth), color, fine: round3(fine) },
    layer,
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
  return direction((clock.phase - 0.5) * 2 * Math.PI, sunDeclination(env, seed, now), env.day.latitude);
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
 * Where the giant stands in the gate's sky, as the sky's clock measures it: its hour angle (radians, growing westwards)
 * and its declination (degrees). `giant`: where it is at `now` (`giantNow`). The star system map works out from it
 * where on its orbit the gate's world is (bodies.ts), so the giant's phases and eclipses are the map's too.
 */
export function giantPlace(giant: GasGiant, env: Environment, now: number): { hour: number; declination: number } {
  if (giant.motion.kind === 'free') return { hour: freeHour(giant.motion, env, now), declination: giant.motion.declination };
  // `direction` the other way round, from where it hangs.
  const [right, up, ahead] = giantVector(giant);
  const lat = (env.day.latitude * Math.PI) / 180;
  const west = right * westIsRight(env.day.latitude);
  const north = lat >= 0 ? -ahead : ahead;
  return {
    hour: Math.atan2(west, Math.cos(lat) * up - Math.sin(lat) * north),
    declination: (Math.asin(Math.max(-1, Math.min(1, Math.sin(lat) * up + Math.cos(lat) * north))) * 180) / Math.PI,
  };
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

/** The sky's scale at the middle of a full-size screen, px a radian (web skyProjection.ts: 0.23 of 1920 px). */
const SKY_PX_PER_RADIAN = 0.23 * 1920;

/** How big the giant looks from its moon: its angular radius (radians), from its radius on a full-size screen. */
export function giantAngularRadius(giant: Pick<GasGiant, 'size'>): number {
  return giant.size / SKY_PX_PER_RADIAN;
}

/** The share of a disc of radius `r` covered by one of radius `R` whose centre is `d` away. */
function discCovered(r: number, R: number, d: number): number {
  if (d >= r + R) return 0;
  if (d <= Math.abs(R - r)) return R >= r ? 1 : (R * R) / (r * r);
  const a = r * r * Math.acos((d * d + r * r - R * R) / (2 * d * r));
  const b = R * R * Math.acos((d * d + R * R - r * r) / (2 * d * R));
  const c = 0.5 * Math.sqrt(Math.max(0, (-d + r + R) * (d + r - R) * (d - r + R) * (d + r + R)));
  return Math.min(1, (a + b - c) / (Math.PI * r * r));
}

/**
 * How much of the sun the planet's gas giant hides at `now`, 0 to 1: a moon in its giant's shadow (its eclipse),
 * from where both are in the sky and their sizes there (the sun's, as the web draws it: atmosphere.ts sunRadius).
 * The weather cools under it. Every player sees the same.
 */
export function giantEclipse(env: Environment, seed: number, now: number): number {
  const chosen = planetGiant(seed, env);
  if (!chosen) return 0;
  const giant = giantNow(chosen, env, now);
  const s = sunVector(env, seed, now);
  const g = giant.motion.kind === 'free' ? direction(freeHour(giant.motion, env, now), giant.motion.declination, env.day.latitude) : giantVector(giant);
  const angle = Math.acos(Math.max(-1, Math.min(1, s[0] * g[0] + s[1] * g[1] + s[2] * g[2])));
  const sunPx = Math.min(90, Math.max(5, 16 * Math.sqrt(env.star.insolation) * Math.pow(5778 / env.star.temperature, 2)));
  return discCovered(sunPx / SKY_PX_PER_RADIAN, giantAngularRadius(giant), angle);
}
