// What the tests of the puddle jumper look at it with (jumper.test.ts, jumperPods.test.ts): its faces, the first one a ray meets, the holes there are in a part
// of it seen close up from all round.
import { MAT, STRIDE } from '../src/tuner/ships/mesh.ts';

export type V3 = [number, number, number];
export const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
export const facesOf = (data: Float32Array) =>
  Array.from({ length: data.length / STRIDE / 3 }, (_, k) => {
    const p = [0, 1, 2].map((c): V3 => [0, 1, 2].map((a) => data[(k * 3 + c) * STRIDE + a]!) as V3);
    const [e1, e2] = [sub(p[1]!, p[0]!), sub(p[2]!, p[0]!)];
    return { p: p[0]!, e1, e2, n: cross(e1, e2), reach: Math.max(dot(e1, e1), dot(e2, e2)), mat: data[k * 3 * STRIDE + 13]! };
  });
export type Faces = ReturnType<typeof facesOf>;
/** (Without its plates' rubbed edges: strips of paint 2 mm off them, seen through from behind as paint is.) */
export const skin = (data: Float32Array): Faces => facesOf(data).filter((f) => f.mat !== MAT.rim);
export const corners = (data: Float32Array) => Array.from({ length: data.length / STRIDE }, (_, k) => data.subarray(k * STRIDE, (k + 1) * STRIDE));
/**
 * The first face a ray meets: how far along it (m), whether its front (the side drawn) or its back, its material. Of two in one place, the front.
 */
export function meet(from: V3, way: V3, faces: Faces): { far: number; back: boolean; mat: number } {
  let [far, back, mat] = [Infinity, false, -1];
  for (const f of faces) {
    // (Quickly past those further from the ray than they are long.)
    const [x, y, z] = [f.p[0] - from[0], f.p[1] - from[1], f.p[2] - from[2]];
    const along = x * way[0] + y * way[1] + z * way[2];
    if (x * x + y * y + z * z - along * along > f.reach * 1.001 + 1e-6) continue;
    const q = cross(way, f.e2);
    const det = dot(f.e1, q);
    if (Math.abs(det) < 1e-12) continue;
    const s = sub(from, f.p);
    const u = dot(s, q) / det;
    if (u < 0 || u > 1) continue;
    const r = cross(s, f.e1);
    const v = dot(way, r) / det;
    if (v < 0 || u + v > 1) continue;
    const t = dot(f.e2, r) / det;
    if (t <= 0 || t > far + 1e-4) continue;
    const behind = dot(f.n, way) > 0;
    if (t < far - 1e-4) [far, back, mat] = [t, behind, f.mat];
    else if (!behind) back = false;
  }
  return { far, back, mat };
}
/**
 * Parts of it (a box each) seen close up from all round, pixel by pixel, without perspective: each place where the first face met is a back and
 * no front lies just behind it, a hole on screen, as backs are not drawn. (A seam's paint lies 3 mm off what it is painted on.)
 */
