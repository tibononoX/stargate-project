// A grown tree's thick wood as one smooth surface: its limbs tapered capsules blended into one another, meshed by surface nets and simplified, as the
// hand-made trees' (make.ts woodMesh; `coarse`: so many times simpler), but worked out near the wood alone: a tall crown is nearly all air. Each corner's colour the way the wood runs.
import { simplify, woodStray, type Mesh, type Seg } from './make.ts';

type V3 = [number, number, number];
/** The most cells its grid may have: a coarser one over that. */
const MOST = 7e6;
/** Nothing meshed deeper than this under the ground, m: the open end of its foot, out of sight. */
const UNDER = -0.45;

export function skin(m: Mesh, segs: readonly Seg[], mat: number, size: number, middle: boolean, coarse = 1) {
  if (!segs.length) return;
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
            const r = s.ra + (s.rb - s.ra) * t, d = Math.sqrt(dx * dx + dy * dy + dz * dz) - r;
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

  // Surface nets: a corner in each cell the surface crosses, at the mean of its crossings.
  const vid = new Int32Array(F.length).fill(-1);
  const verts: V3[] = [], crossed: number[] = [];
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
        vid[i] = verts.push([lo[0] + (x + sx / n) * cell, lo[1] + (y + sy / n) * cell, lo[2] + (z + sz / n) * cell]) - 1;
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
  const { tol, grow } = woodStray(middle);
  const kept = simplify(verts, tris, tol * coarse, grow);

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
  const look = new Map<number, number[]>();
  const corner = (c: number): number[] => {
    const had = look.get(c);
    if (had) return had;
    const [x, y, z] = verts[c]!;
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
    const made = [x, y, z, n[0] / ln, n[1] / ln, n[2] / ln, w[0] / lw, w[1] / lw, w[2] / lw, mat, 0, 0];
    look.set(c, made);
    return made;
  };
  for (const i of kept) m.out.push(...corner(i));
}
