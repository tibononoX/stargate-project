// The volume sliders' audio taper (lib/volume.ts): equal moves of a slider, equal changes of loudness; what is kept
// and played stays the gain, as the live app kept it.
import { describe, expect, it } from 'vitest';
import { FADE, TAPER_DB, VOLUME_STEP, gainOf, positionOf, sliderPosition, volumeShown } from '../src/lib/volume.ts';

const db = (gain: number) => 20 * Math.log10(gain);

describe('the volume sliders', () => {
  it('give full at the top, silence at the bottom, a tenth halfway (-20 dB, an audio-taper knob)', () => {
    expect(gainOf(1)).toBe(1);
    expect(gainOf(0)).toBe(0);
    expect(gainOf(0.5)).toBeCloseTo(0.1, 6);
    expect(db(gainOf(FADE))).toBeCloseTo(-TAPER_DB * (1 - FADE), 6);
  });

  it('change the loudness by equal steps for equal moves, above their fade', () => {
    const step = (p: number) => db(gainOf(p + 0.1)) - db(gainOf(p));
    for (const p of [0.1, 0.3, 0.5, 0.8]) expect(step(p)).toBeCloseTo(TAPER_DB / 10, 6);
  });

  it('only rise, and fade on to silence with no jump', () => {
    let last = -1;
    for (let p = 0; p <= 1.0001; p += 0.005) {
      const g = gainOf(p);
      expect(g).toBeGreaterThanOrEqual(last);
      last = g;
    }
    expect(Math.abs(gainOf(FADE - 1e-9) - gainOf(FADE))).toBeLessThan(1e-6);
    expect(gainOf(0.01)).toBeLessThan(gainOf(FADE) / 5);
  });

  it('stand where a kept gain puts them, and give it back', () => {
    for (const g of [0, 0.002, 0.01, 0.05, 0.1, 0.5, 0.7, 0.8, 1]) expect(gainOf(positionOf(g))).toBeCloseTo(g, 6);
    for (const p of [0, 0.03, 0.1, 0.42, 0.86, 1]) expect(positionOf(gainOf(p))).toBeCloseTo(p, 6);
    // A player's kept volume from the live app (a gain): the same loudness, the slider at its place on the taper.
    expect(positionOf(0.5)).toBeCloseTo(0.8495, 3);
    expect(volumeShown(1)).toBe('100');
    expect(volumeShown(0)).toBe('0');
    // Out of range: held to it.
    expect(gainOf(2)).toBe(1);
    expect(positionOf(-1)).toBe(0);
  });

  it('show their number where their thumb stands: on their steps, as the browser puts it', () => {
    // A kept gain between two steps: the thumb at the nearer one (0.8495 -> 0.84), its number and fill with it.
    expect(sliderPosition(0.5)).toBe(0.84);
    expect(volumeShown(0.5)).toBe('84');
    for (const g of [0, 0.003, 0.05, 0.1, 0.37, 0.5, 0.7, 0.8, 1]) {
      const p = sliderPosition(g);
      expect(Math.abs(p / VOLUME_STEP - Math.round(p / VOLUME_STEP))).toBeLessThan(1e-9);
      expect(Math.abs(p - positionOf(g))).toBeLessThanOrEqual(VOLUME_STEP / 2 + 1e-9);
      expect(volumeShown(g)).toBe(`${Math.round(p * 100)}`);
    }
    // A step the slider gave: its own place back, exactly.
    for (let i = 0; i <= 50; i++) expect(sliderPosition(gainOf(i * VOLUME_STEP))).toBe(Math.round(i * VOLUME_STEP * 50) / 50);
    expect(volumeShown(1)).toBe('100');
    expect(volumeShown(0)).toBe('0');
  });
});
