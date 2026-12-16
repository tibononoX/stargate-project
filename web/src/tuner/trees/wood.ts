// A grown tree's thick wood as one smooth surface: its limbs tapered capsules blended into one another, meshed by surface nets and simplified, as the
// hand-made trees' (make.ts woodMesh), but worked out near the wood alone (a tall crown is nearly all air), and once for both its levels (fold.ts). Each corner's colour the way the wood runs.
import { cutter, type Cut } from './breaks.ts';
import { Folder } from './fold.ts';
import { MAT, type Mesh, type Seg } from './make.ts';

type V3 = [number, number, number];
/** The most cells its grid may have: a coarser one over that. */
const MOST = 7e6;
/** Nothing meshed deeper than this under the ground, m: the open end of its foot, out of sight. */
const UNDER = -0.45;

/**
 * Bits of wood held by nothing, gone from the field: a break's cut through a root or a bough leaves its end in the air (the owner saw "flying roots", 2026-12-16). Each piece on
 * its own under a fortieth of the biggest is one; a trunk's fallen top, far more than that, stays.
 */
function loose(F: Float32Array, nx: number, ny: number, nz: number) {
  const row = nx, sheet = nx * ny, of = new Int32Array(F.length), pieces: number[][] = [];
  for (let s = 0; s < F.length; s++) {
    if (F[s]! >= 0 || of[s]) continue;
    const mine = [s];
    of[s] = pieces.push(mine);
    for (let k = 0; k < mine.length; k++) {
      const i = mine[k]!, x = i % row, y = Math.floor(i / row) % ny, z = Math.floor(i / sheet);
      const to = [x > 0 ? i - 1 : -1, x < nx - 1 ? i + 1 : -1, y > 0 ? i - row : -1, y < ny - 1 ? i + row : -1, z > 0 ? i - sheet : -1, z < nz - 1 ? i + sheet : -1];
      for (const j of to)
        if (j >= 0 && F[j]! < 0 && !of[j]) {
          of[j] = of[i]!;
          mine.push(j);
        }
    }
  }
  const most = pieces.reduce((s, p) => Math.max(s, p.length), 0), floor = 3 * row;
  // (Small, or hardly more and high over the ground.)
  for (const p of pieces) if (p.length < most / 40 || (p.length < most / 8 && p.every((i) => i % sheet > floor))) for (const i of p) F[i] = 1;
}

/** How far its surface may stray from the wood's own, m, in full and at its middle level; how many times that high up (make.ts highUp: no one stands near). */
const STRAYS = [0.015, 0.045] as const;
const highUp = (_x: number, y: number) => Math.min(3.2, 1 + Math.max(0, y - 4) / 4);

