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
 * `target`, or null when none does (nothing to clip). `origin`: where the path's own (0, 0) is in the box (a CSS
 * clip-path's element's corner).
 */
export function outside(width: number, height: number, target: Disc, nearer: Disc[], origin = { x: 0, y: 0 }): string | null {
  const hit = nearer.filter((d) => overlaps(target, d));
  if (hit.length === 0) return null;
  const f = (n: number) => +n.toFixed(2);
  const circles = hit.map((d) => `M${f(d.x - d.r - origin.x)},${f(d.y - origin.y)}a${f(d.r)},${f(d.r)} 0 1,0 ${f(2 * d.r)},0a${f(d.r)},${f(d.r)} 0 1,0 ${f(-2 * d.r)},0Z`).join('');
  return origin.x === 0 && origin.y === 0 ? `M0,0H${width}V${height}H0Z${circles}` : `M${f(-origin.x)},${f(-origin.y)}H${f(width - origin.x)}V${f(height - origin.y)}H${f(-origin.x)}Z${circles}`;
}

/** The moons' drawing order, farthest first: the smaller a moon looks, the farther we take it to be. */
export function depthOrder(sizes: number[]): number[] {
  return sizes.map((size, i) => ({ size, i })).sort((a, b) => a.size - b.size || a.i - b.i).map((m) => m.i);
}

/** The area two discs share. */
export function sharedArea(a: Disc, b: Disc): number {
  const d = Math.hypot(a.x - b.x, a.y - b.y);
  if (d >= a.r + b.r) return 0;
  const small = Math.min(a.r, b.r);
  if (d <= Math.abs(a.r - b.r)) return Math.PI * small * small;
  const r1 = a.r * a.r;
  const r2 = b.r * b.r;
  const alpha = Math.acos(Math.max(-1, Math.min(1, (d * d + r1 - r2) / (2 * d * a.r))));
  const beta = Math.acos(Math.max(-1, Math.min(1, (d * d + r2 - r1) / (2 * d * b.r))));
  return r1 * alpha + r2 * beta - 0.5 * Math.sqrt(Math.max(0, (-d + a.r + b.r) * (d + a.r - b.r) * (d - a.r + b.r) * (d + a.r + b.r)));
}

/** How much of a disc (the sun) the nearer ones cover, 0 to 1 (an eclipse). */
export function covered(target: Disc, nearer: Disc[]): number {
  if (target.r <= 0) return 0;
  const area = Math.PI * target.r * target.r;
  return Math.min(1, nearer.reduce((sum, d) => sum + sharedArea(target, d), 0) / area);
}
