// The planet's climate, cell by cell (docs/TERRAIN_RULES.md 4.7 and 4.8, docs/TERRAIN_PLAN.md phase 7b; the owner's request, 2026-12-09): its
// warmth and rain worked out in a fixed number of passes, at four moments of its year, nothing iterated to convergence: sunlight, the ice's albedo,
// warmth, winds and belts from its spin, its sea's currents, rain carried by its winds, what the air takes back, storms; then Köppen's classes,
// which place its biomes. Pure: from the map's heights and the world's own facts.
import { seededRandom } from '@stargate/shared';
import type { V3 } from './globeMap.ts';

/** Its four moments: the northern summer's solstice (the sun's declination the tilt), the equinox after, the northern winter's, the equinox after. */
export const MOMENTS = 4;
/** Köppen's classes as the map tells them apart (4.8): tropical, dry, temperate, continental, polar. */
export const KOPPEN = ['Af', 'Am', 'Aw', 'BWh', 'BWk', 'BSh', 'BSk', 'Cs', 'Cw', 'Cfa', 'Cfb', 'Db', 'Dc', 'ET', 'EF'] as const;
export type Koppen = (typeof KOPPEN)[number];
/** A sea cell's class. */
export const SEA = 255;
/** What the graphics card reads of it, a cell of its first level (`Climate.cells`): how much warmer its warmest moment is than its year (°C; half its
 * year's swing, but where its summer is short and hot: a strongly leaning world's, an eccentric orbit's), what its rain's season adds to Köppen's dry
 * edge (m a year), its driest moment's rain over its year's, the rain its belts bring there before its land (m a year). */
export const CLIMATE = 4;

/** Earth's sunlight, W/m²; its spin, hours; its share of sea. */
const SOLAR = 1361;
const EARTH_DAY = 23.93;
const EARTH_SEA = 0.71;
const EARTH_YEAR = 365.25;
/** How many degrees a cell's seasons swing for each W/m² its sunlight swings, in Earth's year under Earth's air: over the sea, on a coast its wind
 * comes off, and how many times more far inland, so far (km; 4.7 pass 3: some three times the sea's own some 2,000 km inland). */
export const SWINGS = { sea: 0.02, coast: 0.033, inland: 3, far: 2000 };
/**
 * How that goes with the length of its year (4.7 pass 3): `whole`, what a wave of sunlight without end would swing, °C for each W/m², the same
 * everywhere (the energy-balance models' 0.7 of it over their 3.3 W/m² a degree); how long its land and its sea's mixed layer take to answer their
 * sun, days; `twice`, how much less the wave twice a year swings (a leaning world's low latitudes, warm at both its equinoxes) and how much sooner it
 * is answered: the same on both sides of the equator, its air evens it out faster.
 */
export const ANSWERS = { whole: 0.21, land: 32, sea: 607, twice: 0.584 } as const;
/** How far a place's land is from the sea's air, from how much it swings in Earth's year: none at sea, 1 with no sea at all (some 63 on a coast, 4
 * some 2,000 km inland). */
function apartFrom(earths: number): number {
  const [u, v] = [ANSWERS.sea, ANSWERS.land].map((days) => ((2 * Math.PI * days) / EARTH_YEAR) ** 2) as [number, number];
  const q = (earths / ANSWERS.whole) ** 2 * (1 + u);
  return q <= 1.0001 ? Infinity : Math.max(1, (u - q * v) / (q - 1));
}
/**
 * How many degrees a place swings for each W/m² its sunlight does, by how long its year is (days), from how many it does in Earth's (`SWINGS`): its
 * wave once a year, its summer and winter, then its wave twice a year. Its land answers its sun in weeks, its sea in more than a year, its land
 * giving its warmth to the sea's air and taking it back, as far as it is from the sea: a year of weeks has hardly a season; one of many years has its
 * seasons whole, at sea too.
 */
export function swingsIn(earths: number, year: number): [once: number, twice: number] {
  const x = apartFrom(earths);
  const { whole, land, sea, twice } = ANSWERS;
  const swing = (share: number, apart: number, wave: number) => {
    const [u, v] = [sea, land].map((days) => ((2 * Math.PI * days * share) / wave) ** 2) as [number, number];
    return whole * share * (apart === Infinity ? 1 / Math.sqrt(1 + u) : Math.sqrt((apart + u) / ((1 + u) * (apart + v))));
  };
  // (As far from the sea's air at either wave: its exchange with it the same, what it loses to the sky and the rest of the planet not.)
  return [swing(1, x, year), swing(twice, x === Infinity ? x : (1 + twice * (Math.sqrt(x) - 1)) ** 2, year / 2)];
}
/**
 * Its seas' own year (4.9), as the Earth's have it month by month [S158]. Water carries its warmth: over the sea the year goes `even` times as far from the world's mean
 * as its latitude's as a whole. Its cold currents chill it less and less as its water nears freezing, by up to `chill`'s first, from its second to its third (°C): water
 * gets no colder. Where its year is under `ices` (°C: none of it, all of it) its winters lie under ice, which swings with its sun `swings` times as a coast does, not as
 * water: deep winters, and summers that melt it. The ice lasts through them where its year, with `half` of that swing, stays under `holds`: within some 15 degrees of the
 * Earth's poles; under a sun stronger than theirs (`strong`: a swing over its first, °C, so many more a degree), a leaning world's, hardly anywhere. Its summers are then at
 * its melting, and where it goes as far over that as its year is. `melts`: where half of it lasts, as the planet is painted (globeGlsl.ts groundAt). `colder`: how much
 * colder a sea under ice all year is for its white (pass 2).
 */
export const SEAS = { even: 0.8, chill: [0.6, 8, 0], ices: [1, -6], swings: 1.5, half: 0.15, strong: [20, 0.8], holds: -5, melts: 0.5, colder: 2 } as const;
/** How warm the summers of a sea that freezes can get, °C: by its year, and how much its ice swings there. */
const thawed = (year: number, swing: number) => SEAS.melts - SEAS.holds + year + SEAS.half * swing + SEAS.strong[1] * Math.max(0, swing - SEAS.strong[0]);
/** How much of its winters a sea lies under ice, by its year's warmth, 0 to 1. */
const icy = (year: number) => smooth(SEAS.ices[0], SEAS.ices[1], year);
/** Its hottest seasons held: over `from` °C (or its year's own mean, if that is hotter) each degree more is worth less, never so many more: what the
 * models of strongly leaning worlds find on their continents, some 80 to 100 °C at most (Earth's hottest month anywhere: 42). */
export const HEAT = { from: 45, most: 55 } as const;
export const held = (warmth: number, year: number) => {
  const from = Math.max(HEAT.from, year);
  return warmth <= from ? warmth : from + HEAT.most * (1 - Math.exp(-(warmth - from) / HEAT.most));
};
/**
 * A world with one face for ever to its sun (4.5): everything goes by how high its sun stands there, from 90° under it, 0 on its twilight ring, to -90
 * in the middle of its night, as the models of such worlds have it (some forty of them, sources.md S134 to S141). How much warmer it is under its sun
 * than in its night, °C: without a sea `dry` in no air, less as its air is thicker (`air` a bar at Earth's gravity: some 140 at 1 bar); with its sun
 * over a sea, `sea` where its mean is 0 °C, e times less each `vapour` degrees warmer (its vapour keeps its night warm), a little less as its air is
 * thicker, never over `most` of a dry one's. Its rain: one storm under its sun, narrower over land (`storm`: its cosine's power over the sea, and how
 * much more over land), next to nothing on the rest of its day and in its night (`day`, `night`, shares of its mean; `nightDry` on a dry world). Its
 * dry edge, what its sun can evaporate there instead of Köppen's, which counts on a turning world's: so much of it (`edge`: Köppen's own on Earth), at
 * least `least` m a year, the wind's; where its sun never comes nearer than `dark` degrees under its horizon, no plant grows, whatever its rain.
 */
export const LOCKED = { dry: 189, air: 0.35, sea: 37, vapour: 35, seaAir: 0.05, most: 0.65, storm: [7, 50], day: 0.05, night: 0.05, nightDry: 0.3, under: 50, edge: 0.4, least: 0.06, dark: -4 } as const;
/** The dry edge where no plant grows, m a year: over any rain. */
const BARREN = 20;
/** How far such a world goes from a sea's (0) to a dry one's (1), by how much of its day side is sea: a little sea is enough to even it out. */
const dryness = (daySea: number) => (1 - daySea) ** 3;
/** How far the rain belt follows the sun over the sea, degrees at most, and over a continent, of the tilt, at most so many degrees (4.7 pass 6
 * puts its rising air at 0.8 of the tilt, Earth's 19°; its rain peaks some 5° nearer the equator, Africa's under its front: 14°, the equator's
 * forests wet all year, the savannas beyond dry half of it). In Earth's year, under Earth's air: no further than its ground's warmth follows the sun
 * (`swingsIn`: hardly at all in a year of weeks), `whole` of the tilt at the most, and never past so much of its tropics' cell (`cell`: a fast
 * spinner's belt keeps by its equator). Its belts beyond its tropics, its storms', so much less far (`beyond`). */
