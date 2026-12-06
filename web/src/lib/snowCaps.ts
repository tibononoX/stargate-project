// The snow piled on what stands on the ground (rocks, logs, shrubs, the platform's steps: lib/scene.ts Shape `cap`), for
// the graphics card (lib/glLand.ts): along each outline's upward edges, a strip that rises from nothing as the snow
// deepens, thickest where the edge is level, none where it is steep, rounded off at its ends, its underside in its own
// shade. The card lifts its upper edge by how deep the snow is: its triangles never change. Pure.
import { ringArea } from './triangulate.ts';

/** A strip's triangles (x, y in turn), and how far each vertex rises at full snow (px, negative: upwards). */
export type CapStrip = { tris: number[]; rise: number[] };

const inside = (ring: readonly number[], x: number, y: number) => {
  let odd = false;
  for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
    const yi = ring[i + 1]!;
    const yj = ring[j + 1]!;
    if (yi > y !== yj > y && x < ((ring[j]! - ring[i]!) * (y - yi)) / (yj - yi) + ring[i]!) odd = !odd;
  }
  return odd;
};

/** How thick the snow on an outline gets, px: more on a wide thing, never half its height, at most `cap`. */
export const capDepth = (w: number, h: number, cap: number) => Math.min(cap, 2 + 0.055 * w, 0.5 * h);

/**
 * The snow on `rings` (closed outlines, x and y in turn), at most `cap` px of it: `shade` the whole of it, `lit` its
 * upper part, laid over. An edge another outline covers takes none.
 */
export function snowCaps(rings: readonly (readonly number[])[], cap: number): { shade: CapStrip; lit: CapStrip } {
  const shade: CapStrip = { tris: [], rise: [] };
  const lit: CapStrip = { tris: [], rise: [] };
  const boxes = rings.map((r) => {
    let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity;
    for (let i = 0; i < r.length; i += 2) (x0 = Math.min(x0, r[i]!)), (x1 = Math.max(x1, r[i]!)), (y0 = Math.min(y0, r[i + 1]!)), (y1 = Math.max(y1, r[i + 1]!));
    return { x0, x1, y0, y1 };
  });
  rings.forEach((ring, k) => {
    const n = ring.length / 2;
    const box = boxes[k]!;
    const depth = capDepth(box.x1 - box.x0, box.y1 - box.y0, cap);
    if (n < 3 || !(depth > 0.8)) return;
    const way = Math.sign(ringArea([...ring]));
    if (!way) return;
    // Its edges that face up, in runs (from after one that doesn't, so that none is cut in two).
    const up = Array.from({ length: n }, (_, i) => {
      const j = (i + 1) % n;
      const dx = ring[2 * j]! - ring[2 * i]!;
      const len = Math.hypot(dx, ring[2 * j + 1]! - ring[2 * i + 1]!);
      return len > 0 && (way * dx) / len > 0.3;
    });
    const first = up.indexOf(false);
    if (first < 0) return;
    let run: number[] = [];
    for (let s = 1; s <= n; s++) {
      const i = (first + s) % n;
      if (up[i]) run.push(i);
      if ((!up[i] || s === n) && run.length) {
        layRun([...run, (run[run.length - 1]! + 1) % n].map((p): [number, number] => [ring[2 * p]!, ring[2 * p + 1]!]), k, depth);
        run = [];
      }
    }
  });
  return { shade, lit };

  function layRun(points: [number, number][], own: number, depth: number) {
    const at = [0];
    for (let i = 1; i < points.length; i++) at.push(at[i - 1]! + Math.hypot(points[i]![0] - points[i - 1]![0], points[i]![1] - points[i - 1]![1]));
    const length = at[at.length - 1]!;
    if (length < 4) return;
    const count = Math.max(4, Math.min(48, Math.round(length / 7)));
    const samples: { x: number; y: number; level: number }[] = [];
    let seg = 1;
    for (let i = 0; i <= count; i++) {
      const s = (i / count) * length;
      while (seg < points.length - 1 && at[seg]! < s) seg++;
      const [ax, ay] = points[seg - 1]!;
      const [bx, by] = points[seg]!;
      const t = (s - at[seg - 1]!) / Math.max(1e-6, at[seg]! - at[seg - 1]!);
      const x = ax + (bx - ax) * t;
      const y = ay + (by - ay) * t;
      const steep = Math.abs(bx - ax) / Math.max(1e-6, Math.hypot(bx - ax, by - ay));
      const covered = rings.some((r, q) => q !== own && x > boxes[q]!.x0 && x < boxes[q]!.x1 && y - 1.5 > boxes[q]!.y0 && y - 1.5 < boxes[q]!.y1 && inside(r, x, y - 1.5));
      samples.push({ x, y, level: covered ? 0 : Math.min(1, Math.max(0, (steep - 0.35) / 0.45)) });
    }
    // Rounded off at the ends, evened along the edge, a little uneven by where it lies.
    const lifts = samples.map((p, i) => {
      const near = samples.slice(Math.max(0, i - 2), i + 3);
      const level = near.reduce((sum, q) => sum + q.level, 0) / near.length;
      const end = Math.min(1, (Math.min(i, count - i) / count) * length / (1.6 * depth + 2));
      const uneven = 0.86 + 0.14 * Math.sin(p.x * 0.11 + p.y * 0.07) * Math.sin(p.x * 0.047);
      return depth * Math.min(1, 1.25 * level) * Math.sqrt(end * (2 - end)) * uneven * (p.level > 0 ? 1 : 0);
    });
    const quad = (strip: CapStrip, i: number, sink: number, from: number) => {
      const a = samples[i]!;
      const b = samples[i + 1]!;
      const [la, lb] = [lifts[i]!, lifts[i + 1]!];
      if (la <= 0 && lb <= 0) return;
      // (Two triangles: the edge itself, and the same points risen.)
      strip.tris.push(a.x, a.y + sink, b.x, b.y + sink, b.x, b.y, a.x, a.y + sink, b.x, b.y, a.x, a.y);
      strip.rise.push(-from * la, -from * lb, -lb, -from * la, -lb, -la);
    };
    for (let i = 0; i < count; i++) {
      quad(shade, i, 0.8, 0);
      quad(lit, i, 0, 0.36);
    }
  }
}
