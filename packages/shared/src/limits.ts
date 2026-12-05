// What a world can be (docs/PLANET_PLAN.md, the owner's request of 2026-12-05): the full editor and the scene viewer
// keep a world physically possible by default (a box to untick). Its air holds no more of a gas than its warmth lets
// stay airborne: above its saturation pressure a gas condenses (water as rain and ice, carbon dioxide as dry ice,
// methane as Titan's lakes, nitrogen as Triton's frost), the rest of the air making up its share; too cold for the
// air itself, the air thins to what stays (Pluto's). No clouds, haze or blown dust without air. A planet set by hand
// big enough to hold its air (Jeans escape, shared system.ts). Pure, tested.
import { GASES, normalizedGases, surfaceTemperature, type Environment, type Gas } from './environment.js';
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
  const kelvin = temperature + 273.15;
  const p = env.atmosphere.pressure;
  const x = normalizedGases(env.atmosphere);
  const gases = Object.fromEntries(GASES.map((g) => [g, p > 0 ? Math.min(1, saturation(g, kelvin) / p) : 1])) as Record<Gas, number>;
  // The pressure at which the mix's first gas to condense reaches its saturation.
  const pressure = Math.min(...GASES.filter((g) => x[g] > 0).map((g) => saturation(g, kelvin) / x[g]));
  return { temperature, gases, pressure, radius: [Math.min(RADIUS_MAX, holdRadius(env, seed)), RADIUS_MAX], airborne: p >= AIRLESS };
}

/**
 * Holds each gas's share of an air at `pressure` (bar) to its saturation: those over it at their limit, the rest
 * making up the difference in their proportions; when even that can't be (every gas at its limit), the air thins to
 * what stays airborne. Shares sum to 1.
 */
function holdAir(pressure: number, x: Record<Gas, number>, kelvin: number): { pressure: number; x: Record<Gas, number> } {
  const cap = Object.fromEntries(GASES.map((g) => [g, saturation(g, kelvin) / pressure])) as Record<Gas, number>;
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
  const partial = Object.fromEntries(GASES.map((g) => [g, Math.min(pressure * x[g], saturation(g, kelvin))])) as Record<Gas, number>;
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
    const kelvin = surfaceTemperature(out) + 273.15;
    const x = normalizedGases(air);
    // Over by more than rounding: hold it.
    if (GASES.every((g) => air.pressure * x[g] <= saturation(g, kelvin) * 1.005)) break;
    const held = holdAir(air.pressure, x, kelvin);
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
