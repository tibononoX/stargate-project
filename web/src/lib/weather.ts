// How the weather looks: the sky it makes (more cloud, storm clouds darker, the light dimmer), the fog
// thicker with distance, rain, snow, blown dust and ash as tiled layers moved by CSS (no element per
// drop), and the tiles themselves. Pure, so it is tested; PlanetScene draws it.
import { galeFactor, rainRate, type Environment, type Rgb, type Weather } from '@stargate/shared';
import type { SkyLook } from './atmosphere.ts';
import { drivenSnow } from './drops.ts';
import { LAND_FOCAL } from './terrain.ts';

/** Air full of snow, lit white. */
const SNOW_AIR: Rgb = { r: 232, g: 236, b: 242 };

const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const scale = (c: Rgb, k: number): Rgb => ({ r: c.r * k, g: c.g * k, b: c.b * k });
const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const css = (c: Rgb, a = 1) => `rgba(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)}, ${a.toFixed(3)})`;
const times = (c: Rgb, light: Rgb): Rgb => ({ r: (c.r * light.r) / 255, g: (c.g * light.g) / 255, b: (c.b * light.b) / 255 });

/**
 * The air as the weather leaves it, for the sky's colours and light: the spell's own cloud (none when clear,
 * a few, scattered, an overcast; fog greys the sky as cloud does), blown dust.
 */
export function weatherAir(env: Environment, w: Weather): Environment {
  const air = env.atmosphere;
  // Fog and ash are drawn as their own layers: water droplets scatter every colour alike (white, grey),
  // unlike the model's haze, which is orange organic smog; so they only add (grey) cloud here.
  // The spell's own cloud: a clear spell is cloudless, whatever the planet's usual cloudiness.
  const clouds = clamp(Math.max(w.cover, w.fog * 0.6));
  return { ...env, atmosphere: { ...air, clouds, dust: clamp(air.dust + w.dust * 0.45) } };
}

/**
 * The sky's look under the weather: storm clouds dark, the light dimmed under them; under a violent downpour's
 * (shared weather.ts `rainRate`: a cloud as deep as the sky, full of water) nearly night at noon.
 */
export function weatherLook(look: SkyLook, w: Weather): SkyLook {
  if (w.dark <= 0.001) return look;
  const deep = smooth(50, 220, rainRate(w)) * Math.min(1, 1.5 * w.dark);
  const cloud = scale(look.cloud, (1 - 0.6 * w.dark) * (1 - 0.5 * deep));
  return {
    ...look,
    light: scale(look.light, (1 - 0.4 * w.dark) * (1 - 0.35 * deep)),
    wash: look.wash && { ...look.wash, amount: look.wash.amount * (1 - 0.8 * w.dark) },
    cloud,
    horizon: scale(look.horizon, (1 - 0.35 * w.dark) * (1 - 0.45 * deep)),
    overcast: { color: css(cloud), opacity: Math.max(look.overcast.opacity, 0.6 * w.dark) },
  };
}

/**
 * A lightning flash as the scene shows it, matched to what is heard (shared weather.ts `lightningAt`: its distance
 * and whether it struck the ground, as the thunder has them): the sky and the land lit less the farther it is (`sky`,
 * times the flash's own brightness), a far one's light gathered low over where it is (`glow`) rather than all over;
 * a bolt only for a ground strike (a flash that stays in its cloud lights the cloud and no more), as tall as it looks
 * from where it lands (from the cloud base, `base` km, down to the ground in the land's perspective: a near one spans
 * the sky, a far one stands low over the horizon), thinner and fainter far off, lost in the rain (`rain`, 0-1)
 * beyond what can be seen through it. `scale`: how much of a near bolt's sideways reach it keeps.
 */
export type FlashLook = {
  sky: number;
  glow: { x: number; y: number; r: number; opacity: number } | null;
  bolt: { top: number; bottom: number; width: number; opacity: number; scale: number } | null;
};

