// What the land up close is measured by (docs/LAND_UP_CLOSE_PLAN.md part 01; phase 0), on any height function of the flat land (land.ts
// heightAt, or a made-up land to check the gauges themselves): its slopes' histogram, its relief's spread in windows (TERRAIN_RULES 3.12 rule 3),
// whether it drains (rule 1: steepest descent and the pits it ends in), its peaks' prominence and isolation (rule 2). Pure.
export type Height = (x: number, z: number) => number;
const DEG = 180 / Math.PI;

/** Its slopes, degrees, on a square grid (its corner x0, z0, its side and its step, m), by central differences over a step. */
export function slopesOf(h: Height, x0: number, z0: number, side: number, step: number): Float32Array {
  const n = Math.floor(side / step);
  const out = new Float32Array(n * n);
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const [x, z] = [x0 + i * step, z0 + j * step];
      const gx = (h(x + step / 2, z) - h(x - step / 2, z)) / step;
      const gz = (h(x, z + step / 2) - h(x, z - step / 2)) / step;
      out[j * n + i] = Math.atan(Math.hypot(gx, gz)) * DEG;
    }
  return out;
}
/** Their shares in bins so many degrees wide, from 0 to 90. */
export function histogram(values: ArrayLike<number>, width = 5): number[] {
  const bins = new Array<number>(Math.ceil(90 / width)).fill(0);
  for (let i = 0; i < values.length; i++) bins[Math.min(bins.length - 1, Math.floor(values[i]! / width))]!++;
  return bins.map((b) => b / Math.max(1, values.length));
}
/** The bin most of them fall in, as its middle, degrees. */
export const peakOf = (bins: number[], width = 5) => (bins.indexOf(Math.max(...bins)) + 0.5) * width;
export const shareOver = (values: ArrayLike<number>, degrees: number) => Array.prototype.filter.call(values, (v: number) => v > degrees).length / Math.max(1, values.length);

/**
 * The relief's spread in windows so wide (m), a sample every `step`: each window's heights' standard deviation once its best plane is taken off (so a
 * smooth slope has none), with its mean height and its plane's slope, degrees.
 */
export function spreadOf(h: Height, x0: number, z0: number, side: number, window = 100, step = 10): { mean: number; slope: number; spread: number }[] {
  const out: { mean: number; slope: number; spread: number }[] = [];
  const k = Math.max(2, Math.round(window / step));
  for (let wz = z0; wz + window <= z0 + side; wz += window)
    for (let wx = x0; wx + window <= x0 + side; wx += window) {
      // (Least squares: h = a + b·u + c·v over a grid centred on the window, so its sums of u, v and u·v are zero.)
      let [s, su, sv, uu, vv, m] = [0, 0, 0, 0, 0, 0];
      const hs: number[] = [];
      for (let j = 0; j < k; j++)
        for (let i = 0; i < k; i++) {
          const [u, v] = [(i - (k - 1) / 2) * step, (j - (k - 1) / 2) * step];
          const y = h(wx + (i + 0.5) * step, wz + (j + 0.5) * step);
          hs.push(y);
          [s, su, sv, uu, vv, m] = [s + y, su + y * u, sv + y * v, uu + u * u, vv + v * v, m + 1];
        }
      const [a, b, c] = [s / m, su / uu, sv / vv];
      let r = 0;
      for (let j = 0; j < k; j++)
        for (let i = 0; i < k; i++) {
          const [u, v] = [(i - (k - 1) / 2) * step, (j - (k - 1) / 2) * step];
          r += (hs[j * k + i]! - (a + b * u + c * v)) ** 2;
        }
      out.push({ mean: a, slope: Math.atan(Math.hypot(b, c)) * DEG, spread: Math.sqrt(r / m) });
    }
  return out;
}

const WAYS = Array.from({ length: 16 }, (_, k) => [Math.cos((k * Math.PI) / 8), Math.sin((k * Math.PI) / 8)] as const);
/** Down the steepest way from (x, z), so far a step (m), till no way goes down or it reaches water (`wet`): where it ends. */
export function descend(h: Height, x: number, z: number, step = 10, most = 4000, wet: (x: number, z: number, y: number) => boolean = () => false): { x: number; z: number; y: number; steps: number; wet: boolean } {
  let y = h(x, z);
  for (let n = 0; n < most; n++) {
    if (wet(x, z, y)) return { x, z, y, steps: n, wet: true };
    let best: [number, number, number] | null = null;
    for (const [dx, dz] of WAYS) {
      const v = h(x + dx * step, z + dz * step);
      if (v < (best?.[2] ?? y)) best = [x + dx * step, z + dz * step, v];
    }
    if (!best) return { x, z, y, steps: n, wet: false };
    [x, z, y] = best;
  }
  return { x, z, y, steps: most, wet: false };
}
/**
 * How deep a hollow at (x, z) is, m: how high one must climb to leave it, seen ring by ring (every `ring` m out to `reach`): the lowest ground on each
 * ring is a floor to the way out there, till a ring has ground lower than the hollow's. Its depth at least what it says if none has (`closed`).
 */
