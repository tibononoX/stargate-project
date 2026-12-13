// What the wind blows through (lib/ambience/plants.ts): each plant's own sound, and wood's.
import { describe, expect, it } from 'vitest';
import { seededRandom } from '@stargate/shared';
import { GALE, PLANTS, PLANT_SECONDS, WOOD_SECONDS, airLoop, inWind, plantLoop, rushing, soughPitch, thickness, type PlantKind } from '../src/lib/ambience/plants.ts';
import { woodStrike } from '../src/lib/ambience/ground.ts';
import { runJob } from '../src/lib/ambience/render.ts';

const KINDS = Object.keys(PLANTS) as PlantKind[];
const RATE = 24000;
const rms = (x: Float32Array) => Math.sqrt(x.reduce((a, v) => a + v * v, 0) / x.length);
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
/** How uneven it is: the spread of its loudness over tenths of a second, against its mean. */
function uneven(x: Float32Array, rate: number) {
  const n = rate / 10;
  const tenths = Array.from({ length: Math.floor(x.length / n) }, (_, k) => rms(x.subarray(k * n, (k + 1) * n)));
  const mean = tenths.reduce((a, b) => a + b, 0) / tenths.length;
  return Math.sqrt(tenths.reduce((a, b) => a + (b - mean) ** 2, 0) / tenths.length) / mean;
}

describe('a plant in the wind', () => {
  it('is silent in still air, louder as it blows, its sough climbing with the wind (Strouhal)', () => {
    for (const kind of KINDS) {
      expect(inWind(kind, 0), kind).toBe(0);
      expect(inWind(kind, 12), kind).toBeGreaterThan(inWind(kind, 6));
      expect(inWind(kind, GALE), kind).toBe(1);
      expect(rushing(kind, PLANTS[kind].from)).toBe(0);
      expect(rushing(kind, 12)).toBe(1);
    }
    expect(soughPitch(10, 1)).toBe(2000);
    expect(soughPitch(20, 4)).toBe(1000);
    // Pine needles high, bare branches a moan.
    const high = (kind: PlantKind) => soughPitch(10, thickness({ kind, amount: 1, seed: 9 }));
    expect(high('needles')).toBeGreaterThan(2 * high('bareBranches'));
    expect(high('bareBranches')).toBeGreaterThan(300);
  });

  it('makes loops as loud as each other, finite, joining, the same from the same seed', () => {
    for (const kind of KINDS) {
      for (const layer of ['stir', 'rush'] as const) {
        const [left, right] = plantLoop(kind, 5, layer, RATE, 4);
        expect(left.every(Number.isFinite) && right.every(Number.isFinite), kind).toBe(true);
        expect(Math.hypot(rms(left), rms(right)) / Math.SQRT2, `${kind} ${layer}`).toBeGreaterThan(0.05);
        expect(Math.hypot(rms(left), rms(right)) / Math.SQRT2, `${kind} ${layer}`).toBeLessThan(0.085);
      }
    }
    expect(plantLoop('broadleaf', 5, 'stir', RATE, 3)).toEqual(plantLoop('broadleaf', 5, 'stir', RATE, 3));
    expect(plantLoop('broadleaf', 5, 'stir', RATE, 3)).not.toEqual(plantLoop('broadleaf', 6, 'stir', RATE, 3));
    const { channels, rate } = runJob({ kind: 'plant', plant: 'films', seed: 5, layer: 'stir', rate: RATE });
    expect(channels[0]!.length / rate).toBe(PLANT_SECONDS.stir);
  }, 30_000);

  it('stirs a branch at a time in a light air, all of them in a wind', () => {
    for (const kind of ['broadleaf', 'dryLeaves', 'grass'] as const) {
      const stir = uneven(plantLoop(kind, 5, 'stir', RATE, 8)[0], RATE);
      const rush = uneven(plantLoop(kind, 5, 'rush', RATE, 8)[0], RATE);
      expect(stir, kind).toBeGreaterThan(2 * rush);
      // Never a steady hiss all the same.
      expect(rush, kind).toBeGreaterThan(0.08);
    }
  });

  it('sounds like its leaves: crisp dry ones high, hard ones lower, an alien fan lowest', () => {
    const tilt = (kind: PlantKind) => {
      const [x] = plantLoop(kind, 5, 'rush', RATE, 4);
      return octave(x, RATE, 6000) - octave(x, RATE, 1000);
    };
    const [dry, broad, hard] = (['dryLeaves', 'broadleaf', 'hardLeaves'] as const).map(tilt) as [number, number, number];
    expect(dry).toBeGreaterThan(broad);
    expect(broad).toBeGreaterThan(hard + 2);
    const low = (kind: PlantKind) => octave(plantLoop(kind, 5, 'rush', RATE, 4)[0], RATE, 250);
    expect(low('fans')).toBeGreaterThan(low('hardLeaves') + 4);
  });
});

describe('the air', () => {
  it('is wide, never still, and joins', () => {
    const [left, right] = airLoop(RATE, seededRandom(1, 1), 6);
    let both = 0;
    for (let i = 0; i < left.length; i++) both += left[i]! * right[i]!;
    both /= left.length * rms(left) * rms(right);
    expect(both).toBeGreaterThan(0.1);
    expect(both).toBeLessThan(0.5);
    expect(uneven(left, RATE)).toBeGreaterThan(0.12);
    expect(Math.abs(left[0]! - left.at(-1)!)).toBeLessThan(6 * rms(left));
  });
});

describe('wood and dead leaves', () => {
  it('creak, knock, slap and scuttle, each its length, none cut off', () => {
    for (const kind of ['timber', 'branch', 'deadFrond', 'litter'] as const) {
      for (let k = 1; k <= 9; k++) {
        const s = woodStrike(kind, 46, 1, seededRandom(k, 3));
        expect(s.kind).toBe(kind);
        const { channels, rate } = runJob({ kind: 'event', event: s.made!, rate: RATE });
        expect(channels[0]!.length / rate, kind).toBeCloseTo(WOOD_SECONDS[kind], 2);
        expect(channels[0]!.every(Number.isFinite), kind).toBe(true);
        expect(rms(channels[0]!), kind).toBeGreaterThan(0.01);
        expect(rms(channels[0]!.subarray(-RATE / 10)), kind).toBeLessThan(0.01);
      }
    }
  });

  it('send the dry leaves the way the wind blows', () => {
    const side = (way: -1 | 1) => {
      const { channels } = runJob({ kind: 'event', event: { of: 'litter', seed: 4, way }, rate: RATE });
      const [l, r] = channels.map((c) => [rms(c.subarray(0, 1.2 * RATE)), rms(c.subarray(1.8 * RATE))]) as [number[], number[]];
      return [l[0]! - r[0]!, l[1]! - r[1]!] as const;
    };
    // To the right: from the left; to the left: from the right.
    expect(side(1)[0]).toBeGreaterThan(0);
    expect(side(-1)[0]).toBeLessThan(0);
    expect(side(1)[1]).toBeLessThan(side(1)[0]);
  });
});
