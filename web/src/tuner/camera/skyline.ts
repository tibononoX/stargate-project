// What the land and its thick woods hide of what stands farther off (docs/land-up-close-plan/12-the-trees.md): on foot most of the trees drawn to ten
// kilometres are behind a hill or a nearer wood, and those that are cost the graphics card as much as the others. In so many ways round the eye, how steeply
// one must look up to see over all that is nearer: asked from the nearest to the farthest, of each tile of trees (glWoods.ts `look`). On the safe side: what
// hides is taken as low as it may be, what is hidden as high. Pure.

/** The ways round the eye. */
const WAYS = 256;
const TURN = WAYS / (2 * Math.PI);

export class Skyline {
  private readonly up = new Float32Array(WAYS);
  /**
   * In each way, as it rose: how far off what made it rise ends, m, and how steep it was then (`behind`, asked once all is in: the owner's request, 2026-12-13,
   * nothing drawn that cannot be seen). Both only grow along each way.
   */
  private readonly ends: number[][] = Array.from({ length: WAYS }, () => []);
  private readonly ups: number[][] = Array.from({ length: WAYS }, () => []);
  constructor() {
    this.clear();
  }
  clear() {
    this.up.fill(-Infinity);
    for (let w = 0; w < WAYS; w++) this.ends[w]!.length = this.ups[w]!.length = 0;
  }
  /**
   * Whether what is (x, z) off the eye, `round` m round that at most, its top `top` m over the eye, is wholly under what was put in nearer than it (`stands`),
   * asked once it is all in, of what was not asked as it went (rocks, grass...).
   */
  behind(x: number, z: number, round: number, top: number): boolean {
    const off = Math.hypot(x, z);
    if (off <= round * 1.01) return false;
    const near = off - round;
    const steep = top / (top > 0 ? near : off + round);
    const [at, wide] = [Math.atan2(z, x) * TURN, Math.asin(round / off) * TURN];
    for (let k = Math.floor(at - wide), end = Math.floor(at + wide); k <= end; k++) {
      const w = ((k % WAYS) + WAYS) % WAYS;
      const [ends, ups] = [this.ends[w]!, this.ups[w]!];
      // (The last time it rose with what ends nearer than this begins.)
      let [lo, hi] = [0, ends.length];
      while (lo < hi) {
        const mid = (lo + hi) >> 1;
        if (ends[mid]! <= near) lo = mid + 1;
        else hi = mid;
      }
      if (lo === 0 || ups[lo - 1]! <= steep) return false;
    }
    return true;
  }
  /** Whether what is (x, z) off the eye, `round` m round that at most, its top `top` m over the eye, is wholly under what is nearer. */
  hides(x: number, z: number, round: number, top: number): boolean {
    const off = Math.hypot(x, z);
    if (off <= round * 1.01) return false;
    const steep = top / (top > 0 ? off - round : off + round);
    const [at, wide] = [Math.atan2(z, x) * TURN, Math.asin(round / off) * TURN];
    for (let k = Math.floor(at - wide), end = Math.floor(at + wide); k <= end; k++) if (this.up[((k % WAYS) + WAYS) % WAYS]! <= steep) return false;
    return true;
  }
  /** What is (x, z) off the eye, nowhere under `high` m over the eye within `half` m of that: it hides what is farther, in the ways it fills wholly. */
  stands(x: number, z: number, half: number, high: number) {
    const off = Math.hypot(x, z);
    if (off <= half * 1.01) return;
    // (Where each way through it passes its middle: never farther than that.)
    const steep = high / (high > 0 ? Math.hypot(off, half) : off);
    const [at, wide] = [Math.atan2(z, x) * TURN, Math.atan(half / off) * TURN];
    for (let k = Math.ceil(at - wide), end = Math.floor(at + wide) - 1; k <= end; k++) {
      const w = ((k % WAYS) + WAYS) % WAYS;
      if (steep > this.up[w]!) {
        this.up[w] = steep;
        const ends = this.ends[w]!;
        ends.push(Math.max(off + half, ends.at(-1) ?? 0));
        this.ups[w]!.push(steep);
      }
    }
  }
}
