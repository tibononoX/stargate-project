// What the galaxy explorer measures of a galaxy's gates (/galaxyexplorer): their neighbours, how far one gets by hops of a
// given reach, which share an address's area. Pure.
import { apart, areaWidth, type Vec3 } from '../lib/galaxy/system.ts';

/** Places sorted into boxes of that size, so that only those nearby are looked at. */
export class Boxes {
  private boxes = new Map<number, number[]>();
  constructor(
    readonly places: readonly Vec3[],
    readonly size: number,
  ) {
    places.forEach((p, i) => {
      const key = this.key(p, 0, 0, 0);
      const box = this.boxes.get(key);
      if (box) box.push(i);
      else this.boxes.set(key, [i]);
    });
  }
  private key(p: Vec3, dx: number, dy: number, dz: number) {
    // (One number for the three: a string for each was most of the work.)
    return ((Math.floor(p[0] / this.size) + dx + 65_536) * 131_072 + Math.floor(p[1] / this.size) + dy + 65_536) * 131_072 + Math.floor(p[2] / this.size) + dz + 65_536;
  }
  /** Those within `size` of a place; `take`: each once only, then gone from the boxes. */
  within(p: Vec3, take = false): number[] {
    const found: number[] = [];
    for (let dx = -1; dx <= 1; dx++)
      for (let dy = -1; dy <= 1; dy++)
        for (let dz = -1; dz <= 1; dz++) {
          const key = this.key(p, dx, dy, dz);
          const box = this.boxes.get(key);
          if (!box) continue;
          const near = box.filter((i) => apart(this.places[i]!, p) <= this.size);
          if (near.length === 0) continue;
          found.push(...near);
          if (take) this.boxes.set(key, box.filter((i) => apart(this.places[i]!, p) > this.size));
        }
    return found;
  }
}

/** The `n` gates nearest to a place, itself aside, nearest first. */
export function nearest(places: readonly Vec3[], to: Vec3, n: number, not = -1): { index: number; far: number }[] {
  const best: { index: number; far: number }[] = [];
  places.forEach((p, index) => {
    if (index === not) return;
    const far = apart(p, to);
    if (best.length === n && far >= best[n - 1]!.far) return;
    best.push({ index, far });
    best.sort((a, b) => a.far - b.far);
    if (best.length > n) best.pop();
  });
  return best;
}

/** The hops from the first gate to each, none longer than `reach` (-1: out of reach). */
export function hops(places: readonly Vec3[], reach: number): Int32Array {
  const count = new Int32Array(places.length).fill(-1);
  if (places.length === 0) return count;
  const boxes = new Boxes(places, reach);
  count[0] = 0;
  let edge = [0];
  for (let hop = 1; edge.length > 0; hop++) {
    const next: number[] = [];
    for (const i of edge)
      for (const j of boxes.within(places[i]!, true))
        if (count[j] === -1) {
          count[j] = hop;
          next.push(j);
        }
    edge = next;
  }
  return count;
}

/** How far the next gate is, for `of` of them picked evenly, in order. */
export function nextGates(places: readonly Vec3[], of = 1200): number[] {
  const n = Math.min(of, places.length);
  const boxes = new Boxes(places, 500);
  return Array.from({ length: n }, (_, k) => {
    const i = Math.floor((k * places.length) / n);
    const p = places[i]!;
    const near = boxes.within(p).reduce((best, j) => (j === i ? best : Math.min(best, apart(p, places[j]!))), Infinity);
    // (None in the boxes round it: all of them looked at.)
    return near < Infinity ? near : (nearest(places, p, 1, i)[0]?.far ?? Infinity);
  }).sort((a, b) => a - b);
}

/** The pairs of gates so close that they share an address's area (as wide as a ball as big as it). */
export function sharedAreas(places: readonly Vec3[]): [number, number][] {
  const boxes = new Boxes(places, 60);
  return places.flatMap((p, i) =>
    boxes
      .within(p)
      .filter((j) => j > i && apart(p, places[j]!) < areaWidth(p) * 0.62)
      .map((j): [number, number] => [i, j]),
  );
}
