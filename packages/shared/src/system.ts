// The planetary model (docs/PLANET_PLAN.md, the owner's request of 2026-12-05): a planet as part of a star system, its
// numbers coherent with one another, for the details downstream to read (the aurora, the clouds, what falls, the
// land, the plants) instead of each assuming Earth. Laid out as a system (the star, the orbit, the gas giant if any,
// the planet's body) for the star system map to come. Derived from what the planet already is (its stored or seeded
// environment: its air, its star's colour, its warmth), so no existing planet changes: the star from its colour as a
// main-sequence star, the orbit from the starlight it gets, the body's size by seed within what its air allows, then
// grown until it can hold that air; the rest follows. Pure: the same for every player.
import { tidalHeat, yearOf } from './calendar.js';
import { meanMolarMass, normalizedGases, seededRandom, surfaceTemperature, variantOf, ALIEN_BIOMES, type Environment } from './environment.js';
import { regimeOf, spinOf, type Regime } from './geology.js';
import { planetGiant, type GasGiant } from './giant.js';
import { SOLAR_SYSTEM } from './solar.js';
import { chosenStars, detached, mainStar, seededStars, type Star, type StarLayout, type Stars } from './stars.js';

export type Orbit = {
  /** From the star, AU (a gas giant's moon: its giant's); its physical period, days (for the map). */
  distance: number;
  periodDays: number;
  /**
   * The light its star (or close pair) gives it there, Earth's = 1, and the share of its warmth its star's tides give
   * it (0 to 1): none, but for a world too near its star for the light it has (a dim brown dwarf's), set back past the
   * Roche limit (`ROCHE_MARGIN`), the tides kneading it warm the rest of the way (as Jupiter's knead Io).
   */
  starlight: number;
  tides: number;
  /** The game's year (calendar.ts): the clock the seasons run on, real hours; its axis's tilt, degrees. */
  yearHours: number;
  tilt: number;
  /** Tidally locked to its star (`tidalLock`): its sun stands still in the gate's sky. */
  locked: boolean;
};

export type PlanetBody = {
  id: string;
  /** Earth's = 1 (radius, mass); km; g/cm³; g; km/s. */
  radius: number;
  radiusKm: number;
  mass: number;
  density: number;
  gravity: number;
  escape: number;
  /** Its iron's share of its mass. */
  iron: number;
  core: 'molten' | 'solid';
  /** How its crust moves (geology.ts, docs/TERRAIN_RULES.md 2.3); `tectonics`: in plates. */
  regime: Regime;
  /** Its magnetic field at the surface, Earth's = 1. */
  magnetic: number;
  tectonics: boolean;
  /** Its real spin (geology.ts `spinOf`), apart from the game's day: one turn, hours, and whether backwards. */
  dayHours: number;
  retrograde: boolean;
  /** How fast its air thins with height, km per e-fold (Earth's about 8.5). */
  scaleHeight: number;
  /** 0 to 1: liquid water, enough air, a shield from its star's wind, a gravity life can stand. */
  habitability: number;
  life: 'none' | 'microbial' | 'complex';
  /** The auroral oval when quiet (degrees of latitude: its equatorward and poleward edges), or none (no field). */
  oval: { equatorward: number; poleward: number } | null;
};

/** One of the system's planets (for the facts and the map): the gate's world is one of them, or a giant's moon. */
export type SystemPlanet = {
  id: string;
  kind: 'rocky' | 'dwarf' | 'gas giant' | 'ice giant';
  /** From its star (or the close pair), AU; the light it gets, Earth's = 1; its radius, Earth's = 1; its moons. */
  distance: number;
  insolation: number;
  radius: number;
  moons: number;
  /** The gate's world, or the giant whose moon it is. */
  gate: boolean;
  /** A real system's planets (shared solar.ts): their names, and whether their rings show. */
  name?: string;
  ringed?: boolean;
};

