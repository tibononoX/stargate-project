// The sea with one's head under it (lib/ambience/undersea.ts), and what lives in the deep.
import { seededRandom } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { textureOf } from '../src/lib/ambience/ground.ts';
import { runJob } from '../src/lib/ambience/render.ts';
import { seaLoop, type Water } from '../src/lib/ambience/undersea.ts';
import { renderSong } from '../src/lib/ambience/vocal.ts';

const power = (x: Float32Array) => x.reduce((a, v) => a + v * v, 0) / x.length;
/** What of a sound is over `f` (Hz), dB against all of it. */
function over(x: Float32Array, rate: number, f: number) {
  const k = 1 - Math.exp((-2 * Math.PI * f) / rate);
  let [a, b] = [0, 0];
  const high = x.map((v) => {
    a += k * (v - a);
    const one = v - a;
    b += k * (one - b);
    return one - b;
  });
  return 10 * Math.log10(power(high) / power(x));
}
/** Its loudness half a second at a time, dB. */
const halves = (x: Float32Array, rate: number) => Array.from({ length: Math.floor((2 * x.length) / rate) }, (_, i) => 10 * Math.log10(power(x.subarray((i * rate) / 2, ((i + 1) * rate) / 2)) + 1e-12));

describe('the sea, heard under it', () => {
  it('is a murk, darker the deeper, pressing in with the swell, much the same in both ears, joining', () => {
    const dark = (['seaReef', 'seaKelp', 'seaDeep'] as Water[]).map((water) => {
      const [l, r] = seaLoop(water, seededRandom(3, 1));
      expect(l.every(Number.isFinite) && r.every(Number.isFinite)).toBe(true);
      let both = 0;
      l.forEach((v, i) => (both += v * r[i]!));
      expect(both / l.length / Math.sqrt(power(l) * power(r)), water).toBeGreaterThan(0.45);
      expect(Math.abs(l[0]! - l.at(-1)!), water).toBeLessThan(Math.sqrt(power(l)));
      const swell = halves(l, 8000);
      expect(Math.max(...swell) - Math.min(...swell), water).toBeGreaterThan(5);
      return over(l, 8000, 500);
    });
    expect(dark[0]).toBeLessThan(-8);
    expect(dark[1]).toBeLessThan(dark[0]!);
    expect(dark[2]).toBeLessThan(dark[1]! - 2);
  });

  it('rumbles with dull bubbles and crackles with soft pops: nothing clear in them', () => {
    for (const [id, f] of [['seaBubbles', 1000], ['snaps', 2500]] as const) {
      const { channels, rate } = runJob({ kind: 'texture', texture: textureOf(id, 7), rate: 24000, seconds: 14, layer: 0 });
      expect(over(channels[0]!, rate, f), id).toBeLessThan(-9);
    }
  });
});

describe('something large in the deep', () => {
  it('calls for a dozen seconds, low, each ear its own roll, dying away into the dark', () => {
    for (let seed = 1; seed <= 6; seed++) {
      const { samples, right, rate } = renderSong({ kind: 'moan', seed: seed * 104729, pitch: 40, version: 0, take: 0 });
      expect(rate).toBe(8000);
      expect(samples.length / rate).toBeGreaterThan(11);
      expect(samples.length / rate).toBeLessThan(22);
      expect(over(samples, rate, 800), String(seed)).toBeLessThan(-15);
      // Enough of it over 100 Hz for small speakers.
      expect(over(samples, rate, 100), String(seed)).toBeGreaterThan(-14);
      expect(right).not.toEqual(samples);
      const loud = halves(samples, rate);
      expect(Math.max(...loud) - loud.at(-1)!, String(seed)).toBeGreaterThan(20);
    }
  }, 30_000);
});
