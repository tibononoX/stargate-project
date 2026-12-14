// The world the free camera walks in (CameraTrial.tsx) and the event horizon's tool shows its gate in (Kawoosh.tsx): its sky and its light at a moment, its
// colours; where its gate stands once its planet is made (planet.ts ENV).
import { landCover, weatherAt, windSpeed, type Biome, type MoonView, type Rgb, type SkyClock, type Variant, type WeatherKind } from '@stargate/shared';
import { nightGlow, optics, plainLight, skyExposure, skyLook, starColor } from '../../lib/atmosphere.ts';
import { parseColor } from '../../lib/glPath.ts';
import { decksOf } from '../../lib/skyDecks.ts';
import { weatherAir, weatherLook } from '../../lib/weather.ts';
import type { SkyNow } from './glSky360.ts';
import { airLayers } from './air.ts';
import { RADIUS, UP, frameAt, outOf, planetMade, type V3 } from './globe.ts';
import { covered, heavensAt, litShare, sunOnMoon, type Heavens } from './heavens.ts';
import { DAY } from './globeGlsl.ts';
import type { Colors } from './glTrial.ts';
import { lightOf, type LandLight } from './light.ts';
import { BODY, ENV, SEED, onPlaced } from './planet.ts';

export { ENV, SEED };
let picked = 0;
const of = (c: Rgb, k = 1): [number, number, number] => [(c.r / 255) * k, (c.g / 255) * k, (c.b / 255) * k];
const STILL_PLANTS = new URLSearchParams(location.search).has('still') || matchMedia('(prefers-reduced-motion: reduce)').matches;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/**
 * How far the gate's view is turned from the 2D's (which faces the equator), to its right, radians: where the planet placed it (globe.ts `planet`), its sky
 * turned with it. 0 till the free camera sets it: the event horizon's tool has the 2D's.
 */
let facing = 0;
export const faceTo = (turned: number) => {
  facing = turned;
};
/** The sky's bodies where they really are at a moment (heavens.ts), the gate's latitude its map's, its view turned as the planet placed it. */
let lastHeavens: { time: number; facing: number; heavens: Heavens } | null = null;
function heavensNow(time: number): Heavens {
  if (lastHeavens?.time === time && lastHeavens.facing === facing) return lastHeavens.heavens;
  const heavens = heavensAt(ENV, SEED, time, planetMade()?.place.latitude ?? ENV.day.latitude, facing);
  lastHeavens = { time, facing, heavens };
  return heavens;
}
type SkyThere = SkyNow & { light: LandLight; wind: [number, number, number] };
/** A moon in its world's shadow, lit only by its world's sunsets all round it: a dim copper. */
const UMBRA: V3 = [0.11, 0.035, 0.012];
/** The Sun's radius in the sky from Earth, radians: what the game's sky measures its bodies' sizes by (shared MoonView `size`). */
const SUN_SIZE = 0.00465;
/**
 * The sky as it is seen from a place of the planet's ground (`up`: the way there from its middle, as the gate's land has it), in the game's terms (its
 * SkyClock: each body's height, and where it is across and ahead as the ground there lies, x right and z back), from the bodies where they are: the
 * moons from where one stands (as near as they are, they are not quite where they are from the gate), lit as they are from there, as big; how much of
 * the sun a moon hides (`eclipsed`); how much of the sun's light reaches each moon (`lit`: its world's shadow).
 */
