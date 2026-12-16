// A real world for the tree maker, from its seed (docs/SEEDED_TREES_PLAN.md, phase 2): its numbers as its trees feel them, and each land of it where trees stand, the place
// in it nearest that land's usual climate, read off a small map of the world (camera/globeMap.ts: some second to make). Pure.
import { meanMolarMass, normalizedGases, seededPlanet, starSystem, starWinds, yearOf, type Environment, type PlanetBody, type StarSystem } from '@stargate/shared';
import { SEA, jetsOf, tropicsOf } from '../camera/climate.ts';
import { COVERS, WOODED, type Cover } from '../camera/cover.ts';
import { cellAreas, coversOf } from '../camera/coverMap.ts';
import { faceWay, globeSteps } from '../camera/globeMap.ts';
import type { Four, TreePlace, TreeWorld } from './world.ts';

/** A land of a world where trees stand: its cover, how much of the world's land it is, where its usual place is, that place's climate. */
export type Land = { cover: Cover; share: number; latitude: number; place: TreePlace };
export type RealWorld = { seed: number; world: TreeWorld; lands: Land[]; /** Its year, real hours; its axis's tilt, degrees. */ hours: number; tilt: number; /** Why it has no trees, if it has none. */ none?: string };

/** The map's size a side: enough for a land's climate. */
const SIZE = 24;
/** How far apart trees stand in each land: 0 a closed wood, 1 each alone. */
export const OPEN: Partial<Record<Cover, number>> = { savanna: 0.95, mediterranean: 0.75, 'heath and moor': 0.9, marsh: 0.8, bog: 0.85, beach: 0.9, taiga: 0.35, woods: 0.25, jungle: 0.08, 'evergreen forest': 0.2, 'temperate rainforest': 0.15 };
const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));

/** A world as its trees feel it. */
export function treeWorldFrom(env: Environment, system: StarSystem, body: PlanetBody): TreeWorld {
  const { o2, co2 } = normalizedGases(env.atmosphere), pressure = env.atmosphere.pressure;
  // How much its star's flares reach its ground: its wind there (the Sun's here 1), what its field and its air turn away.
  const flares = clamp(Math.log10(Math.max(1, starWinds(system)[0]?.wind ?? 1)) / 2.5);
  const harsh = flares * (1 - 0.5 * clamp(body.magnetic / 0.5)) * clamp(1.25 - 0.4 * pressure);
  return { gravity: body.gravity, pressure, mass: meanMolarMass(env.atmosphere), oxygen: o2, co2: co2 * pressure * 1e6, star: env.star.temperature, sun: env.star.insolation, harsh };
}
/** A seed's world as its trees feel it: its gate's world's numbers. */
export function treeWorldOf(seed: number) {
  const env = seededPlanet(seed), system = starSystem(env, seed), body = system.planet;
  return { env, system, body, world: treeWorldFrom(env, system, body) };
}

export function realWorld(seed: number): RealWorld {
  const { env, system, body, world } = treeWorldOf(seed);
  const year = yearOf(env, seed), out: RealWorld = { seed, world, lands: [], hours: year.hours, tilt: year.tilt };
  if (body.life !== 'complex') return { ...out, none: 'Nothing but microbes at most lives on it' };
  const { map, steps } = globeSteps(env, seed, body, system.star.age, SIZE), climate = steps.climate, covers = coversOf(map), areas = cellAreas(map.size);
  const tropics = tropicsOf(body.dayHours, body.radius), jets = jetsOf(tropics, climate.jets);
  let land = 0;
  for (let c = 0; c < covers.length; c++) if (covers[c]! >= 0) land += areas[c]!;
  const latitudeOf = (c: number) => {
    const n = map.size * map.size, k = c % n, d = faceWay(Math.floor(c / n), ((k % map.size) + 0.5) / map.size, (Math.floor(k / map.size) + 0.5) / map.size);
    return (Math.asin(clamp(d[1] / Math.hypot(...d), -1, 1)) * 180) / Math.PI;
  };
  COVERS.forEach((cover, i) => {
    if (WOODED[cover] <= 0) return;
    const cells = [...covers.keys()].filter((c) => covers[c] === i && climate.koppen[c] !== SEA);
    const share = cells.reduce((s, c) => s + areas[c]!, 0) / Math.max(1e-9, land);
    if (share < 0.01) return;
    // The cell nearest the mean of its warmth, its year's swing and its rain, each by how much they vary.
    const of = [climate.warmth, climate.swing, climate.rain, climate.pet];
    const means = of.map((v) => cells.reduce((s, c) => s + v[c]!, 0) / cells.length), wide = of.map((v, k) => Math.sqrt(cells.reduce((s, c) => s + (v[c]! - means[k]!) ** 2, 0) / cells.length) + 1e-3);
    const off = (c: number) => of.reduce((s, v, k) => s + ((v[c]! - means[k]!) / wide[k]!) ** 2, 0);
    const c = cells.reduce((a, b) => (off(b) < off(a) ? b : a)), latitude = latitudeOf(c);
    // (Its four moments from its own summer on: the south's half a year round.)
    const four = (v: ArrayLike<number>) => [0, 1, 2, 3].map((k) => v[c * 4 + ((k + (latitude < 0 ? 2 : 0)) % 4)]!) as unknown as Four;
    // (How hard it blows there is not on the map: a light wind, more under its jets.)
    const jet = Math.max(0, ...jets.map((j) => Math.exp(-(((Math.abs(latitude) - j) / 10) ** 2) / 2)));
    out.lands.push({ cover, share, latitude, place: { warmth: four(climate.seasons), rain: four(climate.rains), drying: Math.max(0.05, climate.pet[c]!), wind: 2.5 + 1.5 * jet, open: OPEN[cover] ?? 0.5 } });
  });
  out.lands.sort((a, b) => b.share - a.share);
  return out.lands.length ? out : { ...out, none: 'No land on it where trees could stand' };
}
