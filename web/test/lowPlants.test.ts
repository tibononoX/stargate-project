// The plants among what lies round the eye (src/tuner/camera/plants.ts, things.ts PLANTS): the flora's models at today's sizes, their year near and far off.
import { describe, expect, it } from 'vitest';
import { BARE_TWIGS, FLOWERING, meanLeafOf, pictureLook, plantLooks, speckLooks } from '../src/tuner/camera/plants.ts';
import { isPlant, KINDS, NEW_PLANTS, PLANTS, plantOf, scaleOf, thingMesh, type Plant } from '../src/tuner/camera/things.ts';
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
      if (NEW_PLANTS.includes(k)) expect(now, k).toBeLessThan(1.05);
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
    const { ALL_FORMS, FORM_BITS, FORMS, formsOf, has, THICKETS } = await import('../src/tuner/camera/forms.ts');
    const { seededRandom } = await import('@stargate/shared');
    const { broadleafOf, coniferOf, FOREST_KINDS } = await import('../src/tuner/camera/treePlaces.ts');
    expect(formsOf(77)).toEqual(formsOf(77));
    const worlds = Array.from({ length: 400 }, (_, s) => formsOf(s + 1));
    for (const [form, often] of Object.entries(FORMS) as [keyof typeof FORMS, number][]) {
      const share = worlds.filter((w) => has(w.bits, form)).length / worlds.length;
      expect(share, form).toBeGreaterThan(often - 0.08);
      expect(share, form).toBeLessThan(often + 0.08);
    }
    // (Thickets on a savanna's mounds on half of them (part 10), drawn apart: every world's forms before them, its autumn and its bark, as they were.)
    const thickets = worlds.filter((w) => has(w.bits, 'thickets')).length / worlds.length;
    expect(thickets).toBeGreaterThan(THICKETS - 0.08);
    expect(thickets).toBeLessThan(THICKETS + 0.08);
    for (const [s, w] of worlds.entries()) {
      const random = seededRandom(s + 1, 4219);
      let bits = 0;
      for (const [form, often] of Object.entries(FORMS) as [keyof typeof FORMS, number][]) if (random() < often) bits |= FORM_BITS[form];
      expect(w.bits & ~FORM_BITS.thickets).toBe(bits);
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

describe('the jungles and the warm shores (phase 5)', () => {
  it('stands 6 trees of the roof to 3 palms and a tree fern in a jungle, bamboo where it has a dry season, a giant now and then; mossy trees in its cool highlands', async () => {
    const { FOREST_KINDS, jungleOf, JUNGLE_BY, TROPICAL } = await import('../src/tuner/camera/treePlaces.ts');
    const share = (warm: number, wets: number) => {
      const n: Record<string, number> = {};
      for (let a = 0; a < 40; a++)
        for (let k = 0; k < 40; k++)
          for (const giant of [0.005, 0.5]) {
            const name = FOREST_KINDS[jungleOf((40 * a + k + 0.5) / 1600, giant, warm, wets)]!;
            n[name] = (n[name] ?? 0) + 1 / 3200;
          }
      return n;
    };
    const [low, monsoon, cloud] = [share(26, 4), share(26, 1), share(12, 4)];
    expect(low.canopyTree! / (1 - low.giant!)).toBeCloseTo(0.6, 1);
    expect(low.palm! / (1 - low.giant!)).toBeCloseTo(0.3, 1);
    expect(low.giant).toBeGreaterThan(0.4);
    expect(low.bamboo ?? 0).toBe(0);
    expect(monsoon.bamboo).toBeGreaterThan(0.05);
    expect(Object.keys(cloud).sort()).toEqual(['mossyTree', 'treeFern']);
    // (A giant one in 60 or so: the 0.005 above stands for the few.)
    expect(JUNGLE_BY.giants).toBeLessThan(1 / 40);
    // (The high moors' giant rosettes too, phase 6: they keep the jungle's year as well.)
    expect(FOREST_KINDS.slice(TROPICAL)).toEqual(['canopyTree', 'giant', 'palm', 'treeFern', 'mossyTree', 'bamboo', 'giantRosette']);
  });

  it('makes a hot belt’s highland woods a cloud forest (its year’s swing under 5 °C, 9 to 21 °C, over 900 m), never the temperate woods nor a mild lowland’s', async () => {
    const { cloudOf } = await import('../src/tuner/camera/treePlaces.ts');
    expect(cloudOf(15, 16, 1500)).toBe(1);
    expect(cloudOf(15, 22, 1500)).toBe(0);
    expect(cloudOf(5, 6, 1500)).toBe(0);
    // (World 3000’s woods at 35° to 40°, hardly a year there, 30 to 300 m up: woods.)
    expect(cloudOf(15, 16.5, 300)).toBe(0);
  });

  it('gives the card each big thing its own room, by its number among the kinds (its table was in the big ones’ order: thorns took none)', async () => {
    const { LIES_FS } = await import('../src/tuner/camera/treePlacesGlsl.ts');
    const { BIG, ROOMS } = await import('../src/tuner/camera/thingPlaces.ts');
    const { KINDS } = await import('../src/tuner/camera/things.ts');
    const table = /const float ROOMS\[\d+\] = float\[\d+\]\(([^)]*)\)/.exec(LIES_FS)![1]!.split(',').map(Number);
    expect(table.length).toBe(KINDS.length);
    for (const k of BIG) expect(table[KINDS.indexOf(k)], k).toBeCloseTo(ROOMS[k], 5);
  });

  it('puts a beach on the first metre over the sea of a world with water, sand of its rock, palms where it is warm, pines behind cold ones', async () => {
    const { BEACH, COVERS, coverClimate, coverWeights, N_COVERS } = await import('../src/tuner/camera/cover.ts');
    const { EARTHLIKE } = await import('../src/tuner/camera/kit.ts');
    const at = (above: number, kit = EARTHLIKE) => coverWeights(coverClimate(18, 1, 6, 0, 0, 0), 0, 0.3, new Float32Array(N_COVERS), kit, above)[COVERS.indexOf('beach')]!;
    expect(at(0.2)).toBeGreaterThan(0.95);
    expect(at(BEACH.top + 2 * BEACH.soft)).toBe(0);
    // (None where nothing says how high it is over its sea, as on the maps; none on a world without water.)
    expect(at(Infinity)).toBe(0);
    expect(at(0.2, { ...EARTHLIKE, noWater: 1 })).toBe(0);
    const { CLOUD_BY } = await import('../src/tuner/camera/treePlaces.ts');
    expect(CLOUD_BY.palms[0]).toBeGreaterThan(15);
  });

  it('gives a jungle big leaves in its gaps alone, a beach dune grass and driftwood, none on a world where nothing grows', async () => {
    const { ofCover } = await import('../src/tuner/camera/thingPlaces.ts');
    expect(new Set(Array.from({ length: 10 }, (_, k) => ofCover('bush', 'jungle', (k + 0.5) / 10)))).toEqual(new Set(['paddle', 'heart']));
    expect(ofCover('bush', 'beach', 0.5)).toBe('drift');
    expect(ofCover('tuft', 'beach', 0.5)).toBe('tussock');
    expect(ofCover('bush', 'woods', 0.5)).toBe('bush');
  });

  it('keeps every plant, wood and mushroom off a world where nothing grows, whatever its cover (a desert’s grey shrubs were left there)', async () => {
    const { keptAt } = await import('../src/tuner/camera/thingPlaces.ts');
    const { worldKit } = await import('../src/tuner/camera/cover.ts');
    const { COVERS } = await import('../src/tuner/camera/cover.ts');
    const place = (cover: (typeof COVERS)[number]) => ({ wooded: 0.5, trees: 0.5, grows: 1, steep: 0, big: 0, cover, summer: 12, rock: 0, wets: 1 });
    const was = worldKit.noPlants;
    try {
      worldKit.noPlants = 1;
      for (const kind of KINDS.filter(isPlant)) for (const cover of COVERS) expect(keptAt(kind, [0, 1, 0], place(cover)), `${kind} ${cover}`).toBe(0);
      worldKit.noPlants = 0;
      expect(keptAt('greyShrub', [0, 1, 0], place('desert'))).toBeGreaterThan(0);
    } finally {
      worldKit.noPlants = was;
    }
  });

  it('grows on each world, and pictures, only the trees of the covers it has (B12)', async () => {
    const { FOREST_KINDS, KIND_COVERS, POOL, poolOn } = await import('../src/tuner/camera/treePlaces.ts');
    const { COVERS } = await import('../src/tuner/camera/cover.ts');
    const { ALL_FORMS, FORM_BITS } = await import('../src/tuner/camera/forms.ts');
    expect(Object.keys(KIND_COVERS)).toEqual([...FOREST_KINDS]);
    const only = (...covers: string[]) => COVERS.map((c) => (covers.includes(c) ? 0.1 : 0));
    const names = (p: boolean[]) => [...new Set(POOL.filter((_, i) => p[i]).map((t) => t.name))].sort();
    expect(names(poolOn(only('savanna'), ALL_FORMS))).toEqual(['acacia', 'baobab', 'bushTree']);
    expect(names(poolOn(only('savanna'), ALL_FORMS & ~FORM_BITS.baobab))).toEqual(['acacia', 'bushTree']);
    expect(names(poolOn(only('desert'), ALL_FORMS & ~FORM_BITS.cactus))).toEqual([]);
    expect(names(poolOn(only(), ALL_FORMS))).toEqual([]);
    expect(poolOn(null, ALL_FORMS).every(Boolean)).toBe(true);
  });
});

