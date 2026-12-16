// The scene's colours dithered before the screen's 256 steps (globeGlsl.ts DITHER_GLSL; the owner's video, 2026-12-16: "Lot of color banding on the atmosphere"): its grain
// even, half a step at most, and its sky, its land, its trees and its ship written through it, after the eye's curve.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DITHER_GLSL } from '../src/tuner/camera/globeGlsl.ts';
import { WORLD_FS } from '../src/tuner/ships/glShip.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const fract = (v: number) => v - Math.floor(v);

describe('the dither', () => {
  const weights = [...DITHER_GLSL.matchAll(/gl_FragCoord\.([xy]) \* vec3\(([^)]*)\)/g)].map((m) => m[2]!.split(',').map(Number));
  const grain = (x: number, y: number, c: number) => fract(52.9829189 * fract((x + 0.5) * weights[0]![c]! + (y + 0.5) * weights[1]![c]!));
  it('keeps every shade between two steps as many pixels of one as of the other, in patches of a few pixels', () => {
    expect(weights.length).toBe(2);
    for (const c of [0, 1, 2])
      for (const shade of [12.1, 12.35, 12.5, 12.9])
        for (const [x0, y0] of [[0, 0], [640, 300], [2000, 1400]] as const) {
          let sum = 0;
          for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) sum += Math.round(shade + grain(x0 + x, y0 + y, c) - 0.5) / 256;
          expect(Math.abs(sum - shade), `${c} ${shade}`).toBeLessThan(0.06);
        }
  });
  it('leaves black black and is no more than half a step', () => {
    for (let k = 0; k < 500; k++) {
      const n = grain(k * 7, k * 13, k % 3);
      expect(n).toBeGreaterThanOrEqual(0);
      expect(n).toBeLessThan(1);
    }
    expect(DITHER_GLSL).toContain('(n - 0.5) / 255.0');
  });
  it('is what the sky, the land and what stands on it, the trees and the jumper are written through', () => {
    expect(source('glSky360.ts')).toContain('o = vec4(dithered(c), 1.0);');
    expect(source('glTrial.ts')).toContain('o = vec4(dithered(c), ');
    expect(source('forest.ts').split('dithered(').length - 1).toBe(3);
    expect(WORLD_FS).toContain('return dithered(asSeen(');
  });
});
