// The even beat (docs/FRAME_RATE_PLAN.md phase 1): the screen's rate from the browser's frames, and the limits that divide it.
import { describe, expect, it } from 'vitest';
import { nextBeat, rateOf } from '../src/lib/frameClock.ts';
import { evenLimits, readSettings } from '../src/lib/settings.ts';

/** `n` gaps of a screen of `hz`, each a little early or late, some frames missed. */
function gapsOf(hz: number, n = 120, missedEvery = 0): number[] {
  return Array.from({ length: n }, (_, i) => (1000 / hz) * (missedEvery && i % missedEvery === 0 ? 2 : 1) + ((i * 7) % 5) * 0.05 - 0.1);
}

describe('the screen\'s rate', () => {
  it('is the usual rate the frames show, a missed frame left out', () => {
    expect(rateOf(gapsOf(144))).toBe(144);
    expect(rateOf(gapsOf(60, 120, 7))).toBe(60);
    expect(rateOf(gapsOf(165))).toBe(165);
    expect(rateOf(gapsOf(119.88))).toBe(120);
  });
  it('is unknown with too few frames', () => {
    expect(rateOf(gapsOf(144, 10))).toBeNull();
  });
});

describe('the limits that divide it', () => {
  it('are the screen\'s rate and its whole fractions, from 30 up', () => {
    expect(evenLimits(144)).toEqual([144, 72, 48, 36]);
    expect(evenLimits(60)).toEqual([60, 30]);
    expect(evenLimits(165)).toEqual([165, 55, 33]);
    expect(evenLimits(null)).toEqual([]);
  });
  it('give beats all the same number of the screen\'s frames apart (60 on 144 Hz doesn\'t)', () => {
    const apart = (fps: number, hz: number) => {
      const frames: number[] = [];
      let last = -Infinity;
      let lastFrame = 0;
      for (let i = 0; i < hz * 2; i++) {
        const beat = nextBeat(last, (i * 1000) / hz, 1000 / fps);
        if (beat === null) continue;
        if (last > -Infinity) frames.push(i - lastFrame);
        last = beat;
        lastFrame = i;
      }
      return new Set(frames);
    };
    for (const fps of evenLimits(144)) expect(apart(fps, 144).size).toBe(1);
    expect(apart(60, 144)).toEqual(new Set([2, 3]));
  });
  it("are kept as the player's limit", () => {
    const store = (fps: string) => ({ getItem: (k: string) => (k === 'fpsLimit' ? fps : null), setItem: () => {} });
    expect(readSettings(store('72'), 1200).fpsLimit).toBe(72);
    expect(readSettings(store('none'), 1200).fpsLimit).toBeNull();
    expect(readSettings(store('7'), 1200).fpsLimit).toBe(60);
    expect(readSettings(store('72.5'), 1200).fpsLimit).toBe(60);
  });
});
