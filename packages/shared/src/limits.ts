// What a world can be (docs/PLANET_PLAN.md, the owner's request of 2026-12-05): the full editor and the scene viewer
// keep a world physically possible by default (a box to untick). Its air holds no more of a gas than its warmth lets
// stay airborne: above its saturation pressure a gas condenses (water as rain and ice, carbon dioxide as dry ice,
// methane as Titan's lakes, nitrogen as Triton's frost), the rest of the air making up its share; too cold for the
// air itself, the air thins to what stays (Pluto's). Its water vapour by its warmest part (`dampest`), never chasing the
// cooling it makes itself; a world as its seed made it is always possible. No clouds, haze or blown dust without air. A planet set by hand
// big enough to hold its air (Jeans escape, shared system.ts). Pure, tested.
import { BIOME_AIR, GASES, gateTemperature, normalizedGases, seededPlanet, surfaceTemperature, type Environment, type Gas } from './environment.js';
import { giantAngularRadius } from './giant.js';
import type { Star } from './stars.js';
import { holdRadius, RADIUS_MAX, type StarSystem } from './system.js';

/** Below this pressure (bar), no air to speak of (as system.ts and the decks have it). */
const AIRLESS = 0.003;
const GAS_CONSTANT = 8.314;

/** Clausius-Clapeyron from a reference point (K, bar) with a latent heat (J/mol), up to the critical point (K). */
const curve = (latent: number, kRef: number, pRef: number, critical: number) => (k: number) =>
  k >= critical ? Infinity : pRef * Math.exp((-latent / GAS_CONSTANT) * (1 / k - 1 / kRef));

const WATER_ABOVE_BOILING = curve(40_700, 373.15, 1.041, 647.1);
const CO2_SOLID = curve(25_200, 216.6, 5.18, 304.1);
const CO2_LIQUID = curve(15_300, 216.6, 5.18, 304.1);

const SATURATION: Record<Gas, (kelvin: number) => number> = {
  n2: curve(5_570, 77.4, 1.013, 126.2),
  o2: curve(6_820, 90.2, 1.013, 154.6),
  ar: curve(6_430, 87.3, 1.013, 150.9),
  co2: (k) => (k < 216.6 ? CO2_SOLID(k) : CO2_LIQUID(k)),
  ch4: curve(8_190, 111.7, 1.013, 190.6),
  // Water: Magnus over ice and over water up to its boiling point, then Clausius-Clapeyron to its critical point.
  h2o: (k) => {
    const c = k - 273.15;
    if (c > 100) return WATER_ABOVE_BOILING(k);
    return c < 0 ? 0.0061115 * Math.exp((22.452 * c) / (272.55 + c)) : 0.0061094 * Math.exp((17.625 * c) / (243.04 + c));
  },
  so2: curve(24_900, 263.1, 1.013, 430.8),
};

/** A gas's saturation vapour pressure (bar) at `kelvin`: more of it in the air condenses (Infinity: it can't). */
export function saturation(gas: Gas, kelvin: number): number {
  return SATURATION[gas](Math.max(1, kelvin));
}

/** The same for sums that need a number: past its critical point (water's, 374 °C), as much as just under it. */
export const vapourHeld = (gas: Gas, kelvin: number): number => Math.min(270, saturation(gas, kelvin));

/** The mean warmth of a world's warmest part, its equator (as `gateTemperature` has it), °C: what dries and dampens its air. */
const warmest = (env: Environment) => surfaceTemperature(env) + 20 / (1 + 0.35 * Math.max(0, env.atmosphere.pressure));

/** `env` with that share of water vapour, the rest of its air in its proportions. */
function withVapour(env: Environment, share: number): Environment {
  const x = normalizedGases(env.atmosphere);
  const scale = x.h2o < 1 ? (1 - share) / (1 - x.h2o) : 0;
  return { ...env, atmosphere: { ...env.atmosphere, gases: Object.fromEntries(GASES.map((g) => [g, g === 'h2o' ? share : x[g] * scale])) as Record<Gas, number> } };
}

/** Our warmth is a rough figure: this much more vapour than it would hold is let pass. */
const SLACK = 1.5;
/** A world whose warmest part is colder than this (°C): its vapour warms it no more, whatever is left of it. */
const FROZEN = -20;

/**
 * The largest share of its air a world's water vapour can have. Vapour warms the world that holds it: a little taken away cools
 * it, so that it holds less still, and so on down to an ice world (a swamp under snow at the first slider moved, the owner's
 * bug, 2026-12-07). So what it holds is worked out once, at the warmth it would have as damp as its seed or its biome makes
 * it, not again as it cools: the same whatever its vapour is now. Damp enough to keep itself warm enough: as it is. A
 * world as damp as its seed made it, under a sun as strong, is possible.
 */
