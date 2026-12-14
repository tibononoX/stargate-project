// Play in 3D's far trees gathered together (src/tuner/camera/forestGroups.ts): past where their dots crowd, the trees thin out each by its own chance and
// those left stand for their neighbours, drawn as a group of their wood's trees: as many trees on the whole, every one left a real tree where it stands.
import { describe, expect, it } from 'vitest';
import { CROWN_COVERS, CROWN_SHARES } from '../src/tuner/camera/canopy.ts';
import { GROUP_LAYERS, groupCover, groupLayer, groupReach, GROUPS, GROUPS_GLSL, groupTrees, standsFor } from '../src/tuner/camera/forestGroups.ts';
import { CONIFERS, FOREST_KINDS, GROVES, type ForestKind } from '../src/tuner/camera/treePlaces.ts';

describe("the far trees' groups", () => {
  it('thin the trees out past where their dots crowd, as many trees on the whole drawn as there are', () => {
    expect(standsFor(GROUPS.from / 2)).toBe(1);
    expect(standsFor(GROUPS.from * 2)).toBeCloseTo(4, 6);
    // (A tree left stands for n: drawn as the group under n or the next, by its second chance, so many trees on the whole: n.)
    const sizes = [1, ...GROUPS.sizes];
    for (const n of [1.5, 3, 4, 7, 15, 30, 63]) {
      const i = sizes.findIndex((s) => s > n);
      const [lower, upper] = [sizes[i - 1]!, sizes[i]!];
      const p = (n - lower) / (upper - lower);
      expect(lower + p * (upper - lower)).toBeCloseTo(n, 6);
    }
    expect(GROUPS_GLSL).toContain('bool leftAt(float far, float chance)');
    expect(GROUPS_GLSL).toContain(`pow(far / ${GROUPS.from.toFixed(1)}, 2.0)`);
  });

  it("draw each wood's own trees, led by the sort of tree left standing, each its own place and kind", () => {
    const grows = () => true;
    const seen = new Set<number>();
    CROWN_COVERS.forEach((cover, c) =>
      GROUPS.sizes.forEach((n, size) => {
        for (const led of [0, 1])
          for (let v = 0; v < GROUPS.variants; v++) {
            const trees = groupTrees(c, led, size, v, grows, 3);
            expect(trees.length, cover).toBe(n);
            // (Within its picture's reach, its own cover's kinds alone.)
            for (const t of trees) {
              expect(Math.max(Math.abs(t.x), Math.abs(t.z))).toBeLessThan(groupReach(size) - 10);
              expect(Object.keys(CROWN_SHARES[cover]), cover).toContain(t.kind);
            }
            for (let view = 0; view < GROUPS.views; view++) seen.add(groupLayer(c, led, size, view, v));
          }
      }),
    );
    expect(seen.size).toBe(GROUP_LAYERS);
    // (A wood's group led by a conifer mostly firs, led by a broadleaf mostly broadleaves: its stands of firs stay firs.)
    const share = (led: number) => {
      const trees = Array.from({ length: GROUPS.variants }, (_, v) => groupTrees(CROWN_COVERS.indexOf('woods'), led, 2, v, grows, 3)).flat();
      return trees.filter((t) => CONIFERS.includes(t.kind)).length / trees.length;
    };
    expect(share(1)).toBeGreaterThan(0.45);
    expect(share(0)).toBeLessThan(0.15);
  });

  it("is drawn with its grove's cover where that grows its kind, else where its kind grows most", () => {
    const at = (g: string, k: ForestKind) => CROWN_COVERS[groupCover(GROVES.indexOf(g as (typeof GROVES)[number]), k)];
    expect(at('woods', 'oak')).toBe('woods');
    expect(at('taiga', 'spruce')).toBe('taiga');
    // (A rainforest's and a heath's trees are in the woods' grove.)
    expect(at('woods', 'giantFir')).toBe('temperate rainforest');
    expect(at('woods', 'cypress')).toBe('heath and moor');
    expect(at('jungle', 'palm')).toBe('jungle');
    expect(GROUPS_GLSL).toContain(`const int GROUP_COVER[${GROVES.length * FOREST_KINDS.length}]`);
  });
});
