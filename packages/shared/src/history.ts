// A world's history, as its land shows it (docs/TERRAIN_RULES.md 3.9; docs/TERRAIN_PLAN.md phase 1; the owner's request, 2026-12-09: "data driven, add any
// parameter you need to the planet"): the climate's long ages, a greenhouse or an icehouse, its ice ages and how far its sea fell at the last one, its
// seas' long phase, whether a sea of it may once have dried; and its tides (3.10), which shape its river mouths. From its own facts and two streams of
// their own (TERRAIN_RULES section 8: 2012, 2013). Pure.
import { AU_KM } from './moons.js';
import { systemBodies } from './bodies.js';
import { surfaceTemperature, type Environment } from './environment.js';
import { hasWater, waterLayer, type Regime } from './geology.js';
import { seededRandom } from './random.js';
import { starSystem } from './system.js';

/** A moon of at least a hundredth of its world's mass steadies its axis (the Moon's: 0.0123 Earth's; Laskar et al. 1993). */
export const BIG_MOON = 0.01;
/** The Sun's mass in Earth's. */
const SUN_EARTHS = 332_946;
/** Earth's tides: the Moon's equilibrium tide and the Sun's, each its mass over the world's times the radius to the fourth over the distance cubed. */
const EARTH_TIDES = (0.0123 * 6371 ** 4) / 384_400 ** 3 + (SUN_EARTHS * 6371 ** 4) / AU_KM ** 3;

/** What raises a world's tides: each body that moves round its sky (its moons, its sun), its mass (Earth's = 1) and how far, km. */
export type TideRaiser = { mass: number; distanceKm: number };

/**
 * How high a world's tides are against Earth's (TERRAIN_RULES 3.10): each raiser's equilibrium tide added up. A body it is locked to (its sun when
 * one face is always towards it, the giant it goes round) raises a bulge that never moves: no tide at its shores, so none is given.
 */
export function tidesOf(world: { mass: number; radiusKm: number }, raisers: readonly TideRaiser[]): number {
  const raised = raisers.reduce((sum, r) => sum + (r.mass * world.radiusKm ** 4) / r.distanceKm ** 3, 0) / Math.max(0.01, world.mass);
  return Number((raised / EARTH_TIDES).toPrecision(3));
}

/** The gate's world's moons and its sun, as tide raisers (its sun left out when it is locked to it), and whether a big moon steadies its axis. */
export function raisersOf(env: Environment, seed: number): { raisers: TideRaiser[]; steadied: boolean } {
  const system = starSystem(env, seed);
  const map = systemBodies(system, env, seed);
  const moons = map.bodies.filter((b) => b.parent === map.gate.id && b.role === 'moon' && b.world && b.orbit).map((b) => ({ mass: b.world!.mass, distanceKm: b.orbit!.distance * AU_KM }));
  const sun = env.day.locked !== undefined ? [] : [{ mass: system.star.mass * SUN_EARTHS, distanceKm: system.orbit.distance * AU_KM }];
  return { raisers: [...moons, ...sun], steadied: moons.some((m) => m.mass >= BIG_MOON * system.planet.mass) };
}

/** Its climate's long age: warm with no ice at its poles, cold with ice caps and ice ages, frozen for good, or no liquid water at all. */
export type ClimateAge = 'greenhouse' | 'icehouse' | 'frozen' | 'dry';
export type IceAges = 'none' | 'mild' | 'strong';
export type History = {
  climate: ClimateAge;
  /** Its ice ages (stream 2012): none, mild or strong; how much nearer the equator its ice reached at the last, degrees. */
  iceAges: IceAges;
  iceReach: number;
  /** How far its sea fell at the last ice age, m: its ice over its ocean, held to its water. */
  seaFall: number;
  /** Its seas' long phase (stream 2013), m over (under) their mean: high, shallow seas over its continents' low middles; low, their old floors bare. */
  longSea: number;
  /** Whether a sea nearly closed by land may once have dried (rare; the map says if it has such a sea). */
  mayHaveDried: boolean;
  /** A big moon steadies its axis: without one, its ice ages a step stronger. */
  steadied: boolean;
};

/** The facts a world's history comes from, the map's among them: whether it has land near a pole or ranges over its cold snow line, how much is sea.
 * By hand (the 3D planet viewer's, docs/PLANET_VIEWER_PLAN.md; else as drawn): its mean warmth, °C, its water, km, its ice ages, its seas' long phase. */
export type HistoryFacts = {
  regime: Regime;
  gravity: number;
  coldLand: boolean;
  sea: number;
  steadied: boolean;
  warmth?: number;
  water?: number;
  iceAges?: IceAges;
  longSea?: 'high' | 'low' | 'level';
};

/**
 * A world's history (TERRAIN_RULES 3.9): an icehouse only with liquid water, a mean warmth of −5 to 20 °C and land for ice to sit on near a pole (or
 * ranges over the snow line); colder, frozen for good; warmer or without that land, a greenhouse. Its ice ages, only in an icehouse: none, mild or
 * strong by its draw, a step stronger without a big moon (its axis free to wander, Laskar et al.); its sea's fall at the last, 30 to 150 m by its
 * land over its ocean (Earth's 120 to 130), never over a twentieth of its water. Its seas' long phase, only with plates (fast plates, swollen young
 * ridges): some hundreds of metres high or low.
 */
export function historyOf(env: Environment, seed: number, facts: HistoryFacts): History {
  const ice = seededRandom(seed, 2012);
  const [draw, reach] = [ice(), ice()];
  const long = seededRandom(seed, 2013);
  const [phase, depth, dried] = [long(), long(), long()];
  const plates = facts.regime === 'plates';
  const wet = hasWater(env);
  const high = facts.longSea ? facts.longSea === 'high' : phase < 0.3;
  const low = facts.longSea ? facts.longSea === 'low' : phase > 0.7;
  const longSea = wet && plates ? (high ? Math.round(100 + 150 * depth) : low ? -Math.round(40 + 60 * depth) : 0) : 0;
  const base = { iceAges: 'none' as IceAges, iceReach: 0, seaFall: 0, longSea, mayHaveDried: wet && plates && dried < 0.05, steadied: facts.steadied };
  if (!wet) return { ...base, climate: 'dry', longSea: 0, mayHaveDried: false };
  const warmth = facts.warmth ?? surfaceTemperature(env);
  // (Ice ages by hand: whatever its climate would be, it has them.)
  if (!facts.iceAges || facts.iceAges === 'none') {
    if (warmth < -5) return { ...base, climate: 'frozen' };
    if (warmth > 20 || !facts.coldLand) return { ...base, climate: 'greenhouse' };
  }
  const steps: IceAges[] = ['none', 'mild', 'strong'];
  const iceAges = facts.iceAges ?? steps[Math.min(2, (draw < 0.3 ? 0 : draw < 0.7 ? 1 : 2) + (facts.steadied ? 0 : 1))]!;
  if (iceAges === 'none') return { ...base, climate: 'icehouse' };
  // (Its ice sits on its land, its sea gives the water: the more land over the less sea, the further it falls.)
  const land = Math.min(1.5, Math.max(0.25, (1 - facts.sea) / Math.max(0.05, facts.sea) / (0.29 / 0.71)));
  const fall = Math.min(150, Math.max(30, (iceAges === 'strong' ? 125 : 60) * land));
  return {
    ...base,
    climate: 'icehouse',
    iceAges,
    iceReach: Math.round((iceAges === 'strong' ? 15 : 10) + 5 * reach),
    seaFall: Math.round(Math.min(fall, 50 * (facts.water ?? waterLayer(env, seed, facts.regime, facts.gravity)))),
  };
}
