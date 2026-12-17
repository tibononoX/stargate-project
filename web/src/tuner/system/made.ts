// The star system viewer's world (SystemViewer.tsx; the owner's request, 2026-12-09: "a star system viewer ... to visualize each things that made the
// planet"): a seed's planet made as the game and the 3D planet make it (shared stars.ts, system.ts, geology.ts; the camera's globeMap.ts), and each of
// its steps: what it is in a few words, the numbers that made it, how its map is coloured, what is under the pointer. Pure.
import { MAP_NARROWEST, mapCraters } from '../camera/mapCraters.ts';
import {
  BIOME_LABELS,
  EARTH_HEAT,
  REGIME_WORDS,
  ROCK_LABELS,
  ROCKS,
  hasWater,
  innerHeat,
  tidalHeat,
  peakHeight,
  raisersOf,
  rockOf,
  rockPossible,
  seededPlanet,
  starSystem,
  yearOf,
  surfaceTemperature,
  tidesOf,
  waterLayer,
  type Environment,
  type PlanetBody,
  type StarSystem,
} from '@stargate/shared';
import { BIOMES, biomeAt, type QuickBiome } from '../camera/biomes.ts';
import { cellWay, COVERS, coverShares, earthWords, KIND_NAMES, kindOf, nearestCover } from '../camera/coverMap.ts';
import { kitOf } from '../camera/kit.ts';
import { fieldOf } from '../camera/biomeKit.ts';
import { EDGES, floorDepth, OLDEST, REEFS } from '../camera/coasts.ts';
import { tunedWorld, type Tuning } from '../camera/tuning.ts';
import { ARCS, GIANTS, KINDS, PATERAE, SPOTS, type Kind } from '../camera/volcanoes.ts';
import { SNOW, type SeasonNow } from './season.ts';
import { surfaceOf } from './surface.ts';
import { LEVEL as BAKED_LEVEL, SIDE as BAKED_SIDE, type Baked } from './surfaceTexture.ts';
import { ANSWERS, CARRIED, CONTRAST, CYCLONES, DRY_BELT, FOLLOWS, GYRES, HEAT, HIGHS, jetsOf, KOPPEN, LOCKED, MILD_WEST, MOMENTS, MONSOON, OFFSET, RAIN, SEA, SEAS, SINKS, STORMS, SWINGS, UPWELLING, type Koppen } from '../camera/climate.ts';
import type { Lod } from '../camera/lod.ts';
import { WATER } from '../camera/water.ts';
import { cellAround, cellKm, CHANNELS, faceWay, globeSteps, iceCap, iceEdge, mapAt, MEETINGS, neighboursOf, STANDS, toMap, wayFace, FACE, type GlobeMap, type GlobeSteps, type V3 } from '../camera/globeMap.ts';
import { APRON, FLAT, KAWOOSH, REGION } from '../camera/land.ts';
import { BARE_BANKS, BRAID, COAST_TIDES, DISTRICTS, MOUTH_FLOW, PATTERNS, SINUOUS, TIDAL } from '../camera/shapes.ts';
import { BEACHES, CANYONS, DOMES, DRIED, FLOODS, INSELBERGS, LOESS, MARKS, SHORES, TERRACES } from '../camera/marks.ts';
import { BY_WATER, dangersOf, drawnOf, KIND, placeGate, RIVER, STEEPEST, type Placed } from '../camera/place.ts';

const RAD = Math.PI / 180;
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (v: V3): V3 => {
  const n = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a), 0, 1);
  return t * t * (3 - 2 * t);
};

// ------------------------------------------------------------------------------------------ the planet

/** A planet made from its seed, and what it was made of. */
export type Made = {
  seed: number;
  env: Environment;
  system: StarSystem;
  body: PlanetBody;
  map: GlobeMap;
  steps: GlobeSteps;
  /** Where the gate stands on it, and what it is there (camera/place.ts). */
  place: Placed;
  /** Each cell's middle, and its share of the sphere. */
  ways: V3[];
  areas: Float32Array;
  /** What was set by hand over its seed's draws (camera/tuning.ts: the 3D planet viewer's). */
  tuning: Tuning;
};

/**
 * A seed's planet: its world (environment.ts seededPlanet), its star system and body, its map, its gate on it, with what is set by hand over its
 * draws (camera/tuning.ts `tunedWorld`). `size`: its map's cells a face's side.
 */
export function madeOf(seed: number, size = FACE, tuning: Tuning = {}): Made {
  const { env, body, age } = tunedWorld(seed, tuning);
  const own = starSystem(env, seed);
  const system = { ...own, planet: body };
  const { map, steps, plan } = globeSteps(env, seed, body, age, size, tuning);
  const place = placeGate(map, env, seed, body.gravity, dangersOf(env, own), drawnOf(map), plan);
  const n = 6 * size * size;
  const ways: V3[] = new Array(n);
  const areas = new Float32Array(n);
  for (let f = 0; f < 6; f++)
    for (let j = 0; j < size; j++)
      for (let i = 0; i < size; i++) {
        const c = (f * size + j) * size + i;
        const [a, b] = [(2 * (i + 0.5)) / size - 1, (2 * (j + 0.5)) / size - 1];
        ways[c] = faceWay(f, (i + 0.5) / size, (j + 0.5) / size);
        areas[c] = 1 / (1 + a * a + b * b) ** 1.5;
      }
  return { seed, env, system, body, map, steps, place, ways, areas, tuning };
}

/** The cell the way d is in. */
export function cellOf(size: number, d: V3): number {
  const [f, s, t] = wayFace(d);
  return (f * size + Math.min(size - 1, Math.floor(t * size))) * size + Math.min(size - 1, Math.floor(s * size));
}
/** One number per cell, the way d, between the cells (as globeMap.ts mapAt reads the map). */
export function valueAt(values: Float32Array, size: number, d: V3): number {
  const [face, s, t] = wayFace(d);
  const [x, y] = [s * size - 0.5, t * size - 0.5];
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [u, v] = [x - i, y - j];
  const at = (a: number, b: number) => values[cellAround(face, a, b, size)]!;
  return (at(i, j) * (1 - u) + at(i + 1, j) * u) * (1 - v) + (at(i, j + 1) * (1 - u) + at(i + 1, j + 1) * u) * v;
}

/** Latitude and longitude of a way of the map, degrees (east positive: the map's east, globeMap.ts's `cross([0, 1, 0], d)`). */
export const latOf = (d: V3) => Math.asin(clamp(d[1], -1, 1)) / RAD;
export const lonOf = (d: V3) => Math.atan2(-d[2], d[0]) / RAD;
/** And back. */
export const wayOf = (lat: number, lon: number): V3 => [Math.cos(lat * RAD) * Math.cos(lon * RAD), Math.sin(lat * RAD), -Math.cos(lat * RAD) * Math.sin(lon * RAD)];
/** The way east and the way north on the ground at d (none at a pole). */
export const eastOf = (d: V3): V3 => unit(cross([0, 1, 0], d));
export const northOf = (d: V3): V3 => cross(d, eastOf(d));

/** Which way the gate's view looks (`toMap`: its back's opposite), and its left. */
export function viewOf(made: Made): { up: V3; ahead: V3; side: V3 } {
  const t = toMap(made.place, made.place.latitude);
  const up: V3 = [t[3]!, t[4]!, t[5]!];
  const ahead: V3 = [-t[6]!, -t[7]!, -t[8]!];
  return { up, ahead, side: cross(up, ahead) };
}
/** A way's bearing on the ground at d, degrees from north towards east. */
export function bearingOf(d: V3, way: V3): number {
  return ((Math.atan2(dot(way, eastOf(d)), dot(way, northOf(d))) / RAD) % 360 + 360) % 360;
}
const COMPASS = ['north', 'north-east', 'east', 'south-east', 'south', 'south-west', 'west', 'north-west'];
export const compass = (bearing: number) => COMPASS[Math.round(bearing / 45) % 8]!;

// ------------------------------------------------------------------------------------------ its biomes

export { BIOMES, biomeAt, type QuickBiome } from '../camera/biomes.ts';
/** Their colours on the map, the 3D planet's tones. */
export const BIOME_COLOURS: Record<QuickBiome, readonly [number, number, number]> = { sea: [14, 44, 70], 'sea ice': [196, 214, 226], ...fieldOf('colour') };

// ------------------------------------------------------------------------------------------ its steps

