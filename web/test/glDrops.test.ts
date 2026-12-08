// What falls, drawn drop by drop (lib/glDrops.ts): which slants it falls at, where, and that their places cover the view, as the shader
// looks for them. (The picture itself was compared with the shader it replaced, pixel by pixel, 2026-12-08.)
import { describe, expect, it } from 'vitest';
import { dropsOf } from '../src/lib/drops.ts';
import { DROP_LAYERS, MOST_SLANTS, SLANT_STEP, airCells, airShows, gustsAcross, placesAt, slantsBetween, slantsIn, slantsOf, windsIn } from '../src/lib/glDrops.ts';
import { GustTrail, STEADY, frontPace, gustLater } from '../src/lib/gusts.ts';

const view = { x: 0, y: 0, w: 1280, h: 655 };
const violent = () => new GustTrail().about(1700000008, 0.8, 1.765e12 + 1000);

describe('what falls, drop by drop on the graphics card', () => {
  it('falls at every set slant that has a share of it, and no other', () => {
    for (let a = -80; a <= 80; a += 1.7) {
      const has = slantsOf(a).filter((s) => s.share > 0).map((s) => s.nth);
      expect(slantsBetween(a, a)).toEqual(has);
    }
    for (const [from, to] of [[-72, -31], [12, 60], [3, -3]] as const) {
      const between = slantsBetween(from, to);
      for (let a = Math.min(from, to); a <= Math.max(from, to); a += 0.5) for (const s of slantsOf(a)) if (s.share > 0) expect(between).toContain(s.nth);
    }
  });

  it('knows the winds there are in each part of the view', () => {
    const gusts = violent();
    const pace = frontPace(1240, true);
    const [least, most] = gustsAcross(gusts, -1280, 1280, 655, pace, 1);
    for (let x = -1280; x <= 1280; x += 160)
      for (const ragged of [-0.35, 0, 0.35])
        for (const eddy of [0.65, 1, 1.35]) {
          const wind = Math.max(0.1, gustLater(gusts, -x * pace + ragged) * eddy);
          expect(wind).toBeGreaterThanOrEqual(least - 1e-6);
          expect(wind).toBeLessThanOrEqual(most + 1e-6);
        }
    // A strip has fewer winds than the whole; no gust shown, the mean wind alone.
    const strips = windsIn(view, gusts, pace, 1);
    expect(strips.length).toBeGreaterThan(1);
    for (const [a, b] of strips) expect(b - a).toBeLessThanOrEqual(most - least + 1e-6);
    expect(windsIn(view, gusts, pace, 0)).toEqual([[1, 1]]);
  });

  it('looks for a slant only where the wind may give it, and never at more than the shader takes', () => {
    const slant = (wind: number) => (Math.atan(2.7 * wind) * 180) / Math.PI;
    const found = slantsIn(view, windsIn(view, violent(), frontPace(1240, true), 1), slant);
    expect(found.length).toBeGreaterThan(2);
    expect(found.some((s) => s.part.w < view.w)).toBe(true);
    for (const { part } of found) {
      expect(part.x - part.w).toBeGreaterThanOrEqual(-view.w - 1e-6);
      expect(part.x + part.w).toBeLessThanOrEqual(view.w + 1e-6);
    }
    expect(slantsBetween(0, 89.9).length).toBeLessThanOrEqual(MOST_SLANTS);
    expect(slantsIn(view, [[1, 1]], () => 12)).toEqual([{ nth: 2, part: view }]);
  });

  it('has a place for a drop everywhere in the view, at any slant', () => {
    const [column, period] = [6, 120];
    for (const part of [view, { x: 400, y: -30, w: 200, h: 655 }])
      for (let nth = -14; nth <= 14; nth++) {
        const { first, columns, rows } = placesAt(nth, column, period, part);
        const angle = (nth * SLANT_STEP * Math.PI) / 180;
        for (const [x, y] of [[-1, -1], [1, -1], [-1, 1], [1, 1], [0, 0]] as const) {
          const [px, py] = [part.x + x * part.w, part.y + y * part.h];
          const c = Math.floor((px * Math.cos(angle) + py * Math.sin(angle)) / column + 173 * nth);
          expect(c).toBeGreaterThanOrEqual(first);
          expect(c).toBeLessThan(first + columns);
        }
        // As many rows as its longest column needs: no more than the view's diagonal.
        expect(rows * period).toBeLessThanOrEqual(2 * Math.hypot(part.w + 8, part.h + 8) + 2 * period);
      }
  });

  it('draws tens of thousands of drops in the worst storm, not millions', () => {
    const w = { rain: 0.9, snow: 0, hail: 0.6, lightning: 0.8, power: 5, liquid: 'water' as const };
    const looks = dropsOf(w, { light: { r: 200, g: 200, b: 200 }, gravity: 1, density: 1, wind: 40, ground: 900, horizon: 700 });
    let most = 0;
    for (const look of [...looks.far, ...looks.near]) {
      expect(look.layers.length).toBeLessThanOrEqual(DROP_LAYERS);
      const tangent = Math.tan((look.angle * Math.PI) / 180);
      const winds = windsIn(view, violent(), frontPace(look.sweep, look.near), look.gusty);
      for (const l of look.layers) for (const { nth, part } of slantsIn(view, winds, (wind) => (Math.atan(tangent * wind) * 180) / Math.PI)) most += ((p) => p.columns * p.rows)(placesAt(nth, l.column, l.period, part));
    }
    expect(most).toBeGreaterThan(20_000);
    expect(most).toBeLessThan(700_000);
  });

  it('lays nothing over the view between the drops while the wind is steady or falls nowhere in sheets', () => {
    expect(airShows(STEADY, 1, 1, 1)).toBe(false);
    expect(airShows(violent(), 0, 1, 1)).toBe(false);
    expect(airShows(violent(), 1, 1, 0)).toBe(true);
    expect(airCells({ x: 0, y: 0, w: 2560, h: 1310 })).toEqual([80, 41]);
  });
});