function dampest(env: Environment, seed: number): number {
  const p = env.atmosphere.pressure;
  if (p <= 0) return 1;
  const holds = (world: Environment, share: number) => (SLACK * saturation('h2o', warmest(withVapour(world, share)) + 273.15)) / world.atmosphere.pressure;
  const now = normalizedGases(env.atmosphere).h2o;
  if (now <= holds(env, now)) return Math.min(1, holds(env, now));
  const own = seededPlanet(seed);
  const seeds = normalizedGases(own.atmosphere).h2o;
  const over = own.atmosphere.pressure > 0 ? Math.max(1, seeds / holds(own, seeds)) : 1;
  const damp = Math.max(seeds, normalizedGases(BIOME_AIR[env.biome]).h2o);
  let share = Math.min(damp, over * holds(env, damp));
  for (let i = 0; i < 12 && warmest(withVapour(env, share)) < FROZEN && share > over * holds(env, share); i++) share = over * holds(env, share);
  return share;
}

/** The largest share each gas can have: its saturation at the mean warmth; water's `dampest`. */
function caps(env: Environment, seed: number): Record<Gas, number> {
  const kelvin = surfaceTemperature(env) + 273.15;
  const p = env.atmosphere.pressure;
  return Object.fromEntries(GASES.map((g) => [g, g === 'h2o' ? dampest(env, seed) : p > 0 ? saturation(g, kelvin) / p : 1])) as Record<Gas, number>;
}

export type WorldLimits = {
  /** The mean surface temperature they are worked out at, °C. */
  temperature: number;
  /** The largest share of the air each gas can have at its pressure and warmth (1: no limit). */
  gases: Record<Gas, number>;
  /** The largest pressure (bar) its gases can keep at that warmth, in their proportions (Infinity: no limit). */
  pressure: number;
  /** The planet's radius (Earth's): at least what holds its air, at most the editor's largest. */
  radius: [number, number];
  /** Whether it has air enough for clouds, haze and blown dust. */
  airborne: boolean;
};

/** What `env`'s world can be, its other settings as they are (seed: its iron, for the radius). */
export function worldLimits(env: Environment, seed: number): WorldLimits {
  const temperature = surfaceTemperature(env);
  const p = env.atmosphere.pressure;
  const x = normalizedGases(env.atmosphere);
  const cap = caps(env, seed);
  const gases = Object.fromEntries(GASES.map((g) => [g, Math.min(1, cap[g])])) as Record<Gas, number>;
  // The pressure at which the mix's first gas to condense reaches its saturation.
  const pressure = p > 0 ? Math.min(...GASES.filter((g) => x[g] > 0).map((g) => (p * cap[g]) / x[g])) : Infinity;
  return { temperature, gases, pressure, radius: [Math.min(RADIUS_MAX, holdRadius(env, seed)), RADIUS_MAX], airborne: p >= AIRLESS };
}

/**
 * Holds each gas's share of an air at `pressure` (bar) to its `cap`: those over it at their limit, the rest
 * making up the difference in their proportions; when even that can't be (every gas at its limit), the air thins to
 * what stays airborne. Shares sum to 1.
 */
function holdAir(pressure: number, x: Record<Gas, number>, cap: Record<Gas, number>): { pressure: number; x: Record<Gas, number> } {
  const capped = new Set<Gas>();
  for (let i = 0; i <= GASES.length; i++) {
    const fixed = [...capped].reduce((sum, g) => sum + cap[g], 0);
    const free = GASES.filter((g) => !capped.has(g));
    const freeShare = free.reduce((sum, g) => sum + x[g], 0);
    if (fixed >= 1 || freeShare <= 0) break;
    const scale = (1 - fixed) / freeShare;
    const over = free.filter((g) => x[g] * scale > cap[g]);
    if (over.length === 0) return { pressure, x: Object.fromEntries(GASES.map((g) => [g, capped.has(g) ? cap[g] : x[g] * scale])) as Record<Gas, number> };
    for (const g of over) capped.add(g);
  }
  const partial = Object.fromEntries(GASES.map((g) => [g, pressure * Math.min(x[g], cap[g])])) as Record<Gas, number>;
  const total = GASES.reduce((sum, g) => sum + partial[g], 0);
  return { pressure: total, x: Object.fromEntries(GASES.map((g) => [g, total > 0 ? partial[g] / total : x[g]])) as Record<Gas, number> };
}

const sig = (v: number, digits: number) => Number(v.toPrecision(digits));

/**
 * `env` kept within what its world can be (`worldLimits`): what is over a limit brought to it, nothing else touched
 * (a world already possible comes back as it is). The air's warmth depends on its gases (their greenhouse), so a few
 * passes; then no clouds, haze or dust without air, and a radius set by hand grown to hold the air.
 */
