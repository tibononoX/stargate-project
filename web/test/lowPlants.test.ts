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

describe('each world’s own forms (the biomes plan’s B12)', () => {
  it('gives a world some of its forms by its seed, as often as FORMS says, its own autumn, bark and flowers, its trees taller where it pulls less', async () => {
    const { ALL_FORMS, FORM_BITS, FORMS, formsOf, has } = await import('../src/tuner/camera/forms.ts');
    const { broadleafOf, coniferOf, FOREST_KINDS } = await import('../src/tuner/camera/treePlaces.ts');
    expect(formsOf(77)).toEqual(formsOf(77));
    const worlds = Array.from({ length: 400 }, (_, s) => formsOf(s + 1));
    for (const [form, often] of Object.entries(FORMS) as [keyof typeof FORMS, number][]) {
      const share = worlds.filter((w) => has(w.bits, form)).length / worlds.length;
      expect(share, form).toBeGreaterThan(often - 0.08);
      expect(share, form).toBeLessThan(often + 0.08);
    }
    expect(new Set(worlds.map((w) => w.blooms.cup.join())).size).toBeGreaterThan(1);
    expect(new Set(worlds.map((w) => w.autumn.map((v) => v.toFixed(2)).join())).size).toBeGreaterThan(20);
    // (Part 08: 11 % lower at 1.4 g, 13 % higher at 0.7.)
    expect(formsOf(1, 1).tall).toBe(1);
    expect(formsOf(1, 1.4).tall).toBeCloseTo(0.894, 3);
    expect(formsOf(1, 0.7).tall).toBeCloseTo(1.126, 3);
    // (Without larches or pines, spruces in their place; without beeches, oaks and birches.)
    const name = (n: number) => FOREST_KINDS[n];
    expect(name(coniferOf(0.5, -12, 2.5, 1, ALL_FORMS & ~FORM_BITS.larch))).toBe('spruce');
    expect(name(coniferOf(0.5, 2, 0.9, 1, ALL_FORMS & ~FORM_BITS.pine))).toBe('spruce');
    const kinds = new Set(Array.from({ length: 200 }, (_, k) => name(broadleafOf((k + 0.5) / 200, 10, 0.2, ALL_FORMS & ~FORM_BITS.beech & ~FORM_BITS.blossom))));
    expect([...kinds].sort()).toEqual(['birch', 'oak']);
  });

  it('paints the globe flowers and the spikes in one colour on a world, each flower its world’s', async () => {
    const { formsOf } = await import('../src/tuner/camera/forms.ts');
    for (const seed of [1, 2, 3, 21]) {
      const { blooms } = formsOf(seed);
      expect(pictureLook('orange', blooms).bloom?.colour).toEqual([...blooms.globe]);
      expect(pictureLook('spike', blooms).bloom?.colour).toEqual([...blooms.globe]);
      expect(pictureLook('yellow', blooms).bloom?.colour).toEqual([...blooms.cup]);
    }
  });
});

describe('the savanna’s trees (phase 3)', () => {
  it('stands 9 umbrella thorns to a bush tree in its dry half, 7 bush trees to 3 thorns in its wet half, a baobab among the dry half’s on worlds that have them', async () => {
    const { ALL_FORMS, FORM_BITS } = await import('../src/tuner/camera/forms.ts');
    const { FOREST_KINDS, savannaOf } = await import('../src/tuner/camera/treePlaces.ts');
    const { unburnt, FIRE } = await import('../src/tuner/camera/cover.ts');
    const share = (wets: number, forms = ALL_FORMS) => {
      const n: Record<string, number> = {};
      for (let k = 0; k < 1000; k++) {
        const name = FOREST_KINDS[savannaOf((k + 0.5) / 1000, wets, forms)]!;
        n[name] = (n[name] ?? 0) + 1 / 1000;
      }
      return n;
    };
    const [dry, wet] = [share(0.5), share(3)];
    expect(dry.acacia).toBeGreaterThan(0.85);
    expect(dry.baobab).toBeGreaterThan(0.02);
    expect(wet.bushTree).toBeCloseTo(0.7, 2);
    expect(wet.baobab ?? 0).toBe(0);
    expect(share(0.5, ALL_FORMS & ~FORM_BITS.baobab).baobab ?? 0).toBe(0);
    // (Few trees where its fires keep it open, all where they don't.)
    expect(unburnt(0)).toBeCloseTo(FIRE.fewest, 9);
    expect(unburnt(1)).toBe(1);
  });
});
