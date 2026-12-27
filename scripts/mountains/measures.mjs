// How a planet's land lies, in figures: the same measures for the real Earth and for the game's worlds (docs/terrain/2.15 and 2.16 say what each
// is and what the Earth's are). Pure sums over grids, no file read: scripts/mountains/measure.mjs reads the grids and prints the tables.
export const RAD = Math.PI / 180;
/** Past these latitudes a grid by latitude is too narrow to be measured as squares, and the Earth's ice sheets stand for land. */
const WITHIN = 60;

/** A grid by latitude and longitude, W by H, its first row the northmost, its first column at 180° west; `h` in m, the sea's floor under 0. */
export function latLon(W, H, h) {
  const lat = (j) => 90 - ((j + 0.5) * 180) / H;
  const lon = (i) => -180 + ((i + 0.5) * 360) / W;
  return { W, H, h, lat, lon, cellKm: (R) => (Math.PI * R) / H };
}
/** Each cell between the latitudes measured, with its share of the sphere. */
function* cells(g) {
  for (let j = 0; j < g.H; j++) {
    if (Math.abs(g.lat(j)) > WITHIN) continue;
    const area = Math.cos(g.lat(j) * RAD);
    for (let i = 0; i < g.W; i++) yield [j * g.W + i, area];
  }
}

export function quantile(sorted, q) {
  if (!sorted.length) return NaN;
  const x = q * (sorted.length - 1);
  const a = Math.floor(x);
  return sorted[a] + (sorted[Math.min(sorted.length - 1, a + 1)] - sorted[a]) * (x - a);
}
export function median(values) {
  return quantile(values.filter(Number.isFinite).sort((a, b) => a - b), 0.5);
}
/** The median of values, each counted so many times: [value, how many]. */
export function weightedMedian(pairs) {
  const sorted = pairs.slice().sort((a, b) => a[0] - b[0]);
  const all = sorted.reduce((t, p) => t + p[1], 0);
  let run = 0;
  for (const [v, w] of sorted) {
    run += w;
    if (run >= all / 2) return v;
  }
  return NaN;
}

/** Of the globe, how much is land; of the land, its mean height and how much stands over each level. */
export function hypsometry(g, levels) {
  let [land, all, sum] = [0, 0, 0];
  const over = levels.map(() => 0);
  for (const [c, area] of cells(g)) {
    all += area;
    if (!(g.h[c] > 0)) continue;
    land += area;
    sum += area * g.h[c];
    levels.forEach((l, k) => { if (g.h[c] >= l) over[k] += area; });
  }
  return { land: land / all, mean: sum / land, over: over.map((o) => o / land) };
}

/** Relief: the highest less the lowest within r cells each way, the sea's floor counted as the sea's level. */
export function relief(g, r) {
  const out = new Float32Array(g.W * g.H);
  for (let j = 0; j < g.H; j++) for (let i = 0; i < g.W; i++) {
    let [lo, hi] = [Infinity, -Infinity];
    for (let y = Math.max(0, j - r); y <= Math.min(g.H - 1, j + r); y++) for (let a = -r; a <= r; a++) {
      const v = Math.max(0, g.h[y * g.W + ((i + a + g.W) % g.W)]);
      if (v < lo) lo = v;
      if (v > hi) hi = v;
    }
    out[j * g.W + i] = hi - lo;
  }
  return out;
}

/** The pieces of a mask (cells that touch by a side or a corner, round in longitude): each one's cells. */
export function pieces(mask, W, H) {
  const seen = new Uint8Array(W * H);
  const all = [];
  for (let s = 0; s < W * H; s++) {
    if (!mask[s] || seen[s]) continue;
    const [mine, stack] = [[], [s]];
    seen[s] = 1;
    while (stack.length) {
      const c = stack.pop();
      mine.push(c);
      const [j, i] = [Math.floor(c / W), c % W];
      for (let y = Math.max(0, j - 1); y <= Math.min(H - 1, j + 1); y++) for (let a = -1; a <= 1; a++) {
        const n = y * W + ((i + a + W) % W);
        if (mask[n] && !seen[n]) {
          seen[n] = 1;
          stack.push(n);
        }
      }
    }
    all.push(mine);
  }
  return all;
}

