// The sea a beach looks out on (the owner's request, 2026-12-06: "fix and improve the ocean water"; drawn by lib/glSea.ts,
// the graphics card's alone, as everything new). It is seen as it would be from the gate's ground, in metres: a low eye
// over level water, so what is near stands up and what is far closes into lines.
// Its waves come from afar: a swell of the world's own (by seed), and what the wind raises, higher under a low gravity.
// Each comes in as fast as the water's depth lets it, steepens, breaks where the water is too shallow for it
// (its height over 0.78 of the depth), goes on as a bore of foam and runs up the sand, then drains back. They are the
// soundscape's (lib/ambience/ground.ts surfWave): the same for every player, each breaking as it is heard to.
// Its colours are the sky's and its own. Seen so low, water is mostly a mirror: the flats between the waves show the
// sky low over the horizon, the waves' faces the sky higher up and the water's own colour, lit from overhead (not
// by the low sun, which turned a teal sea olive at dawn): deep blue, paler over the shallows. The sun and the moons lay
// a path of glints on it, wider the rougher it is. The land on its horizon (`land`) stands upside down in it, in pieces as
// the wind rises. A mirror only in a dead calm, and then its swell still bends it.
// Pure.
import { seededRandom, type Environment, type Rgb, type Variant } from '@stargate/shared';
import { seaIce, surfOf, surfWave } from './ambience/ground.ts';
import { ruffled } from './groundCover.ts';

type Rgb01 = [number, number, number];
const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const between = (r: () => number, lo: number, hi: number) => lo + (hi - lo) * r();
const to01 = (c: Rgb, k = 1): Rgb01 => [clamp((c.r * k) / 255), clamp((c.g * k) / 255), clamp((c.b * k) / 255)];
const round = (c: Rgb01): Rgb01 => c.map((v) => Math.round(v * 255) / 255) as Rgb01;
const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const times = (a: Rgb, b: Rgb): Rgb => ({ r: (a.r * b.r) / 255, g: (a.g * b.g) / 255, b: (a.b * b.b) / 255 });

// ------------------------------------------------------------------------------------------ its waves

/** How high the eye is over the still water, m. */
export const EYE = 3;
/** A wave breaks once it is this share of the water's depth. */
const BREAKS_AT = 0.78;
/** The waves drawn at most, the nearest (lib/glSea.ts holds them four by four): the farthest of them some 300 m off, a few px under the horizon. */
export const WAVES = 8;

/** A beach's sea, by its seed. */
export type Sea = {
  /** Its swell's waves (lib/ambience/ground.ts): the planet, the stream, s between them. */
  planet: number;
  salt: number;
  period: number;
  /** How steep the sand is under water; the swell's height offshore, m; the gravity, Earth's. */
  slope: number;
  swell: number;
  gravity: number;
  /** How much later its waves come in for each metre across the view, s: they come a little aslant. */
  slant: number;
};

export function seaOf(env: Environment, seed: number, variant: Variant, gravity: number): Sea | null {
  const surf = surfOf(env, seed, variant);
  if (!surf) return null;
  const r = seededRandom(seed, 170);
  const slope = 1 / between(r, surf.cliffs ? 10 : 13, surf.cliffs ? 15 : 22);
  return { planet: seed, salt: surf.salt, period: surf.period, slope, swell: between(r, 0.3, surf.cliffs ? 1.1 : 0.85) / Math.sqrt(clamp(gravity, 0.3, 3)), gravity: clamp(gravity, 0.3, 3), slant: between(r, -0.016, 0.016) };
}

/**
 * How high its waves are offshore in a wind of `speed` m/s at the gate, m: its swell and the wind's own sea together. A
 * wind that blew for days would raise 0.025 m for each (m/s)² (Pierson and Moskowitz); a storm passes before that. Ice
 * holds them down.
 */
export function waveHeight(sea: Sea, speed: number, ice = 0): number {
  const wind = (0.0246 * speed ** 2) / (1 + (speed / 13) ** 2) / sea.gravity;
  return Math.min(5, Math.hypot(sea.swell, wind)) * (1 - ice);
}

/** How fast a wave runs in: it is `pace(sea) × t²` m from the still water's edge when it has `t` s left to reach it (√(g·depth), a bore a little faster). */
export const paceOf = (sea: Sea) => (1.7 * 9.81 * sea.gravity * sea.slope) / 4;

/** A wave now: the s it has left to reach the water's edge (less than 0: since), its height as it breaks (m), where it breaks first (m across the view), its own number (0 to 100). */
export type Wave = [left: number, height: number, across: number, own: number];

/** How long a wave's water is on the sand, s. */
export const swashTime = (sea: Sea) => clamp(0.72 * sea.period, 5, 7.5);

/**
 * The waves at `now` (server time, ms), the farthest first; `height`: `waveHeight`. A long swell has smaller ones between
 * its own (unheard).
 */