export type StepId = 'system' | 'body' | 'plates' | 'meet' | 'crust' | 'relief' | 'history' | 'sea' | 'mountains' | 'warmth' | 'rain' | 'climate' | 'water' | 'valleys' | 'shapes' | 'marks' | 'biomes' | 'gate' | 'space';
/** Each step, in the order the planet is made: its title, what it does, in words from the code that does it. */
export const STEPS: readonly { id: StepId; title: string; how: string }[] = [
  {
    id: 'system',
    title: 'Its star system',
    how: 'Its stars come first, from its seed: their kinds, masses, ages and light by their physics (shared stars.ts). Its orbit is where the starlight gives it the warmth its world has, never within the stars’ tearing tides, on an orbit that lasts (system.ts). Drag to turn the map, click a body for its card.',
  },
  {
    id: 'body',
    title: 'Its body',
    how: 'Its size from its seed, held to one that keeps its air (Jeans escape); its iron’s share and its size give its density, and so its mass and gravity. A molten core makes a magnetic field; its air thins with height by its warmth and gravity (its scale height). The picture is a cut through it, its air drawn twenty times as thick as it is.',
  },
  {
    id: 'plates',
    title: 'Its plates',
    how: 'Its crust breaks into plates only with liquid water, a molten core, a mass of 0.3 to 6 Earths and heat enough inside (geology.ts regimeOf); else it is one crust, its land broad swells and basins. As many big plates as its size makes (Earth’s 7), as many small ones: each the land nearest a point, its edges warped, turning its own way (the arrows). Frozen: they never move. Warm tones carry continents, blue ones are ocean floor.',
  },
  {
    id: 'meet',
    title: 'Where they meet',
    how: 'Along each edge two plates push together or part, by how they move across it. Two continents pushed together raise the highest ranges, steep over the plate that dives, a long slope and a plateau behind them over the other; an ocean going under a continent, a cordillera on its coast, steep towards the trench offshore; two oceans, an arc of volcanic islands and a trench before it; parting, an ocean ridge, or a rift valley in a continent. Brighter where it raises or lowers the land more.',
  },
  {
    id: 'crust',
    title: 'Its continents',
    how: `Some plates carry continents, taken in a seeded order until they make the share of continental crust its age has grown (geology.ts continentShare). Rain and rivers wear them down and lay what they take off along their edges, so they spread until its water just fills the basins left between them, its sea at their rim (TERRAIN_RULES 2.14). Their crust never ends in a wall: towards an ocean’s plate it thins out, over some ${2 * EDGES.parts} km where the two part, ${2 * EDGES.slides} where they slide by, ${2 * EDGES.dives} where the ocean’s dives under it. A noise over them, each world’s own, gives bays, peninsulas and islands of old crust out at sea, so their coasts never follow the plates’ edges. The line: where crust is half continental.`,
  },
  {
    id: 'relief',
    title: 'Its relief, volcanoes and craters',
    how: `Its height before any water: continents some ${STANDS.inside} m up, ocean floors sinking as they cool, away from the ridges that made them, from ${floorDepth(0).toLocaleString('en')} m down to some ${(Math.round(floorDepth(OLDEST) / 100) * 100).toLocaleString('en')} where they are oldest (Parsons and Sclater); ranges where plates meet, as high as its gravity lets rock stand (9 km over its gravity, less once worn); old worn ranges across the continents; its big volcanoes over all (volcanoes.ts, TERRAIN_RULES 2.12): its hot spots, some ${SPOTS.perArea} on a world of Earth’s size and heat, each a chain its plate carried off along its motion, an edifice every ${SPOTS.gap} to ${SPOTS.gap + SPOTS.gapMore} km, each older as far as its plate’s speed took it, worn and sunk (atolls, then flat-topped seamounts); on a continent a caldera after another along its track (Yellowstone’s); on a ridge one great island (Iceland); on a still lid one to ${GIANTS.most} giants in a row over their bulge (Tharsis), on a lid that floods over great low shields (Venus), on a world of lava its paterae, one every ${PATERAE.area.toLocaleString('en')} km² (Io). Its big craters, from some ${Math.round(MAP_NARROWEST)} km wide (mapCraters.ts, TERRAIN_RULES 2.9): as many as its ground is old, its system’s bombardment, the air that lets them through and the weather that wears them allow; on a world of plates only on its continents. The rings: its volcanoes, red if active, orange if dormant, grey if extinct, the lines joining a chain from its youngest; its big craters on their rims, pale blue if young (bright, rayed), deep blue if old (worn, filled). Its small volcanoes are in its finer levels: one every some ${ARCS.spacing} km along its arcs (strato-volcanoes, a caldera one in ${Math.round(1 / ARCS.calderas)}), along its rifts, seamounts over its sea floors; its smaller craters on its land alone, in Play in 3D. The line: where its sea will stand.`,
  },
  {
    id: 'history',
    title: 'Its history',
    how: 'Its land remembers the climates it has lived through, not only today’s (history.ts; TERRAIN_RULES 3.9). An icehouse, with ice caps and ice ages, needs liquid water, a mean warmth of −5 to 20 °C and land for ice to sit on near a pole, or ranges over the snow line; colder it is frozen for good; warmer, or without that land, a greenhouse. Its ice ages are none, mild or strong by its draw, a step stronger without a big moon to steady its axis; at the last its ice reached nearer the equator (the dashed lines) and its sea fell, its ice holding the water. With plates its seas also rise and fall over tens of millions of years: high, shallow seas over its continents’ low middles (bright); low, the inner part of its shelves bare (pale). Its tides come from its moons and its sun.',
  },
  {
    id: 'sea',
    title: 'Its sea',
    how: `Its water, as one even layer over it (geology.ts waterLayer: Earth’s some 2.6 km), fills the basins between its continents, its ocean floors as deep as that water makes them; its sea then stands as high or as low as its long phase has it (its history). Every height from here on is over that sea. Each coast is what its plates do there (coasts.ts, TERRAIN_RULES 2.14). What its rain and its rivers wear off its land settles on its continent’s thinned edge and builds a shelf: the wider the longer its ocean has been open, the more rock comes down, the gentler that edge; it ends where its sea stood lowest in its ice ages, or where its storms’ waves still stir its floor, deeper where its ice dug it; in warm clear water with life, reefs build it up to some ${REEFS.top} m under the surface. So a coast left alone goes shallow far out, a low plain behind it, and one a plate dives under, which carries all that off, is deep at once. Rain and rivers also wear its land down towards its sea, the faster the warmer and the wetter it is (TERRAIN_RULES 2.13): its insides come down to some ${STANDS.most} m over it on a world like Earth, to twice that or half of it by place, in plateaus and lowlands of its own. Its hills and ranges stand as high over them as they did, the highest ranges over the sea itself.`,
  },
  {
    id: 'mountains',
    title: 'Its mountains',
    how: 'How mountainous each place is: its ranges where plates push, each a wedge, steep on the side its rock is pushed up from, long and gentle on the other (TERRAIN_RULES 3.8); the shoulders of its rifts, its old worn ranges, its volcanoes. Where it had ice ages, its glaciers wore its land down to some 300 m over their snow line, only its peaks standing higher (the glacial buzzsaw: blue, by how much they took off). The 3D planet raises its crests by it, as high as its rock bears them.',
  },
  {
    id: 'warmth',
    title: 'Its warmth',
    how: `Its climate cell by cell, at four moments of its year, nothing iterated (climate.ts, TERRAIN_RULES 4.7). Its yearly mean by latitude and its axis’s tilt as its gate’s is worked out (environment.ts gateTemperature), its contrast pole to equator larger as it spins faster, smaller the more sea carries heat, ${CONTRAST.perDegree * 100} % smaller a degree over ${CONTRAST.earth} °C on a world with water, larger under it (its poles so warming some 1.7 times as fast as it: TERRAIN_RULES 4.9), a little warmer on an eccentric orbit; cooler with height at its air’s lapse rate (geology.ts lapseRate). Its seasons by its sunlight at each moment: ${SWINGS.sea * 100} hundredths of a degree a W/m² over the sea, ${(SWINGS.coast * 100).toFixed(1)} on a coast its wind comes off, up to ${SWINGS.inland} times that some ${SWINGS.far.toLocaleString('en')} km from its windward sea (continental), in Earth’s year: less in a shorter one, its land answering its sun in some ${ANSWERS.land} days and its sea in some ${ANSWERS.sea}, more in a longer one; less under thick air; over ${HEAT.from} °C each degree more worth less; its subtropical west coasts ${UPWELLING.colder} °C colder over their cold currents (east coasts on a world spinning backwards), its west coasts under its storm belts up to ${MILD_WEST.by} °C milder, its westerlies bringing the ocean’s warmth (Europe’s); its oceans’ gyres warm on their west in the subtropics (up to ${GYRES.warm} °C), and nearer the pole warm on their east and cold on their west (up to ${GYRES.drift} °C: Norway’s sea open, Labrador’s frozen), their currents meandering by up to ${GYRES.meander} °C, so its sea ice never ends along a line of latitude. Its seas’ own year ${SEAS.even * 10} tenths as far from its mean as their latitude’s (water carries its warmth); where they freeze, their ice swings as a coast does and melts in their summers, lasting all year where their year, with a little of that swing, stays under ${SEAS.holds} °C (TERRAIN_RULES 4.9: some 2.5 % of Earth’s sea); colder still under ice. A world locked to its sun goes by how high that stands there: warmest under it, the same all through its night, the drier it is the further apart. The chart: by latitude alone (the line; on a locked world, by its sun’s height, its night on the left), and over its land (the dots).`,
  },
  {
    id: 'rain',
    title: 'Its rain',
    how: `Rain in belts by its spin and its size (climate.ts, TERRAIN_RULES 4.7): wet where the air rises, under its rain belt and under each jet’s storms (one a hemisphere on Earth, more on a fast spinner: the faint dashed lines); dry where it sinks, at the tropics’ edge (Earth’s 30°, further out on a slow or small world: the dashed lines), its belt cut by ${Math.round(DRY_BELT * 100)} % there (Earth’s mean there some a third of its equator’s), and between its jets; little at its poles; one great cell and no jets on a very slow spinner; on a world locked to its sun, one storm under it and hardly a drop in its night. Its rain belt follows the sun, a little over the sea, up to ${FOLLOWS.land} of its tilt over land in Earth’s year, less in a shorter one (in a year of weeks its ground’s warmth hardly follows it), never past ${FOLLOWS.cell} of its tropics’ width, its storm belts ${Math.round((1 - FOLLOWS.beyond) * 100)} % as far. Under it the land gets ${Math.round(MONSOON.more * 100)} % more than the sea, whose air it draws in (monsoons: the other hemisphere’s trades crossing the equator turned from the west, as India’s and West Africa’s). From some ${Math.round(SINKS.from * 30)}° off it (Earth’s: as its tropics are wide) to its tropics’ edge its air comes down again, nearly all of it across the equator from it, in the winter half, and there the land has its dry season: hardly a drop (${Math.round((1 - SINKS.dry) * 100)} %) but by the sea its wind comes from, half of that within ${SINKS.spent} km. Each season’s rain over the land goes by its own warmth too, ${Math.round(RAIN.season * 100)} % more a degree: a continent’s heart has dry winters. Its belts bend by some degrees along their way, as Earth’s do round its highlands and its gulfs, so no desert ends along a line of latitude. Over the year its rain belt lies towards the hemisphere with more land in its tropics, by how much more land one side has, up to ${OFFSET.most}° (Earth’s some 1.5° north). Over each ocean a subtropical high (none on a slow spinner, one great cell): its east and the coasts and islands beside it drier, its west and the coasts beside it wetter, each by where it lies across its ocean along its latitude, by up to ${Math.round(HIGHS.by * 100)} %, the high ${HIGHS.follows}° nearer its pole in summer (a west coast’s dry summers and wet winters: mediterranean). Its mean ${RAIN.mean} m a year at 15 °C, ${RAIN.perDegree * 100} % more a degree, less with little open sea, none without liquid water. Over land it comes on the wind from its windward sea (the trades from the east, the westerlies from the west, all reversed on a world spinning backwards), half of it lost in some ${CARRIED.bare} km over dry land (${Math.round(CARRIED.least * 100)} % of it left at least, ${Math.round(CARRIED.desert * 100)} % where its belts leave it dry all year: its deserts’ hearts), ${CARRIED.forest.toLocaleString('en')} km under forest where its belts make it wet over the year (${Math.round(CARRIED.forests * 100)} %), ${CARRIED.rainforest.toLocaleString('en')} km under a warm rainforest in its wet season, its own rain falling again (${Math.round(CARRIED.rainforests * 100)} %: the Amazon’s and the Congo’s interiors rain as their seas do); the storms that pass draw water from any sea near, whichever way the wind blows, less over what rises between (${Math.round(STORMS.share * 100)} % of the sea’s rain on its coast, half of it lost in ${STORMS.half} km: Boston and Beijing wetter than inland, their winds off the land); less again behind what rises upwind, more up a range (to some 2.5 km in the middle latitudes, 1.25 km in the tropics, drier above) and on the slopes the wind climbs; little on a cold current’s coast; more on warm coasts that take tropical cyclones (seas over ${CYCLONES.sea} °C, ${CYCLONES.from}° or more from the equator); then smoothed a little.`,
  },
  {
    id: 'climate',
    title: 'Its climate',
    how: `Köppen’s classes, read from its seasons and its rain (TERRAIN_RULES 4.8): polar where its warmest season stays under 10 °C (ice under 0); dry where its rain is under 20 mm a degree of its yearly warmth, more where it falls in summer (a desert under half of that); tropical where its coldest season stays over 18 °C (rainforest where even its driest month is wet, monsoon, savanna); temperate, its coldest over −3 °C (dry summers: mediterranean; dry winters; wet all year, hot or mild summers); continental below. What its sun and air could evaporate (Priestley and Taylor) gives its aridity, which its rivers lose their water by. Its biomes are read from the same thresholds.`,
  },
  {
    id: 'water',
    title: 'Its rivers and lakes',
    how: 'Each place’s runoff: its rain less what its warmth gives back to the air (Budyko’s curve), only where its summer thaws it. Where each place’s water goes: flooded in from its seas, each place flowing to the lowest one round it, across a flat by the shortest way; the flows added down that tree (its rivers: the lines, from 1,000 m³/s and some 25 of the map’s cells drained, as wide as their water). Each hollow on its way (none on a world of lava, its water steam): a lake to its rim if its basin keeps it full, a river leaving it; its rivers’ rock built out from its shallows since the hollow is there (a basin beside ranges some 10 million years, one the last ice age’s ice scoured 15,000, a rift sinking as it fills), filled whole a plain they cross; if what evaporates off it wins, shrunk until it loses what comes in, closed and salt, or a salt flat (its salt on its hollow’s floor alone, where its lake stands or stood last); none under today’s ice. The land whose water ends in such a lake drains to no sea (Earth’s some 18 to 20 %). On the first map only; their valleys come next.',
  },
  {
    id: 'valleys',
    title: 'Its valleys',
    how: 'Each river’s bed from its mouth up by the stream-power law (TERRAIN_RULES 3.10): its slope falls as what it drains grows, steeper where its land rises fast (a range: hundreds, quiet land some 30), never over its land, nor further under it than half its relief (its ridges as far over its mean as its valleys under it: 0.3 km in all on quiet land, 3 km in the highest ranges; steeper there, gorges). Its rivers gather as they run down an even slope. In its finer levels its valleys cut along each river, a curve through the map’s cells wandering off straight lines, and along its tributaries, two levels finer (some 30 km apart, then some 8: each cell’s water to the streams of the cell round it, each cutting half as deep): their sides up to their ridges halfway to the next valley, never steeper than their rock holds (31° in a range rising fast), their floors as wide as their floodplains where they are gentle; a glacier’s U where the last ice age’s ice lay on high land. On a world with ice ages its rivers cut down to its low sea of then, glaciers deeper (fjords), drowned since (rias) unless their rock has filled them (deltas). Shaded by its slopes, the light from the north-west: zoom in for the finer levels, where the valleys show.',
  },
  {
    id: 'shapes',
    title: 'Its rivers’ shapes',
    how: `Each river’s pattern by its slope, its water and its banks (TERRAIN_RULES 3.10): braided where its channel would be steeper than ${BRAID} × Q^−0.44 (Leopold and Wolman; its valley’s slope over ${SINUOUS}, as much as it can wind), or just below a glacier, or at ${BARE_BANKS} of that without land plants to hold its banks; straight cut into its range’s rock; on flat wet lowland, several channels round long islands; else meandering. Where one of ${MOUTH_FLOW} m³/s or more meets the sea: a funnel drowned at its last ice age and not yet filled (an estuary), or a delta shaped by what wins, the river (long fingers), the waves (an arc) or the tides (a funnel with long islands; tides on its coasts from ${COAST_TIDES[0]} to ${COAST_TIDES[1]} times the world’s, by place, over ${TIDAL} times Earth’s). A fan where a valley opens from its range on a flat basin. Lake districts where its last ice age’s ice sheets lay on low land, and on frozen ground that thaws each summer: as many lakes of each size as the power law has them (3.11). Drawn in its finer levels; here, each cell.`,
  },
  {
    id: 'marks',
    title: 'Its deep time',
    how: `What its past climates left on its land (marks.ts, TERRAIN_RULES 3.9), each where its world’s conditions meet, nothing placed by hand. Terraces: every fall of its sea (its ice ages’, or its seas’ long phase’s) left a step on the sides of its valleys, ${TERRACES.least} to ${TERRACES.most} m high, the first ${TERRACES.steps} up from each river of ${TERRACES.flow} m³/s and more; none in a glacier’s valley nor a canyon. Raised beaches: where its last ice sheets pressed its coasts down, level benches from its sea up to ${BEACHES.mild} m (mild ice ages) or ${BEACHES.strong} m (strong), the land risen since. Old shorelines: round its dry closed basins’ salt lakes, which stood ${SHORES.least} to ${SHORES.least + SHORES.more} m higher in its cold wet phases (never over their rim), ${SHORES.benches} benches. Loess: the dust off its old ice’s edge and its deserts (${(LOESS.big / 1e6).toFixed(0)} million km² of them at least), laid downwind over some ${LOESS.reach} cells where plants hold it, up to ${LOESS.most} m: its land higher and smoother, cut by steep gullies, its ground a pale yellow-brown. Inselbergs: inside its old quiet continents (${INSELBERGS.inside.toLocaleString('en')} km and more from its plates’ edges), warm and wet at least a season, low flat land with domes of sound rock ${DOMES.low} to ${DOMES.low + DOMES.high} m high. Canyons: where a river of ${CANYONS.flow} m³/s and more, fed from wetter land, crosses a plateau over ${CANYONS.over.toLocaleString('en')} m high under less than ${CANYONS.rain * 1000} mm of rain a year: cut down to its fall, at most ${CANYONS.deep.toLocaleString('en')} m, its walls steep and in steps. A dried sea’s gorges (rare): a sea cut off from its ocean in a dry land once dried; its rivers cut ${DRIED.deep} to ${(DRIED.deep + DRIED.deepMore).toLocaleString('en')} m under its level, drowned now. Megafloods (rare, strong ice ages): where its old ice’s edge crossed a river, a lake it dammed broke out: ${FLOODS.reach} cells down it scoured to bare rock and dry channels. The finer levels draw them, on the graphics card as on the processor; its steps and domes show from cells of a kilometre or two down.`,
  },
  {
    id: 'biomes',
    title: 'Its biomes',
    how: 'Its biomes by the one rule Stargate Galaxy paints its land by near the ground (its covers), without the field that breaks their borders, by its climate: ice and bare rock where its warmest season stays cold, desert under half its dry edge, woods where its growing season is warm and wet enough (taiga in the cold, jungle or savanna where it is tropical), tundra, steppe or savanna under its dry edge, meadows; the sea, frozen where its summer stays cold. Where nothing grows by its water, badlands, and frost-broken stone in the cold; without water, no ice but a Mars’s caps, and its ground by its past: the floors of its old seas in its lowest tenth where it has air, its old high ground over the lowest third of its land, its old lava plains between. Beside it, each one’s share beside the Earth’s (TERRAIN_RULES 5.2), and a way to its nearest place there.',
  },
  {
    id: 'gate',
    title: 'Its gate',
    how: `Where the gate stands, the planet made first and nothing of it changed for the gate (docs/TERRAIN_RULES.md section 0): drawn among the places it can stand (dry land as the 3D world draws it, out of its lakes, its own ground within ${APRON[0]} m under ${FLAT}° (the owner’s request), its land within ${REGION[1]} m round under ${STEEPEST}°), each as likely as its share of the planet, ${KIND} times where people could live unprotected (if the world has any such place), ${BY_WATER} times by a coast, a lake or a river (one of ${RIVER.toLocaleString('en')} m³/s or more); then anywhere in its cell, facing any way. Its biome, its warmth and its rain are its place’s; its sky its latitude’s. Nothing stands in front of it where its kawoosh comes out (${KAWOOSH.long.toFixed(1)} m long, ${(2 * KAWOOSH.wide).toFixed(1)} m wide). Bright: where it can stand; dim: where it cannot.`,
  },
  {
    id: 'space',
    title: 'From space',
    how: `Its ground as the 3D world paints it from space, all of it (surface.ts, by the same rules as globeGlsl.ts globeOver and groundAt: a change to one is a change to the other): its land as high as the 3D world raises it over its map (its rolling uplands, the mean of its hills and ranges), its biomes from its map and its climate by the one rule its land near the ground is painted by (its covers, each in its own tones: woods and meadows, taiga, jungle, savanna, steppe, tundra, desert; badlands and frost-broken stone where nothing grows by its water; without water, its old seas’ floors, its old high ground and its lava plains; a Mars’s frost in its winter), their borders as wide as their ragged edges near the ground average to so far off, bare rock over the trees and snow over the snow line; its plants, its rock and its snow its world’s own (its plants by its star’s light), in their summer; its sea paler over its shallows and frozen where it is cold, its lakes, rivers, salt and gravel. No light, no air, no clouds: the planet’s own colours. Baked once a world, as it is made (surfaceTexture.ts): ${BAKED_SIDE.toLocaleString('en')} texels a face of its cube, from its level ${BAKED_LEVEL} everywhere (each of its tiles, made in workers apart from the page), what lies under a texel mixed by how much its ground rises and falls there, its edges a texel wide; each smaller copy of it from the one before, for further off. Nearer, where its finer levels have more, those, worked out at each pixel. With the slider, at one moment of its year (season.ts): snow where it is under ${SNOW.at} °C then, its sea frozen under ${(SNOW.at - SNOW.sea).toFixed(1)}, its woods, its taiga, its tundra and its savanna in that season’s colours, as Stargate Galaxy’s land and its planet seen from afar have them.`,
  },
];

