// A world's geology (docs/TERRAIN_RULES.md, the owner's request of 2026-12-09): what shapes its surface, from what the
// planetary model already says of it (system.ts: its body, its star's age; calendar.ts: its giant's tides; its air and
// warmth). Its inner heat, how its crust moves (plates or one lid), which rocks it can have, how high its mountains can
// stand, how fast its air cools with height, its real spin, how much of it is sea. Pure, from the seed: every player
// gets the same; its draws on streams of their own (2000 and up), so no other draw moves.
import { normalizedGases, seededRandom, surfaceTemperature, type Biome, type Environment, type Gas, type Rock } from './environment.js';

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

/**
 * How a world's crust moves (TERRAIN_RULES 2.3): in plates that sink back into the mantle (Earth: needs water); one rigid
 * lid, volcanoes poking through it (Mars); a lid that floods over now and then, every place about the same age (Venus);
 * lava pouring out everywhere, kneaded by tides (Io); a crust of ice (a Titan); dead, its interior cold (the Moon today).
 */
export const REGIMES = ['plates', 'stagnant', 'episodic', 'heatpipe', 'ice', 'dead'] as const;
export type Regime = (typeof REGIMES)[number];

export const REGIME_WORDS: Record<Regime, string> = {
  plates: 'its crust in moving plates',
  stagnant: 'one rigid crust, volcanoes through it',
  episodic: 'one crust, flooded over by lava now and then',
  heatpipe: 'lava pouring out all over it',
  ice: 'a crust of ice',
  dead: 'geologically dead',
};

/** Earth's heat flow out of its interior, W/m² (Davies and Davies, 2010: some 47 TW). */
export const EARTH_HEAT = 0.09;
/** A giant's tides at least this strong (calendar.ts `tidalHeat`) make an Io: lava everywhere. */
export const IO_TIDES = 0.8;

/** The tides' heat, W/m², from `tidalHeat` (0 to 1): a few hundredths for a far giant, Io's 2 to 3 at the top. */
export const tidalFlux = (tides: number) => (tides >= IO_TIDES ? 2.5 * tides : 0.3 * tides);

/**
 * The heat out of its interior, W/m²: its rock's own (as Earth's per kilogram, so it grows with mass over area: with g),
 * fading as it ages (Earth's was twice today's 3 Gyr ago), plus its tides'.
 */
export function innerHeat(gravity: number, age: number, tides: number): number {
  return EARTH_HEAT * gravity * Math.exp(-0.25 * (Math.max(0.05, age) - 4.5)) + tidalFlux(tides);
}

/** How long a world of `radius` (Earth's) keeps its volcanoes, Gyr: small ones cool sooner (a fit to the Moon and Mars). */
export const activeYears = (radius: number) => 3 * (radius / 0.3) ** 2;

/** Whether the world has liquid water at its surface, or had it near enough to (the regime's and the rocks' test). */
export function hasWater(env: Environment): boolean {
  const air = env.atmosphere;
  const warmth = surfaceTemperature(env);
  return air.pressure >= 0.05 && air.gases.h2o >= 0.0005 && warmth > -50 && warmth < 80;
}

/** The regime (TERRAIN_RULES 2.3), the first rule that holds. */
export function regimeOf(env: Environment, body: { mass: number; radius: number; gravity: number; core: 'molten' | 'solid' }, age: number, tides: number): Regime {
  const heat = innerHeat(body.gravity, age, tides) / EARTH_HEAT;
  const warmth = surfaceTemperature(env);
  if (heat >= 20) return 'heatpipe';
  if (warmth < -120 && (env.biome === 'ice' || env.atmosphere.gases.ch4 >= 0.01)) return 'ice';
  if (body.core === 'solid' || (age > activeYears(body.radius) && tides < 0.1)) return 'dead';
  if (hasWater(env) && body.mass >= 0.3 && body.mass <= 6 && warmth < 120 && age > 0.3) return 'plates';
  if (body.mass >= 0.5) return 'episodic';
  return 'stagnant';
}

/**
 * Whether a rock can be a world's bedrock (TERRAIN_RULES 2.10): granite and slate are made where plates meet and wet
 * crust melts again (no water, no granite); limestone is laid in seas; sandstone by wind or water; basalt anywhere.
 * Quartz is the crystal worlds' own.
 */
