import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { FLICKER_MAX, FLICKER_MIN, GLOW_PEAK, GlowMeter, currentFlash, discAverage, lightColor, publishFlash, publishGlow, subscribeGlow } from '../src/lib/horizonGlow.ts';

/** A square image of a disc of one premultiplied colour, transparent outside. */
function disc(size: number, rgb: [number, number, number]): Uint8Array {
  const px = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const dx = (x + 0.5) / size - 0.5;
      const dy = (y + 0.5) / size - 0.5;
      if (dx * dx + dy * dy > 0.25) continue;
      px.set([...rgb, 255], (y * size + x) * 4);
    }
  return px;
}

describe('the event horizon light (lib/horizonGlow.ts)', () => {
  it("averages the surface's colour over the disc only", () => {
    const avg = discAverage(disc(96, [51, 102, 204]), 96);
    expect(avg[0]).toBeCloseTo(0.2, 2);
    expect(avg[1]).toBeCloseTo(0.4, 2);
    expect(avg[2]).toBeCloseTo(0.8, 2);
  });

  it("gives the light the surface's hue, at a set strength", () => {
    expect(lightColor([0.1, 0.2, 0.4])).toEqual([GLOW_PEAK / 4, GLOW_PEAK / 2, GLOW_PEAK]);
    expect(lightColor([0.05, 0.1, 0.2])).toEqual(lightColor([0.1, 0.2, 0.4]));
  });

  it('flickers as the surface brightens and dims around its mean, within bounds, and settles when it is steady', () => {
    const meter = new GlowMeter();
    const base: [number, number, number] = [0.15, 0.25, 0.5];
    expect(meter.add(base, 0).level).toBe(1);
    for (let i = 0; i < 300; i++) meter.add(base, 1 / 60);
    expect(meter.add(base, 1 / 60).level).toBeCloseTo(1, 5);
    const up = meter.add([0.155, 0.258, 0.515], 1 / 60).level;
    expect(up).toBeGreaterThan(1.1);
    expect(up).toBeLessThanOrEqual(FLICKER_MAX);
    const down = meter.add([0.14, 0.235, 0.47], 1 / 60).level;
    expect(down).toBeLessThan(0.9);
    expect(down).toBeGreaterThanOrEqual(FLICKER_MIN);
    expect(meter.add([1, 1, 1], 1 / 60).level).toBe(FLICKER_MAX);
    expect(meter.add([0, 0, 0], 1 / 60).level).toBe(FLICKER_MIN);
    // Its colour follows the slow mean: still the surface's blue after a flash.
    const c = meter.glow().color;
    expect(c[2]).toBe(GLOW_PEAK);
    expect(c[0]).toBeLessThan(c[2]);
  });

  it('passes the light from the gate to whoever listens, and says when it is gone', () => {
    const seen: (number | null)[] = [];
    const stop = subscribeGlow((g) => seen.push(g ? g.level : null));
    publishGlow({ color: [0.4, 0.6, 1.1], level: 0.8 });
    publishGlow(null);
    stop();
    publishGlow({ color: [0.4, 0.6, 1.1], level: 1 });
    expect(seen).toEqual([null, 0.8, null]);
    publishGlow(null);
  });
});

describe('the lightning flash the event horizon catches', () => {
  it('holds the last flash until the next', () => {
    publishFlash({ brightness: 0.8, side: -0.5 });
    expect(currentFlash()).toEqual({ brightness: 0.8, side: -0.5 });
    publishFlash({ brightness: 0, side: 0 });
    expect(currentFlash().brightness).toBe(0);
  });
});

describe('one voice for the gate’s light', () => {
  const read = (f: string) => readFileSync(new URL(`../src/${f}`, import.meta.url), 'utf8');

  it('is the real horizon’s: one drawn only to warm up never speaks, nor clears it, so a gate found open at the end of a trip lights the land', () => {
    const world = read('tuner/camera/gateWorld.ts');
    expect(world).toMatch(/this\.warm = HorizonRenderer\.create\([^;]*, true\);/);
    const warmUp = world.slice(world.indexOf('private warmUp('), world.indexOf('this.warm = null;', world.indexOf('private warmUp(')));
    expect(warmUp).toContain('this.warm!.draw(');
    expect(warmUp).not.toContain('publishGlow');
  });

  it('goes through the renderer’s own check, everywhere it is told', () => {
    const renderer = read('lib/glHorizon.ts');
    expect(renderer.match(/publishGlow\(/g)).toHaveLength(1);
    expect(renderer).toContain('if (!this.quiet) publishGlow(glow);');
  });
});