export type StarSystem = {
  id: string;
  /** Its stars, the planet's own first (a close pair: both first), and how they are laid out (stars.ts). */
  stars: Star[];
  layout: StarLayout;
  /** A close pair's separation, or the far companion's distance, AU. */
  separation: number;
  /** The star the planet circles (of a close pair, the brighter). */
  star: Star;
  orbit: Orbit;
  giant: GasGiant | null;
  /** Its planets, nearest the star first. */
  planets: SystemPlanet[];
  planet: PlanetBody;
};

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const logPick = (random: () => number, lo: number, hi: number) => Math.exp(Math.log(lo) + random() * (Math.log(hi) - Math.log(lo)));

/** The thermal speed (km/s) of a gas of molar mass `mu` at `kelvin`. */
const thermalSpeed = (kelvin: number, mu: number) => 0.129 * Math.sqrt(kelvin / mu);

/** A world's density (g/cm³) by its iron share and size (bigger worlds squeezed denser). */
export const densityOf = (iron: number, radius: number) => (3.3 + 4 * iron) * (1 + 0.27 * Math.pow(radius, 1.5));

/**
 * The Roche limit (AU) round stars of `suns` solar masses for a body of `density` g/cm³: nearer, their tides would tear
 * it apart (a fluid body's, 2.44 times the radius a ball of the stars' mass would have at its density).
 */
export const rocheLimit = (suns: number, density: number) => (2.44 * Math.cbrt((3 * suns * 1.989e33) / (4 * Math.PI * density))) / 1.496e13;
/** No world circles its star nearer than this many times its Roche limit; a gas giant's density (Jupiter's) for a moon's. */
export const ROCHE_MARGIN = 1.25;

/**
 * Where a planet's orbit holds with two suns about (Holman & Wiegert, 1999; their orbits round), beyond which their
 * pull throws it out sooner or later. Round both of a close pair: this many of their separations from their middle, at
 * least. Round one of them: this share of its companion's distance, at most. `share`: the other star's share of their mass.
 */
export const aroundBoth = (share: number) => {
  const light = Math.min(share, 1 - share);
  return 1.6 + 4.12 * light - 5.09 * light * light;
};
export const aroundOne = (share: number) => 0.464 - 0.38 * share;
/** How far within those limits every world keeps. */
export const STABLE_MARGIN = 1.15;
/** The widest close pair and the nearest far companion a seed draws, AU (stars.ts). */
const WIDEST_PAIR = 0.5;
const NEAREST_FAR = 30;

/**
 * How far apart a system's suns are (AU) with a planet at `distance` from what it circles (the owner's request, 2026-12-06:
 * 3 % of seeds had a planet nearer its two suns than they were to each other): as drawn while its orbit holds; else a
 * close pair brought together, a far companion moved out, each as far past the limit as its seed's draw was over it, so
 * no two are alike. Set by hand (`byHand`): to the limit itself.
 */
function apartFor(sky: Stars, distance: number, byHand: boolean): number {
  const [a, b] = sky.stars;
  if (!b || sky.layout === 'single') return sky.separation;
  const share = b.mass / (a!.mass + b.mass);
  if (sky.layout === 'wide pair') return farApart(sky.separation, (distance * STABLE_MARGIN) / aroundOne(share), byHand);
  const most = distance / (STABLE_MARGIN * aroundBoth(share));
  if (sky.separation <= most) return sky.separation;
  const least = detached(a!, b);
  if (byHand) return Number(Math.max(least, most).toPrecision(3));
  const over = Math.min(1, Math.log(sky.separation / most) / Math.log(Math.max(WIDEST_PAIR, sky.separation) / most));
  return Number((most * Math.pow(Math.max(least / most, 1 / 6), over)).toPrecision(3));
}

/** A far companion's distance (AU): as drawn, or past `least`, the nearest that leaves its system's planets their orbits. */
export function farApart(drawn: number, least: number, byHand = false): number {
  if (drawn >= least) return drawn;
  const under = byHand ? 0 : Math.min(1, Math.log(least / drawn) / Math.log(least / Math.min(NEAREST_FAR, drawn)));
  return Number((least * Math.pow(6, under)).toPrecision(4));
}
const GIANT_DENSITY = 1.33;
const ROCKY_DENSITY = 5.5;