export function rockPossible(rock: Rock, regime: Regime, wet: boolean, air: number, biome: Biome): boolean {
  switch (rock) {
    case 'granite':
    case 'slate':
      return regime === 'plates';
    case 'limestone':
      return wet;
    case 'sandstone':
      return air >= 0.003;
    case 'quartz':
      return biome === 'crystal' || biome === 'spires';
    case 'basalt':
      return true;
  }
}

/** Heat capacity of each gas, J/kg/K (near 300 K). */
const HEAT_CAPACITY: Record<Gas, number> = { n2: 1040, o2: 918, ar: 520, co2: 846, ch4: 2220, h2o: 1860, so2: 640 };
const MOLAR: Record<Gas, number> = { n2: 28, o2: 32, ar: 40, co2: 44, ch4: 16, h2o: 18, so2: 64 };

/**
 * How fast the air cools with height, °C a km (TERRAIN_RULES 4.4): its dry rate g / c_p, two thirds of it once its damp
 * condenses as it rises; Earth's 6.5. Low gravity cools more gently (higher snow lines), a heavy world faster. No air: 0.
 */
export function lapseRate(env: Environment, gravity: number): number {
  if (env.atmosphere.pressure < 0.003) return 0;
  const x = normalizedGases(env.atmosphere);
  let mass = 0;
  let heat = 0;
  for (const gas of Object.keys(x) as Gas[]) {
    mass += x[gas] * MOLAR[gas];
    heat += x[gas] * MOLAR[gas] * HEAT_CAPACITY[gas];
  }
  const cp = heat / Math.max(1e-9, mass);
  return 6.5 * gravity * (1005 / cp);
}

/** The highest a range can stand, km (rock bears so much: 1 over g; Earth's some 9, Mars's 24): TERRAIN_RULES 2.7. */
export const peakHeight = (gravity: number) => 9 / Math.max(0.1, gravity);
/** The highest a shield volcano can stand, km (Olympus Mons: some 22 over the plains of Mars). */
export const shieldHeight = (gravity: number) => 9.5 / Math.max(0.1, gravity);

/**
 * The world's real spin (TERRAIN_RULES 4.2), apart from the game's day (a clock for players): its day, hours, and whether it
 * turns backwards. Locked: once a year; a giant's moon once round its giant (days, nearer faster); most worlds 10 to 60
 * hours, now and then a slow one (a Venus).
 */
export function spinOf(seed: number, locked: boolean, yearDays: number, giantOrbit: 'far' | 'close' | 'very close' | null): { hours: number; retrograde: boolean } {
  const random = seededRandom(seed, 2020);
  const slow = random();
  const pace = random();
  const backwards = random();
  if (locked) return { hours: Number((yearDays * 24).toPrecision(4)), retrograde: false };
  if (giantOrbit) {
    const [lo, hi] = giantOrbit === 'very close' ? [1.5, 4] : giantOrbit === 'close' ? [4, 10] : [10, 20];
    return { hours: Number((24 * (lo + pace * (hi - lo))).toPrecision(4)), retrograde: false };
  }
  if (slow < 0.05) return { hours: Number((24 * (100 + pace * 150)).toPrecision(4)), retrograde: backwards < 0.5 };
  return { hours: Number(Math.exp(Math.log(10) + pace * (Math.log(60) - Math.log(10))).toPrecision(4)), retrograde: backwards < 0.03 };
}

/** A spin in words: "once every 19.6 hours", "once every 128 days, backwards" (the game's own day is a clock apart). */
export function spinWords(hours: number, retrograde: boolean): string {
  const once = hours < 72 ? `once every ${Number(hours.toPrecision(3))} hours` : `once every ${Number((hours / 24).toPrecision(3))} days`;
  return retrograde ? `${once}, backwards` : once;
}

/**
 * The world's water as one even layer over it, km (TERRAIN_RULES 2.4: Earth's seas some 2.6), by what it is: wet living
 * worlds much, dry ones less, an ocean world most; a hostile world none liquid (a Titan's methane aside). A world with
 * plates keeps more of it down in its mantle the heavier it is (Cowan and Abbot, 2014).
 */
