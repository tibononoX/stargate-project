// What the eye can see of the trial's land: its four sides as planes. Pure.

/** A side: how far inside of it a place is, m: x, y, z and what is added. */
export type Plane = readonly [number, number, number, number];

/** The left, right, bottom and top sides of what `see` shows (a matrix by columns). */
export function planesOf(see: readonly number[]): Plane[] {
  const row = (i: number) => [see[i]!, see[4 + i]!, see[8 + i]!, see[12 + i]!];
  const w = row(3);
  return [[0, 1], [0, -1], [1, 1], [1, -1]].map(([i, side]) => {
    const r = row(i!);
    const p = w.map((v, k) => v + side! * r[k]!);
    const n = Math.hypot(p[0]!, p[1]!, p[2]!) || 1;
    return p.map((v) => v / n) as unknown as Plane;
  });
}

/** Whether a ball shows, or might. */
export const isSeen = (planes: readonly Plane[], x: number, y: number, z: number, r: number) => planes.every((p) => p[0] * x + p[1] * y + p[2] * z + p[3] > -r);
