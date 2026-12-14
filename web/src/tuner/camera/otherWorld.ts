// A planet of a star system as a world of its own (docs/real-sky-plan/08 and 10): its own seed, its Environment of our generation and its body, deterministic
// from its gate's world's seed and its place in the system, true to what the star system map says of it (shared moons.ts `neighbourWorld`); how its ground
// lies on its ball, where one would stand on it or comes down on it. What the sky draws of it is neighbours.ts's; this is kept apart from it so that a
// page can know its world before anything else (planet.ts: phase 8, a page whose world is another planet). Play in 3D's own: the shared lists the 2D game
// reads are read, never changed. Pure.
import {
  AU_KM,
  BIG_MOON,
  EARTH_KM,
  meanMolarMass,
  neighbourMoons,
  neighbourWorld,
  regimeOf,
  seededPlanet,
  seededRandom,
  starSystem,
  surfaceTemperature,
  systemBodies,
  systemMotion,
  variantOf,
  type Atmosphere,
  type Biome,
  type Environment,
  type Moon,
  type MoonSurface,
  type PlanetBody,
  type SystemBody,
  type StarSystem,
  type SystemBodies,
  type SystemPlanet,
  type Variant,
  type World,
} from '@stargate/shared';
import { sunwardOf } from './climate.ts';
import type { GatePlace, MapOrbit, V3 } from './globeMap.ts';

const TURN = 2 * Math.PI;
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

/** A planet's world of our generation: its own seed, its Environment, its body, what its map reads of its system (its year, its tides: globeMap.ts MapOrbit). */
export type OwnWorld = { seed: number; env: Environment; body: PlanetBody; orbit: MapOrbit };

/** A neighbour's own seed, for every draw of its own (its land, its plates, its colours): stream 3100 and its place in the system. */
export const neighbourSeed = (seed: number, index: number) => Math.floor(seededRandom(seed, 3100 + index)() * 2 ** 31);

/** The air of a world without one (Environment needs one): none, as moons.ts's. */
export const AIRLESS: Atmosphere = { pressure: 0, gases: { n2: 1, o2: 0, ar: 0, co2: 0, ch4: 0, h2o: 0, so2: 0 }, dust: 0, haze: 0, clouds: 0 };
/** Under this much air (bar) a world is airless, as everywhere in the game. */
export const NO_AIR = 0.003;
/** Oxygen enough to say life made it (Play in 3D's plants: kit.ts OXYGEN_FOR_PLANTS). */
export const LIFE_O2 = 0.1;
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
export const COMPLEX: readonly Biome[] = ['forest', 'jungle', 'plains', 'beach', 'swamp', 'savanna', 'taiga', 'tundra', 'mediterranean', 'heath', 'geothermal', 'undersea'];
export const MICROBIAL: readonly Biome[] = ['crystal', 'saltflat'];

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
export const hostOf = (system: StarSystem, pair: boolean) => (pair ? system.stars.slice(0, 2) : [system.star]).reduce((s, st) => s + st.mass, 0);

/**
 * Planet `index` of seed `seed`'s system as a world of its own (its seed, its Environment, its body, what its map reads of its system), as its gate's world's
 * system has it: what maps/groundWorker.ts paints its ground from, and what a page whose world it is stands on (phase 8). None for a giant, nor for the gate's
 * world itself (its own seed's).
 */
export function worldOfPlanet(seed: number, index: number): OwnWorld | null {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const planet = system.planets[index];
  if (!planet || planet.gate || planet.kind === 'gas giant' || planet.kind === 'ice giant') return null;
  // (As neighbours.ts neighbourOf makes it.)
  const motion = systemMotion(system, env, seed);
  const host = hostOf(system, motion.pair !== null);
  return ownWorld(system, env, seed, index, neighbourWorld(planet, seed, index, system.star, host), motion, host, systemBodies(system, env, seed));
}
/** What its sky does to whoever stands on another planet (place.ts dangersOf): its system's stars as its gate's world has them, its own body and tilt, no giant. */
export function systemOfPlanet(system: StarSystem, own: OwnWorld): Pick<StarSystem, 'planet' | 'stars' | 'layout' | 'giant' | 'orbit'> {
  return { ...system, planet: own.body, giant: null, orbit: { ...system.orbit, tilt: own.env.year?.tilt ?? 0 } };
}

/** Earth masses in a Sun (shared history.ts's, copied). */
export const SUN_EARTHS = 332_946;
/**
 * What its map reads of its system (globeMap.ts MapOrbit), as history.ts `raisersOf` has the gate's world's: its year, days; its moons as the system map has
 * them and its sun (none when it is locked to it) raising its tides; whether one of its moons is big enough to steady its axis.
 */