export function waterLayer(env: Environment, seed: number, regime: Regime, gravity: number): number {
  const random = seededRandom(seed, 2001);
  const draw = random();
  if (!hasWater(env)) return 0;
  const dry: Biome[] = ['desert', 'savanna', 'mediterranean', 'plains', 'saltflat', 'rocky', 'crystal', 'spires'];
  const cold: Biome[] = ['tundra', 'ice', 'icecave'];
  const [lo, hi] = env.biome === 'undersea' ? [4, 15] : dry.includes(env.biome) ? [0.4, 2] : cold.includes(env.biome) ? [1, 3] : [1.5, 4];
  const layer = lo * Math.pow(hi / lo, draw);
  return Number((regime === 'plates' ? layer / Math.sqrt(Math.max(0.3, gravity)) : layer).toFixed(3));
}

/**
 * How much of the world is sea, 0 to 1 (TERRAIN_RULES 2.4, 2.5): the water filling the land's lowest parts. With plates,
 * light continents ride 4.5 km over the ocean floors: the sea fills the basins, then floods the continents' edges
 * (Earth: continents 40 % of the crust, the sea 71 % of the surface). Without plates the land is one-peaked: the water
 * spreads over its lows. A Titan's methane seas round its poles, a few hundredths. Its water, km, as drawn or by hand (the 3D planet viewer's).
 */
export function seaShare(env: Environment, seed: number, regime: Regime, gravity: number, age: number, water = waterLayer(env, seed, regime, gravity)): number {
  if (regime === 'ice') return env.atmosphere.gases.ch4 >= 0.01 ? 0.015 : 0;
  // (Lava all over it: whatever water it had is steam.)
  if (regime === 'heatpipe') return 0;
  if (water <= 0) return 0;
  if (regime === 'plates') {
    const continents = continentShare(seed, age);
    // The basins fill from their deepest parts; as they near full, the sea spills over the continents' shelves.
    const basins = (1 - continents) * 4.5;
    const fill = water / basins;
    if (fill <= 1) return clamp((1 - continents) * fill ** 0.3 + 0.25 * continents * fill ** 4, 0, 1);
    return clamp(1 - 0.75 * continents * Math.exp(-(water - basins) / 1.2), 0, 1);
  }
  return clamp(water / (water + 2 / Math.sqrt(Math.max(0.1, gravity))), 0, 1);
}

/** The share of a plates world's crust that is continent (TERRAIN_RULES 2.5): grown over billions of years. */
export function continentShare(seed: number, age: number): number {
  const most = 0.25 + seededRandom(seed, 2004)() * 0.25;
  return most * (1 - Math.exp(-Math.max(0.05, age) / 1.5));
}

/** Whether the ranges round the gate are young and still rising (sharp) or old and worn: only plates raise new ranges. */
export function youngRanges(seed: number, regime: Regime): boolean {
  return regime === 'plates' && seededRandom(seed, 2006)() < 0.55;
}

/**
 * What the whole planet's land needs to be made from (the 3D globe, web/src/tuner/camera/globe.ts): a noise salt of its
 * own, so no two worlds have the same continents; how much of it is sea; how high its ranges and shields stand and how
 * deep its oceans go, m; how fast its air cools with height. Its water, km, as drawn or by hand (`seaShare`).
 */
export type GlobeLand = { salt: number; sea: number; peak: number; shield: number; abyss: number; lapse: number; regime: Regime; young: boolean };

export function globeLand(env: Environment, seed: number, body: { gravity: number; regime: Regime }, age: number, water?: number): GlobeLand {
  const salt = Math.floor(seededRandom(seed, 2002)() * 1_000_000);
  const young = youngRanges(seed, body.regime);
  const peak = peakHeight(body.gravity) * 1000 * (body.regime === 'plates' ? (young ? 0.8 : 0.35) : body.regime === 'dead' ? 0.3 : 0.45);
  return {
    salt,
    sea: Number(seaShare(env, seed, body.regime, body.gravity, age, water).toFixed(3)),
    peak: Math.round(peak),
    shield: Math.round(shieldHeight(body.gravity) * 1000 * (body.regime === 'dead' ? 0.6 : 1)),
    // Ocean floors 2.5 km deep at their ridges, some 4.5 on the whole as they cool and sink (Parsons and Sclater); a lid's lows shallower.
    abyss: body.regime === 'plates' ? 4500 : 2000,
    lapse: Number(lapseRate(env, body.gravity).toFixed(2)),
    regime: body.regime,
    young,
  };
}
