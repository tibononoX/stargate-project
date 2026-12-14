// The planet's climate, cell by cell (src/tuner/camera/climate.ts, docs/TERRAIN_RULES.md 4.7 and 4.8, docs/TERRAIN_PLAN.md phase 7b): its seasons,
// its winds and belts from its spin, its sea's currents, its rain carried from the sea, its evaporation, Köppen's classes; on a made-up world with
// one continent, so that each rule shows plainly, and on the 3D planet's.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import {
  bandsOf,
  climateOf,
  CLIMATE,
  daylight,
  daySide,
  edgeOf,
  GYRES,
  HEAT,
  held,
  jetCount,
  jetsOf,
  KOPPEN,
  koppenOf,
  LOCKED,
  lockedOf,
  lockedRain,
  MOMENTS,
  MONSOON,
  onLand,
  orbitOf,
  pastNoon,
  priestleyTaylor,
  SEA,
  SEAS,
  seasonTerm,
  sunwardOf,
  SWINGS,
  swingsIn,
  tropicsOf,
  windAt,
  windFrom,
  zonalOf,
  type ClimateFacts,
} from '../src/tuner/camera/climate.ts';
import { cellOf, faceWay, globeSteps, type V3 } from '../src/tuner/camera/globeMap.ts';

const RAD = Math.PI / 180;
const SIZE = 24;
const ways: V3[] = [];
for (let f = 0; f < 6; f++) for (let j = 0; j < SIZE; j++) for (let i = 0; i < SIZE; i++) ways.push(faceWay(f, (i + 0.5) / SIZE, (j + 0.5) / SIZE));
const latOf = (d: V3) => Math.asin(d[1]) / RAD;
const lonOf = (d: V3) => Math.atan2(d[0], d[2]) / RAD;
/** One continent from 60° W to 60° E, 65° S to 70° N, 300 m up; the sea round it. */
const continent = (d: V3) => (Math.abs(lonOf(d)) < 60 && latOf(d) < 70 && latOf(d) > -65 ? 300 : -3000);
const facts = (over: Partial<ClimateFacts> = {}): ClimateFacts => {
  const above = Float32Array.from(ways, continent);
  return {
    ways,
    areas: Float32Array.from(ways, () => 1),
    above,
    lapse: 6.5,
    zonal: (lat) => 14 + 44.4 * (1 / 3 - Math.sin(lat * RAD) ** 2),
    tilt: 23.44,
    dayHours: 24,
    retrograde: false,
    radius: 1,
    pressure: 1,
    insolation: 1,
    liquid: true,
    plants: true,
    tropics: 30,
    radiusKm: 6371,
    seed: 1,
    ocean: Uint8Array.from(above, (h) => (h <= 0 ? 1 : 0)),
    cellAt: (x, y, z) => cellOf(x, y, z, SIZE),
    rainUp: () => 1,
    ...over,
  };
};
/** The cell nearest a latitude and longitude. */
const at = (lat: number, lon: number) => cellOf(Math.cos(lat * RAD) * Math.sin(lon * RAD), Math.sin(lat * RAD), Math.cos(lat * RAD) * Math.cos(lon * RAD), SIZE);
const earthLike = climateOf(facts());

