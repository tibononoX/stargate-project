// The system's other planets as worlds of their own (docs/real-sky-plan/08; the owner, 2026-12-14: "make every planet in a star system use our planet
// generation, so it can have its real texture in the sky (and atmosphere and eventually just let us go to them like we currently do on the gate's world)").
// Each rocky or dwarf planet an Environment of our own generation and a body, deterministic from the gate's seed and its place in the system, true to what
// the star system map says of it (shared moons.ts `neighbourWorld`: its size, its mass, the light it gets, its air, its warmth, its day and its tilt); what
// each planet reflects on the whole, by colour, and how its light goes with its phase, for its light in the sky. Play in 3D's own: the shared lists the 2D
// game reads are read, never changed. Pure.
import {
  AU_KM,
  BIG_MOON,
  gateTemperature,
  globeLand,
  hasWater,
  landCover,
  meanMolarMass,
  neighbourMoons,
  neighbourWorld,
  regimeOf,
  seededRandom,
  surfaceTemperature,
  systemBodies,
  systemMotion,
  variantOf,
  type Atmosphere,
  type Biome,
  type Environment,
  type PlanetBody,
  type Rgb,
  type StarSystem,
  type SystemBodies,
  type SystemPlanet,
  type Variant,
  type World,
} from '@stargate/shared';
import { airLayers } from './air.ts';
import { sunwardOf, swingsIn, SWINGS } from './climate.ts';
import { summerOver, type GatePlace, type MapOrbit } from './globeMap.ts';
import { GIANT_ALBEDO, lambertPhase, lawOf, moonPhase, PLANET_GROUNDS, planetOver, planetshine, type Heavens, type PhaseLaw, type V3 } from './heavens.ts';
import type { PlanetAir } from './planetAir.ts';
import { reflects } from './light.ts';

const RAD = Math.PI / 180;
const TURN = 2 * Math.PI;
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

/** A neighbour's own seed, for every draw of its own (its land, its plates, its colours): stream 3100 and its place in the system. */
export const neighbourSeed = (seed: number, index: number) => Math.floor(seededRandom(seed, 3100 + index)() * 2 ** 31);

/**
 * One of the system's other planets as Play in 3D has it: which (its place in the system, what the system says of it, the system map's world), and, a
 * rocky or dwarf one, its world of our generation (its own seed, its Environment, its body; none for a giant, which has no ground); what it reflects on
 * the whole by colour (its spherical albedo), its geometric albedo by colour (its light full, as a share of a flat white disc's), and how that goes with
 * its phase (`law`: none, a Lambert ball's; else magnitudes a degree and times the degrees to the fourth, heavens.ts moonPhase); once its map's ground has
 * been baked (maps/ground.ts), those from it (`groundLight`). What its ground reflects on the mean (`mean`: its estimate till then), its air as the sky
 * draws it (`air`: none airless, phase 3, planetAir.ts), whether its face is drawn a plain Lambert ball's (`lambert`: a giant, till its own look).
 */
export type Neighbour = {
  index: number;
  planet: SystemPlanet;
  map: World;
  /** Its world: its seed, its Environment, its body, what its map reads of its system (its year, its tides: globeMap.ts MapOrbit). */
  own: { seed: number; env: Environment; body: PlanetBody; orbit: MapOrbit } | null;
  reflects: V3;
  geometric: V3;
  law: PhaseLaw | null;
  mean: V3;
  air: PlanetAir | null;
  lambert: boolean;
};

/** The air of a world without one (Environment needs one): none, as moons.ts's. */
const AIRLESS: Atmosphere = { pressure: 0, gases: { n2: 1, o2: 0, ar: 0, co2: 0, ch4: 0, h2o: 0, so2: 0 }, dust: 0, haze: 0, clouds: 0 };
/** Under this much air (bar) a world is airless, as everywhere in the game. */
const NO_AIR = 0.003;
/** Oxygen enough to say life made it (Play in 3D's plants: kit.ts OXYGEN_FOR_PLANTS). */
const LIFE_O2 = 0.1;
/**
 * The living biomes by how warm their worlds are on the mean, °C, and how often each is a gate's world (shared environment.ts WORLDS and GATE_BIOMES,
 * copied: the 2D game's lists are read, never changed): a neighbour whose air holds oxygen takes one as warm as it is.
 */
