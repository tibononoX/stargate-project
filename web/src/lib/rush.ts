// The clouds as the time is moved by hand (the scene viewer's time bar and its faster paces; the owner, 2026-12-06: "If I
// move the time slider too fast, the clouds stops moving"): they go on, or back, as their wind would have carried them
// meanwhile, never faster than the eye follows (however fast it is moved, they keep going); let go, they slow to the
// wind's own pace. Their winds are the moment's. Pure.

/** The fastest they cross the sky as the time is moved, px/s overhead (lib/skyDecks.ts deckSpeed; lower down, less). */
export const RUSH_PX = 160;
/** They catch up with the time moved over about this long, s: moved in steps, they still go evenly. */
const EASES = 0.15;
/** Moved too fast, no more than this much of it (s at their fastest) is left to catch up with: let go, they soon slow down. */
const BEHIND = 0.25;
/** Moved by more than this at once (s), and not just before (ms): another moment picked (a click, another day), not the time moved. */
const FAR = 60;
const PAUSE = 400;
/** At most so many times their wind's pace, however slow it is. */
const MOST = 600;

/** How many times their wind's pace they can go, when that is `speed` px/s. */
export const rushMost = (speed: number) => Math.min(MOST, RUSH_PX / Math.max(0.01, speed));

export class Rush {
  /** How much of the time moved by hand they have gone through, s. */
  gone = 0;
  private owed = 0;
  private moved = -Infinity;

  /** The time was moved by `seconds` (less than 0: back) at `at` (ms). Another moment picked, they stay where they are. */
  move(seconds: number, at: number) {
    const picked = Math.abs(seconds) > FAR && at - this.moved > PAUSE;
    this.moved = at;
    if (!picked) this.owed += seconds;
  }

  /** `dt` s later: how much more of it they go through now, s; at most `most` times the wind's pace. */
  step(dt: number, most: number): number {
    const behind = most * BEHIND;
    this.owed = Math.min(behind, Math.max(-behind, this.owed));
    if (this.owed === 0 || dt <= 0) return 0;
    const all = Math.abs(this.owed) < 0.05;
    const pay = Math.min(most * dt, Math.max(-most * dt, all ? this.owed : this.owed * (1 - Math.exp(-dt / EASES))));
    this.owed -= pay;
    this.gone += pay;
    return pay;
  }
}

/** How far the wind has carried each layer of them, km: right, ahead. */
export class Carried {
  readonly by: [number, number][];
  private moment = NaN;

  constructor(layers: number) {
    this.by = Array.from({ length: layers }, () => [0, 0]);
  }

  /**
   * On to `moment` (ms), where the next picture is, or back to it: one drawn ahead is thrown away when something is picked,
   * and what it was ahead by with it (kept, the clouds raced as a slider was moved). `run`: s of the time moved by hand.
   */
  to(moment: number, winds: readonly (readonly [number, number])[], run = 0) {
    const dt = (Number.isFinite(this.moment) ? Math.min(5, Math.max(-5, (moment - this.moment) / 1000)) : 0) + run;
    this.moment = moment;
    winds.forEach((w, i) => {
      this.by[i]![0] += w[0] * dt;
      this.by[i]![1] += w[1] * dt;
    });
  }
}