describe("the planet's climate", () => {
  it('lights each latitude by its day and its season', () => {
    // (The equator at an equinox: the sun overhead at noon, 1/π of the light at its distance over the day.)
    expect(daylight(0, 0)).toBeCloseTo(1 / Math.PI, 6);
    expect(daylight(80 * RAD, -23.44 * RAD)).toBe(0);
    expect(daylight(90 * RAD, 23.44 * RAD)).toBeCloseTo(Math.sin(23.44 * RAD), 6);
    // (Its summer's day at 45° far brighter than its winter's.)
    expect(daylight(45 * RAD, 23.44 * RAD)).toBeGreaterThan(3.5 * daylight(45 * RAD, -23.44 * RAD));
  });

  it('draws an eccentric orbit now and then, on its own stream', () => {
    const orbits = Array.from({ length: 2000 }, (_, k) => orbitOf(k).eccentricity);
    expect(orbitOf(7)).toEqual(orbitOf(7));
    expect(orbits.filter((e) => e < 0.05).length / orbits.length).toBeGreaterThan(0.8);
    expect(Math.max(...orbits)).toBeLessThanOrEqual(0.3);
    expect(Math.max(...orbits)).toBeGreaterThan(0.15);
  });

  it('sets its contrast by its spin and its sea, and its belts and winds by its spin', () => {
    const contrast = (dayHours: number, seaShare: number, mean = 15, wet = true) => {
      const z = zonalOf({ mean, warmthAt: (lat: number) => mean + 44.4 * (1 / 3 - Math.sin(lat * RAD) ** 2), dayHours, seaShare, seed: 1, wet });
      return z(0) - z(90);
    };
    expect(contrast(23.93, 0.71)).toBeCloseTo(44.4, 0);
    expect(contrast(6, 0.71)).toBeGreaterThan(contrast(23.93, 0.71));
    expect(contrast(23.93, 0.95)).toBeLessThan(contrast(23.93, 0.3));
    // A third less at least in the early Eocene, some 14 °C warmer, a little more in an ice age, 6 °C colder (its poles some twice as much): 4.9. A world without water keeps
    // its air's, and none is ever over 90 °C.
    expect(contrast(23.93, 0.71, 29) / 44.4).toBeGreaterThan(0.58);
    expect(contrast(23.93, 0.71, 29) / 44.4).toBeLessThan(0.78);
    expect(contrast(23.93, 0.71, 9) / 44.4).toBeGreaterThan(1.1);
    expect(contrast(23.93, 0.71, 9) / 44.4).toBeLessThan(1.25);
    expect(contrast(23.93, 0, 60, false)).toBeCloseTo(contrast(23.93, 0, 15, false), 6);
    expect(contrast(1, 0, -40)).toBeLessThanOrEqual(90.01);
    // One jet a hemisphere on Earth, more on a fast spinner or a big world, none in one great cell.
    expect(jetCount(30, 23.93, 1)).toBe(1);
    expect(jetCount(20, 6, 1)).toBe(2);
    expect(jetCount(15, 1.5, 1)).toBe(4);
    expect(jetCount(75, 2400, 1)).toBe(0);
    // The tropics' edge by its spin and its size (4.3: Earth's 30), held between 12 and 90 degrees: a slow spinner's one cell reaches its poles, no
    // jet beyond it, its dry belt by its poles.
    expect(tropicsOf(24, 1)).toBeCloseTo(30, 6);
    expect(tropicsOf(6, 1)).toBeCloseTo(15, 6);
    expect(tropicsOf(24, 4)).toBeCloseTo(15, 6);
    expect(tropicsOf(1, 2)).toBe(12);
    expect(tropicsOf(180, 1)).toBeCloseTo(30 * Math.sqrt(7.5), 6);
    expect(tropicsOf(2400, 1)).toBe(90);
    expect(jetCount(tropicsOf(2400, 1), 2400, 1)).toBe(0);
    // (Its belts alone, at one latitude's own cut: with its edge at 90 the dry belt is by the pole, with it at 75 the pole is past it.)
    const [one, capped] = [bandsOf(90, 0), bandsOf(75, 0)];
    expect(one(87, 0)).toBeLessThan(0.8 * one(60, 0));
    expect(capped(87, 0)).toBeGreaterThan(capped(60, 0));
    expect(one(0, 0)).toBeGreaterThan(one(45, 45));
    expect(jetsOf(30, 1)[0]).toBeCloseTo(52, 0);
    // (A peak of rain under each jet, drier between them.)
    const two = bandsOf(20, 2);
    const [a, b] = jetsOf(20, 2) as [number, number];
    expect(two(a, a)).toBeGreaterThan(two((a + b) / 2, (a + b) / 2));
    expect(two(b, b)).toBeGreaterThan(two((a + b) / 2, (a + b) / 2));
    // The trades from the east, the westerlies from the west, the polar easterlies; reversed on a world spinning backwards.
    expect(windFrom(15, 30, 1, false)[0]).toBeGreaterThan(0);
    expect(windFrom(45, 30, 1, false)[0]).toBeLessThan(0);
    expect(windFrom(75, 30, 1, false)[0]).toBeGreaterThan(0);
    expect(windFrom(45, 30, 1, true)[0]).toBeGreaterThan(0);
  });

  it('swings its seasons more inland than on its coasts, more under thin air', () => {
    const coast = at(47, -55);
    const inland = at(47, 20);
    expect(earthLike.swing[inland]).toBeGreaterThan(2 * earthLike.swing[coast]!);
    const sea = at(47, -120);
    expect(earthLike.swing[sea]).toBeLessThan(earthLike.swing[coast]!);
    const thin = climateOf(facts({ pressure: 0.2 }));
    expect(thin.swing[inland]).toBeGreaterThan(earthLike.swing[inland]!);
    // (Its summer in its own summer: the north's at the first moment, the south's at the third.)
    expect(earthLike.seasons[inland * MOMENTS]).toBeGreaterThan(earthLike.seasons[inland * MOMENTS + 2]!);
    const south = at(-40, 20);
    expect(earthLike.seasons[south * MOMENTS + 2]).toBeGreaterThan(earthLike.seasons[south * MOMENTS]!);
  });

  it('chills and fogs its west coasts in the subtropics over their cold currents, its east coasts on a world spinning backwards', () => {
    const west = at(22, -57);
    const east = at(22, 57);
    expect(earthLike.fog[west]).toBeGreaterThan(0.3);
    expect(earthLike.fog[east]).toBe(0);
    expect(earthLike.rain[west]).toBeLessThan(earthLike.rain[east]!);
    // (Colder over its cold current, the east coast a little warmer over its warm one.)
    expect(earthLike.warmth[east]! - earthLike.warmth[west]!).toBeGreaterThan(1.5);
    // None of it on a slow spinner, one great cell: no highs, no currents turned by its spin.
    const slow = climateOf(facts({ dayHours: 2400, tropics: 75 }));
    expect(slow.fog.every((v) => v === 0)).toBe(true);
    expect(slow.rain[at(22, -57)]).toBeGreaterThan(0.5 * slow.rain[at(22, 57)]!);
    const backwards = climateOf(facts({ retrograde: true }));
    expect(backwards.fog[east]).toBeGreaterThan(0.3);
    expect(backwards.fog[west]).toBe(0);
  });

  it('brings its rain from its windward sea, follows the sun with its rain belt over land, and dries its subtropics', () => {
    // (In the westerlies: wetter on the west coast than far inland.)
    expect(earthLike.rain[at(50, -55)]).toBeGreaterThan(1.3 * earthLike.rain[at(50, 25)]!);
    // (Its rain belt over the land in its summer: a monsoon.)
    const north = at(12, 0);
    expect(earthLike.rains[north * MOMENTS]).toBeGreaterThan(2 * earthLike.rains[north * MOMENTS + 2]!);
    expect(earthLike.summerShare[north]).toBeGreaterThan(0.6);
    // (Its summer's share of its year, 0 to 1: a half where it rains alike all year.)
    for (const share of earthLike.summerShare) {
      expect(share).toBeGreaterThanOrEqual(0);
      expect(share).toBeLessThanOrEqual(1);
    }
    // (Deserts in the subtropics' interior, tropical rain at the equator.)
    const k = (c: number) => KOPPEN[earthLike.koppen[c]!]!;
    expect(k(at(25, 10))).toMatch(/^B/);
    expect(k(at(2, -50))).toMatch(/^A/);
    // None without liquid water: all desert or ice.
    const dry = climateOf(facts({ liquid: false }));
    expect(dry.meanRain).toBe(0);
    for (let c = 0; c < ways.length; c++) if (dry.koppen[c] !== SEA) expect(KOPPEN[dry.koppen[c]!]).toMatch(/^(BW|E)/);
  });

  it("dries its oceans' east and the coasts beside them under their highs, wets their west and the coasts beside them", () => {
    const k = (c: number) => KOPPEN[earthLike.koppen[c]!]!;
    // (The dry belt alone, round the planet, some a quarter to a third of the equator's: Earth's zonal mean, the highs' wet sides raising it.)
    const belt = earthLike.bandAt(27) / earthLike.bandAt(0);
    expect(belt).toBeGreaterThan(0.2);
    expect(belt).toBeLessThan(0.35);
    // A continent's subtropical east coast (Florida, Shanghai) far wetter than its west coast (Baja, the Namib).
    expect(earthLike.rain[at(25, 57)]).toBeGreaterThan(3 * earthLike.rain[at(25, -57)]!);
    // The ocean's west, by the land to its west, wetter than its east, by the land to its east.
    expect(earthLike.rain[at(22, 80)]).toBeGreaterThan(1.5 * earthLike.rain[at(22, -80)]!);
    // Its high nearer its pole in summer: a west coast's summers dry and its winters wet, mediterranean.
    expect(k(at(40, -57))).toBe('Cs');
    const west = at(40, -57);
    expect(earthLike.rains[west * MOMENTS]).toBeLessThan(earthLike.rains[west * MOMENTS + 2]! / 3);
  });

  it('brings storms from any sea near, monsoons from the west, rainforests their own rain; dries the interiors further out', () => {
    // An east coast in the westerlies, its winds off the land: still wetter than inland (Boston, Beijing).
    expect(earthLike.rain[at(45, 57)]).toBeGreaterThan(1.5 * earthLike.rain[at(45, 0)]!);
    // A mid-latitude interior far drier than its west coast.
    expect(earthLike.rain[at(47, 0)]).toBeLessThan(0.6 * earthLike.rain[at(47, -57)]!);
    // A tropical west coast's monsoon: its summer's rain from the sea to its west, more than further inland gets.
    const monsoon = at(10, -57);
    expect(earthLike.rains[monsoon * MOMENTS]).toBeGreaterThan(2 * earthLike.rains[monsoon * MOMENTS + 2]!);
    expect(earthLike.rains[monsoon * MOMENTS]).toBeGreaterThan(1.05 * earthLike.rains[at(10, -15) * MOMENTS]!);
    // (A far interior keeps some of it however far: never a desert's for distance alone.)
    expect(earthLike.rain[at(47, 0)]).toBeGreaterThan(0.25 * earthLike.rain[at(47, -57)]!);
    // The equator's interior, under its rainforest, rains as much as half the sea there; without plants, less.
    expect(earthLike.rain[at(2, 0)]).toBeGreaterThan(0.5 * earthLike.rain[at(2, -120)]!);
    expect(climateOf(facts({ plants: false })).rain[at(2, 0)]).toBeLessThan(0.8 * earthLike.rain[at(2, 0)]!);
  });

  it('keeps its west coasts mild under its storm belts, and its rain belt towards the hemisphere with more land in its tropics', () => {
    expect(earthLike.warmth[at(50, -57)]).toBeGreaterThan(earthLike.warmth[at(50, 57)]! + 2);
    expect(Math.abs(earthLike.offset)).toBeLessThan(2);
    const north = (d: V3) => (Math.abs(lonOf(d)) < 60 && latOf(d) < 70 && latOf(d) > 0 ? 300 : -3000);
    const south = (d: V3) => (Math.abs(lonOf(d)) < 60 && latOf(d) < 0 && latOf(d) > -65 ? 300 : -3000);
    const shaped = (land: (d: V3) => number) => {
      const above = Float32Array.from(ways, land);
      return climateOf(facts({ above, ocean: Uint8Array.from(above, (h) => (h <= 0 ? 1 : 0)) }));
    };
    const [n2, s2] = [shaped(north), shaped(south)];
    expect(n2.offset).toBeGreaterThan(1);
    expect(s2.offset).toBeLessThan(-1);
    // (And the rain with it: the open sea north of the equator wetter than south of it.)
    expect(n2.rain[at(6, -150)]).toBeGreaterThan(1.1 * n2.rain[at(-6, -150)]!);
    expect(s2.rain[at(-6, -150)]).toBeGreaterThan(1.1 * s2.rain[at(6, -150)]!);
    // (One small island moves nothing.)
    const island = (d: V3) => (Math.abs(lonOf(d)) < 4 && latOf(d) > 15 && latOf(d) < 20 ? 300 : -3000);
    expect(Math.abs(shaped(island).offset)).toBeLessThan(0.5);
  });

  it("turns its oceans' gyres: warm on their west in the subtropics, warm on their east and cold on their west nearer the pole", () => {
    // (The ocean's west is the continent's east coast, 60° E on; its east the continent's west coast, 60° W.)
    const [west, east] = [(lat: number) => earthLike.warmth[at(lat, 75)]!, (lat: number) => earthLike.warmth[at(lat, -75)]!];
    expect(west(38)).toBeGreaterThan(east(38) + GYRES.warm);
    expect(east(60)).toBeGreaterThan(west(60) + GYRES.drift);
    // None on a slow spinner, its one great cell turning nothing.
    const slow = climateOf(facts({ tropics: 75 }));
    expect(Math.abs(slow.warmth[at(60, -75)]! - slow.warmth[at(60, 75)]!)).toBeLessThan(1);
  });

  it('ends its sea ice nowhere along a line of latitude: its gyres and its meanders bend it', () => {
    /** How far south its northern sea ice comes at a longitude of its ocean (its summer under 0.5 °C). */
    const edgeAt = (c: typeof earthLike, lon: number) => {
      for (let lat = 30; lat <= 88; lat += 1) {
        const k = at(lat, lon);
        if (c.warmth[k]! + c.summer[k]! < 0.5) return lat;
      }
      return 90;
    };
    const spread = (c: typeof earthLike) => {
      const edges = [70, 90, 110, 130, 150, 170, 190, 210, 230, 250, 270, 290].map((lon) => edgeAt(c, lon));
      return Math.max(...edges) - Math.min(...edges);
    };
    // (Without its currents, one latitude all round, to a cell: this world's are some 4° high.)
    const keep = { ...GYRES };
    Object.assign(GYRES, { warm: 0, drift: 0, meander: 0 });
    const flat = climateOf(facts());
    Object.assign(GYRES, keep);
    expect(spread(flat)).toBeLessThanOrEqual(4);
    // (Its summer's ice from some 70° to 80° on the Earth, off Greenland and north of Svalbard; on this one continent's world, its ice by its seas' own year (4.9), some 9°.)
    expect(spread(earthLike)).toBeGreaterThanOrEqual(8);
    // (And round a pole with no land at all to turn a current, its meanders.)
    const sea = Float32Array.from(ways, () => -3000);
    const open = (wander?: ClimateFacts['wander']) => climateOf(facts({ above: sea, ocean: Uint8Array.from(sea, () => 1), ...(wander && { wander }) }));
    expect(spread(open())).toBeLessThanOrEqual(4);
    expect(spread(open((d) => 0.5 * Math.sin(3 * lonOf(d) * RAD)))).toBeGreaterThanOrEqual(8);
  });

  it("lays its seas under ice as the Earth's (4.9): their winters' over a wide belt, all year by its poles alone, none on a warm world", () => {
    /** How much of its sea lies under ice all year, and in its winter (under -3.2 °C then, as the Earth's: [S158]), 0 to 1. */
    const frozen = (over: Partial<ClimateFacts> = {}) => {
      const f = facts(over);
      const c = climateOf(f);
      let [always, winter, n] = [0, 0, 0];
      for (let k = 0; k < ways.length; k++) {
        if (!f.ocean[k]) continue;
        const s = Array.from(c.seasons.subarray(k * MOMENTS, (k + 1) * MOMENTS));
        n++;
        if (Math.max(...s) < SEAS.melts) always++;
        if (Math.min(...s) < -3.2) winter++;
      }
      return { always: always / n, winter: winter / n };
    };
    // (The Earth's: 2.5 % of its sea all year, 9.5 % in its winters.)
    const earth = frozen();
    expect(earth.always).toBeGreaterThan(0.01);
    expect(earth.always).toBeLessThan(0.06);
    expect(earth.winter).toBeGreaterThan(2.5 * earth.always);
    // (By how warm it is: none on a world some 10 °C warmer, as the early Eocene was; more on a colder one.)
    const z = (mean: number) => zonalOf({ mean, warmthAt: (lat: number) => mean + 44.4 * (1 / 3 - Math.sin(lat * RAD) ** 2), dayHours: 24, seaShare: 0.71, seed: 1, eccentricity: 0 });
    expect(frozen({ zonal: z(24) })).toEqual({ always: 0, winter: 0 });
    expect(frozen({ zonal: z(10) }).always).toBeGreaterThan(2 * earth.always);
    // (A leaning world's strong summer sun melts it: more of its sea frozen in its winters, hardly any all year.)
    const leaning = frozen({ tilt: 45 });
    expect(leaning.always).toBeLessThan(earth.always / 2);
    expect(leaning.winter).toBeGreaterThan(earth.winter);
    // (Its frozen seas' winters deep, as land's; their summers at their melting; an open sea's year hardly swinging.)
    const year = (lat: number, lon: number) => Array.from(earthLike.seasons.subarray(at(lat, lon) * MOMENTS, (at(lat, lon) + 1) * MOMENTS));
    for (const [lat, lon] of [[80, 180], [-75, 180]] as const) {
      expect(Math.min(...year(lat, lon)), `${lat}`).toBeLessThan(-12);
      expect(Math.max(...year(lat, lon)), `${lat}`).toBeGreaterThan(-3);
      expect(Math.max(...year(lat, lon)), `${lat}`).toBeLessThan(2);
    }
    expect(Math.max(...year(45, 180)) - Math.min(...year(45, 180))).toBeLessThan(10);
  });

  it('works out what its sun and air can evaporate, by Priestley and Taylor', () => {
    expect(priestleyTaylor(0, 25, 1)).toBe(0);
    // (Under 160 W/m² kept at 25 °C, some 2 m a year; a cool place's far less.)
    expect(priestleyTaylor(160, 25, 1)).toBeGreaterThan(1.5);
    expect(priestleyTaylor(160, 25, 1)).toBeLessThan(2.5);
    expect(priestleyTaylor(60, 0, 1)).toBeLessThan(0.5);
    // (Thinner air: a little more.)
    expect(priestleyTaylor(100, 10, 0.3)).toBeGreaterThan(priestleyTaylor(100, 10, 1));
    expect(earthLike.pet[at(25, 10)]).toBeGreaterThan(earthLike.pet[at(60, 10)]!);
    // (A real desert keeps less, its bright ground and its clear sky radiating much: some 80 to 100 W/m², 1 to 1.5 m a year by Priestley and
    // Taylor, far over its rain.)
    expect(earthLike.pet[at(25, 10)]).toBeGreaterThan(0.9);
    expect(earthLike.pet[at(25, 10)]).toBeLessThan(1.8);
    expect(earthLike.pet[at(25, 10)]).toBeGreaterThan(4 * earthLike.rain[at(25, 10)]!);
  });

  it("reads Köppen's classes from its seasons and its rain", () => {
    // (Warmth at its four moments, °C; rain at each, m a year; its summer the first.)
    expect(koppenOf([27, 27, 26, 27], [2.6, 2.2, 1.8, 2.4], 0)).toBe('Af');
    expect(koppenOf([27, 28, 25, 28], [4.5, 2.5, 0.5, 2.5], 0)).toBe('Am');
    expect(koppenOf([28, 27, 23, 27], [1.8, 0.8, 0.05, 0.6], 0)).toBe('Aw');
    expect(koppenOf([33, 23, 14, 23], [0.01, 0.02, 0.05, 0.02], 0)).toBe('BWh');
    expect(koppenOf([24, 13, 8, 15], [0.05, 0.6, 1.5, 0.8], 0)).toBe('Cs');
    expect(koppenOf([17, 11, 5, 11], [0.7, 0.8, 0.8, 0.8], 0)).toBe('Cfb');
    expect(koppenOf([19, 6, -9, 6], [0.9, 0.6, 0.5, 0.6], 0)).toBe('Db');
    expect(koppenOf([16, -6, -38, -8], [0.4, 0.2, 0.1, 0.2], 0)).toBe('Dc');
    expect(koppenOf([6, -10, -28, -12], [0.3, 0.2, 0.1, 0.2], 0)).toBe('ET');
    expect(koppenOf([-8, -25, -40, -25], [0.2, 0.1, 0.1, 0.1], 0)).toBe('EF');
    // The same rain a steppe in the cold, a desert in the heat (Köppen's dry edge, 20 mm a degree).
    expect(koppenOf([25, 15, 3, 15], [0.3, 0.3, 0.3, 0.3], 0)).toMatch(/^(C|BS)/);
    // (Even rain is half in summer: at 15 °C the edge 20 T + 140 mm, 0.44 m, not + 280, 0.58: 0.5 m is humid.)
    expect(koppenOf([25, 15, 5, 15], [0.5, 0.5, 0.5, 0.5], 0)).toMatch(/^C/);
    expect(koppenOf([35, 28, 20, 28], [0.3, 0.3, 0.3, 0.3], 0)).toBe('BWh');
    expect(edgeOf(20, seasonTerm(0.8))).toBeCloseTo(0.68, 6);
    expect(edgeOf(20, seasonTerm(0.2))).toBeCloseTo(0.4, 6);
  });

  it("works out the 3D planet's climate, the same each time, every class and land cell its own", () => {
    const env = seededPlanet(3000);
    const system = starSystem(env, 3000);
    const a = globeSteps(env, 3000, system.planet, system.star.age, 48);
    const b = globeSteps(env, 3000, system.planet, system.star.age, 48);
    expect(Array.from(a.steps.climate.koppen)).toEqual(Array.from(b.steps.climate.koppen));
    expect(Array.from(a.map.climate)).toEqual(Array.from(b.map.climate));
    const c = a.steps.climate;
    let land = 0;
    const groups = new Set<string>();
    for (let k = 0; k < c.koppen.length; k++) {
      // (Its classes on all but its oceans: a dry hollow under the sea's level is land.)
      const isLand = !a.plan.water.ocean[k];
      expect(c.koppen[k] !== SEA, String(k)).toBe(isLand);
      if (!isLand) continue;
      land++;
      groups.add(KOPPEN[c.koppen[k]!]![0]!);
      // (The map's warmth is the climate's, but where its rivers' rock or its loess raised its ground.)
      if (!a.plan.raised[k] && !a.steps.marks.loess[k]) expect(a.map.cells[k * 4 + 1]).toBeCloseTo(c.warmth[k]!, 0);
      expect(a.map.climate[k * 4]).toBeCloseTo(c.summer[k]!, 0);
    }
    expect(land).toBeGreaterThan(1000);
    // (An Earth-like world has most of Köppen's groups.)
    expect(groups.size).toBeGreaterThanOrEqual(4);
  }, 60_000);
});

