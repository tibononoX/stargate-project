// Thunder as it is made (lib/ambience/thunder.ts): a flash's channel from its seed, every piece's shock wave arriving
// after its own distance, the air's say, and the thunder made dense as the owner's reference recordings are.
import { describe, expect, it } from 'vitest';
import { thunderAir, thunderOf } from '../src/lib/ambience/score.ts';
import { THUNDER_TUNING, airAbsorption, airCutoff, channel, limitThunder, renderThunder, thunderEnvelope, thunderLoudness, thunderPeak, type Bolt } from '../src/lib/ambience/thunder.ts';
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

  it('now and then spreads far through its cloud, its runs keeping their course', () => {
    const extents = Array.from({ length: 80 }, (_, i) => {
      const segments = channel(bolt({ seed: 1000 + i }));
      const at = segments[0]!;
      return Math.max(...segments.map((s) => Math.hypot(s.x - at.x, s.y - at.y)));
    }).sort((a, b) => a - b);
    // Most within about ten km of where it struck; some (spider flashes, about one in five) tens of km.
    expect(extents[40]!).toBeLessThan(14000);
    expect(extents[40]!).toBeGreaterThan(4000);
    expect(extents.filter((e) => e > 20000).length).toBeGreaterThanOrEqual(6);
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

  it("rolls on for half a minute when its flash spreads far (a spider flash's)", () => {
    const widest = Array.from({ length: 80 }, (_, i) => bolt({ seed: 1000 + i, distance: 2 })).reduce((a, b) => {
      const reach = (x: Bolt) => Math.max(...channel(x).map((s) => Math.hypot(s.x, s.y)));
      return reach(b) > reach(a) ? b : a;
    });
    const [left] = renderThunder(widest, 343, RATE);
    expect(left.length / RATE).toBeGreaterThan(30);
    // Still heard 20 s in: within 40 dB of its loudest.
    const env = thunderEnvelope([left, left], RATE);
    const loudest = Math.max(...env);
    expect(env[200]!).toBeGreaterThan(loudest / 100);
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

describe('the air on the way', () => {
  it("takes the highs as ISO 9613-1 gives for Earth's air (15 °C, 70 % humidity)", () => {
    expect(airAbsorption(125)).toBeCloseTo(0.38, 1);
    expect(airAbsorption(250)).toBeCloseTo(1.1, 1);
    expect(airAbsorption(1000)).toBeCloseTo(4.1, 1);
    expect(airAbsorption(4000)).toBeCloseTo(26.6, 0);
    for (let f = 50; f < 10000; f *= 1.5) expect(airAbsorption(f * 1.5)).toBeGreaterThan(airAbsorption(f));
  });

  it('leaves less of the highs the farther: a few kHz at a few hundred metres, the rumble alone at 8 km', () => {
    expect(airCutoff(0)).toBe(Infinity);
    const near = airCutoff(0.3);
    const mid = airCutoff(3);
    const far = airCutoff(8);
    expect(near).toBeGreaterThan(1500);
    expect(mid).toBeGreaterThan(200);
    expect(mid).toBeLessThan(400);
    expect(far).toBeLessThan(160);
    // Where it is cut, the air takes 3 dB; a thin air (Mars: 30 times) takes it nearer.
    expect(airAbsorption(mid) * 3).toBeCloseTo(3, 1);
    expect(airCutoff(3 * 30)).toBeLessThan(far);
  });
});

describe('the sound itself', () => {
  /** The share of a sound's energy under `hz` (four one-pole lowpasses, each at `hz`). */
  const lowShare = (x: Float32Array, hz: number) => {
    const k = 1 - Math.exp((-2 * Math.PI * hz) / RATE);
    const p = [0, 0, 0, 0];
    let low = 0;
    let all = 0;
    for (const v of x) {
      p[0]! += k * (v - p[0]!);
      for (let j = 1; j < 4; j++) p[j]! += k * (p[j - 1]! - p[j]!);
      low += p[3]! ** 2;
      all += v * v;
    }
    return low / all;
  };

  it('keeps its lows alike in both ears, a strike to one side heard by their loudness, never their timing', () => {
    const [left, right] = renderThunder(bolt({ bearing: 1.2 }), 343, RATE);
    const k = 1 - Math.exp((-2 * Math.PI * 150) / RATE);
    let a = 0;
    let b = 0;
    let lr = 0;
    let ll = 0;
    let rr = 0;
    for (let i = 0; i < left.length; i++) {
      a += k * (left[i]! - a);
      b += k * (right[i]! - b);
      lr += a * b;
      ll += a * a;
      rr += b * b;
    }
    expect(lr / Math.sqrt(ll * rr)).toBeGreaterThan(0.9);
  });

  it('has its weight: more of it in the deep lows with its low shelf than without', () => {
    const weighty = renderThunder(bolt({ distance: 0.4 }), 343, RATE)[0];
    const flat = renderThunder(bolt({ distance: 0.4 }), 343, RATE, { ...THUNDER_TUNING, body: 0 })[0];
    expect(10 * Math.log10(lowShare(weighty, 50) / lowShare(flat, 50))).toBeGreaterThan(2);
  });

  it('rips close by when its channel is tortuous near the ground: a quick train of sharp cracks; others boom', () => {
    // At the game's rate: its cracks are in the kHz the tests' 8 kHz cannot hold.
    const rate = 24000;
    /** Its highs' spikiness over its first half second: the kurtosis of 20 ms windows over 1.5 kHz (3 a smooth noise). */
    const spiky = (x: Float32Array) => {
      const k = Math.exp((-2 * Math.PI * 1500) / rate);
      let lp = 0;
      let lp2 = 0;
      const high = Array.from(x.subarray(0, rate / 2), (v) => {
        lp = (1 - k) * v + k * lp;
        lp2 = (1 - k) * lp + k * lp2;
        return v - lp2;
      });
      const w = rate / 50;
      let sum = 0;
      let n = 0;
      for (let s = 0; s + w <= high.length; s += w) {
        let m2 = 0;
        let m4 = 0;
        for (let i = s; i < s + w; i++) {
          m2 += high[i]! ** 2;
          m4 += high[i]! ** 4;
        }
        if (m2 > 0) {
          sum += m4 / w / (m2 / w) ** 2;
          n++;
        }
      }
      return sum / n;
    };
    // As the game plays them: made dense, a close strike's crack let 18 dB over its blast (voices.ts).
    const played = (b: Bolt, crest: number) => {
      const samples = renderThunder(b, 343, rate);
      limitThunder(samples, rate, crest);
      return samples[0];
    };
    const ripping = played(bolt({ distance: 0.3, rip: 2 }), 18);
    const booming = played(bolt({ distance: 0.3, rip: 0.2 }), 18);
    // The same channel: spikier and brighter in its first half second when it rips.
    expect(spiky(ripping)).toBeGreaterThan(spiky(booming) + 0.5);
    const highs = (x: Float32Array) => 1 - lowShare(x.subarray(0, rate / 2), 1500 / (rate / RATE));
    expect(highs(ripping)).toBeGreaterThan(highs(booming));
    // Far off, nothing of it is left.
    const far = played(bolt({ distance: 4, rip: 2 }), 12);
    expect(spiky(far)).toBeLessThan(spiky(ripping) - 1);
  });

  it('booms deeper as its flash is stronger, and crackles when it is weak', () => {
    const weak = renderThunder(bolt({ distance: 2, energy: 0.3 }), 343, RATE)[0];
    const strong = renderThunder(bolt({ distance: 2, energy: 3 }), 343, RATE)[0];
    expect(lowShare(strong, 400)).toBeGreaterThan(lowShare(weak, 400) + 0.1);
  });

  it('is mostly lows: a far one nearly all under about 250 Hz, a close one half', () => {
    const near = renderThunder(bolt({ distance: 0.4 }), 343, RATE)[0];
    const far = renderThunder(bolt({ distance: 8 }), 343, RATE)[0];
    // Four poles at 600 Hz: 3 dB down at about 260 Hz.
    expect(lowShare(far, 600)).toBeGreaterThan(0.8);
    expect(lowShare(near, 600)).toBeGreaterThan(0.4);
    expect(lowShare(near, 600)).toBeLessThan(lowShare(far, 600));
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