export function flashLook(flash: { brightness: number; x: number; distance: number; ground: boolean }, view: { width: number; horizon: number; k: number }, base: number, rain: number): FlashLook {
  const d = Math.max(0.15, flash.distance);
  // Its light on the clouds, seen from here: fading slowly with distance (they spread it), a far one's low over it.
  const near = 1 / Math.sqrt(1 + (d / 6) ** 2);
  const far = smooth(3, 10, d);
  const shine = flash.brightness * near * (flash.ground ? 1 : 0.8);
  const x = flash.x * view.width;
  const cloud = view.horizon - LAND_FOCAL * view.k * (Math.max(0.3, base) / d);
  const glow = far > 0.01 ? { x, y: clamp(cloud, 0, view.horizon), r: view.horizon * (0.4 + 0.5 * (1 - far)), opacity: shine * far } : null;
  // A ground strike's channel, seen as far as the rain lets one see.
  const seen = 16 * (1 - 0.6 * clamp(rain));
  const shows = flash.ground ? 1 - smooth(seen * 0.6, seen, d) : 0;
  const top = Math.max(view.horizon * 0.05, cloud);
  const bottom = view.horizon + 10;
  const bolt =
    shows > 0.01
      ? { top, bottom, width: view.k * Math.max(1, 2.4 * Math.min(1, 3 / d)), opacity: flash.brightness * shows * (0.5 + 0.5 * near), scale: (bottom - top) / (bottom - view.horizon * 0.05) }
      : null;
  return { sky: shine * (1 - 0.7 * far), glow, bolt };
}

/**
 * A tiled layer: its tile (white, see `tinted`) and size, how far the tile moves per cycle (whole tiles, so it loops),
 * the turn. `drops`: rain or snow, which the graphics card draws drop by drop instead (lib/drops.ts).
 */
export type FallLayer = { color: string; opacity: number; tile: string; size: [number, number]; duration: number; move: [number, number]; angle: number; drops?: boolean };

export type WeatherLayers = {
  /** Fog's colour (the sky near the horizon, lit), and how thick it is far, at middle distance, near; `blown`: snow or dust a gale fills all the air with, 0 to 1. */
  fog: { color: Rgb; far: number; mid: number; near: number; blown: number };
  /** Falling or blowing things: far (fine, faint, behind the near ground) and near (over everything). */
  far: FallLayer[];
  near: FallLayer[];
};

/**
 * What to draw for a weather, under a sky. `ground`: the land's colour, for the dust a storm lifts.
 * Rain is lit by the sky (dark at night), slanted by the wind; methane rain is amber.
 */
export function weatherLayers(w: Weather, look: SkyLook, ground: Rgb, gravity = 1): WeatherLayers {
  const light = look.light;
  // What falls, falls at the speed its drag allows, which goes as the square root of the gravity (shared system.ts):
  // slow drops and drifting flakes on a small world, fast ones on a big one (within limits).
  const fall = clamp(Math.sqrt(gravity), 0.55, 1.6);
  const lum = (light.r + light.g + light.b) / (3 * 255);
  const fogColor = mix(times(look.horizon, light), scale({ r: 200, g: 205, b: 210 }, lum), 0.35);
  const far: FallLayer[] = [];
  const near: FallLayer[] = [];
  const angle = w.wind * 22;
  if (w.rain > 0.02) {
    const drop = w.liquid === 'methane' ? { r: 225, g: 170, b: 105 } : { r: 205, g: 215, b: 230 };
    const color = css(mix(times(drop, light), drop, 0.15));
    far.push({ color, opacity: clamp(w.rain * 0.55), tile: RAIN_FAR, size: [180, 360], duration: 0.55 / fall, move: [0, 360], angle, drops: true });
    near.push({ color, opacity: clamp(w.rain * 0.75), tile: RAIN_NEAR, size: [320, 640], duration: 0.42 / fall, move: [0, 640], angle, drops: true });
  }
  if (w.snow > 0.02) {
    const color = css(mix(times({ r: 250, g: 252, b: 255 }, light), { r: 250, g: 252, b: 255 }, 0.12));
    // Driven slantwise by the wind, nearly flat in a blizzard (the layer turned, so it stays one tile to move).
    const slant = w.wind * 55;
    far.push({ color, opacity: clamp(w.snow * 0.7), tile: SNOW_FAR, size: [240, 240], duration: (6 - w.wind * 3) / fall, move: [0, 240], angle: slant, drops: true });
    near.push({ color, opacity: clamp(w.snow * 0.9), tile: SNOW_NEAR, size: [420, 420], duration: (4.5 - w.wind * 2.5) / fall, move: [0, 420], angle: slant, drops: true });
  }
  // A violent world's gales (shared weather.ts galeFactor) drive it faster and thicker.
  const gale = galeFactor(w.wind, w.power);
  if (w.dust > 0.02) {
    const sand = times(mix(ground, { r: 196, g: 160, b: 112 }, 0.5), light);
    far.push({ color: css(sand), opacity: clamp(w.dust * 0.6 * gale), tile: DUST, size: [520, 260], duration: (1.6 - w.wind * 0.7) / gale, move: [520, 0], angle: 0 });
    near.push({ color: css(sand), opacity: clamp(w.dust * 0.5 * gale), tile: DUST, size: [900, 450], duration: (1.1 - w.wind * 0.4) / gale, move: [900, 0], angle: 0 });
  }
  if (w.ash > 0.02) {
    const ash = css(times({ r: 110, g: 104, b: 98 }, light));
    far.push({ color: ash, opacity: clamp(w.ash * 0.6), tile: SNOW_FAR, size: [260, 260], duration: 16 / fall, move: [0, 260], angle: 8 });
    near.push({ color: ash, opacity: clamp(w.ash * 0.8), tile: ASH, size: [460, 460], duration: 12 / fall, move: [0, 460], angle: 8 });
  }
  // A dust storm is also a fog, sand-coloured; ash fall a grey haze.
  const dustFog = w.dust * 0.95;
  const color = dustFog > w.fog ? mix(fogColor, times(mix(ground, { r: 196, g: 160, b: 112 }, 0.5), light), clamp(dustFog * 1.2)) : fogColor;
  // The snow a gale drives along is one too, white: the strongest hide the gate itself (lib/drops.ts drivenSnow); so does
  // the dust of the strongest.
  const driven = drivenSnow(w);
  const blast = driven + w.dust * smooth(1.05, 2.2, gale);
  const thick = clamp(Math.max(w.fog, dustFog) + w.ash * 0.25 + 0.3 * driven);
  const shown = driven > 0.01 ? mix(color, times(SNOW_AIR, light), 0.6 * driven) : color;
  return {
    fog: { color: shown, far: clamp(thick * 1.1), mid: clamp(thick * 0.7 + 0.2 * blast), near: clamp(thick * 0.4 + 0.22 * blast), blown: clamp(blast) },
    far,
    near,
  };
}