export const FOLLOWS = { sea: 7, land: 0.6, whole: 0.8, most: 25, cell: 0.5, beyond: 0.45 };
/** Over the land, more rain under the belt than over the sea by so much, as wide as it is (a bell, degrees): the sea's air drawn in under it, a
 * monsoon. What the Earth's land gets there, month by month: some 2.3 m a year's worth, 2 in Africa, 3 in Asia. */
export const MONSOON = { more: 0.25, wide: 12 };
/**
 * The dry season (4.7 pass 6). The air that rises in the rain belt comes down again nearer the poles, and where it comes down nothing rains on the
 * land but what the sea's wind leaves on its coasts. It begins so far from the belt (`from`, wholly `whole`: shares of its tropics' cell, Earth's 13 and
 * 26°), whatever the month, and ends by the cell's own edge (`ends`: the latitude, Earth's 20 to 33°), which hardly moves. Of the two cells either side of the
 * belt, the one across the equator, its winter's, has nearly all of that air once the belt is a few degrees off (`lean`), its summer's none: dry
 * winters, wet summers. It takes so much of the rain (`dry`), less near the sea its wind comes from, half of that some `spent` km inland.
 */
export const SINKS = { dry: 0.95, from: 0.45, whole: 0.85, ends: [0.67, 1.1], lean: 6, spent: 250 } as const;
/** Its belts bend along their way, as its highlands and its gulfs have them: up to so many degrees nearer its equator or further, in swirls some
 * `swirls` km across with smaller ones on them. Nowhere does a desert end along a line of latitude. */
export const BENDS = { by: 16, swirls: 4000 };
/** The world's mean rain, m a year, at 15 °C with half its face sea or more (4.7 pass 6: some 2.5 % more a degree). And over its land, each season's by
 * its own warmth: so much more a degree over its year's (`season`), its warm air holding more water, its year's rain the same: the winters of a
 * continent's heart drier than its summers, as on Earth. Beyond its tropics, less so the nearer the sea to its west (`HIGHS.coast`), none on its coast:
 * what falls there that sea's storms bring, in winter. */
export const RAIN = { mean: 1, perDegree: 0.025, season: 0.03 };
/** How far the wind carries the sea's water over the land before it has lost half of it, km: over bare or dry land, over forest that breathes it
 * out again, under a warm wet rainforest's own convection (4.7 pass 6: some find no fall at all over the great forests; the Amazon's and the
 * Congo's interiors rain as the sea does); how much of the sea's rain is left however far, over dry land, under forests, under rainforests; next to
 * none where its belts leave it dry all year (`desert`: the Sahara's heart; from `DESERT`, its year's belt rain over the mean).
 * Forests where plants grow and its belts make it wet over the year (`WOODED`: its year's belt rain over the mean); rainforests where it is
 * also warm (`RAINFOREST`: that rain, its year's warmth, °C). */
export const CARRIED = { bare: 500, forest: 1500, rainforest: 3000, desert: 0.03, least: 0.2, forests: 0.45, rainforests: 0.6 };
export const DESERT = [0.95, 0.5] as const;
export const WOODED = [0.7, 1.2] as const;
export const RAINFOREST = { wet: [0.9, 1.4], warm: [18, 25] } as const;
/** How deep the dry belt at the tropics' edge cuts its rain, before its oceans' highs make one side drier and the other wetter (Earth's zonal
 * mean there some a third of its equator's). */
export const DRY_BELT = 0.35;
/**
 * The subtropical highs (4.7 pass 5), one over each ocean: its air sinking on its east and rising on its west, so its rain there more or less by
 * so much (a share: the ocean's east and the coasts beside it, continents' west coasts, drier; its west and continents' east coasts wetter); round
 * its tropics' edge less so many degrees, as wide (a bell), so many degrees nearer its pole in its summer (Earth's some 8°: a west coast's dry
 * summers, mediterranean, from the high, its winters' rain from the westerlies); an ocean's sides found within `ocean` km along its latitude (in `step` km), a coast's
 * sea within `coast` km.
 */
export const HIGHS = { by: 0.85, under: 4, wide: 9, follows: 8, ocean: 6000, step: 300, coast: 1200 };
/** The storms that pass draw water from any sea near, whichever way the wind blows: so much of the sea's rain on its coast, half of it lost in so
 * many km inland (4.7 pass 5: Boston and Beijing wetter than inland, their winds off the land). */
export const STORMS = { share: 0.7, half: 500 };
/** The rain belt's year lies towards the hemisphere with more land in its tropics and subtropics (within `within` degrees), so many degrees for
 * all of the band's area more on one side, at most `most` (4.7 pass 6: Earth's land, some a tenth more of the band north, some 1.5°, its rain's
 * centre's some 1.6° north; the Pacific's band, some 6°). */
export const OFFSET = { by: 30, most: 6, within: 35 };
/** The wind's sweep: its steps (km), how far it looks (km). */
export const SWEEP = { step: 150, far: 2400 };
/** A cold current's coast (upwelling): its sea this much colder, °C, its air's rain so much of the open sea's; within so far of its sea, km. */
export const UPWELLING = { colder: 5, rain: 0.3, near: 600 };
/** A continent's west coast under its storm belts milder by so much, °C, its westerlies bringing the ocean's warmth (4.7 pass 5: western Europe's,
 * some 4 °C over its latitude's); as far as its sea is near (`HIGHS.coast`), round its jets within so many degrees (a bell). */
export const MILD_WEST = { by: 4, wide: 15 };
/**
 * The oceans' gyres (4.7 pass 5), °C over their latitude's warmth: round some `subtropics` degrees past the tropics' edge the subtropical gyre's
 * western current warm and its eastern side cold (`warm` each way: the Gulf Stream, the Canary Current); round some `subpolar` degrees past its
 * last jet the subpolar gyre's warm drift reaching far towards the pole on the ocean's east and its cold current coming down its west (`drift` each
 * way: the Norwegian Sea some 8 °C over the Labrador Sea at 60°); each as wide as `wide` degrees (a bell), the drift's further on towards the pole (`on`: off Svalbard
 * the Atlantic's is open at 80° in summer, the pack off Greenland at 70°, 2026-12-13). What bends the sea ice's edge, and the
 * coasts beside them a share (`coasts`) within `HIGHS.coast`. An ocean's sides found within `ocean` km along its latitude. Its currents and fronts
 * meander (the Southern Ocean's, round Antarctica with no land to turn them, by its floor's ridges), so its sea some `meander` °C warmer or colder
 * in swirls some `meanders` km across: nowhere does its ice end along a line of latitude. Where each cell lies across its ocean smoothed over its
 * neighbours `smooth` times: its sides found in steps left stripes, and a thin chain of islands is no shore to its currents.
 */
export const GYRES = { warm: 3, drift: 7, subtropics: 8, subpolar: 8, wide: 8, on: 14, coasts: 0.5, ocean: 10000, meander: 8, meanders: 1500, smooth: 6 };
/** Tropical cyclones over seas this warm, °C, more than this far from the equator, degrees (4.7 pass 8). */
export const CYCLONES = { sea: 26.5, from: 5 };