/** A symmetric 3 by 3's own values, the greatest first (Jacobi's turns). */
function spreads(m) {
  const a = m.map((r) => r.slice());
  for (let turn = 0; turn < 60; turn++) {
    const [p, q] = [[0, 1], [0, 2], [1, 2]].reduce((b, k) => (Math.abs(a[k[0]][k[1]]) > Math.abs(a[b[0]][b[1]]) ? k : b));
    if (Math.abs(a[p][q]) < 1e-18) break;
    const by = 0.5 * Math.atan2(2 * a[p][q], a[q][q] - a[p][p]);
    const [c, s] = [Math.cos(by), Math.sin(by)];
    for (let k = 0; k < 3; k++) [a[k][p], a[k][q]] = [c * a[k][p] - s * a[k][q], s * a[k][p] + c * a[k][q]];
    for (let k = 0; k < 3; k++) [a[p][k], a[q][k]] = [c * a[p][k] - s * a[q][k], s * a[p][k] + c * a[q][k]];
  }
  return [a[0][0], a[1][1], a[2][2]].sort((x, y) => y - x);
}
/** A piece's area, km²; its length and width, km: those of the bar that would spread as far each way; where its middle is. */
export function shapeOf(mine, g, R) {
  let n = 0;
  const middle = [0, 0, 0];
  const points = mine.map((c) => {
    const [la, lo] = [g.lat(Math.floor(c / g.W)) * RAD, g.lon(c % g.W) * RAD];
    const p = [Math.cos(la) * Math.cos(lo), Math.cos(la) * Math.sin(lo), Math.sin(la)];
    n += Math.cos(la);
    p.forEach((v, k) => { middle[k] += Math.cos(la) * v; });
    return [p, Math.cos(la)];
  });
  middle.forEach((v, k) => { middle[k] = v / n; });
  const spread = [0, 1, 2].map((a) => [0, 1, 2].map((b) => points.reduce((t, [p, w]) => t + (w * (p[a] - middle[a]) * (p[b] - middle[b])) / n, 0)));
  const [longest, next] = spreads(spread).map((v) => Math.sqrt(12 * Math.max(0, v)) * R);
  const l = Math.hypot(...middle);
  return { area: n * ((Math.PI * R) / g.H) ** 2, length: longest, width: next, lat: Math.asin(middle[2] / l) / RAD, lon: Math.atan2(middle[1], middle[0]) / RAD };
}
/** The belts of a mask, 20,000 km² and more: how many; the length and width half of their area is in, km; how much of it lies in those three
 *  times as long as wide; the largest. */
export function belts(mask, g, R, least = 20_000) {
  const all = pieces(mask, g.W, g.H).map((c) => shapeOf(c, g, R)).filter((s) => s.area >= least).sort((a, b) => b.area - a.area);
  const by = (f) => weightedMedian(all.map((s) => [f(s), s.area]));
  const total = all.reduce((t, s) => t + s.area, 0);
  const long = all.filter((s) => s.length >= 3 * Math.max(1, s.width)).reduce((t, s) => t + s.area, 0);
  return { count: all.length, length: by((s) => s.length), width: by((s) => s.width), long: long / total, all };
}

/** By windows of so many cells, how much the slopes face along one line: 0 every way alike, 1 one line only (the structure tensor's coherence). */
export function oneWay(h, W, H, wide, ok) {
  const out = [];
  for (let y0 = 1; y0 + wide < H - 1; y0 += wide) for (let x0 = 1; x0 + wide < W - 1; x0 += wide) {
    let [xx, xy, yy, n] = [0, 0, 0, 0];
    for (let y = y0; y < y0 + wide; y++) for (let x = x0; x < x0 + wide; x++) {
      const c = y * W + x;
      if (!ok(c)) continue;
      const [gx, gy] = [(h[c + 1] - h[c - 1]) / 2, (h[c + W] - h[c - W]) / 2];
      xx += gx * gx;
      xy += gx * gy;
      yy += gy * gy;
      n++;
    }
    if (n >= 0.6 * wide * wide && xx + yy > 0) out.push(Math.hypot(xx - yy, 2 * xy) / (xx + yy));
  }
  return out;
}

