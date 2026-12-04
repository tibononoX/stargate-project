// Bodies in the sky hide one another: a nearer moon eclipses a farther one, a moon or a gas giant hides the
// sun. Each body is drawn clipped to the sky outside the discs of the nearer bodies that touch it (their
// own drawing is partly see-through, to let the daylight wash them out, so they cannot hide what is behind
// them by being drawn over it). Pure, so it is tested.

export type Disc = { x: number; y: number; r: number };

/** Whether two discs touch. */
export function overlaps(a: Disc, b: Disc): boolean {
  return Math.hypot(a.x - b.x, a.y - b.y) < a.r + b.r;
}

/**
 * An SVG path (fill rule evenodd) of the box `width` × `height` minus the discs in `nearer` that touch
 * `target`, or null when none does (nothing to clip).
 */
export function outside(width: number, height: number, target: Disc, nearer: Disc[]): string | null {
  const hit = nearer.filter((d) => overlaps(target, d));
  if (hit.length === 0) return null;
  const f = (n: number) => +n.toFixed(2);
  const circles = hit.map((d) => `M${f(d.x - d.r)},${f(d.y)}a${f(d.r)},${f(d.r)} 0 1,0 ${f(2 * d.r)},0a${f(d.r)},${f(d.r)} 0 1,0 ${f(-2 * d.r)},0Z`).join('');
  return `M0,0H${width}V${height}H0Z${circles}`;
}

/** The moons' drawing order, farthest first: the smaller a moon looks, the farther we take it to be. */
export function depthOrder(sizes: number[]): number[] {
  return sizes.map((size, i) => ({ size, i })).sort((a, b) => a.size - b.size || a.i - b.i).map((m) => m.i);
}