/** The latitude (degrees) where field lines from `L` planet radii out reach the ground (a dipole). */
const footLatitude = (L: number) => 90 - (Math.asin(Math.sqrt(1 / Math.max(1.02, L))) * 180) / Math.PI;

/** A world's escape velocity (km/s) by its iron share and radius (Earth's). */
const escapeOf = (iron: number, radius: number) => 11.19 * Math.sqrt(densityOf(iron, radius) / 5.51) * radius;

/** The largest radius (Earth's) a world can have: the full editor's largest. */
export const RADIUS_MAX = 2.5;

/**
 * The escape velocity (km/s) a world needs to hold its air (Jeans escape): six times its lightest main gas's thermal
 * speed high up (an upper air heated by the star's ultraviolet where it holds oxygen or carbon dioxide). 0 airless.
 */
function holdNeed(env: Environment): number {
  const air = env.atmosphere;
  if (air.pressure < 0.003) return 0;
  const kelvin = surfaceTemperature(env) + 273.15;
  const x = normalizedGases(air);
  const main = (Object.entries(x) as [keyof typeof x, number][]).filter(([, v]) => v >= 0.05).map(([g]) => ({ n2: 28, o2: 32, ar: 40, co2: 44, ch4: 16, h2o: 18, so2: 64 })[g]);
  const lightest = Math.min(28, ...main);
  const upper = clamp(kelvin * (x.o2 + x.co2 > 0.05 ? 3 : 1.2), 110, 1500);
  return 6 * thermalSpeed(upper, lightest);
}

/** The smallest radius (Earth's) of a world of that iron share whose escape velocity is `need` (km/s). */
function radiusFor(need: number, iron: number): number {
  if (need <= 0) return 0;
  let lo = 0.01;
  let hi = 4;
  for (let i = 0; i < 40; i++) {
    const mid = (lo + hi) / 2;
    if (escapeOf(iron, mid) >= need) hi = mid;
    else lo = mid;
  }
  return hi;
}

/** The planet's size and iron by seed (the draws always made, in this order, whatever is set by hand). */
function rolled(env: Environment, seed: number, giant: boolean) {
  const random = seededRandom(seed, 101);
  const p = env.atmosphere.pressure;
  // Its size by seed, within what its air allows (a thin air is a small world's, a thick one a big world's).
  const [lo, hi] = p < 0.003 ? [0.15, 0.6] : p < 0.05 ? [0.3, 0.75] : p < 0.5 ? [0.45, 1.1] : p < 3 ? [0.7, 1.6] : [0.85, 1.9];
  const radius = logPick(random, lo, giant ? Math.min(hi, 0.9) : hi);
  const iron = 0.15 + random() * 0.3;
  return { random, radius, iron };
}

/**
 * The smallest radius (Earth's) a planet needs to hold its air (Jeans escape; 0 airless), its iron as its seed has it:
 * the full editor keeps a radius set by hand at least this big (shared limits.ts).
 */
export function holdRadius(env: Environment, seed: number): number {
  return radiusFor(holdNeed(env), rolled(env, seed, false).iron);
}

/** The planet's radius (set by hand, or by seed and then grown until it holds its air) and its mass, Earth's. */
function bodySize(env: Environment, seed: number, giant: boolean) {
  const r = rolled(env, seed, giant);
  const radius = env.body?.radius ?? Math.min(2.2, Math.max(r.radius, radiusFor(holdNeed(env), r.iron)));
  const density = densityOf(r.iron, radius);
  return { ...r, radius, density, mass: (density / 5.51) * radius ** 3 };
}

/**
 * Each star's wind on the planet, its activity over its distance squared (the Sun's at Earth = about 1), strongest
 * first: a close pair's two from the planet's distance, a wide companion's from the pair's separation (a triple's far
 * one, hundreds of AU off, never counts). The aurora's storms follow the strongest; the winds together push the
 * magnetosphere in, its oval with it.
 */