// ------------------------------------------------------------------------------------------ its maps' colours

export type Rgb = readonly [number, number, number];
/** A ramp: values and their colours, in order. */
type Ramp = readonly (readonly [number, Rgb])[];
const ramped = (ramp: Ramp, v: number, out: Uint8ClampedArray, o: number) => {
  let k = 0;
  while (k < ramp.length - 2 && v > ramp[k + 1]![0]) k++;
  const [[a, ca], [b, cb]] = [ramp[k]!, ramp[k + 1]!];
  const t = clamp((v - a) / (b - a || 1), 0, 1);
  out[o] = ca[0] + (cb[0] - ca[0]) * t;
  out[o + 1] = ca[1] + (cb[1] - ca[1]) * t;
  out[o + 2] = ca[2] + (cb[2] - ca[2]) * t;
};
const put = (c: Rgb, out: Uint8ClampedArray, o: number, k = 1) => {
  out[o] = c[0] * k;
  out[o + 1] = c[1] * k;
  out[o + 2] = c[2] * k;
};

const SEA_RAMP: Ramp = [
  [-7000, [6, 14, 40]],
  [-2500, [16, 44, 92]],
  [-500, [22, 58, 110]],
  [-180, [58, 120, 162]],
  [-0.01, [100, 166, 190]],
  [0, [70, 112, 64]],
  [400, [118, 146, 80]],
  [1200, [168, 152, 100]],
  [2600, [140, 110, 90]],
  [4200, [196, 188, 182]],
  [6000, [250, 250, 250]],
];
const WARMTH_RAMP: Ramp = [
  [-50, [40, 24, 110]],
  [-20, [56, 96, 196]],
  [0, [218, 228, 238]],
  [15, [238, 200, 96]],
  [28, [216, 92, 44]],
  [45, [110, 12, 20]],
];
/** Rain by its logarithm (m a year: 0.01 to 5). */
const RAIN_RAMP: Ramp = [
  [-2, [110, 70, 36]],
  [-1, [196, 160, 100]],
  [-0.5, [214, 204, 132]],
  [0, [106, 170, 84]],
  [0.35, [36, 124, 136]],
  [0.7, [28, 52, 150]],
];
const CRUST_RAMP: Ramp = [
  [0, [26, 40, 66]],
  [0.5, [92, 96, 92]],
  [1, [196, 164, 112]],
];
/** Köppen's classes on the map, after the usual maps' colours (Peel et al.); the sea. */
export const KOPPEN_COLOURS: Record<Koppen | 'sea', Rgb> = {
  Af: [0, 0, 255],
  Am: [0, 120, 255],
  Aw: [70, 170, 250],
  BWh: [255, 0, 0],
  BWk: [255, 150, 150],
  BSh: [245, 165, 0],
  BSk: [255, 220, 100],
  Cs: [255, 255, 0],
  Cw: [150, 255, 150],
  Cfa: [200, 255, 80],
  Cfb: [100, 255, 80],
  Db: [0, 200, 200],
  Dc: [0, 110, 140],
  ET: [178, 178, 178],
  EF: [102, 102, 102],
  sea: [16, 40, 72],
};
/** Köppen's classes in words. */
export const KOPPEN_WORDS: Record<Koppen, string> = {
  Af: 'tropical rainforest',
  Am: 'tropical monsoon',
  Aw: 'tropical savanna',
  BWh: 'hot desert',
  BWk: 'cold desert',
  BSh: 'hot steppe',
  BSk: 'cold steppe',
  Cs: 'mediterranean (dry summers)',
  Cw: 'temperate, dry winters',
  Cfa: 'temperate, wet all year, hot summers',
  Cfb: 'temperate, wet all year, mild summers',
  Db: 'continental, warm summers',
  Dc: 'continental, short summers (subarctic)',
  ET: 'tundra',
  EF: 'ice cap',
};
/** Worn down by its glaciers. */
const WORN: Rgb = [150, 200, 240];
/** Its rivers' and lakes' map: the sea, lakes fresh and salt, salt flats, the plains its rivers filled, the land that drains to no sea. */
export const WATER_COLOURS = { sea: [16, 40, 72] as Rgb, lake: [56, 132, 214] as Rgb, salt: [120, 206, 214] as Rgb, flat: [238, 236, 226] as Rgb, plain: [120, 170, 90] as Rgb, closed: [214, 150, 70] as Rgb, river: [110, 180, 255] as Rgb };
/** Its rivers' shapes on the map: each pattern's, each mouth's and a fan's, each lake district's. */
/** Its marks of deep time's colours, in `MARKS`' order. */
export const MARK_COLOURS: readonly Rgb[] = [[0, 0, 0], [150, 190, 150], [120, 220, 255], [255, 240, 170], [214, 186, 110], [200, 90, 60], [255, 120, 30], [170, 60, 255], [255, 60, 110]];
export const SHAPE_COLOURS = {
  straight: [40, 72, 170] as Rgb,
  meandering: [80, 160, 240] as Rgb,
  braided: [222, 210, 182] as Rgb,
  anastomosing: [60, 196, 170] as Rgb,
  river: [255, 120, 80] as Rgb,
  wave: [255, 206, 90] as Rgb,
  tide: [196, 120, 255] as Rgb,
  estuary: [120, 210, 255] as Rgb,
  fan: [230, 150, 60] as Rgb,
  glacial: [150, 205, 240] as Rgb,
  thaw: [176, 230, 214] as Rgb,
};
const DIM_RAMP: Ramp = [
  [0, [70, 74, 70]],
  [1500, [104, 104, 96]],
  [4000, [150, 148, 140]],
];
const DRY_RAMP: Ramp = [
  [0, [96, 120, 84]],
  [800, [140, 140, 110]],
  [2500, [170, 158, 136]],
  [5000, [230, 228, 222]],
];
const MOUNTAIN_RAMP: Ramp = [
  [-1, [16, 30, 48]],
  [-0.01, [22, 40, 60]],
  [0, [58, 66, 58]],
  [0.25, [140, 122, 82]],
  [0.6, [196, 140, 80]],
  [1, [250, 240, 228]],
];
/** Its history's map: its sea, what its high seas flooded, what its low seas bared, its land by height. */
const HISTORY_COLOURS = { sea: [16, 46, 80] as Rgb, flooded: [60, 170, 190] as Rgb, bared: [214, 200, 160] as Rgb };
const HISTORY_LAND: Ramp = [
  [0, [70, 84, 66]],
  [1500, [120, 116, 100]],
  [4000, [200, 196, 188]],
];
/** What two plates make where they meet (MEETINGS), their colours. */
export const MEETING_COLOURS: readonly Rgb[] = [[0, 0, 0], [236, 128, 40], [222, 66, 58], [242, 204, 64], [150, 84, 200], [72, 176, 236], [70, 206, 126]];

/** A plate's colour: warm tones carry continents, blue ones ocean floor; each its own. */
export function plateColour(made: Made, k: number): Rgb {
  const p = made.steps.plates[k];
  if (!p) return [96, 96, 96];
  const h = ((Math.imul(k + 1, 2654435761) >>> 0) % 1000) / 1000;
  const [hue, s, l] = p.continent ? [18 + 44 * h, 0.42, 0.5 + 0.14 * ((k * 7) % 3) / 2] : [192 + 46 * h, 0.4, 0.3 + 0.12 * ((k * 5) % 3) / 2];
  const f = (m: number) => {
    const q = (m + hue / 30) % 12;
    return l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(q - 3, 9 - q, 1));
  };
  return [f(0) * 255, f(8) * 255, f(4) * 255];
}