export type ClimateFacts = {
  /** Each cell's middle; each its share of the sphere (any measure); its height over its sea, m; 1 where it is its ocean's (water.ts oceansOf: a
   * dry hollow under the sea's level is land). */
  ways: readonly V3[];
  areas: ArrayLike<number>;
  above: ArrayLike<number>;
  ocean: ArrayLike<number>;
  /** How fast its air cools with height, °C a km. */
  lapse: number;
  /** Its year's mean warmth at its sea by latitude (`zonalOf`). */
  zonal: (latitude: number) => number;
  /** The way to its sun, for a world with one face for ever to it (`LOCKED`): its latitudes are then how high its sun stands, degrees (-90 to 90). */
  sunward?: V3 | null;
  /** How long its year is, days (its orbit's, not the game's calendar's): none, Earth's. */
  year?: number;
  /** Its axis's tilt, degrees; its spin, hours a turn, and whether backwards; its size, Earth's radii; its air, bar; its sunlight, Earth's. */
  tilt: number;
  dayHours: number;
  retrograde: boolean;
  radius: number;
  pressure: number;
  insolation: number;
  /** Whether it has liquid water; whether plants grow on its land; the tropical cell's edge, degrees; its size, km; its seed. */
  liquid: boolean;
  plants: boolean;
  tropics: number;
  radiusKm: number;
  seed: number;
  /** Its orbit's eccentricity set by hand (the 3D planet viewer's, camera/tuning.ts); else its seed's (`orbitOf`). */
  eccentricity?: number;
  /** The cell the way (x, y, z) is in, of any length (globeMap.ts cellOf), for the wind's sweep. */
  cellAt: (x: number, y: number, z: number) => number;
  /** How much more rain its height brings, by its latitude (globeMap.ts rainUp). */
  rainUp: (over: number, latitude: number) => number;
  /** Each cell's neighbours, 8 a cell (-1: none; globeMap.ts neighboursOf): its oceans' currents smoothed over them (`GYRES`). */
  neighbours?: Int32Array;
  /** A smooth wandering the way d, -0.5 to 0.5, its swirls some km across (globeMap.ts noise3, its own salt), one more for each `other`: its currents'
   * meanders (`GYRES`), its rain belts' bends (`BENDS`). */
  wander?: (d: V3, km: number, other?: number) => number;
};

export type Climate = {
  /** Each cell's year's mean warmth at its height, °C; at each moment (`MOMENTS` a cell); half its year's swing, °C. */
  warmth: Float32Array;
  seasons: Float32Array;
  swing: Float32Array;
  /** How much warmer its warmest moment is than its year, °C (`CLIMATE`'s first). */
  summer: Float32Array;
  /** Its rain, m a year; at each moment, as a year's rate (`MOMENTS` a cell); the share of it in its summer half; Köppen's dry edge there, m a year. */
  rain: Float32Array;
  rains: Float32Array;
  summerShare: Float32Array;
  edge: Float32Array;
  /** What its sun and air could evaporate from wet ground, m a year (Priestley and Taylor), and its aridity, its rain over that (UNEP's). */
  pet: Float32Array;
  aridity: Float32Array;
  /** Its mean cloud, 0 to 1; how much a cold current's fog lies on it; how much its coast takes tropical cyclones. */
  cloud: Float32Array;
  fog: Float32Array;
  cyclones: Float32Array;
  /** Its class (`KOPPEN`, its index; `SEA` on the sea). */
  koppen: Uint8Array;
  /** What the graphics card reads of it (`CLIMATE` a cell). */
  cells: Float32Array;
  /** The world's: its mean rain, m a year; its contrast pole to equator, °C; its jets a hemisphere; how far its rain belt follows the sun over
   * land, degrees; its orbit's eccentricity and when it is nearest its sun (radians of its year from the northern summer). */
  meanRain: number;
  /** Where its rain belt lies over the year, degrees north (south under 0). */
  offset: number;
  /** Its rain by latitude alone over its year, before its land changes it, m a year. */
  bandAt: (latitude: number) => number;
  contrast: number;
  jets: number;
  follows: number;
  eccentricity: number;
  perihelion: number;
};

const RAD = Math.PI / 180;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const bell = (x: number, w: number) => Math.exp(-(x * x) / (2 * w * w));
const unit = (v: V3): V3 => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};

/** Its orbit's eccentricity (stream 2014: most under 0.05, a few up to 0.3), and when it is nearest its sun. */
export function orbitOf(seed: number): { eccentricity: number; perihelion: number } {
  const random = seededRandom(seed, 2014);
  const [a, b, c] = [random(), random(), random()];
  return { eccentricity: Math.round((a < 0.85 ? 0.05 * b : 0.05 + 0.25 * b * b) * 1000) / 1000, perihelion: c * 2 * Math.PI };
}

/** Where a world with one face for ever to its sun has it overhead (4.5; stream 2021): the way there from its middle, on its equator (its axis
 * upright: its tides stood it up). Its land is made knowing nothing of it. */
export function sunwardOf(seed: number): V3 {
  const a = seededRandom(seed, 2021)() * 2 * Math.PI;
  return [Math.sin(a), 0, Math.cos(a)];
}
/** How far east of there a place is, degrees, -180 to 180: its sun so far past its noon for good (environment.ts `day.locked`). */
export function pastNoon(d: V3, sunward: V3): number {
  const a = (Math.atan2(d[0], d[2]) - Math.atan2(sunward[0], sunward[2])) / RAD;
  return a - 360 * Math.round(a / 360);
}
/** The way its wind comes from at a place, along its ground (as long as its east and north shares): by its latitude's belts (`windFrom`), or on a
 * world locked to its sun, from its night. */
export function windAt(d: V3, f: { tropics: number; jets: number; retrograde: boolean; sunward: V3 | null }): V3 {
  if (f.sunward) {
    const up = d[0] * f.sunward[0] + d[1] * f.sunward[1] + d[2] * f.sunward[2];
    return unit([d[0] * up - f.sunward[0], d[1] * up - f.sunward[1], d[2] * up - f.sunward[2]]);
  }
  const [e, n] = windFrom(Math.asin(Math.max(-1, Math.min(1, d[1]))) / RAD, f.tropics, f.jets, f.retrograde);
  const east = unit([d[2], 0, -d[0]]);
  const north: V3 = [d[1] * east[2] - d[2] * east[1], d[2] * east[0] - d[0] * east[2], d[0] * east[1] - d[1] * east[0]];
  return [east[0] * e + north[0] * n, east[1] * e + north[1] * n, east[2] * e + north[2] * n];
}

/** A day's mean sunlight at a latitude when the sun's declination is so much, of the sunlight at its distance (radians; 4.7 pass 1). */
export function daylight(latitude: number, declination: number): number {
  const x = -Math.tan(latitude) * Math.tan(declination);
  const h0 = x >= 1 ? 0 : x <= -1 ? Math.PI : Math.acos(x);
  return Math.max(0, (h0 * Math.sin(latitude) * Math.sin(declination) + Math.cos(latitude) * Math.cos(declination) * Math.sin(h0)) / Math.PI);
}

/** What its rain's season adds to Köppen's dry edge, m a year (4.8): none where 70 % of it falls in winter, 0.28 where 70 % falls in summer, in
 * between by its share (Köppen's steps, smoothed). */
export const seasonTerm = (summerShare: number) => 0.14 * (1 + Math.max(-1, Math.min(1, (summerShare - 0.5) / 0.2)));
/** Köppen's dry edge, m a year (4.8): `20 T` mm, more where its rain falls in summer. Under half of it a desert, under it a steppe. */
export const edgeOf = (warmth: number, term: number) => Math.max(0.02, 0.02 * warmth + term);
/** Its driest month's rain over which it is wet all year, mm (Köppen's A: 60, or less the more its year brings: a monsoon's). */
export const wetEnough = (yearMm: number) => Math.min(60, 100 - yearMm / 25);

/** What the sun and air could evaporate from wet ground, m a year (Priestley and Taylor, 4.7 pass 7): `net` the sunlight it keeps less what it
 * radiates, W/m²; at so warm (°C) under so much air (bar). */
export function priestleyTaylor(net: number, warmth: number, pressure: number): number {
  if (net <= 0 || warmth < -30) return 0;
  const es = 0.6108 * Math.exp((17.27 * warmth) / (warmth + 237.3));
  const delta = (4098 * es) / (warmth + 237.3) ** 2;
  const gamma = 0.000665 * 101.3 * Math.max(0.01, pressure);
  return (1.26 * (delta / (delta + gamma)) * ((net * 0.0864) / 2.45) * 365) / 1000;
}

/** Its class from its warmth at each moment (°C), its rain at each moment (m a year), which moment is its summer (4.8); `edgeHere`: its dry edge (m a year)
 * where it is not Köppen's (a world locked to its sun: `LOCKED`). */