export function starWinds(system: Pick<StarSystem, 'stars' | 'layout' | 'separation' | 'star'> & { orbit: Pick<Orbit, 'distance'> }): { star: Star; wind: number }[] {
  const d = Math.max(1e-4, system.orbit.distance);
  const near = system.layout === 'close pair' || system.layout === 'triple' ? system.stars.slice(0, 2) : [system.star];
  const winds = near.map((star) => ({ star, wind: star.activity / (d * d) }));
  const far = system.layout === 'wide pair' ? system.stars.find((s) => s !== system.star) : undefined;
  if (far) winds.push({ star: far, wind: far.activity / Math.max(1e-4, system.separation) ** 2 });
  return winds.sort((a, b) => b.wind - a.wind);
}

function bodyOf(env: Environment, seed: number, star: Star, distance: number, giant: GasGiant | null, windSum = star.activity / (distance * distance), orbit?: Pick<Orbit, 'locked' | 'periodDays'>): PlanetBody {
  const air = env.atmosphere;
  const p = air.pressure;
  const { random, iron, radius, density, mass } = bodySize(env, seed, giant !== null);
  const kelvin = surfaceTemperature(env) + 273.15;
  const gravity = mass / radius ** 2;
  const escape = escapeOf(iron, radius);
  const heat = tidalHeat(env, seed);
  const molten = mass > 0.5 || (mass > 0.2 && star.age < 3) || heat > 0.3 || env.biome === 'volcanic';
  // The field: a dynamo in a molten core, by its iron, its mass and a seeded spin; a frozen core's only crustal traces.
  const spin = logPick(random, 0.4, 2.2);
  const magnetic = molten ? clamp((iron / 0.32) * Math.sqrt(mass) * spin, 0.02, 6) : 0.005 + random() * 0.01;
  const mu = meanMolarMass(air);
  const scaleHeight = p < 0.003 ? 0 : (8.5 * (kelvin / 288)) / (mu / 29) / gravity;
  // Its oval: the magnetopause (where the field meets the star's wind) at L planet radii, Earth's ~10; the oval's edges
  // where the field lines from inside it reach the ground (Earth's 64° and 74°).
  let oval: PlanetBody['oval'] = null;
  if (magnetic >= 0.05) {
    const wind = windSum ** (-1 / 6);
    const k = Math.cbrt(magnetic) * wind;
    oval = { equatorward: Number(footLatitude(5.2 * k).toFixed(2)), poleward: Number(footLatitude(13 * k).toFixed(2)) };
  }
  // Habitability: liquid water, enough air to keep it, a shield (a field or a thick air), a gravity life can stand.
  // Water by the year's mean warmth, best at 22 °C, none from −18 °C (below a mean of freezing, a tundra's summers
  // still thaw: cut off at −5 °C, every tundra, its plants drawn and named, was "habitable at 0 %").
  const c = kelvin - 273.15;
  const water = c > -18 && c < 60 ? 1 - Math.abs(c - 22) / 40 : 0;
  const thick = clamp((p - 0.05) / 0.5, 0, 1);
  const shield = clamp(magnetic / 0.3 + p / 5, 0, 1);
  const bearable = gravity > 0.15 && gravity < 3 ? 1 - Math.abs(Math.log(gravity)) / 2 : 0;
  const habitability = Number(clamp(water * thick * (0.4 + 0.6 * shield) * bearable, 0, 1).toFixed(3));
  const regime = regimeOf(env, { mass, radius, gravity, core: molten ? 'molten' : 'solid' }, star.age, heat);
  const turning = spinOf(seed, orbit?.locked ?? env.day.locked !== undefined, orbit?.periodDays ?? 365, giant?.orbit ?? null);
  const LIVING = ['forest', 'jungle', 'plains', 'beach', 'swamp', 'savanna', 'taiga', 'tundra', 'mediterranean', 'heath', 'geothermal', 'undersea'];
  // (A cavern's life is what its cave holds: its luminous fungi, else microbes on its walls where there is water; an
  // ice cave's, microbes in its ice.)
  const cave = env.biome === 'cavern' || env.biome === 'icecave' ? variantOf(env, seed) : null;
  const life: PlanetBody['life'] =
    LIVING.includes(env.biome) || ALIEN_BIOMES.includes(env.biome) || cave === 'fungi' ? 'complex' : env.biome === 'crystal' || env.biome === 'saltflat' || (cave && water > 0) ? 'microbial' : 'none';
  return {
    id: `body-${seed}`,
    radius: Number(radius.toFixed(3)),
    radiusKm: Math.round(radius * 6371),
    mass: Number(mass.toFixed(3)),
    density: Number(density.toFixed(2)),
    gravity: Number(gravity.toFixed(3)),
    escape: Number(escape.toFixed(2)),
    iron: Number(iron.toFixed(3)),
    core: molten ? 'molten' : 'solid',
    regime,
    magnetic: Number(magnetic.toFixed(3)),
    tectonics: regime === 'plates',
    dayHours: turning.hours,
    retrograde: turning.retrograde,
    scaleHeight: Number(scaleHeight.toFixed(2)),
    habitability,
    life,
    oval,
  };
}

