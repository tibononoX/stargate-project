// The numbers a planet's 3D map is made from, set by hand (docs/PLANET_VIEWER_PLAN.md phase 2; the owner's request, 2026-12-09: "so I can test the
// generation algorithm with manual parameters"): each one its seed's until set. The 3D planet viewer's only: the game, Play in 3D and the star system
// viewer never set any. Plain numbers, so that they go to the map's worker and into the address as they are. Pure.
export { REGIMES } from '@stargate/shared';
import { seededPlanet, starSystem, yearOf, type Environment, type IceAges, type PlanetBody, type Regime } from '@stargate/shared';

export const LIVES = ['none', 'microbial', 'complex'] as const satisfies readonly PlanetBody['life'][];
export const ICE_AGES = ['none', 'mild', 'strong'] as const satisfies readonly IceAges[];
export const LONG_SEAS = ['high', 'level', 'low'] as const;

export type Tuning = {
  /** Its body: its size, Earth radii (its gravity and the rest follow, as a world set by hand's: environment.body); its life; how its crust moves. */
  radius?: number;
  life?: PlanetBody['life'];
  regime?: Regime;
  /** Its spin and orbit: its real day, hours; whether it spins backwards; its axis's tilt, degrees; its orbit's eccentricity. */
  dayHours?: number;
  retrograde?: boolean;
  tilt?: number;
  eccentricity?: number;
  /** Its warmth and air: its sunlight, Earth's; its air's pressure, bar; its mean warmth, °C (else as its sunlight and air make it). */
  insolation?: number;
  pressure?: number;
  warmth?: number;
  /** Its water and its age: its water as an even layer, km; its star's age, billions of years; its ice ages; its seas' long phase. */
  water?: number;
  age?: number;
  iceAges?: IceAges;
  longSea?: (typeof LONG_SEAS)[number];
};
export type TuningKey = keyof Tuning;

/** Its world as its seed makes it, with what is set by hand over it: its environment, its body, its star's age. */
export function tunedWorld(seed: number, t: Tuning = {}): { env: Environment; body: PlanetBody; age: number } {
  let env = seededPlanet(seed);
  if (t.radius !== undefined) env = { ...env, body: { radius: t.radius } };
  if (t.pressure !== undefined) env = { ...env, atmosphere: { ...env.atmosphere, pressure: t.pressure } };
  if (t.insolation !== undefined) env = { ...env, star: { ...env.star, insolation: t.insolation } };
  if (t.tilt !== undefined) env = { ...env, year: { ...yearOf(env, seed), tilt: t.tilt } };
  const system = starSystem(env, seed);
  const body: PlanetBody = {
    ...system.planet,
    ...(t.regime !== undefined && { regime: t.regime, tectonics: t.regime === 'plates' }),
    ...(t.dayHours !== undefined && { dayHours: t.dayHours }),
    ...(t.retrograde !== undefined && { retrograde: t.retrograde }),
    ...(t.life !== undefined && { life: t.life }),
  };
  return { env, body, age: t.age ?? system.star.age };
}

/** Only what is set (no key left undefined), so that two tunings that say the same are the same. */
export function setOnly(t: Tuning): Tuning {
  return Object.fromEntries(Object.entries(t).filter(([, v]) => v !== undefined)) as Tuning;
}