/** How one step's map is coloured: a pixel's colour the way d; where to draw a line (its sign changing), if anywhere. */
/** A step's map: each way's colour, its line where a value changes sign, and how big a pixel is, told before it is painted (in radii). */
export type Paint = { colour: (d: V3, out: Uint8ClampedArray, o: number, stretch?: number) => void; line?: (d: V3) => number; look?: (radiiPerPixel: number) => void };

/** `lod`: the map's finer levels where they are there (camera/lod.ts), for the steps from the sea on. `now`: at that moment of its year (season.ts), for
 * the steps that change with it (`SEASONAL`); none, over its whole year. */
export function paintOf(made: Made, step: StepId, lod: Lod | null = null, baked: Baked | null = null, now: SeasonNow | null = null): Paint {
  const { map, steps } = made;
  const size = map.size;
  const m = new Float32Array(CHANNELS);
  const read = lod ? (d: V3) => lod.at(d, m) : (d: V3) => mapAt(map.cells, size, d, m);
  const kk = new Float32Array(CHANNELS);
  const coast = (d: V3) => read(d)[0]!;
  switch (step) {
    case 'plates': {
      const colours = steps.plates.map((_, k) => plateColour(made, k));
      return {
        colour: (d, out, o) => {
          const c = cellOf(size, d);
          // (Their edges darker.)
          put(colours[steps.plate[c]!] ?? [96, 96, 96], out, o, steps.plates.length > 0 && steps.edge[c]! < 40 ? 0.55 : 1);
        },
      };
    }
    case 'meet':
      return {
        colour: (d, out, o) => {
          const c = cellOf(size, d);
          const base: Rgb = steps.crust[c]! > 0.5 ? [78, 74, 68] : [32, 38, 52];
          const kind = steps.meet[c]!;
          const k = kind === 0 ? 0 : Math.min(1, Math.abs(steps.shift[c]!) / 1400);
          const to = MEETING_COLOURS[kind]!;
          put([base[0] + (to[0] - base[0]) * k, base[1] + (to[1] - base[1]) * k, base[2] + (to[2] - base[2]) * k], out, o);
        },
      };
    case 'crust':
      return { colour: (d, out, o) => ramped(CRUST_RAMP, valueAt(steps.crust, size, d), out, o), line: (d) => valueAt(steps.crust, size, d) - 0.5 };
    case 'relief': {
      let [lo, hi] = [Infinity, -Infinity];
      for (const v of steps.asMade) [lo, hi] = [Math.min(lo, v), Math.max(hi, v)];
      const ramp: Ramp = [
        [lo, [14, 14, 18]],
        [lo + (hi - lo) * 0.45, [92, 82, 72]],
        [lo + (hi - lo) * 0.75, [176, 164, 144]],
        [hi, [252, 250, 246]],
      ];
      const sea = seaOnTheWhole(steps);
      return { colour: (d, out, o) => ramped(ramp, valueAt(steps.asMade, size, d), out, o), line: (d) => valueAt(steps.asMade, size, d) - sea };
    }
    case 'history': {
      // Its seas: as they stand on the whole, and as their long phase has them now.
      const sea = seaOnTheWhole(steps);
      const now = (d: V3) => valueAt(steps.raw, size, d) - steps.level;
      return {
        colour: (d, out, o) => {
          const [was, is] = [valueAt(steps.asMade, size, d) - sea > 0, now(d)];
          if (is <= 0) return put(was ? HISTORY_COLOURS.flooded : HISTORY_COLOURS.sea, out, o);
          if (!was) return put(HISTORY_COLOURS.bared, out, o);
          ramped(HISTORY_LAND, is, out, o);
        },
        line: now,
      };
    }
    case 'sea':
      return { colour: (d, out, o) => ramped(SEA_RAMP, read(d)[0]!, out, o), line: coast };
    case 'mountains':
      return {
        colour: (d, out, o) => {
          read(d);
          ramped(MOUNTAIN_RAMP, m[0]! > 0 ? m[3]! : -1, out, o);
          // (What its glaciers wore off, in ice blue.)
          const cut = m[0]! > 0 ? Math.min(1, valueAt(steps.cut, size, d) / 1500) : 0;
          if (cut > 0) for (let k = 0; k < 3; k++) out[o + k] = out[o + k]! + (WORN[k]! - out[o + k]!) * cut * 0.8;
        },
        line: coast,
      };
    case 'warmth':
      return { colour: (d, out, o) => ramped(WARMTH_RAMP, read(d)[1]! + (now?.warmer(d) ?? 0), out, o), line: coast };
    case 'rain':
      return { colour: (d, out, o) => ramped(RAIN_RAMP, Math.log10(Math.max(0.01, read(d)[2]! * (now?.wetter(d) ?? 1))), out, o), line: coast };
    case 'climate': {
      const classes = steps.climate.koppen;
      return {
        colour: (d, out, o) => {
          const k = classes[cellOf(size, d)]!;
          put(k === SEA ? KOPPEN_COLOURS.sea : KOPPEN_COLOURS[KOPPEN[k]!], out, o);
        },
        line: coast,
      };
    }
    case 'valleys': {
      // Its heights, shaded by their slopes (the light from the north-west), from its finest level there.
      const [e, nn] = [new Float32Array(CHANNELS), new Float32Array(CHANNELS)];
      const at = (d: V3, out: Float32Array<ArrayBuffer>) => (lod ? lod.at(d, out) : mapAt(map.cells, size, d, out))[0]!;
      return {
        colour: (d, out, o) => {
          const h = read(d)[0]!;
          const step = (cellKm(lod ? lod.finest(d) : 0, map.radiusKm) * 0.7) / map.radiusKm;
          const [east, north] = [eastOf(d), northOf(d)];
          const [he, hn] = [at(unit([d[0] + east[0] * step, d[1] + east[1] * step, d[2] + east[2] * step]), e), at(unit([d[0] + north[0] * step, d[1] + north[1] * step, d[2] + north[2] * step]), nn)];
          const metres = step * map.radiusKm * 1000;
          const [gx, gy] = [(Math.max(0, he) - Math.max(0, h)) / metres, (Math.max(0, hn) - Math.max(0, h)) / metres];
          // (Lit from the north-west, 45° up.)
          const lit = clamp((1 + 0.7071 * gx - 0.7071 * gy) / Math.sqrt(1 + gx * gx + gy * gy) / Math.SQRT2 + 0.15, 0.25, 1.25);
          ramped(h > 0 ? DRY_RAMP : SEA_RAMP, h, out, o);
          if (h > 0) for (let k = 0; k < 3; k++) out[o + k] = out[o + k]! * lit;
        },
        line: coast,
      };
    }
    case 'water': {
      const w = steps.water;
      return {
        colour: (d, out, o) => {
          const c = cellOf(size, d);
          if (w.ocean[c]) return put(WATER_COLOURS.sea, out, o);
          const [deep, salt] = [map.water[c * WATER]!, map.water[c * WATER + 1]!];
          if (deep > 0) return put(salt ? WATER_COLOURS.salt : WATER_COLOURS.lake, out, o);
          if (salt) return put(WATER_COLOURS.flat, out, o);
          ramped(DIM_RAMP, read(d)[0]!, out, o);
          const l = w.lake[c]! >= 0 ? w.lakes[w.lake[c]!]! : null;
          const tint = w.closed[c] ? WATER_COLOURS.closed : l?.plain || (l && !l.frozen && !l.closed && map.water[c * WATER]! === 0) ? WATER_COLOURS.plain : null;
          if (tint) for (let k = 0; k < 3; k++) out[o + k] = out[o + k]! + (tint[k]! - out[o + k]!) * 0.55;
        },
      };
    }
    case 'gate': {
      const able = made.place.cells;
      return {
        colour: (d, out, o) => {
          read(d);
          put(BIOME_COLOURS[biomeAt(m[0]!, m[1]!, m[2]!, mapAt(map.climate, size, d, kk), m[3]!, map.kit)], out, o);
          const k = able[cellOf(size, d)]! & 1 ? 1 : 0.3;
          for (let i = 0; i < 3; i++) out[o + i] = out[o + i]! * k;
        },
      };
    }
    case 'space': {
      const s = surfaceOf(made, lod, baked, now);
      return { colour: s.colour, look: s.look };
    }
    case 'marks': {
      const mk = steps.marks;
      return {
        colour: (d, out, o) => {
          const c = cellOf(size, d);
          if (steps.water.ocean[c]) return put(WATER_COLOURS.sea, out, o);
          if (map.water[c * WATER]! > 0) return put(WATER_COLOURS.lake, out, o);
          ramped(DIM_RAMP, read(d)[0]!, out, o);
          const k = mk.kind[c]!;
          if (!k) return;
          // (Its terraces, in nearly every valley, lighter than the rest: the rarer ones stand out.)
          const tint = MARK_COLOURS[k]!;
          for (let i = 0; i < 3; i++) out[o + i] = out[o + i]! + (tint[i]! - out[o + i]!) * (k === 1 ? 0.35 : 0.8);
        },
        line: coast,
      };
    }
    case 'shapes': {
      const sh = steps.shapes;
      return {
        colour: (d, out, o) => {
          const c = cellOf(size, d);
          if (steps.water.ocean[c]) return put(WATER_COLOURS.sea, out, o);
          if (sh.mouthOf[c]! >= 0) return put(SHAPE_COLOURS[sh.mouths[sh.mouthOf[c]!]!.kind], out, o);
          if (sh.fanOf[c]! >= 0) return put(SHAPE_COLOURS.fan, out, o);
          if (map.water[c * WATER]! > 0) return put(WATER_COLOURS.lake, out, o);
          ramped(DIM_RAMP, read(d)[0]!, out, o);
          const k = sh.district[c]!;
          if (k) {
            const tint = SHAPE_COLOURS[DISTRICTS[k] as 'glacial' | 'thaw'];
            for (let i = 0; i < 3; i++) out[o + i] = out[o + i]! + (tint[i]! - out[o + i]!) * 0.5;
          }
        },
        line: coast,
      };
    }
    default:
      return {
        colour: (d, out, o) => {
          read(d);
          put(BIOME_COLOURS[biomeAt(m[0]!, m[1]!, m[2]!, mapAt(map.climate, size, d, kk), m[3]!, map.kit)], out, o);
        },
      };
  }
}

/** A key under a step's map: colours and what they are, or a ramp from one end to the other. */
export type Legend = { swatches?: { colour: Rgb; label: string }[]; ramp?: { stops: Ramp; from: string; to: string; log?: boolean } };