/** The peaks of a grid that stand `least` m and more over the highest pass to higher ground: where, how high, how far over it. */
export function peaks(h, W, H, least, round = false) {
  const order = Int32Array.from({ length: W * H }, (_, k) => k).sort((a, b) => h[b] - h[a]);
  const [into, top] = [new Int32Array(W * H).fill(-1), new Int32Array(W * H)];
  const root = (x) => {
    while (into[x] !== x) x = into[x] = into[into[x]];
    return x;
  };
  const found = [];
  for (const c of order) {
    into[c] = top[c] = c;
    const [j, i] = [Math.floor(c / W), c % W];
    for (let y = Math.max(0, j - 1); y <= Math.min(H - 1, j + 1); y++) for (let a = -1; a <= 1; a++) {
      const x = round ? (i + a + W) % W : i + a;
      const m = y * W + x;
      if (x < 0 || x >= W || m === c || into[m] < 0) continue;
      const [p, q] = [root(c), root(m)];
      if (p === q) continue;
      const [high, low] = h[top[p]] >= h[top[q]] ? [p, q] : [q, p];
      if (h[top[low]] - h[c] >= least) found.push({ at: top[low], height: h[top[low]], over: h[top[low]] - h[c] });
      into[low] = high;
    }
  }
  return found;
}