function clockFrom(time: number, up: V3): SkyClock & { eclipsed: number; lit: number[]; heavens: Heavens } {
  const h = heavensNow(time);
  const frame = frameAt(up);
  const local = (v: V3) => {
    const [across, high, back] = outOf(frame, v);
    return { altitude: (Math.asin(Math.min(1, Math.max(-1, high))) * 180) / Math.PI, across, ahead: -back };
  };
  const eye: V3 = [up[0] * RADIUS, up[1] * RADIUS, up[2] * RADIUS];
  let eclipsed = 0;
  const moons: MoonView[] = h.moons.map((m) => {
    const to = m.at.map((c, i) => c - eye[i]!);
    const far = Math.hypot(...to);
    const way = to.map((c) => c / far) as unknown as V3;
    const wide = m.radius / far;
    eclipsed = Math.max(eclipsed, covered(h.sunRadius, wide, Math.acos(Math.min(1, Math.max(-1, way[0] * h.sun[0] + way[1] * h.sun[1] + way[2] * h.sun[2])))));
    return { ...local(way), illumination: litShare(m.at, eye, h.sun), waxing: m.elongation < Math.PI, size: wide / SUN_SIZE, tint: m.tint };
  });
  return { phase: h.phase, hour: h.hour, sun: local(h.sun), moons, starRotation: 0, eclipsed, lit: h.moons.map((m) => sunOnMoon(m.at, m.radius, h.sun, h.sunRadius, RADIUS)), heavens: h };
}
/** The sky at a moment, as the game works it out (src/tuner/skies.ts does the same); `there`: elsewhere on the planet than at the gate, its hour and its light with it, the clouds going on (`was`). */
export function skyAt(time: number, kind: WeatherKind, there?: { up: V3; was: SkyNow }): SkyThere {
  const clock = clockFrom(time, there ? there.up : UP);
  const way = (b: { altitude: number; across: number; ahead: number }) => [b.across, Math.sin((b.altitude * Math.PI) / 180), b.ahead] as const;
  const w = weatherAt(ENV, SEED, time, kind);
  // (A moon in its world's shadow gives as little light as it gets: lib/atmosphere.ts by how lit it is.)
  const shown = { ...clock, moons: clock.moons.map((m, i) => ({ ...m, illumination: m.illumination * (clock.lit[i] ?? 1) })) };
  const look = weatherLook(skyLook(weatherAir(ENV, w), shown, null, clock.eclipsed), w);
  const moonless = weatherLook(skyLook(weatherAir(ENV, w), { ...shown, moons: [] }, null, clock.eclipsed), w);
  const decks = decksOf(w, ENV, SEED, BODY);
  const { low, convection } = decks;
  const blown = Math.hypot(...low.wind) || 1;
  const moons = clock.moons.map((m, i) => ({ at: way(m), size: m.size, tint: m.tint, lit: clock.lit[i] ?? 1 }));
  return {
    look,
    picked: there ? there.was.picked : ++picked,
    sun: way(clock.sun),
    moons,
    // (The stars where they are among the bodies: from the land's ways to the system's, by columns.)
    stars: clock.heavens.axes.flat(),
    sunRadius: clock.heavens.sunRadius,
    umbra: ENV.atmosphere.pressure > 0.003 ? UMBRA : [0, 0, 0],
    eclipsed: clock.eclipsed,
    light: lightOf({ light: of(look.light), moonless: of(moonless.light), sky: parseColor(look.stops[1]!.color).slice(0, 3) as [number, number, number], sun: way(clock.sun), moons, shows: look.sun.shows * (1 - look.overcast.opacity), wash: look.wash }),
    wind: [low.wind[0] / blown, -low.wind[1] / blown, STILL_PLANTS ? 0 : Math.min(0.9, 0.12 + windSpeed(w.wind, w.power) / 22)],
  };
}
/**
 * How far the moment may go before the light's table is worked out again, ms of its time: it changes only with the weather and the air (the sun's height is
 * its column), and working it out takes some 4 ms, too much for every beat as Play in 3D's clock runs (dayClock.ts).
 */
