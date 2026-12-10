// The planet's climate, cell by cell (src/tuner/camera/climate.ts, docs/TERRAIN_RULES.md 4.7 and 4.8, docs/TERRAIN_PLAN.md phase 7b): its seasons,
// its winds and belts from its spin, its sea's currents, its rain carried from the sea, its evaporation, Köppen's classes; on a made-up world with
// one continent, so that each rule shows plainly, and on the 3D planet's.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import {
  bandsOf,
  climateOf,
  daylight,
  edgeOf,
  GYRES,
  jetCount,
  jetsOf,
  KOPPEN,
  koppenOf,
  MOMENTS,
  orbitOf,
  priestleyTaylor,
  SEA,
  seasonTerm,
  tropicsOf,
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
    const warmthAt = (lat: number) => 14 + 44.4 * (1 / 3 - Math.sin(lat * RAD) ** 2);
    const contrast = (dayHours: number, seaShare: number) => {
      const z = zonalOf({ mean: 14, warmthAt, dayHours, seaShare, seed: 1 });
      return z(0) - z(90);
    };
    expect(contrast(23.93, 0.71)).toBeCloseTo(44.4, 0);
    expect(contrast(6, 0.71)).toBeGreaterThan(contrast(23.93, 0.71));
    expect(contrast(23.93, 0.95)).toBeLessThan(contrast(23.93, 0.3));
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
        if (c.warmth[k]! + c.swing[k]! < 0.5) return lat;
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
    expect(spread(earthLike)).toBeGreaterThanOrEqual(10);
    // (And round a pole with no land at all to turn a current, its meanders.)
    const sea = Float32Array.from(ways, () => -3000);
    const open = (wander?: ClimateFacts['wander']) => climateOf(facts({ above: sea, ocean: Uint8Array.from(sea, () => 1), ...(wander && { wander }) }));
    expect(spread(open())).toBeLessThanOrEqual(4);
    expect(spread(open((d) => 0.5 * Math.sin(3 * lonOf(d) * RAD)))).toBeGreaterThanOrEqual(8);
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
      // (The map's warmth is the climate's, but where its rivers' rock raised its ground.)
      if (!a.plan.raised[k]) expect(a.map.cells[k * 4 + 1]).toBeCloseTo(c.warmth[k]!, 0);
      expect(a.map.climate[k * 4]).toBeCloseTo(c.swing[k]!, 0);
    }
    expect(land).toBeGreaterThan(1000);
    // (An Earth-like world has most of Köppen's groups.)
    expect(groups.size).toBeGreaterThanOrEqual(4);
  }, 60_000);
});
