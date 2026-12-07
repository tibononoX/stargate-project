// What a world can be (docs/PLANET_PLAN.md, the owner's request of 2026-12-05): the full editor and the scene viewer
// keep a world physically possible by default (a box to untick). Its air holds no more of a gas than its warmth lets
// stay airborne: above its saturation pressure a gas condenses (water as rain and ice, carbon dioxide as dry ice,
// methane as Titan's lakes, nitrogen as Triton's frost), the rest of the air making up its share; too cold for the
// air itself, the air thins to what stays (Pluto's). Its water vapour by its warmest part (`dampest`), never chasing the
// cooling it makes itself; a world as its seed made it is always possible. No clouds, haze or blown dust without air. A planet set by hand
// big enough to hold its air (Jeans escape, shared system.ts). Pure, tested.
import { BIOME_AIR, GASES, normalizedGases, seededPlanet, surfaceTemperature, type Environment, type Gas } from './environment.js';
import { holdRadius, RADIUS_MAX } from './system.js';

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

/** Why people could not live on a world unprotected. */
export type SurvivalProblem = 'no_air' | 'thin_air' | 'crushing_air' | 'little_oxygen' | 'too_much_oxygen' | 'carbon_dioxide' | 'sulphur' | 'too_cold' | 'too_hot' | 'gravity' | 'underwater';

export const SURVIVAL_MESSAGES: Record<SurvivalProblem, string> = {
  no_air: 'no air to breathe',
  thin_air: 'an air too thin to keep the blood from boiling',
  crushing_air: 'a crushing air',
  little_oxygen: 'too little oxygen',
  too_much_oxygen: 'so much oxygen it poisons',
  carbon_dioxide: 'carbon dioxide enough to suffocate',
  sulphur: 'sulphur dioxide enough to burn the lungs',
  too_cold: 'a cold that kills in minutes',
  too_hot: 'a heat no one outlives',
  gravity: 'a gravity a body cannot bear for long',
  underwater: 'a gate under the sea: no air at all where it stands',
};

/**
 * Whether people can live on a world without a suit (the owner's rule: a gate's world mostly is; its cold or heat may
 * be extreme, as long as one can survive it), and if not, why: an air to breathe (oxygen 0.08 to 0.6 bar, carbon
 * dioxide under 0.03 bar, sulphur dioxide under 20 ppm of a bar, 0.3 to 6 bar in all), a mean warmth from −60 to
 * 50 °C, a gravity from 0.15 to 2.5 g. `gravity` from its body (shared system.ts).
 */
export function survival(env: Environment, gravity: number): SurvivalProblem[] {
  const out: SurvivalProblem[] = [];
  const p = env.atmosphere.pressure;
  const x = normalizedGases(env.atmosphere);
  if (p < AIRLESS) out.push('no_air');
  else {
    if (p < 0.3) out.push('thin_air');
    if (p > 6) out.push('crushing_air');
    if (p * x.o2 < 0.08) out.push('little_oxygen');
    if (p * x.o2 > 0.6) out.push('too_much_oxygen');
    if (p * x.co2 > 0.03) out.push('carbon_dioxide');
    if (p * x.so2 > 2e-5) out.push('sulphur');
  }
  const t = surfaceTemperature(env);
  if (t < -60) out.push('too_cold');
  if (t > 50) out.push('too_hot');
  if (gravity < 0.15 || gravity > 2.5) out.push('gravity');
  if (env.biome === 'undersea') out.push('underwater');
  return out;
}
