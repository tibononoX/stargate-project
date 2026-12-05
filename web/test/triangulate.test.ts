// Polygons cut into triangles (lib/triangulate.ts): what they cover is what SVG fills.
import { describe, expect, it } from 'vitest';
import { flatten } from '../src/lib/glPath.ts';
import { circle } from '../src/lib/shapes.ts';
import { pointInRing, ringArea, triangulate, trianglesArea } from '../src/lib/triangulate.ts';
import { seededRandom } from '@stargate/shared';

const rings = (d: string) => flatten(d, 0.01).map((p) => p.points);
const area = (d: string) => trianglesArea(triangulate(rings(d)));

describe('triangulate', () => {
  it('fills squares and concave shapes, either way round', () => {
    expect(area('M0,0L10,0L10,10L0,10Z')).toBeCloseTo(100);
    expect(area('M0,0L0,10L10,10L10,0Z')).toBeCloseTo(100);
    // An L.
    expect(area('M0,0L10,0L10,4L4,4L4,10L0,10Z')).toBeCloseTo(64);
    // Points repeated and straight through.
    expect(area('M0,0L5,0L5,0L10,0L10,10L0,10L0,5Z')).toBeCloseTo(100);
  });

  it('fills a skyline over its foot exactly, triangles never outside it', () => {
    const random = seededRandom(3, 1);
    const pts: number[] = [];
    for (let x = 0; x <= 1920; x += 4) pts.push(x, 300 + Math.sin(x / 40) * 60 + random() * 30);
    pts.push(1920, 700, 0, 700);
    const t = triangulate([pts]);
    expect(trianglesArea(t)).toBeCloseTo(Math.abs(ringArea(pts)) / 2, 0);
    for (let k = 0; k < t.length; k += 6) {
      const cx = (t[k]! + t[k + 2]! + t[k + 4]!) / 3;
      const cy = (t[k + 1]! + t[k + 3]! + t[k + 5]!) / 3;
      expect(pointInRing(pts, cx, cy)).toBe(true);
    }
  });

  it('leaves holes open (a ring turning the other way inside another)', () => {
    const outer = [0, 0, 100, 0, 100, 100, 0, 100];
    const hole = [30, 30, 30, 70, 70, 70, 70, 30];
    expect(trianglesArea(triangulate([outer, hole]))).toBeCloseTo(10000 - 1600);
    // Two holes, and a ring of its own beside.
    const hole2 = [80, 80, 80, 90, 90, 90, 90, 80];
    const beside = [200, 0, 210, 0, 210, 10, 200, 10];
    expect(trianglesArea(triangulate([outer, hole, hole2, beside]))).toBeCloseTo(10000 - 1600 - 100 + 100);
  });

  it('fills circles drawn as arcs, and many at once', () => {
    expect(area(circle(50, 50, 20))).toBeCloseTo(Math.PI * 400, -1);
    const many = Array.from({ length: 30 }, (_, i) => circle(i * 50, 10, 8)).join('');
    expect(area(many)).toBeCloseTo(30 * Math.PI * 64, -2);
  });

  it('ends on rings that cross themselves, covering them', () => {
    const bow = triangulate([[0, 0, 10, 10, 10, 0, 0, 10]]);
    expect(trianglesArea(bow)).toBeGreaterThan(0);
    const random = seededRandom(9, 2);
    for (let n = 0; n < 50; n++) {
      const pts = Array.from({ length: 40 }, () => random() * 100);
      expect(() => triangulate([pts])).not.toThrow();
    }
  });

  it('fills a star (many reflex corners) exactly', () => {
    const pts: number[] = [];
    for (let i = 0; i < 40; i++) {
      const r = i % 2 ? 20 : 50;
      const a = (i / 40) * Math.PI * 2;
      pts.push(Math.cos(a) * r, Math.sin(a) * r);
    }
    expect(trianglesArea(triangulate([pts]))).toBeCloseTo(Math.abs(ringArea(pts)) / 2, 3);
  });
});
