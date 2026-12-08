// What falls, drop by drop on the graphics card (the owner's request, 2026-12-06: rain less dense when it rains less,
// not just fainter; far denser when it pours). How many drops there are, how big and how fast they are come from how
// much falls (shared weather.ts `rainRate`, mm an hour), as real rain's do: a drizzle's few fine slow drops, a steady
// rain's, a downpour's dense streaks of big fast ones (Marshall and Palmer's sizes, their terminal speeds, faster under a
// strong gravity and in thin air), sheets of it sweeping past in the gusts, splashing on the ground, its spray over it.
// Slanted by the wind against their fall, each gust crossing the view as a front (lib/gusts.ts). Snow and hail the same way, each its own size and pace.
// In layers by their distance from the eye: the far ones behind the gate, the near ones in front of it; their splashes
// and spray on the ground itself, behind what stands on it. Also how far one sees through it (`rainVeil`): the far land
// goes first. lib/glGround.ts draws them (its `drops` pass). Pure.
import { rainRate, windSpeed, type Rgb, type Weather } from '@stargate/shared';

const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};

/** Pixels a radian of the near view (as the land's, lib/terrain.ts LAND_FOCAL): a drop a metre away that moves a metre crosses as many. */
const FOCAL = 1000;
/** How long the eye (or a camera) blurs a falling drop into a streak, s. */
const BLUR = 1 / 50;

/** A layer of what falls, all at about one distance: its columns (px), how far apart its drops are down one (px), a drop's streak and half width (px), its speed (px/s), the share of its places that hold a drop, how opaque it is. */
export type DropLayer = { column: number; period: number; length: number; half: number; speed: number; density: number; opacity: number };

/** What the `drops` pass draws. */
export type DropsLook = {
  what: 'rain' | 'snow' | 'hail';
  layers: DropLayer[];
  color: Rgb;
  /** How far from straight down it falls, degrees (clockwise, as lib/weather.ts FallLayer's). */
  angle: number;
  /** How much it comes in sheets, 0 to 1, and how fast they sweep past (px/s, right positive). */
  sheets: number;
  sweep: number;
  /** How much of the wind's gusts shows in it, 0 to 1 (none in a light air); whether it is near the eye: a gust's front crosses it sooner (lib/gusts.ts). */
  gusty: number;
  /** How much denser a violent storm's squalls make it, a mist of fine threads (a wind no ordinary world has). */
  whips: number;
  near: boolean;
  /** Splashes on the ground and the spray over it, 0 to 1 each; the ground's far edge (px) and the horizon (px). */
  splash: number;
  spray: number;
  ground: number;
  horizon: number;
};

/** The median drop's width, mm, in a rain of `rate` mm/h (Marshall and Palmer). */
export const dropSize = (rate: number) => (3.67 / 4.1) * Math.max(0.05, rate) ** 0.21;

/** How fast a raindrop `size` mm wide falls, m/s (Atlas's fit), under `gravity` (Earth's 1) in air `density` (Earth's 1). */
export function dropSpeed(size: number, gravity = 1, density = 1): number {
  return Math.max(0.8, 9.65 - 10.3 * Math.exp(-0.6 * size)) * clamp(Math.sqrt(gravity / Math.max(0.05, density)) ** 0.9, 0.45, 2.2);
}

/** The share of the drops' places filled in a rain of `rate` mm/h: a few in a drizzle, all in a violent downpour. */
export const dropDensity = (rate: number) => clamp((Math.max(0, rate) / 130) ** 0.5);
/** And of the places only a downpour fills. */
export const pourDensity = (rate: number) => clamp((rate - 25) / 165) ** 0.8;

/**
 * The layers' distances from the eye (m), their columns and the drops' spacing down them (px), a drop's half width (px);
 * `pour`: one more that only a downpour fills; `driven`: one for snow in a gale, its flakes streaks. At most four a pass
 * (lib/glGround.ts DROP_LAYERS), no two periods alike.
 */