const LIVING: readonly [Biome, number, number, number][] = [
  ['jungle', 24, 30, 0.8],
  ['savanna', 22, 30, 1],
  ['beach', 20, 28, 1],
  ['swamp', 16, 26, 0.6],
  ['mediterranean', 15, 21, 1],
  ['plains', 10, 18, 1],
  ['forest', 8, 15, 1],
  ['heath', 5, 12, 0.6],
  ['taiga', -4, 3, 0.8],
  ['tundra', -12, -5, 0.6],
];
/** Warmer than its biomes, a living world is a hot desert; colder, ice (WORLDS: desert 26 to 42, ice -38 to -14). */
const HOT = 30;
const FROZEN = -14;
/** Under this share of Earth's light an airless world is icy (as the system map's card colours it: sky.ts neighbourLook). */
const ICY_LIGHT = 0.1;
/** The biomes whose worlds hold complex life (system.ts bodyOf's), and those with microbes. */
const COMPLEX: readonly Biome[] = ['forest', 'jungle', 'plains', 'beach', 'swamp', 'savanna', 'taiga', 'tundra', 'mediterranean', 'heath', 'geothermal', 'undersea'];
const MICROBIAL: readonly Biome[] = ['crystal', 'saltflat'];

/**
 * Its biome by its air and its warmth, as the gate's world's is chosen for its own: airless a dead rock, or ice where it gets under a tenth of Earth's
 * light; a thin Martian air, a desert or a dead rock; an Earth's air with oxygen (life made it), a living biome as warm as it is, a hot desert past them,
 * ice under them; an Earth's air without it, rock under an air with its seas (ice frozen, desert hot); a thick one a volcanic hell (a Venus); a hazy one a
 * Titan (ice).
 */
export function biomeOf(world: World, warmth: number, roll: number): Biome {
  const air = world.atmosphere;
  if (!air || air.pressure < NO_AIR || world.air === 'none') return world.insolation < ICY_LIGHT ? 'ice' : 'rocky';
  switch (world.air) {
    case 'thin':
      return roll < 0.6 ? 'desert' : 'rocky';
    case 'thick':
      return 'volcanic';
    case 'hazy':
      return 'ice';
    default:
      break;
  }
  if (warmth < FROZEN) return 'ice';
  if (warmth > HOT) return 'desert';
  if (air.gases.o2 < LIFE_O2) return 'rocky';
  const fits = LIVING.filter(([, lo, hi]) => warmth >= lo - 2 && warmth <= hi + 2);
  if (!fits.length) return [...LIVING].sort((a, b) => Math.min(Math.abs(warmth - a[1]), Math.abs(warmth - a[2])) - Math.min(Math.abs(warmth - b[1]), Math.abs(warmth - b[2])))[0]![0];
  let left = roll * fits.reduce((s, f) => s + f[3], 0);
  for (const f of fits) if ((left -= f[3]) < 0) return f[0];
  return fits[fits.length - 1]![0];
}

/** The stars a planet goes round in the system (a close pair: both), Suns. */
const hostOf = (system: StarSystem, pair: boolean) => (pair ? system.stars.slice(0, 2) : [system.star]).reduce((s, st) => s + st.mass, 0);

/**
 * One of the system's other planets (`index`: its place in `system.planets`, never the gate's), with its world of our generation if it is rocky or a
 * dwarf. `env` and `seed`: the gate's world's.
 */
