// Which planet the free camera's world is: its seed, its environment, its body, its gate's address; the gate's world, or another planet of its system
// (docs/real-sky-plan/10 phase 8). Pure.
import { planetBody, seededPlanet, starSystem, systemBodies, type Environment } from '@stargate/shared';
import { gateOfSeed } from './gates.ts';
import type { MapOrbit, V3 } from './globeMap.ts';
import { wayOnPlanet, worldOfMoon, worldOfPlanet } from './otherWorld.ts';
import { ROCK_UNDER } from './rock.ts';

/** Seed 3000's, or the world asked for (`?seed=`: docs/LAND_UP_CLOSE_PLAN.md phase 0, the owner's D1): read before anything bakes its radius into a shader. */
export const DEFAULT_SEED = 3000;
const params = typeof location === 'undefined' ? null : new URLSearchParams(location.search);
const asked = Number(params?.get('seed') ?? NaN);
/** Its star system's seed: its gate's world's. */
export const SYSTEM_SEED = Number.isInteger(asked) && asked >= 0 ? asked : DEFAULT_SEED;
/** The gate's world, as the game has it: what its system is made from. */
export const GATE_WORLD = seededPlanet(SYSTEM_SEED);
/** The gate's world's place in its system's planets (the giant it goes round, if it is a giant's moon). */
export const GATE_INDEX = starSystem(GATE_WORLD, SYSTEM_SEED).planets.findIndex((p) => p.gate);
/**
 * Which other planet of the system the page's world is (`?body=`, its place in the system's planets, from 0 nearest its star: docs/real-sky-plan/10 phase
 * 8), as its gate's world's system makes it (neighbours.ts `worldOfPlanet`); none, the gate's world: not asked, the gate's world itself, a giant, none such.
 * Or which moon (`?body=` its id on the system map: docs/real-sky-plan/11 phase 5), one big enough for a page (rock.ts ROCK_UNDER and over; the smaller
 * ones are rocks in the scene), its world as phase 1 made it (otherWorld.ts `worldOfMoon`).
 */
const asked_ = params?.get('body') ?? null;
const moonAsked = asked_ !== null && !/^\d+$/.test(asked_) ? asked_ : null;
const moonWorld = moonAsked ? worldOfMoon(SYSTEM_SEED, moonAsked) : null;
const own = moonAsked ? (moonWorld && moonWorld.body.radiusKm * 1000 >= ROCK_UNDER ? moonWorld : null) : asked_ !== null ? worldOfPlanet(SYSTEM_SEED, Number(asked_)) : null;
export const INDEX: number | null = own && !moonAsked ? Number(asked_) : null;
/** The moon the page's world is, by its id on the system map; none, a planet. */
export const MOON: string | null = own && moonAsked ? moonAsked : null;
/** Which world of the system the page's is: another planet's place in its planets, a moon's id; none, the gate's world. */
export const WHICH: number | string | null = MOON ?? INDEX;
/** Whether its gate stands on it: the gate's world's; none on another planet or a moon, which one comes to by ship. */
export const GATED = WHICH === null;
/** The world's own seed (the gate's world's, or another planet's own: neighbours.ts neighbourSeed), what its land, its weather, its look are drawn from. */
export const SEED = own ? own.seed : SYSTEM_SEED;
/** Its world, as the game has it: what its map is made from (its biome first, till TERRAIN_RULES section 0's step 7). */
export const SEEDED = own ? own.env : GATE_WORLD;
export const BODY = own ? own.body : planetBody(SEEDED, SEED);
/** What its map reads of its system (its year, its tides: globeMap.ts MapOrbit), another planet's; the gate's world's map works its own out. */
export const ORBIT: MapOrbit | null = own ? own.orbit : null;
/** A moon's planet, its place in the system's planets: what it goes round. */
export const MOON_OF: number | null = MOON
  ? (() => {
      const system = starSystem(GATE_WORLD, SYSTEM_SEED);
      const bodies = systemBodies(system, GATE_WORLD, SYSTEM_SEED);
      return system.planets.indexOf(bodies.byId.get(bodies.byId.get(MOON)!.parent!)!.planet!);
    })()
  : null;
/** Its place in its system's planets: the gate's world's, or the one asked for; a moon's, its planet's. */
export const HOME_INDEX = INDEX ?? MOON_OF ?? GATE_INDEX;
/**
 * Where one comes down on another planet (`?land=latitude,longitude`, degrees, its longitude east of its prime meridian: neighbours.ts neighbourFrame), as a
 * way on its map (x and z its equator, y its north pole); null: a place drawn as a gate's is.
 */
const land = (params?.get('land') ?? '').split(',').map(Number);
export const LAND: V3 | null = !GATED && land.length === 2 && land.every(Number.isFinite) ? wayOnPlanet(SEED, (land[0]! * Math.PI) / 180, (land[1]! * Math.PI) / 180) : null;
/** Its gate's address and point of origin: on another planet, its system's gate's (none stands there: `GATED`). */
export const GATE = gateOfSeed(SYSTEM_SEED);
/**
 * Its world where its gate stands (place.ts, docs/TERRAIN_PLAN.md phase 6): the seed's own till its planet is made, then its latitude and its biome its
 * gate's place's (`placeWorld`); what is worked out from it told (`onPlaced`).
 */
export let ENV: Environment = SEEDED;
const told: (() => void)[] = [];
export function placeWorld(env: Environment): void {
  ENV = env;
  for (const f of told) f();
}
export const onPlaced = (f: () => void) => void told.push(f);