type Layer = { z: number; column: number; period: number; half: number; opacity: number; pour?: boolean; driven?: boolean };
// (Rain's are thin and faint, a pixel or less, however near: a drop is a millimetre or two of water, its streak mostly what is behind it. The owner, 2026-12-07: "more thin and realistic".)
const RAIN: Record<'far' | 'near', Layer[]> = {
  far: [
    { z: 16, column: 3.6, period: 66, half: 0.28, opacity: 0.28 },
    { z: 9, column: 5, period: 100, half: 0.3, opacity: 0.34 },
    { z: 5.5, column: 7.5, period: 150, half: 0.33, opacity: 0.4 },
    { z: 7, column: 6, period: 120, half: 0.32, opacity: 0.37, pour: true },
  ],
  near: [
    { z: 2.8, column: 12, period: 230, half: 0.38, opacity: 0.43 },
    { z: 1.6, column: 21, period: 400, half: 0.48, opacity: 0.44 },
    { z: 3.6, column: 9.5, period: 190, half: 0.36, opacity: 0.42, pour: true },
    { z: 2.1, column: 16, period: 310, half: 0.43, opacity: 0.43, pour: true },
  ],
};
const SNOW: Record<'far' | 'near', Layer[]> = {
  far: [
    { z: 9, column: 12, period: 16, half: 0.9, opacity: 0.65 },
    { z: 5, column: 18, period: 24, half: 1.4, opacity: 0.76 },
    { z: 9, column: 6, period: 70, half: 0.8, opacity: 0.6, driven: true },
    { z: 5, column: 9, period: 120, half: 1.1, opacity: 0.66, driven: true },
  ],
  near: [
    { z: 2.8, column: 30, period: 40, half: 2.2, opacity: 0.84 },
    { z: 1.6, column: 54, period: 68, half: 3.4, opacity: 0.88 },
    { z: 2.8, column: 13, period: 200, half: 1.6, opacity: 0.7, driven: true },
    { z: 1.6, column: 24, period: 340, half: 2.4, opacity: 0.74, driven: true },
  ],
};
const HAIL: Record<'far' | 'near', Layer[]> = {
  far: [{ z: 7, column: 16, period: 190, half: 0.9, opacity: 0.8 }],
  near: [{ z: 3, column: 30, period: 330, half: 1.7, opacity: 0.9 }, { z: 1.7, column: 58, period: 560, half: 2.7, opacity: 0.95 }],
};

/** A colour in the scene's light, `more` of it (it catches the light from all round). */
const litBy = (light: Rgb, c: Rgb, more: number): Rgb => {
  const k = (v: number) => Math.min(1, ((1 + more) * v) / 255);
  return { r: c.r * k(light.r), g: c.g * k(light.g), b: c.b * k(light.b) };
};

/** Raindrops and spray in the light; a violent storm's (`white` 0 to 1) are torn white. */
export const sprayIn = (light: Rgb, white = 0): Rgb => litBy(light, { r: 205, g: 215, b: 230 }, 0.25 + 0.3 * white);

