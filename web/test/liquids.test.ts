// Water, bubble by bubble (lib/ambience/liquids.ts): the textures' loops, and the events made one by one.
import { seededRandom } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { geyserStrike, textureOf, waveStrike } from '../src/lib/ambience/ground.ts';
import { TEXTURE_RATE, renderTexture } from '../src/lib/ambience/groundTextures.ts';
import { LIQUID_SECONDS, WAVE_BREAKS, geyserCourse, waterEvent, waterSeconds, type LiquidId, type WaterEvent } from '../src/lib/ambience/liquids.ts';
import { runJob } from '../src/lib/ambience/render.ts';

const RATE = TEXTURE_RATE;
/** The loudness (dB) of each piece of `s` seconds. */
function pieces(x: Float32Array, s: number): number[] {
  const n = Math.round(s * RATE);
  return Array.from({ length: Math.floor(x.length / n) }, (_, k) => {
    let e = 0;
    for (let i = k * n; i < (k + 1) * n; i++) e += x[i]! ** 2;
    return 10 * Math.log10(e / n + 1e-12);
  });
}
/** How much of it is above `f` Hz (dB against all of it): what a one-pole highpass leaves. */
function above(x: Float32Array, f: number): number {
  const k = 1 - Math.exp((-2 * Math.PI * f) / RATE);
  let low = 0, high = 0, all = 0;
  for (const v of x) {
    low += k * (v - low);
    high += (v - low) ** 2;
    all += v * v;
  }
  return 10 * Math.log10(high / all);
}
const sorted = (values: number[]) => [...values].sort((a, b) => a - b);

describe('the waters', () => {
  const loop = (id: LiquidId, seed = 5) => renderTexture(textureOf(id, seed), RATE, LIQUID_SECONDS[id], 0)[0];

  it('each has its own from its seed, every sample sound', () => {
    for (const id of Object.keys(LIQUID_SECONDS) as LiquidId[]) {
      const x = loop(id);
      expect(x.every(Number.isFinite), id).toBe(true);
      expect(loop(id), id).toEqual(x);
      expect(loop(id, 6), id).not.toEqual(x);
    }
  }, 30_000);

  it('come as they do: springs and meltwater without a pause, drips, marsh gas and small waves with silence between', () => {
    const spread = (id: LiquidId) => {
      const s = sorted(pieces(loop(id), 0.1));
      return s[Math.floor(0.95 * s.length)]! - s[Math.floor(0.3 * s.length)]!;
    };
    for (const id of ['springs', 'trickle'] as const) expect(spread(id), id).toBeLessThan(14);
    for (const id of ['drips', 'bubbles', 'lapping'] as const) expect(spread(id), id).toBeGreaterThan(20);
  });

  it("drip short and dry in a cave: the ringing is the cave's", () => {
    // From a drop's loudest 5 ms, 20 dB gone within 40 (the old one rang on for a tenth of a second and more).
    const x = loop('drips', 77);
    const fine = pieces(x, 0.005);
    const top = fine.indexOf(Math.max(...fine));
    expect(Math.max(...fine.slice(top + 8, top + 12))).toBeLessThan(fine[top]! - 20);
  });
});