export function neighbourOf(system: StarSystem, env: Environment, seed: number, index: number, bodies: SystemBodies = systemBodies(system, env, seed)): Neighbour {
  const planet = system.planets[index]!;
  const motion = systemMotion(system, env, seed);
  const host = hostOf(system, motion.pair !== null);
  const map = neighbourWorld(planet, seed, index, system.star, host);
  if (planet.kind === 'gas giant' || planet.kind === 'ice giant') return giantNeighbour(index, planet, map);
  const own = ownWorld(system, env, seed, index, map, motion, host, bodies);
  const { ground, albedo } = estimateOf(own.env, own.seed, own.body, system.star.age, own.orbit.yearDays);
  const airless = own.env.atmosphere.pressure < NO_AIR;
  return {
    index,
    planet,
    map,
    own,
    reflects: albedo,
    geometric: geometricOf(albedo, airless),
    law: airless ? lawOf(own.env.biome === 'ice' ? 'ice' : 'rock') : null,
    mean: ground,
    air: airOf(own.env, own.body),
    lambert: false,
  };
}

/** With air, a Lambert ball's: two thirds of what it reflects; airless, as the Moon is to its ground, its full as bright as what its ground reflects. */
const geometricOf = (reflected: V3, airless: boolean) => (airless ? reflected : reflected.map((c) => (2 / 3) * c)) as unknown as V3;

/** What the sky draws a planet by (glSky360.ts SkyPlanet): how bright it is by its phase, its air, what its ground reflects on the mean. */
export type AsDrawn = Pick<Neighbour, 'geometric' | 'law' | 'air' | 'lambert' | 'mean'>;
/**
 * The gate's world itself as the sky draws its system's other planets (docs/real-sky-plan/10 phase 6: from far out, a disc and then a dot): what it reflects on
 * the whole (`reflects`: world.ts planetReflects), its air as theirs, its ground's mean (its own baked ground's).
 */
export function homeAsDrawn(env: Environment, body: PlanetBody, reflects: V3, mean: V3): AsDrawn {
  const airless = env.atmosphere.pressure < NO_AIR;
  return { geometric: geometricOf(reflects, airless), law: airless ? lawOf(env.biome === 'ice' ? 'ice' : 'rock') : null, air: airOf(env, body), lambert: false, mean };
}

/** Every other planet of the gate's world's system, in its order. */
export function neighboursOf(system: StarSystem, env: Environment, seed: number): Neighbour[] {
  const bodies = systemBodies(system, env, seed);
  return system.planets.flatMap((p, i) => (p.gate ? [] : [neighbourOf(system, env, seed, i, bodies)]));
}

/** Earth masses in a Sun (shared history.ts's, copied). */
const SUN_EARTHS = 332_946;
/**
 * What its map reads of its system (globeMap.ts MapOrbit), as history.ts `raisersOf` has the gate's world's: its year, days; its moons as the system map has
 * them and its sun (none when it is locked to it) raising its tides; whether one of its moons is big enough to steady its axis.
 */
function mapOrbitOf(bodies: SystemBodies, planet: SystemPlanet, starMass: number, yearDays: number, locked: boolean, mass: number): MapOrbit {
  const moons = bodies.bodies.filter((b) => b.parent === planet.id && b.role === 'moon' && b.world && b.orbit).map((b) => ({ mass: b.world!.mass, distanceKm: b.orbit!.distance * AU_KM }));
  const sun = locked ? [] : [{ mass: starMass * SUN_EARTHS, distanceKm: planet.distance * AU_KM }];
  return { yearDays, raisers: [...moons, ...sun], steadied: moons.some((m) => m.mass >= BIG_MOON * mass) };
}

/**
 * Where one would stand on it, what is laid on its map by a place (surface.ts paletteOf: its ground's small patterns; its ground on its ball): on its equator,
 * where its sun stands at noon for good if it is locked to it (climate.ts sunwardOf, its map's own), its prime meridian there (as bodies.ts turns a locked
 * one, that way to its sun). Where one lands is phase 7's (docs/real-sky-plan/08).
 */
