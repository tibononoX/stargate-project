// The forest world the free camera walks in (CameraTrial.tsx) and the event horizon's tool shows its gate in (Kawoosh.tsx): its sky and its light at a moment, its colours.
import { landCover, planetBody, seededAddress, seededPlanet, skyClock, weatherAt, windSpeed, type Rgb, type WeatherKind } from '@stargate/shared';
import { skyLook } from '../../lib/atmosphere.ts';
import { cloudColors } from '../../lib/glDecks.ts';
import { parseColor } from '../../lib/glPath.ts';
import { decksOf } from '../../lib/skyDecks.ts';
import { weatherAir, weatherLook } from '../../lib/weather.ts';
import type { SkyNow } from './glSky360.ts';
import type { Colors } from './glTrial.ts';
import { lightOf, type LandLight } from './light.ts';

export const SEED = 3000;
export const ENV = seededPlanet(SEED);
const BODY = planetBody(ENV, SEED);
/** Its gate's address and point of origin. */
export const GATE = seededAddress(SEED);
let picked = 0;
const of = (c: Rgb, k = 1): [number, number, number] => [(c.r / 255) * k, (c.g / 255) * k, (c.b / 255) * k];
const STILL_PLANTS = new URLSearchParams(location.search).has('still') || matchMedia('(prefers-reduced-motion: reduce)').matches;
/** The sky at a moment, as the game works it out (src/tuner/skies.ts does the same). */
export function skyAt(time: number, kind: WeatherKind): SkyNow & { light: LandLight; shade: { cover: number; wind: [number, number] }; wind: [number, number, number] } {
  const clock = skyClock(ENV, SEED, time);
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
    picked: ++picked,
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
    light: lightOf({ light: of(look.light), moonless: of(moonless.light), sky: parseColor(look.stops[1]!.color).slice(0, 3) as [number, number, number], sun: way(clock.sun), moons, shows: look.sun.shows * (1 - look.overcast.opacity), wash: look.wash }),
    shade: { cover: Math.min(1, Math.max(low.cover, 0.9 * convection.share)), wind: STILL_PLANTS ? [0, 0] : [low.wind[0] * 1000, -low.wind[1] * 1000] },
    wind: [low.wind[0] / blown, -low.wind[1] / blown, STILL_PLANTS ? 0 : Math.min(0.9, 0.12 + windSpeed(w.wind, w.power) / 22)],
  };
}
/** As the 2D scene paints this world in its summer. */
const COVER = landCover({ ...ENV, variant: 'mixed' }, SEED);
export const COLORS: Colors = { grass: of(COVER.grass), soil: [0.4, 0.325, 0.22], leaf: of(COVER.forest, 1.3), leaf2: of(COVER.forest, 1.02), rock: of(COVER.rock), tuft: of(COVER.grass, 1.1), moss: of(COVER.grass, 0.78), bark: [0.29, 0.21, 0.155], floor: [0.33, 0.25, 0.155] };
