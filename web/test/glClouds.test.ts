// The clouds as the graphics card draws them (lib/glClouds.ts): where they drift, their shade, their atlas.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Cloud } from '../src/lib/clouds.ts';
import { cloudPad, cloudX, shadeAlpha, shelfPack } from '../src/lib/glClouds.ts';

const cloud: Cloud = { kind: 'cumulus', body: '', shade: '', light: '', width: 300, height: 100, y: 120, x: 0.4, duration: 100, delay: -25, opacity: 1, rank: 0, blur: 2 };

describe('the clouds', () => {
  it('drift as app.css scene-drift moves them: from just off the left to the right edge, linearly, again and again', () => {
    // 25 s into 100 s (its delay): a quarter of the way from -300 to 1920.
    expect(cloudX(cloud, 0, 1920, false)).toBeCloseTo(-300 + 2220 * 0.25);
    expect(cloudX(cloud, 75, 1920, false)).toBeCloseTo(-300);
    // Before a positive delay, no keyframes yet: where it stands (left 0).
    expect(cloudX({ ...cloud, delay: 5 }, 1, 1920, false)).toBe(0);
    // Less motion asked for: no transform, at left 0.
    expect(cloudX(cloud, 10, 1920, true)).toBe(0);
    // A still sheet: centred when wider than the screen, else at its place across it.
    expect(cloudX({ ...cloud, duration: 0, width: 2400 }, 10, 1920, false)).toBe(-240);
    expect(cloudX({ ...cloud, duration: 0 }, 10, 1920, false)).toBeCloseTo(0.4 * 1620);
  });

  it('shade from nothing at the top of their shade to whole at its bottom (0.85 at 55 %)', () => {
    expect(shadeAlpha(0)).toBe(0);
    expect(shadeAlpha(0.55)).toBeCloseTo(0.85);
    expect(shadeAlpha(1)).toBe(1);
    expect(shadeAlpha(2)).toBe(1);
  });

  it('get room for their blur, and share an atlas without overlapping', () => {
    expect(cloudPad(cloud, 1)).toBe(8);
    expect(cloudPad({ ...cloud, blur: 0 }, 1)).toBe(2);
    const sizes: [number, number][] = [[1000, 200], [900, 300], [500, 100], [1500, 150]];
    const { places, height } = shelfPack(sizes, 2048);
    const boxes = places.map(([x, y], i) => [x, y, x + sizes[i]![0], y + sizes[i]![1]] as const);
    for (const [x0, y0, x1, y1] of boxes) {
      expect(x1).toBeLessThanOrEqual(2048);
      expect(y1).toBeLessThanOrEqual(height);
      expect(x0).toBeGreaterThanOrEqual(0);
      expect(y0).toBeGreaterThanOrEqual(0);
    }
    for (let a = 0; a < boxes.length; a++)
      for (let b = a + 1; b < boxes.length; b++) {
        const [ax0, ay0, ax1, ay1] = boxes[a]!;
        const [bx0, by0, bx1, by1] = boxes[b]!;
        expect(ax1 <= bx0 || bx1 <= ax0 || ay1 <= by0 || by1 <= ay0).toBe(true);
      }
  });

  it("are rebuilt without the frame's blending: no cloud laid over the last one's leftovers (boxed clouds, 2026-12-05)", () => {
    // WebGL doesn't run here: the order is checked in the source. setClouds turns blending off before its passes and
    // empties the scratch textures for each cloud; draw turns it back on for the frame.
    const source = readFileSync(new URL('../src/lib/glClouds.ts', import.meta.url), 'utf8');
    const build = source.slice(source.indexOf('setClouds('), source.indexOf('  draw('));
    expect(build.indexOf('gl.disable(gl.BLEND)')).toBeGreaterThan(-1);
    expect(build.indexOf('gl.disable(gl.BLEND)')).toBeLessThan(build.indexOf('clouds.forEach('));
    expect(build.slice(build.indexOf('clouds.forEach(')).indexOf('for (const t of [a, b])')).toBeLessThan(build.slice(build.indexOf('clouds.forEach(')).indexOf('gl.bindFramebuffer(gl.FRAMEBUFFER, ms)'));
  });
});