export function neighbourPlace(seed: number): GatePlace & { latitude: number } {
  return { up: sunwardOf(seed), facing: 0, above: 0, latitude: 0 };
}
/** What lays its ground on its ball, as maps/groundFrame.ts a gate's world's, by columns: its prime meridian (through `neighbourPlace`), its east, its north, on its map. */
export function neighbourFrame(seed: number): number[] {
  const m = sunwardOf(seed);
  // (Its east its north crossed with its meridian, as it turns: climate.ts pastNoon's.)
  return [...m, m[2], 0, -m[0], 0, 1, 0];
}

/** A rocky or dwarf planet's Environment and body, from what the system map says of it. */
function ownWorld(system: StarSystem, gate: Environment, seed: number, index: number, map: World, motion: ReturnType<typeof systemMotion>, host: number, bodies: SystemBodies): NonNullable<Neighbour['own']> {
  const planet = system.planets[index]!;
  const own = neighbourSeed(seed, index);
  const atmosphere = map.atmosphere && map.atmosphere.pressure >= NO_AIR ? map.atmosphere : AIRLESS;
  const random = seededRandom(own, 3130);
  const roll = random();
  // (Its spin where the system map starts it: bodies.ts's draws on its stream, its axis's way first.)
  const spin = seededRandom(seed, 890 + index);
  spin();
  const turn = spin();
  const yearHours = motion.year / Math.max(1e-9, motion.planets[index]!.rounds);
  const orbitDays = 365.25 * Math.sqrt(planet.distance ** 3 / Math.max(1e-3, host));
  const day: Environment['day'] =
    map.day === null
      ? { minutes: yearHours * 60, offset: turn, latitude: 0, locked: 0 }
      : { minutes: (map.day / 24) * gate.day.minutes, offset: turn, latitude: 0 };
  const draft: Environment = {
    biome: 'rocky',
    detail: 0.6,
    sky: 'atmosphere',
    atmosphere,
    star: { temperature: system.star.temperature, insolation: planet.insolation },
    day,
    moons: Math.min(3, neighbourMoons(planet, map, seed, index, system.star, host).shown.length),
    mount: 'ramp',
    world: 'chosen',
    year: { hours: yearHours, tilt: map.tilt, offset: (((motion.planets[index]!.start / TURN) % 1) + 1) % 1 },
    body: { radius: planet.radius },
    // (No giant: it goes round its star. Without this its own seed would roll it one, shared giant.ts planetGiant.)
    giant: 'none',
  };
  const biome = biomeOf(map, surfaceTemperature(draft), roll);
  const placed = { ...draft, biome };
  // (No stone pillars where no wind or water carved them: shared environment.ts withGeology's.)
  const env = biome === 'rocky' && atmosphere.pressure < NO_AIR && variantOf(placed, own) === 'pillars' ? { ...placed, variant: 'barren' as Variant } : placed;
  const body = bodyOf(env, own, planet, map, seed, index, system.star.age, orbitDays);
  return { seed: own, env, body, orbit: mapOrbitOf(bodies, planet, system.star.mass, orbitDays, day.locked !== undefined, body.mass) };
}

/**
 * Its body, as system.ts makes the gate's world's (copied: `bodyOf` is the 2D's): its size, mass and gravity the system map's, its iron the map's draw, its
 * core molten by its mass and its star's age, its crust's regime (geology.ts regimeOf: no giant kneads it), its field, its air's scale height, whether
 * life is there (its biome's), whether people could live there unaided.
 */
