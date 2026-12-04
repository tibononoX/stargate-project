import { describe, expect, it } from 'vitest';
import { FrameCounter, fpsColor } from '../src/lib/fps.ts';

/** The rates a counter reports for frames every `gap` ms over `ms`. */
function run(counter: FrameCounter, from: number, gap: number, ms: number): number[] {
  const out: number[] = [];
  for (let i = 0; i <= Math.round(ms / gap) + 1; i++) {
    const rate = counter.tick(from + i * gap);
    if (rate !== null) out.push(rate);
  }
  return out;
}

describe('FrameCounter (the scene\'s fps counter)', () => {
  it('reports the frames of each second, once a second', () => {
    const c = new FrameCounter();
    expect(run(c, 0, 1000 / 60, 3000)).toEqual([60, 60, 60]);
    expect(run(new FrameCounter(), 0, 1000 / 144, 2000)).toEqual([144, 144]);
    expect(run(new FrameCounter(), 0, 50, 1000)).toEqual([20]);
  });

  it('does not count a pause (a hidden tab) as a slow second: starts again after it', () => {
    const c = new FrameCounter();
    run(c, 0, 1000 / 60, 500);
    // Hidden for ten seconds, then 60 a second again.
    expect(run(c, 10_500, 1000 / 60, 1100)).toEqual([60]);
  });
});

describe("fpsColor (the counter's colour)", () => {
  it('is red at 10 fps or less, orange, then yellow, white at 60 or more, blended between', () => {
    expect(fpsColor(3)).toBe('rgb(255, 59, 48)');
    expect(fpsColor(10)).toBe('rgb(255, 59, 48)');
    expect(fpsColor(26.7)).toBe('rgb(255, 149, 0)');
    expect(fpsColor(43.3)).toBe('rgb(255, 214, 10)');
    expect(fpsColor(60)).toBe('rgb(255, 255, 255)');
    expect(fpsColor(144)).toBe('rgb(255, 255, 255)');
    // Between orange and yellow: green rises, blue stays low.
    const [, g, b] = fpsColor(35).match(/\d+/g)!.map(Number) as [number, number, number];
    expect(g).toBeGreaterThan(149);
    expect(g).toBeLessThan(214);
    expect(b).toBeLessThan(10);
  });
});