export function withinLimits(env: Environment, seed: number): Environment {
  let out = env;
  for (let pass = 0; pass < 3; pass++) {
    const air = out.atmosphere;
    if (air.pressure < AIRLESS) break;
    const cap = caps(out, seed);
    const x = normalizedGases(air);
    // Over by more than rounding: hold it.
    if (GASES.every((g) => x[g] <= cap[g] * 1.005)) break;
    const held = holdAir(air.pressure, x, cap);
    const gases = Object.fromEntries(GASES.map((g) => [g, sig(held.x[g], 4)])) as Record<Gas, number>;
    out = { ...out, atmosphere: { ...air, pressure: held.pressure < air.pressure ? sig(held.pressure, 3) : air.pressure, gases } };
  }
  const air = out.atmosphere;
  if (air.pressure < AIRLESS && (air.clouds > 0 || air.haze > 0 || air.dust > 0)) out = { ...out, atmosphere: { ...air, clouds: 0, haze: 0, dust: 0 } };
  if (out.body) {
    const least = Math.min(RADIUS_MAX, Math.ceil(holdRadius(out, seed) * 100) / 100);
    if (out.body.radius < least) out = { ...out, body: { ...out.body, radius: least } };
  }
  return out;
}

// ------------------------------------------------------------------------------------------ what kills, and what stops it
// Each danger by what it does to a body, and by what can stand in its way (the owner's rule, 2026-12-07: a world that needs a
// suit says so, and one where something shields the gate doesn't).

/** Why people could not live on a world unprotected, the deadliest first. */
export type SurvivalProblem =
  | StarDanger
  | 'belts'
  | 'no_air'
  | 'thin_air'
  | 'crushing_air'
  | 'little_oxygen'
  | 'too_much_oxygen'
  | 'carbon_dioxide'
  | 'sulphur'
  | 'too_cold'
  | 'too_hot'
  | 'damp_heat'
  | 'gravity'
  | 'underwater';
/** The stars whose radiation kills. */
export type StarDanger = 'magnetar' | 'pulsar' | 'neutron_star' | 'black_hole' | 'wolf_rayet';

export const SURVIVAL_MESSAGES: Record<SurvivalProblem, string> = {
  magnetar: 'the deadly radiation of its magnetar',
  pulsar: 'the deadly radiation of its pulsar',
  neutron_star: 'the X-rays of its neutron star',
  black_hole: "the X-rays of its black hole's disc",
  wolf_rayet: 'the fierce radiation of its Wolf-Rayet star',
  belts: "its giant's radiation belts",
  no_air: 'no air to breathe',
  thin_air: 'an air too thin to keep the blood from boiling',
  crushing_air: 'a crushing air',
  little_oxygen: 'too little oxygen',
  too_much_oxygen: 'so much oxygen it poisons',
  carbon_dioxide: 'carbon dioxide enough to suffocate',
  sulphur: 'sulphur dioxide enough to burn the lungs',
  too_cold: 'a cold that kills in minutes',
  too_hot: 'a heat no one outlives',
  damp_heat: 'a heat so damp that sweat cannot cool the body',
  gravity: 'a gravity a body cannot bear for long',
  underwater: 'a gate under the sea: no air at all where it stands',
};

/** Whether a suit is what people need there: none helps against gravity. */
export const needsSuit = (problems: readonly SurvivalProblem[]) => problems.some((p) => p !== 'gravity');

/** Water's vapour pressure at a body's warmth, bar: under it blood boils, and it takes its share of every breath. */
const BLOOD = 0.063;
/** The least oxygen that must reach the lungs, bar (that of 7,000 m up on Earth). */
const LEAST_OXYGEN = 0.07;
/** Water's vapour pressure at 35 °C, bar: a wet skin that can't get cooler than that can't cool the body. */
const WET_SKIN = 0.0562;

/**
 * Whether people can live on a world without a suit (the owner's rule: a gate's world mostly is; its cold or heat may
 * be extreme, as long as one can survive it), and if not, why. Its air: blood boils under 0.063 bar; enough oxygen in
 * the lungs (thin air rich in it will do, as in the Apollo suits), at most 0.6 bar of it, carbon dioxide under 0.03 bar, sulphur
 * dioxide under 20 ppm of a bar, 6 bar in all. Its mean `warmth`, −60 to 50 °C, less where the air is too damp for sweat to
 * dry (a wet bulb over 35 °C). A gravity from 0.15 to 2.5 g, from its body (shared system.ts). A gate's world: `gateSurvival`.
 */