/** A tree's thick wood: laid into a mesh at a level (0 full, then 1 its middle one), in `most` triangles or so; none, where it has no wood thick enough. */
export type Wood = { lay: (m: Mesh, mat: number, level: 0 | 1, most: number) => void };
export function woodOf(segs: readonly Seg[], size: number, cuts: readonly Cut[] = []): Wood | null {
  if (!segs.length) return null;
  const lo: V3 = [Infinity, Infinity, Infinity], hi: V3 = [-Infinity, -Infinity, -Infinity];
  for (const s of segs)
    for (let k = 0; k < 3; k++) {
      const pad = Math.max(s.ra, s.rb) * 1.6 + 0.1;
      lo[k] = Math.min(lo[k]!, s.a[k]! - pad, s.b[k]! - pad);
      hi[k] = Math.max(hi[k]!, s.a[k]! + pad, s.b[k]! + pad);
    }
  lo[1] = Math.max(lo[1], UNDER);
  const cell = Math.max(size, Math.cbrt(((hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2])) / MOST));
  const [nx, ny, nz] = [0, 1, 2].map((k) => Math.ceil((hi[k]! - lo[k]!) / cell) + 1) as V3;
  const F = new Float32Array(nx * ny * nz).fill(1);
  const row = nx, sheet = nx * ny;
  // (A wide tree's grid is coarser than asked: thinner than it holds, a limb came out in bits that hung in the air.)
  const least = cell > size * 1.001 ? 0.9 * cell : 0;

  const chains = new Map<number, Seg[]>();
  segs.forEach((s, i) => {
    const key = s.chain ?? -1 - i, c = chains.get(key);
    if (c) c.push(s);
    else chains.set(key, [s]);
  });
  // Each limb's distance, near it alone (`D`, how far its blend reaches there `K`), then blended into what is there: each joint filleted.
  const D = new Float32Array(F.length).fill(Infinity), K = new Float32Array(F.length);
  const touched: number[] = [];
  for (const chain of chains.values()) {
    touched.length = 0;
    for (const s of chain) {
      const thick = Math.max(s.ra, s.rb), band = thick * 1.55 + 0.03 + 3 * cell;
      const [x0, y0, z0] = [0, 1, 2].map((k) => Math.max(0, Math.floor((Math.min(s.a[k]!, s.b[k]!) - band - lo[k]!) / cell))) as V3;
      const [x1, y1, z1] = [0, 1, 2].map((k) => Math.min([nx, ny, nz][k]! - 1, Math.ceil((Math.max(s.a[k]!, s.b[k]!) + band - lo[k]!) / cell))) as V3;
      const [bx, by, bz] = [s.b[0] - s.a[0], s.b[1] - s.a[1], s.b[2] - s.a[2]];
      const bb = bx * bx + by * by + bz * bz || 1;
      for (let z = z0; z <= z1; z++)
        for (let y = y0; y <= y1; y++) {
          const [py, pz] = [lo[1] + y * cell - s.a[1], lo[2] + z * cell - s.a[2]];
          let i = z * sheet + y * row + x0;
          for (let x = x0; x <= x1; x++, i++) {
            const px = lo[0] + x * cell - s.a[0];
            const t = Math.min(1, Math.max(0, (px * bx + py * by + pz * bz) / bb));
            const [dx, dy, dz] = [px - bx * t, py - by * t, pz - bz * t];
            const r = Math.max(least, s.ra + (s.rb - s.ra) * t), d = Math.sqrt(dx * dx + dy * dy + dz * dz) - r;
            if (d >= D[i]!) continue;
            if (D[i] === Infinity) touched.push(i);
            D[i] = d;
            K[i] = Math.max(0.03, 0.55 * r);
          }
        }
    }
    for (const i of touched) {
      const a = F[i]!, d = D[i]!, k = K[i]!;
      const h = Math.max(k - Math.abs(a - d), 0) / k;
      F[i] = Math.min(a, d) - h * h * k * 0.25;
      D[i] = Infinity;
    }
  }

  // What its breaks took (breaks.ts), their faces torn wood: each triangle wholly on one, flat, of another material.
  const torn = cuts.map((c) => ({ p: c.p, ...cutter(c) }));
  for (const { p, at, far } of torn) {
    const [x0, y0, z0] = [0, 1, 2].map((k) => Math.max(0, Math.floor((p[k]! - far - lo[k]!) / cell))) as V3, [x1, y1, z1] = [0, 1, 2].map((k) => Math.min([nx, ny, nz][k]! - 1, Math.ceil((p[k]! + far - lo[k]!) / cell))) as V3;
    for (let z = z0; z <= z1; z++)
      for (let y = y0; y <= y1; y++)
        for (let x = x0, i = z * sheet + y * row + x0; x <= x1; x++, i++) if (F[i]! < cell) F[i] = Math.max(F[i]!, at([lo[0] + x * cell, lo[1] + y * cell, lo[2] + z * cell]));
  }
  if (torn.length) loose(F, nx, ny, nz);

  // Surface nets: a corner in each cell the surface crosses, at the mean of its crossings.
  const vid = new Int32Array(F.length).fill(-1);
  const first: number[] = [], crossed: number[] = [];
  const C = [0, 1, row, row + 1, sheet, sheet + 1, sheet + row, sheet + row + 1];
  const E = [0, 1, 2, 3, 4, 5, 6, 7, 0, 2, 1, 3, 4, 6, 5, 7, 0, 4, 1, 5, 2, 6, 3, 7];
  for (let z = 0; z < nz - 1; z++)
    for (let y = 0; y < ny - 1; y++)
      for (let x = 0, i = z * sheet + y * row; x < nx - 1; x++, i++) {
        let inside = 0;
        for (let q = 0; q < 8; q++) if (F[i + C[q]!]! < 0) inside++;
        if (inside === 0 || inside === 8) continue;
        let [sx, sy, sz, n] = [0, 0, 0, 0];
        for (let e = 0; e < 24; e += 2) {
          const [p, q] = [E[e]!, E[e + 1]!], a = F[i + C[p]!]!, b = F[i + C[q]!]!;
          if (a < 0 === b < 0) continue;
          const t = a / (a - b);
          sx += (p & 1) + ((q & 1) - (p & 1)) * t;
          sy += ((p >> 1) & 1) + (((q >> 1) & 1) - ((p >> 1) & 1)) * t;
          sz += (p >> 2) + ((q >> 2) - (p >> 2)) * t;
          n++;
        }
        vid[i] = first.push(lo[0] + (x + sx / n) * cell, lo[1] + (y + sy / n) * cell, lo[2] + (z + sz / n) * cell) / 3 - 1;
        crossed.push(i);
      }
  const tris: number[] = [];
  const quad = (a: number, b: number, c: number, d: number, flip: boolean) => {
    if (a < 0 || b < 0 || c < 0 || d < 0) return;
    if (flip) tris.push(a, d, c, a, c, b);
    else tris.push(a, b, c, a, c, d);
  };
  // (From each crossed cell's own first corner, the edges along x, y and z: the four cells round each make a quad.)
  for (const i of crossed) {
    const v0 = F[i]! < 0;
    const [x, y, z] = [i % row, Math.floor(i / row) % ny, Math.floor(i / sheet)];
    if (!x || !y || !z) continue;
    if (v0 !== F[i + 1]! < 0) quad(vid[i - row - sheet]!, vid[i - sheet]!, vid[i]!, vid[i - row]!, v0);
    if (v0 !== F[i + row]! < 0) quad(vid[i - 1 - sheet]!, vid[i - 1]!, vid[i]!, vid[i - sheet]!, v0);
    if (v0 !== F[i + sheet]! < 0) quad(vid[i - 1 - row]!, vid[i - row]!, vid[i]!, vid[i - 1]!, v0);
  }
  const folder = new Folder(Float64Array.from(first), tris, highUp);

  // Each corner's normal from the field, and the way the wood runs there, blended between the limbs that meet: after the simplification, so the light is
  // the smooth surface's.
  const sample = (px: number, py: number, pz: number) => {
    const [fx, fy, fz] = [(px - lo[0]) / cell, (py - lo[1]) / cell, (pz - lo[2]) / cell];
    const [x, y, z] = [Math.min(nx - 2, Math.max(0, Math.floor(fx))), Math.min(ny - 2, Math.max(0, Math.floor(fy))), Math.min(nz - 2, Math.max(0, Math.floor(fz)))];
    const [u, v, w] = [fx - x, fy - y, fz - z], i = z * sheet + y * row + x;
    const g = (o: number) => (F[i + o]! * (1 - u) + F[i + o + 1]! * u) * (1 - v) + (F[i + o + row]! * (1 - u) + F[i + o + row + 1]! * u) * v;
    return g(0) * (1 - w) + g(sheet) * w;
  };
  const ways = segs.map((s): V3 => {
    const [x, y, z] = [s.b[0] - s.a[0], s.b[1] - s.a[1], s.b[2] - s.a[2]], l = (Math.hypot(x, y, z) || 1) * (x * 0.2 + y + z * 0.1 < 0 ? -1 : 1);
    return [x / l, y / l, z / l];
  });
  const ds = new Float64Array(segs.length);
  const e = cell * 0.7;
  const corner = (x: number, y: number, z: number, mat: number): number[] => {
    const n: V3 = [sample(x + e, y, z) - sample(x - e, y, z), sample(x, y + e, z) - sample(x, y - e, z), sample(x, y, z + e) - sample(x, y, z - e)];
    const ln = Math.hypot(...n) || 1;
    let best = Infinity;
    segs.forEach((s, i) => {
      const [bx, by, bz, px, py, pz] = [s.b[0] - s.a[0], s.b[1] - s.a[1], s.b[2] - s.a[2], x - s.a[0], y - s.a[1], z - s.a[2]];
      const t = Math.min(1, Math.max(0, (px * bx + py * by + pz * bz) / (bx * bx + by * by + bz * bz || 1)));
      ds[i] = Math.sqrt((px - bx * t) ** 2 + (py - by * t) ** 2 + (pz - bz * t) ** 2) - (s.ra + (s.rb - s.ra) * t);
      if (ds[i]! < best) best = ds[i]!;
    });
    const w: V3 = [0, 0, 0];
    for (let i = 0; i < ds.length; i++) {
      const k = Math.exp((best - ds[i]!) / 0.06);
      if (k >= 0.01) for (let q = 0; q < 3; q++) w[q] = w[q]! + ways[i]![q]! * k;
    }
    const lw = Math.hypot(...w) || 1;
    return [x, y, z, n[0] / ln, n[1] / ln, n[2] / ln, w[0] / lw, w[1] / lw, w[2] / lw, mat, 0, 0];
  };
  return {
    lay(m, mat, level, most) {
      folder.down(STRAYS[level], most);
      for (let tol = 2 * STRAYS[level]; folder.left > 1.15 * most && tol < 1; tol *= 2) folder.down(tol, most);
      const { verts, tris: kept } = folder.now(), look = new Map<number, number[]>(), at = (c: number): V3 => [verts[3 * c]!, verts[3 * c + 1]!, verts[3 * c + 2]!];
      const own = (c: number) => {
        let made = look.get(c);
        if (!made) look.set(c, (made = corner(...at(c), mat)));
        return made;
      };
      const broke = new Map<number, boolean>(), onBreak = (c: number) => {
        let is = broke.get(c);
        if (is === undefined) broke.set(c, (is = torn.some((t) => t.at(at(c)) > -0.45 * cell)));
        return is;
      };
      for (let t = 0; t < kept.length; t += 3) {
        const three = [kept[t]!, kept[t + 1]!, kept[t + 2]!];
        if (!torn.length || !three.every(onBreak)) {
          for (const i of three) m.out.push(...own(i));
          continue;
        }
        const [a, b, c] = three.map(at) as [V3, V3, V3], [p, q] = [[b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]] as [V3, V3];
        let n: V3 = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
        const ln = Math.hypot(...n) || 1, soft = own(three[0]!), way = n[0] * soft[3]! + n[1] * soft[4]! + n[2] * soft[5]! < 0 ? -1 : 1;
        n = [(way * n[0]) / ln, (way * n[1]) / ln, (way * n[2]) / ln];
        for (const i of three) m.out.push(...at(i), ...n, ...own(i).slice(6, 9), MAT.torn, 0, 0);
      }
    },
  };
}