const DAY_TABLE_EVERY = 30_000;
let lastDay: { kind: WeatherKind; time: number; placed: number; table: Float32Array } | null = null;
let placedCount = 0;
/** The light on level ground by the sun's height (globeGlsl.ts `dayAt`), in two rows: as the 2D scene has it, without its moons; as it is from space, for an eye that isn't used to the dark. */
function dayTable(kind: WeatherKind, time: number): Float32Array {
  if (lastDay?.kind === kind && lastDay.placed === placedCount && Math.abs(time - lastDay.time) < DAY_TABLE_EVERY) return lastDay.table;
  const table = dayTableAt(kind, time);
  lastDay = { kind, time, placed: placedCount, table };
  return table;
}
/** Whether the world has no air at all. */
const AIRLESS = ENV.atmosphere.pressure <= 0;
/** How far under the horizon the far land's daylight lasts, and over it it is full, degrees: with air (its twilight), and with none (half its sun's disc). */
export const TWILIGHT = { below: 9, above: 2, airless: 0.5 } as const;
function dayTableAt(kind: WeatherKind, time: number): Float32Array {
  const w = weatherAt(ENV, SEED, time, kind);
  const [air, clock] = [weatherAir(ENV, w), { ...clockFrom(time, UP), moons: [] }];
  // (From space its clouds are drawn over it.)
  const clear = { ...ENV, atmosphere: { ...ENV.atmosphere, clouds: 0 } };
  const out = new Float32Array(DAY.wide * 2 * 4);
  for (let i = 0; i < DAY.wide; i++) {
    const altitude = DAY.low + ((DAY.high - DAY.low) * i) / (DAY.wide - 1);
    out.set([...of(weatherLook(skyLook(air, { ...clock, sun: { ...clock.sun, altitude } }), w).light), 1], i * 4);
    const plain = plainLight(clear, altitude);
    // (Its brightness as the eye has it, little of its colour but when the sun is low: the air between is seen through once more. With no air, no twilight
    // and nothing between: its light the same colour at every height of the sun, gone as its disc sets (TWILIGHT); it had lit a blue band past the
    // terminator of an airless world, the owner's video of P3W-451, 2026-12-14.)
    const bright = Math.max(1e-6, 0.2126 * plain[0] + 0.7152 * plain[1] + 0.0722 * plain[2]);
    const [tinted, lit] = AIRLESS ? [0.15, smooth(-TWILIGHT.airless, TWILIGHT.airless, altitude)] : [0.6 - 0.45 * smooth(2, 25, altitude), smooth(-TWILIGHT.below, TWILIGHT.above, altitude)];
    out.set([...plain.map((c) => Math.min(1, 1.2 * bright ** 0.5 * (1 + (c / bright - 1) * tinted) * lit)), 1], (DAY.wide + i) * 4);
  }
  return out;
}
const AIR = airLayers(ENV, BODY.scaleHeight * 1000, RADIUS);
/** The 3D sky's exposure, a share of the 2D's (glSky360.ts: a day's eye; it adapts from there). */
const EYE = 0.55;
/**
 * The air's own glow at night (airglow: docs/REAL_SKY_PLAN.md phase 4), in its layer's middle, per radius: as bright, straight up, as Earth's (some 1e-4 cd/m², 8e-10
 * of the Sun's light from Earth a steradian), in the colour of the world's air at night (lib/atmosphere.ts nightGlow); none without air.
 */
function airglowOf(): { light: V3; at: [number, number] } {
  const at = AIR.glow;
  const k = ENV.atmosphere.pressure > 0.003 ? 8e-10 / (at[1] * Math.sqrt(Math.PI)) : 0;
  return { light: nightGlow(ENV.atmosphere).map((c) => c * k) as unknown as V3, at };
}
/** How much the air bends light near the horizon, Earth's 1 (its refractivity, by its column and what it is made of). */
const REFRACT = Math.min(2.5, Math.sqrt((optics(ENV.atmosphere).rayleigh[1] / 0.097) * ENV.atmosphere.pressure));
/**
 * The brightest moon's light on the air (docs/REAL_SKY_PLAN.md phase 4), as a share of the star's: a ball's as lit as it is (Lambert's sphere, (2/3) a (R/d)² times
 * its phase), its albedo the sky's moons' (glSky360.ts), as much of the sun as reaches it; its way from the planet's middle.
 */