describe('its wet and dry seasons', () => {
  /** A month's worth of rain at each of its moments, mm. */
  const months = (c: typeof earthLike, k: number) => Array.from(c.rains.subarray(k * MOMENTS, (k + 1) * MOMENTS), (r) => (r * 1000) / 12);
  const of = (c: typeof earthLike, k: number) => KOPPEN[c.koppen[k]!]!;

  it('rains most under the rain belt, and hardly at all where its air comes down, on the winter side of it, but by the sea', () => {
    const [summer, between, winter] = [14, 0, -14];
    // 15° from the equator, 1,500 km from its windward sea: its belt over it, then at the equator, then across it.
    expect(onLand(14, summer, 1500, 30)).toBeCloseTo(1 + MONSOON.more, 2);
    expect(onLand(16, winter, 1500, 30)).toBeLessThan(0.1);
    expect(onLand(16, between, 1500, 30)).toBeGreaterThan(1);
    // (When the belt is on the equator, each side has half of that air: drier, not dry.)
    expect(onLand(20, between, 1500, 30)).toBeGreaterThan(0.7);
    expect(onLand(20, between, 1500, 30)).toBeLessThan(0.95);
    expect(onLand(20, winter, 1500, 30)).toBeLessThan(0.1);
    // (Its summer's side of the belt, as far from it: nothing comes down there.)
    expect(onLand(32, summer - 8, 1500, 30)).toBeGreaterThan(0.95);
    // A coast the wind comes onto keeps most of its rain all year; a place 500 km behind it a third.
    expect(onLand(16, winter, 100, 30)).toBeGreaterThan(0.7);
    expect(onLand(16, winter, 500, 30)).toBeLessThan(0.35);
    // Past the tropics' edge, no dry season of its making: its storms' belts go on.
    for (const belt of [summer, between, winter]) expect(onLand(45, belt, 1500, 30)).toBeCloseTo(1, 1);
    // The same on both sides of the equator; at the equator itself its belt is never far.
    for (const lat of [2, 9, 16, 23, 30]) expect(onLand(-lat, summer, 900, 30)).toBeCloseTo(onLand(lat, winter, 900, 30), 9);
    expect(onLand(0, winter, 1500, 30)).toBeGreaterThan(1);
  });

  it('never steps along a line of latitude, whatever its tropics and wherever its belt', () => {
    for (const tropics of [12, 20, 30, 60, 90])
      for (const belt of [-0.5 * tropics, -6, -2, 0, 3, 0.4 * tropics])
        for (let lat = -90; lat < 90; lat += 0.25) expect(Math.abs(onLand(lat + 0.25, belt, 2000, tropics) - onLand(lat, belt, 2000, tropics)), `${tropics} ${belt} ${lat}`).toBeLessThan(0.12);
  });

  it('bends its belts along their way: no desert ends along a line of latitude', () => {
    /** Where the rain of its year first falls under so much, going north from the equator along a longitude of its continent. */
    const edgeAt = (c: typeof earthLike, lon: number) => {
      for (let lat = 4; lat < 40; lat += 1) if (c.rain[at(lat, lon)]! < 0.4) return lat;
      return 40;
    };
    const spread = (c: typeof earthLike) => {
      const edges = [-32, -24, -16, -8, 0, 8, 16, 24, 32].map((lon) => edgeAt(c, lon));
      return Math.max(...edges) - Math.min(...edges);
    };
    // (Without them, the same latitude all along, to a cell or so: this world's are some 4° high.)
    expect(spread(earthLike)).toBeLessThanOrEqual(5);
    const bent = climateOf(facts({ wander: (d, _km, other) => (other ? 0.25 * Math.sin(4 * lonOf(d) * RAD) : 0) }));
    expect(spread(bent)).toBeGreaterThanOrEqual(10);
    // (Its rain alone bends: its warmth goes by its sun.)
    for (const c of [at(10, 20), at(30, -20), at(50, 0)]) expect(bent.warmth[c]).toBeCloseTo(earthLike.warmth[c]!, 0);
  });

  it('leaves its savannas months without rain, its equator none, and its deserts dry all year', () => {
    const savanna = months(earthLike, at(10, 30));
    expect(savanna[0]).toBeGreaterThan(150);
    expect(savanna[2]).toBeLessThan(10);
    expect(of(earthLike, at(10, 30))).toBe('Aw');
    // (South of the equator, the other half of the year.)
    const south = months(earthLike, at(-10, 30));
    expect(south[2]).toBeGreaterThan(150);
    expect(south[0]).toBeLessThan(10);
    // (The equator's east coast, its trades' sea before it: wet all year. Its heart, 6,000 km inland, never without rain.)
    expect(of(earthLike, at(2, 57))).toBe('Af');
    expect(Math.min(...months(earthLike, at(2, 0)))).toBeGreaterThan(10);
    // The heart of the continent under its highs: the Sahara's, not a steppe.
    const desert = at(26, 0);
    expect(earthLike.rain[desert]).toBeLessThan(0.12);
    expect(of(earthLike, desert)).toBe('BWh');
    // (A far interior under the storms' belts is not one, however far from its sea.)
    expect(earthLike.rain[at(50, 10)]).toBeGreaterThan(2 * earthLike.rain[desert]!);
  });

  it('dries the winters of a continent’s heart, its warm season’s air holding more water', () => {
    const inland = months(earthLike, at(52, 10));
    expect(inland[0]).toBeGreaterThan(1.3 * inland[2]!);
    // (A west coast's winters stay its wet season: its rain is its sea's storms', not its own warm ground's. An east coast's are its dry one.)
    const coast = months(earthLike, at(40, -57));
    expect(coast[2]).toBeGreaterThan(3 * coast[0]!);
    const [west, east] = [months(earthLike, at(47, -57)), months(earthLike, at(47, 57))];
    expect(west[2]).toBeGreaterThan(west[0]!);
    expect(east[0]).toBeGreaterThan(1.2 * east[2]!);
  });

  it('follows its seasons: none without a tilt, hardly any in a year of weeks, and by its equator alone on a fast spinner', () => {
    const savanna = at(10, 30);
    const range = (c: typeof earthLike) => Math.max(...months(c, savanna)) / Math.max(0.1, Math.min(...months(c, savanna)));
    const still = climateOf(facts({ tilt: 0, eccentricity: 0 }));
    expect(range(still)).toBeLessThan(1.05);
    expect(still.follows).toBe(0);
    const weeks = climateOf(facts({ year: 20 }));
    expect(weeks.follows).toBeLessThan(0.3 * earthLike.follows);
    expect(range(weeks)).toBeLessThan(3);
    expect(range(earthLike)).toBeGreaterThan(10);
    // (Earth's year gives back Earth's: some 14° over its land; a longer one a little more, never past its own cell.)
    expect(earthLike.follows).toBeCloseTo(14, 0);
    expect(climateOf(facts({ year: 5000 })).follows).toBeLessThanOrEqual(15);
    expect(climateOf(facts({ dayHours: 4, tropics: 12.25 })).follows).toBeLessThan(6.2);
  });

  it('takes nothing from its land on the whole: what its dry seasons lose, its rain belt brings', () => {
    let [land, all] = [0, 0];
    for (let c = 0; c < ways.length; c++) if (earthLike.koppen[c] !== SEA) [land, all] = [land + earthLike.rain[c]!, all + 1];
    // (Earth's land some 0.75 to 0.8 m a year; this one continent, from pole to pole, a little less.)
    expect(land / all).toBeGreaterThan(0.5);
    expect(land / all).toBeLessThan(0.9);
  });
});

