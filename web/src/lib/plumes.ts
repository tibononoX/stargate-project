// Smoke and steam rising from the land (the owner's request, 2026-12-05: the volcanoes' fumes and the springs' steam
// redone on the graphics card, the wind's): each source the land has (lib/terrain.ts PlumeSource: a live volcano's
// crater, a hot spring, a geyser) made into a plume by the weather of the moment. It rises from its vent as high as
// its strength takes it (a volcano's quiet degassing a kilometre or two, an eruption's column many, a spring's wisp
// tens of metres), bent over downwind the more the wind blows against its rise (a calm plume straight up, spreading
// at its top into an umbrella when it is strong; a windy one low and long), widening as it takes in the air round it,
// thinning out to nothing. Steam shows more in the cold, ash darker the harder the volcano blows and while ash falls.
// Lit as one mass from the sun's side in the light of the hour, the crater's glow on its underside at night, veiled by
// the air between as its range is. lib/glGround.ts draws it (its billows rising along it, on the game's clock). Pure.
import type { Rgb, Weather } from '@stargate/shared';
import type { PlumeSource } from './terrain.ts';

/** The points of a plume's centre line (its foot first), at most what the shader takes. */
export const PLUME_POINTS = 16;

/** A plume as drawn (lib/glGround.ts's `plume` pass). */
export type PlumeLook = {
  /** Steam (a spring's, a geyser's), else a volcano's smoke. */
  steam: boolean;
  /** Its centre line from the vent, px: x, y, half width, how far along (0 its foot, 1 its end) in turn. */
  points: number[];
  /** Its colours in the light of the hour, veiled by the air between (0 to 1): its sunlit side, its body, its shade. */
  lit: [number, number, number];
  body: [number, number, number];
  shade: [number, number, number];
  /** The crater's light on its underside: its colour (0 to 1) and how strong now. */
  glow: [number, number, number, number];
  /** How opaque at its thickest. */
  opacity: number;
  /** The sun's direction (right, up, ahead) and how much of it shows. */
  sun: [number, number, number, number];
  /** How fast its billows rise along it near the vent, px/s; its own number. */
  speed: number;
  seed: number;
};