export function survival(env: Environment, gravity: number, warmth = surfaceTemperature(env)): SurvivalProblem[] {
  const out: SurvivalProblem[] = [];
  const p = env.atmosphere.pressure;
  const x = normalizedGases(env.atmosphere);
  if (p < AIRLESS) out.push('no_air');
  else {
    if (p < BLOOD) out.push('thin_air');
    if (p > 6) out.push('crushing_air');
    if ((p - BLOOD) * x.o2 < LEAST_OXYGEN) out.push('little_oxygen');
    if (p * x.o2 > 0.6) out.push('too_much_oxygen');
    if (p * x.co2 > 0.03) out.push('carbon_dioxide');
    if (p * x.so2 > 2e-5) out.push('sulphur');
  }
  if (warmth < -60) out.push('too_cold');
  if (warmth > 50) out.push('too_hot');
  // (The psychrometer's law: how far the air over a wet skin at 35 °C is from full.)
  else if (warmth > 35 && p * x.h2o > WET_SKIN - 6.65e-4 * p * (warmth - 35)) out.push('damp_heat');
  if (gravity < 0.15 || gravity > 2.5) out.push('gravity');
  if (env.biome === 'undersea') out.push('underwater');
  return out;
}

/** What stands between people and their star: the planet's magnetic field (Earth's = 1), the air overhead (Earth's = 1), or all of it: the rock over a cave, the planet itself. */
export type RadiationCover = { field: number; air: number; hidden: 'rock' | 'planet' | null };
/** What keeps a star's radiation off, or null. */
export type Shield = 'rock' | 'planet' | 'field and air' | 'air';

/** This much air stops X-rays, a fierce wind, a giant's belts: breathable air always does. */
const STOPS_XRAYS = 0.1;
/** A pulsar's fast particles: a field to turn them away, and air enough for the rest. */
const STOPS_PULSAR = { field: 0.5, air: 0.8 };

const DANGERS: Partial<Record<Star['kind'], StarDanger>> = { magnetar: 'magnetar', pulsar: 'pulsar', 'neutron star': 'neutron_star', 'black hole': 'black_hole', 'wolf-rayet': 'wolf_rayet' };

/**
 * The deadly stars of a system and what shields people from each: nothing from a magnetar, anywhere in its system (the owner's
 * rule, 2026-12-07); a pulsar, a neutron star, a black hole's disc and a Wolf-Rayet star only where the planets go round
 * them (a far companion is too far to harm).
 */
export function starDangers(system: Pick<StarSystem, 'stars' | 'layout'>, cover: RadiationCover): { danger: StarDanger; shield: Shield | null }[] {
  const near = system.layout === 'close pair' || system.layout === 'triple' ? 2 : 1;
  const out = new Map<StarDanger, Shield | null>();
  system.stars.forEach((star, i) => {
    const danger = DANGERS[star.kind];
    if (!danger || (danger !== 'magnetar' && i >= near) || (danger === 'black_hole' && !star.disc)) return;
    const shield: Shield | null =
      danger === 'magnetar'
        ? null
        : (cover.hidden ?? (danger === 'pulsar' ? (cover.field >= STOPS_PULSAR.field && cover.air >= STOPS_PULSAR.air ? 'field and air' : null) : cover.air >= STOPS_XRAYS ? 'air' : null));
    out.set(danger, shield);
  });
  return [...out].map(([danger, shield]) => ({ danger, shield }));
}

/** What covers those who step out of a world's gate: a cave's rock, or the planet itself where its sun never rises (a locked world's night side). */
export function gateCover(env: Environment, body: Pick<StarSystem['planet'], 'magnetic' | 'gravity'>): RadiationCover {
  const RAD = Math.PI / 180;
  const night = env.day.locked !== undefined && Math.cos(env.day.latitude * RAD) * Math.cos(env.day.locked * RAD) < 0;
  return { field: body.magnetic, air: env.atmosphere.pressure / body.gravity, hidden: env.biome === 'cavern' || env.biome === 'icecave' ? 'rock' : night ? 'planet' : null };
}

/** A giant's belts reach this far, in its own radii (Jupiter's kill at Europa, 9.4 out, no longer at Ganymede, 15). */
const BELTS = 12;

/**
 * `survival` for those who step out of a world's gate, which every description of it says: the warmth where the gate stands, not
 * the world's mean (a gate at 74 °C on a world at 36 "needed none"), its stars' radiation, and its gas giant's belts where
 * there is no air to stop them, unless something shields it.
 */
export function gateSurvival(env: Environment, system: Pick<StarSystem, 'planet' | 'stars' | 'layout' | 'giant'> & { orbit?: Pick<StarSystem['orbit'], 'tilt'> }): SurvivalProblem[] {
  const cover = gateCover(env, system.planet);
  const belts = system.giant !== null && 1 / Math.sin(Math.min(Math.PI / 2, giantAngularRadius(system.giant))) < BELTS && cover.air < STOPS_XRAYS && cover.hidden !== 'rock';
  return [...starDangers(system, cover).flatMap((d) => (d.shield ? [] : [d.danger])), ...(belts ? (['belts'] as const) : []), ...survival(env, system.planet.gravity, gateTemperature(env, system.orbit?.tilt))];
}