export function legendOf(made: Made, step: StepId): Legend | null {
  switch (step) {
    case 'plates':
      return made.steps.plates.length ? { swatches: [{ colour: plateColour(made, made.steps.plates.findIndex((p) => p.continent)), label: 'carries a continent' }, { colour: plateColour(made, made.steps.plates.findIndex((p) => !p.continent)), label: 'ocean floor' }] } : null;
    case 'meet':
      return { swatches: MEETINGS.slice(1).map((label, i) => ({ colour: MEETING_COLOURS[i + 1]!, label })) };
    case 'crust':
      return { ramp: { stops: CRUST_RAMP, from: 'ocean floor', to: 'continent' } };
    case 'history': {
      const long = made.map.history.longSea;
      return {
        swatches: [
          { colour: HISTORY_COLOURS.sea, label: 'its sea' },
          ...(long > 0 ? [{ colour: HISTORY_COLOURS.flooded, label: 'flooded by its high seas' }] : long < 0 ? [{ colour: HISTORY_COLOURS.bared, label: 'bared by its low seas' }] : []),
          { colour: HISTORY_LAND[0]![1], label: 'its land' },
        ],
      };
    }
    case 'relief': {
      let [lo, hi] = [Infinity, -Infinity];
      for (const v of made.steps.asMade) [lo, hi] = [Math.min(lo, v), Math.max(hi, v)];
      return { ramp: { stops: [[0, [14, 14, 18]], [0.45, [92, 82, 72]], [0.75, [176, 164, 144]], [1, [252, 250, 246]]], from: metres(lo), to: metres(hi) } };
    }
    case 'sea':
      return { ramp: { stops: SEA_RAMP, from: '7 km deep', to: '6 km up' } };
    case 'mountains':
      return { ramp: { stops: MOUNTAIN_RAMP.slice(2), from: 'flat', to: 'its highest ranges' }, swatches: made.steps.cut.some((v) => v > 0) ? [{ colour: WORN, label: 'worn down by its glaciers' }] : [] };
    case 'warmth':
      return { ramp: { stops: WARMTH_RAMP, from: '−50 °C', to: '45 °C' } };
    case 'rain':
      return { ramp: { stops: RAIN_RAMP, from: '1 cm a year', to: '5 m', log: true } };
    case 'climate': {
      const shares = koppenShares(made);
      return { swatches: KOPPEN.filter((k) => shares[k] > 0).map((k) => ({ colour: KOPPEN_COLOURS[k], label: `${k} ${KOPPEN_WORDS[k]} ${percent(shares[k])}` })) };
    }
    case 'water': {
      const w = made.steps.water;
      const has = (f: (l: (typeof w.lakes)[number]) => boolean) => w.lakes.some(f);
      return {
        swatches: [
          { colour: WATER_COLOURS.river, label: 'its rivers' },
          ...(has((l) => !l.closed && !l.plain && !l.frozen) ? [{ colour: WATER_COLOURS.lake, label: 'a lake' }] : []),
          ...(has((l) => l.closed && !l.flat) ? [{ colour: WATER_COLOURS.salt, label: 'a salt lake' }] : []),
          ...(has((l) => l.flat) ? [{ colour: WATER_COLOURS.flat, label: 'a salt flat' }] : []),
          ...(has((l) => l.plain || (l.silted > 0 && !l.closed)) ? [{ colour: WATER_COLOURS.plain, label: 'filled by its rivers' }] : []),
          ...(w.closed.some((v) => v) ? [{ colour: WATER_COLOURS.closed, label: 'drains to no sea' }] : []),
        ],
      };
    }
    case 'shapes':
      return {
        swatches: (['meandering', 'braided', 'anastomosing', 'straight', 'river', 'wave', 'tide', 'estuary', 'fan', 'glacial', 'thaw'] as const).map((k) => ({
          colour: SHAPE_COLOURS[k],
          label: k === 'river' || k === 'wave' || k === 'tide' ? `${k} delta` : k === 'glacial' || k === 'thaw' ? `${k} lakes` : k,
        })),
      };
    case 'marks':
      return { swatches: MARKS.map((label, k) => ({ colour: MARK_COLOURS[k]!, label, k })).filter((s) => s.k && made.steps.marks.cells[s.k]! > 0).map(({ colour, label }) => ({ colour, label })) };
    case 'space':
      return { swatches: surfaceOf(made, null).swatches.map((s) => ({ colour: [s.colour[0] * 255, s.colour[1] * 255, s.colour[2] * 255] as Rgb, label: s.label })) };
    case 'biomes':
    case 'gate': {
      const shares = biomeShares(made);
      return { swatches: BIOMES.filter((b) => shares[b] > 0).map((b) => ({ colour: BIOME_COLOURS[b], label: `${b} ${percent(shares[b])}` })) };
    }
    default:
      return null;
  }
}

/** How much of its land, its ice left out, has a month under 10 mm of rain (one of its climate's four moments), 0 to 1. */
export function dryMonths(made: Made): number {
  const { koppen, rains } = made.steps.climate;
  let [dry, land] = [0, 0];
  for (let c = 0; c < made.ways.length; c++) {
    if (koppen[c] === SEA || KOPPEN[koppen[c]!] === 'EF') continue;
    land += made.areas[c]!;
    if ((1000 * Math.min(...rains.subarray(c * MOMENTS, (c + 1) * MOMENTS))) / 12 < 10) dry += made.areas[c]!;
  }
  return dry / Math.max(1e-9, land);
}

/** How much of its land each of Köppen's classes covers, 0 to 1. */
export function koppenShares(made: Made): Record<Koppen, number> {
  const shares = Object.fromEntries(KOPPEN.map((k) => [k, 0])) as Record<Koppen, number>;
  const classes = made.steps.climate.koppen;
  let land = 0;
  for (let c = 0; c < made.ways.length; c++) {
    if (classes[c] === SEA) continue;
    shares[KOPPEN[classes[c]!]!] += made.areas[c]!;
    land += made.areas[c]!;
  }
  for (const k of KOPPEN) shares[k] /= Math.max(1e-9, land);
  return shares;
}

/** How much of its land (of its sea, for the sea and its ice) each biome covers, 0 to 1. */
export function biomeShares(made: Made): Record<QuickBiome, number> {
  const shares = Object.fromEntries(BIOMES.map((b) => [b, 0])) as Record<QuickBiome, number>;
  let [land, sea] = [0, 0];
  const { cells } = made.map;
  for (let c = 0; c < made.ways.length; c++) {
    const b = biomeAt(cells[c * CHANNELS]!, cells[c * CHANNELS + 1]!, cells[c * CHANNELS + 2]!, made.map.climate.subarray(c * CHANNELS, (c + 1) * CHANNELS), cells[c * CHANNELS + 3]!, made.map.kit);
    shares[b] += made.areas[c]!;
    if (b === 'sea' || b === 'sea ice') sea += made.areas[c]!;
    else land += made.areas[c]!;
  }
  for (const b of BIOMES) shares[b] /= b === 'sea' || b === 'sea ice' ? sea || 1 : land || 1;
  return shares;
}

// ------------------------------------------------------------------------------------------ what is under the pointer

/** What its sea's floor is at a cell of it: a shelf its land's mud built, that shelf's front, its ocean's floor and how old. */
function floorWords(steps: GlobeSteps, c: number): string {
  // (How deep it lay as its plates made it, under the sea its land was worn to, its long phase's rise aside.)
  const deep = seaOnTheWhole(steps) + steps.standing.up - steps.asMade[c]!;
  const [fill, brink] = [steps.shelves[c * 4]!, steps.shelves[c * 4 + 1]!];
  if (deep <= fill) return `${brink < 60 ? 'a reef’s shelf' : 'a shelf, built of what its land sent down'}; it ends some ${metres(brink)} deep`;
  if (steps.crust[c]! > 0.3) return 'a continent’s drowned edge, past its shelf';
  return `ocean crust, some ${Math.round(steps.ages[c]!)} million years old`;
}

/** What the map holds the way d, in words (its finer levels' where they are there); `now`: at that moment of its year too. */
export function readout(made: Made, d: V3, lod: Lod | null = null, now: SeasonNow | null = null): { label: string; value: string }[] {
  const { map, steps } = made;
  const m = lod ? lod.at(d) : mapAt(map.cells, map.size, d);
  const k = mapAt(map.climate, map.size, d);
  const finest = lod ? lod.finest(d) : 0;
  const c = cellOf(map.size, d);
  const [lat, lon] = [latOf(d), lonOf(d)];
  const rows = [
    { label: 'Where', value: `${Math.abs(lat).toFixed(1)}° ${lat >= 0 ? 'N' : 'S'}, ${Math.abs(lon).toFixed(1)}° ${lon >= 0 ? 'E' : 'W'}` },
    { label: 'Height', value: m[0]! > 0 ? `${metres(m[0]!)} over the sea` : `${metres(-m[0]!)} under the sea` },
    { label: 'Before the sea', value: metres(valueAt(steps.asMade, map.size, d)) },
  ];
  if (steps.plates.length) {
    const p = steps.plates[steps.plate[c]!]!;
    const push = steps.push[c]!;
    rows.push(
      { label: 'Plate', value: `${steps.plate[c]! + 1}, ${p.major ? 'a big one' : 'a small one'}, ${p.continent ? 'carrying a continent' : 'ocean floor'}` },
      { label: 'Its edge', value: `${Math.round(steps.edge[c]!).toLocaleString('en')} km off, with plate ${steps.next[c]! + 1}: ${push > 0.05 ? 'pushing together' : push < -0.05 ? 'parting' : 'sliding by'}` },
      ...(steps.meet[c]! && Math.abs(steps.shift[c]!) > 50 ? [{ label: 'There', value: `${MEETINGS[steps.meet[c]!]}, ${steps.shift[c]! > 0 ? 'raised' : 'lowered'} ${metres(Math.abs(steps.shift[c]!))}` }] : []),
      { label: 'Crust', value: `${percent(steps.crust[c]!)} continental` },
    );
  }
  if (steps.plates.length && m[0]! <= 0) rows.push({ label: 'Its sea’s floor', value: floorWords(steps, c) });
  if (steps.worn[c]! >= 1) rows.push({ label: 'Its rain and rivers', value: `wore ${metres(steps.worn[c]!)} off` });
  if (steps.cut[c]! > 0) rows.push({ label: 'Its glaciers', value: `wore ${metres(steps.cut[c]!)} off` });
  const water = waterHere(made, c);
  if (water) rows.push({ label: 'Its water', value: water });
  const mark = steps.marks.kind[c]!;
  if (mark) rows.push({ label: 'Its deep time', value: `${MARKS[mark]}${steps.marks.loess[c]! > 0 && mark !== 4 ? `, loess ${metres(steps.marks.loess[c]!)}` : mark === 4 ? `, ${metres(steps.marks.loess[c]!)} thick` : ''}` });
  const bed = steps.valleys.bed[c]!;
  if (!Number.isNaN(bed) && m[0]! > 0) rows.push({ label: 'Its river’s bed', value: `${metres(bed)}${bed < 0 ? ' (under the sea: drowned)' : ''}, ${metres(Math.max(0, map.cells[c * CHANNELS]! - bed))} under its land round it${steps.valleys.glacial[c] ? ', a glacier’s valley' : ''}` });
  rows.push(
    { label: 'Mountains', value: percent(m[3]!) },
    { label: 'Warmth', value: `${m[1]!.toFixed(1)} °C over the year` },
    { label: 'Rain', value: rainWords(m[2]!) },
    { label: 'Its seasons', value: `${(m[1]! + k[0]!).toFixed(1)} °C at its warmest, ${(m[1]! - k[0]!).toFixed(1)} °C at its coldest` },
    ...(now
      ? (() => {
          const [sea, then] = [steps.water.ocean[c] === 1, m[1]! + now.warmer(d)];
          const white = then < SNOW.at - (sea ? SNOW.sea : 0) ? (sea ? ', frozen over' : ', under snow') : '';
          return [{ label: 'At that moment', value: `${then.toFixed(1)} °C, rain at ${rainWords(m[2]! * now.wetter(d))}${white}` }];
        })()
      : []),
    { label: 'Its rain’s season', value: `${percent(steps.climate.summerShare[c]!)} of it in its summer half` },
    ...(steps.climate.koppen[c] !== SEA
      ? [
          { label: 'Its climate', value: `${KOPPEN_WORDS[KOPPEN[steps.climate.koppen[c]!]!]} (${KOPPEN[steps.climate.koppen[c]!]!})` },
          { label: 'Its sun and air could evaporate', value: `${rainWords(steps.climate.pet[c]!)}: its aridity ${steps.climate.aridity[c]!.toFixed(2)}` },
        ]
      : []),
    { label: 'Biome', value: biomeAt(m[0]!, m[1]!, m[2]!, k, m[3]!, map.kit) },
    { label: 'Detail', value: `${finest ? `level ${finest}` : 'the first map'}, cells of some ${cellWords(cellKm(finest, map.radiusKm))}` },
  );
  return rows;
}

// ------------------------------------------------------------------------------------------ the numbers that made it

/** A line of its figures; `href`: where its value leads (another tool). */
export type Row = { label: string; value: string; href?: string };
const metres = (v: number) => `${Math.round(v).toLocaleString('en')} m`;
const percent = (v: number) => `${Math.round(v * 100)} %`;
const cellWords = (km: number) => (km >= 10 ? `${Math.round(km)} km` : km >= 1 ? `${km.toFixed(1)} km` : `${Math.round(km * 100) * 10} m`);
const rainWords = (v: number) => (v < 0.1 ? `${Math.round(v * 1000)} mm a year` : `${v.toFixed(2)} m a year`);

/** Shares of its surface: over the sea, under 200 m of it and less, mountainous (of its land). */
function shares(made: Made): { land: number; shallow: number; mountains: number; highest: number; deepest: number } {
  const { cells } = made.map;
  let [land, shallow, mountains, all, highest, deepest] = [0, 0, 0, 0, -Infinity, Infinity];
  for (let c = 0; c < made.ways.length; c++) {
    const [h, a] = [cells[c * CHANNELS]!, made.areas[c]!];
    all += a;
    if (h > 0) land += a;
    else if (h > -200) shallow += a;
    if (h > 0 && cells[c * CHANNELS + 3]! > 0.3) mountains += a;
    [highest, deepest] = [Math.max(highest, h), Math.min(deepest, h)];
  }
  return { land: land / all, shallow: shallow / all, mountains: mountains / (land || 1), highest, deepest };
}

/** Where its sea stands on the whole, in its plates' heights, m: what its land was worn down to, before its long phase raised it over its low land or took it off its shelves (globeMap.ts `standsAt`). */
export const seaOnTheWhole = (steps: GlobeSteps) => steps.level - steps.standing.up + steps.standing.down;