export function koppenOf(seasons: ArrayLike<number>, rains: ArrayLike<number>, summer: number, edgeHere?: number): Koppen {
  const [ts, rs] = [Array.from(seasons), Array.from(rains)];
  const [warmest, coldest] = [Math.max(...ts), Math.min(...ts)];
  const mean = ts.reduce((s, v) => s + v, 0) / ts.length;
  const year = rs.reduce((s, v) => s + v, 0) / rs.length;
  if (warmest < 10) return warmest > 0 ? 'ET' : 'EF';
  const share = year > 0 ? (rs[summer]! + 0.5 * (rs[(summer + 1) % 4]! + rs[(summer + 3) % 4]!)) / (4 * year) : 0.5;
  const edge = edgeHere ?? edgeOf(mean, seasonTerm(share));
  if (year < edge) return year < edge / 2 ? (mean >= 18 ? 'BWh' : 'BWk') : mean >= 18 ? 'BSh' : 'BSk';
  // (A moment's rain as a month's, mm.)
  const month = (r: number) => (r * 1000) / 12;
  if (coldest >= 18) {
    const driest = month(Math.min(...rs));
    return driest >= 60 ? 'Af' : driest >= wetEnough(year * 1000) ? 'Am' : 'Aw';
  }
  const [inSummer, inWinter] = [rains[summer]!, rains[(summer + 2) % 4]!];
  const dry = month(inSummer) < 40 && inSummer < inWinter / 3 ? 's' : inWinter < inSummer / 10 ? 'w' : 'f';
  if (coldest > -3) return dry === 's' ? 'Cs' : dry === 'w' ? 'Cw' : warmest >= 22 ? 'Cfa' : 'Cfb';
  return warmest >= 17 ? 'Db' : 'Dc';
}

/**
 * How far apart its equator and its poles are, by how warm the world is, °C (4.9): so much less a degree over the Earth's mean, more a degree under it, within bounds. Its
 * poles so warm and cool some 1.7 times as fast as the world does: the Earth's twice as fast in its last ice age, 6 °C colder; its contrast a third less at least in the
 * early Eocene, some 14 °C warmer, when nothing was frozen at its poles. Its snow, its ice and its vapour make it so: a world without water keeps its air's. `held`: never
 * over so many °C in all.
 */
export const CONTRAST = { earth: 15, perDegree: 0.025, least: 0.5, most: 1.4, held: 90 } as const;
export const contrastBy = (mean: number) => Math.min(CONTRAST.most, Math.max(CONTRAST.least, 1 - CONTRAST.perDegree * (mean - CONTRAST.earth)));

/** Its year's mean warmth at its sea's level by latitude (4.7 pass 3): its contrast pole to equator by its air (environment.ts gateTemperature has it),
 * times its spin's, less as its sea carries heat, as Earth's is to Earth's, and where it has liquid water (`wet`) by how warm it is (`contrastBy`); and its
 * eccentric orbit's warmer year. From the world's mean (°C). */
export function zonalOf(f: { mean: number; warmthAt: (latitude: number) => number; dayHours: number; seaShare: number; seed: number; eccentricity?: number; wet?: boolean }): (latitude: number) => number {
  const spin = (EARTH_DAY / Math.max(0.1, f.dayHours)) ** 0.15;
  const made = Math.min(1.5, Math.max(0.1, (spin * (1 - 0.2 * f.seaShare)) / (1 - 0.2 * EARTH_SEA))) * (f.wet === false ? 1 : contrastBy(f.mean));
  const scale = Math.min(made, CONTRAST.held / Math.max(1, Math.abs(f.warmthAt(0) - f.warmthAt(90))));
  const e = f.eccentricity ?? orbitOf(f.seed).eccentricity;
  const warmer = (f.mean + 273.15) * ((1 - e * e) ** -0.125 - 1);
  return (latitude) => f.mean + warmer + (f.warmthAt(latitude) - f.mean) * scale;
}

/** Its year's mean warmth at its sea by how high its sun stands, for a world with one face for ever to it (4.5; degrees, -90 to 90), `LOCKED`: its
 * world's own mean kept; `air`, its air's pressure over its gravity, Earth's 1; `daySea`, how much of its day side is sea. */
export function lockedOf(f: { mean: number; air: number; daySea: number }): (height: number) => number {
  const d = dryness(f.daySea);
  const dry = LOCKED.dry / (1 + LOCKED.air * f.air);
  const sea = Math.min(LOCKED.most * dry, (LOCKED.sea * Math.exp(-f.mean / LOCKED.vapour)) / (1 + LOCKED.seaAir * f.air));
  const apart = sea + (dry - sea) * d;
  // (It rises more slowly than its light, more so over a sea, under its clouds; its sun's disc and its air light it a little past its edge.)
  const k = 0.8 - 0.3 * d;
  return (height) => {
    const m = Math.max(0, (Math.sin(height * RAD) + 0.03) / 1.03);
    return f.mean + apart * (m * (1 + k * (1 - m)) - (0.2575 + 0.0858 * k));
  };
}
/** And its rain, as shares of its mean: `under`, how much land lies under its sun (within `LOCKED.under` degrees of it). */
export function lockedRain(under: number, daySea: number): (height: number) => number {
  const n = LOCKED.storm[0] + LOCKED.storm[1] * under ** 3;
  const night = LOCKED.night + (LOCKED.nightDry - LOCKED.night) * dryness(daySea);
  return (height) => {
    const up = Math.max(0, Math.sin(height * RAD));
    return (1 - LOCKED.day - night) * 2 * (n + 1) * up ** n + 4 * LOCKED.day * up + night;
  };
}
/** How much of a world's day side is sea, and how much of what lies under its sun is land, 0 to 1. */
export function daySide(ways: readonly V3[], areas: ArrayLike<number>, sea: (c: number) => boolean, sunward: V3): { daySea: number; under: number } {
  let [day, wet, near, land] = [0, 0, 0, 0];
  const close = Math.cos(LOCKED.under * RAD);
  ways.forEach((d, c) => {
    const up = d[0] * sunward[0] + d[1] * sunward[1] + d[2] * sunward[2];
    if (up <= 0) return;
    day += areas[c]!;
    if (sea(c)) wet += areas[c]!;
    if (up < close) return;
    near += areas[c]!;
    if (!sea(c)) land += areas[c]!;
  });
  return { daySea: wet / Math.max(1e-9, day), under: land / Math.max(1e-9, near) };
}

/**
 * The edge of its tropics' cell, degrees from its equator (4.3, 4.7 pass 4): Earth's 30, wider the slower it spins and the smaller it is, held between
 * 12 and 90: a slow spinner's one cell reaches its poles. (A day of 24 hours its 30 degrees, as the map has had it from the start.)
 */
export const tropicsOf = (dayHours: number, radius: number) => Math.min(90, Math.max(12, (30 * Math.sqrt(dayHours / 24)) / Math.sqrt(radius)));
/** Its jets' latitudes, each hemisphere (4.7 pass 4: one on Earth, at some 52°; more on a fast spinner, banded between its tropics and its poles). */
export const jetsOf = (tropics: number, jets: number) => Array.from({ length: jets }, (_, j) => tropics + ((j + 0.5) * (85 - tropics) * 0.8) / jets);
/** How many jets a hemisphere has: none in one great cell (its tropics reaching 70°), else as its spin and size make them (4.7 pass 4). */
export const jetCount = (tropics: number, dayHours: number, radius: number) =>
  tropics >= 70 ? 0 : Math.max(1, Math.round(Math.sqrt((EARTH_DAY / Math.max(0.1, dayHours)) * radius)));
/** Which way its wind comes from at a latitude counted from its rain belt, as an east and a north share: the trades from the east (and from the
 * pole's side) in the tropical cell, the westerlies under its jets, the polar easterlies beyond; all reversed on a backwards spinner (4.7 pass 4). */
export function windFrom(band: number, tropics: number, jets: number, retrograde: boolean): [number, number] {
  const a = Math.abs(band);
  const sign = retrograde ? -1 : 1;
  const pole = Math.sign(band) || 1;
  if (a < tropics || jets === 0) return [0.85 * sign, 0.45 * pole];
  if (a > jetsOf(tropics, jets).at(-1)! + 10) return [0.85 * sign, 0.3 * pole];
  return [-0.95 * sign, -0.3 * pole];
}

/** How far one wind gives way to the next, degrees either side of where they meet. */
export const EASED = 4;
/** Its winds at a latitude counted from its rain belt, as `windFrom` has them, eased where one gives way to the next (`EASED`), so that nothing
 * they bring changes along a line of latitude: each a share, its east and north. */
export function windsAt(band: number, tropics: number, jets: number, retrograde: boolean): [number, number, number][] {
  const a = Math.abs(band);
  const pole = Math.sign(band) || 1;
  if (jets > 0)
    for (const edge of [tropics, jetsOf(tropics, jets).at(-1)! + 10])
      if (Math.abs(a - edge) < EASED) {
        const t = smooth(edge - EASED, edge + EASED, a);
        return [
          [1 - t, ...windFrom(pole * (edge - EASED - 0.01), tropics, jets, retrograde)],
          [t, ...windFrom(pole * (edge + EASED + 0.01), tropics, jets, retrograde)],
        ];
      }
  return [[1, ...windFrom(band, tropics, jets, retrograde)]];
}

