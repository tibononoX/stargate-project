// Which planet the free camera's world is: its seed, its environment, its body, its gate's address; the gate's world, or another planet of its system
// (docs/real-sky-plan/10 phase 8), or a big moon (docs/real-sky-plan/11 phase 5). Pure.
//
// The world is a value (docs/ONE_SYSTEM_PLAN.md phase 1; the owner, 2026-12-15: "Do 2 and 3"): what the page's address asks for first, another world of
// its system in its stead later, in place (`setWorld`). Its values are exported as variables, which every module that imports them sees change; what a
// module makes of them as it loads, it makes again when told (`onWorld`).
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
/** Its gate's address and point of origin: on another planet, its system's gate's (none stands there: `GATED`). */
export const GATE = gateOfSeed(SYSTEM_SEED);

/**
 * Which world of the system is asked for: `body`, none for the gate's world, another planet's place in its system's planets (from 0 nearest its star:
 * docs/real-sky-plan/10 phase 8), or a moon's id on the system map (docs/real-sky-plan/11 phase 5); `land`, where one comes down on it (latitude,
 * longitude, degrees, its longitude east of its prime meridian). The page's address first (`?body=`, `?land=`), then `setWorld`.
 */
export type WorldAsked = { readonly body: string | null; readonly land: readonly [number, number] | null };

/** A world asked for, worked out (each value as the variables below have it): the page's, or one made ahead (globe.ts makeAhead). */
export function worldOf(w: WorldAsked) {
  const moonAsked = w.body !== null && !/^\d+$/.test(w.body) ? w.body : null;
  const moonWorld = moonAsked ? worldOfMoon(SYSTEM_SEED, moonAsked) : null;
  // (A moon too small for a world of its own is the rock it is in the scene: rock.ts ROCK_UNDER; a planet the system has not, a giant: none, the gate's world.)
  const own = moonAsked ? (moonWorld && moonWorld.body.radiusKm * 1000 >= ROCK_UNDER ? moonWorld : null) : w.body !== null ? worldOfPlanet(SYSTEM_SEED, Number(w.body)) : null;
  const index: number | null = own && !moonAsked ? Number(w.body) : null;
  const moon: string | null = own && moonAsked ? moonAsked : null;
  const which: number | string | null = moon ?? index;
  const gated = which === null;
  const seed = own ? own.seed : SYSTEM_SEED;
  const seeded = own ? own.env : GATE_WORLD;
  const moonOf: number | null = moon
    ? (() => {
        const system = starSystem(GATE_WORLD, SYSTEM_SEED);
        const bodies = systemBodies(system, GATE_WORLD, SYSTEM_SEED);
        return system.planets.indexOf(bodies.byId.get(bodies.byId.get(moon)!.parent!)!.planet!);
      })()
    : null;
  return {
    index,
    moon,
    which,
    gated,
    seed,
    seeded,
    body: own ? own.body : planetBody(seeded, seed),
    orbit: (own ? own.orbit : null) as MapOrbit | null,
    moonOf,
    home: index ?? moonOf ?? GATE_INDEX,
    land: !gated && w.land ? wayOnPlanet(seed, (w.land[0] * Math.PI) / 180, (w.land[1] * Math.PI) / 180) : (null as V3 | null),
  };
}
const landAsked = (params?.get('land') ?? '').split(',').map(Number);
/** What the page's address asks for. */
export const FIRST_ASKED: WorldAsked = { body: params?.get('body') ?? null, land: landAsked.length === 2 && landAsked.every(Number.isFinite) ? [landAsked[0]!, landAsked[1]!] : null };
const first = worldOf(FIRST_ASKED);

