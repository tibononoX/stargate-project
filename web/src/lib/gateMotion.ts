// How the gate's moving parts move when the graphics card draws it (docs/GL_PLAN.md phase 3): as the browser moves
// them in the art (features/gate/art), with the same CSS transitions worked out here: the ring's turn
// (Ring.tsx), the lock chevron pulled in (LockChev.tsx, and the lit one: Chevrons.tsx ChevNine), the iris's blades
// (Iris.tsx, iris.css). A transition changed on its way starts from where it is; turned back to where it came from,
// it takes only as long as it went (CSS Transitions' reversing shortening factor).

/** A CSS `cubic-bezier(x1, y1, x2, y2)` timing function: progress in time (0-1) to progress in value. */
export function cubicBezier(x1: number, y1: number, x2: number, y2: number): (t: number) => number {
  // The curve's polynomials in its parameter u: x(u), y(u), and x's slope.
  const cx = 3 * x1;
  const bx = 3 * (x2 - x1) - cx;
  const ax = 1 - cx - bx;
  const cy = 3 * y1;
  const by = 3 * (y2 - y1) - cy;
  const ay = 1 - cy - by;
  const x = (u: number) => ((ax * u + bx) * u + cx) * u;
  const y = (u: number) => ((ay * u + by) * u + cy) * u;
  const dx = (u: number) => (3 * ax * u + 2 * bx) * u + cx;
  return (t: number) => {
    if (t <= 0) return 0;
    if (t >= 1) return 1;
    // The parameter whose x is t: Newton's method, then halving where the slope is too flat.
    let u = t;
    for (let i = 0; i < 8; i++) {
      const err = x(u) - t;
      if (Math.abs(err) < 1e-7) return y(u);
      const d = dx(u);
      if (Math.abs(d) < 1e-6) break;
      u -= err / d;
    }
    let lo = 0;
    let hi = 1;
    u = t;
    for (let i = 0; i < 40; i++) {
      const v = x(u);
      if (Math.abs(v - t) < 1e-7) break;
      if (v < t) lo = u;
      else hi = u;
      u = (lo + hi) / 2;
    }
    return y(u);
  };
}

export const linear = (t: number) => Math.min(1, Math.max(0, t));

/** The ring's turn (Ring.tsx): its duration is the gate state's. */
export const RING_EASE = cubicBezier(0.12, 0, 0.8, 1);
/** The ring turns about the art's centre (`transform-origin: center` of the 800 × 800 view box). */
export const RING_CENTRE = [400, 400] as const;

/** The iris's blades (iris.css): turned in by 60° to close, over 3 s, each about a point of its own. */
export const IRIS = { ms: 3000, ease: cubicBezier(0.3, 0.4, 0.8, 0.6), closed: -60 } as const;

/**
 * The lock chevron pulled in (LockChev.tsx: 400 ms; the lit one, Chevrons.tsx ChevNine: 300 ms; linear): its top
 * part up by 0.4 % of the 800 view box, its bottom part down by 1.5 %, in the art's units.
 */
export const LOCK = { ms: 400, litMs: 300, top: -0.004 * 800, bottom: 0.015 * 800 } as const;

/** One value moved as a CSS transition moves it. */
export class Tween {
  private from: number;
  private to: number;
  private start = 0;
  private duration = 0;
  private ease: (t: number) => number = linear;
  /** Where a transition turned back would end (the reversing-adjusted start value). */
  private back: number;
  /** How much of a whole transition this one is (the reversing shortening factor). */
  private factor = 1;

  constructor(value: number) {
    this.from = value;
    this.to = value;
    this.back = value;
  }

  /** Its value at `now` (ms). */
  value(now: number): number {
    if (this.duration <= 0 || now >= this.start + this.duration) return this.to;
    if (now <= this.start) return this.from;
    return this.from + (this.to - this.from) * this.ease((now - this.start) / this.duration);
  }

  /** Whether it is still on its way at `now`. */
  moving(now: number): boolean {
    return this.duration > 0 && now < this.start + this.duration && this.from !== this.to;
  }

  /** Where it is going. */
  get target(): number {
    return this.to;
  }

  /** Sent to `to` at `now`, as a transition of `ms` (0: at once) and timing `ease`. */
  set(to: number, now: number, ms: number, ease: (t: number) => number) {
    if (to === this.to) return;
    const running = this.moving(now);
    const here = this.value(now);
    if (ms <= 0) {
      this.from = this.to = this.back = to;
      this.duration = 0;
      this.factor = 1;
      return;
    }
    if (running && to === this.back) {
      // Turned back: as long as it went, scaled by how far its timing had taken it.
      const progress = this.ease((now - this.start) / this.duration);
      const factor = Math.min(1, Math.max(0, Math.abs(progress * this.factor + 1 - this.factor)));
      this.back = this.to;
      this.factor = factor;
      this.duration = ms * factor;
    } else {
      this.back = here;
      this.factor = 1;
      this.duration = ms;
    }
    this.from = here;
    this.to = to;
    this.start = now;
    this.ease = ease;
  }
}