function moonLightOf(h: Heavens): { at: V3; light: V3; which: number } {
  let best = { at: [0, 1, 0] as V3, light: [0, 0, 0] as V3, k: 0, which: -1 };
  for (const [i, m] of h.moons.entries()) {
    const far = Math.hypot(...m.at);
    const way = m.at.map((c) => c / far) as unknown as V3;
    // (Its phase angle: between the sun from it and the planet from it.)
    const alpha = Math.acos(Math.max(-1, Math.min(1, -(way[0] * h.sun[0] + way[1] * h.sun[1] + way[2] * h.sun[2]))));
    const phase = (Math.sin(alpha) + (Math.PI - alpha) * Math.cos(alpha)) / Math.PI;
    const k = (2 / 3) * 0.15 * (m.radius / far) ** 2 * phase * sunOnMoon(m.at, m.radius, h.sun, h.sunRadius, RADIUS);
    if (k > best.k) best = { at: way, light: [0.87, 0.863 - 0.118 * m.tint, 0.839 - 0.29 * m.tint].map((c) => c * k) as unknown as V3, k, which: i };
  }
  // (Which it is among the heavens' moons, the sky's too (skyAt's moons, in the same order): its way where the eye is, for the land's light.)
  return { at: best.at, light: best.light, which: best.which };
}
/**
 * How far the eye opens by day (the 2D's curve, lib/atmosphere.ts skyExposure); with no air, as for the same sunlit ground under Earth's: the 2D's curve,
 * with no sky to read, opened it all the way (200 times: 250 times world 3000's), its sun's glare, its stars and its moons blown white and the black of an
 * airless sky a dark blue (P3W-451, 2026-12-13).
 */
const EARTH_AIR = { pressure: 1, gases: { n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0, h2o: 0.01, so2: 0 }, dust: 0.05, haze: 0, clouds: 0 };
export const EXPOSED = ENV.atmosphere.pressure > 0 ? skyExposure(ENV) : skyExposure({ ...ENV, atmosphere: EARTH_AIR });
/** What the planet is seen with from above (glSky360.ts): its air, its light, where the sun and the moons are, as the gate's land has them (from its ground, m), as big as they are. */
export function globeAt(time: number, kind: WeatherKind) {
  const h = heavensNow(time);
  const w = weatherAt(ENV, SEED, time, kind);
  const { low, convection } = decksOf(w, ENV, SEED, BODY);
  return {
    moonLight: moonLightOf(h),
    airglow: airglowOf(),
    refract: REFRACT,
    air: AIR,
    day: dayTable(kind, time),
    star: starColor(ENV.star.temperature).map((c) => c * ENV.star.insolation) as unknown as V3,
    // (Less than the 2D's: its curve whitens a bright blue sky, this one keeps it blue, so the same exposure ran it into its shoulder, the sun's aureole a white blot.)
    exposure: EXPOSED * EYE,
    sun: h.sun,
    sunRadius: h.sunRadius,
    moons: h.moons.map((m) => ({ at: [m.at[0], m.at[1] - RADIUS, m.at[2]] as V3, radius: m.radius, lit: sunOnMoon(m.at, m.radius, h.sun, h.sunRadius, RADIUS) })),
    cover: Math.min(1, Math.max(low.cover, 0.9 * convection.share, ENV.atmosphere.clouds * 0.9)),
    drift: (time / 3_600_000) % 1000,
  };
}
export type GlobeNow = ReturnType<typeof globeAt>;
/** A seasonal land's summer look (shared calendar.ts SEASONAL_BIOMES). */
const SUMMER: Partial<Record<Biome, Variant>> = { forest: 'mixed', taiga: 'spruce', tundra: 'summer', savanna: 'green' };
/** As the 2D scene paints its world in its summer: where its gate stands, once its planet is made (planet.ts ENV). */
function coloursOf(): Colors {
  const cover = landCover({ ...ENV, variant: SUMMER[ENV.biome] ?? ENV.variant }, SEED);
  return { grass: of(cover.grass), soil: [0.4, 0.325, 0.22], leaf: of(cover.forest, 1.3), leaf2: of(cover.forest, 1.02), rock: of(cover.rock), tuft: of(cover.grass, 1.1), moss: of(cover.grass, 0.78), bark: [0.29, 0.21, 0.155], floor: [0.33, 0.25, 0.155] };
}
export const COLORS: Colors = coloursOf();
onPlaced(() => {
  Object.assign(COLORS, coloursOf());
  lastHeavens = null;
  placedCount++;
});
