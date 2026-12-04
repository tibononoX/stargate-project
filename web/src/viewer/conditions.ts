// The scene viewer's pure parts (web/viewer.html, a development page): the moment its sliders pick, and the
// gas giant it forces. Tested.
import { GIANT_KINDS, gasGiant, type Environment, type GasGiant, type GiantKind } from '@stargate/shared';

/**
 * The server time at a planet hour (0-24) of a day `days` from today's (moons move from day to day): the
 * planet's own day length and offset, so the sky shows exactly that hour.
 */
export function timeAt(env: Environment, hour: number, days: number, now = Date.now()): number {
  const dayMs = env.day.minutes * 60_000;
  const today = Math.floor(now / dayMs + env.day.offset);
  return (today + days + hour / 24 - env.day.offset) * dayMs;
}

/** What the viewer asks of the gas giant: the seed's, none, or one of a kind placed by hand. */
export type GiantChoice =
  | { mode: 'seed' }
  | { mode: 'none' }
  | { mode: 'kind'; kind: GiantKind; size: number; altitude: number; across: number; tilt: number };

/** A giant of a kind, its bands, storm and rings taken from the first seed that rolls one. */
export function giantOfKind(kind: GiantKind): GasGiant {
  for (let seed = 1; seed < 100_000; seed++) {
    const g = gasGiant(seed);
    if (g?.kind === kind) return g;
  }
  throw new Error(`no ${kind} giant`);
}

/** The giant to draw for a choice: undefined lets the scene use the seed's. */
export function giantFor(choice: GiantChoice): GasGiant | null | undefined {
  if (choice.mode === 'seed') return undefined;
  if (choice.mode === 'none') return null;
  const base = giantOfKind(choice.kind);
  const orbit = choice.size >= 280 ? 'very close' : choice.size >= 120 ? 'close' : 'far';
  return { ...base, orbit, size: choice.size, altitude: choice.altitude, across: choice.across, tilt: choice.tilt };
}

export { GIANT_KINDS };