/** What a plume is made from besides its source: the weather, the wind, the sun, the colours of the moment. */
export type PlumeScene = {
  weather: Pick<Weather, 'wind' | 'ash' | 'rain' | 'snow' | 'temperature'>;
  /** The low wind on its plane (right, ahead: any unit), the view's width (px) and its projection's ACROSS. */
  wind: readonly [number, number];
  vw: number;
  across: number;
  /** The sun's direction (right, up, ahead), how much of it shows (0 to 1); the night (0 day, 1 night). */
  sun: readonly [number, number, number];
  sunShows: number;
  night: number;
  /** The colours of the moment (0 to 255): the clouds' tones (lit, body, shade), the light on the land, the far air. */
  cloud: { lit: Rgb; body: Rgb; shade: Rgb };
  light: Rgb;
  haze: Rgb;
  /** How much the far air veils the land at all (lib/atmosphere.ts SkyLook.aerial); each range's air (0 to 1). */
  aerial: number;
  air: readonly number[];
  /** The crater's light (the lava's colour). */
  lava: Rgb;
};

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp01((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const times = (c: Rgb, light: Rgb, k = 1): Rgb => ({ r: (c.r * light.r * k) / 255, g: (c.g * light.g * k) / 255, b: (c.b * light.b * k) / 255 });
const unit = (c: Rgb): [number, number, number] => [clamp01(c.r / 255), clamp01(c.g / 255), clamp01(c.b / 255)];

/** How much the far air veils a range with `air` (0 to 1): the same as its colours are (PlanetScene's slotColors). */
export function rangeVeil(aerial: number, air: number): number {
  return Math.min(0.9, 1 - Math.pow(1 - aerial, 0.3 + 4 * air));
}

/**
 * How high a plume rises in calm air above its vent, km (`ash`: the ash falling now, 0 to 1): a spring's steam some
 * metres, a geyser's tens; a volcano's smoke a kilometre or more.
 */
export function plumeHeight(kind: PlumeSource['kind'], power: number, ash = 0): number {
  if (kind === 'steam') return 0.012 + 0.06 * power;
  return 0.8 + 3.2 * power + 9 * smooth(0.85, 1, power) + 4 * ash;
}

/** How far the wind bends a plume over (0 straight up to 1 lying along the wind): its strength against its rise. */
export function plumeBend(wind: number, power: number): number {
  const w = 0.15 + wind;
  return w / (w + 0.35 * (0.4 + power));
}

/**
 * A plume's centre line (PLUME_POINTS points, its foot first: x, y, half width, how far along), px: it rises `rise`
 * px and drifts `drift` px across the screen (signed) as it bends over, steeply at first, levelling as it goes; it
 * widens as it takes in the air (a ninth of the way it has come), into an umbrella at its top if `umbrella` (0 to 1).
 */
export function plumePath(x: number, y: number, half: number, rise: number, drift: number, bend: number, umbrella: number, seed: number): number[] {
  const out: number[] = [];
  const n = PLUME_POINTS - 1;
  const curve = 1 + 2 * bend;
  // A calm plume's slow sway from side to side, its own.
  const phase = (seed % 997) * 0.37;
  let px = x;
  let py = y;
  let along = 0;
  for (let i = 0; i <= n; i++) {
    const s = i / n;
    const cx = x + drift * s + rise * 0.05 * (1 - bend) * Math.sin(phase + s * 3.1) * s;
    const cy = y - rise * (1 - Math.pow(1 - s, curve)) * (1 - 0.25 * umbrella * smooth(0.75, 1, s));
    along += Math.hypot(cx - px, cy - py);
    px = cx;
    py = cy;
    const r = half + 0.11 * along + rise * 0.4 * umbrella * smooth(0.7, 1, s);
    out.push(cx, cy, r, s);
  }
  return out;
}

/** The plume of a source in the scene of the moment, or null when none shows. */
export function plumeOf(source: PlumeSource, scene: PlumeScene): PlumeLook | null {
  const w = scene.weather;
  const steam = source.kind === 'steam';
  // Steam shows in the cold (more of it condenses), hardly in a hot dry noon.
  const shows = steam ? clamp01(0.3 + 0.7 * smooth(28, -5, w.temperature)) * (1 - 0.4 * clamp01(w.rain)) : 1;
  if (shows < 0.02) return null;
  const power = source.power;
  // How much of its smoke is ash: a strong one's, and any while ash falls; a quiet one mostly gas and steam.
  const ashy = steam ? 0 : clamp01(smooth(0.45, 0.9, power) + w.ash);
  const height = plumeHeight(source.kind, power, steam ? 0 : w.ash) * source.perKm;
  const bend = plumeBend(w.wind, power);
  // The wind across the screen where it stands (its bearing from its place: the projection's), towards the right +.
  const X = (source.x - scene.vw / 2) / (scene.vw * scene.across);
  const bearing = Math.atan2(2 * X, 1 - X * X);
  const speed = Math.hypot(scene.wind[0], scene.wind[1]);
  const across = speed > 0 ? (scene.wind[0] * Math.cos(bearing) - scene.wind[1] * Math.sin(bearing)) / speed : 0;
  const rise = height * (1 - 0.5 * bend);
  // (Steam is gone before it has gone far: it evaporates.)
  const drift = height * (0.1 + (steam ? 1.4 : 2.8) * bend) * across;
  // A strong one in calm air spreads at its top.
  const umbrella = steam ? 0 : smooth(0.65, 0.95, power) * (1 - bend);
  const half = Math.max(1.5, source.w * 0.45);
  const points = plumePath(source.x, source.y, half, rise, drift, bend, umbrella, source.seed);
  // Its colours: steam in the clouds' tones; ash grey-brown in the land's light, whiter the more of it is gas.
  const ashColor: Rgb = { r: 104, g: 96, b: 90 };
  const tone = (cloudTone: Rgb, k: number) => (steam ? cloudTone : mix(cloudTone, times(ashColor, scene.light, k), 0.35 + 0.6 * ashy));
  const veil = rangeVeil(scene.aerial, scene.air[source.range] ?? 0);
  const veiled = (c: Rgb) => unit(mix(c, scene.haze, veil));
  // The crater's light on its underside: by night, from a volcano; a lava world's brighter.
  const glow = steam ? 0 : (0.06 + 0.94 * Math.pow(clamp01(scene.night), 0.7)) * (0.55 + 0.45 * power) * (1 - veil * 0.6);
  return {
    steam,
    points,
    lit: veiled(tone(scene.cloud.lit, 1.35)),
    body: veiled(tone(scene.cloud.body, 1)),
    shade: veiled(tone(scene.cloud.shade, 0.6)),
    glow: [...unit(scene.lava), glow],
    opacity: (steam ? 0.5 + 0.4 * power : 0.5 + 0.35 * power + 0.15 * w.ash) * shows,
    sun: [scene.sun[0], scene.sun[1], scene.sun[2], scene.sunShows],
    // Its billows rising: as fast as a plume's tens of metres a second look from here, never too slow to see.
    speed: Math.max(2.5, source.perKm * (0.01 + 0.02 * power + 0.015 * w.wind)),
    seed: source.seed % 9973,
  };
}

/** The box a plume covers (px): its centre line, its widths and its ragged edge round them. */
export function plumeBox(points: readonly number[]): { x: number; y: number; w: number; h: number } | null {
  if (points.length < 8) return null;
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (let i = 0; i + 3 < points.length; i += 4) {
    const r = points[i + 2]! * 1.8 + 3;
    x0 = Math.min(x0, points[i]! - r);
    x1 = Math.max(x1, points[i]! + r);
    y0 = Math.min(y0, points[i + 1]! - r);
    y1 = Math.max(y1, points[i + 1]! + r);
  }
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}
