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
    const { FOREST_KINDS, jungleOf, JUNGLE_BY, MILD, TROPICAL } = await import('../src/tuner/camera/treePlaces.ts');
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
    expect(FOREST_KINDS.slice(TROPICAL, MILD)).toEqual(['canopyTree', 'giant', 'palm', 'treeFern', 'mossyTree', 'bamboo', 'giantRosette']);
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

describe('the mild coasts (phase 7)', () => {
  it('makes woods whose winters stay over 4 °C evergreen forest, on foot, on the maps and on the card alike', async () => {
    const { COVER_GLSL, COVERS, coverClimate, coverWeights, EVERGREEN_WOODS, N_COVERS } = await import('../src/tuner/camera/cover.ts');
    // (Its summer, its rain, half its year's swing: a wet wood's, its winter at summer - 2 × half.)
    const top = (summer: number, half: number) => COVERS[coverWeights(coverClimate(summer, 1.4, half, 0.1, 0.3, 0), 0, 0, new Float32Array(N_COVERS), undefined, 300).indexOf(1)];
    expect(EVERGREEN_WOODS.winter).toBe(4);
    expect(top(22, 8)).toBe('evergreen forest');
    expect(top(22, 10)).toBe('woods');
    expect(top(30, 5)).not.toBe('evergreen forest');
    expect(COVER_GLSL).toContain(`(winter - ${EVERGREEN_WOODS.winter.toFixed(1)})`);
  });

  it('stands gums on its dry side, fewer, laurels on its wet side, tree ferns in its wet gullies; no conifer, its own leaves green all year', async () => {
    const { evergreenOf, FOREST_KINDS, GROVE_BITS, GROVES, KIND_COVERS, leavesOf, LEAVES_AT, POOL, POOL_BITS } = await import('../src/tuner/camera/treePlaces.ts');
    const { EVERGREEN_BY, gumsBy, tonesNow, COVERS, TONES_EACH } = await import('../src/tuner/camera/cover.ts');
    const { seededPlanet } = await import('@stargate/shared');
    const name = (k: number) => FOREST_KINDS[k];
    expect(name(evergreenOf(0.5, EVERGREEN_BY.dry[0] - 0.1, 0))).toBe('gum');
    expect(name(evergreenOf(0.5, EVERGREEN_BY.dry[1] + 0.5, 0))).toBe('laurel');
    expect(name(evergreenOf(0.1, EVERGREEN_BY.dry[1] + 0.5, 1))).toBe('treeFern');
    expect(name(evergreenOf(0.1, EVERGREEN_BY.dry[1] + 0.5, 0))).toBe('laurel');
    expect([gumsBy(1.9), gumsBy(4)]).toEqual([1, 0]);
    expect(EVERGREEN_BY.sparse).toBe(0.5);
    expect(KIND_COVERS.laurel).toContain('evergreen forest');
    expect(KIND_COVERS.gum).toEqual(['evergreen forest']);
    expect(KIND_COVERS.treeFern).toContain('evergreen forest');
    // (Its own leaves, a grove of its own, told by GROVE_BITS: a tree's numbers keep which, and in which half of the planet.)
    expect(GROVES.length).toBeLessThanOrEqual(2 ** GROVE_BITS);
    const laurel = POOL.findIndex((t) => t.name === 'laurel');
    const at = GROVES.indexOf('evergreen forest');
    expect(leavesOf(laurel << (32 - POOL_BITS), (at | (1 << GROVE_BITS)) << 24)).toBe(at + GROVES.length);
    expect(leavesOf(laurel << (32 - POOL_BITS), at << 24)).toBe(at);
    expect(LEAVES_AT + GROVE_BITS + 1).toBeLessThanOrEqual(32);
    // (Its canopy the same all year, darker than the woods' in their summer.)
    const env = seededPlanet(3000);
    const canopy = (cover: string, season: number) => Array.from(tonesNow(env, 3000, season).slice((COVERS.indexOf(cover as never) * TONES_EACH + 1) * 3, (COVERS.indexOf(cover as never) * TONES_EACH + 1) * 3 + 3));
    expect(canopy('evergreen forest', 0.5)).toEqual(canopy('evergreen forest', 0));
    const sum = (c: number[]) => c.reduce((s, v) => s + v, 0);
    expect(sum(canopy('evergreen forest', 0))).toBeLessThan(0.9 * sum(canopy('woods', 0)));
  });

  it('lays ferns under its laurels, bracken and tussocks among its gums', async () => {
    const { keptAt, ofCover } = await import('../src/tuner/camera/thingPlaces.ts');
    const { EVERGREEN_BY } = await import('../src/tuner/camera/cover.ts');
    expect(ofCover('bush', 'evergreen forest', 0.2)).toBe('bracken');
    expect(ofCover('bush', 'evergreen forest', 0.8)).toBe('bush');
    expect(ofCover('tuft', 'evergreen forest', 0.2)).toBe('tussock');
    const at = (wets: number) => ({ wooded: 0.5, trees: 0.8, grows: 1, steep: 0, big: 0, cover: 'evergreen forest' as const, summer: 20, rock: 0, wets });
    const [dry, wet] = [at(EVERGREEN_BY.dry[0] - 0.1), at(EVERGREEN_BY.dry[1] + 0.5)];
    expect(keptAt('bracken', [0, 1, 0], dry)).toBeGreaterThan(0.2);
    expect(keptAt('bracken', [0, 1, 0], wet)).toBe(0);
    expect(keptAt('tussock', [0, 1, 0], dry)).toBeGreaterThan(0.5);
    expect(keptAt('fern', [0, 1, 0], dry)).toBe(0);
    expect(keptAt('fern', [0, 1, 0], wet)).toBeGreaterThan(0.5);
    expect(keptAt('bracken', [0, 1, 0], { ...dry, cover: 'woods' })).toBe(0);
  });

  it('makes dry summers and mild wet winters the mediterranean, woods and open land alike, but a desert, a dry steppe, a hard winter or the tropics', async () => {
    const { COVER_GLSL, COVERS, coverClimate, coverWeights, MEDITERRANEAN, N_COVERS } = await import('../src/tuner/camera/cover.ts');
    // (Its summer, its rain, half its year's swing, its rain's season: climate.ts seasonTerm, 0 all of it in winter, 0.14 half.)
    const top = (summer: number, rain: number, half: number, term: number) => COVERS[coverWeights(coverClimate(summer, rain, half, term, 0.3, 0), 0, 0, new Float32Array(N_COVERS), undefined, 300).indexOf(1)];
    expect(top(24, 0.6, 8, 0)).toBe('mediterranean');
    expect(top(24, 1.4, 8, 0)).toBe('mediterranean');
    expect(top(24, 0.6, 8, 0.14)).not.toBe('mediterranean');
    expect(top(24, 0.08, 8, 0)).toBe('desert');
    expect(top(24, 0.6, 16, 0)).not.toBe('mediterranean');
    expect(top(12, 0.6, 4, 0)).not.toBe('mediterranean');
    expect(MEDITERRANEAN.term).toBeCloseTo(0.07, 3);
    expect(COVER_GLSL).toContain('float term, float belts');
  });

  it('stands stone pines by the sea, olives on its slopes, holm oaks in its valleys, a cypress here and there; its year green in winter, straw in summer', async () => {
    const { FOREST_KINDS, GROVES, KIND_COVERS, mediterraneanOf, MED_BY } = await import('../src/tuner/camera/treePlaces.ts');
    const { CHANGING, COVERS, tonesNow, TONES_EACH } = await import('../src/tuner/camera/cover.ts');
    const { seededPlanet } = await import('@stargate/shared');
    const name = (k: number, floor: number, ridge: number, above: number) => FOREST_KINDS[mediterraneanOf(k, floor, ridge, above)];
    expect(name(0.05, 0, 0, 500)).toBe('cypress');
    expect(name(0.5, 0, 0, 20)).toBe('stonePine');
    expect(name(0.5, 0, 1, 1000)).toBe('olive');
    expect(name(0.5, 1, 0, 1000)).toBe('laurel');
    expect(MED_BY.cypress).toBeCloseTo(0.1, 5);
    for (const k of ['olive', 'stonePine'] as const) expect(KIND_COVERS[k]).toEqual(['mediterranean']);
    expect(KIND_COVERS.cypress).toContain('mediterranean');
    expect(KIND_COVERS.laurel).toContain('mediterranean');
    expect(GROVES).toContain('mediterranean');
    expect(CHANGING).not.toContain('mediterranean');
    const env = seededPlanet(3000);
    const plants = (season: number) => Array.from(tonesNow(env, 3000, season).slice(COVERS.indexOf('mediterranean') * TONES_EACH * 3, COVERS.indexOf('mediterranean') * TONES_EACH * 3 + 3));
    // (Straw in summer: redder over its green than in winter.)
    const [summer, winter] = [plants(0), plants(0.5)];
    expect(summer[0]! / summer[1]!).toBeGreaterThan(winter[0]! / winter[1]! + 0.05);
  });

  it('grows maquis and cistus, lavender, thyme and tussocks between its stones', async () => {
    const { keptAt, ofCover, IN_PLACE } = await import('../src/tuner/camera/thingPlaces.ts');
    expect(ofCover('bush', 'mediterranean', 0.1)).toBe('greyShrub');
    expect(ofCover('bush', 'mediterranean', 0.8)).toBe('bush');
    expect(ofCover('tuft', 'mediterranean', 0.1)).toBe('heather');
    expect(ofCover('tuft', 'mediterranean', 0.45)).toBe('tussock');
    expect(ofCover('tuft', 'mediterranean', 0.9)).toBe('tuft');
    const at = (cover: 'mediterranean' | 'meadows') => ({ wooded: 0.2, trees: 0.35, grows: 1, steep: 0, big: 0, cover, summer: 24, rock: 0, wets: 1 });
    expect(keptAt('heather', [0, 1, 0], at('mediterranean'))).toBeGreaterThan(0.5);
    expect(keptAt('heather', [0, 1, 0], at('meadows'))).toBe(0);
    expect(keptAt('greyShrub', [0, 1, 0], at('mediterranean'))).toBeGreaterThan(0.5);
    expect(keptAt('bush', [0, 1, 0], at('mediterranean'))).toBeCloseTo(IN_PLACE.maquis * keptAt('bush', [0, 1, 0], at('meadows')), 5);
  });

  it("makes half of mild, wet, windy woods' ground heath and moor, in patches by the choosing field, purple at summer's end, brown in winter", async () => {
    const { COVERS, coverClimate, coverWeights, HEATH, N_COVERS, tonesNow, TONES_EACH } = await import('../src/tuner/camera/cover.ts');
    const { seededPlanet } = await import('@stargate/shared');
    // (A wet place, its year's swing so much either way.)
    const top = (summer: number, half: number, field: number) => COVERS[coverWeights(coverClimate(summer, 2, half, 0.14, 0.3, 0), field, 0, new Float32Array(N_COVERS), undefined, 300).indexOf(1)];
    expect(top(14, 5, 0.3)).toBe('heath and moor');
    expect(top(14, 5, -0.3)).not.toBe('heath and moor');
    expect(top(19, 5, 0.3)).not.toBe('heath and moor');
    expect(top(14, 11, 0.3)).not.toBe('heath and moor');
    expect(HEATH.summer).toBe(16.5);
    const env = seededPlanet(3000);
    const plants = (season: number) => Array.from(tonesNow(env, 3000, season).slice(COVERS.indexOf('heath and moor') * TONES_EACH * 3, COVERS.indexOf('heath and moor') * TONES_EACH * 3 + 3));
    const [summer, autumn] = [plants(0), plants(0.25)];
    expect(autumn[2]! / autumn[1]!).toBeGreaterThan(summer[2]! / summer[1]! + 0.1);
  });

  it('stands a few young trees in its gullies, hawthorns, birches and junipers, small; heather, gorse and bracken on it', async () => {
    const { FOREST_KINDS, HEATH_BY, heathOf, KIND_COVERS, CONIFERS } = await import('../src/tuner/camera/treePlaces.ts');
    const { keptAt, ofCover } = await import('../src/tuner/camera/thingPlaces.ts');
    expect([0.1, 0.5, 0.9].map((k) => FOREST_KINDS[heathOf(k)])).toEqual(['blossom', 'birch', 'cypress']);
    expect(HEATH_BY.size).toBeLessThan(0.7);
    for (const k of ['blossom', 'birch', 'cypress'] as const) expect(KIND_COVERS[k]).toContain('heath and moor');
    expect(CONIFERS).toContain('cypress');
    expect(ofCover('tuft', 'heath and moor', 0.3)).toBe('heather');
    expect(ofCover('bush', 'heath and moor', 0.2)).toBe('gorse');
    expect(ofCover('bush', 'heath and moor', 0.6)).toBe('bracken');
    const at = { wooded: 0, trees: 0, grows: 1, steep: 0, big: 0, cover: 'heath and moor' as const, summer: 14, rock: 0, wets: 3 };
    for (const k of ['heather', 'gorse', 'bracken'] as const) expect(keptAt(k, [0, 1, 0], at), k).toBeGreaterThan(0.3);
    expect(keptAt('gorse', [0, 1, 0], { ...at, cover: 'woods' })).toBe(0);
  });

  it('makes very wet, cool woods temperate rainforest, and mild ones with dry summers, before the mediterranean', async () => {
    const { COVERS, coverClimate, coverWeights, N_COVERS, RAINFOREST } = await import('../src/tuner/camera/cover.ts');
    const top = (summer: number, rain: number, half: number, term: number) => COVERS[coverWeights(coverClimate(summer, rain, half, term, 0.3, 0), -0.3, 0, new Float32Array(N_COVERS), undefined, 300).indexOf(1)];
    expect(top(18, 2.5, 6, 0.14)).toBe('temperate rainforest');
    expect(top(18, 1.0, 6, 0.14)).not.toBe('temperate rainforest');
    expect(top(26, 2.5, 6, 0.14)).not.toBe('temperate rainforest');
    // (The Pacific's north-west: dry summers, a mild year, over 0.8 m.)
    expect(top(18, 1.2, 8, 0)).toBe('temperate rainforest');
    expect(top(24, 0.6, 8, 0)).toBe('mediterranean');
    expect(RAINFOREST.rain).toBe(1.5);
  });

  it('stands giant firs over young hemlocks, a mossy maple now and then; ferns to the waist', async () => {
    const { FOREST_KINDS, KIND_COVERS, rainforestOf, CONIFERS } = await import('../src/tuner/camera/treePlaces.ts');
    const { ofCover } = await import('../src/tuner/camera/thingPlaces.ts');
    expect([0.2, 0.6, 0.95].map((k) => FOREST_KINDS[rainforestOf(k)])).toEqual(['giantFir', 'spruce', 'mossMaple']);
    expect(KIND_COVERS.giantFir).toEqual(['temperate rainforest']);
    expect(KIND_COVERS.spruce).toContain('temperate rainforest');
    expect(CONIFERS).toContain('giantFir');
    expect(ofCover('tuft', 'temperate rainforest', 0.3)).toBe('fern');
  });
});
