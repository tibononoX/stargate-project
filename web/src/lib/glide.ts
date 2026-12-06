// Numbers that follow others gently (the owner's request, 2026-12-06: "make them change smoothly and gently"): the
// weather's are worked out every second or two (PlanetScene's sky ticks), the clouds drawn from them dozens of times a
// second; given as they come, the clouds changed in steps. Pure.

/** `from` moved `share` of the way to `to`: every number in them; what isn't a number, as `to` has it. */
export function towards<T>(from: T, to: T, share: number): T {
  if (typeof to === 'number') return (typeof from === 'number' && Number.isFinite(from) ? from + (to - from) * share : to) as T;
  if (Array.isArray(to)) return (Array.isArray(from) && from.length === to.length ? to.map((v, i) => towards(from[i], v, share)) : to) as T;
  if (to !== null && typeof to === 'object' && from !== null && typeof from === 'object')
    return Object.fromEntries(Object.entries(to).map(([k, v]) => [k, towards((from as Record<string, unknown>)[k], v, share)])) as T;
  return to;
}

/** How long each of the two stages takes to go most of the way, s: about as long as the longest wait between two ticks. */
const TAKES = 1.5;

/**
 * What is shown of numbers given now and then: it follows them in two stages, so that it neither jumps nor jerks when
 * new ones come (given every two seconds, it changes at an even pace).
 */
export class Glide<T> {
  private near: T;
  now: T;

  constructor(first: T) {
    this.near = first;
    this.now = first;
  }

  /** Straight there: something else was picked (another world, another weather). */
  jump(to: T): T {
    this.near = to;
    return (this.now = to);
  }

  /** `seconds` on, following `to`. */
  step(to: T, seconds: number): T {
    const share = 1 - Math.exp(-Math.max(0, seconds) / TAKES);
    this.near = towards(this.near, to, share);
    return (this.now = towards(this.now, this.near, share));
  }
}