function bodyOf(env: Environment, own: number, planet: SystemPlanet, map: World, seed: number, index: number, age: number, orbitDays: number): PlanetBody {
  const iron = 0.15 + seededRandom(seed, 800 + index)() * 0.3;
  const { mass, gravity, density } = map;
  const radius = planet.radius;
  const molten = mass > 0.5 || (mass > 0.2 && age < 3) || env.biome === 'volcanic';
  const regime = regimeOf(env, { mass, radius, gravity, core: molten ? 'molten' : 'solid' }, age, 0);
  const random = seededRandom(own, 101);
  const spin = Math.exp(Math.log(0.4) + random() * Math.log(2.2 / 0.4));
  const magnetic = molten ? clamp((iron / 0.32) * Math.sqrt(mass) * spin, 0.02, 6) : 0.005 + random() * 0.01;
  const p = env.atmosphere.pressure;
  const kelvin = surfaceTemperature(env) + 273.15;
  const scaleHeight = p < NO_AIR ? 0 : (8.5 * (kelvin / 288)) / (meanMolarMass(env.atmosphere) / 29) / gravity;
  const c = kelvin - 273.15;
  const water = c > -18 && c < 60 ? 1 - Math.abs(c - 22) / 40 : 0;
  const thick = clamp((p - 0.05) / 0.5, 0, 1);
  const shield = clamp(magnetic / 0.3 + p / 5, 0, 1);
  const bearable = gravity > 0.15 && gravity < 3 ? 1 - Math.abs(Math.log(gravity)) / 2 : 0;
  return {
    id: `body-${planet.id}`,
    radius,
    radiusKm: map.radiusKm,
    mass,
    density,
    gravity,
    escape: Number((11.19 * Math.sqrt(density / 5.51) * radius).toFixed(2)),
    iron: Number(iron.toFixed(3)),
    core: molten ? 'molten' : 'solid',
    regime,
    magnetic: Number(magnetic.toFixed(3)),
    tectonics: regime === 'plates',
    dayHours: map.day ?? orbitDays * 24,
    retrograde: false,
    scaleHeight: Number(scaleHeight.toFixed(2)),
    habitability: Number(clamp(water * thick * (0.4 + 0.6 * shield) * bearable, 0, 1).toFixed(3)),
    life: COMPLEX.includes(env.biome) ? 'complex' : MICROBIAL.includes(env.biome) ? 'microbial' : 'none',
    oval: null,
  };
}

/**
 * A thick air's clouds, how thick (optical depth): a Venus's deck, such as alone reflects on the whole, by two streams, what Venus does over all its light
 * (its Bond albedo 0.76, NASA's fact sheet); with its air over it, some 0.86 in the visible, where it takes less (its geometric albedo 0.689 in V: Mallama,
 * Krobusek and Pavlov 2017). The Earth's, the mean of every other world's: heavens.ts PLANET_GROUNDS.
 */
export const THICK_CLOUDS = 40;
/** A thick air: a Venus's (sky.ts neighbourLook's 'thick', 15 to 90 bar). */
const THICK_AIR = 8;
/** A seasonal land's summer look, as world.ts paints the gate's world's. */
const SUMMER: Partial<Record<Biome, Variant>> = { forest: 'mixed', taiga: 'spruce', tundra: 'summer', savanna: 'green' };
const of = (c: Rgb, k = 1): V3 => [(c.r / 255) * k, (c.g / 255) * k, (c.b / 255) * k];

/**
 * What a world reflects on the whole, by colour (heavens.ts planetAlbedo, as world.ts planetReflects has the home planet's): its open sea (its water's share
 * of its face, geology.ts globeLand, less what is frozen), its ice (where its summer stays under freezing, by latitude: `iceShare`), its land by its covers'
 * colours (shared palette.ts landCover, linear: its grass, its woods, its soil, its rock), under its air and its clouds (a thick air's as a Venus's). An
 * estimate from its Environment till its map is made (docs/real-sky-plan/08 phase 2).
 */
export function estimateOf(env: Environment, seed: number, body: PlanetBody, age: number, yearDays: number): { ground: V3; albedo: V3 } {
  const sea = globeLand(env, seed, body, age).sea;
  const ice = hasWater(env) ? iceShare(env, yearDays) : 0;
  const cover = landCover({ ...env, variant: SUMMER[env.biome] ?? env.variant }, seed);
  // (Its plants only where life is; its main cover twice: an ice world's snow, a desert's sand, a dead rock's rock.)
  const lands = [of(cover.soil), of(cover.rock), ...(body.life === 'complex' ? [of(cover.grass), of(cover.forest, 1.02)] : []), of(cover[cover.cover])];
  const land = [0, 1, 2].map((c) => lands.reduce((s, l) => s + reflects(l[c]!), 0) / lands.length) as unknown as V3;
  const { sea: seaReflects, ice: iceReflects } = PLANET_GROUNDS;
  const open = sea * (1 - ice);
  const ground = land.map((l) => open * seaReflects + ice * iceReflects + Math.max(0, 1 - open - ice) * l) as unknown as V3;
  return { ground, albedo: planetOver(veilOf(env, body), ground).albedo };
}

