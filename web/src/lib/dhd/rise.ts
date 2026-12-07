// How the dialling panel (the DHD's, the SGC's keyboard) slides up from the window's foot and back down, with its drawer and its buttons (app.css:
// 500 ms, CSS's own ease). Pure.
import { cubicBezier } from '../gateMotion.ts';

const MS = 500;
const EASE = cubicBezier(0.25, 0.1, 0.25, 1);

/** What of the drawer shows put away, px. */
export const SHOWN = 22;

export class Rise {
  private open: boolean;
  private from: number;
  private since = -Infinity;
  /** How far up it is: 0 put away, 1 up. */
  at: number;

  constructor(open: boolean) {
    this.open = open;
    this.at = this.from = open ? 1 : 0;
  }

  /** Brought on to `now`; `still`: at once (the player wants less motion). */
  step(open: boolean, now: number, still: boolean): number {
    if (open !== this.open) {
      this.open = open;
      this.from = this.at;
      this.since = still ? -Infinity : now;
    }
    const to = open ? 1 : 0;
    this.at = this.from + (to - this.from) * EASE(Math.min(1, (now - this.since) / MS));
    return this.at;
  }
}

export const wantsStill = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;
