// The gusts crossing the view, on what falls (the owner, 2026-12-07: "the falling rain, hail and snow visuals should also convey
// these gusts visually, right now everything on the screen follow the same direction and changes at the same time"). A
// gust is a front: it reaches the side the wind blows from first, crosses, and goes on; what falls leans, races and thickens as
// it comes, and thins out behind it, as it is heard to (lib/ambience/score.ts sheetOf). The gusts are the ones the
// sound blows and the plants bend under (shared weather.ts `gustFactor`), a few seconds of them, past and to come, given to the
// shader that draws the drops (lib/glGround.ts FS_DROPS): each place in the view takes the moment that is there. Pure.
import { gustFactor } from '@stargate/shared';

/** The gusts kept: one every so often (ms), so many of them, the present moment this far in (s). */
export const TRAIL = { every: 250, count: 34, before: 4 } as const;

/** The gusts (1: the mean wind) from 4 s ago to 4 s on, and how far past the first `lag` (in steps) the moment is. */
export type Gusts = { at: Float32Array; lag: number };

/** Still air, or a steady wind. */
export const STEADY: Gusts = { at: new Float32Array(TRAIL.count).fill(1), lag: 0 };

/** Keeps the gusts about the moment: one more is worked out every quarter of a second, not all of them at each frame. */
export class GustTrail {
  private of = { seed: NaN, intensity: NaN, first: NaN };
  private readonly kept: Gusts = { at: new Float32Array(TRAIL.count), lag: 0 };

  /** The gusts about `ms` (server time) in a planet's wind. */
  about(seed: number, intensity: number, ms: number): Gusts {
    const { of, kept } = this;
    const first = Math.floor(ms / TRAIL.every) - (TRAIL.before * 1000) / TRAIL.every;
    const gust = (k: number) => gustFactor(seed, (first + k) * TRAIL.every, intensity);
    const on = first - of.first;
    if (of.seed !== seed || of.intensity !== intensity || !(on >= 0 && on < TRAIL.count)) for (let k = 0; k < TRAIL.count; k++) kept.at[k] = gust(k);
    else if (on > 0) {
      kept.at.copyWithin(0, on);
      for (let k = TRAIL.count - on; k < TRAIL.count; k++) kept.at[k] = gust(k);
    }
    this.of = { seed, intensity, first };
    kept.lag = ms / TRAIL.every - Math.floor(ms / TRAIL.every);
    return kept;
  }
}

/** The gusts `later` seconds from the moment (the shader's `gustAt`). */
export function gustLater({ at, lag }: Gusts, later: number): number {
  const x = Math.min(TRAIL.count - 1.001, Math.max(0, ((later + TRAIL.before) * 1000) / TRAIL.every + lag));
  const i = Math.floor(x);
  return at[i]! + (at[i + 1]! - at[i]!) * (x - i);
}

/** The farthest from the moment a place in the view can be (s): the trail holds it, and what is looked at around it. */
export const MOST_LATER = 3.4;

/**
 * How much later (s) each px to the right takes a gust: the front sweeps by as the sheets do (`sweep`, px/s, right positive), slower
 * far off; a place upwind is ahead of the moment.
 */
export const frontPace = (sweep: number, near: boolean) => 1 / ((Math.abs(sweep) < 60 ? Math.sign(sweep || 1) * 60 : sweep) * (near ? 1.5 : 0.8));