describe('its seasons, by how long its year is', () => {
  const EARTH = 365.25;

  it('keep Earth’s in Earth’s year, hardly any in a year of weeks, whole in a year of many years, at sea too', () => {
    const inland = SWINGS.coast * SWINGS.inland;
    for (const swing of [SWINGS.sea, SWINGS.coast, 0.06, inland]) expect(swingsIn(swing, EARTH)[0]).toBeCloseTo(swing, 3);
    const years = [15, 45, 100, 200, EARTH, 700, 1500, 5000, 20_000];
    for (const swing of [SWINGS.sea, SWINGS.coast, inland]) {
      const once = years.map((y) => swingsIn(swing, y)[0]);
      once.slice(1).forEach((v, k) => expect(v).toBeGreaterThan(once[k]!));
      // (Its wave twice a year, answered at twice the speed: always less.)
      for (const y of years) expect(swingsIn(swing, y)[1]).toBeLessThan(swingsIn(swing, y)[0]);
    }
    // (The figures worked out apart, from the sources: docs/terrain/sources.md S132.)
    expect(swingsIn(inland, 45)[0]).toBeCloseTo(0.0426, 3);
    expect(swingsIn(SWINGS.coast, 20)[0]).toBeCloseTo(0.0164, 3);
    expect(swingsIn(SWINGS.sea, 1500)[0]).toBeCloseTo(0.0769, 3);
    expect(swingsIn(inland, 5000)[0]).toBeCloseTo(0.178, 2);
    // The sea and the inland far apart on Earth, nearly the same where each year lasts an age.
    expect(swingsIn(inland, 45)[0] / swingsIn(SWINGS.sea, 45)[0]).toBeGreaterThan(10);
    expect(swingsIn(inland, 20_000)[0] / swingsIn(SWINGS.sea, 20_000)[0]).toBeLessThan(1.1);
  });

  it('reach its map: the same world, its year alone longer', () => {
    const inland = at(47, 20);
    const sea = at(47, -120);
    const of = (year: number) => climateOf(facts({ year }));
    const [short, long] = [of(44), of(4000)];
    expect(of(EARTH).swing[inland]).toBeCloseTo(earthLike.swing[inland]!, 4);
    expect(short.swing[inland]).toBeLessThan(0.6 * earthLike.swing[inland]!);
    expect(long.swing[inland]).toBeGreaterThan(1.3 * earthLike.swing[inland]!);
    expect(long.swing[sea]).toBeGreaterThan(4 * earthLike.swing[sea]!);
    // (Its yearly mean the same, but for its ice.)
    const warm = at(10, 20);
    expect(short.warmth[warm]).toBeCloseTo(earthLike.warmth[warm]!, 0);
  });

  it('never burn past what the models of leaning worlds find, and say how warm their summer is, not half their swing', () => {
    expect(held(30, 10)).toBe(30);
    expect(held(HEAT.from, 10)).toBe(HEAT.from);
    expect(held(60, 10)).toBeGreaterThan(55);
    expect(held(60, 10)).toBeLessThan(60);
    expect(held(300, 10)).toBeLessThanOrEqual(HEAT.from + HEAT.most);
    // (A world whose year is hotter than that: held from its own mean on.)
    expect(held(80, 80)).toBe(80);
    const leaning = climateOf(facts({ tilt: 80, year: 2000, zonal: () => 30 }));
    expect(Math.max(...leaning.seasons)).toBeGreaterThan(60);
    expect(Math.max(...leaning.seasons)).toBeLessThanOrEqual(HEAT.from + HEAT.most);
    // (What the card reads, at the equator warm twice a year and on an eccentric orbit: its warmest moment, to its tenth of a degree.)
    const uneven = climateOf(facts({ tilt: 80, eccentricity: 0.3 }));
    for (const c of [at(0, 20), at(5, -10), at(50, 20), at(-50, 20)]) {
      const warmest = Math.max(...uneven.seasons.subarray(c * MOMENTS, (c + 1) * MOMENTS));
      expect(uneven.warmth[c]! + uneven.cells[c * CLIMATE]!).toBeCloseTo(warmest, 0.9);
    }
  });
});