/** Its rain's bands by latitude from its rain belt (4.3, with pass 4's jets): a peak under the belt and under each jet, a dry band where the
 * tropical cell sinks and between its jets, little at its poles; in shares of its mean before they are averaged. */
export function bandsOf(tropics: number, jets: number): (band: number, latitude: number) => number {
  const peaks = jetsOf(tropics, jets);
  const k = Math.sqrt(Math.max(1, jets));
  return (band, latitude) => {
    const a = Math.abs(band);
    let v = 2.4 * bell(band, 12) + 0.55;
    for (const p of peaks) v += (1.25 * bell(a - p, 16 / k)) / k;
    v *= 1 - DRY_BELT * bell(a - tropics + 3, 9);
    for (let j = 1; j < peaks.length; j++) v *= 1 - 0.5 * bell(a - (peaks[j - 1]! + peaks[j]!) / 2, 6);
    return v * (1 - 0.65 * smooth(62, 85, Math.abs(latitude)));
  };
}

/** How many times its belts' rain the land gets where it lies, with the rain belt so far north (`belt`, degrees), its sea so far upwind (km): more under
 * the belt (`MONSOON`), hardly any where the air comes down (`SINKS`). */
export function onLand(latitude: number, belt: number, upwind: number, tropics: number): number {
  const off = latitude - belt;
  const far = Math.abs(off);
  const cell = 0.5 - 0.5 * Math.sign(off) * Math.max(-1, Math.min(1, belt / SINKS.lean));
  const sinks = cell * smooth(SINKS.from * tropics, SINKS.whole * tropics, far) * (1 - smooth(SINKS.ends[0] * tropics, SINKS.ends[1] * tropics, Math.abs(latitude)));
  return (1 - SINKS.dry * sinks * (1 - 0.5 ** (upwind / SINKS.spent))) * (1 + MONSOON.more * bell(off, MONSOON.wide));
}

