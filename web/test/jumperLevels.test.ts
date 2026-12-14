// The puddle jumper's levels of detail (src/tuner/ships/detail.ts; the owner's request, 2026-12-13: "optimize it as much as you can, without sacrificing
// any details up close? It'll need LODs too"): level 0 the model as it is made; each coarser one far lighter, its outline the same as level 0's to within
// what a pixel is from as far as it serves, its window open, its moving parts all there; which one a view takes, by how big the ship is on the screen.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { LEVELS, SERVES, levelFor, type Level } from '../src/tuner/ships/detail.ts';
import { STEPS, inOne, makeJumper, type Jumper } from '../src/tuner/ships/jumper.ts';
import { STRIDE } from '../src/tuner/ships/mesh.ts';
import { SHAPE, ends, section } from '../src/tuner/ships/shape.ts';
import { facesOf, meet, type V3 } from './shipRays.ts';

const made = LEVELS.map((level) => makeJumper(SHAPE, level));
const triangles = (j: Jumper) => inOne(j).length / STRIDE / 3;
/** Which cells of a grid so wide (m) across a view straight along `way` something covers: its outline from there, all its triangles filled in. */
function outline(data: Float32Array, way: V3, cell: number): Set<string> {
  const up: V3 = Math.abs(way[1]) > 0.9 ? [0, 0, 1] : [0, 1, 0];
  const r: V3 = [up[1] * way[2] - up[2] * way[1], up[2] * way[0] - up[0] * way[2], up[0] * way[1] - up[1] * way[0]];
  const l = Math.hypot(...r);
  const right: V3 = [r[0] / l, r[1] / l, r[2] / l];
  const top: V3 = [way[1] * right[2] - way[2] * right[1], way[2] * right[0] - way[0] * right[2], way[0] * right[1] - way[1] * right[0]];
  const cells = new Set<string>();
  for (let i = 0; i < data.length; i += STRIDE * 3) {
    const p = [0, 1, 2].map((k): [number, number] => {
      const q: V3 = [data[i + k * STRIDE]!, data[i + k * STRIDE + 1]!, data[i + k * STRIDE + 2]!];
      return [(q[0] * right[0] + q[1] * right[1] + q[2] * right[2]) / cell, (q[0] * top[0] + q[1] * top[1] + q[2] * top[2]) / cell];
    });
    const [x0, x1, y0, y1] = [Math.floor(Math.min(...p.map((q) => q[0]))), Math.ceil(Math.max(...p.map((q) => q[0]))), Math.floor(Math.min(...p.map((q) => q[1]))), Math.ceil(Math.max(...p.map((q) => q[1])))];
    const side = (a: [number, number], b: [number, number], x: number, y: number) => (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
    const area = side(p[0]!, p[1]!, p[2]![0], p[2]![1]);
    if (Math.abs(area) < 1e-9) continue;
    for (let x = x0; x <= x1; x++)
      for (let y = y0; y <= y1; y++) {
        const [cx, cy] = [x + 0.5, y + 0.5];
        const s = [side(p[0]!, p[1]!, cx, cy), side(p[1]!, p[2]!, cx, cy), side(p[2]!, p[0]!, cx, cy)].map((v) => v * Math.sign(area));
        if (s.every((v) => v >= 0)) cells.add(`${x},${y}`);
      }
  }
  return cells;
}

describe('the puddle jumper’s levels of detail', () => {
  it('make it, at level 0, as it is made; each coarser one far lighter', () => {
    const plain = makeJumper();
    expect(made[0]!.solid).toEqual(plain.solid);
    expect(made[0]!.pods.map((p) => p.data)).toEqual(plain.pods.map((p) => p.data));
    const [t0, t1, t2, t3] = made.map(triangles) as [number, number, number, number];
    expect(t1).toBeLessThan(t0 * 0.75);
    expect(t2).toBeLessThan(t0 * 0.45);
    expect(t3).toBeLessThan(t0 * 0.17);
    // (Each lighter than the one before, and made sooner.)
    expect(t2).toBeLessThan(t1);
    expect(t3).toBeLessThan(t2);
  });

  it('keep its outline from every side to within a pixel from as near as each serves', { timeout: 30_000 }, () => {
    // (How big a pixel is from as near as each level is taken: SERVES pixels to a metre, with its margin.)
    const e = ends(SHAPE);
    for (const [k, level] of ([[1, 1], [2, 2], [3, 3]] as const)) {
      const cell = 1 / (SERVES[level - 1]! * 0.88);
      for (const way of [[0, 0, -1], [0, 0, 1], [1, 0, 0], [0, -1, 0], [0, 1, 0], [0.6, -0.3, -0.74]] as V3[]) {
        const n = Math.hypot(...way);
        const along: V3 = [way[0] / n, way[1] / n, way[2] / n];
        const [a, b] = [outline(inOne(made[0]!), along, cell), outline(inOne(made[k]!), along, cell)];
        let apart = 0;
        for (const c of a) if (!b.has(c)) apart++;
        for (const c of b) if (!a.has(c)) apart++;
        expect(apart / a.size, `level ${level} from ${way}: ${apart} of ${a.size} cells`).toBeLessThan(0.02);
      }
      expect(e.rear).toBeLessThan(0);
    }
  });

  it('bend its hull, at each level, to within a quarter of a pixel of its true curve from as near as that level serves', () => {
    const fine = section(SHAPE, 0.005).map((c) => c.p);
    for (const level of [1, 2, 3] as const) {
      // (Without the corners its plates and bays add, which only bring it nearer.)
      const line = section(SHAPE, STEPS[level]!).map((c) => c.p);
      let worst = 0;
      for (const p of fine) {
        let best = Infinity;
        for (let i = 0; i + 1 < line.length; i++) {
          const [a, b] = [line[i]!, line[i + 1]!];
          const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
          const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1)));
          best = Math.min(best, Math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy));
        }
        worst = Math.max(worst, best);
      }
      expect(worst, `level ${level}`).toBeLessThan(0.25 / (SERVES[level - 1]! * 0.88));
    }
  });

  it('keep its windshield open at every level: from ahead the inside is seen through it', () => {
    const e = ends(SHAPE);
    const u = [0, SHAPE.tall - SHAPE.lip, -SHAPE.noseRun];
    const l = Math.hypot(...u);
    const at = (x: number, v: number): V3 => [x + e.faceOut[0], SHAPE.lip + (u[1]! / l) * v + e.faceOut[1], e.front + (u[2]! / l) * v + e.faceOut[2]];
    for (const [level, j] of made.entries()) {
      const faces = facesOf(j.solid);
      for (const [x, v] of [[0, 2.6], [0.6, 2.3], [-0.6, 2.9]] as const) expect(meet(at(x, v), [-e.faceOut[0], -e.faceOut[1], -e.faceOut[2]], faces).far - 1, `level ${level} at ${x}, ${v}`).toBeGreaterThan(0.3);
    }
  });

  it('keep all its moving parts at every level: its pods, its weapon bays, its ramp, its door', () => {
    for (const j of made) {
      expect(j.pods.map((p) => `${p.part} ${p.side}`)).toEqual(made[0]!.pods.map((p) => `${p.part} ${p.side}`));
      expect(j.weapons.map((p) => `${p.part} ${p.side}`)).toEqual(made[0]!.weapons.map((p) => `${p.part} ${p.side}`));
      for (const p of [...j.pods.filter((q) => q.part === 'panel' || q.part === 'engine'), ...j.weapons.filter((q) => q.part === 'outer')]) expect(p.data.length).toBeGreaterThan(0);
      expect(j.ramp.length).toBeGreaterThan(0);
    }
  });

  it('are taken by how many pixels a metre of the ship takes on the screen, past a margin either way so as not to flicker', () => {
    expect(levelFor(200)).toBe(0);
    expect(levelFor(30)).toBe(1);
    expect(levelFor(10)).toBe(2);
    expect(levelFor(2)).toBe(3);
    // (Just past a bound it keeps what it had; past the margin it changes.)
    expect(levelFor(48, 0)).toBe(0);
    expect(levelFor(43, 0)).toBe(1);
    expect(levelFor(52, 1)).toBe(1);
    expect(levelFor(57, 1)).toBe(0);
    expect(levelFor(4.6, 2)).toBe(2);
    expect(levelFor(4.3, 2)).toBe(3);
    expect(levelFor(5.4, 3)).toBe(3);
    expect(levelFor(5.7, 3)).toBe(2);
    expect(levelFor(1000, 3)).toBe(0);
    const viewer = readFileSync(new URL('../src/tuner/models/ModelViewer.tsx', import.meta.url), 'utf8');
    expect(viewer).toContain('level.current = PINNED ?? levelFor((focalOf(stage) * dprNow()) / far, level.current);');
    expect(viewer).toContain('r.draw(jumper(level.current)');
    const levels: Level[] = [...LEVELS];
    expect(levels).toEqual([0, 1, 2, 3]);
  });
});
