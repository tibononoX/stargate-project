// Made sounds (src/lib/ambience/madeSound.ts): tones and noise given finely, made sample by sample (the owner, 2026-12-14: "Rework the sounds to match
// Carter Addon Pack much more").
import { describe, expect, it } from 'vitest';
import { MADE_BANDS, charOf, levelOf, synthMade, type Made } from '../src/lib/ambience/madeSound.ts';
import { runJob } from '../src/lib/ambience/render.ts';

const RATE = 48000;
const flat = (frames: number, bands: (k: number) => string): Made => ({ length: frames * 0.025, step: 0.025, top: 1, noise: MADE_BANDS.map((_, k) => bands(k).repeat(frames)), tones: [] });
/** Power within a band of frequencies, dB, over a stretch, by a plain DFT at a few points. */
function powerNear(s: Float32Array, f: number, from = 0.2, to = 0.6) {
  const [a, b] = [Math.round(from * RATE), Math.round(to * RATE)];
  let [re, im] = [0, 0];
  for (let i = a; i < b; i++) {
    const w = 0.5 - 0.5 * Math.cos((2 * Math.PI * (i - a)) / (b - a));
    re += s[i]! * w * Math.cos((2 * Math.PI * f * i) / RATE);
    im += s[i]! * w * Math.sin((2 * Math.PI * f * i) / RATE);
  }
  return 10 * Math.log10(re * re + im * im + 1e-20);
}

describe('a made sound', () => {
  it('writes each level a character, 1.25 dB apart, under its loudest; silence its first', () => {
    expect(levelOf(charOf(1, 1), 1)).toBeCloseTo(1, 9);
    expect(20 * Math.log10(levelOf(charOf(0.1, 1), 1))).toBeCloseTo(-20, 0);
    expect(levelOf(charOf(0, 1), 1)).toBe(0);
    expect(levelOf(charOf(1e-6, 1), 1)).toBe(0);
  });

  it('makes its noise only where its bands are, however steep: 60 dB down an octave away, no filter’s skirt', () => {
    // (Noise in the bands from 400 to 800 Hz only.)
    const s = synthMade(flat(40, (k) => (MADE_BANDS[k]! >= 400 && MADE_BANDS[k]! <= 800 ? 'B' : 'A')), RATE);
    const inside = (powerNear(s, 500) + powerNear(s, 560) + powerNear(s, 630)) / 3;
    expect(inside - powerNear(s, 2500)).toBeGreaterThan(60);
    expect(inside - powerNear(s, 100)).toBeGreaterThan(50);
  });

  it('holds its tones at their pitch and level, gliding from step to step', () => {
    const made: Made = { length: 1, step: 0.025, top: 1, noise: [], tones: [{ at: 0, f: [440], a: 'B'.repeat(40) }] };
    const s = synthMade(made, RATE);
    let peak = 0;
    for (const v of s.subarray(4800, 43200)) peak = Math.max(peak, Math.abs(v));
    expect(peak).toBeCloseTo(1, 2);
    expect(powerNear(s, 440) - powerNear(s, 470)).toBeGreaterThan(30);
  });

  it('made to loop, runs round without a seam: its end into its start, the same as anywhere else', () => {
    const made = { ...flat(80, (k) => (MADE_BANDS[k]! < 3000 ? 'F' : 'A')), tones: [{ at: 0, f: [300, 303], a: 'C'.repeat(80) }], loop: 0.1 };
    const s = synthMade(made, RATE);
    expect(s.length).toBe(Math.round(2 * RATE));
    const step = (i: number) => Math.abs(s[(i + 1) % s.length]! - s[i]!);
    let usual = 0;
    for (let i = 1000; i < s.length - 1000; i++) usual = Math.max(usual, step(i));
    expect(step(s.length - 1)).toBeLessThanOrEqual(usual);
    // (As loud round its seam as in its middle.)
    const rms = (a: number, b: number) => Math.sqrt(Array.from({ length: b - a }, (_, i) => s[(a + i + s.length) % s.length]! ** 2).reduce((x, v) => x + v, 0) / (b - a));
    expect(20 * Math.log10(rms(-2400, 2400) / rms(45600, 50400))).toBeLessThan(2.5);
  });

  it('is made off the page’s thread, a job of the soundscape’s worker', () => {
    const made = flat(8, () => 'B');
    const out = runJob({ kind: 'made', made, rate: RATE, seed: 3 });
    expect(out.rate).toBe(RATE);
    expect(out.channels[0]).toEqual(synthMade(made, RATE, 3));
  });
});