/** What is over its ground: its air (air.ts airLayers), its clouds' share, a thick air's clouds as a Venus's. */
function veilOf(env: Environment, body: PlanetBody) {
  const p = env.atmosphere.pressure;
  return { air: airLayers(env, body.scaleHeight * 1000, body.radiusKm * 1000), clouds: p >= NO_AIR ? env.atmosphere.clouds : 0, ...(p >= THICK_AIR ? { cloudDepth: THICK_CLOUDS } : {}) };
}

/**
 * Its light once its map's ground is baked (maps/ground.ts; docs/real-sky-plan/08 phase 2), in place of `albedoOf`'s estimate: `mean`, what its ground
 * reflects on the mean over its whole face (linear, by colour: its sea, its ice, its land as its map has them), under its air and its clouds (heavens.ts
 * planetOver). And what its disc shows of its ground: at a place whose ground reflects g, its light as much as what it reflects there would be beside its
 * whole's, to first order round its mean (`veil` + `seen` g: 1 at its mean; airless, g over its mean; under a Venus's deck, all but nothing of it).
 */
export function groundLight(n: Neighbour, mean: V3): Neighbour {
  if (!n.own) return n;
  const { albedo } = planetOver(veilOf(n.own.env, n.own.body), mean);
  return { ...n, reflects: albedo, geometric: geometricOf(albedo, n.own.env.atmosphere.pressure < NO_AIR), mean };
}

/**
 * A thick air's cloud deck tops where its pressure is some 40 mbar (Venus's at some 70 km: the Venus International Reference Atmosphere, Seiff et al. 1985):
 * what of its air is over it, a share of all of it.
 */
export const DECK_TOP = 0.04;
/**
 * Its air as the sky draws it far off (planetAir.ts): from its layers (air.ts airLayers), straight up, by colour, what its gas scatters, what its dust and its
 * haze scatter and how far forward (their g, by what each scatters), what all of it takes; how high it is (its scale height, each layer's by what it
 * scatters); its clouds' share and what their deck reflects alone (two streams, Bohren 1987, as heavens.ts planetOver has them: a Venus's 40 deep, else the
 * Earth's mean); a thick air's only what is over its deck. None airless.
 */
export function airOf(env: Environment, body: PlanetBody): PlanetAir | null {
  const p = env.atmosphere.pressure;
  if (p < NO_AIR) return null;
  const a = airLayers(env, body.scaleHeight * 1000, body.radiusKm * 1000);
  const over = p >= THICK_AIR ? Math.min(1, DECK_TOP / p) : 1;
  const each = (f: (c: number) => number) => [0, 1, 2].map((c) => f(c) * over) as unknown as V3;
  const [gas, dust, haze] = [a.gasScatters[1]! * a.gas, a.dustScatters[1]! * a.dust, a.hazeScatters[1]! * a.haze];
  const tau = (p >= THICK_AIR ? THICK_CLOUDS : PLANET_GROUNDS.cloudDepth) * (1 - PLANET_GROUNDS.cloudG);
  return {
    height: (gas * a.gas + dust * a.dust + haze * a.haze) / Math.max(1e-12, gas + dust + haze),
    rayleigh: each((c) => a.gasScatters[c]! * a.gas),
    mie: each((c) => a.dustScatters[c]! * a.dust + a.hazeScatters[c]! * a.haze),
    takes: each((c) => a.gasTakes[c]! * a.gas + a.dustTakes[c]! * a.dust + a.hazeTakes[c]! * a.haze + a.ozoneTakes[c]! * a.ozone[1]),
    g: dust + haze > 0 ? (a.dustG[1]! * dust + a.hazeG * haze) / (dust + haze) : 0,
    clouds: env.atmosphere.clouds,
    deck: tau / (2 + tau),
  };
}

