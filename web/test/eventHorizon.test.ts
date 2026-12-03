import { describe, expect, it } from 'vitest';
import { FADE_IN_MS, FADE_OUT_MS, FRAGMENT_SHADER, HORIZON, HORIZON_COLORS, HORIZON_DEFAULTS, HORIZON_SLIDERS, HORIZON_UNIFORMS, MAX_WAVES, VERTEX_SHADER, WAVE_SECONDS, horizonAlpha, waveUniforms } from '../src/lib/eventHorizon.ts';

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

  it('declares what the component feeds it, one uniform per setting', () => {
    expect(VERTEX_SHADER).toContain('attribute vec2 a_pos');
    for (const u of ['u_time', 'u_alpha', 'u_px']) expect(FRAGMENT_SHADER).toContain(`uniform float ${u};`);
    for (const { key } of HORIZON_COLORS) expect(FRAGMENT_SHADER).toContain(`uniform vec3 u_${key};`);
    for (const key of HORIZON_UNIFORMS.filter((k) => !HORIZON_COLORS.some((c) => c.key === k))) expect(FRAGMENT_SHADER).toContain(`uniform float u_${key};`);
    expect(HORIZON_UNIFORMS).not.toContain('speed');
  });

  it('has a slider or a colour for every setting, the defaults inside their ranges', () => {
    const tuned = [...HORIZON_COLORS.map((c) => c.key), ...HORIZON_SLIDERS.map((s) => s.key)].sort();
    expect(tuned).toEqual(Object.keys(HORIZON_DEFAULTS).sort());
    for (const { key, min, max } of HORIZON_SLIDERS) {
      expect(HORIZON_DEFAULTS[key], key).toBeGreaterThanOrEqual(min);
      expect(HORIZON_DEFAULTS[key], key).toBeLessThanOrEqual(max);
    }
    for (const { key } of HORIZON_COLORS) for (const v of HORIZON_DEFAULTS[key]) expect(v).toBeGreaterThanOrEqual(0), expect(v).toBeLessThanOrEqual(1);
  });

  it('passes the click ripples alive to the shader: where, how old, at most a few, gone once spent', () => {
    const at = 10_000;
    const u = waveUniforms([{ x: 0.2, y: -0.4, at }], at + 500);
    expect(Array.from(u.slice(0, 4))).toEqual([expect.closeTo(0.2), expect.closeTo(-0.4), expect.closeTo(0.5), 1]);
    expect(Array.from(u.slice(4))).toEqual(new Array((MAX_WAVES - 1) * 4).fill(0));
    expect(waveUniforms([{ x: 0, y: 0, at }], at + WAVE_SECONDS * 1000).every((v) => v === 0)).toBe(true);
    const many = Array.from({ length: MAX_WAVES + 2 }, (_, i) => ({ x: i / 10, y: 0, at: at + i }));
    const kept = waveUniforms(many, at + 100);
    expect(kept[0]).toBeCloseTo(0.2); // the two oldest gave way
    expect(FRAGMENT_SHADER).toContain(`uniform vec4 u_waves[${MAX_WAVES}];`);
  });
});
