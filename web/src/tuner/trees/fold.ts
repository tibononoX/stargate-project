// A surface made simpler (Garland and Heckbert's edge collapse, as make.ts `simplify`, for the trees grown from a seed): each corner's quadric of the planes round it, the cheapest edge
// folded first, never one that turns a triangle over. Once for both of a tree's levels: down to its full one, taken as it is then, and on from there to its middle one. In flat
// arrays: a world's trees are grown while it loads (docs/seeded-trees-plan/09-into-the-game.md). Pure.

export type Surface = { verts: Float64Array; tris: Int32Array };

export class Folder {
  private readonly at: Float64Array;
  private readonly faces: Int32Array;
  private readonly Q: Float64Array;
  private readonly around: number[][];
  private readonly alive: Uint8Array;
  private readonly version: Int32Array;
  private readonly gone: Uint8Array;
  /** The folds that could be, each an edge and where its corner would go; a heap of them, the cheapest first. */
  private readonly ends: number[] = [];
  private readonly keys: number[] = [];
  private readonly heap: number[] = [];
  private readonly to = new Float64Array(3);
  left = 0;

  /** `grow`: how many times further a fold may move the surface at a place (more high up, where no one stands near). */
  constructor(verts: Float64Array, tris: ArrayLike<number>, private readonly grow: (x: number, y: number, z: number) => number) {
    const n = verts.length / 3;
    this.at = verts.slice();
    this.Q = new Float64Array(n * 10);
    this.around = Array.from({ length: n }, () => []);
    this.version = new Int32Array(n);
    this.gone = new Uint8Array(n);
    const kept: number[] = [];
    for (let i = 0; i < tris.length; i += 3) if (tris[i] !== tris[i + 1] && tris[i + 1] !== tris[i + 2] && tris[i] !== tris[i + 2]) kept.push(tris[i]!, tris[i + 1]!, tris[i + 2]!);
    this.faces = Int32Array.from(kept);
    this.left = kept.length / 3;
    this.alive = new Uint8Array(this.left).fill(1);
    const { at, Q, faces } = this;
    for (let f = 0; f < this.left; f++) {
      const [a, b, c] = [faces[3 * f]! * 3, faces[3 * f + 1]! * 3, faces[3 * f + 2]! * 3];
      const ux = at[b]! - at[a]!, uy = at[b + 1]! - at[a + 1]!, uz = at[b + 2]! - at[a + 2]!, vx = at[c]! - at[a]!, vy = at[c + 1]! - at[a + 1]!, vz = at[c + 2]! - at[a + 2]!;
      let x = uy * vz - uz * vy, y = uz * vx - ux * vz, z = ux * vy - uy * vx;
      const l = Math.sqrt(x * x + y * y + z * z);
      for (let k = 0; k < 3; k++) this.around[faces[3 * f + k]!]!.push(f);
      if (l < 1e-12) continue;
      x /= l, y /= l, z /= l;
      const d = -(x * at[a]! + y * at[a + 1]! + z * at[a + 2]!);
      for (let k = 0; k < 3; k++) {
        const q = faces[3 * f + k]! * 10;
        Q[q]! += x * x, Q[q + 1]! += x * y, Q[q + 2]! += x * z, Q[q + 3]! += x * d, Q[q + 4]! += y * y, Q[q + 5]! += y * z, Q[q + 6]! += y * d, Q[q + 7]! += z * z, Q[q + 8]! += z * d, Q[q + 9]! += d * d;
      }
    }
    for (let v = 0; v < n; v++) this.foldsOf(v, true);
  }

