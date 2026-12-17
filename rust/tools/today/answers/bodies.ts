// A star system's other planets and its moons as worlds of their own (web/src/tuner/camera/otherWorld.ts): what each is, for 60 seeds and more; and of a few, their
// maps whole, their numbers, the place drawn on them. `bodies.jsonl`, `maps/<seed>-<which>`, `lands.jsonl`.
import { seededPlanet, starSystem, systemBodies } from '@stargate/shared';
import { globePlan } from '../../../../web/src/tuner/camera/globeMap.ts';
import { latLonOnPlanet, ownMoon, type OwnWorld, wayOnPlanet, worldOfMoon, worldOfPlanet } from '../../../../web/src/tuner/camera/otherWorld.ts';
import { worldMap } from '../../../../web/src/tuner/camera/worldMap.ts';
import { STORED } from './facts.ts';
import type { Out } from './out.ts';

/** Those whose maps are written out: their system's seed, and which of it (its place among the planets, or a moon's name). */
export const LANDS: readonly (readonly [number, number | string])[] = [
  [3000, 'planet-3000-3-moon-3'], [66, 2], [161, 3], [5, 0], [107, 'planet-107-4-4'], [66, 'planet-66-4-1'],
];
/** As the gates' worlds' maps are kept (maps.ts). */
const SMALL = 32;

export function bodies(out: Out, many: number): void {
  const put = out.lines('bodies');
  for (const seed of new Set([...STORED, ...Array.from({ length: many }, (_, k) => k + 1)])) {
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    const map = systemBodies(system, env, seed);
    system.planets.forEach((_, k) => put(told(seed, k, worldOfPlanet(seed, k))));
    for (const b of map.bodies) if (b.role === 'moon' && !b.gate) put(told(seed, b.id, ownMoon(system, env, seed, b, b.parent ? (map.byId.get(b.parent) ?? null) : null)));
  }
}
const told = (system: number, which: number | string, own: OwnWorld | null) => {
  const way = own && wayOnPlanet(own.seed, 0.4, 2.1);
  return { system, which: String(which), own: own ?? undefined, way, back: way && own && latLonOnPlanet(own.seed, way) };
};

export function lands(out: Out): void {
  const put = out.lines('lands');
  for (const [seed, which] of LANDS) {
    const own = (typeof which === 'string' ? worldOfMoon(seed, which) : worldOfPlanet(seed, which))!;
    const age = starSystem(seededPlanet(seed), seed).star.age;
    out.parted(`maps/${seed}-${which}`, globePlan(own.env, own.seed, own.body, age, SMALL, {}, own.orbit));
    const at = wayOnPlanet(own.seed, 0.5, -1.2);
    put({ system: seed, which: String(which), drawn: worldMap(seed, {}, { body: which, at: null }).placed, down: worldMap(seed, {}, { body: which, at }).placed });
  }
}