/**
 * The planets round the gate's world's star (laid out from the seed, round the gate's orbit): spaced by a ratio, as
 * planets settle (each a half to twice farther out than the one inside it), no nearer the star than it allows (its
 * size, a close pair's own orbit) and no farther than a wide companion lets them be; rocky worlds within the frost
 * line, giants mostly beyond it.
 */
function planetsOf(seed: number, gate: { distance: number; radius: number; giant: GasGiant | null; moons: number }, light: number, inner: number, outer: number): SystemPlanet[] {
  const random = seededRandom(seed, 130);
  const ratio = 1.45 + random() * 0.65;
  const list: SystemPlanet[] = [];
  const add = (distance: number, isGate: boolean) => {
    const insolation = light / (distance * distance);
    let kind: SystemPlanet['kind'];
    let radius: number;
    let moons: number;
    if (isGate) {
      kind = gate.giant ? (gate.giant.kind === 'jovian' || gate.giant.kind === 'saturnian' ? 'gas giant' : 'ice giant') : 'rocky';
      radius = gate.giant ? (kind === 'gas giant' ? 11 : 4) : gate.radius;
      // A giant's own moons (the gate's world one of them); a world's, as many as its sky shows.
      moons = gate.giant ? 3 + Math.floor(random() * 40) : (random(), gate.moons);
    } else {
      const r = random();
      // Beyond the frost line (where ice keeps: about an eighth of Earth's light), giants gather.
      const cold = insolation < 0.12;
      kind = cold ? (r < 0.45 ? 'gas giant' : r < 0.8 ? 'ice giant' : r < 0.92 ? 'rocky' : 'dwarf') : r < 0.85 ? 'rocky' : r < 0.93 ? 'gas giant' : 'dwarf';
      radius = kind === 'gas giant' ? 8 + random() * 5 : kind === 'ice giant' ? 3.5 + random() : kind === 'rocky' ? logPick(random, 0.3, 1.6) : logPick(random, 0.05, 0.3);
      moons = kind === 'gas giant' ? Math.round(logPick(random, 2, 80)) : kind === 'ice giant' ? Math.round(logPick(random, 1, 30)) : Math.floor(random() * (kind === 'rocky' ? 3 : 2));
    }
    list.push({ id: `planet-${seed}-${list.length}`, kind, distance: Number(distance.toPrecision(4)), insolation: Number(insolation.toPrecision(3)), radius: Number(radius.toFixed(2)), moons, gate: isGate });
  };
  const innerCount = Math.floor(random() * 5);
  const outerCount = 1 + Math.floor(random() * 6);
  const inside: number[] = [];
  for (let i = 1, d = gate.distance / ratio; i <= innerCount && d > inner; i++, d /= ratio * (0.85 + random() * 0.3)) inside.unshift(d);
  for (const d of inside) add(d, false);
  add(gate.distance, true);
  for (let i = 1, d = gate.distance * ratio; i <= outerCount && d < outer; i++, d *= ratio * (0.85 + random() * 0.3)) add(d, false);
  return list;
}

/**
 * The planet's star system: its stars (the seed's, stars.ts; a world set by hand with a light of its own: a
 * main-sequence star of that colour), its orbit, its giant if it is a moon, the system's planets, its body.
 */