// ------------------------------------------------------------------------------------------ tiles
// White on transparent; `tinted` paints a tile in a layer's colour (the light of the hour) to draw it as an image.
// Each tile repeats seamlessly: a streak that crosses an edge is drawn on the other side too.

/**
 * A white tile in an opaque colour (any CSS rgb()/rgba() string; its alpha is ignored, the layer has its own
 * opacity). Rounded to steps of 4 so the slow change of the light makes a new image only now and then.
 */
export function tinted(tile: string, color: string): string {
  const hex = (color.match(/[\d.]+/g) ?? [])
    .slice(0, 3)
    .map((v) => Math.min(255, Math.round(Number(v) / 4) * 4).toString(16).padStart(2, '0'))
    .join('');
  return hex.length === 6 ? tile.replaceAll('%23fff', `%23${hex}`) : tile;
}

/** A seeded generator for the tiles (fixed: every player's rain looks the same). */
function rng(seed: number) {
  let s = seed;
  return () => {
    s = (s * 16807) % 2147483647;
    return s / 2147483647;
  };
}

const url = (svg: string) => `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
const svg = (w: number, h: number, inner: string) => `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${inner}</svg>`;

/** Rain: thin streaks, falling straight down in the tile (the layer is turned for the wind). */
function rainTile(w: number, h: number, count: number, length: [number, number], width: number, seed: number): string {
  const r = rng(seed);
  let d = '';
  for (let i = 0; i < count; i++) {
    const x = r() * w;
    const y = r() * h;
    const l = length[0] + r() * (length[1] - length[0]);
    for (const dy of [0, -h]) if (y + dy + l > 0 && y + dy < h) d += `M${x.toFixed(1)},${(y + dy).toFixed(1)}v${l.toFixed(1)}`;
  }
  return url(svg(w, h, `<path d="${d}" stroke="#fff" stroke-width="${width}" stroke-linecap="round" opacity="0.9"/>`));
}

/** Snow or ash: round flakes of a few sizes. */
function flakeTile(w: number, h: number, count: number, radius: [number, number], seed: number, ragged = false): string {
  const r = rng(seed);
  let d = '';
  for (let i = 0; i < count; i++) {
    const x = r() * w;
    const y = r() * h;
    const rad = radius[0] + r() * (radius[1] - radius[0]);
    for (const [dx, dy] of [[0, 0], [-w, 0], [0, -h], [-w, -h]]) {
      const cx = x + dx!;
      const cy = y + dy!;
      if (cx + rad < 0 || cy + rad < 0 || cx - rad > w || cy - rad > h) continue;
      if (ragged) d += `M${(cx - rad).toFixed(1)},${cy.toFixed(1)}l${(rad * 0.8).toFixed(1)},${(-rad).toFixed(1)}l${(rad * 1.3).toFixed(1)},${(rad * 0.4).toFixed(1)}l${(-rad * 0.6).toFixed(1)},${(rad * 1.1).toFixed(1)}Z`;
      else d += `M${(cx - rad).toFixed(1)},${cy.toFixed(1)}a${rad.toFixed(1)},${rad.toFixed(1)} 0 1,0 ${(2 * rad).toFixed(1)},0a${rad.toFixed(1)},${rad.toFixed(1)} 0 1,0 ${(-2 * rad).toFixed(1)},0Z`;
    }
  }
  return url(svg(w, h, `<path d="${d}" fill="#fff"/>`));
}

/** Blown dust: short wisps of different thickness, slightly rising or falling, and many grains. */
function dustTile(w: number, h: number, seed: number): string {
  const r = rng(seed);
  let wisps = '';
  let grains = '';
  for (let i = 0; i < 26; i++) {
    const x = r() * w;
    const y = r() * h;
    const l = 18 + r() * 50;
    const rise = (r() - 0.5) * 8;
    const width = 0.8 + r() * 2.2;
    for (const dx of [0, -w]) {
      if (x + dx + l > 0 && x + dx < w) wisps += `<path d="M${(x + dx).toFixed(1)},${y.toFixed(1)}q${(l / 2).toFixed(1)},${(rise - 2).toFixed(1)} ${l.toFixed(1)},${rise.toFixed(1)}" stroke-width="${width.toFixed(1)}"/>`;
    }
  }
  for (let i = 0; i < 140; i++) grains += `M${(r() * w).toFixed(1)},${(r() * h).toFixed(1)}h${(1 + r() * 2).toFixed(1)}`;
  return url(svg(w, h, `<g fill="none" stroke="#fff" stroke-linecap="round" opacity="0.35">${wisps}</g><path d="${grains}" stroke="#fff" stroke-width="1.8" stroke-linecap="round"/>`));
}

export const RAIN_FAR = rainTile(180, 360, 70, [14, 26], 1, 11);
export const RAIN_NEAR = rainTile(320, 640, 34, [34, 60], 1.6, 23);
export const SNOW_FAR = flakeTile(240, 240, 95, [0.8, 1.8], 37);
export const SNOW_NEAR = flakeTile(420, 420, 42, [1.8, 3.8], 41);
export const ASH = flakeTile(460, 460, 30, [1.5, 3.5], 53, true);
export const DUST = dustTile(520, 260, 67);

/** Fog banks: soft wide wisps, drifting slowly across (stretched to the scene's height). */
function fogTile(seed: number): string {
  const r = rng(seed);
  let wisps = '';
  for (let i = 0; i < 9; i++) {
    const x = r() * 1600;
    const y = 300 + r() * 600;
    const rx = 160 + r() * 260;
    const ry = 30 + r() * 60;
    for (const dx of [0, -1600, 1600]) wisps += `<ellipse cx="${(x + dx).toFixed(0)}" cy="${y.toFixed(0)}" rx="${rx.toFixed(0)}" ry="${ry.toFixed(0)}"/>`;
  }
  return url(`<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1080" viewBox="0 0 1600 1080" preserveAspectRatio="none"><filter id="b" x="-20%" y="-50%" width="140%" height="200%"><feGaussianBlur stdDeviation="40"/></filter><g fill="#fff" opacity="0.7" filter="url(#b)">${wisps}</g></svg>`);
}

export const FOG = fogTile(79);

/** Snow lying in patches before it covers the ground: soft flat blobs (seen from eye height). */
function snowPatchTile(seed: number): string {
  const r = rng(seed);
  let blobs = '';
  for (let i = 0; i < 28; i++) {
    const x = r() * 600;
    const y = r() * 300;
    const rx = 20 + r() * 70;
    const ry = rx * (0.18 + r() * 0.12);
    for (const [dx, dy] of [[0, 0], [-600, 0], [600, 0], [0, -300], [0, 300]]) blobs += `<ellipse cx="${(x + dx!).toFixed(0)}" cy="${(y + dy!).toFixed(0)}" rx="${rx.toFixed(0)}" ry="${ry.toFixed(0)}"/>`;
  }
  return url(`<svg xmlns="http://www.w3.org/2000/svg" width="600" height="300" viewBox="0 0 600 300"><filter id="b"><feGaussianBlur stdDeviation="3"/></filter><g fill="#fff" filter="url(#b)">${blobs}</g></svg>`);
}

export const SNOW_PATCHES = snowPatchTile(97);