export function pitDepth(h: Height, x: number, z: number, reach = 600, ring = 20): { depth: number; closed: boolean } {
  const y = h(x, z);
  let rim = y;
  for (let r = ring; r <= reach; r += ring) {
    const n = Math.max(16, Math.ceil((2 * Math.PI * r) / (ring / 2)));
    let low = Infinity;
    for (let k = 0; k < n; k++) low = Math.min(low, h(x + r * Math.cos((k * 2 * Math.PI) / n), z + r * Math.sin((k * 2 * Math.PI) / n)));
    if (low < y) return { depth: rim - y, closed: false };
    rim = Math.max(rim, low);
  }
  return { depth: rim - y, closed: true };
}

/**
 * The peaks of a square grid of heights (n a side, `step` m apart): each local top's prominence (how far it stands over the highest saddle that leads
 * to higher ground, found by flooding down from the top: a top whose land meets a higher one's at a saddle) and isolation (how far, m, to the nearest
 * higher ground); the highest's prominence over the grid's lowest. Tops within `margin` samples of the grid's edge are left out (what is beyond is unknown).
 */
export function peaksOf(heights: Float32Array, n: number, step: number, margin = 2): { y: number; prominence: number; isolation: number; i: number; j: number }[] {
  const order = Array.from({ length: n * n }, (_, c) => c).sort((a, b) => heights[b]! - heights[a]!);
  const parent = new Int32Array(n * n).fill(-1);
  /** Each set's highest place. */
  const top = new Int32Array(n * n).fill(-1);
  const prom = new Float32Array(n * n).fill(NaN);
  const find = (c: number): number => {
    while (parent[c] !== c) c = parent[c] = parent[parent[c]!]!;
    return c;
  };
  for (const c of order) {
    parent[c] = c;
    top[c] = c;
    const [i, j] = [c % n, Math.floor(c / n)];
    for (const [di, dj] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1], [1, -1], [-1, 1]] as const) {
      const [a, b] = [i + di, j + dj];
      if (a < 0 || b < 0 || a >= n || b >= n) continue;
      const d = b * n + a;
      if (parent[d] === -1) continue;
      const [ra, rb] = [find(c), find(d)];
      if (ra === rb) continue;
      // (Two lands meet at c, a saddle: the lower top's prominence is its height over it.)
      const [ta, tb] = [top[ra]!, top[rb]!];
      const [hi, lo] = heights[ta]! >= heights[tb]! ? [ta, tb] : [tb, ta];
      if (Number.isNaN(prom[lo]!)) prom[lo] = heights[lo]! - heights[c]!;
      parent[rb] = ra;
      top[ra] = hi;
    }
  }
  const highest = order[0]!;
  prom[highest] = heights[highest]! - heights[order[order.length - 1]!]!;
  const out: { y: number; prominence: number; isolation: number; i: number; j: number }[] = [];
  for (let c = 0; c < n * n; c++) {
    if (Number.isNaN(prom[c]!) || prom[c]! <= 0) continue;
    const [i, j] = [c % n, Math.floor(c / n)];
    if (i < margin || j < margin || i >= n - margin || j >= n - margin) continue;
    // (The nearest higher ground: rings outward.)
    let isolation = Infinity;
    for (let r = 1; r < n && r * step < isolation; r++)
      for (let b = Math.max(0, j - r); b <= Math.min(n - 1, j + r); b++)
        for (let a = Math.max(0, i - r); a <= Math.min(n - 1, i + r); a++) {
          if (Math.max(Math.abs(a - i), Math.abs(b - j)) !== r || heights[b * n + a]! <= heights[c]!) continue;
          isolation = Math.min(isolation, Math.hypot(a - i, b - j) * step);
        }
    out.push({ y: heights[c]!, prominence: prom[c]!, isolation, i, j });
  }
  return out;
}
/** A square of heights, n a side, `step` m apart, its corner (x0, z0). */
export function gridOf(h: Height, x0: number, z0: number, n: number, step: number): Float32Array {
  const out = new Float32Array(n * n);
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) out[j * n + i] = h(x0 + i * step, z0 + j * step);
  return out;
}