export function wavesAt(sea: Sea, now: number, height: number): Wave[] {
  if (height < 0.02) return [];
  const pace = paceOf(sea);
  const last = swashTime(sea);
  const out: Wave[] = [];
  const add = (breaks: number, size: number, pan: number, own: number) => {
    const h = 1.15 * height * size;
    // (As it breaks it is where the water is that shallow.)
    const left = (breaks - now) / 1000 + Math.sqrt(h / (BREAKS_AT * sea.slope) / pace);
    if (left > -last) out.push([left, h, 46 * pan, own]);
  };
  const length = sea.period * 1000;
  const first = Math.floor(now / length) - Math.ceil((last + 40) / sea.period);
  for (let slot = first; slot < first + 60 && out.length < WAVES + 4; slot++) {
    const w = surfWave(sea.planet, sea.salt, sea.period, slot);
    const own = ((slot % 997) * 0.6180339887) % 1;
    add(w.breaks, 0.4 + 0.6 * ((w.size - 0.85) / 0.3) ** 0.8 + 0.12, w.pan, 100 * own);
    if (sea.period > 10.5) add(w.breaks + length * (0.46 + 0.1 * own), 0.26 + 0.2 * ((7.3 * own) % 1), ((own * 5.1) % 1) * 1.2 - 0.6, 100 * ((own + 0.37) % 1));
  }
  out.sort((a, b) => a[0] - b[0]);
  return out.slice(0, WAVES).reverse();
}

// ------------------------------------------------------------------------------------------ its look

/** A light over it: where (px across), how high (degrees), how bright (0 to 1), its colour, its disc's radius (px). */
export type SeaLamp = { x: number; altitude: number; strength: number; color: Rgb; radius: number };
export const LAMPS = 3;

/** Where the still water's edge runs across the view: px under the horizon at even steps from its left to its right. */
export type Coast = number[];

export type SeaLook = {
  sea: Sea;
  /** The horizon (px), the view's middle and width, px per radian, the full-size screen's px (1; a phone's less). */
  horizon: number;
  middle: number;
  width: number;
  focal: number;
  k: number;
  coast: Coast;
  /** How high the land on its horizon stands (its islands, its headlands), px: mirrored in it; 0: none. */
  land: number;
  /** Its waves' height offshore, m; the wind at the gate (m/s), and its share across the view. */
  height: number;
  wind: number;
  across: number;
  ice: number;
  /** The share of it a raindrop is pocking, 0 to 1. */
  pocked: number;
  /** How high the sun is, 0 low to 1. */
  day: number;
  /** Its own colour, deep and over the shallows; the sky where there is no mirror; foam in the light and in its own shade; the sand, dry. */
  deep: Rgb01;
  shallow: Rgb01;
  sky: Rgb01;
  foam: Rgb01;
  shade: Rgb01;
  sand: Rgb01;
  /** How much the far water fades into the sky; the fog over it, by distance, and what the rain hides of it. */
  haze: number;
  fog: Rgb01;
  veil: number;
  /** A lightning flash on it, 0 to 1. */
  flash: number;
  lamps: { x: number; altitude: number; strength: number; color: Rgb01; radius: number }[];
};

/** The light that falls into it: from overhead (the top of the sky), the sun's as it climbs; `light`: the land's. */
export function underLight(top: Rgb, light: Rgb, altitude: number): Rgb {
  const lum = (c: Rgb) => 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
  const day = smooth(3, 28, altitude);
  // (The low sky's red goes no deeper: what comes back up is blue. By night the moons' and the giant's, the land's own light.)
  const own = mix({ r: lum(top), g: lum(top), b: lum(top) }, top, 0.5);
  const cool = mix(top, { r: 0.55 * own.r, g: 0.95 * own.g, b: 1.5 * own.b }, 0.6);
  const both = mix(mix(cool, light, smooth(-5, -10, altitude) * 0.5), light, day);
  const least = Math.max(1, (0.3 * lum(light)) / Math.max(1, lum(both)));
  return { r: both.r * least, g: both.g * least, b: both.b * least };
}

/** What lights the sea: the land's light, the top of the sky's colour, the sky low over it, snow in the light (foam is as white), the sun's height. */
export type SeaLight = { light: Rgb; top: Rgb; low: Rgb; white: Rgb; altitude: number };

