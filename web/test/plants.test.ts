// The plants among what lies round the eye (src/tuner/camera/plants.ts, things.ts PLANTS): the flora's models at today's sizes, their year near and far off.
import { describe, expect, it } from 'vitest';
import { BARE_TWIGS, FLOWERING, meanLeafOf, pictureLook, plantLooks, speckLooks } from '../src/tuner/camera/plants.ts';
import { isPlant, KINDS, PLANTS, plantOf, scaleOf, thingMesh, type Plant } from '../src/tuner/camera/things.ts';
import { STRIDE } from '../src/tuner/trees/make.ts';

const highest = (m: Float32Array, stride: number, s = 1) => {
  let h = 0;
  for (let i = 0; i < m.length; i += stride) h = Math.max(h, m[i + 1]! * s);
  return h;
};

describe('the plants (the biomes plan, phase 2)', () => {
  it('are the flora’s models, as high as today’s were (a bush a third higher, as broad), the new ones a metre to their grown height', () => {
    const plants = KINDS.filter(isPlant);
    expect(plants).toEqual(Object.keys(PLANTS));
    for (const k of plants) {
      const own = plantOf(k).full;
      expect(own.length % STRIDE, k).toBe(0);
      const now = highest(own, STRIDE, scaleOf(k));
      if (k === 'berry' || k === 'lichen' || k === 'cushion' || k === 'spike') expect(now, k).toBeLessThan(1.05);
      else if (k !== 'log') {
        // (Within some 15 %: the flora's models stand near the height they are given, kinds.ts `high`.)
        const ratio = now / ((k === 'bush' ? 1.3 : 1) * highest(thingMesh(k), 9));
        expect(ratio, k).toBeGreaterThan(0.85);
        expect(ratio, k).toBeLessThan(1.15);
      }
    }
  });

  it('paint their pictures in their year’s fullest bloom, and their leaves far off in their kind’s colour now: a bush bare in winter, a flower gone', () => {
    for (const k of FLOWERING) expect(pictureLook(k).bloom?.share, k).toBe(1);
    // (The north's late autumn, the south's early summer's end.)
    const [north, south] = [plantLooks(0.6), plantLooks(0.3)];
    const looks = speckLooks(north, south);
    const at = (k: Plant, h: 0 | 1) => Array.from(looks.subarray((KINDS.indexOf(k) * 2 + h) * 4, (KINDS.indexOf(k) * 2 + h) * 4 + 4));
    for (const k of FLOWERING) expect(at(k, 0)[3], k).toBe(0);
    expect(at('spike', 1)[3]).toBeGreaterThan(0.5);
    // (A bush with none of its leaves left is its twigs; one in full leaf its leaves' colour.)
    const winter = speckLooks(plantLooks(0.75), plantLooks(0.25));
    const bush = (h: 0 | 1) => Array.from(winter.subarray((KINDS.indexOf('bush') * 2 + h) * 4, (KINDS.indexOf('bush') * 2 + h) * 4 + 3));
    bush(0).forEach((v, c) => expect(v).toBeCloseTo(BARE_TWIGS[c]!, 6));
    bush(1).forEach((v, c) => expect(v).toBeCloseTo(meanLeafOf('bush')[c]!, 6));
    // (What is no plant keeps its own: 1.)
    expect(Array.from(looks.subarray(KINDS.indexOf('rock') * 8, KINDS.indexOf('rock') * 8 + 8))).toEqual([1, 1, 1, 1, 1, 1, 1, 1]);
  });
});