describe('the cold and dry lands (phase 6)', () => {
  it('makes the low land under summers of 3 °C polar desert, bare rock over it; a desert under 12 °C a year cold desert; a wet treeless land with hardly a season tussock moor', async () => {
    const { COVERS, coverClimate, coverWeights, N_COVERS, POLAR } = await import('../src/tuner/camera/cover.ts');
    const top = (summer: number, rain: number, half: number, above: number) => COVERS[coverWeights(coverClimate(summer, rain, half, 0.1, 0.3, 0), 0, 0, new Float32Array(N_COVERS), undefined, above).indexOf(1)];
    expect(top(1, 0.6, 8, 100)).toBe('polar desert');
    expect(top(1, 0.6, 8, POLAR.high + 2 * POLAR.edge)).toBe('bare rock');
    expect(top(20, 0.08, 15, 500)).toBe('cold desert');
    expect(top(32, 0.25, 6, 500)).toBe('desert');
    expect(top(6, 1.5, 2, 3000)).toBe('tussock moor');
    expect(top(6, 1.5, 9, 3000)).toBe('tundra');
  });

  it('gives the tundra cotton grass and sedge tussocks, half the steppe feather grass, a cold desert grey shrubs and tufts apart; lichen and moss cushions on stone', async () => {
    const { ofCover, keptAt, ON_STONE } = await import('../src/tuner/camera/thingPlaces.ts');
    expect(ofCover('tuft', 'tundra', 0.2)).toBe('cotton');
    expect(ofCover('tuft', 'tundra', 0.6)).toBe('tussock');
    // (A third of its tufts' places, and of a tussock moor's, its earth hummocks: part 10.)
    expect(ofCover('tuft', 'tundra', 0.8)).toBe('hummock');
    expect(ofCover('tuft', 'tussock moor', 0.8)).toBe('hummock');
    expect(ofCover('tuft', 'steppe', 0.2)).toBe('feather');
    expect(ofCover('tuft', 'steppe', 0.8)).toBe('tuft');
    expect(ofCover('bush', 'cold desert', 0.5)).toBe('greyShrub');
    expect(ofCover('tuft', 'tussock moor', 0.5)).toBe('tussock');
    const on = (cover: 'polar desert' | 'bare rock' | 'meadows') => ({ wooded: 0, trees: 0, grows: 0.5, steep: 0, big: 0, cover, summer: 2, rock: 1, wets: 1 });
    expect(Object.keys(ON_STONE).sort()).toEqual(['bare rock', 'polar desert']);
    expect(keptAt('lichen', [0, 1, 0], on('polar desert'))).toBeGreaterThan(0.3);
    expect(keptAt('cushion', [0, 1, 0], on('polar desert'))).toBeGreaterThan(0.2);
    expect(keptAt('cushion', [0, 1, 0], on('meadows'))).toBe(0);
  });

  it('stands giant rosettes on tussock moors in the hot belt alone', async () => {
    const { FOREST_KINDS, KIND_COVERS } = await import('../src/tuner/camera/treePlaces.ts');
    const { MOOR, ROSETTES } = await import('../src/tuner/camera/cover.ts');
    expect(FOREST_KINDS).toContain('giantRosette');
    expect(KIND_COVERS.giantRosette).toEqual(['tussock moor']);
    expect(ROSETTES).toBeLessThan(0.2);
    expect(MOOR.hot[0]).toBeGreaterThan(0);
  });
});