/** What is asked for now: the address's first, then what `setWorld` placed. */
export let ASKED: WorldAsked = FIRST_ASKED;
/** Which other planet of the system the world is (its place in the system's planets), as its gate's world's system makes it (otherWorld.ts `worldOfPlanet`); none, the gate's world or a moon. */
export let INDEX: number | null = first.index;
/** The moon the world is, by its id on the system map, one big enough for a world (rock.ts ROCK_UNDER and over); none, a planet. */
export let MOON: string | null = first.moon;
/** Which world of the system it is: another planet's place in its planets, a moon's id; none, the gate's world. */
export let WHICH: number | string | null = first.which;
/** Whether its gate stands on it: the gate's world's; none on another planet or a moon, which one comes to by ship. */
export let GATED = first.gated;
/** The world's own seed (the gate's world's, or another planet's own: neighbours.ts neighbourSeed), what its land, its weather, its look are drawn from. */
export let SEED = first.seed;
/** Its world, as the game has it: what its map is made from (its biome first, till TERRAIN_RULES section 0's step 7). */
export let SEEDED = first.seeded;
export let BODY = first.body;
/** What its map reads of its system (its year, its tides: globeMap.ts MapOrbit), another planet's; the gate's world's map works its own out. */
export let ORBIT = first.orbit;
/** A moon's planet, its place in the system's planets: what it goes round. */
export let MOON_OF = first.moonOf;
/** Its place in its system's planets: the gate's world's, or the one asked for; a moon's, its planet's. */
export let HOME_INDEX = first.home;
/** Where one comes down on another planet, as a way on its map (x and z its equator, y its north pole); null: a place drawn as a gate's is. */
export let LAND = first.land;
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

const switched: (() => void)[] = [];
const keepers: (() => () => void)[] = [];
/**
 * What a module made of the world, made again when another is placed in its stead (`setWorld`): each told in the order it asked, a module's after those
 * it imports (theirs first made again). And `keep`: what it holds of the world as it is now, answered by what puts it back (`keepWorld`: worldBound.test.ts
 * holds each module to both).
 */
export const onWorld = (again: () => void, keep: () => () => void) => {
  switched.push(again);
  keepers.push(keep);
};
/**
 * Another world of the system placed in the page's stead, in place (docs/ONE_SYSTEM_PLAN.md): its values set, every module holding something made of
 * the world told (`onWorld`), then what is worked out from its environment (`onPlaced`), till its place is worked out again.
 */
export function setWorld(w: WorldAsked): void {
  const next = worldOf(w);
  ASKED = w;
  [INDEX, MOON, WHICH, GATED, SEED, SEEDED, BODY, ORBIT, MOON_OF, HOME_INDEX, LAND] = [next.index, next.moon, next.which, next.gated, next.seed, next.seeded, next.body, next.orbit, next.moonOf, next.home, next.land];
  ENV = SEEDED;
  for (const f of switched) f();
  for (const f of told) f();
}

/** A world as every module has it, all that each holds of it: what puts each back. */
export type Kept = readonly (() => void)[];
/** The page's world kept as it is, every module's (docs/ONE_SYSTEM_PLAN.md phase 4): placed again by `placeKept`, as it was then. */
export function keepWorld(): Kept {
  const [a, i, m, wh, g, s, sd, b, o, mo, h, l, e] = [ASKED, INDEX, MOON, WHICH, GATED, SEED, SEEDED, BODY, ORBIT, MOON_OF, HOME_INDEX, LAND, ENV];
  const own = () => {
    [ASKED, INDEX, MOON, WHICH, GATED, SEED, SEEDED, BODY, ORBIT, MOON_OF, HOME_INDEX, LAND, ENV] = [a, i, m, wh, g, s, sd, b, o, mo, h, l, e];
  };
  return [own, ...keepers.map((k) => k())];
}
/** A kept world placed in the page's stead again: a few microseconds, nothing made, nothing told (`onPlaced`). */
export function placeKept(kept: Kept): void {
  for (const back of kept) back();
}
let aside = 0;
/** Whether a world is being placed aside (`apart`), not the page's: what follows the page's world alone is not told. */
export const isApart = () => aside > 0;
/** Another world placed by `f`, kept as it left it, the page's own put back: the page goes on as if nothing had been placed. */
export function apart<T>(f: () => T): { kept: Kept; got: T } {
  const own = keepWorld();
  aside++;
  try {
    const got = f();
    return { kept: keepWorld(), got };
  } finally {
    aside--;
    placeKept(own);
  }
}
/** What another world's modules say, or are asked to work out, as if it were the page's: placed for `f` alone, kept again after as `f` left it, the page's own put back. */
export function within<T>(world: { kept: Kept }, f: () => T): T {
  const own = keepWorld();
  placeKept(world.kept);
  try {
    return f();
  } finally {
    world.kept = keepWorld();
    placeKept(own);
  }
}
