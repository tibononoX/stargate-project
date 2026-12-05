// Thunder as it is made (lib/ambience/thunder.ts): a flash's channel from its seed, every piece's shock wave arriving
// after its own distance, the air's say, and the thunder made dense as the owner's reference recordings are.
import { describe, expect, it } from 'vitest';
import { thunderAir, thunderOf } from '../src/lib/ambience/score.ts';
import { channel, limitThunder, renderThunder, thunderEnvelope, thunderLoudness, thunderPeak, type Bolt } from '../src/lib/ambience/thunder.ts';
import { ATMOSPHERE_PRESETS } from '@stargate/shared';

const RATE = 8000;
const bolt = (patch: Partial<Bolt> = {}): Bolt => ({ seed: 12345, distance: 0.5, bearing: 0, cloud: 2, kind: 'ground', ...patch });
const rms = (s: Float32Array, from = 0, to = s.length) => {
  let e = 0;
  for (let i = from; i < Math.min(to, s.length); i++) e += s[i]! ** 2;
  return Math.sqrt(e / Math.max(1, Math.min(to, s.length) - from));
};
/** How bright: a first difference's energy against the signal's (dB). */
const brightness = (s: Float32Array) => {
  let d = 0;
  for (let i = 1; i < s.length; i++) d += (s[i]! - s[i - 1]!) ** 2;
  return 20 * Math.log10(Math.sqrt(d / s.length) / rms(s));
};

describe('the channel', () => {
  it('climbs from where it struck to the cloud, branches, then runs inside the cloud', () => {
    const segments = channel(bolt());
    expect(segments.length).toBeGreaterThan(200);
    const lowest = segments.reduce((a, s) => (s.z < a.z ? s : a));
    expect(lowest.z).toBeLessThan(30);
    expect(Math.hypot(lowest.x, lowest.y)).toBeGreaterThan(300);
    expect(Math.max(...segments.map((s) => s.z))).toBeGreaterThan(2000);
    // A flash within the cloud has no channel to the ground.
    expect(Math.min(...channel(bolt({ kind: 'cloud' })).map((s) => s.z))).toBeGreaterThan(1500);
  });

  it('is its own for every flash, and the same for every player', () => {
    expect(channel(bolt())).toEqual(channel(bolt()));
    const a = channel(bolt());
    const b = channel(bolt({ seed: 54321 }));
    expect(b[10]!.x).not.toBe(a[10]!.x);
  });
});

describe('the render', () => {
  it('is the same for every player, and no two flashes sound alike', () => {
    const [a] = renderThunder(bolt(), 343, RATE);
    const [a2] = renderThunder(bolt(), 343, RATE);
    expect(a2).toEqual(a);
    const [b] = renderThunder(bolt({ seed: 777 }), 343, RATE);
    // Their loudness over time (a tenth of a second at a time) hardly alike.
    const env = (s: Float32Array) => Array.from(thunderEnvelope([s, s], RATE));
    const x = env(a);
    const y = env(b);
    const n = Math.min(x.length, y.length, 30);
    const mean = (v: number[]) => v.slice(0, n).reduce((p, q) => p + q, 0) / n;
    const mx = mean(x);
    const my = mean(y);
    let sxy = 0;
    let sxx = 0;
    let syy = 0;
    for (let i = 0; i < n; i++) {
      sxy += (x[i]! - mx) * (y[i]! - my);
      sxx += (x[i]! - mx) ** 2;
      syy += (y[i]! - my) ** 2;
    }
    expect(Math.abs(sxy / Math.sqrt(sxx * syy))).toBeLessThan(0.8);
  });

  it('starts at the first wave, a close strike loudest at its blast, its roll lasting seconds', () => {
    const samples = renderThunder(bolt({ distance: 0.4 }), 343, RATE);
    const [left] = samples;
    expect(left.length / RATE).toBeGreaterThan(4);
    expect(rms(left, 0, RATE * 0.05)).toBeGreaterThan(0);
    const blast = rms(left, 0, RATE * 0.5);
    expect(blast).toBeGreaterThan(rms(left, RATE * 4, RATE * 6));
    // It still rolls: a few seconds in, not silent.
    expect(rms(left, RATE * 1, RATE * 4)).toBeGreaterThan(blast / 100);
  });

  it('is duller and longer far off; duller still and lower in a thin air', () => {
    const near = renderThunder(bolt({ distance: 0.4 }), 343, RATE)[0];
    const far = renderThunder(bolt({ distance: 10 }), 343, RATE)[0];
    expect(brightness(far)).toBeLessThan(brightness(near) - 3);
    const thin = thunderAir(ATMOSPHERE_PRESETS.mars.atmosphere, 240);
    const thinFar = renderThunder(bolt({ distance: 3, ...thin }), 240, RATE)[0];
    const earthFar = renderThunder(bolt({ distance: 3 }), 343, RATE)[0];
    expect(brightness(thinFar)).toBeLessThan(brightness(earthFar) - 3);
  });

  it('comes from where it struck: louder on the side of its flash', () => {
    const [left, right] = renderThunder(bolt({ bearing: 0.9 }), 343, RATE);
    expect(rms(right, 0, RATE * 2)).toBeGreaterThan(rms(left, 0, RATE * 2) * 1.2);
  });
});

describe('the thunder made dense', () => {
  it('holds its peaks near the crest over its blast, never letting the start slip through', () => {
    const samples = renderThunder(bolt({ distance: 0.4 }), 343, RATE);
    const before = 20 * Math.log10(thunderPeak(samples) / thunderLoudness(samples, RATE));
    limitThunder(samples, RATE, 6);
    const after = 20 * Math.log10(thunderPeak(samples) / thunderLoudness(samples, RATE));
    expect(after).toBeLessThan(before);
    expect(after).toBeLessThan(10);
    // The first samples are no louder than the rest's peaks allow.
    expect(Math.max(...Array.from(samples[0].subarray(0, 20)).map(Math.abs))).toBeLessThanOrEqual(thunderPeak(samples) + 1e-9);
  });

  it("is played at its distance's loudness: a close one over the rain, a far one under it", () => {
    const near = thunderOf(1, 1, 0.3, 343);
    const far = thunderOf(1, 1, 10, 343);
    expect(20 * Math.log10(near.level / far.level)).toBeGreaterThan(15);
  });
});