/**
 * The stars a planet lives by: chosen by hand (an admin's star system editor), else the seed's when the planet lives by
 * their light (every world rolled by its seed); otherwise (a light set by hand) one star of its own colour. How many
 * light its days, their light (Suns), the planet's distance from them (AU) by the starlight it gets.
 */
function litBy(env: Environment, seed: number) {
  const sky = env.stars ? chosenStars(env.stars, seed) : seededStars(seed);
  const own = !!env.stars || Math.abs(env.star.temperature - sky.light.temperature) < 1;
  const stars = own ? sky.stars : [mainStar(`star-${seed}-a`, env.star.temperature, seededRandom(seed, 100))];
  const lit = own ? sky.lit : 1;
  const light = own ? sky.light.luminosity : stars[0]!.luminosity;
  const mass = stars.slice(0, lit).reduce((sum, s) => sum + s.mass, 0);
  // (`light` is held to a millionth of the Sun's at least, for where it puts the planet; `shine` is their own.)
  const shine = stars.slice(0, lit).reduce((sum, s) => sum + s.luminosity, 0);
  // Where the light it gets puts it, but never within its star's tearing tides: round a dim brown dwarf, that light
  // would put it a hair over the dwarf's face (the owner's call, 2026-12-06: such worlds keep their land and warmth,
  // set back past the Roche limit, the dwarf's tides warming them the rest of the way).
  const density = planetGiant(seed, env) ? GIANT_DENSITY : bodySize(env, seed, false).density;
  // (And never nearer two suns than a planet can be with them almost touching.)
  const clear = lit > 1 ? STABLE_MARGIN * aroundBoth(stars[1]!.mass / mass) * detached(stars[0]!, stars[1]!) : 0;
  const distance = Math.max(Math.sqrt(light / Math.max(1e-4, env.star.insolation)), ROCHE_MARGIN * rocheLimit(mass, density), clear);
  const separation = own ? apartFor(sky, distance, !!env.stars) : 0;
  return { sky, own, stars, lit, light, shine, mass, distance, separation };
}

/**
 * Whether the planet is tidally locked to its star (the owner's request, 2026-12-05): one face always towards it, the
 * other in endless night. The time its star's tides take to stop its spin (Gladman et al.'s estimate: the sixth power
 * of its distance, a rock's rigidity) against its star's age: most worlds close round red dwarfs, a few round
 * brighter stars. A giant's moon is locked to its giant instead (its days are its orbit's), and a world round a close
 * pair is pulled by two.
 */
export function tidalLock(env: Environment, seed: number): { locked: boolean; years: number } {
  const { stars, lit, distance } = litBy(env, seed);
  if (lit > 1 || planetGiant(seed, env)) return { locked: false, years: Infinity };
  const star = stars[0]!;
  const { radius, mass } = bodySize(env, seed, false);
  const a = distance * 1.496e11;
  const years = ((6 * a ** 6 * radius * 6.371e6 * 3e10) / (star.mass * 1.989e30 * (mass * 5.972e24) ** 2)) * 1e10;
  return { locked: years < star.age * 1e9, years };
}