export function seaLook(
  sea: Sea,
  view: Pick<SeaLook, 'horizon' | 'middle' | 'width' | 'focal' | 'k' | 'coast' | 'land'>,
  colors: { sea: Rgb; sand: Rgb },
  lit: SeaLight,
  air: { wind: number; across: number; temperature: number; rain: number; haze: number; fog: Rgb; veil: number; flash: number },
  lamps: SeaLamp[],
): SeaLook {
  const ice = Math.round(seaIce(air.temperature) * 100) / 100;
  const day = Math.round(smooth(4, 24, lit.altitude) * 50) / 50;
  // Foam is as white as snow in the same light, and at a low sun as bright as the sky over it makes it.
  const dusk = 0.5 * (1 - day) * smooth(-9, -2, lit.altitude);
  const white = { r: Math.max(lit.white.r, lit.white.r + dusk * (lit.low.r - lit.white.r)), g: Math.max(lit.white.g, lit.white.g + dusk * (lit.low.g - lit.white.g)), b: Math.max(lit.white.b, lit.white.b + dusk * (lit.low.b - lit.white.b)) };
  const into = underLight(lit.top, lit.light, lit.altitude);
  const deep = times(colors.sea, into);
  const sand = times(colors.sand, lit.light);
  // Over the shallows the sand shows through it.
  const bright = { r: colors.sea.r * 1.35 + 12, g: colors.sea.g * 1.35 + 14, b: colors.sea.b * 1.3 + 10 };
  const shallow = mix(times(bright, into), times(colors.sand, into), 0.32);
  const peak = Math.max(lit.top.r, lit.top.g, lit.top.b, 1);
  const shade = { r: white.r * (0.46 + (0.28 * lit.top.r) / peak), g: white.g * (0.46 + (0.28 * lit.top.g) / peak), b: white.b * (0.49 + (0.28 * lit.top.b) / peak) };
  return {
    sea,
    ...view,
    height: Math.round(waveHeight(sea, air.wind, ice) * 50) / 50,
    wind: air.wind,
    across: air.across,
    ice,
    pocked: air.rain > 0.3 ? Math.round(Math.min(0.7, 0.13 * Math.sqrt(air.rain)) * 50) / 50 : 0,
    day,
    deep: round(to01(deep)),
    shallow: round(to01(shallow)),
    sky: round(to01(lit.low)),
    foam: round(to01(white, 0.97)),
    shade: round(to01(shade)),
    sand: round(to01(sand)),
    haze: Math.round(air.haze * 100) / 100,
    fog: round(to01(air.fog)),
    veil: Math.round(clamp(air.veil) * 200) / 200,
    flash: air.flash,
    lamps: lamps
      .filter((l) => l.strength > 0.01 && l.altitude > -1.5)
      .sort((a, b) => b.strength - a.strength)
      .slice(0, LAMPS)
      .map((l) => ({ x: Math.round(l.x * 2) / 2, altitude: Math.round(Math.max(0.3, l.altitude) * 10) / 10, strength: Math.round(l.strength * 100) / 100, color: round(to01(l.color)), radius: l.radius })),
  };
}

/** How rough it is, 0 a mirror to 1: as a wind half as strong again makes a puddle (lib/groundCover.ts), glassy in a dead calm. */
export const seaRough = (wind: number) => ruffled(1.35 * wind);

/** How much its ripples lean, their slopes' mean square (Cox and Munk, 1954): how wide the lights' paths on it are. */
export const leanOf = (wind: number) => 0.0012 + 0.0042 * wind;

/** The share of it white with foam in the open (Monahan and O'Muircheartaigh, 1980): hardly any under 5 m/s, half a hundredth at 10, a twelfth at 20. */
export const whitecaps = (wind: number) => clamp(3.84e-6 * Math.max(0, wind - 1.5) ** 3.41, 0, 0.3);

/** How far up the sand a wave runs, px on a full-size screen: more the higher it is. */
export const runUp = (height: number) => Math.min(30, 5 + 10 * Math.sqrt(height));
/** How far a storm's waves pile the water up the sand, px on a full-size screen. */
export const surge = (height: number) => 5 * smooth(1.2, 4.5, height);
/** How far down the screen its water and its wet sand can come under the still water's edge, px on a full-size screen. */
export const SEA_REACH = 48;
/** How far over the horizon a storm's waves can stand, px. */
export const SEA_OVER = 10;

/** How far up the sand the waves' water is now, px on a full-size screen (the farthest of its lobes). */
export function swashNow(sea: Sea, waves: readonly Wave[]): number {
  let most = 0;
  for (const [left, height] of waves) {
    const u = -left / swashTime(sea);
    if (left > 0.05 || u >= 1) continue;
    most = Math.max(most, runUp(height) * (u < 0.36 ? 1 - (1 - u / 0.36) ** 2 : 1 - ((u - 0.36) / 0.64) ** 2));
  }
  return most;
}

/** The box it is drawn in, whole px. */
export const seaBox = (l: Pick<SeaLook, 'horizon' | 'width' | 'coast' | 'k'>) => {
  const top = Math.floor(l.horizon - SEA_OVER * l.k);
  return { x: 0, y: top, w: l.width, h: Math.ceil(l.horizon + Math.max(...l.coast) + SEA_REACH * l.k) - top };
};
