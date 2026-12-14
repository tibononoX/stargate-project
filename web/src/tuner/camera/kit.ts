// What a world can have, worked out once from its facts (docs/biomes-plan/02, "A world's kit"; phase 1): liquid water, plants, alien life. Play in 3D's
// own: the 2D game reads the shared `planetBody`'s life, by its gate's biome, which is not changed for this (CLAUDE.md: the 2D game is a separate game).
import { ALIEN_BIOMES, hasWater, seededRandom, surfaceTemperature, type Environment, type PlanetBody } from '@stargate/shared';

export type Kit = {
  /** Liquid water: seas, lakes, rivers, rain, snow and ice. A world of lava from pole to pole has its water as steam (geology.ts `seaShare`). */
  water: boolean;
  /** Plants on its land: grass, shrubs and trees. */
  plants: boolean;
  /** Its life of no Earth's (the five alien families, the biomes plan's part 04): drawn as the Earth's till its phase 10. */
  alien: boolean;
};
/**
 * So much oxygen in its air, and liquid water, and it has plants (the owner's decision B1, 2026-12-12, "Air and water decide": only something living keeps
 * that much there; two thirds of the worlds without complex life have it). Not on a crystal world, whose microbes are its life.
 */
export const OXYGEN_FOR_PLANTS = 0.1;
/** What its bare ground is made of, for its colours (the rules' section 7, the biomes plan's part 04): airless, a Titan, a Mars (a thin carbon dioxide air). */
export type GroundKind = 'airless' | 'titan' | 'mars' | null;
export function groundKind(env: Environment): GroundKind {
  const { pressure, gases } = env.atmosphere;
  if (pressure < 0.003) return 'airless';
  if (surfaceTemperature(env) < -120) return 'titan';
  if (pressure < 0.1 && gases.co2 > 0.5) return 'mars';
  return null;
}
/**
 * How red its weathered ground is, 0 to 1 (the rules' section 7: rust needs free oxygen, the early Earth's ground stayed grey; a thin carbon dioxide air,
 * a Mars's, makes a trace of it under its star's ultraviolet and rusts its dust slowly red). Some 2 % of the Earth's oxygen does it, as red beds show.
 */
export function rustOf(env: Environment): number {
  if (groundKind(env) === 'mars') return 1;
  const t = Math.min(1, Math.max(0, (env.atmosphere.gases.o2 - 0.0005) / 0.0045));
  return t * t * (3 - 2 * t);
}
/**
 * Its kit as the chain and the shaders read it (cover.ts `coverWeights`, worldGlsl.ts `kit_` and `rust_`): 1 where it has no liquid water, 1 where it
 * has no plants; on a world without water, the summer under which its ice lies (a Mars's caps, water ice and its air's own frost: its coldest `CAPS` of
 * land, and only where even its summer stays under `FROST`; an airless world of ice's, `ICY`; none on any other: no vapour of their air freezes, a Titan's lakes wait on phase 11) and the height over which its old high ground lies (the lowest `LOW` of its land under it, an
 * airless world's 12 to 32 %, the Moon's seas 17 %: rule 2.5), m over its sea's level; how red its ground is (`rustOf`); under what height its old
 * seas' floors lie, where it has air (its lowest `OLD_SEA` of land; the biomes plan's part 04: hollows in its lower half), none else.
 */
export type KitNumbers = { noWater: number; noPlants: number; caps: number; high: number; rust: number; oldSea: number };
export const NO_SEA = -99_999;
export const EARTHLIKE: KitNumbers = { noWater: 0, noPlants: 0, caps: -999, high: 0, rust: 1, oldSea: NO_SEA };
export const CAPS = 0.02;
export const FROST = -40;
export const LOW = 1 / 3;
export const OLD_SEA = 0.1;
/**
 * An airless world of ice (the ice biome, beyond a tenth of Earth's light: one of a system's other planets, neighbours.ts; no gate's world is one): its crust
 * water ice, its frost gone to its coldest ground, a dark lag left where it is warmer (Callisto's frost on its cold heights, its dark plains; Ganymede's
 * frost caps and its bright terrain, some two thirds of it: Patterson et al. 2010; Europa ice all over). Ice lies on so much of it, its coldest first, by
 * its own draw (stream 62): `least` to all of it.
 */
export const ICY = { least: 0.3 } as const;
/** Its numbers, from its map's first level (its heights and its summers: four numbers a cell each). */
export function kitNumbers(kit: Kit, cells: Float32Array, climate: Float32Array, env: Environment, seed: number): KitNumbers {
  const rust = rustOf(env);
  if (kit.water) return { ...EARTHLIKE, noPlants: kit.plants ? 0 : 1, rust };
  const n = cells.length / 4;
  const heights = Float32Array.from({ length: n }, (_, c) => cells[c * 4]!).sort();
  const summers = Float32Array.from({ length: n }, (_, c) => cells[c * 4 + 1]! + climate[c * 4]!).sort();
  const kind = groundKind(env);
  const low = kind === 'airless' ? 0.12 + 0.2 * seededRandom(seed, 61)() : LOW;
  const sea = kind !== 'airless' && kind !== 'titan' ? heights[Math.floor(OLD_SEA * (n - 1))]! : NO_SEA;
  const icy = ICY.least + (1 - ICY.least) * seededRandom(seed, 62)();
  const caps = kind === 'mars' ? Math.min(FROST, summers[Math.floor(CAPS * (n - 1))]!) : kind === 'airless' && env.biome === 'ice' ? (icy > 0.99 ? 999 : summers[Math.floor(icy * (n - 1))]!) : -999;
  return { noWater: 1, noPlants: 1, caps, high: heights[Math.floor(low * (n - 1))]!, rust, oldSea: sea };
}
/** Its kit; `life`: its life as set by hand (the planet viewer's numbers), over what its facts say. */
export function kitOf(env: Environment, body: Pick<PlanetBody, 'life' | 'regime'>, life?: PlanetBody['life']): Kit {
  const water = hasWater(env) && body.regime !== 'heatpipe';
  const grows = life !== undefined ? life === 'complex' : env.biome !== 'crystal' && (body.life === 'complex' || env.atmosphere.gases.o2 >= OXYGEN_FOR_PLANTS);
  return { water, plants: water && grows, alien: (ALIEN_BIOMES as readonly string[]).includes(env.biome) };
}