/** A pile that gives its least key first. */
class Least {
  #keys = [];
  #of = [];
  get size() {
    return this.#keys.length;
  }
  push(key, of) {
    let k = this.#keys.length;
    this.#keys.push(key);
    this.#of.push(of);
    for (let up = (k - 1) >> 1; k > 0 && this.#keys[up] > this.#keys[k]; k = up, up = (k - 1) >> 1) this.#swap(k, up);
  }
  pop() {
    const out = [this.#keys[0], this.#of[0]];
    const [key, of] = [this.#keys.pop(), this.#of.pop()];
    if (this.size) {
      [this.#keys[0], this.#of[0]] = [key, of];
      for (let k = 0; ;) {
        let least = k;
        for (const b of [2 * k + 1, 2 * k + 2]) if (b < this.size && this.#keys[b] < this.#keys[least]) least = b;
        if (least === k) break;
        this.#swap(k, least);
        k = least;
      }
    }
    return out;
  }
  #swap(a, b) {
    [this.#keys[a], this.#keys[b]] = [this.#keys[b], this.#keys[a]];
    [this.#of[a], this.#of[b]] = [this.#of[b], this.#of[a]];
  }
}
/** Hollows with no way out: the land filled till all of it drains to the grid's edge or to its sea. The share of the land filled by over `least` m,
 *  and how deep on average. */
export function hollows(h, W, H, sea = 0, least = 5) {
  const [filled, done, pile] = [new Float32Array(W * H), new Uint8Array(W * H), new Least()];
  const reach = (c, v) => {
    done[c] = 1;
    filled[c] = v;
    pile.push(v, c);
  };
  for (let c = 0; c < W * H; c++) {
    const [j, i] = [Math.floor(c / W), c % W];
    if (j === 0 || i === 0 || j === H - 1 || i === W - 1 || !(h[c] > sea)) reach(c, h[c]);
  }
  while (pile.size) {
    const [v, c] = pile.pop();
    const [j, i] = [Math.floor(c / W), c % W];
    for (let y = Math.max(0, j - 1); y <= Math.min(H - 1, j + 1); y++) for (let x = Math.max(0, i - 1); x <= Math.min(W - 1, i + 1); x++) {
      const m = y * W + x;
      if (!done[m]) reach(m, Math.max(h[m], v));
    }
  }
  let [land, sunk, deep] = [0, 0, 0];
  for (let c = 0; c < W * H; c++) {
    if (!(h[c] > sea)) continue;
    land++;
    if (filled[c] - h[c] > least) {
      sunk++;
      deep += filled[c] - h[c];
    }
  }
  return { share: sunk / land, deep: sunk ? deep / sunk : 0 };
}

/** How far each cell of land is from the sea along the grid, km. */
export const fromSea = (g, R) => away(g, R, (c) => !(g.h[c] > 0));
/** How far each cell is from the nearest of some, along the grid, km (eight ways, each step as long as it is at its latitude). */
export function away(g, R, from) {
  const { W, H } = g;
  const far = new Float64Array(W * H).fill(Infinity);
  const [high, wide] = [(Math.PI * R) / H, (2 * Math.PI * R) / W];
  const pile = new Least();
  for (let c = 0; c < W * H; c++) if (from(c)) {
    far[c] = 0;
    pile.push(0, c);
  }
  while (pile.size) {
    const [v, c] = pile.pop();
    if (v > far[c]) continue;
    const [j, i] = [Math.floor(c / W), c % W];
    for (let y = Math.max(0, j - 1); y <= Math.min(H - 1, j + 1); y++) for (let a = -1; a <= 1; a++) {
      const m = y * W + ((i + a + W) % W);
      const to = v + Math.hypot(a * wide * Math.cos(g.lat(j) * RAD), (y - j) * high);
      if (to < far[m]) {
        far[m] = to;
        pile.push(to, m);
      }
    }
  }
  return far;
}

/** High land, m; rugged land: so much relief, m, within 140 km; a low plain: under so high, with less relief than that, m. */
export const [HIGH, RUGGED, PLAIN] = [1500, 800, 300];
/** Fewer windows of rugged land than this say nothing of a planet's slopes. */
const WINDOWS = 7;
/** All that docs/terrain/2.16's first table says of a planet's land, on its grid, its radius R km. */
export function planet(g, R) {
  const cell = g.cellKm(R);
  // (Within 140 km: five cells square on cells of 28 km, three on cells of 111.)
  const rough = relief(g, Math.max(1, Math.floor(70 / cell)));
  const far = fromSea(g, R);
  const [land, mean, over] = Object.values(hypsometry(g, [500, 1000, HIGH, 3000, 5000]));
  const mask = new Uint8Array(g.W * g.H);
  const sum = { land: 0, plain: 0, low: 0, high: 0, flat: 0, rugged: 0, inland: 0 };
  for (const [c, area] of cells(g)) {
    if (!(g.h[c] > 0)) continue;
    sum.land += area;
    if (g.h[c] < PLAIN) sum.low += area;
    if (g.h[c] < PLAIN && rough[c] < PLAIN) sum.plain += area;
    if (g.h[c] >= HIGH) sum.high += area;
    if (g.h[c] >= HIGH && rough[c] < RUGGED) sum.flat += area;
    if (rough[c] < RUGGED) continue;
    mask[c] = 1;
    sum.rugged += area;
    if (far[c] > 1000) sum.inland += area;
  }
  const windows = oneWay(g.h, g.W, g.H, Math.max(8, Math.round(556 / cell)), (c) => mask[c] && Math.abs(g.lat(Math.floor(c / g.W))) < 50);
  const dry = Float32Array.from(g.h, (v, c) => (Math.abs(g.lat(Math.floor(c / g.W))) <= WITHIN ? Math.max(0, v) : 0));
  const km2 = land * 4 * Math.PI * R * R * Math.sin(WITHIN * RAD);
  return {
    land, mean, over,
    low: sum.low / sum.land, plain: sum.plain / sum.land, high: sum.high / sum.land, plateau: sum.flat / sum.high,
    rugged: sum.rugged / sum.land, inland: sum.inland / sum.rugged,
    belts: belts(mask, g, R),
    windows: windows.length, oneWay: windows.length >= WINDOWS ? median(windows) : NaN,
    peaks: peaks(dry, g.W, g.H, 500, true).length / (km2 / 1e6),
  };
}
/** And of a window of ground, n by n points `step` m apart (its second table). */
export function ground(h, n, step) {
  const wide = Math.max(8, Math.round(25_000 / step));
  const land = h.reduce((t, v) => t + (v > 0 ? 1 : 0), 0);
  const inside = ({ at }) => at % n > 2 && at % n < n - 3 && at / n > 3 && at / n < n - 3;
  const { share, deep } = hollows(h, n, n);
  return {
    mean: h.reduce((t, v) => t + Math.max(0, v), 0) / land,
    highest: h.reduce((m, v) => Math.max(m, v), 0),
    hollows: share, deep,
    oneWay: median(oneWay(h, n, n, wide, (c) => h[c] > 0)),
    peaks: peaks(Float32Array.from(h, (v) => Math.max(0, v)), n, n, 100).filter(inside).length / ((land * step * step) / 1e9),
  };
}