export type Box = readonly [number, number, number, number, number, number];
export function holesIn(boxes: readonly Box[], faces: Faces): string[][] {
  const STEP = 0.004;
  const views = boxes.map(([x0, x1, y0, y1, z0, z1]) => {
    const half = Math.hypot(x1 - x0, y1 - y0, z1 - z0) / 2;
    const n = Math.ceil((2 * half) / STEP);
    return { mid: [(x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2] as V3, half, n, front: new Float32Array(n * n), back: new Float32Array(n * n), found: [] as string[] };
  });
  // (Each face's first corner and its two edges; then the same across, up and toward the eye.)
  const numbers = Float64Array.from(faces.flatMap((f) => [...f.p, ...f.e1, ...f.e2]));
  const seen = new Float64Array(numbers.length);
  for (const lift of [-50, -20, 10, 45])
    for (let yaw = 7 + lift / 5; yaw < 360; yaw += 45) {
      const [a, b] = [(yaw * Math.PI) / 180, (lift * Math.PI) / 180];
      const toward: V3 = [Math.sin(a) * Math.cos(b), Math.sin(b), Math.cos(a) * Math.cos(b)];
      const right: V3 = [Math.cos(a), 0, -Math.sin(a)];
      const up = cross(toward, right);
      const on = (w: V3, i: number) => w[0] * numbers[i]! + w[1] * numbers[i + 1]! + w[2] * numbers[i + 2]!;
      for (let i = 0; i < numbers.length; i += 3) {
        seen[i] = on(right, i);
        seen[i + 1] = on(up, i);
        seen[i + 2] = on(toward, i);
      }
      for (const [k, { mid, half, n, front, back, found }] of views.entries()) {
        const [midRight, midUp, midToward] = [dot(mid, right), dot(mid, up), dot(mid, toward)];
        front.fill(-Infinity);
        back.fill(-Infinity);
        for (let i = 0; i < seen.length; i += 9) {
          // (In pixels from the picture's corner.)
          const ax = (seen[i]! - midRight + half) / STEP - 0.5;
          const bx = seen[i + 3]! / STEP;
          const cx = seen[i + 6]! / STEP;
          const i0 = Math.max(0, Math.ceil(ax + Math.min(0, bx, cx)));
          const i1 = Math.min(n - 1, Math.floor(ax + Math.max(0, bx, cx)));
          if (i0 > i1) continue;
          const ay = (seen[i + 1]! - midUp + half) / STEP - 0.5;
          const by = seen[i + 4]! / STEP;
          const cy = seen[i + 7]! / STEP;
          const j0 = Math.max(0, Math.ceil(ay + Math.min(0, by, cy)));
          const j1 = Math.min(n - 1, Math.floor(ay + Math.max(0, by, cy)));
          const area = bx * cy - by * cx;
          if (j0 > j1 || Math.abs(area) < 1e-6) continue;
          const az = seen[i + 2]! - midToward;
          const bz = seen[i + 5]!;
          const cz = seen[i + 8]!;
          // (What lies beyond the box shows nothing of it, nor do backs on this side of it.)
          if (az + Math.max(0, bz, cz) < -half || (area < 0 && az + Math.min(0, bz, cz) > half)) continue;
          const to = area > 0 ? front : back;
          // (Fronts a hair wider than they are and backs a hair narrower: along an edge two share, neither shows between them.)
          const least = area > 0 ? -1e-3 : 1e-3;
          const [du, dv] = [cy / area, -by / area];
          for (let y = j0; y <= j1; y++) {
            // (How much of each edge is in a place along this row, at its start; then the stretch of it where that is within the face.)
            const u0 = (-ax * cy - (y - ay) * cx) / area;
            const v0 = (bx * (y - ay) + by * ax) / area;
            let [lo, hi] = [i0, i1];
            const keep = (slope: number, at: number) => {
              if (slope > 0) lo = Math.max(lo, Math.ceil((least - at) / slope));
              else if (slope < 0) hi = Math.min(hi, Math.floor((least - at) / slope));
              else if (at < least) hi = -1;
            };
            keep(du, u0);
            keep(dv, v0);
            keep(-du - dv, 1 - u0 - v0);
            for (let x = lo; x <= hi; x++) {
              const z = az + (u0 + du * x) * bz + (v0 + dv * x) * cz;
              if (z > to[y * n + x]!) to[y * n + x] = z;
            }
          }
        }
        const [x0, x1, y0, y1, z0, z1] = boxes[k]!;
        for (let q = 0; q < n * n; q++) {
          if (!(back[q]! > front[q]! + 0.02)) continue;
          const [r, t] = [((q % n) + 0.5) * STEP - half, (Math.floor(q / n) + 0.5) * STEP - half];
          const at = mid.map((m, c) => m + right[c]! * r + up[c]! * t + toward[c]! * back[q]!);
          if (at[0]! >= x0 && at[0]! <= x1 && at[1]! >= y0 && at[1]! <= y1 && at[2]! >= z0 && at[2]! <= z1) found.push(`${at.map((v) => v.toFixed(3)).join(' ')} from ${yaw.toFixed(0)}°, ${lift}° up`);
        }
      }
    }
  return views.map((v) => v.found);
}