/**
 * The share of a world's face whose summer stays under freezing (-1 °C, as the far land and planetReflects take it): its warmth by latitude (environment.ts
 * gateTemperature, its tilt), its summer over it as globeMap.ts has it (summerOver, its seasons by its year's length: climate.ts swingsIn), each latitude as
 * much as it covers of the ball.
 */
export function iceShare(env: Environment, yearDays: number): number {
  const tilt = env.year?.tilt ?? 0;
  const seasons = swingsIn(2 * SWINGS.coast, Math.max(1, yearDays))[0] / (2 * SWINGS.coast);
  let [ice, all] = [0, 0];
  for (let lat = -89.5; lat < 90; lat += 1) {
    const w = Math.cos(lat * RAD);
    all += w;
    const summer = gateTemperature({ ...env, day: { ...env.day, latitude: lat, locked: undefined } }, tilt) + summerOver(lat, seasons);
    if (summer < -1) ice += w;
  }
  return ice / all;
}

/**
 * A giant of the system (no world of ours: no ground): as bright full as its kind is measured (heavens.ts GIANT_ALBEDO: a ringed gas giant a Saturn, else a
 * Jupiter; a ringed ice giant a Uranus, else a Neptune), its hue the system map's colour, its light by its phase a Lambert ball's.
 */
function giantNeighbour(index: number, planet: SystemPlanet, map: World): Neighbour {
  const kind = planet.kind === 'gas giant' ? (map.rings ? 'saturnian' : 'jovian') : map.rings ? 'ice' : 'neptunian';
  const hue = of(map.color).map(reflects);
  const lum = 0.2126 * hue[0]! + 0.7152 * hue[1]! + 0.0722 * hue[2]!;
  const geometric = hue.map((c) => (c / Math.max(1e-6, lum)) * GIANT_ALBEDO[kind]) as unknown as V3;
  const spherical = geometric.map((c) => 1.5 * c) as unknown as V3;
  return { index, planet, map, own: null, reflects: spherical, geometric, law: null, mean: spherical, air: null, lambert: true };
}

/** A unit quaternion (x, y, z, w): a turn. */
export type Turn = [number, number, number, number];
/**
 * What takes a way of the gate's land's frame onto a planet's map (its ground's, maps/ground.ts), as a turn, for its disc (glSky360.ts): `axis` and
 * `meridian` its north pole's way and where its prime meridian faces in that frame (heavens.ts; its meridian square to its axis, as a locked one's is not
 * quite), `frame` its ground's on its map by columns (its meridian, its east, its north: `neighbourFrame`).
 */
