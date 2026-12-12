// What hills and thick woods hide of the trees behind them (src/tuner/camera/skyline.ts): never one that can be seen, most of those that cannot.
import { describe, expect, it } from 'vitest';
import { Skyline } from '../src/tuner/camera/skyline.ts';

const one = (n: number) => {
  let h = Math.imul(n ^ 0x9e3779b9, 0x85ebca6b);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  return ((h ^ (h >>> 16)) >>> 0) / 2 ** 32;
};

describe('the skyline', () => {
  it('hides what is wholly behind a hill, not what stands over it, beside it or before it', () => {
    const s = new Skyline();
    expect(s.hides(2000, 0, 250, 10)).toBe(false);
    s.stands(1000, 0, 180, 60);
    expect(s.hides(4000, 0, 100, 60)).toBe(true);
    // (Over it: 60 m at 820 m is 290 m at 4 km.)
    expect(s.hides(4000, 0, 100, 400)).toBe(false);
    expect(s.hides(0, 4000, 100, 60)).toBe(false);
    expect(s.hides(4000, 900, 250, 60)).toBe(false);
    // (Round the eye, all ways: over the turn's end too.)
    for (let a = 0; a < 2 * Math.PI; a += 0.1) {
      s.clear();
      expect(s.hides(4000 * Math.cos(a), 4000 * Math.sin(a), 100, 60)).toBe(false);
      s.stands(1000 * Math.cos(a), 1000 * Math.sin(a), 180, 60);
      expect(s.hides(4000 * Math.cos(a), 4000 * Math.sin(a), 100, 60), a.toFixed(1)).toBe(true);
      expect(s.hides(-4000 * Math.cos(a), -4000 * Math.sin(a), 100, 60)).toBe(false);
    }
  });

  it('looks down into a valley as far as its edge lets it', () => {
    const s = new Skyline();
    // (From 50 m over a plateau: what lies deep behind its edge is hidden, the far side of the valley is not.)
    s.stands(800, 0, 180, -50);
    expect(s.hides(1300, 0, 100, -200)).toBe(true);
    expect(s.hides(3000, 0, 100, -50)).toBe(false);
  });

  it('never hides what can be seen: over any land, every way to what it hides goes under what is nearer', () => {
    let hidden = 0;
    for (let world = 0; world < 40; world++) {
      const at = (i: number, j: number, k: number) => one(world * 7919 + (i + 50) * 104729 + (j + 50) * 1299709 + k * 15485863);
      // (Tiles of 360 m side by side round the eye, each its ground so high at its lowest, its trees' tops so high at their highest.)
      const tiles: { x: number; z: number; low: number; top: number; off: number }[] = [];
      for (let i = -12; i <= 12; i++)
        for (let j = -12; j <= 12; j++) {
          if (!i && !j) continue;
          const low = 160 * (at(i, j, 1) - 0.6);
          tiles.push({ x: i * 360, z: j * 360, low, top: low + 16 + 60 * at(i, j, 2), off: Math.hypot(i * 360, j * 360) });
        }
      tiles.sort((a, b) => a.off - b.off);
      const s = new Skyline();
      for (const [n, t] of tiles.entries()) {
        if (s.hides(t.x, t.z, 255, t.top)) {
          hidden++;
          // (Its highest and nearest corners: each way to them from the eye, under the ground of a nearer tile somewhere along it.)
          for (const [u, v] of [[0, 0], [180, 180], [-180, 180], [180, -180], [-180, -180]] as const) {
            const [x, z] = [t.x + u, t.z + v];
            const off = Math.hypot(x, z);
            const under = tiles.slice(0, n).some((o) => {
              for (let d = 5; d < off; d += 20) if (Math.abs((x * d) / off - o.x) <= 180 && Math.abs((z * d) / off - o.z) <= 180 && (t.top * d) / off < o.low) return true;
              return false;
            });
            expect(under, `${world}: ${t.x}, ${t.z}`).toBe(true);
          }
        }
        s.stands(t.x, t.z, 180, t.low);
      }
    }
    expect(hidden).toBeGreaterThan(3000);
  });
});