/** What falls in a weather, behind the gate, in front of it, and what it makes of the ground it lands on. `wind`: the wind across the view at the gate, m/s (its sign the way it blows: right positive). */
export function dropsOf(
  w: Pick<Weather, 'rain' | 'snow' | 'hail' | 'lightning' | 'power' | 'liquid'>,
  scene: { light: Rgb; gravity: number; density: number; wind: number; ground: number; horizon: number },
): { far: DropsLook[]; near: DropsLook[]; ground: DropsLook[] } {
  const out: { far: DropsLook[]; near: DropsLook[]; ground: DropsLook[] } = { far: [], near: [], ground: [] };
  const lit = (c: Rgb, more: number) => litBy(scene.light, c, more);
  const slant = (speed: number, reach: number) => -clamp((Math.atan2(scene.wind * reach, speed) * 180) / Math.PI, -72, 72);
  const rate = rainRate(w);
  const share = w.rain + w.snow > 0 ? w.rain / (w.rain + w.snow) : 0;
  const rain = rate * share;
  const base = { gusty: smooth(2, 12, Math.abs(scene.wind)), whips: smooth(21, 32, Math.abs(scene.wind)), near: false, ground: scene.ground, horizon: scene.horizon, sweep: (scene.wind < 0 ? -1 : 1) * (70 + 26 * Math.min(45, Math.abs(scene.wind))) };
  if (rain > 0.03) {
    // (Methane's drops are three times as big, and fall like snow under Titan's gravity.)
    const methane = w.liquid === 'methane';
    const speed = dropSpeed(dropSize(rain) * (methane ? 2.5 : 1), scene.gravity, scene.density);
    const density = dropDensity(rain);
    const pour = pourDensity(rain);
    // A drizzle's drops are fine: each a little fainter.
    const fine = 0.7 + 0.3 * smooth(0.2, 5, rain);
    const look = (layers: Layer[]): DropsLook => ({
      what: 'rain',
      layers: layers
        .filter((l) => !l.pour || pour > 0)
        .map((l) => ({ column: l.column, period: l.period, half: l.half * (methane ? 2.8 : 0.92 + 0.16 * smooth(5, 120, rain)), speed: (speed * FOCAL) / l.z, length: Math.min(l.period * 0.62, (speed * FOCAL * BLUR) / l.z), density: l.pour ? pour : density, opacity: l.opacity * fine })),
      color: methane ? lit({ r: 225, g: 170, b: 105 }, 0.25) : sprayIn(scene.light, smooth(90, 220, rain)),
      // (A drop is carried nearly as fast as the wind blows at its height.)
      angle: slant(speed, 0.6),
      sheets: smooth(8, 70, rain),
      splash: 0,
      spray: 0,
      ...base,
    });
    out.far.push(look(RAIN.far));
    out.near.push({ ...look(RAIN.near), near: true });
    out.ground.push({ ...look([]), splash: clamp(density * 1.15), spray: smooth(25, 190, rain) });
  }
  const snow = rate * (1 - share);
  if (snow > 0.02) {
    // Flakes fall at a metre or so a second whatever falls: a gale drives them level, streaks of white; with it the
    // snow it lifts off the ground, low sheets of it racing past.
    const speed = 1.3 * clamp(Math.sqrt(scene.gravity / Math.max(0.05, scene.density)), 0.5, 1.8);
    const gale = smooth(8, 20, Math.abs(scene.wind));
    const density = clamp((snow / 14) ** 0.6 + 0.4 * gale);
    const look = (layers: Layer[]): DropsLook => ({
      what: 'snow',
      layers: layers
        .filter((l) => (l.driven ? gale > 0.01 : gale < 0.99))
        .map((l) => {
          const pace = (Math.hypot(speed, scene.wind * 0.6) * FOCAL) / l.z / (l.driven ? 1.6 : 2.4);
          return { column: l.column, period: l.period, half: l.half, speed: pace, length: l.driven ? Math.min(0.6 * l.period, pace * BLUR) : 0, density: density * (l.driven ? gale : 1 - gale), opacity: l.opacity };
        }),
      color: lit({ r: 255, g: 255, b: 255 }, 0.25),
      angle: slant(speed, 0.35),
      sheets: smooth(4, 14, snow) * smooth(6, 16, Math.abs(scene.wind)),
      splash: 0,
      spray: 0,
      ...base,
    });
    out.far.push(look(SNOW.far));
    out.near.push({ ...look(SNOW.near), near: true });
    if (gale > 0.01) out.ground.push({ ...look([]), spray: gale });
  }
  if (w.hail > 0.02) {
    // Pellets a centimetre or so across, heavier than the drops: faster, straighter.
    const speed = 14 * clamp(Math.sqrt(scene.gravity / Math.max(0.05, scene.density)), 0.5, 1.8);
    const look = (layers: Layer[]): DropsLook => ({
      what: 'hail',
      layers: layers.map((l) => ({ column: l.column, period: l.period, half: l.half * (0.8 + 0.4 * smooth(1, 4, w.power)), speed: (speed * FOCAL) / l.z, length: l.half * 9, density: clamp(0.1 + 0.5 * w.hail * Math.min(1.6, w.power ** 0.4)), opacity: l.opacity })),
      color: lit({ r: 246, g: 250, b: 255 }, 0.45),
      angle: slant(speed, 0.6),
      sheets: 0.4,
      splash: 0,
      spray: 0,
      ...base,
    });
    out.far.push(look(HAIL.far));
    out.near.push({ ...look(HAIL.near), near: true });
  }
  return out;
}

/**
 * How much snow a gale lifts and drives along, 0 to 1 (`Weather`'s snow and wind): a blizzard's is a whiteout on the
 * worlds of the strongest winds.
 */
export const drivenSnow = (w: Pick<Weather, 'snow' | 'wind' | 'power'>) => clamp(1.3 * w.snow) * smooth(12, 36, windSpeed(w.wind, w.power));

/**
 * How much of what lies between two distances (km) a rain or a snowfall hides, 0 to 1: the light lost on the way, by
 * how much falls (rain's dimming goes as its 0.63 power; snow hides three times as much for its water). Less than the
 * real one in an ordinary rain, the far kilometres counted short: the art keeps the mountains faint in it, gone in a
 * downpour; nearly the real one in the worst, where hardly half a kilometre shows.
 */
export function rainVeil(w: Pick<Weather, 'rain' | 'snow' | 'lightning' | 'wind' | 'power'>, from: number, to: number): number {
  const rate = rainRate(w);
  if (rate <= 0) return 0;
  const snow = w.snow / Math.max(1e-6, w.rain + w.snow);
  const reach = (km: number) => 3 * Math.log(1 + km / 3);
  const dims = (0.055 + 0.12 * smooth(30, 200, rate)) * (1 + 2 * snow) * rate ** 0.63 + 8 * drivenSnow(w);
  return 1 - Math.exp(-dims * Math.max(0, reach(to) - reach(from)));
}
