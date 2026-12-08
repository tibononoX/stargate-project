// Real worlds our own gate is looked at on (GateTool.tsx, models/WorldLight.tsx): found by trying seeds, as the game rolls them, and moments of their own days. Pure.
import { seededPlanet, skyClock, starSystem, weatherAt, type Environment } from '@stargate/shared';
import { timeAt } from '../lib/look.ts';

export type World = { label: string; seed: number; env: Environment; earth?: true };

const WANTED: { label: string; ok: (env: Environment, seed: number) => boolean }[] = [
  { label: 'Forest, a platform', ok: (e) => e.biome === 'forest' && e.mount === 'ramp' },
  { label: 'Desert, a platform', ok: (e) => e.biome === 'desert' && e.mount === 'ramp' },
  { label: 'Ice, in the ground', ok: (e) => e.biome === 'ice' && e.mount === 'buried' },
  { label: 'Plains, in the ground', ok: (e) => e.biome === 'plains' && e.mount === 'buried' },
  { label: 'Volcanic', ok: (e) => e.biome === 'volcanic' && e.mount === 'ramp' },
  { label: 'Two suns', ok: (e, seed) => starSystem(e, seed).layout === 'close pair' && e.mount === 'ramp' && e.atmosphere.pressure > 0.4 && e.biome !== 'undersea' },
  { label: 'A cave', ok: (e) => e.biome === 'cavern' },
];

/** What the tools call them, Earth's gate room last. */
export const WORLDS = [...WANTED.map((w) => w.label), "Earth, the SGC's ramp"] as const;
const found = new Map<number, World>();
/** One of them: the first seed that has such a world. */
export function worldOf(i: number): World {
  const was = found.get(i);
  if (was) return was;
  const wanted = WANTED[i];
  let seed = 1;
  while (wanted && seed < 20_000 && (seededPlanet(seed).day.locked !== undefined || !wanted.ok(seededPlanet(seed), seed))) seed++;
  const world: World = wanted ? { label: wanted.label, seed, env: seededPlanet(seed) } : { label: WORLDS.at(-1)!, seed: 1, env: seededPlanet(1), earth: true };
  found.set(i, world);
  return world;
}

export const MOMENTS = {
  day: 'Day, the sun on it',
  behind: 'Day, the sun behind it',
  dusk: 'Dusk',
  night: 'Night',
} as const;
export type MomentName = keyof typeof MOMENTS;

/** A fixed day, so that a moment is the same again after a change. */
const TODAY = 1_796_500_000_000;

/** A world's own moment of a kind, under a sky as open as its first dozen days have (`ahead`: the sun before the viewer, behind the gate). */
export function momentOf({ env, seed }: World, kind: MomentName): number {
  let best = { at: TODAY, miss: Infinity };
  for (let day = 0; day < 12; day++)
    for (let hour = 0; hour < 24; hour += 0.25) {
      const at = timeAt(env, hour, day, TODAY);
      const { sun } = skyClock(env, seed, at);
      const high = { day: 38, behind: 25, dusk: 2.5, night: -22 }[kind];
      const side = kind === 'day' ? Math.max(0, sun.ahead + 0.3) : kind === 'behind' ? Math.max(0, 0.5 - sun.ahead) : kind === 'dusk' && hour < 12 ? 1 : 0;
      const miss = Math.abs(sun.altitude - high) / 20 + 2 * side + 1.5 * weatherAt(env, seed, at).cover;
      if (miss < best.miss) best = { at, miss };
    }
  return best.at;
}
