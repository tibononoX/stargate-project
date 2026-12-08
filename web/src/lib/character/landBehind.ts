// The far edge of the land's ground behind the gate, px: what one walks on there, what a shadow falls on (lib/character/ground.ts groundOf `land`). Pure.
import type { Biome } from '@stargate/shared';
import { realmOf } from '../realms.ts';
import { SEA_REACH } from '../sea.ts';
import { groundEdge } from '../terrain.ts';

/** The scene whose land lies behind the near ground's edge, up to its horizon (px). */
export type LandBehind = { seed: number; width: number; height: number; biome: Biome; horizon: number };
/** His feet stay this far under the horizon, px. */
const SKYLINE = 12;

export function behindIt({ seed, width, height, biome, horizon }: LandBehind, view: { width: number }): [number, number][] {
  // (On a beach he keeps out of the waves: lib/sea.ts.)
  const wet = biome === 'beach' ? SEA_REACH * Math.min(1, view.width / 638) : 0;
  // (He walks on the land up to the horizon; but not on a sea, nor through a cave's walls.)
  const ends = biome === 'beach' || realmOf({ biome }) ? Infinity : horizon + SKYLINE;
  return groundEdge(seed, view.width, biome, height).map((p) => [(p.x / 100) * width, Math.min(ends, (p.y / 100) * height + wet)]);
}