/** What its plates do at a coast, in words. */
export const COAST_WORDS = { alone: 'Its coasts left alone', dives: 'Where a plate dives under them', parts: 'Where two plates part beside them', slides: 'Where one slides by' } as const;
/** So near its plate's edge (km on Earth), a coast is made by what happens there. */
const COAST_NEAR = 250;
/** Its coasts by what its plates do there (coasts.ts, TERRAIN_RULES 2.14): each kind's share of them, 0 to 1; how deep its sea is a cell out from them, m (half of them less). */
export function coastsOf(made: Made): { kind: keyof typeof COAST_WORDS; share: number; deep: number }[] {
  const { steps, map } = made;
  if (!steps.plates.length) return [];
  const near = neighboursOf(map.size);
  const { ocean } = steps.water;
  const deeps: Record<keyof typeof COAST_WORDS, number[]> = { alone: [], dives: [], parts: [], slides: [] };
  let all = 0;
  for (let c = 0; c < made.ways.length; c++) {
    if (ocean[c]) continue;
    let [sum, count] = [0, 0];
    for (let e = 0; e < 8; e++) {
      const b = near[c * 8 + e]!;
      if (b >= 0 && ocean[b]) [sum, count] = [sum - map.cells[b * CHANNELS]!, count + 1];
    }
    if (!count) continue;
    const push = steps.push[c]!;
    deeps[steps.edge[c]! > (COAST_NEAR * map.radiusKm) / 6371 ? 'alone' : push > 0.05 ? 'dives' : push < -0.05 ? 'parts' : 'slides'].push(sum / count);
    all++;
  }
  return (Object.keys(deeps) as (keyof typeof COAST_WORDS)[])
    .filter((kind) => deeps[kind].length > 0.005 * all)
    .map((kind) => ({ kind, share: deeps[kind].length / all, deep: deeps[kind].sort((a, b) => a - b)[deeps[kind].length >> 1]! }));
}

/** How high its land stands over its sea on the whole, m: now, and as its plates made it, before anything wore it. */
export function landStands(made: Made): { now: number; before: number } {
  const { steps } = made;
  const sea = seaOnTheWhole(steps);
  let [now, before, all] = [0, 0, 0];
  for (let c = 0; c < made.ways.length; c++) {
    const h = made.map.cells[c * CHANNELS]!;
    if (h <= 0) continue;
    const a = made.areas[c]!;
    [now, before, all] = [now + a * h, before + a * Math.max(0, steps.asMade[c]! - sea), all + a];
  }
  return { now: now / Math.max(1e-9, all), before: before / Math.max(1e-9, all) };
}

/** What its climate counts its latitudes by, degrees: its own; on a world locked to its sun, how high that stands (climate.ts `LOCKED`). */
export const climateLat = (made: Made, d: V3) => {
  const s = made.map.sunward;
  return s ? Math.asin(clamp(d[0] * s[0] + d[1] * s[1] + d[2] * s[2], -1, 1)) / RAD : latOf(d);
};
/** Its land's mean of its warmth or its rain by latitude (`climateLat`): bands of so many degrees, from the south pole; NaN where it has no land. `now`:
 * at that moment of its year. */
export function overLand(made: Made, of: 'warmth' | 'rain', now: SeasonNow | null = null, band = 5): number[] {
  const [sums, weights] = [new Float64Array(180 / band), new Float64Array(180 / band)];
  const { cells } = made.map;
  for (let c = 0; c < made.ways.length; c++) {
    if (cells[c * CHANNELS]! <= 0) continue;
    const k = Math.min(sums.length - 1, Math.floor((climateLat(made, made.ways[c]!) + 90) / band));
    const here = of === 'warmth' ? cells[c * CHANNELS + 1]! + (now?.warmer(made.ways[c]!) ?? 0) : cells[c * CHANNELS + 2]! * (now?.wetter(made.ways[c]!) ?? 1);
    sums[k] = sums[k]! + here * made.areas[c]!;
    weights[k] = weights[k]! + made.areas[c]!;
  }
  return Array.from(sums, (s, k) => (weights[k]! > 0 ? s / weights[k]! : NaN));
}