describe('a wave', () => {
  const event = (cliffs: boolean, seed = 3) => ({ of: 'wave', size: 0.7, cliffs, seed }) as const;

  it('heaves up, breaks, hisses up the sand for seconds, and drains away', () => {
    const [l] = waterEvent(event(false), RATE);
    const half = pieces(l, 0.5);
    const crash = half.indexOf(Math.max(...half)) / 2;
    expect(crash).toBeGreaterThanOrEqual(WAVE_BREAKS - 0.5);
    expect(crash).toBeLessThan(WAVE_BREAKS + 2);
    const top = Math.max(...half);
    expect(half[1]!).toBeLessThan(top - 12);
    // Three seconds after it breaks, still there; at the end, gone.
    expect(half[9]!).toBeGreaterThan(top - 20);
    expect(half.at(-1)!).toBeLessThan(top - 35);
    // Its crash low and full, its foam bright.
    const at = (from: number, to: number) => l.subarray(from * RATE, to * RATE);
    expect(above(at(4, 6), 2000)).toBeGreaterThan(above(at(1.3, 2), 2000) + 2);
  });

  it('booms against cliffs, deeper, its spray raining back', () => {
    const [cliff] = waterEvent(event(true), RATE);
    const [beach] = waterEvent(event(false), RATE);
    const crash = (x: Float32Array) => above(x.subarray(1.3 * RATE, 2 * RATE), 200);
    expect(crash(cliff)).toBeLessThan(crash(beach) - 2);
  });

  it('is one of a few, each time at another pace, the same for everyone', () => {
    const waves = Array.from({ length: 60 }, (_, i) => waveStrike(0.7, false, seededRandom(i, 1)));
    expect(new Set(waves.map((w) => JSON.stringify(w.made))).size).toBe(5);
    expect(new Set(waves.map((w) => w.pace)).size).toBe(60);
    for (const w of waves) expect(w.length).toBeCloseTo(waterSeconds(w.made as WaterEvent) / w.pace! + 0.3, 6);
    expect(waveStrike(0.7, false, seededRandom(1, 1))).toEqual(waves[1]);
  });
});

describe('the other events', () => {
  it('a geyser heaves and slops, then its jet holds, then it falls quiet', () => {
    const strike = geyserStrike(seededRandom(4, 1));
    const event = strike.made as WaterEvent;
    const { lead, hold, length } = geyserCourse(event.seed);
    expect(strike.length).toBeCloseTo(length + 0.3, 6);
    const second = pieces(waterEvent(event, RATE)[0], 1);
    const mean = (from: number, to: number) => second.slice(Math.round(from), Math.round(to)).reduce((a, b) => a + b, 0) / (Math.round(to) - Math.round(from));
    expect(mean(lead + 2, lead + hold - 4)).toBeGreaterThan(mean(0, lead - 1) + 6);
    expect(second.at(-1)!).toBeLessThan(mean(lead + 2, lead + hold - 4) - 20);
  });

  it("the gate's air under the sea comes up in a rush, the big bubbles first", () => {
    const [l] = waterEvent({ of: 'rush', seed: 1 }, RATE);
    expect(above(l.subarray(1.5 * RATE, 3 * RATE), 1500)).toBeGreaterThan(above(l.subarray(0, 0.5 * RATE), 1500) + 1);
    expect(pieces(l, 0.5).at(-1)!).toBeLessThan(pieces(l, 0.5)[0]! - 25);
  });

  it('each is as loud as every strike, its peaks held, made by the worker', () => {
    for (const event of [{ of: 'wave', size: 1, cliffs: true, seed: 2 }, { of: 'rush', seed: 2 }] as const) {
      const { channels, rate } = runJob({ kind: 'event', event, rate: RATE });
      expect(rate).toBe(RATE);
      const [l, r] = channels as [Float32Array, Float32Array];
      let loudest = 0;
      for (let from = 0; from + RATE <= l.length; from += RATE / 4) {
        let e = 0;
        for (let i = from; i < from + RATE; i++) e += l[i]! ** 2 + r[i]! ** 2;
        loudest = Math.max(loudest, e / (2 * RATE));
      }
      // -16 dB, a little less where its peaks are rounded off.
      expect(10 * Math.log10(loudest)).toBeGreaterThan(-18.5);
      expect(10 * Math.log10(loudest)).toBeLessThan(-15.9);
      expect(l.reduce((a, v) => Math.max(a, Math.abs(v)), 0)).toBeLessThan(2);
    }
    for (const name of ['torrent', 'surf'] as const) expect(runJob({ kind: 'shared', name, rate: 48000 }).channels.length).toBe(2);
  });
});
