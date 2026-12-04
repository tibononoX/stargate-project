import { describe, expect, it } from 'vitest';
import { around, grow, pathBounds, union, within } from '../src/lib/bounds.ts';

describe('pathBounds (the box a path is drawn in)', () => {
  it('holds every point of straight paths, absolute and relative, H and V, repeated arguments, closed subpaths', () => {
    expect(pathBounds('M10,20L30,5L25,40Z')).toEqual({ x: 10, y: 5, w: 20, h: 35 });
    expect(pathBounds('m10 20 l20-15 -5 35z')).toEqual({ x: 10, y: 5, w: 20, h: 35 });
    expect(pathBounds('M0,0H50V-10h-60v5')).toEqual({ x: -10, y: -10, w: 60, h: 10 });
    // After Z the pen is back at the subpath's start (a relative move goes from there).
    expect(pathBounds('M10,10l5,0l0,5zm-20,0l1,1')).toEqual({ x: -10, y: 10, w: 25, h: 5 });
    // Numbers run together, as SVG allows.
    expect(pathBounds('M.5.5L-1-2e1')).toEqual({ x: -1, y: -20, w: 2, h: 21 });
    expect(pathBounds('')).toBeNull();
  });

  it('holds curves within their handles (S and T mirroring the last one)', () => {
    expect(pathBounds('M0,0C10,-20 30,40 40,0')).toEqual({ x: 0, y: -20, w: 40, h: 60 });
    expect(pathBounds('M0,0Q20,30 40,0T80,0')).toEqual({ x: 0, y: -30, w: 80, h: 60 });
    expect(pathBounds('M0,0c10,-20 30,40 40,0s30,-40 40,0')).toEqual({ x: 0, y: -40, w: 80, h: 80 });
  });

  it('holds arcs within their ellipse: a full circle drawn as two arcs, a tilted one, radii too small', () => {
    expect(pathBounds('M40,50a10,10 0 1,0 20,0a10,10 0 1,0 -20,0')).toEqual({ x: 40, y: 40, w: 20, h: 20 });
    // An ellipse 20 by 5 turned upright, from its top to its bottom.
    const tall = pathBounds('M0,-20A20,5 90 0 1 0,20')!;
    expect(tall.x).toBeLessThanOrEqual(-5);
    expect(tall.x + tall.w).toBeGreaterThanOrEqual(5);
    expect(tall.h).toBeGreaterThanOrEqual(40);
    expect(tall.h).toBeLessThanOrEqual(41);
    // Radii too small for the ends: scaled up to a half circle.
    const half = pathBounds('M0,0A1,1 0 0 1 20,0')!;
    expect(half.y).toBeLessThanOrEqual(-10);
  });

  it('holds what the browser draws: sampled points of each curve inside the box', () => {
    const cubic = (t: number) => [3 * (1 - t) ** 2 * t * 10 + 3 * (1 - t) * t * t * 30 + t ** 3 * 40, 3 * (1 - t) ** 2 * t * -20 + 3 * (1 - t) * t * t * 40];
    const b = pathBounds('M0,0C10,-20 30,40 40,0')!;
    for (let t = 0; t <= 1; t += 0.05) {
      const [x, y] = cubic(t) as [number, number];
      expect(x).toBeGreaterThanOrEqual(b.x);
      expect(x).toBeLessThanOrEqual(b.x + b.w);
      expect(y).toBeGreaterThanOrEqual(b.y);
      expect(y).toBeLessThanOrEqual(b.y + b.h);
    }
  });
});

describe('boxes', () => {
  it('grow, join, clip and surround in whole pixels', () => {
    expect(grow({ x: 10.5, y: 0, w: 5, h: 5 }, 2)).toEqual({ x: 8, y: -2, w: 10, h: 9 });
    expect(union([{ x: 0, y: 0, w: 5, h: 5 }, null, { x: 10, y: -5, w: 1, h: 1 }])).toEqual({ x: 0, y: -5, w: 11, h: 10 });
    expect(union([])).toBeNull();
    expect(within({ x: -10, y: -10, w: 30, h: 30 }, { x: 0, y: 0, w: 100, h: 100 })).toEqual({ x: 0, y: 0, w: 20, h: 20 });
    expect(within({ x: 200, y: 0, w: 5, h: 5 }, { x: 0, y: 0, w: 100, h: 100 })).toBeNull();
    expect(around(10, 10, 2.5)).toEqual({ x: 7, y: 7, w: 6, h: 6 });
  });
});