/** Each of its volcanoes' kinds in words (volcanoes.ts). */
export const KIND_WORDS: Record<Kind, [one: string, many: string]> = {
  shield: ['shield', 'shields'],
  giant: ['giant', 'giants'],
  swell: ['bulge', 'bulges'],
  strato: ['strato-volcano', 'strato-volcanoes'],
  caldera: ['caldera', 'calderas'],
  patera: ['patera', 'paterae'],
  seamount: ['seamount', 'seamounts'],
  impact: ['crater', 'craters'],
  basin: ['complex crater or basin', 'complex craters and basins'],
};
/** Its big craters, those its map holds (mapCraters.ts: rule 2.9, by its ground's age, its air and its wear), in words. */
function bigCraters(made: Made): Row {
  const list = mapCraters(made.map.craters, made.map.radiusKm);
  if (!list.length) return { label: 'Its big craters', value: 'None' };
  const widest = 2 * list[0]!.crater * made.map.radiusKm;
  return { label: 'Its big craters', value: `${list.length.toLocaleString('en')} over ${Math.round(MAP_NARROWEST)} km wide, the widest ${Math.round(widest).toLocaleString('en')} km; smaller ones on its land` };
}
/** The numbers behind a step, in words (the star system's and the body's own are the planet info's, planetDetails.ts: SystemViewer shows them too). */
export function rowsOf(made: Made, step: StepId): Row[] {
  const { env, seed, body, map, steps, system, tuning } = made;
  const land = map.land;
  // (What is set by hand over its draws, as the map was made with it.)
  const age = tuning.age ?? system.star.age;
  const meanWarmth = tuning.warmth ?? surfaceTemperature(env);
  const tilt = yearOf(env, seed).tilt;
  switch (step) {
    case 'system':
      return [
        { label: 'Its sun’s age', value: `${age.toFixed(2)} billion years: what its world has had to grow` },
        { label: 'Its axis', value: `Tilted ${Math.round(tilt)}°${system.orbit.locked ? ', its face locked towards its sun' : ''}` },
        { label: 'Mean warmth', value: `${Math.round(meanWarmth)} °C, ${tuning.warmth === undefined ? 'from the light it gets and its air' : 'set by hand'}` },
      ];
    case 'body':
      return [
        { label: 'Its iron', value: `${percent(body.iron)} of its mass, its core ${body.core}` },
        { label: 'Density', value: `${body.density.toFixed(2)} g/cm³` },
        { label: 'Mass', value: `× ${body.mass.toFixed(2)} Earth` },
        { label: 'Escape speed', value: `${body.escape.toFixed(1)} km/s` },
        { label: 'Its air thins', value: body.scaleHeight > 0 ? `by e every ${body.scaleHeight.toFixed(1)} km up` : 'No air' },
      ];
    case 'plates': {
      const wet = hasWater(env);
      const rocks = ROCKS.filter((r) => rockPossible(r, body.regime, wet, env.atmosphere.pressure, env.biome));
      // (The heat its map counts its volcanoes by, camera/globeMap.ts: its rock's own and, on a giant's moon, its tides'.)
      const tides = tidalHeat(env, seed);
      const heat = innerHeat(body.gravity, age, tides) / EARTH_HEAT;
      const rows: Row[] = [
        { label: 'Its inner heat', value: `× ${heat.toFixed(2)} Earth’s, by its gravity and its age${tides > 0 ? ', and its giant’s tides' : ''}` },
        { label: 'Liquid water', value: wet ? 'Yes' : 'None' },
        { label: 'Its crust', value: REGIME_WORDS[body.regime] },
        { label: 'Rocks it can make', value: rocks.map((r) => ROCK_LABELS[r].toLowerCase()).join(', ') },
        { label: 'Its bedrock', value: `${ROCK_LABELS[rockOf(env, seed)]} (its 2D scene’s)` },
      ];
      if (steps.plates.length) {
        const majors = steps.plates.filter((p) => p.major).length;
        rows.push({ label: 'Plates', value: `${majors} big, ${steps.plates.length - majors} small; ${steps.plates.filter((p) => p.continent).length} carrying continents` });
      }
      return rows;
    }
    case 'meet': {
      if (!steps.plates.length) return [{ label: 'Plates', value: 'None: nowhere for them to meet' }];
      const along = new Float64Array(MEETINGS.length);
      let all = 0;
      for (let c = 0; c < made.ways.length; c++) {
        if (steps.edge[c]! > 150) continue;
        all += made.areas[c]!;
        const k = steps.push[c]! > 0.05 ? 1 : steps.push[c]! < -0.05 ? 2 : 0;
        along[k] = along[k]! + made.areas[c]!;
      }
      return [
        { label: 'Its plates’ edges', value: `${percent(along[1]! / all)} pushing together, ${percent(along[2]! / all)} parting, the rest sliding by` },
        { label: 'Ranges stand', value: `up to ${metres(land.peak)} (${metres(peakHeight(body.gravity) * 1000)} over its gravity, ${land.young ? 'young, still rising' : 'old and worn'})` },
        (() => {
          const oldest = steps.ages.reduce((most, v, c) => (steps.crust[c]! < 0.5 ? Math.max(most, v) : most), 0);
          const deep = (age: number) => metres(Math.round((steps.standing.scale * floorDepth(age)) / 100) * 100);
          return { label: 'Its ocean floors', value: `some ${deep(0)} deep at their ridges, ${deep(oldest)} where they are oldest, some ${Math.round(oldest)} million years` };
        })(),
      ];
    }
    case 'crust': {
      if (!steps.plates.length) return [{ label: 'Continents', value: 'None: one crust, the whole world over' }];
      let [cont, all] = [0, 0];
      for (let c = 0; c < made.ways.length; c++) {
        all += made.areas[c]!;
        if (steps.crust[c]! > 0.5) cont += made.areas[c]!;
      }
      return [
        { label: 'Continental crust', value: `${percent(steps.continents)} grown in ${age.toFixed(1)} billion years; ${percent(cont / all)} on its map` },
        { label: 'Its continents stand', value: `some ${STANDS.inside} m over a sea that fills its basins, ${metres(STANDS.inside + floorDepth(0))} over its ocean’s ridges, as they are made` },
      ];
    }
    case 'relief': {
      const vs = steps.volcanoes;
      const chains = new Set(vs.filter((v) => v.chain >= 0).map((v) => v.chain)).size;
      const highest = vs.reduce((a, v) => Math.max(a, v.kind === 'swell' ? 0 : v.high), 0);
      const kinds = KINDS.map((k) => [k, vs.filter((v) => v.kind === k).length] as const).filter(([, n]) => n);
      // (Its arcs' small volcanoes, one every some 40 km along them: their length from its first level's cells over them.)
      let arcs = 0;
      const total = made.areas.reduce((s, a) => s + a, 0);
      for (let c = 0; c < steps.meet.length; c++)
        if ((steps.meet[c] === 2 || steps.meet[c] === 3) && steps.push[c]! > 0.15 && Math.abs(steps.edge[c]! - (ARCS.from + 50)) < 60) arcs += made.areas[c]!;
      const arcKm = (arcs / total) * 4 * Math.PI * made.map.radiusKm ** 2 / 120;
      return [
        { label: 'Hot spots', value: chains ? `${chains}, each a chain its plate carried off` : land.regime === 'plates' || !vs.length ? 'None' : 'Where they rise: nothing carries them off' },
        { label: 'Its big volcanoes', value: vs.length ? kinds.map(([k, n]) => `${n.toLocaleString('en')} ${KIND_WORDS[k][n === 1 ? 0 : 1]}`).join(', ') : 'None' },
        { label: 'Active', value: `${vs.filter((v) => v.state === 'active').length}, ${vs.filter((v) => v.state === 'dormant').length} dormant` },
        { label: 'Along its arcs', value: arcKm > 100 ? `some ${Math.round(arcKm / ARCS.spacing)} volcanoes over some ${Math.round(arcKm).toLocaleString('en')} km` : 'None' },
        land.regime === 'heatpipe'
          ? { label: 'Its paterae', value: `their bowls up to ${metres(vs.reduce((a, v) => Math.max(a, v.deep), 0))} deep, up to ${Math.round((2 * vs.reduce((a, v) => Math.max(a, v.crater), 0) * made.map.radiusKm))} km across` }
          : { label: 'Its volcanoes', value: `up to ${metres(highest)} (${metres(land.shield)} for its gravity)` },
        { label: 'Its sea will stand', value: `at ${metres(seaOnTheWhole(steps))} in these heights` },
        bigCraters(made),
      ];
    }
    case 'history': {
      const h = map.history;
      const { raisers, steadied } = raisersOf(env, seed);
      const words = {
        greenhouse: 'A greenhouse: no ice at its poles, its seas high',
        icehouse: 'An icehouse: ice caps, and ice ages as its orbit swings',
        frozen: 'Frozen for good: too cold for its ice ever to go',
        dry: 'No liquid water: none of this',
      };
      const warm = Math.round(meanWarmth) + ' °C on the whole';
      const why = h.climate === 'dry' ? 'no liquid water' : h.climate === 'frozen' ? warm : warm + ', ' + (h.climate === 'icehouse' ? 'land for ice near a pole or ranges over the snow line' : meanWarmth > 20 ? 'too warm for ice caps' : 'no land for ice near a pole');
      const ice = iceEdges(made);
      let flooded = 0;
      let all = 0;
      for (let c = 0; c < made.ways.length; c++) {
        const [was, is] = [steps.asMade[c]! > seaOnTheWhole(steps), steps.raw[c]! > steps.level];
        if (was || is) all += made.areas[c]!;
        if (was !== is) flooded += made.areas[c]!;
      }
      return [
        { label: 'Its climate’s age', value: `${words[h.climate]} (${why})` },
        {
          label: 'Its ice ages',
          value: h.iceAges === 'none' ? 'None' : `${h.iceAges === 'strong' ? 'Strong' : 'Mild'}: its ice reached ${h.iceReach}° nearer ${map.sunward ? 'its sun' : 'the equator'}${ice ? `, to some ${Math.round(ice.iceAge)}°${map.sunward ? ' from the place under it' : ''}` : ''}; its sea fell ${h.seaFall} m`,
        },
        { label: 'Its axis', value: steadied ? 'Steadied by a big moon' : 'Free to wander, no big moon: its ice ages a step stronger' },
        { label: 'Its seas’ long phase', value: h.longSea > 0 ? `High, ${h.longSea} m: shallow seas over ${percent(flooded / all)} of its land` : h.longSea < 0 ? `Low, ${metres(steps.standing.down)}: ${percent(flooded / all)} of its land its shelves’ bare floor` : 'At their mean' },
        ...(h.mayHaveDried ? [{ label: 'A sea that dried', value: 'One of its seas, nearly closed by land, may once have dried' }] : []),
        { label: 'Its tides', value: `× ${tidesOf(body, raisers).toPrecision(2)} Earth’s, from ${raisers.length ? raisers.length + (raisers.length > 1 ? ' bodies' : ' body') : 'nothing'}` },
      ];
    }
    case 'sea': {
      const s = shares(made);
      return [
        { label: 'Its water', value: `${(tuning.water ?? waterLayer(env, seed, body.regime, body.gravity)).toFixed(2)} km deep if spread over it${tuning.water === undefined ? '' : ' (set by hand)'}` },
        { label: 'Its sea', value: `${percent(land.sea)} of its surface wanted, ${percent(1 - s.land)} on its map, ${percent(s.shallow / Math.max(1e-9, 1 - s.land))} of that under 200 m deep` },
        ...coastsOf(made).map((k) => ({ label: COAST_WORDS[k.kind], value: `${percent(k.share)} of them, the sea some ${metres(k.deep)} deep ${cellWords(cellKm(0, map.radiusKm))} out` })),
        (() => {
          const { now, before } = landStands(made);
          return { label: 'Its land', value: `${metres(now)} over it on the whole${before > now + 20 ? `, worn down from ${metres(before)}` : ''} (Earth’s some 660, its ice aside)` };
        })(),
        { label: 'Highest', value: `${metres(s.highest)} over the sea` },
        { label: 'Deepest', value: `${metres(-s.deepest)} under it` },
      ];
    }
    case 'mountains': {
      const s = shares(made);
      const h = map.history;
      const snow = (lat: number) => iceCap(h, land.lapse, steps.summerAt(lat)) - 300;
      let [cut, most, all] = [0, 0, 0];
      for (let c = 0; c < made.ways.length; c++) {
        if (map.cells[c * CHANNELS]! <= 0) continue;
        all += made.areas[c]!;
        if (steps.cut[c]! > 0) cut += made.areas[c]!;
        most = Math.max(most, steps.cut[c]!);
      }
      return [
        { label: 'Mountainous', value: `${percent(s.mountains)} of its land` },
        { label: 'Its ranges', value: `${land.young ? 'young and sharp' : 'old and worn'}; steep towards their trench or the plate that dives, gentle behind` },
        ...(Number.isFinite(snow(0))
          ? [
              {
                label: 'Its glaciers’ snow line',
                value: map.sunward
                  ? `at its last ice age: ${metres(snow(90))} under its sun, ${metres(snow(45))} half way to its night, ${metres(snow(0))} on its twilight ring`
                  : `at its last ice age: ${metres(snow(0))} at the equator, ${metres(snow(45))} at 45°, ${metres(snow(70))} at 70°`,
              },
              { label: 'Worn down by them', value: cut ? `${percent(cut / all)} of its land, up to ${metres(most)} taken off` : 'none of its land: none stood over it' },
            ]
          : [{ label: 'Its glaciers', value: 'None ever wore its ranges: no ice ages' }]),
      ];
    }
    case 'warmth': {
      const s = shares(made);
      const cl = steps.climate;
      let [swing, inland] = [0, 0];
      for (let c = 0; c < made.ways.length; c++) if (map.cells[c * CHANNELS]! > 0) [swing, inland] = [swing + cl.swing[c]! * made.areas[c]!, inland + made.areas[c]!];
      const year = `${steps.year < 100 ? steps.year.toFixed(1) : Math.round(steps.year).toLocaleString('en')} days`;
      return [
        ...(map.sunward
          ? [
              { label: 'Under its sun', value: `${steps.warmthAt(90).toFixed(1)} °C` },
              { label: 'On its twilight ring', value: `${steps.warmthAt(0).toFixed(1)} °C, the same all through its night` },
              { label: 'Its sun', value: 'never moves: one face for ever to it (its tides stopped its spin)' },
            ]
          : [
              { label: 'At its equator', value: `${steps.warmthAt(0).toFixed(1)} °C` },
              { label: 'Pole to equator', value: `${cl.contrast.toFixed(0)} °C` },
            ]),
        { label: 'Its seasons on its land', value: `± ${(swing / Math.max(1e-9, inland)).toFixed(1)} °C on the whole` },
        { label: 'Its year', value: map.sunward ? year : `${year}: its inland seasons × ${steps.seasons.toFixed(2)} Earth’s, its sunlight the same` },
        { label: 'Its orbit', value: cl.eccentricity < 0.01 ? 'nearly round' : `eccentric ${cl.eccentricity.toFixed(3)}: its sunlight ${percent(((1 + cl.eccentricity) / (1 - cl.eccentricity)) ** 2 - 1)} stronger at its nearest` },
        ...(map.sunward ? [] : [{ label: 'At its poles', value: `${steps.warmthAt(90).toFixed(1)} °C (north), ${steps.warmthAt(-90).toFixed(1)} °C (south)` }]),
        { label: 'Its axis', value: `tilted ${Math.round(tilt)}°` },
        { label: 'Cooler with height', value: `${land.lapse.toFixed(1)} °C a km up` },
        { label: 'On its highest', value: `${(steps.warmthAt(map.sunward ? 90 : 0) - (land.lapse * s.highest) / 1000).toFixed(0)} °C, were it ${map.sunward ? 'under its sun' : 'at the equator'}` },
      ];
    }
    case 'rain':
      if (map.sunward)
        return [
          { label: 'Its storm', value: 'one, under its sun; the air along the ground flows to it from its night' },
          { label: 'Its mean', value: rainWords(steps.climate.meanRain) },
          { label: 'Under its sun', value: rainWords(steps.rainAt(90)) },
          { label: 'On its twilight ring', value: rainWords(steps.rainAt(0)) },
          { label: 'In its night', value: rainWords(steps.rainAt(-60)) },
        ];
      return [
        { label: 'Its tropics end', value: `${steps.tropics.toFixed(0)}° from the equator (its day ${body.dayHours.toFixed(1)} h, its size × ${body.radius.toFixed(2)} Earth)` },
        {
          label: steps.climate.jets === 1 ? 'Its storm belt' : 'Its storm belts',
          value: steps.climate.jets ? `about ${jetsOf(steps.tropics, steps.climate.jets).map((l) => `${l.toFixed(0)}°`).join(', ')}${body.retrograde ? ' (its winds reversed: it spins backwards)' : ''}` : 'none: one great cell from its equator to its poles',
        },
        { label: 'Its mean', value: rainWords(steps.climate.meanRain) },
        { label: 'Its rain belt over land', value: `follows the sun up to ${steps.climate.follows.toFixed(0)}° from the equator` },
        {
          label: 'Its rain belt over the year',
          value: Math.abs(steps.climate.offset) < 0.05 ? 'on its equator' : `${Math.abs(steps.climate.offset).toFixed(1)}° ${steps.climate.offset > 0 ? 'north' : 'south'}, towards the hemisphere with more land in its tropics`,
        },
        { label: 'At its equator', value: rainWords(steps.rainAt(0)) },
        { label: 'At the tropics’ edge', value: `${rainWords(steps.rainAt(steps.tropics - 3))} round the planet, before its oceans’ highs` },
        (() => {
          let [land, sea, onLand, onSea] = [0, 0, 0, 0];
          for (let c = 0; c < made.ways.length; c++)
            if (steps.water.ocean[c]) [sea, onSea] = [sea + made.areas[c]!, onSea + steps.climate.rain[c]! * made.areas[c]!];
            else [land, onLand] = [land + made.areas[c]!, onLand + steps.climate.rain[c]! * made.areas[c]!];
          return { label: 'Over its land, its sea', value: `${rainWords(onLand / Math.max(1e-9, land))}, ${rainWords(onSea / Math.max(1e-9, sea))} (Earth’s some 0.8 and 1.1 m)` };
        })(),
        { label: 'Its dry seasons', value: `under 10 mm in their driest month on ${percent(dryMonths(made))} of its land, its ice left out (Earth’s some 45 %)` },
      ];
    case 'climate': {
      const cl = steps.climate;
      let [land, fog, storms] = [0, 0, 0];
      for (let c = 0; c < made.ways.length; c++)
        if (cl.koppen[c] !== SEA) [land, fog, storms] = [land + made.areas[c]!, fog + (cl.fog[c]! > 0.5 ? made.areas[c]! : 0), storms + (cl.cyclones[c]! > 0.3 ? made.areas[c]! : 0)];
      const sh = koppenShares(made);
      const group = (g: string) => KOPPEN.filter((k) => k.startsWith(g)).reduce((s, k) => s + sh[k], 0);
      return [
        { label: 'Its land', value: `tropical ${percent(group('A'))}, dry ${percent(group('B'))}, temperate ${percent(group('C'))}, continental ${percent(group('D'))}, polar ${percent(group('E'))} (Earth’s some 19, 30, 13, 25, 13 %)` },
        { label: 'Fog on cold coasts', value: percent(fog / Math.max(1e-9, land)) },
        { label: 'Coasts tropical cyclones reach', value: percent(storms / Math.max(1e-9, land)) },
      ];
    }
    case 'water':
      return waterRows(made);
    case 'valleys':
      return valleyRows(made);
    case 'shapes':
      return shapeRows(made);
    case 'marks': {
      const mk = made.steps.marks;
      const h = map.history;
      const cells = 6 * map.size * map.size;
      const of = (k: number) => `${mk.cells[k]!.toLocaleString('en')} cells (${percent(mk.cells[k]! / cells)})`;
      return [
        { label: 'Its ice ages', value: h.iceAges === 'none' ? 'none' : `${h.iceAges}: its sea fell ${metres(h.seaFall)}` },
        { label: 'Its seas’ long phase', value: h.longSea > 0 ? `high, ${metres(h.longSea)}` : h.longSea < 0 ? `low, ${metres(-h.longSea)}` : 'level' },
        { label: 'Terraces', value: mk.cells[1] ? `${of(1)}, steps of ${metres(Math.max(...mk.step))}` : 'none: its sea never fell' },
        { label: 'Raised beaches', value: mk.cells[2] ? `${of(2)}, up to ${metres(h.iceAges === 'strong' ? BEACHES.strong : BEACHES.mild)}` : 'none' },
        { label: 'Old shorelines', value: mk.basins ? `round ${mk.basins} dry basin${mk.basins === 1 ? '' : 's'}, ${of(3)}` : 'none' },
        { label: 'Loess', value: mk.cells[4] ? `${of(4)}, up to ${metres(Math.max(...mk.loess))} thick` : 'none' },
        { label: 'Inselbergs', value: mk.cells[5] ? of(5) : 'none' },
        { label: 'Canyons', value: mk.canyons ? `${mk.canyons} river${mk.canyons === 1 ? '' : 's'}, ${of(6)}` : 'none' },
        { label: 'A dried sea', value: mk.cells[7] ? `its gorges at ${mk.cells[7]} river mouth${mk.cells[7] === 1 ? '' : 's'}` : h.mayHaveDried ? 'it could have one, but has no sea cut off in a dry land' : 'none' },
        { label: 'Megafloods', value: mk.floods ? `${mk.floods}, ${of(8)}` : 'none' },
      ];
    }
    case 'biomes': {
      // (Its land as Play in 3D paints it near the ground, its covers, each one's share and a way to its nearest place there, from the gate: the seed's
      // own world, so none when its numbers are set by hand.)
      const shares = coverShares(map);
      const tuned = Object.keys(tuning).length > 0;
      const there = (k: number) => {
        const c = tuned ? -1 : nearestCover(map, k, made.place.up);
        if (c < 0) return {};
        const d = cellWay(map.size, c);
        return { href: `/tools/camera?seed=${seed}&at=${latOf(d).toFixed(4)},${(-lonOf(d)).toFixed(4)}` };
      };
      const small = (v: number) => (v < 0.01 ? `${(v * 100).toFixed(1)} %` : percent(v));
      return [
        { label: 'Its 2D scene', value: `${BIOME_LABELS[env.biome]}` },
        { label: 'Kind of world', value: KIND_NAMES[kindOf(env, body, tuning.life)] },
        ...COVERS.map((cover, k) => ({ cover, k, share: shares[k]! }))
          .filter((s) => s.share > 0)
          .sort((a, b) => b.share - a.share)
          .map(({ cover, k, share }) => ({ label: cover, value: `${small(share)} of its land in Stargate Galaxy${earthWords(cover) ? `; ${earthWords(cover)}` : ''}`, ...there(k) })),
      ];
    }
    case 'gate': {
      const p = made.place;
      const { up, ahead } = viewOf(made);
      const bearing = bearingOf(up, ahead);
      const share = (k: number) => `${k.toLocaleString('en')} (${percent(k / Math.max(1, p.places))})`;
      const rows: Row[] = [
        { label: 'Where', value: `${Math.abs(p.latitude).toFixed(1)}° ${p.latitude >= 0 ? 'N' : 'S'}, ${Math.abs(lonOf(up)).toFixed(1)}° ${lonOf(up) >= 0 ? 'E' : 'W'}` },
        { label: 'Its view looks', value: `${compass(bearing)} (${Math.round(bearing)}°)` },
        { label: 'Height', value: `${metres(p.above)} over the sea` },
        { label: 'Warmth', value: `${p.warmth.toFixed(1)} °C` },
        { label: 'Rain', value: rainWords(p.rain) },
        { label: 'Biome', value: `${p.quick} (the game’s ${BIOME_LABELS[p.biome].toLowerCase()}); its 2D scene’s today: ${BIOME_LABELS[env.biome].toLowerCase()}` },
        ...(map.sunward
          ? (() => {
              const height = climateLat(made, up);
              return [{ label: 'Its sun', value: `never moves: ${Math.abs(height).toFixed(0)}° ${height < 0 ? 'under its horizon' : 'up'}` }];
            })()
          : []),
        { label: 'Its land round it', value: `${p.flat.toFixed(1)}° at its steepest within ${APRON[0]} m, ${p.steep.toFixed(1)}° within ${REGION[1]} m` },
        { label: 'People there', value: p.livable ? 'could live unprotected' : 'could not live unprotected' },
        { label: 'Water', value: p.byWater ? 'by a coast, a lake or a river' : 'none near' },
        { label: 'Where it could stand', value: p.makeDo ? 'nowhere: it makes do with the gentlest dry land, or its highest ground' : `${p.places.toLocaleString('en')} of ${(6 * map.size * map.size).toLocaleString('en')} cells; kind ${share(p.kind)}; by water ${share(p.wet)}` },
      ];
      return rows;
    }
    case 'space':
      return [
        { label: 'Its plants', value: `by its star’s light (${Math.round(made.env.star.temperature).toLocaleString('en')} K)` },
        { label: 'Its sea', value: `${Math.round(100 * map.land.sea)} % of it` },
      ];
  }
}