export function starSystem(env: Environment, seed: number): StarSystem {
  if (env.world === 'earth') return SOLAR_SYSTEM;
  const { sky, own, stars, lit, light, shine, mass, distance, separation } = litBy(env, seed);
  const star = stars.slice(0, lit).reduce((a, b) => (b.luminosity > a.luminosity ? b : a));
  // The starlight it gets (Earth's = 1) from what lights it: its distance (AU), its physical year; set back past the
  // Roche limit (or round a dwarf dimmer than the millionth of the Sun's light that placed it), less than its warmth
  // needs, its star's tides giving the rest.
  const giant = planetGiant(seed, env);
  const starlight = shine / distance ** 2;
  const warmth = Math.max(1e-4, env.star.insolation);
  const orbit: Orbit = {
    distance: Number(distance.toPrecision(4)),
    periodDays: Number((365.25 * Math.sqrt(distance ** 3 / Math.max(1e-3, mass))).toPrecision(4)),
    starlight: Number(starlight.toPrecision(3)),
    tides: starlight < warmth * 0.995 ? Number((1 - starlight / warmth).toFixed(3)) : 0,
    yearHours: yearOf(env, seed).hours,
    tilt: yearOf(env, seed).tilt,
    locked: env.day.locked !== undefined,
  };
  const layout = own ? sky.layout : 'single';
  // Its oval pushed in by every star's wind together.
  const windSum = starWinds({ stars, layout, separation, star, orbit: { distance } }).reduce((sum, w) => sum + w.wind, 0);
  const planet = bodyOf(env, seed, star, distance, giant, windSum, orbit);
  // How near the star its planets may be (outside its body, or a close pair's orbit), how far (a wide companion's pull).
  const inner = Math.max(0.01 * Math.sqrt(mass), 3 * 0.00465 * Math.max(...stars.slice(0, lit).map((s) => s.radius)), lit > 1 ? STABLE_MARGIN * aroundBoth(stars[1]!.mass / mass) * separation : 0);
  // (A triple's far one: wherever it leaves them room, sky.ts `systemMotion`.)
  const outer = layout === 'wide pair' ? (separation * aroundOne(stars[1]!.mass / (stars[0]!.mass + stars[1]!.mass))) / STABLE_MARGIN : layout === 'triple' ? Math.max(distance * 1.2, 200 / 3) : 80 * Math.sqrt(Math.max(1, light));
  // (None of its planets within the stars' tearing tides either.)
  const planets = planetsOf(seed, { distance, radius: planet.radius, giant, moons: env.moons }, light, Math.max(rocheLimit(mass, ROCKY_DENSITY), Math.min(inner, distance / 1.3)), outer);
  return { id: `system-${seed}`, stars, layout, separation, star, orbit, giant, planets, planet };
}

/** The planet's body alone. */
export const planetBody = (env: Environment, seed: number) => starSystem(env, seed).planet;

const SLOT = 3 * 3_600_000;

/**
 * How stirred its magnetosphere is at `now` (server time, ms), 0 to 1 (the aurora's activity): a quiet glow most of
 * the time; storms in three-hour slots, how often by the star's activity and the phase of its cycle, their strength
 * heavy-tailed (most minor, great ones rare; the star's `violence` fattening the tail). About Earth's for a Sun-like
 * star in an average cycle, a red dwarf's planet storming far more often, an old quiet star's rarely. A gas giant's
 * moon lives in its giant's magnetosphere: never quite quiet, stirred more often. Seeded: the same for every player.
 */
export function spaceWeather(system: StarSystem, seed: number, now: number): number {
  // The strongest wind's star (`starWinds`): a close pair's more active one, now and then a near wide companion; its
  // activity as if it blew from where the planet's own star does.
  const strongest = starWinds(system)[0]!;
  const star = strongest.star === system.star ? system.star : { ...strongest.star, activity: strongest.wind * Math.max(1e-4, system.orbit.distance) ** 2 };
  const giant = system.giant !== null;
  const cycle = 0.5 + 0.5 * Math.sin((2 * Math.PI * now) / (star.cycleHours * 3_600_000) + 2 * Math.PI * star.cycleOffset);
  const chance = clamp(0.07 * star.activity * (0.35 + 1.3 * cycle) * (giant ? 1.8 : 1) + (giant ? 0.08 : 0), 0, 0.7);
  const tail = clamp(4 / (Math.sqrt(star.activity) * star.violence), 1.2, 10);
  const slot = Math.floor(now / SLOT);
  let storm = 0;
  for (let s = slot - 1; s <= slot + 1; s++) {
    const random = seededRandom(Math.imul(seed, 2654435761) ^ Math.imul(s, 40503), 93);
    if (random() > chance) continue;
    const peak = (s + 0.2 + random() * 0.6) * SLOT;
    const width = SLOT * (0.25 + random() * 0.3);
    const strength = 0.35 + 0.65 * Math.pow(random(), tail);
    storm = Math.max(storm, strength * Math.exp(-(((now - peak) / width) ** 2)));
  }
  const quiet = (giant ? 0.32 : 0.18) + 0.05 * cycle + 0.04 * Math.sin(now / 1_700_000 + seed);
  return clamp(Math.max(quiet, storm), 0, 1);
}