export function groundTurn(axis: V3, meridian: V3, frame: readonly number[]): Turn {
  const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
  const a = axis.map((c) => c / Math.hypot(...axis));
  const flat = meridian.map((c, i) => c - a[i]! * dot(meridian, a));
  const m = flat.map((c) => c / Math.max(1e-12, Math.hypot(...flat)));
  const e = [a[1]! * m[2]! - a[2]! * m[1]!, a[2]! * m[0]! - a[0]! * m[2]!, a[0]! * m[1]! - a[1]! * m[0]!];
  const rows = [m, e, a];
  // (Its map's way: the way's own along its meridian, east and north, each its column of `frame`.)
  const r = (i: number, j: number) => frame[i]! * rows[0]![j]! + frame[3 + i]! * rows[1]![j]! + frame[6 + i]! * rows[2]![j]!;
  const trace = r(0, 0) + r(1, 1) + r(2, 2);
  if (trace > 0) {
    const k = 2 * Math.sqrt(1 + trace);
    return [(r(2, 1) - r(1, 2)) / k, (r(0, 2) - r(2, 0)) / k, (r(1, 0) - r(0, 1)) / k, k / 4];
  }
  if (r(0, 0) > r(1, 1) && r(0, 0) > r(2, 2)) {
    const k = 2 * Math.sqrt(1 + r(0, 0) - r(1, 1) - r(2, 2));
    return [k / 4, (r(0, 1) + r(1, 0)) / k, (r(0, 2) + r(2, 0)) / k, (r(2, 1) - r(1, 2)) / k];
  }
  if (r(1, 1) > r(2, 2)) {
    const k = 2 * Math.sqrt(1 + r(1, 1) - r(0, 0) - r(2, 2));
    return [(r(0, 1) + r(1, 0)) / k, k / 4, (r(1, 2) + r(2, 1)) / k, (r(0, 2) - r(2, 0)) / k];
  }
  const k = 2 * Math.sqrt(1 + r(2, 2) - r(0, 0) - r(1, 1));
  return [(r(0, 2) + r(2, 0)) / k, (r(1, 2) + r(2, 1)) / k, k / 4, (r(1, 0) - r(0, 1)) / k];
}
/** A way turned (glSky360.ts's `turned`): v + 2 q × (q × v + w v). */
export function turned(q: Turn, v: V3): V3 {
  const [x, y, z, w] = q;
  const c1 = [y * v[2] - z * v[1] + w * v[0], z * v[0] - x * v[2] + w * v[1], x * v[1] - y * v[0] + w * v[2]];
  return [v[0] + 2 * (y * c1[2]! - z * c1[1]!), v[1] + 2 * (z * c1[0]! - x * c1[2]!), v[2] + 2 * (x * c1[1]! - y * c1[0]!)];
}

/**
 * The system's other planets as the sky and the land have them (docs/real-sky-plan/08 phases 1 and 5), each with its world (`all`): how big it is (its radius
 * over its distance), its phase angle (between its sun from it and the eye from it), its light at the planet by colour, a share of the star's
 * (`neighbourLight`: as the sky draws it, as it lights the land); the planet's own light on it, a share of the star's, by colour (planetshine, as on the moons:
 * what the planet reflects on the whole, `reflected`, by its phase seen from there, as big as it is from there; `radius` the planet's, m). Seen from `eye` (m, from
 * the planet's middle, in its land's frame: phase 6, space.ts): its way (`way`), how far and how big it is from there, its phase there; the planet's light
 * on it as it is wherever one sees it from.
 */
export function neighbourLightsOf(
  h: Pick<Heavens, 'planets' | 'sun'>,
  all: readonly Neighbour[],
  reflected: V3,
  radius: number,
  eye: V3 = [0, 0, 0],
): { n: Neighbour; p: Heavens['planets'][number]; way: V3; far: number; wide: number; alpha: number; light: V3; shine: V3 }[] {
  return h.planets.flatMap((p) => {
    const n = all.find((x) => x.index === p.index);
    if (!n) return [];
    const at = p.way.map((c) => c * p.far) as unknown as V3;
    const to = at.map((c, i) => c - eye[i]!);
    const far = Math.hypot(...to);
    const way = to.map((c) => c / far) as unknown as V3;
    const wide = Math.min(0.9999, p.radius / far);
    const alpha = Math.acos(Math.max(-1, Math.min(1, -(p.sun[0] * way[0] + p.sun[1] * way[1] + p.sun[2] * way[2]))));
    const k = planetshine(at, h.sun, radius);
    return [{ n, p, way, far, wide, alpha, light: neighbourLight(n, alpha, p.light, wide), shine: reflected.map((c) => c * k) as unknown as V3 }];
  });
}

/**
 * Its light at the eye by colour, as a share of the star's at the home planet: its geometric albedo, by its phase (`alpha`, radians: between its sun and the
 * eye, from it), the light it gets beside the home planet's (`light`), and how big it looks (`wide`: its radius over its distance).
 */
export function neighbourLight(n: Pick<AsDrawn, 'geometric' | 'law'>, alpha: number, light: number, wide: number): V3 {
  const phase = n.law ? moonPhase(alpha, n.law) : lambertPhase(alpha);
  return n.geometric.map((c) => c * phase * light * wide * wide) as unknown as V3;
}
