// The air's own limit on the puddle jumper's speed, in Play in 3D (the owner, 2026-12-14: "Take the atmosphere density into account now, so that sea level
// flight makes the jumper go roughly 2.x the speed of sound in the atmosphere. Atmosphereless planets won't have that limit, it should be dynamic depending
// on the atmo parameters"; then "Make it so its sea level max speed be 1.5x the speed of sound"): its drive pushing as hard as it can against the air's
// drag, which grows as the air's density times the square of the speed, it goes as fast as the square root of how thin the air is: Mach 1.5 in an air as
// dense as Earth's at sea level, faster in a thinner one and as it climbs
// (the air thinning by its scale height), as fast as it likes with none. Its speed of sound the air's at its ground's warmth, from its gases (Play in 3D's
// own: the 2D game's sound keeps its own, lib/ambience/world.ts). Pure.
import { meanMolarMass, normalizedGases, type Atmosphere, type Gas } from '@stargate/shared';

/** As fast as so many times the speed of sound in an air as dense as Earth's at sea level (`earth`, kg/m³). */
export const AIR_SPEED = { mach: 1.5, earth: 1.225 } as const;
/** Each gas's heat capacity ratio. */
const GAMMA: Record<Gas, number> = { n2: 1.4, o2: 1.4, ar: 1.67, co2: 1.29, ch4: 1.31, h2o: 1.33, so2: 1.29 };
/** Under this pressure (atm), no air to speak of (as the planet's body has it: shared system.ts, its scale height none). */
const AIRLESS = 0.003;

/** A world's air for the jumper: its density at its sea, kg/m³, and its pressure, hPa; how fast it thins with height, m per e-fold; its speed of sound, m/s. None without air. */
export type AirSpeed = { sea: number; hpa: number; scale: number; sound: number } | null;

/** A world's air, from its atmosphere, its ground's warmth (°C) and its scale height (km: the planet's body's). */
export function airSpeedOf(atmosphere: Atmosphere, celsius: number, scaleKm: number): AirSpeed {
  if (atmosphere.pressure < AIRLESS || scaleKm <= 0) return null;
  const kelvin = Math.max(30, celsius + 273.15);
  const molar = meanMolarMass(atmosphere) / 1000 || 0.029;
  const x = normalizedGases(atmosphere);
  const gamma = (Object.keys(GAMMA) as Gas[]).reduce((sum, gas) => sum + x[gas] * GAMMA[gas], 0) || 1.4;
  return { sea: (atmosphere.pressure * 101_325 * molar) / (8.314 * kelvin), hpa: atmosphere.pressure * 1013.25, scale: scaleKm * 1000, sound: Math.sqrt((gamma * 8.314 * kelvin) / molar) };
}

/** The air's density so high over its sea, kg/m³. */
export const densityAt = (air: AirSpeed, altitude: number): number => (air ? air.sea * Math.exp(-Math.max(0, altitude) / air.scale) : 0);

/**
 * How much of the air over the ground is over a place so high over it, 0 to 1 (as much of the sky's light, which lights the ground, it gets from above:
 * docs/jumper-plan/12 phase 1); none without air.
 */
export const airOver = (air: AirSpeed, altitude: number): number => (air ? Math.exp(-Math.max(0, altitude) / air.scale) : 0);

/** The air's pressure so high over its sea, hPa (its HUD: the owner, "Show the atmosphere density in hPA in the hud"); none without air. */
export const pressureAt = (air: AirSpeed, altitude: number): number => (air ? air.hpa * Math.exp(-Math.max(0, altitude) / air.scale) : 0);

/**
 * Where space begins over a world, m over its sea (the owner, 2026-12-14: "the space mode activation shouldn't be fixed 100km, make it dynamic depending on
 * planets sizes and how thick their atmo is"): the top of its air, where its pressure falls to `AIR_EDGE` (its scale height times how many e-folds that
 * is: an Earth's some 98 km, a Mars's 70, a Venus's 250); never under a least height over its ground (the owner, 2026-12-15: "a minimum height above the
 * ground, calculated based on the planet's gravity/mass"), what decides it on an airless one: as far as its orbital speed goes in `SPACE_TIME` (`orbit`,
 * m/s: √(G·M / R), its gravity and its mass: jumperFly.ts orbitOf; an Earth's 79 km, the Moon's 17), over its highest land (`highest`, m over its sea,
 * where known). Where the jumper is kept from its planet's middle, and flight mode gives way to space mode (docs/jumper-plan/12, jumperSpace.ts `handsAt`).
 */
export const AIR_EDGE = 0.01;
export const SPACE_TIME = 10;
export const spaceFrom = (air: AirSpeed, orbit: number, highest = 0): number =>
  Math.max(Math.max(0, highest) + SPACE_TIME * Math.max(0, orbit), air ? air.scale * Math.log(Math.max(1, air.hpa / AIR_EDGE)) : 0);

/** The fastest the air lets it go so high over its sea, m/s (none without air). */
export const airLimit = (air: AirSpeed, altitude: number): number =>
  air ? AIR_SPEED.mach * air.sound * Math.sqrt(AIR_SPEED.earth / Math.max(1e-12, densityAt(air, altitude))) : Infinity;
