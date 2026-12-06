// Animals' voices (lib/ambience/vocal.ts): each kind's phrase as the animal makes it.
import { describe, expect, it } from 'vitest';
import { SONGS, type SongKind } from '../src/lib/ambience/life.ts';
import { runJob } from '../src/lib/ambience/render.ts';
import { TAKES, WINGS_SECONDS, phraseOf, renderSong, type SongSpec } from '../src/lib/ambience/vocal.ts';

const KINDS = Object.keys(SONGS) as SongKind[];
const middle = (kind: SongKind) => (SONGS[kind].pitch[0] + SONGS[kind].pitch[1]) / 2;
const spec = (kind: SongKind, seed = 5, rest: Partial<SongSpec> = {}): SongSpec => ({ kind, seed: seed * 104729, pitch: middle(kind), version: 0, take: 0, ...rest });
const seeds = Array.from({ length: 40 }, (_, i) => i + 1);

/** How much of a sound is round `f` (an octave), dB against all of it. */
function octave(x: Float32Array, rate: number, f: number): number {
  const w = (2 * Math.PI * f) / rate;
  const a = Math.sin(w) / (2 * Math.SQRT2);
  let [x1, x2, y1, y2, e, all] = [0, 0, 0, 0, 0, 0];
  for (const v of x) {
    const y = (a * v - a * x2 + 2 * Math.cos(w) * y1 - (1 - a) * y2) / (1 + a);
    [x2, x1, y2, y1] = [x1, v, y1, y];
    e += y * y;
    all += v * v;
  }
  return 10 * Math.log10(e / all);
}
/** The sounds in a phrase: stretches with silence between. */
function notes(x: Float32Array, rate: number): number {
  const n = Math.round(rate * 0.01);
  let count = 0;
  let sounding = false;
  for (let from = 0; from + n <= x.length; from += n) {
    let e = 0;
    for (let i = from; i < from + n; i++) e += x[i]! ** 2;
    const loud = Math.sqrt(e / n) > 0.02;
    if (loud && !sounding) count++;
    sounding = loud;
  }
  return count;
}

describe("the creatures' voices", () => {
  it('are sound: finite, as loud as each other, never too long', () => {
    for (const kind of KINDS) {
      for (const seed of seeds.slice(0, kind === 'moan' ? 1 : 6)) {
        for (const version of [0, 1]) {
          const which = spec(kind, seed, { version, take: seed % TAKES });
          const { samples, rate } = renderSong(which);
          expect(samples.every(Number.isFinite), kind).toBe(true);
          expect(samples.length / rate, kind).toBeCloseTo(phraseOf(which).length, 3);
          // (The deep's creature: undersea.test.ts.)
          expect(samples.length / rate, kind).toBeLessThan(kind === 'moan' ? 22 : 8);
          // Where it sounds, about -14 dB (a click, mostly silence, its peaks higher).
          let peak = 0;
          let e = 0;
          for (const v of samples) {
            peak = Math.max(peak, Math.abs(v));
            e += v * v;
          }
          expect(Math.sqrt(e / samples.length), kind).toBeLessThan(0.33);
          expect(peak, kind).toBeGreaterThan(0.25);
          expect(peak, kind).toBeLessThan(6);
          // No jump at either end.
          expect(Math.abs(samples[0]!), kind).toBeLessThan(0.02);
          expect(Math.abs(samples.at(-1)!), kind).toBeLessThan(0.02);
        }
      }
    }
    // (Many songs made: 1.5 s alone, far more under the whole check's load.)
  }, 30_000);

  it('sing at their pitch: a whistle nearly one note, a hoot low, a roar deep', () => {
    for (const [kind, f] of [['whistle', 2850], ['hoot', 400], ['coo', 540], ['howl', 600]] as const) {
      const { samples, rate } = renderSong(spec(kind));
      expect(octave(samples, rate, f), kind).toBeGreaterThan(-6);
      expect(octave(samples, rate, f / 4), kind).toBeLessThan(-11);
    }
    const roar = renderSong(spec('roar'));
    expect(octave(roar.samples, roar.rate, 250)).toBeGreaterThan(octave(roar.samples, roar.rate, 2500) + 10);
  });

  it('are built as song is: a trill one syllable many times, a tit its couplet over and over, caws all alike', () => {
    const counts = seeds.map((seed) => {
      const { samples, rate } = renderSong(spec('trill', seed));
      return notes(samples, rate);
    });
    // (Some trills run together: their syllables touch.)
    expect(counts.filter((n) => n >= 9).length).toBeGreaterThan(12);
    const caw = renderSong(spec('caw'));
    expect(notes(caw.samples, caw.rate)).toBeLessThanOrEqual(6);
    // A crow shouts over a kilohertz, hoarse; a whistle has no such breadth.
    expect(octave(caw.samples, caw.rate, 1500)).toBeGreaterThan(octave(caw.samples, caw.rate, 350) + 3);
    const whistle = renderSong(spec('whistle'));
    expect(octave(caw.samples, caw.rate, 3000)).toBeGreaterThan(-16);
    expect(octave(whistle.samples, whistle.rate, 900)).toBeLessThan(-11);
  });

  it('differ from species to species, song to song and time to time', () => {
    for (const kind of ['whistle', 'warble', 'caw', 'howl', 'moan', 'creak'] as const) {
      const first = renderSong(spec(kind)).samples;
      for (const other of [spec(kind, 6), spec(kind, 5, { version: 1 }), spec(kind, 5, { take: 1 })]) expect(renderSong(other).samples, kind).not.toEqual(first);
    }
  });

  it('scold when startled: hard quick notes, or a thin high seep', () => {
    const heard = seeds.map((seed) => {
      const { samples, rate } = renderSong(spec('whistle', seed, { alarm: true, pitch: 3500 }));
      expect(samples.length / rate).toBeLessThan(3.5);
      return notes(samples, rate);
    });
    expect(heard.filter((n) => n >= 5).length).toBeGreaterThan(15);
    expect(heard.filter((n) => n >= 2 && n < 5).length).toBeGreaterThan(4);
  });
});

describe('birds taking off', () => {
  it('beat the air many times a second, fainter as they go', () => {
    for (const seed of [1, 2, 3, 4]) {
      const { channels, rate } = runJob({ kind: 'event', event: { of: 'wings', seed }, rate: 24000 });
      const [l] = channels as [Float32Array, Float32Array];
      expect(l.length / rate).toBeCloseTo(WINGS_SECONDS, 2);
      const power = (from: number, to: number) => l.subarray(from * rate, to * rate).reduce((a, v) => a + v * v, 0) / ((to - from) * rate);
      expect(10 * Math.log10(power(0.2, 0.9) / (power(1.7, 2.3) + 1e-12))).toBeGreaterThan(12);
    }
  });
});