  private cost(a: number, b: number, x: number, y: number, z: number) {
    const { Q } = this, p = a * 10, q = b * 10;
    const e = (Q[p]! + Q[q]!) * x * x + 2 * (Q[p + 1]! + Q[q + 1]!) * x * y + 2 * (Q[p + 2]! + Q[q + 2]!) * x * z + 2 * (Q[p + 3]! + Q[q + 3]!) * x + (Q[p + 4]! + Q[q + 4]!) * y * y
      + 2 * (Q[p + 5]! + Q[q + 5]!) * y * z + 2 * (Q[p + 6]! + Q[q + 6]!) * y + (Q[p + 7]! + Q[q + 7]!) * z * z + 2 * (Q[p + 8]! + Q[q + 8]!) * z + Q[p + 9]! + Q[q + 9]!;
    return e > 0 ? e : 0;
  }
  /** Where the fold of an edge puts its corner (its ends or its middle), in `to`; what it costs. */
  private best(a: number, b: number): number {
    const { at, to } = this, [i, j] = [3 * a, 3 * b];
    const mx = (at[i]! + at[j]!) / 2, my = (at[i + 1]! + at[j + 1]!) / 2, mz = (at[i + 2]! + at[j + 2]!) / 2;
    const ca = this.cost(a, b, at[i]!, at[i + 1]!, at[i + 2]!), cb = this.cost(a, b, at[j]!, at[j + 1]!, at[j + 2]!), cm = this.cost(a, b, mx, my, mz);
    if (cm < ca && cm < cb) to[0] = mx, to[1] = my, to[2] = mz;
    else {
      const k = cb < ca ? j : i;
      to[0] = at[k]!, to[1] = at[k + 1]!, to[2] = at[k + 2]!;
    }
    return Math.min(ca, cb, cm);
  }
  private readonly seen: number[] = [];
  /** The edges of a corner put on the heap (`once`: each edge from its lower end alone). */
  private foldsOf(v: number, once = false) {
    const { faces, alive, seen } = this;
    seen.length = 0;
    for (const f of this.around[v]!) {
      if (!alive[f]) continue;
      for (let k = 0; k < 3; k++) {
        const w = faces[3 * f + k]!;
        if (w === v || (once && w < v) || seen.includes(w)) continue;
        seen.push(w);
        const c = this.best(v, w), g = this.grow(this.to[0]!, this.to[1]!, this.to[2]!);
        const id = this.keys.length;
        this.keys.push(c / (g * g));
        this.ends.push(v, w, this.version[v]!, this.version[w]!);
        this.up(id);
      }
    }
  }
  private up(id: number) {
    const { heap, keys } = this, key = keys[id]!;
    let i = heap.push(id) - 1;
    while (i > 0) {
      const p = (i - 1) >> 1;
      if (keys[heap[p]!]! <= key) break;
      heap[i] = heap[p]!;
      i = p;
    }
    heap[i] = id;
  }
  private pop(): number {
    const { heap, keys } = this, top = heap[0]!, last = heap.pop()!, n = heap.length;
    if (!n) return top;
    const key = keys[last]!;
    let i = 0;
    for (;;) {
      let c = 2 * i + 1;
      if (c >= n) break;
      if (c + 1 < n && keys[heap[c + 1]!]! < keys[heap[c]!]!) c++;
      if (keys[heap[c]!]! >= key) break;
      heap[i] = heap[c]!;
      i = c;
    }
    heap[i] = last;
    return top;
  }
  /** Whether no triangle left round an edge's two ends turns over, or is squashed flat, as they become one in `to`. */
  private sound(a: number, b: number): boolean {
    const { at, faces, alive, to } = this;
    for (const v of [a, b])
      for (const f of this.around[v]!) {
        if (!alive[f]) continue;
        const [i, j, k] = [faces[3 * f]!, faces[3 * f + 1]!, faces[3 * f + 2]!];
        const here = Number(i === a || i === b) + Number(j === a || j === b) + Number(k === a || k === b);
        if (here > 1) continue;
        const X = (w: number, q: number) => at[3 * w + q]!, N = (w: number, q: number) => (w === a || w === b ? to[q]! : at[3 * w + q]!);
        const cross = (P: typeof X) => {
          const ux = P(j, 0) - P(i, 0), uy = P(j, 1) - P(i, 1), uz = P(j, 2) - P(i, 2), vx = P(k, 0) - P(i, 0), vy = P(k, 1) - P(i, 1), vz = P(k, 2) - P(i, 2);
          return [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx] as const;
        };
        const [p, q] = [cross(X), cross(N)], d = p[0] * q[0] + p[1] * q[1] + p[2] * q[2], l = Math.hypot(...q);
        if (d <= 0 || l < 1e-9 || d < 0.5 * Math.hypot(...p) * l) return false;
      }
    return true;
  }

  /** Folded until any fold would move it more than `tol` (m, times `grow`), and to `most` triangles at least. */
  down(tol: number, most: number): void {
    const { heap, keys, ends, version, gone, at, Q, faces, alive, around } = this, limit = tol * tol, end = (12 * tol) ** 2;
    while (heap.length) {
      const key = keys[heap[0]!]!;
      if (key > limit && (this.left <= most || key > end)) break;
      const id = this.pop(), [a, b] = [ends[4 * id]!, ends[4 * id + 1]!];
      if (gone[a] || gone[b] || version[a] !== ends[4 * id + 2] || version[b] !== ends[4 * id + 3]) continue;
      this.best(a, b);
      if (!this.sound(a, b)) continue;
      for (let k = 0; k < 3; k++) at[3 * a + k] = this.to[k]!;
      for (let k = 0; k < 10; k++) Q[10 * a + k]! += Q[10 * b + k]!;
      gone[b] = 1;
      version[a]!++;
      const own = around[a]!;
      for (const f of around[b]!) {
        if (!alive[f]) continue;
        let shared = false;
        for (let k = 0; k < 3; k++) if (faces[3 * f + k] === a) shared = true;
        if (shared) {
          alive[f] = 0;
          this.left--;
          continue;
        }
        for (let k = 0; k < 3; k++) if (faces[3 * f + k] === b) faces[3 * f + k] = a;
        own.push(f);
      }
      around[b] = [];
      around[a] = own.filter((f) => alive[f]);
      this.foldsOf(a);
    }
  }
  /** As it is now: its corners' places (all of them, those gone too), the triangles left. */
  now(): Surface {
    const tris = new Int32Array(this.left * 3);
    let n = 0;
    for (let f = 0; f < this.alive.length; f++) if (this.alive[f]) for (let k = 0; k < 3; k++) tris[n++] = this.faces[3 * f + k]!;
    return { verts: this.at.slice(), tris };
  }
}