/** How far from the equator (or from the place under a sun that never moves) its ice reaches today (summer at sea level under −1 °C), and at its
 * last ice age, degrees; none without ice ages. */
export function iceEdges(made: Made): { today: number; iceAge: number } | null {
  const h = made.map.history;
  if (h.iceAges === 'none') return null;
  const today = iceEdge(made.steps.summerAt, made.map.sunward !== null);
  return { today, iceAge: Math.max(0, today - h.iceReach) };
}


/** What its water does in a cell, in words (nothing in its sea, or where none runs). */
export function waterHere(made: Made, c: number): string | null {
  const { map, steps } = made;
  const w = steps.water;
  if (w.ocean[c]) return null;
  const [deep, salt] = [map.water[c * WATER]!, map.water[c * WATER + 1]!];
  const l = w.lake[c]! >= 0 ? w.lakes[w.lake[c]!]! : null;
  const end = w.closed[c] ? ', to no sea' : '';
  if (l?.frozen) return 'a hollow under its ice';
  if (deep > 0) return `${salt ? 'a salt lake' : 'a lake'}, ${metres(deep)} deep${l && !l.closed ? `, ${flowWords(l.outflow)} leaving it` : ''}`;
  if (salt) return 'a salt flat, flooded now and then';
  const flow = w.flow[c]!;
  const filled = l && !l.closed ? ', on a plain its rivers filled' : '';
  if (flow < 1) return w.runoff[c]! > 0 ? `hardly any runs off${end}` : 'none runs: too dry or frozen';
  return `${flowWords(flow)}, from ${Math.round(w.drains[c]!).toLocaleString('en')} km²${filled}${end}`;
}
const flowWords = (q: number) => `${q >= 100 ? Math.round(q / 10) * 10 : q >= 10 ? Math.round(q) : q.toFixed(1)} m³/s`;

/** Its rivers and lakes in numbers. */
function waterRows(made: Made): Row[] {
  const { map, steps, areas } = made;
  const w = steps.water;
  if (!w.lakes.length && !w.runoff.some((v) => v > 0)) return [{ label: 'Its water', value: 'None runs on its land: it has no liquid water, or its land is all frozen' }];
  const total = areas.reduce((s, v) => s + v, 0);
  const km = (c: number) => (areas[c]! / total) * 4 * Math.PI * map.radiusKm ** 2;
  let [land, closed, runoff, rain] = [0, 0, 0, 0];
  for (let c = 0; c < w.flow.length; c++) {
    if (w.ocean[c]) continue;
    land += km(c);
    if (w.closed[c]) closed += km(c);
    runoff += w.runoff[c]! * km(c);
    rain += map.cells[c * CHANNELS + 2]! * km(c);
  }
  // Its rivers at their mouths, the biggest first.
  const mouths = Array.from({ length: w.flow.length }, (_, c) => c)
    .filter((c) => !w.ocean[c] && w.down[c] === -1 && (w.lake[c]! < 0 || !w.lakes[w.lake[c]!]!.closed))
    .sort((a, b) => w.flow[b]! - w.flow[a]!);
  const top = mouths[0];
  const open = w.lakes.filter((l) => !l.plain && !l.flat && !l.frozen);
  const fresh = open.filter((l) => !l.closed);
  const biggest = [...open].sort((a, b) => b.area - a.area)[0];
  const KINDS = { rift: 'on a rift’s floor', ice: 'where its last ice age’s ice lay', basin: 'in a basin' };
  const count = (n: number, one: string, many: string) => `${n.toLocaleString('en')} ${n === 1 ? one : many}`;
  return [
    { label: 'Its runoff', value: `${rainWords(runoff / land)} over its land: ${percent(runoff / Math.max(1e-9, rain))} of its rain` },
    ...(top !== undefined && w.flow[top]! > 1
      ? [
          {
            label: 'Its biggest river',
            value: `${flowWords(w.flow[top]!)} at its mouth, ${Math.round(w.longest[top]!).toLocaleString('en')} km long, draining ${Math.round(w.drains[top]!).toLocaleString('en')} km²`,
          },
          { label: 'Rivers reaching the sea', value: `${mouths.filter((c) => w.flow[c]! >= 1000).length} with over 1,000 m³/s, ${mouths.filter((c) => w.flow[c]! >= 100).length} over 100` },
        ]
      : []),
    {
      label: 'Its lakes',
      value: open.length
        ? `${count(fresh.length, 'fresh', 'fresh')}, ${count(open.length - fresh.length, 'salt', 'salt')}: ${percent(open.reduce((s, l) => s + l.area, 0) / land)} of its land (Earth's big ones some 1 %)`
        : 'None',
    },
    ...(biggest ? [{ label: 'The biggest', value: `${Math.round(biggest.area).toLocaleString('en')} km², ${biggest.closed ? 'salt' : 'fresh'}, ${KINDS[biggest.kind]}` }] : []),
    { label: 'Its salt flats', value: count(w.lakes.filter((l) => l.flat).length, 'salt flat', 'salt flats') },
    { label: 'Filled by its rivers', value: count(w.lakes.filter((l) => l.plain).length, 'hollow, now a plain', 'hollows, now plains') },
    ...(w.lakes.some((l) => l.frozen) ? [{ label: 'Under its ice', value: count(w.lakes.filter((l) => l.frozen).length, 'hollow', 'hollows') }] : []),
    { label: 'Draining to no sea', value: `${percent(closed / land)} of its land (Earth's some 18 to 20 %)` },
  ];
}

/** Its valleys in numbers. */
/** Its rivers' patterns, its mouths and fans, its lake districts, and why. */
function shapeRows(made: Made): Row[] {
  const { steps, env, seed, body } = made;
  const sh = steps.shapes;
  const w = steps.water;
  // (Its rivers the map shows: from 1,000 m³/s.)
  const big = Array.from(sh.pattern).filter((p, c) => p > 0 && w.flow[c]! >= 1000);
  const byKind = (k: string) => sh.mouths.filter((m) => m.kind === k).length;
  const land = Array.from({ length: w.ocean.length }, (_, c) => c).filter((c) => !w.ocean[c]).length;
  const fans = sh.fans.map((f) => f.radius / 1000);
  return [
    { label: 'Its banks', value: kitOf(env, body, made.tuning.life).plants ? 'held by plants: meanders wherever the slope is gentle' : 'no land plants: braided, or wide and shallow' },
    { label: 'Its tides', value: `× ${tidesOf(body, raisersOf(env, seed).raisers).toPrecision(2)} Earth’s` },
    ...[2, 3, 4, 1].map((p) => ({ label: `${PATTERNS[p]} (its big rivers)`, value: percent(big.filter((q) => q === p).length / Math.max(1, big.length)) })),
    { label: 'Deltas', value: `${byKind('river')} the river’s, ${byKind('wave')} the waves’, ${byKind('tide')} the tides’` },
    { label: 'Estuaries', value: String(byKind('estuary')) },
    { label: 'Fans', value: fans.length ? `${fans.length}, ${Math.min(...fans).toFixed(1)} to ${Math.max(...fans).toFixed(1)} km` : 'none' },
    { label: 'Lake districts', value: `the ice’s ${percent(sh.district.filter((k) => k === 1).length / Math.max(1, land))} of its land, frozen ground’s ${percent(sh.district.filter((k) => k === 2).length / Math.max(1, land))}` },
  ];
}

function valleyRows(made: Made): Row[] {
  const { map, steps } = made;
  const v = steps.valleys;
  const cut: number[] = [];
  let [mouths, drowned, fjords, glacial] = [0, 0, 0, 0];
  for (let c = 0; c < v.bed.length; c++) {
    if (Number.isNaN(v.bed[c]!)) continue;
    cut.push(Math.max(0, map.cells[c * CHANNELS]! - v.bed[c]!));
    if (v.glacial[c]) glacial++;
    if (Number.isNaN(v.mouth[c]!)) continue;
    mouths++;
    if (v.mouth[c]! < -1) {
      drowned++;
      if (v.glacial[c]) fjords++;
    }
  }
  if (!cut.length) return [{ label: 'Its valleys', value: 'None: no river runs on it' }];
  cut.sort((a, b) => a - b);
  const at = (p: number) => cut[Math.floor(p * (cut.length - 1))]!;
  const h = map.history;
  return [
    { label: 'Its rivers cut', value: `half of them less than ${metres(at(0.5))} under their land, a tenth more than ${metres(at(0.9))}, the deepest ${metres(at(1))}` },
    { label: 'Glaciers’ valleys', value: glacial ? `${percent(glacial / cut.length)} of its rivers’ cells, where its last ice age’s ice lay on high land` : 'None' },
    {
      label: 'Its mouths',
      value:
        h.iceAges === 'none'
          ? `${mouths.toLocaleString('en')}, at its sea: no ice age ever lowered it`
          : `${mouths.toLocaleString('en')}: ${percent(drowned / mouths)} drowned (cut to its sea ${metres(h.seaFall)} lower at its last ice age), ${fjords.toLocaleString('en')} of them fjords; the rest filled by their rivers’ rock`,
    },
  ];
}
