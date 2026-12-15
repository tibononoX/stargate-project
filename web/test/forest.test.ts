// Play in 3D's forest (src/tuner/camera/forest.ts): which trees there are, how far their crowns reach, and each drawn at the level its size on the screen asks
// for. Where they stand: treePlaces.test.ts.
import { describe, expect, it } from 'vitest';
import { Forest, GROUP_PAGES, LAYERS, NEAR_LAYERS, picturesMb } from '../src/tuner/camera/forest.ts';
import { CROWN, FOREST_KINDS, GROVE_BITS, LEAVES_AT, nameOf, POOL, POOL_BITS, SIZES, TRUNK } from '../src/tuner/camera/treePlaces.ts';
import { FADE_OVER, LEVEL_AT, levelsAt } from '../src/tuner/trees/glTrees.ts';
import { STRIDE, VARIANTS } from '../src/tuner/trees/make.ts';
import { makeKind } from '../src/tuner/trees/kinds.ts';
import { readFileSync } from 'node:fs';
import { forestLooks, kindYears, YEAR_PIXEL_GLSL } from '../src/tuner/camera/treeYear.ts';

// (Its line ends as they are written, though a checkout on Windows ends them in two characters.)
const source = (f: string) => readFileSync(new URL(`../src/tuner/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

describe('the forest', () => {
  it('has every tree in each of its shapes, told by a number', () => {
    expect(POOL.length).toBe(FOREST_KINDS.length * VARIANTS);
    expect(POOL.map((_, i) => nameOf(i))).toEqual(FOREST_KINDS.flatMap((n) => Array.from({ length: VARIANTS }, () => n)));
    // (Room for each in a tree's numbers, its second's last bits and what its maker writes, and for its pictures among the far trees': treePlaces.ts POOL_BITS.)
    expect(POOL.length).toBeLessThanOrEqual(Math.min(1 << POOL_BITS, LAYERS));
    expect(16 + 7 + POOL_BITS).toBe(32);
    expect(LEAVES_AT + GROVE_BITS + 1).toBeLessThanOrEqual(32);
    // (A baobab's trunk is fat, a column cactus all trunk.)
    for (const name of FOREST_KINDS) expect(TRUNK[name], name).toBeLessThan(CROWN[name] * (name === 'columnCactus' ? 0.5 : name === 'baobab' || name === 'giant' || name === 'giantRosette' || name === 'giantFir' ? 0.2 : 1 / 8));
  });

  it("keeps every tree's far pictures, the full ones only for the trees near the eye: 336 MB on world 3000 for its 75 and the groups, 472 in full (phase 7)", () => {
    expect(picturesMb(1, true)).toBeCloseTo(6.29, 1);
    expect(picturesMb(75, true)).toBeCloseTo(472, -1);
    // (And the far trees' groups' pictures, in their own layers: forestGroups.ts.)
    expect(GROUP_PAGES).toBeLessThanOrEqual(12);
    expect(picturesMb(75)).toBeLessThan(340);
    expect(NEAR_LAYERS).toBeLessThan(POOL.length);
  });

  it("keeps each kind's year at every distance: its flowers, its fruit, its leaves fallen and its own tint on its impostors and its dots as on its models (terrain rule 9)", () => {
    // (Each kind's flowers and fruit now, its north's then its south's, as its models have them.)
    const [north, south] = [forestLooks(0.03), forestLooks(0.53)];
    const years = kindYears(north, south);
    FOREST_KINDS.forEach((name, i) => {
      expect(Array.from(years.subarray(i * 16, i * 16 + 8)).map((v) => +v.toFixed(5)), name).toEqual([...north[name].bloom, ...north[name].fruit].map((v) => +v.toFixed(5)));
      expect(Array.from(years.subarray(i * 16 + 8, i * 16 + 16)).map((v) => +v.toFixed(5)), name).toEqual([...south[name].bloom, ...south[name].fruit].map((v) => +v.toFixed(5)));
    });
    expect(north.blossom.bloom[3]).toBeGreaterThan(0.5);
    // (A leaf's pixel by its own number: a fruit first, then a flower, then a leaf while it has them, as the models' yearOf.)
    const models = source('trees/glTrees.ts');
    expect(models).toContain('if (k < u_fruit.a) return 2;\n  if (k < u_fruit.a + u_bloom.a) return 1;');
    expect(YEAR_PIXEL_GLSL).toContain('if (k < fruit.a) return 2;\n  if (k < fruit.a + bloom.a) return 1;\n  return k < leaves ? 0 : -1;');
    // (Both the impostors' and the dots' pixels go through it, their leaves' colour their own kind's tint.)
    const forest = source('camera/forest.ts');
    expect(forest.match(/yearPixel\(/g)?.length).toBe(2);
    // (Far off, their mean and not each a pixel alone: white specks over the far crowns, the owner's video, 2026-12-15; its stems in their crown's shade.)
    expect(forest.match(/yearMean\(/g)?.length).toBe(2);
    expect(forest.match(/STEM_AO/g)?.length).toBe(2);
    expect(forest).toContain('in30(leaf * look_.rgb)');
  });

  it("knows how far its trees' crowns reach (the flora's, their grown age's measured)", { timeout: 60_000 }, () => {
    for (const name of FOREST_KINDS) {
      const t = makeKind(name, 1);
      let reach = 0;
      for (let i = 0; i < t.full.length; i += STRIDE) reach = Math.max(reach, Math.hypot(t.full[i]!, t.full[i + 2]!));
      // (A giant's room is its trunk's, its crown over the roof's: treePlaces.ts CROWN.)
      if (name === 'giant' || name === 'giantFir') continue;
      expect(CROWN[name] / reach).toBeGreaterThan(0.75);
      expect(CROWN[name] / reach).toBeLessThan(1.05);
    }
  });

  it("draws a tree at its level by its size on the screen: twice as far on a screen twice as fine, through a glass, or a tree twice as big", () => {
    /** The farthest a tree so big is drawn in full, in a view of so many pixels a metre a metre away, m. */
    const fullTo = (focal: number, size: number) => {
      let far = 0;
      for (let off = 1; off < 400; off += 0.1) if (levelsAt((off * Forest.zoomOf(focal)) / size)[0]!.level === 'full') far = off;
      return far;
    };
    expect(fullTo(900, 1)).toBeCloseTo(LEVEL_AT.full + FADE_OVER.full / 2, 0);
    expect(fullTo(1800, 1) / fullTo(900, 1)).toBeCloseTo(2, 1);
    expect(fullTo(900, 0.5) / fullTo(900, 1)).toBeCloseTo(0.5, 1);
    // (The levels never leave a tree out, nor thin one: each pixel of it is one level's.)
    for (let seen = 1; seen < 200; seen += 0.37) {
      const levels = levelsAt(seen);
      expect(levels[0]!.shown[1]).toBe(1);
      if (levels[1]) expect(levels[1].shown).toEqual([0, levels[0]!.shown[0]]);
      else expect(levels[0]!.shown[0]).toBe(0);
    }
    expect(SIZES[0] + SIZES[1]).toBeCloseTo(1.2, 9);
  });
});
