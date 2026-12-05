import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { COLOR_EVERY, MAX_FPS, atRate, colorsDue, farthest, paced } from '../src/lib/pace.ts';

const stepsOf = (timing: string) => Number(timing.match(/^steps\((\d+), end\)$/)![1]);

describe('paced (how often a steady animation steps)', () => {
  it('steps each time it has moved half a pixel, never more than 60 times a second', () => {
    // A cloud crossing 2320 px in 300 s (7.7 px a second): 15.5 steps a second, not 60.
    expect(stepsOf(paced(300, 2320)) / 300).toBeCloseTo(15.47, 1);
    // Rain falling 360 px in 0.55 s: as many as allowed.
    expect(stepsOf(paced(0.55, 360))).toBe(Math.round(0.55 * MAX_FPS));
    expect(atRate(2)).toBe('steps(120, end)');
    // The player's frame rate limit: never more often than it; with none, as often as it moves (up to 240).
    expect(atRate(2, 30)).toBe('steps(60, end)');
    expect(atRate(1, null)).toBe('steps(240, end)');
    expect(stepsOf(paced(300, 2320, 0.5, 144))).toBe(4640);
    // The stars by a quarter of a pixel: a 1500 px radius turning once an hour.
    expect(stepsOf(paced(3600, 1500 * 2 * Math.PI, 0.25)) / 3600).toBeCloseTo(10.47, 1);
    // Something that does not move steps once.
    expect(stepsOf(paced(10, 0))).toBe(1);
    // Each step is never more than half a pixel, and never more than 60 a second.
    for (const [s, px] of [[160, 2320], [720, 2320], [0.42, 640], [6, 240], [140, 1600], [16, 260]] as const) {
      const steps = stepsOf(paced(s, px));
      expect(steps / s).toBeLessThanOrEqual(MAX_FPS + 1e-9);
      if (steps / s < MAX_FPS - 0.5) expect(px / steps).toBeLessThanOrEqual(0.5 + 1e-6);
    }
  });

  it('finds the screen corner farthest from a point (how far the outermost stars travel)', () => {
    expect(farthest({ x: 0, y: 0 }, 300, 400)).toBe(500);
    expect(farthest({ x: 150, y: 600 }, 300, 400)).toBeCloseTo(Math.hypot(150, 600), 9);
  });
});

describe('the eased animations of app.css (twinkle, pulse, shimmer)', () => {
  const css = readFileSync(new URL('../src/app.css', import.meta.url), 'utf8');
  /** cubic-bezier(0.42, 0, 0.58, 1): CSS's ease-in-out. */
  const easeInOut = (x: number) => {
    const at = (s: number, a: number, b: number) => 3 * (1 - s) ** 2 * s * a + 3 * (1 - s) * s * s * b + s ** 3;
    let lo = 0;
    let hi = 1;
    for (let i = 0; i < 50; i++) {
      const mid = (lo + hi) / 2;
      if (at(mid, 0.42, 0.58) < x) lo = mid;
      else hi = mid;
    }
    return at((lo + hi) / 2, 0, 1);
  };
  const frames = (name: string) => {
    const block = css.match(new RegExp(`@keyframes ${name} \\{([\\s\\S]*?)\\n\\}`))![1]!;
    return [...block.matchAll(/(\d+)% \{([^}]*)\}/g)].map(([, at, body]) => ({
      at: Number(at) / 100,
      opacity: Number(body!.match(/opacity: ([\d.]+)/)![1]),
      steps: Number(body!.match(/steps\((\d+)\)/)?.[1] ?? 0),
    }));
  };
  const seconds = (name: string) => Number(css.match(new RegExp(`animation: ${name} ([\\d.]+)s linear infinite alternate`))![1]);

  for (const [name, from, to] of [['scene-twinkle', 1, 0.55], ['scene-pulse', 1, 0.55], ['scene-shimmer', 0.35, 0.8]] as const) {
    it(`${name}: eased as before (within 1 % of its swing), in steps of a 30th of the swing at most, never 60 a second`, () => {
      const f = frames(name);
      expect(f[0]!.at).toBe(0);
      expect(f.at(-1)!.at).toBe(1);
      expect(f[0]!.opacity).toBe(from);
      expect(f.at(-1)!.opacity).toBe(to);
      for (const k of f) expect(Math.abs((k.opacity - from) / (to - from) - easeInOut(k.at))).toBeLessThan(0.01);
      let steps = 0;
      for (let i = 0; i + 1 < f.length; i++) {
        const k = f[i]!;
        expect(k.steps).toBeGreaterThan(0);
        expect(Math.abs(f[i + 1]!.opacity - k.opacity) / Math.abs(to - from) / k.steps).toBeLessThanOrEqual(1 / 30);
        // No stretch steps faster than 60 a second.
        expect(k.steps / ((f[i + 1]!.at - k.at) * seconds(name))).toBeLessThanOrEqual(MAX_FPS);
        steps += k.steps;
      }
      // A few steps a second on average: what spares the graphics card.
      expect(steps / seconds(name)).toBeLessThan(15);
    });
  }
});

describe('colorsDue (how often the land follows the light)', () => {
  const at = (r: number, night = 0.2) => ({ '--r0ga': `rgb(${r}, 100, 80)`, '--night': night.toFixed(3) });
  it('gives the first colours at once, then waits a quarter of a second for small changes', () => {
    expect(colorsDue(null, at(120), 0)).toBe(true);
    expect(colorsDue(at(120), at(122), 50)).toBe(false);
    expect(colorsDue(at(120), at(122), COLOR_EVERY)).toBe(true);
  });

  it("follows at once when a colour jumps, the night's level too", () => {
    expect(colorsDue(at(120), at(140), 10)).toBe(true);
    expect(colorsDue(at(120, 0.2), at(120, 0.3), 10)).toBe(true);
    expect(colorsDue(at(120, 0.2), at(120, 0.201), 10)).toBe(false);
    expect(colorsDue(at(120), { ...at(120), '--sky': 'rgb(1, 2, 3)' }, 10)).toBe(true);
  });
});
