// The world the free camera walks in (CameraTrial.tsx) and the event horizon's tool shows its gate in (Kawoosh.tsx): its sky and its light at a moment, its
// colours; where its gate stands once its planet is made (planet.ts ENV).
import { landCover, seededAddress, skyClock, starSystem, systemBodies, weatherAt, windSpeed, type Biome, type Rgb, type Variant, type WeatherKind } from '@stargate/shared';
import { plainLight, skyExposure, skyLook, starColor } from '../../lib/atmosphere.ts';
import { cloudColors } from '../../lib/glDecks.ts';
import { parseColor } from '../../lib/glPath.ts';
import { decksOf } from '../../lib/skyDecks.ts';
import { weatherAir, weatherLook } from '../../lib/weather.ts';
import type { SkyNow } from './glSky360.ts';
import { airLayers } from './air.ts';
import { RADIUS, frameAt, outOf, type V3 } from './globe.ts';
import { DAY } from './globeGlsl.ts';
import type { Colors } from './glTrial.ts';
import { lightOf, type LandLight } from './light.ts';
import { BODY, ENV, SEED, onPlaced } from './planet.ts';

export { ENV, SEED };
/** Its gate's address and point of origin. */
export const GATE = seededAddress(SEED);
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
/** A body of the 2D sky as the gate's view has it, turned so much. */
function faced<T extends { across: number; ahead: number }>(b: T): T {
  const [c, s] = [Math.cos(facing), Math.sin(facing)];
  return { ...b, across: c * b.across - s * b.ahead, ahead: c * b.ahead + s * b.across };
}
/** The sky's clock with its bodies where the gate's view has them. */
function clockAt(time: number) {
  const clock = skyClock(ENV, SEED, time);
  return facing === 0 ? clock : { ...clock, sun: faced(clock.sun), moons: clock.moons.map(faced) };
}
type SkyThere = SkyNow & { light: LandLight; shade: { cover: number; wind: [number, number] }; wind: [number, number, number] };
/** A body of the gate's sky as another place of the planet has it (`up`: the way there from its middle). */
function from<T extends { altitude: number; across: number; ahead: number }>(up: V3, b: T): T {
  const [across, high, back] = outOf(frameAt(up), [b.across, Math.sin((b.altitude * Math.PI) / 180), -b.ahead]);
  return { ...b, across, ahead: -back, altitude: (Math.asin(Math.min(1, Math.max(-1, high))) * 180) / Math.PI };
}
/** The sky at a moment, as the game works it out (src/tuner/skies.ts does the same); `there`: elsewhere on the planet than at the gate, its hour and its light with it, the clouds going on (`was`). */
export function skyAt(time: number, kind: WeatherKind, there?: { up: V3; was: SkyNow }): SkyThere {
  const here = clockAt(time);
  const clock = there ? { ...here, sun: from(there.up, here.sun), moons: here.moons.map((m) => from(there.up, m)) } : here;
  const way = (b: { altitude: number; across: number; ahead: number }) => [b.across, Math.sin((b.altitude * Math.PI) / 180), b.ahead] as const;
  const w = weatherAt(ENV, SEED, time, kind);
  const look = weatherLook(skyLook(weatherAir(ENV, w), clock), w);
  const moonless = weatherLook(skyLook(weatherAir(ENV, w), { ...clock, moons: [] }), w);
  const decks = decksOf(w, ENV, SEED, BODY);
  const { low, convection } = decks;
  const blown = Math.hypot(...low.wind) || 1;
  const moons = clock.moons.map((m) => ({ at: way(m), size: m.size, tint: m.tint }));
  const c = cloudColors(look, { altitude: clock.sun.altitude, hidden: 0, planet: BODY.radiusKm });
  const css = (v: Rgb) => `rgb(${Math.round(v.r)}, ${Math.round(v.g)}, ${Math.round(v.b)})`;
  return {
    look,
    picked: there ? there.was.picked : ++picked,
    clouds: {
      // (Seen level, the clouds are all far ones: with the whole air before them they were the horizon's colour, not white.)
      decks: { ...decks, air: { ...decks.air, gas: decks.air.gas * 0.35, dust: decks.air.dust * 0.35 } },
      colors: { lit: css(c.lit), body: css(c.body), shade: css(c.shade), haze: css(look.horizon), sunset: look.sun.cast },
      sun: [...way(clock.sun), look.sun.opacity * look.sun.reach],
      planet: BODY.radiusKm,
      veil: { color: look.overcast.color, opacity: look.overcast.opacity * 0.3 },
    },
    sun: way(clock.sun),
    moons,
    latitude: ENV.day.latitude,
    turned: (clock.starRotation * Math.PI) / 180,
    facing,
    light: lightOf({ light: of(look.light), moonless: of(moonless.light), sky: parseColor(look.stops[1]!.color).slice(0, 3) as [number, number, number], sun: way(clock.sun), moons, shows: look.sun.shows * (1 - look.overcast.opacity), wash: look.wash }),
    shade: { cover: Math.min(1, Math.max(low.cover, 0.9 * convection.share)), wind: STILL_PLANTS ? [0, 0] : [low.wind[0] * 1000, -low.wind[1] * 1000] },
    wind: [low.wind[0] / blown, -low.wind[1] / blown, STILL_PLANTS ? 0 : Math.min(0.9, 0.12 + windSpeed(w.wind, w.power) / 22)],
  };
}
/** The light on level ground by the sun's height (globeGlsl.ts `dayAt`), in two rows: as the 2D scene has it, without its moons; as it is from space, for an eye that isn't used to the dark. */
function dayTable(kind: WeatherKind, time: number): Float32Array {
  const w = weatherAt(ENV, SEED, time, kind);
  const [air, clock] = [weatherAir(ENV, w), { ...skyClock(ENV, SEED, time), moons: [] }];
  // (From space its clouds are drawn over it.)
  const clear = { ...ENV, atmosphere: { ...ENV.atmosphere, clouds: 0 } };
  const out = new Float32Array(DAY.wide * 2 * 4);
  for (let i = 0; i < DAY.wide; i++) {
    const altitude = DAY.low + ((DAY.high - DAY.low) * i) / (DAY.wide - 1);
    out.set([...of(weatherLook(skyLook(air, { ...clock, sun: { ...clock.sun, altitude } }), w).light), 1], i * 4);
    const plain = plainLight(clear, altitude);
    // (Its brightness as the eye has it, little of its colour but when the sun is low: the air between is seen through once more.)
    const bright = Math.max(1e-6, 0.2126 * plain[0] + 0.7152 * plain[1] + 0.0722 * plain[2]);
    out.set([...plain.map((c) => Math.min(1, 1.2 * bright ** 0.5 * (1 + (c / bright - 1) * (0.6 - 0.45 * smooth(2, 25, altitude))) * smooth(-9, 2, altitude))), 1], (DAY.wide + i) * 4);
  }
  return out;
}
const AIR = airLayers(ENV, BODY.scaleHeight * 1000, RADIUS);
let system: ReturnType<typeof systemBodies> | null = null;
const systemNow = () => (system ??= systemBodies(starSystem(ENV, SEED), ENV, SEED));
/** How many times as big as it is the sky shows the sun and the moons from the ground (as the 2D scene does). */
const SHOWN = 0.022 / 0.00465;
/** What the planet is seen with from above (glSky360.ts): its air, its light, where the sun and the moons are, as the gate's land has them: m, real sizes. */
export function globeAt(time: number, kind: WeatherKind) {
  const clock = clockAt(time);
  const way = (b: { altitude: number; across: number; ahead: number }): V3 => [b.across, Math.sin((b.altitude * Math.PI) / 180), -b.ahead];
  const w = weatherAt(ENV, SEED, time, kind);
  const { low, convection } = decksOf(w, ENV, SEED, BODY);
  return {
    air: AIR,
    day: dayTable(kind, time),
    star: starColor(ENV.star.temperature).map((c) => c * ENV.star.insolation) as unknown as V3,
    exposure: skyExposure(ENV),
    sun: way(clock.sun),
    moons: clock.moons.map((m, i) => {
      const body = systemNow().bodies.find((b) => b.skyMoon === i);
      const far = (body?.orbit?.distance ?? 0.0025) * 149_597_870_700;
      return { at: way(m).map((c) => c * far) as unknown as V3, radius: (body?.world?.radiusKm ?? 1700) * 1000, shown: SHOWN };
    }),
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
  system = null;
});