/** The climate map (4.7): its passes over every cell. */
export function climateOf(f: ClimateFacts): Climate {
  const n = f.ways.length;
  const { eccentricity: drawn, perihelion } = orbitOf(f.seed);
  const e = f.eccentricity ?? drawn;
  // (Its latitudes: from its spin's poles; on a world locked to its sun, how high that stands: `LOCKED`.)
  const sunward = f.sunward ?? null;
  const axis: V3 = sunward ?? [0, 1, 0];
  const lats = Float32Array.from(f.ways, (d) => Math.asin(Math.max(-1, Math.min(1, d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2]))) / RAD);
  const land = (c: number) => !f.ocean[c];
  let [sea, all] = [0, 0];
  for (let c = 0; c < n; c++) {
    all += f.areas[c]!;
    if (!land(c)) sea += f.areas[c]!;
  }
  const seaShare = sea / all;
  // Pass 1, sunlight: each moment's declination and distance from its sun; the year's mean by latitude.
  const declinations = Array.from({ length: MOMENTS }, (_, k) => f.tilt * RAD * Math.cos((k * Math.PI) / 2));
  const nearer = Array.from({ length: MOMENTS }, (_, k) => ((1 + e * Math.cos((k * Math.PI) / 2 - perihelion)) / (1 - e * e)) ** 2);
  const S = SOLAR * f.insolation;
  const suns = new Float32Array(n * MOMENTS);
  const yearSuns = new Float32Array(n);
  for (let c = 0; c < n; c++) {
    const still = Math.max(0, Math.sin(lats[c]! * RAD));
    for (let k = 0; k < MOMENTS; k++) suns[c * MOMENTS + k] = S * (sunward ? still : daylight(lats[c]! * RAD, declinations[k]!)) * nearer[k]!;
    yearSuns[c] = (suns[c * MOMENTS]! + suns[c * MOMENTS + 1]! + suns[c * MOMENTS + 2]! + suns[c * MOMENTS + 3]!) / MOMENTS;
  }
  // Pass 4, winds and belts: the tropical cell's edge; its jets, more on a fast spinner or a big world.
  // (A locked world's: no jet, no belt, a storm under its sun.)
  const jets = sunward ? 0 : jetCount(f.tropics, f.dayHours, f.radius);
  const facing = sunward && daySide(f.ways, f.areas, (c) => f.ocean[c] === 1, sunward);
  const storm = facing && lockedRain(facing.under, facing.daySea);
  const bands = storm ? (_band: number, height: number) => storm(height) : bandsOf(f.tropics, jets);
  let bandMean = 0;
  for (let k = 0; k < 180; k++) {
    const lat = -89.5 + k;
    bandMean += (bands(lat, lat) * Math.cos(lat * RAD)) / 114.59;
  }
  // How much its seasons answer its sun, by how long its year is and under how much air (`swingsIn`; pass 3), over Earth's.
  const days = f.year ?? EARTH_YEAR;
  const thick = (1 + 0.35 * f.pressure) / 1.35;
  const answered = (earths: number) => swingsIn(earths, days)[0] / earths / thick;
  // The rain belt follows the sun, as far as its ground's warmth does (`FOLLOWS`): over the sea a little, over a continent up to `FOLLOWS.land` of the
  // tilt; the belts beyond the tropics (its jets, its storm tracks) a third as far. Over the year it lies towards the hemisphere with more land near its equator.
  const follows = Math.min(f.tilt * Math.min(FOLLOWS.whole, FOLLOWS.land * answered(SWINGS.coast * SWINGS.inland)), FOLLOWS.most, FOLLOWS.cell * f.tropics);
  const atSea = Math.min(FOLLOWS.sea * answered(SWINGS.sea), f.tilt, follows);
  let [landNorth, landSouth, band] = [0, 0, 0];
  for (let c = 0; c < n; c++) {
    if (Math.abs(lats[c]!) >= OFFSET.within) continue;
    band += f.areas[c]!;
    if (land(c)) lats[c]! > 0 ? (landNorth += f.areas[c]!) : (landSouth += f.areas[c]!);
  }
  // (By how much more land one side has, over the whole band: one island moves nothing.)
  const offset = band > 0 && !sunward ? Math.max(-OFFSET.most, Math.min(OFFSET.most, (OFFSET.by * (landNorth - landSouth)) / band)) : 0;
  // (Each place's latitude as its rain's belts have it, which bend along their way: `BENDS`. A locked world's lie round its sun.)
  const bent = Float32Array.from(lats, (lat, c) => (f.wander && !sunward ? Math.max(-90, Math.min(90, lat + 2 * BENDS.by * f.wander(f.ways[c]!, BENDS.swirls, 1))) : lat));
  const beltAt = (c: number, k: number) => {
    const s = f.tilt > 0.01 ? Math.sin(declinations[k]!) / Math.sin(f.tilt * RAD) : 0;
    return (offset + s * (land(c) ? follows : atSea)) * (1 - FOLLOWS.beyond * smooth(f.tropics - 10, f.tropics + 10, Math.abs(bent[c]!)));
  };
  // The wind's sweep inland, back the way it comes from: how far its sea is (km; past its reach if none), how much what it crosses rises over the
  // cell's ground (m), how much its first step climbs (m). Each cell's sweeps are kept by their way.
  // (East and north round its axis: on a locked world, round its sun and towards it.)
  const east = f.ways.map((d): V3 => {
    const a: V3 = [axis[1] * d[2] - axis[2] * d[1], axis[2] * d[0] - axis[0] * d[2], axis[0] * d[1] - axis[1] * d[0]];
    return Math.hypot(a[0], a[1], a[2]) < 1e-9 ? (sunward ? [0, 1, 0] : [1, 0, 0]) : unit(a);
  });
  const north = f.ways.map((d, c): V3 => {
    const e2 = east[c]!;
    return [d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0]];
  });
  type Swept = { far: number; rise: number; climb: number; hit: number; key: number };
  // (Each cell's own few, looked through: one map of them all, its keys too big for small numbers, was much of the climate's time.)
  const kept: Swept[][] = new Array(n);
  const sweep = (c: number, de: number, dn: number, reach = SWEEP.far): Swept => {
    // (Its way to a tenth of a degree: winds a few degrees apart never share a sweep.)
    const key = Math.round((Math.atan2(dn, de) / Math.PI + 1) * 1800) * 64 + Math.min(63, Math.round(reach / SWEEP.step));
    const mine = (kept[c] ??= []);
    for (let i = 0; i < mine.length; i++) if (mine[i]!.key === key) return mine[i]!;
    const [d, e2, n2] = [f.ways[c]!, east[c]!, north[c]!];
    const l = Math.hypot(de, dn) || 1;
    const h = Math.max(0, f.above[c]!);
    let [rise, climb, far, hit] = [0, 0, reach + SWEEP.step, -1];
    for (let km = SWEEP.step; km <= reach; km += SWEEP.step) {
      const r = km / f.radiusKm / l;
      const there = f.cellAt(d[0] + (e2[0] * de + n2[0] * dn) * r, d[1] + (e2[1] * de + n2[1] * dn) * r, d[2] + (e2[2] * de + n2[2] * dn) * r);
      const g = Math.max(0, f.above[there]!);
      if (km === SWEEP.step) climb = h - g;
      if (f.ocean[there]) {
        [far, hit] = [km, there];
        break;
      }
      rise = Math.max(rise, g - h);
    }
    const out = { far, rise, climb, hit, key };
    mine.push(out);
    return out;
  };
  // Pass 5, the sea's currents by coast side: a continent's west coast in the subtropics cold (upwelling, fog, little rain), its east coast in the
  // tropics warm (forward spin: the ocean's east is a continent's west; backwards, the other way). And the subtropical highs over its oceans (`HIGHS`):
  // where each place lies across its ocean, or which side of its continent its sea is: -1 the high's dry east, 1 its wet west.
  const fog = new Float32Array(n);
  const warmCoast = new Float32Array(n);
  const flank = new Float32Array(n);
  const side = f.retrograde ? -1 : 1;
  const near = (km: number) => 1 - smooth(SWEEP.step, HIGHS.coast, km);
  // (And how much the storms that pass draw from the seas near it, each of its four ways, less what rises between: a range's lee keeps its shadow;
  // how mild its west coasts are under its storm belts; how much of their rain is those storms', 1 on a coast beyond its tropics, its sea to its west.)
  const storms = new Float32Array(n);
  const mild = new Float32Array(n);
  const stormy = new Float32Array(n);
  const jetAt = jets ? jetsOf(f.tropics, jets) : [];
  for (let c = 0; c < n; c++) {
    if (!land(c)) continue;
    for (const [de, dn] of [[-1, 0], [1, 0], [0, 1], [0, -1]] as const) {
      const s = sweep(c, de, dn, HIGHS.coast);
      const drawn = (STORMS.share * 0.5 ** (s.far / STORMS.half) * (1 - smooth(0.75 * HIGHS.coast, HIGHS.coast, s.far))) / (1 + Math.max(0, s.rise) / 1200);
      storms[c] = Math.max(storms[c]!, drawn);
    }
    const a = Math.abs(lats[c]!);
    const west = near(sweep(c, -side, 0, HIGHS.coast).far);
    mild[c] = MILD_WEST.by * west * Math.max(0, ...jetAt.map((j) => bell(a - j, MILD_WEST.wide)));
    stormy[c] = jets ? west * smooth(f.tropics - 8, f.tropics + 2, a) : 0;
  }
  // (Its highs and its currents need its spin's turning: none in one great cell, a slow spinner's.)
  const turning = 1 - smooth(50, 70, f.tropics);
  /** How far land lies that way along its latitude from a cell of its ocean, km (past `HIGHS.ocean` if none): along the parallel itself, not a
   * great circle, which would drift towards the equator. */
  // (Each latitude's ring once, every quarter of a degree: its places every `HIGHS.step` km round it, and how far land lies from each, east and
  // west; each of its cells read off the nearest. Each cell walking its own way, two million steps, was most of the climate's time.)
  const rings = new Map<number, { east: Float32Array; west: Float32Array; n: number; step: number }>();
  const ringOf = (row: number) => {
    let ring = rings.get(row);
    if (ring) return ring;
    const lat = (row / 4 - 90) * RAD;
    const [y, cos] = [Math.sin(lat), Math.max(0.05, Math.cos(lat))];
    const n = Math.max(8, Math.floor((2 * Math.PI * f.radiusKm * cos) / HIGHS.step));
    const step = (2 * Math.PI * f.radiusKm * cos) / n;
    const land = Array.from({ length: n }, (_, i) => !f.ocean[f.cellAt(cos * Math.sin((i * 2 * Math.PI) / n), y, cos * Math.cos((i * 2 * Math.PI) / n))]);
    const [east, west] = [new Float32Array(n).fill(Infinity), new Float32Array(n).fill(Infinity)];
    // (Round it twice, so that what is past its seam counts.)
    let last = -Infinity;
    for (let k = 2 * n - 1; k >= 0; k--) {
      const i = k % n;
      if (k < n) east[i] = Number.isFinite(last) ? (last - k) * step : Infinity;
      if (land[i]) last = k;
    }
    last = Infinity;
    for (let k = 0; k < 2 * n; k++) {
      const i = k % n;
      if (k >= n) west[i] = Number.isFinite(last) ? (k - last) * step : Infinity;
      if (land[i]) last = k;
    }
    rings.set(row, (ring = { east, west, n, step }));
    return ring;
  };
  const toLand = (c: number, way: number, reach = HIGHS.ocean) => {
    const d = f.ways[c]!;
    const ring = ringOf(Math.round((Math.asin(Math.max(-1, Math.min(1, d[1]))) / RAD + 90) * 4));
    const i = (((Math.round(Math.atan2(d[0], d[2]) / ((2 * Math.PI) / ring.n)) % ring.n) + ring.n) % ring.n);
    const km = (way > 0 ? ring.east : ring.west)[i]!;
    return km <= reach ? km : reach + HIGHS.step;
  };
  // (Its oceans first: where each of their cells lies across its ocean. The ocean's west, far from the land to its east, wet; its east, by that
  // land, dry; an ocean with no land round it along its latitude, neither. Then its coasts, each the side of the ocean its sea is: an east coast
  // the west of the ocean beside it, an island the side of its ocean it lies in, a narrow gulf's shores its gulf's.)
  const inBand = (c: number) => f.liquid && turning > 0 && Math.abs(lats[c]!) <= f.tropics + 3 * HIGHS.wide;
  // (The same across every ocean, for its gyres' currents: +1 its west, -1 its east, 0 with no land round it along its latitude.)
  const across = new Float32Array(n);
  for (let c = 0; c < n; c++) {
    if (land(c) || !f.liquid || turning <= 0 || Math.abs(lats[c]!) > 82) continue;
    if (inBand(c)) {
      const [west, eastward] = [toLand(c, -side), toLand(c, side)];
      if (west <= HIGHS.ocean || eastward <= HIGHS.ocean) flank[c] = 1 - 2 * smooth(0.2, 0.8, west / (west + eastward));
    }
    const [west, eastward] = [toLand(c, -side, GYRES.ocean), toLand(c, side, GYRES.ocean)];
    if (west <= GYRES.ocean || eastward <= GYRES.ocean) across[c] = 1 - 2 * smooth(0.2, 0.8, west / (west + eastward));
  }
  if (f.neighbours)
    for (let pass = 0; pass < GYRES.smooth; pass++) {
      const was = across.slice();
      for (let c = 0; c < n; c++) {
        if (land(c)) continue;
        let [sum, count] = [was[c]!, 1];
        for (let j = 0; j < 8; j++) {
          const o = f.neighbours[c * 8 + j]!;
          if (o >= 0 && !land(o)) [sum, count] = [sum + was[o]!, count + 1];
        }
        across[c] = sum / count;
      }
    }
  // Its gyres' currents: how much warmer or colder each cell of its oceans is than its latitude, and the coasts beside them a share.
  const gyres = new Float32Array(n);
  const subpolar = (jetAt.at(-1) ?? f.tropics) + GYRES.subpolar;
  for (let c = 0; c < n; c++) {
    if (land(c) || !f.liquid) continue;
    const a = Math.abs(lats[c]!);
    gyres[c] = turning * across[c]! * (GYRES.warm * bell(a - (f.tropics + GYRES.subtropics), GYRES.wide) - GYRES.drift * bell(a - subpolar, a > subpolar ? GYRES.on : GYRES.wide));
    // (Its meanders: away from the equator, where its currents and fronts swirl.)
    if (f.wander) gyres[c] = gyres[c]! + 2 * GYRES.meander * f.wander(f.ways[c]!, GYRES.meanders) * (sunward ? 1 : smooth(15, 35, a));
  }
  // (A continent's east coast takes a share of its ocean's west beside it: a cold current's chill, a warm one's warmth. Its west coasts have the
  // westerlies' mildness already, MILD_WEST.)
  for (let c = 0; c < n; c++) {
    if (!land(c) || !f.liquid || turning <= 0) continue;
    const east = sweep(c, side, 0, HIGHS.coast);
    if (east.hit >= 0 && across[east.hit]) gyres[c] = GYRES.coasts * near(east.far) * gyres[east.hit]!;
  }
  for (let c = 0; c < n; c++) {
    if (!land(c) || !inBand(c)) continue;
    const a = Math.abs(lats[c]!);
    const [seaWest, seaEast] = [sweep(c, -side, 0, HIGHS.coast), sweep(c, side, 0, HIGHS.coast)];
    const [w, e] = [near(seaWest.far), near(seaEast.far)];
    if (w + e > 0) flank[c] = (w * (seaWest.hit >= 0 ? flank[seaWest.hit]! : 0) + e * (seaEast.hit >= 0 ? flank[seaEast.hit]! : 0)) / Math.max(1, w + e);
    const cold = smooth(f.tropics - 15, f.tropics - 8, a) * (1 - smooth(f.tropics, f.tropics + 6, a));
    fog[c] = turning * Math.max(0, 1 - seaWest.far / UPWELLING.near) * cold;
    warmCoast[c] = turning * Math.max(0, 1 - seaEast.far / UPWELLING.near) * (1 - smooth(f.tropics, f.tropics + 8, a));
  }
  /** How much its ocean's high makes a place's rain at a moment more or less, the high nearer its pole in its summer. */
  const highs = (c: number, k: number) => {
    const s = f.tilt > 0.01 ? Math.sin(declinations[k]!) / Math.sin(f.tilt * RAD) : 0;
    const lat = bent[c]!;
    const centre = f.tropics - HIGHS.under + HIGHS.follows * Math.min(1, f.tilt / 23.44) * s * (Math.sign(lat) || 1);
    return 1 + HIGHS.by * turning * flank[c]! * bell(Math.abs(lat) - centre, HIGHS.wide);
  };
  // Pass 6's mean: by its warmth and its open water (4.7: Earth's 1,000 mm), none without liquid.
  let meanT = 0;
  const zonal = Float32Array.from(lats, (lat) => f.zonal(lat));
  for (let c = 0; c < n; c++) meanT += f.areas[c]! * zonal[c]!;
  meanT /= all;
  // (On a world locked to its sun, what its day side's sea gives its air: land under its sun dries it out, by its square.)
  const open = facing ? facing.daySea ** 2 : Math.min(1, seaShare / 0.5) ** 0.5;
  const meanRain = f.liquid ? RAIN.mean * Math.exp(RAIN.perDegree * (meanT - 15)) * open : 0;
  // Pass 3 and 6 at each moment: warmth by its sunlight, its height, its windward sea's distance and its currents; rain by its bands, carried
  // from the sea, lost over the land and its ranges, more where it climbs.
  const seasons = new Float32Array(n * MOMENTS);
  const rains = new Float32Array(n * MOMENTS);
  const base = new Float32Array(n);
  // (Its windward sea at each moment; how continental it is, by how far that sea is over the year. Between the equator and its rain belt drawn over
  // the land in its summer, the trades of the other hemisphere come across the equator turned from the west: a monsoon.)
  const swept = Array.from({ length: n * MOMENTS }, (_, ck) => {
    const [c, k] = [Math.floor(ck / MOMENTS), ck % MOMENTS];
    const out = { far: 0, rise: 0, climb: 0 };
    const [lat, band] = [lats[c]!, bent[c]! - beltAt(c, k)];
    const monsoon: [number, number, number][] = [[1, -0.85 * side, -0.45 * Math.sign(lat)]];
    // (On a locked world the air flows along the ground from its night to the storm under its sun.)
    const still: [number, number, number][] = [[1, 0, -1]];
    if (land(c))
      for (const [w, de, dn] of sunward ? still : lat * band < 0 && Math.abs(lat) > 2 ? monsoon : windsAt(band, f.tropics, jets, f.retrograde)) {
        const s = sweep(c, de, dn);
        [out.far, out.rise, out.climb] = [out.far + w * s.far, out.rise + w * s.rise, out.climb + w * s.climb];
      }
    return out;
  });
  const inland = Float32Array.from({ length: n }, (_, c) => {
    let sum = 0;
    for (let k = 0; k < MOMENTS; k++) sum += swept[c * MOMENTS + k]!.far;
    return smooth(0, SWINGS.far, sum / MOMENTS);
  });
  // What its belts and its ocean's high bring each place at each moment, over the world's mean: over the land, wet and dry seasons (`onLand`). And over
  // the year: forests, and the rain they breathe out again, stand by that, through its dry seasons.
  const belts = new Float64Array(n * MOMENTS);
  const yearBelt = new Float32Array(n);
  for (let c = 0; c < n; c++) {
    let sum = 0;
    for (let k = 0; k < MOMENTS; k++) {
      const [lat, belt] = [bent[c]!, beltAt(c, k)];
      const v = (bands(lat - belt, lat) / bandMean) * highs(c, k) * (land(c) && !sunward ? onLand(lat, belt, swept[c * MOMENTS + k]!.far, f.tropics) : 1);
      belts[c * MOMENTS + k] = v;
      sum += v;
    }
    yearBelt[c] = sum / MOMENTS;
  }
  // (How much each place swings, by how long its year is (`swingsIn`): its sunlight's year as two waves, one a year, its summer and its winter, and one
  // twice a year, a leaning world's low latitudes warm at both equinoxes; each answered by its own length.)
  const [once, twice, waves] = [new Float32Array(n), new Float32Array(n), new Float32Array(n)];
  // (Its year where it lies: its latitude's, cooler as it is high, its currents' and its coasts'; its sea's own, `SEAS`.)
  const years = new Float32Array(n);
  const water = (c: number) => !land(c) && f.liquid && !sunward;
  for (let c = 0; c < n; c++) {
    const along = water(c) ? meanT + SEAS.even * (zonal[c]! - meanT) : zonal[c]!;
    const drawn = water(c) && gyres[c]! < 0 ? gyres[c]! * (1 - SEAS.chill[0] * smooth(SEAS.chill[1], SEAS.chill[2], along)) : gyres[c]!;
    years[c] = along - (f.lapse * Math.max(0, f.above[c]!)) / 1000 - UPWELLING.colder * fog[c]! + warmCoast[c]! + mild[c]! + drawn;
    const earths = land(c) ? SWINGS.coast * (1 + (SWINGS.inland - 1) * inland[c]!) : SWINGS.sea + (water(c) ? icy(years[c]!) * (SEAS.swings * SWINGS.coast - SWINGS.sea) : 0);
    const [one, two] = swingsIn(earths, days);
    [once[c], twice[c]] = [one / thick, two / thick];
    waves[c] = (suns[c * MOMENTS]! + suns[c * MOMENTS + 2]! - suns[c * MOMENTS + 1]! - suns[c * MOMENTS + 3]!) / 4;
  }
  // (How much a sea's ice swings there, over its year: as a coast in so long a year.)
  const [iceOnce, iceTwice] = swingsIn(SEAS.swings * SWINGS.coast, days).map((v) => v / thick) as [number, number];
  const iceSwing = (at: (k: number, one: number, two: number) => number) => {
    let most = 0;
    for (let k = 0; k < MOMENTS; k++) most = Math.max(most, at(k, iceOnce, iceTwice));
    return most;
  };
  // (How much of its year's rain falls in each season by its own warmth, over the land: `RAIN.season`.)
  const warmer = new Float64Array(MOMENTS);
  for (let c = 0; c < n; c++) {
    const lat = lats[c]!;
    const h = Math.max(0, f.above[c]!);
    const year = years[c]!;
    const at = (k: number, one: number, two: number) => {
      const wave = k % 2 ? -waves[c]! : waves[c]!;
      return one * (suns[c * MOMENTS + k]! - yearSuns[c]! - wave) + two * wave;
    };
    // (A sea that freezes: its summers no warmer than its ice lets them be.)
    const thaws = water(c) && icy(year) > 0 ? thawed(year, iceSwing(at)) : Infinity;
    for (let k = 0; k < MOMENTS; k++) {
      seasons[c * MOMENTS + k] = Math.min(thaws, held(year + at(k, once[c]!, twice[c]!), year));
      warmer[k] = land(c) && !sunward ? Math.exp(RAIN.season * (1 - stormy[c]!) * (seasons[c * MOMENTS + k]! - year)) : 1;
    }
    const all4 = (warmer[0]! + warmer[1]! + warmer[2]! + warmer[3]!) / MOMENTS;
    // (How dry its belts leave it all year: nothing falls again far inland under the highs. A locked world's has its own.)
    const desert = sunward ? 0 : smooth(DESERT[0], DESERT[1], yearBelt[c]!);
    for (let k = 0; k < MOMENTS; k++) {
      const { far, rise, climb } = swept[c * MOMENTS + k]!;
      const r = (meanRain * belts[c * MOMENTS + k]! * warmer[k]!) / all4;
      base[c] = base[c]! + r / MOMENTS;
      let v = r;
      if (land(c)) {
        // (Carried far under forests where its belts (and its ocean's high) make it wet over the year, its own rain falling again; soon lost over dry land.)
        // (Its forests' own rain in their wet season, by the moment's belt: in a savanna's dry season the air sinks and nothing rises again; their
        // standing, by its year's.)
        const wet = Math.min(yearBelt[c]!, belts[c * MOMENTS + k]!);
        const wooded = f.plants ? smooth(WOODED[0], WOODED[1], wet) : 0;
        const tropical = f.plants ? smooth(RAINFOREST.wet[0], RAINFOREST.wet[1], wet) * smooth(RAINFOREST.warm[0], RAINFOREST.warm[1], zonal[c]! - (f.lapse * h) / 1000) : 0;
        const half = CARRIED.bare + (CARRIED.forest - CARRIED.bare) * wooded;
        const windward = 0.5 ** (far / (half + (CARRIED.rainforest - half) * tropical)) / (1 + Math.max(0, rise) / 1200);
        const carried = Math.max(windward, storms[c]!);
        const bare = CARRIED.least + (CARRIED.desert - CARRIED.least) * desert;
        const forests = bare + (CARRIED.forests - bare) * wooded;
        const least = forests + (CARRIED.rainforests - forests) * tropical;
        v = r * f.rainUp(h, lat) * ((least + (1 - least) * carried) * (1 - (1 - UPWELLING.rain) * fog[c]!) + 0.3 * Math.max(0, Math.min(2, climb / 1500)));
      }
      rains[c * MOMENTS + k] = v;
    }
  }
  // Pass 2, the ice's albedo, in one step: under ice all year (land whose summer stays under −1 °C; sea whose ice lasts, little by little: `SEAS`) colder still.
  for (let c = 0; c < n; c++) {
    let warmest = -Infinity;
    for (let k = 0; k < MOMENTS; k++) warmest = Math.max(warmest, seasons[c * MOMENTS + k]!);
    const colder = land(c) ? (warmest < -1 ? 2 : 0) : SEAS.colder * smooth(SEAS.melts, -2, warmest);
    if (colder > 0) for (let k = 0; k < MOMENTS; k++) seasons[c * MOMENTS + k] = seasons[c * MOMENTS + k]! - colder;
  }
  // Pass 8, storms: tropical cyclones on the warm coasts of warm seas, more rain in their summer.
  const cyclones = new Float32Array(n);
  if (f.liquid && jets > 0)
    for (let c = 0; c < n; c++) {
      const a = Math.abs(lats[c]!);
      if (!land(c) || a < CYCLONES.from || !warmCoast[c]) continue;
      const summer = lats[c]! >= 0 ? 0 : 2;
      const atSea = seasons[c * MOMENTS + summer]! + (f.lapse * Math.max(0, f.above[c]!)) / 1000;
      cyclones[c] = warmCoast[c]! * smooth(CYCLONES.sea - 1, CYCLONES.sea + 1, atSea) * smooth(CYCLONES.from, CYCLONES.from + 5, a);
      rains[c * MOMENTS + summer] = rains[c * MOMENTS + summer]! * (1 + 0.4 * cyclones[c]!);
    }
  // Their year: its mean warmth, swing, rain and its season; its clouds; pass 7, what the air can take back from the sunlight its ground keeps
  // (what its clouds let through, less its albedo) less what it radiates; Köppen's class.
  const warmth = new Float32Array(n);
  const swing = new Float32Array(n);
  const summerOver = new Float32Array(n);
  const rain = new Float32Array(n);
  const summerShare = new Float32Array(n);
  const edge = new Float32Array(n);
  const pet = new Float32Array(n);
  const aridity = new Float32Array(n);
  const cloud = new Float32Array(n);
  const koppen = new Uint8Array(n).fill(SEA);
  const cells = new Float32Array(n * CLIMATE);
  for (let c = 0; c < n; c++) {
    const t = seasons.subarray(c * MOMENTS, (c + 1) * MOMENTS);
    const r = rains.subarray(c * MOMENTS, (c + 1) * MOMENTS);
    const lat = lats[c]!;
    const summer = lat >= 0 ? 0 : 2;
    let [tSum, tMax, tMin, rSum, rMin] = [0, -Infinity, Infinity, 0, Infinity];
    for (let k = 0; k < MOMENTS; k++) {
      [tSum, tMax, tMin] = [tSum + t[k]!, Math.max(tMax, t[k]!), Math.min(tMin, t[k]!)];
      [rSum, rMin] = [rSum + r[k]!, Math.min(rMin, r[k]!)];
    }
    warmth[c] = tSum / MOMENTS;
    swing[c] = (tMax - tMin) / 2;
    summerOver[c] = tMax - warmth[c]!;
    rain[c] = rSum / MOMENTS;
    summerShare[c] = rain[c]! > 0 ? (r[summer]! + 0.5 * (r[1]! + r[3]!)) / (4 * rain[c]!) : 0.5;
    let term = seasonTerm(summerShare[c]!);
    edge[c] = edgeOf(warmth[c]!, term);
    cloud[c] = Math.min(1, Math.max(0, 0.2 + 0.35 * Math.min(2, rain[c]! / Math.max(0.05, meanRain)) - 0.15 * smooth(0.8, 0.3, rain[c]! / edge[c]!) + 0.5 * fog[c]!));
    let sum = 0;
    for (let k = 0; k < MOMENTS; k++) {
      const albedo = !land(c) ? 0.06 : t[k]! < -1 ? 0.6 : r[k]! < edge[c]! / 2 ? 0.3 : 0.15;
      // (What it radiates away: more under a clear sky, a desert's some 100 W/m², a cloudy place's some 50.)
      sum += priestleyTaylor((0.75 - 0.4 * cloud[c]!) * (1 - albedo) * suns[c * MOMENTS + k]! - (40 + 70 * (1 - cloud[c]!)), t[k]!, f.pressure);
    }
    pet[c] = sum / MOMENTS;
    aridity[c] = pet[c]! > 0.005 ? rain[c]! / pet[c]! : rain[c]! > 0 ? 10 : 0;
    if (sunward) {
      edge[c] = lat < LOCKED.dark ? BARREN : Math.max(LOCKED.least, LOCKED.edge * pet[c]!);
      // (As its card and its gate read it: over 0.02 m a degree of its year's warmth.)
      term = edge[c]! - 0.02 * warmth[c]!;
    }
    cells[c * CLIMATE] = Math.round(summerOver[c]! * 10) / 10;
    cells[c * CLIMATE + 1] = Math.round(term * 1000) / 1000;
    cells[c * CLIMATE + 2] = rain[c]! > 0 ? Math.round((rMin / rain[c]!) * 1000) / 1000 : 0;
    cells[c * CLIMATE + 3] = Math.round(base[c]! * 1000) / 1000;
    if (land(c)) koppen[c] = KOPPEN.indexOf(koppenOf(t, r, summer, sunward ? edge[c]! : undefined));
  }
  const contrast = sunward ? f.zonal(90) - f.zonal(-90) : f.zonal(0) - f.zonal(90);
  // (Its year over the sea by latitude: the four moments' mean, its belt swinging with them.)
  const bandAt = (lat: number) => {
    let sum = 0;
    for (let k = 0; k < MOMENTS; k++) {
      const s = f.tilt > 0.01 ? Math.sin(declinations[k]!) / Math.sin(f.tilt * RAD) : 0;
      sum += bands(lat - (offset + s * atSea) * (1 - FOLLOWS.beyond * smooth(f.tropics - 10, f.tropics + 10, Math.abs(lat))), lat);
    }
    return (meanRain * sum) / MOMENTS / bandMean;
  };
  return { warmth, seasons, swing, summer: summerOver, rain, rains, summerShare, edge, pet, aridity, cloud, fog, cyclones, koppen, cells, meanRain, offset, bandAt, contrast, jets, follows, eccentricity: e, perihelion };
}