describe('a world with one face for ever to its sun', () => {
  const meanOf = (f: (height: number) => number) => {
    let [sum, all] = [0, 0];
    for (let h = -89.9; h < 90; h += 0.2) [sum, all] = [sum + f(h) * Math.cos(h * RAD), all + Math.cos(h * RAD)];
    return sum / all;
  };

  it('is warmest under it and the same all through its night, its mean kept: a dry world far apart, a sea evening it out', () => {
    const dry = lockedOf({ mean: 10, air: 1, daySea: 0 });
    const sea = lockedOf({ mean: 10, air: 1, daySea: 1 });
    // (The models' own figures: docs/terrain/sources.md S134 to S141.)
    expect(dry(90)).toBeCloseTo(107.9, 0);
    expect(dry(30)).toBeCloseTo(57.5, 0);
    expect(dry(-30)).toBeCloseTo(-32.1, 0);
    expect(sea(90)).toBeCloseTo(27.8, 0);
    expect(sea(-30)).toBeCloseTo(1.4, 0);
    for (const t of [dry, sea]) {
      expect(meanOf(t)).toBeCloseTo(10, 1);
      expect(t(-10)).toBe(t(-80));
      for (let h = 0; h < 90; h += 10) expect(t(h + 10)).toBeGreaterThan(t(h));
    }
    // A little sea is enough; a colder sea world is further apart, a thicker air nearer.
    const apart = (f: Parameters<typeof lockedOf>[0]) => lockedOf(f)(90) - lockedOf(f)(-90);
    expect(apart({ mean: 10, air: 1, daySea: 0.5 })).toBeLessThan(0.4 * apart({ mean: 10, air: 1, daySea: 0 }));
    expect(apart({ mean: -15, air: 1, daySea: 1 })).toBeGreaterThan(1.5 * apart({ mean: 10, air: 1, daySea: 1 }));
    expect(apart({ mean: 10, air: 5, daySea: 0 })).toBeLessThan(0.6 * apart({ mean: 10, air: 1, daySea: 0 }));
  });

  it('has one storm under its sun, narrower over land, next to nothing elsewhere', () => {
    const [sea, land] = [lockedRain(0, 1), lockedRain(1, 0)];
    expect(meanOf(sea)).toBeCloseTo(1, 1);
    expect(sea(90)).toBeCloseTo(14.65, 1);
    expect(sea(50)).toBeLessThan(3);
    expect(sea(5)).toBeLessThan(0.2);
    expect(land(70)).toBeLessThan(sea(70));
    expect(land(90)).toBeGreaterThan(sea(90));
  });

  it('has its sun over its equator by its seed, and its wind from its night', () => {
    const s = sunwardOf(15);
    expect(sunwardOf(15)).toEqual(s);
    expect(s[1]).toBe(0);
    expect(Math.hypot(...s)).toBeCloseTo(1, 9);
    expect(sunwardOf(16)).not.toEqual(s);
    // (East of the place under it: its sun past its noon.)
    expect(pastNoon([1, 0, 0], [0, 0, 1])).toBeCloseTo(90, 6);
    expect(pastNoon([-1, 0, 0], [0, 0, 1])).toBeCloseTo(-90, 6);
    for (const d of ways.filter((_, c) => c % 97 === 0)) {
      const up = d[0] * s[0] + d[2] * s[2];
      const w = windAt(d, { tropics: 90, jets: 0, retrograde: false, sunward: s });
      expect(Math.hypot(...w)).toBeCloseTo(1, 6);
      expect(w[0] * d[0] + w[1] * d[1] + w[2] * d[2]).toBeCloseTo(0, 6);
      if (Math.abs(up) < 0.99) expect(w[0] * s[0] + w[1] * s[1] + w[2] * s[2]).toBeLessThan(0);
    }
    // (On a world that turns: its latitude's own belts, as the map's rain has them.)
    const trades = windAt([0, Math.sin(15 * RAD), Math.cos(15 * RAD)], { tropics: 30, jets: 1, retrograde: false, sunward: null });
    expect(Math.sign(trades[0])).toBe(Math.sign(windFrom(15, 30, 1, false)[0]));
  });

  it('is made in rings round it: warm and wet under it, dry further, nothing growing in its night, no season', () => {
    // (Its sun over the middle of the continent; round orbit.)
    const sunward: V3 = [0, 0, 1];
    const f = facts({ sunward, tropics: 90, eccentricity: 0 });
    const { daySea, under } = daySide(f.ways, f.areas as Float32Array, (c) => f.ocean[c] === 1, sunward);
    expect(daySea).toBeGreaterThan(0.3);
    expect(under).toBeGreaterThan(0.8);
    const zonal = lockedOf({ mean: 22, air: 1, daySea });
    const c = climateOf({ ...f, zonal });
    const height = (k: number) => Math.asin(ways[k]![2]) / RAD;
    for (let k = 0; k < ways.length; k++) {
      expect(c.swing[k]).toBeLessThan(0.01);
      // (Its sea's warmth by how high its sun stands, wherever it lies.)
      if (f.ocean[k] && height(k) < -20) expect(Math.abs(c.warmth[k]! - zonal(-90))).toBeLessThan(3);
      // Its night: whatever its rain, far under its dry edge.
      if (!f.ocean[k] && height(k) < LOCKED.dark) expect(c.rain[k]! / c.edge[k]!).toBeLessThan(0.1);
    }
    expect(c.jets).toBe(0);
    expect(c.warmth[at(0, 0)]).toBeGreaterThan(c.warmth[at(0, 55)]! + 5);
    expect(c.warmth[at(50, 0)]).toBeCloseTo(c.warmth[at(0, 50)]!, -1);
    expect(c.rain[at(0, 0)]).toBeGreaterThan(5 * c.rain[at(0, 55)]!);
    // (The card reads its own dry edge: what its sun can evaporate there.)
    const k = at(0, 50);
    expect(Math.max(0.02, 0.02 * c.warmth[k]! + c.cells[k * CLIMATE + 1]!)).toBeCloseTo(c.edge[k]!, 2);
    expect(c.edge[at(0, 0)]).toBeGreaterThan(c.edge[k]!);
  });
});
