import { describe, expect, it } from 'vitest';
import { FADE_IN_MS, FADE_OUT_MS, FRAGMENT_SHADER, HORIZON, VERTEX_SHADER, horizonAlpha } from '../src/lib/eventHorizon.ts';

describe('event horizon', () => {
  it('fades in when the gate opens and stays while it is open', () => {
    expect(horizonAlpha(0, null)).toBe(0);
    expect(horizonAlpha(FADE_IN_MS / 2, null)).toBeCloseTo(0.5);
    expect(horizonAlpha(FADE_IN_MS, null)).toBe(1);
    expect(horizonAlpha(60_000, null)).toBe(1);
  });

  it('fades out over the last moment of closing, and is gone when the gate goes dark', () => {
    expect(horizonAlpha(60_000, 2000)).toBe(1);
    expect(horizonAlpha(60_000, FADE_OUT_MS)).toBe(1);
    expect(horizonAlpha(60_000, FADE_OUT_MS / 2)).toBeCloseTo(0.5);
    expect(horizonAlpha(60_000, 0)).toBe(0);
    expect(horizonAlpha(60_000, -100)).toBe(0);
  });

  it('eases: never above 1, rising steadily', () => {
    let last = -1;
    for (let ms = 0; ms <= FADE_IN_MS; ms += 20) {
      const a = horizonAlpha(ms, null);
      expect(a).toBeGreaterThanOrEqual(last);
      expect(a).toBeLessThanOrEqual(1);
      last = a;
    }
  });

  it('sits on the art wormhole disc', () => {
    // The art's path: M693.427 398.305a293.427 293.427 0 11-586.854 0 ...
    expect(HORIZON.cx + HORIZON.r).toBeCloseTo(693.427);
    expect(HORIZON.cx - HORIZON.r).toBeCloseTo(106.573);
  });

  it('declares what the component feeds it', () => {
    expect(VERTEX_SHADER).toContain('attribute vec2 a_pos');
    for (const u of ['u_time', 'u_alpha', 'u_px']) expect(FRAGMENT_SHADER).toContain(`uniform float ${u};`);
  });
});