export function mapOrbitOf(bodies: SystemBodies, planet: SystemPlanet, starMass: number, yearDays: number, locked: boolean, mass: number): MapOrbit {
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

/** A way on its map from its latitude and its longitude east of its prime meridian (`neighbourFrame`), radians: where one comes down on it (phase 8). */
export function wayOnPlanet(seed: number, latitude: number, longitude: number): V3 {
  const [m, e] = [sunwardOf(seed), [sunwardOf(seed)[2], 0, -sunwardOf(seed)[0]]] as const;
  const c = Math.cos(latitude);
  return [c * (Math.cos(longitude) * m[0] + Math.sin(longitude) * e[0]!), Math.sin(latitude), c * (Math.cos(longitude) * m[2] + Math.sin(longitude) * e[2]!)];
}
/** And back: a way on its map, its latitude and its longitude east of its prime meridian, radians. */
export function latLonOnPlanet(seed: number, way: readonly number[]): [number, number] {
  const m = sunwardOf(seed);
  const l = Math.hypot(way[0]!, way[1]!, way[2]!);
  return [Math.asin(Math.max(-1, Math.min(1, way[1]! / l))), Math.atan2(way[0]! * m[2] - way[2]! * m[0], way[0]! * m[0] + way[2]! * m[2])];
}

/** A rocky or dwarf planet's Environment and body, from what the system map says of it. */
export function ownWorld(system: StarSystem, gate: Environment, seed: number, index: number, map: World, motion: ReturnType<typeof systemMotion>, host: number, bodies: SystemBodies): OwnWorld {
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
export function bodyOf(env: Environment, own: number, planet: SystemPlanet, map: World, seed: number, index: number, age: number, orbitDays: number): PlanetBody {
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

/** A moon's own seed, for every draw of its own (its land, its colours): stream 3200 and on by its id on the system map (600 streams; no other is there). */
export const moonSeed = (seed: number, id: string) => Math.floor(seededRandom(seed, 3200 + (idHash(id) % 600))() * 2 ** 31);
/** A string's own number (FNV-1a), the same on every page. */
const idHash = (id: string) => {
  let h = 2166136261;
  for (let i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 16777619) >>> 0;
  return h;
};
/**
 * A moon's ground as a world of ours (docs/real-sky-plan/11 phase 1), by what the system map says it is (shared moons.ts MoonSurface): rock, grey and
 * cratered; dark, a basalt's ash; ice, a glacier's; sulphur, a volcanic world's lava (Io); haze, ice under its thick hazy air (Titan).
 */
export const MOON_GROUNDS: Record<MoonSurface, { biome: Biome; variant: Variant }> = {
  rock: { biome: 'rocky', variant: 'barren' },
  dark: { biome: 'volcanic', variant: 'ash' },
  ice: { biome: 'ice', variant: 'glacier' },
  sulphur: { biome: 'volcanic', variant: 'lava' },
  haze: { biome: 'ice', variant: 'glacier' },
};

/**
 * Moon `id` of seed `seed`'s system (its id on the system map: shared moons.ts, the gate's world's `…-moon-1`, another planet's `…-1`) as a world of its
 * own (docs/real-sky-plan/11 phase 1), as `worldOfPlanet` makes a planet's: what maps/groundWorker.ts paints its ground from. None but for a moon there.
 */
export function worldOfMoon(seed: number, id: string): OwnWorld | null {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const bodies = systemBodies(system, env, seed);
  const moon = bodies.byId.get(id);
  if (!moon || moon.role !== 'moon' || !moon.world) return null;
  const planet = moon.parent ? (bodies.byId.get(moon.parent) ?? null) : null;
  return ownMoon(system, env, seed, moon, planet);
}

/**
 * A moon's Environment and body, from what the system map says of it (its card, shared moons.ts Moon: nothing of it changed): its ground by its kind
 * (`MOON_GROUNDS`), its air (a haze moon's; else none), the light it gets; its day one of its rounds, its face to its planet (the game's pace, as every
 * world's: its hours so many of the game's minutes), or its own; its year its planet's; its size, mass and gravity the card's.
 */
export function ownMoon(system: StarSystem, gate: Environment, seed: number, moon: SystemBody, planet: SystemBody | null): OwnWorld {
  const map = moon.world!;
  const card = map as Partial<Moon>;
  const own = moonSeed(seed, moon.id);
  const atmosphere = map.atmosphere && map.atmosphere.pressure >= NO_AIR ? map.atmosphere : AIRLESS;
  const kind = MOON_GROUNDS[moon.surface ?? 'rock'];
  const round = Math.max(0.05, card.days ?? 1);
  const dayHours = map.day ?? round * 24;
  // (Its year its planet's round its star, as the system map has it.)
  const host = hostOf(system, false);
  const there = planet?.planet;
  const orbitDays = there ? 365.25 * Math.sqrt(there.distance ** 3 / Math.max(1e-3, host)) : 365.25;
  const env: Environment = {
    biome: kind.biome,
    variant: kind.variant,
    detail: 0.6,
    sky: 'atmosphere',
    atmosphere,
    star: { temperature: system.star.temperature, insolation: map.insolation },
    day: { minutes: (dayHours / 24) * gate.day.minutes, offset: 0, latitude: 0 },
    moons: 0,
    mount: 'ramp',
    world: 'chosen',
    year: { hours: orbitDays * 24, tilt: map.tilt, offset: 0 },
    body: { radius: map.radiusKm / EARTH_KM },
    giant: 'none',
  };
  // (Its iron's draw on a stream of its own: bodyOf's 800 and on, here 4,800 to 5,299.)
  const like = { id: moon.id, radius: map.radiusKm / EARTH_KM } as SystemPlanet;
  const body = bodyOf(env, own, like, map, seed, 4000 + (idHash(moon.id) % 500), system.star.age, round);
  return { seed: own, env, body, orbit: { yearDays: orbitDays, raisers: [], steadied: false } };
}
