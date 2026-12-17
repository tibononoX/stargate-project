// The trees of a world of Play in 3D, a species of its own in each place its forest has (src/tuner/camera/worldTrees.ts; docs/seeded-trees-plan/09-into-the-game.md), and how the page keeps
// them: their wood's surface made simpler (src/tuner/trees/fold.ts), their corners packed (packed.ts).
import { planetBody, seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { edgeOf } from '../src/tuner/camera/climate.ts';
import { formsOf } from '../src/tuner/camera/forms.ts';
import { globeSteps } from '../src/tuner/camera/globeMap.ts';
import { worldNumbers } from '../src/tuner/camera/worldBlock.ts';
import { FOREST_KINDS, reachOfKind } from '../src/tuner/camera/treePlaces.ts';
import { HAND_MADE, placeOf, treesOf, type WorldTrees } from '../src/tuner/camera/worldTrees.ts';
import { GROWN, HALF, YOUNG } from '../src/tuner/trees/ageing.ts';
import { Folder } from '../src/tuner/trees/fold.ts';
import { MAT, STRIDE } from '../src/tuner/trees/make.ts';
import { CORNER, half, packed, unpacked } from '../src/tuner/trees/packed.ts';
import { GROWN_SOURCES } from '../src/tuner/trees/glTrees.ts';
import { makeGrown } from '../src/tuner/trees/species.ts';

const worlds = new Map<number, WorldTrees>();
/** A world's trees, worked out once. */
function of(seed: number): WorldTrees {
  let w = worlds.get(seed);
  if (!w) {
    const env = seededPlanet(seed), system = starSystem(env, seed), body = planetBody(env, seed);
    worlds.set(seed, (w = treesOf(globeSteps(env, seed, body, system.star.age).map, formsOf(seed).bits, seed, env, system, body)));
  }
  return w;
}

describe("a world's trees", () => {
  it('are species of its own, one in each place its land has, another world\'s others, the same at each visit', { timeout: 120_000 }, () => {
    const [a, b] = [of(3000), of(71)];
    worlds.delete(3000);
    const again = of(3000);
    expect(Object.fromEntries(Object.entries(again.species).map(([k, s]) => [k, s.seed]))).toEqual(Object.fromEntries(Object.entries(a.species).map(([k, s]) => [k, s.seed])));
    expect(Object.keys(a.species).length).toBeGreaterThan(15);
    expect(Object.keys(b.species).length).toBeGreaterThan(8);
    for (const k of Object.keys(a.species) as (keyof typeof a.species)[]) if (b.species[k]) expect(b.species[k]!.seed, k).not.toBe(a.species[k]!.seed);
    for (const w of [a, b]) {
      // (So many at the most: the rarest kinds share another's.)
      expect(new Set(Object.values(w.species)).size).toBeLessThanOrEqual(20);
      expect(Object.values(w.shares).reduce((s, v) => s + v, 0)).toBeCloseTo(1, 1);
      // (None of its common trees red all year.)
      for (const [k, s] of Object.entries(w.species)) if (w.shares[k as keyof typeof w.shares]! > 0.02) expect(s.colours.guise, k).not.toBe('red');
    }
  });
  it('have what their place asks: a spire of its cold, a flat crown of its savanna, stilts of its mangrove, a trunk that holds water of its driest', () => {
    const { species: s } = of(3000);
    expect(s.spruce!.build.as).toBe('spire');
    expect(s.palm!.build.as).toBe('plume');
    expect(s.giant!.genes.tall).toBeGreaterThan(1.2 * s.canopyTree!.genes.tall);
    expect(s.dwarfPine!.genes.tall).toBeLessThan(0.5 * s.pine!.genes.tall);
    for (const k of HAND_MADE) expect((s as Record<string, unknown>)[k]).toBeUndefined();
    expect((s as Record<string, unknown>).snag).toBeUndefined();
  });
  it('take the room their crowns have, where the rule stands them on the processor and on the card', () => {
    const w = of(3000), { treeOwn_, treeElders_ } = worldNumbers() as unknown as Record<string, number[]>;
    expect(treeOwn_!.length).toBe(4 * FOREST_KINDS.length);
    expect(treeElders_!.length).toBe(2 * FOREST_KINDS.length);
    for (const [k, s] of Object.entries(w.species)) {
      const at = FOREST_KINDS.indexOf(k as (typeof FOREST_KINDS)[number]);
      expect(w.reach[at], k).toBeGreaterThan(0.4 * s.genes.wide);
      expect(w.foot[at], k).toBeGreaterThan(0.02);
      expect(w.dead[at], k).toBeGreaterThan(0);
    }
    FOREST_KINDS.forEach((_, k) => expect(treeOwn_![4 * k]).toBeCloseTo(reachOfKind(k), 5));
  });
  it("reads a place's year off what the map keeps of it", () => {
    const even = placeOf(10, 8, 1, 0.14, 1, 0.3), summer = placeOf(10, 8, 1, 0.28, 0.1, 0.3), winter = placeOf(10, 8, 1, 0, 0.1, 0.3);
    expect(even.warmth).toEqual([18, 10, 2, 10]);
    expect(even.rain.every((r) => Math.abs(r - 1) < 1e-9)).toBe(true);
    expect(summer.rain[0]).toBeGreaterThan(5 * summer.rain[2]);
    expect(winter.rain[2]).toBeGreaterThan(5 * winter.rain[0]);
    for (const p of [even, summer, winter]) expect(p.rain.reduce((s, r) => s + r, 0) / 4).toBeCloseTo(1, 6);
    expect(even.drying).toBeCloseTo(2 * edgeOf(10, 0.14), 6);
  });
});

describe('how the page keeps them', () => {
  it('folds a surface to what is asked, its shape kept: a ball stays a ball, whole', () => {
    // (A ball of 2 m, its corners in rings.)
    const [R, N] = [24, 48], verts: number[] = [0, 1, 0], tris: number[] = [];
    for (let i = 1; i < R; i++) for (let j = 0; j < N; j++) verts.push(Math.sin((Math.PI * i) / R) * Math.cos((2 * Math.PI * j) / N), Math.cos((Math.PI * i) / R), Math.sin((Math.PI * i) / R) * Math.sin((2 * Math.PI * j) / N));
    verts.push(0, -1, 0);
    const at = (i: number, j: number) => 1 + (i - 1) * N + (j % N), last = verts.length / 3 - 1;
    for (let j = 0; j < N; j++) {
      tris.push(0, at(1, j + 1), at(1, j), last, at(R - 1, j), at(R - 1, j + 1));
      for (let i = 1; i < R - 1; i++) tris.push(at(i, j), at(i, j + 1), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j));
    }
    const f = new Folder(Float64Array.from(verts), tris, () => 1), was = f.left;
    expect(was).toBe(tris.length / 3);
    f.down(0.02, 1e9);
    const near = f.now();
    f.down(0.2, 120);
    const far = f.now();
    for (const [s, off] of [[near, 0.03], [far, 0.3]] as const) {
      for (let k = 0; k < s.verts.length; k += 3) expect(Math.abs(Math.hypot(s.verts[k]!, s.verts[k + 1]!, s.verts[k + 2]!) - 1)).toBeLessThan(off);
      // (Closed still: each edge of two triangles.)
      const edges = new Map<string, number>();
      for (let k = 0; k < s.tris.length; k += 3) for (const [a, b] of [[0, 1], [1, 2], [2, 0]]) edges.set([s.tris[k + a!]!, s.tris[k + b!]!].sort((x, y) => x - y).join(), (edges.get([s.tris[k + a!]!, s.tris[k + b!]!].sort((x, y) => x - y).join()) ?? 0) + 1);
      expect([...edges.values()].every((n) => n === 2)).toBe(true);
    }
    expect(near.tris.length).toBeLessThan(tris.length * 0.7);
    expect(far.tris.length / 3).toBeLessThanOrEqual(124);
  });
  it('packs a tree in under half its room, each corner where it was', { timeout: 60_000 }, () => {
    const own = of(3000).species.canopyTree!;
    for (const age of [YOUNG, HALF]) {
      const { tree } = makeGrown(own, 0, age), p = packed(tree);
      for (const l of ['full', 'mid'] as const) {
        const [data, level] = [tree[l], p[l]], ints = new Int16Array(level.corners), bytes = new Int8Array(level.corners);
        expect(level.index.length).toBe(data.length / STRIDE);
        expect(level.corners.byteLength + level.index.byteLength).toBeLessThan(0.5 * data.byteLength);
        for (let c = 0; c < level.index.length; c += 7) {
          const at = level.index[c]! * CORNER;
          for (let k = 0; k < 3; k++) {
            expect(Math.abs((ints[at / 2 + k]! / 32767) * p.fit[3] + p.fit[k]! - data[c * STRIDE + k]!)).toBeLessThan(1e-3);
            expect(Math.abs(bytes[at + 8 + k]! / 127 - data[c * STRIDE + 3 + k]!)).toBeLessThan(0.02);
          }
          expect(bytes[at + 11]).toBe(Math.round(data[c * STRIDE + 9]!));
        }
        // (Its twigs last.)
        for (let c = level.twigs; c < level.index.length; c++) expect(Math.round(data[c * STRIDE + 9]!)).toBe(MAT.twig);
      }
    }
    expect([half(0), half(1), half(-2)]).toEqual([0, 0x3c00, 0xc000]);
  });
  it("reads them in any of the trees' vertex shaders", () => {
    const vs = unpacked(GROWN_SOURCES()[0]);
    expect(vs).toContain('uniform vec4 u_fit;');
    expect(vs).toContain('#define a_at (p_at.xyz * u_fit.w + u_fit.xyz)');
    expect(() => unpacked('void main() {}')).toThrow();
  });
});
