// The woods' crowns seen all together (src/tuner/camera/canopy.ts; docs/land-up-close-plan/12-the-trees.md): the land painted as woods past where its trees are
// drawn one by one in their very colour and light, and every tree its season's and its world's leaves.
import { seededPlanet } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CANOPY_GLSL, coverCrowns, CROWN_COVERS, CROWN_SHARES, crownsLit, CROWN_VIEWS, crownsOf, LEAF_OF, leavesNow, SHADE, SHADE_GLSL } from '../src/tuner/camera/canopy.ts';
import { forestLooks } from '../src/tuner/camera/treeYear.ts';
import { CONIFERS as CONIFER_KINDS, FOREST_KINDS, KIND_COVERS } from '../src/tuner/camera/treePlaces.ts';
import { tonesNow } from '../src/tuner/camera/cover.ts';
import { EVERGREEN, GROVES, KINDS_BY, POOL, reachOfKind, SIZES } from '../src/tuner/camera/treePlaces.ts';
import { planet } from '../src/tuner/camera/globe.ts';
import { ROOM } from '../src/tuner/camera/treeStands.ts';
import { worldTrees } from '../src/tuner/camera/worldBlock.ts';

/** A world's leaves in a season (0 its north's summer, a quarter its autumn). */
const leaves = (seed: number, season: number) => {
  const env = seededPlanet(seed);
  return leavesNow(tonesNow(env, seed, season), tonesNow(env, seed, 0));
};
const of = (l: Float32Array, cover: (typeof GROVES)[number], south = false) => l.slice((GROVES.indexOf(cover) + (south ? GROVES.length : 0)) * 3, (GROVES.indexOf(cover) + (south ? GROVES.length : 0)) * 3 + 3);

describe('the woods seen together', () => {
  it("gives the trees their own colours on a world whose star is like the Sun, in summer, and any other world's its plants'", () => {
    // (The trial's world: 5,920 K.)
    const l = leaves(3000, 0);
    for (const v of [...of(l, 'woods'), ...l.slice(EVERGREEN * 3)]) expect(v).toBeCloseTo(1, 1);
    // (Round a red dwarf, 3,690 K: redder by far, less green, its firs too.)
    const red = leaves(8, 0);
    for (const c of [of(red, 'woods'), red.slice(EVERGREEN * 3)]) {
      expect(c[0]).toBeGreaterThan(1.2);
      expect(c[1]).toBeLessThan(0.5);
    }
    expect(LEAF_OF.woods.length).toBe(3);
  });

  it('turns the leaves of half the planet as its year goes, never a fir', () => {
    const [summer, autumn, winter] = [leaves(3000, 0), leaves(3000, 0.25), leaves(3000, 0.5)];
    expect(of(autumn, 'woods')[0]!).toBeGreaterThan(2.5 * of(summer, 'woods')[0]!);
    // (The south half a year on: in its winter in the north's summer.)
    expect([...of(summer, 'woods', true)]).toEqual([...of(winter, 'woods')]);
    expect([...of(winter, 'woods', true)]).toEqual([...of(summer, 'woods')]);
    for (const l of [autumn, winter]) expect([...l.slice(EVERGREEN * 3)]).toEqual([...summer.slice(EVERGREEN * 3)]);
    // (A jungle has no seasons.)
    expect([...of(autumn, 'jungle')]).toEqual([...of(summer, 'jungle')]);
  });

  it("reads the crowns' mean off their pictures: the firs' and the others' apart, from each height, as much of each as its woods have", () => {
    const [frames, px] = [4, 2];
    const side = frames * px;
    const picture = (c: readonly number[]) => {
      const p = new Uint8Array(side * side * 4);
      // (Half its picture is the tree's: its colour kept times its cover.)
      for (let i = 0; i < side * side; i++) if (i % 2) p.set(c, 4 * i);
      return p;
    };
    const fir = POOL.map(({ name }) => name === 'spruce');
    const oak = POOL.map(({ name }) => name === 'oak');
    // (An oak lighter than the beeches and the birches; each face turned a little up the picture; three quarters of its light left.)
    const c = crownsOf(
      POOL.map((_, i) => picture(fir[i] ? [26, 51, 26, 255] : oak[i] ? [102, 153, 51, 255] : [51, 102, 51, 255])),
      POOL.map(() => picture([128, 166, 128, Math.round(255 * (0.25 + 0.75 * 0.75))])),
      POOL.map(() => 5),
      frames,
      px,
      (_, j) => j / (frames - 1),
    );
    for (let v = 0; v < CROWN_VIEWS; v++) {
      expect([...c.tones.slice(4 * v, 4 * v + 4)].map((n) => +n.toFixed(2))).toEqual([0.1, 0.2, 0.1, 0.75]);
      const other = c.tones.slice(4 * (CROWN_VIEWS + v), 4 * (CROWN_VIEWS + v) + 3);
      expect(other[0]).toBeCloseTo(0.4 * KINDS_BY.oaks + 0.2 * (1 - KINDS_BY.oaks), 2);
      expect(other[1]).toBeCloseTo(0.6 * KINDS_BY.oaks + 0.4 * (1 - KINDS_BY.oaks), 2);
      const [up, back] = c.ways.slice(2 * v, 2 * v + 2);
      expect(up).toBeCloseTo(0.3, 2);
      expect(Math.hypot(up!, back!)).toBeCloseTo(1, 2);
    }
  });

  it("shades a wood as its trees shade one another: the fitted law is what they add up to, the sun low or high, seen from anywhere", () => {
    // (A crown 9 m deep, half as wide; light goes as far as the first tree in the way: never nearer than `least`, `apart` on the whole.)
    const deep = 4.5;
    const open = (z: number, t: number) => (z < SHADE.least * t ? 1 : Math.exp(-(z - SHADE.least * t) / (t * (SHADE.apart - SHADE.least))));
    const exact = (sun: number, eye: number) => {
      const [up, flat] = [eye / Math.hypot(1, eye), 1 / Math.hypot(1, eye)];
      let [lit, all] = [0, 0];
      for (let z = 0.02; z < 2 * deep; z += 0.04) {
        const w = (flat * 2 * Math.sqrt(z * (2 * deep - z)) + up * Math.PI * Math.max(0, deep - z)) * open(z, eye);
        lit += w * open(z, sun);
        all += w;
      }
      return lit / all;
    };
    let [sum, n] = [0, 0];
    for (const sun of [0.05, 0.1, 0.18, 0.3, 0.5, 0.8, 1.2, 2, 4])
      for (const eye of [0.05, 0.1, 0.2, 0.36, 0.6, 1, 1.7, 3, 8]) {
        const off = Math.abs(crownsLit(sun, eye) - exact(sun, eye));
        expect(off, `sun ${sun}, eye ${eye}`).toBeLessThan(0.2);
        [sum, n] = [sum + off, n + 1];
      }
    expect(sum / n).toBeLessThan(0.05);
    // (As far apart as its trees stand: none nearer than so much of the wider crown; 163 a hectare, crowns some 8 m wide.)
    const size = SIZES[0] + SIZES[1] / 2;
    expect(SHADE.least).toBeLessThan(ROOM.most * 2 * reachOfKind(0) * size * 2);
    expect(SHADE.apart).toBeCloseTo(1 / (0.0163 * 8), 0);
    for (const v of Object.values(SHADE)) expect(SHADE_GLSL, String(v)).toContain(String(v));
  });

  it("paints each wooded cover's own trees past where they are drawn, their tints and flowers now (terrain rule 9)", () => {
    // (Each cover's trees, as often as they stand there, all of them its own.)
    for (const cover of CROWN_COVERS) {
      const shares = Object.entries(CROWN_SHARES[cover]) as [keyof typeof KIND_COVERS, number][];
      expect(shares.reduce((a, [, v]) => a + v, 0), cover).toBeCloseTo(1, 2);
      for (const [kind] of shares) expect(KIND_COVERS[kind], `${kind} in ${cover}`).toContain(cover);
    }
    // (Each kind its own colour, a third of its picture covered, each a crown of the same size: a cover's broadleaves their mean by their shares.)
    const kinds = new Float32Array(FOREST_KINDS.length * CROWN_VIEWS * 4);
    FOREST_KINDS.forEach((_, k) => { for (let v = 0; v < CROWN_VIEWS; v++) kinds.set([0.1 + 0.01 * k, 0.3, 0.1, 0.75], (k * CROWN_VIEWS + v) * 4); });
    const crowns = { tones: new Float32Array(8 * CROWN_VIEWS).fill(0.2), ways: new Float32Array(4 * CROWN_VIEWS), kinds, areas: new Float32Array(FOREST_KINDS.length).fill(1) };
    planet();
    const trees = worldTrees()!, summer = forestLooks(0.25, trees);
    const c = coverCrowns(crowns, [summer, summer]);
    const at = (cover: number, g: number) => (((0 * CROWN_COVERS.length + cover) * 2 + g) * CROWN_VIEWS) * 4;
    const ci = CROWN_COVERS.indexOf('mediterranean');
    const broad = (Object.entries(CROWN_SHARES.mediterranean) as [string, number][]).filter(([n]) => !(CONIFER_KINDS as readonly string[]).includes(n));
    const tintOf = (n: string) => ((s) => (s.toneA[0]! + s.toneB[0]!) / 2)(summer[n as keyof typeof summer]);
    // (Their light's mean, their squares': docs/DETAIL_PLAN.md phase 3.)
    const want = Math.sqrt(broad.reduce((a, [n, v]) => a + v * ((0.1 + 0.01 * FOREST_KINDS.indexOf(n as never)) * tintOf(n)) ** 2, 0) / broad.reduce((a, [, v]) => a + v, 0));
    expect(c.tones[at(ci, 0)]).toBeCloseTo(want, 4);
    // (Its conifers' share: a cypress in a mediterranean (its stone pines' needles its canopy's, treePlaces.ts CONIFERS), a jungle none.)
    expect(c.firs[ci]).toBeCloseTo(CROWN_SHARES.mediterranean.cypress, 2);
    expect(c.firs[CROWN_COVERS.indexOf('jungle')]).toBe(0);
    // (A heath's hawthorns in flower in spring, their flowers over its crowns; none in summer.)
    const spring = forestLooks(0.03, trees);
    const heath = CROWN_COVERS.indexOf('heath and moor');
    expect(coverCrowns(crowns, [spring, spring]).blooms[heath * 4 + 3]).toBeGreaterThan(0.1);
    expect(c.blooms[heath * 4 + 3]).toBe(0);
    for (const u of ['u_coverCrowns', 'u_coverBlooms', 'u_coverFirs']) expect(CANOPY_GLSL).toContain(u);
  });

  it("tells the land's shader the trees' own numbers", () => {
    expect(CANOPY_GLSL).toContain(`uniform vec4 u_crowns[${2 * CROWN_VIEWS}]`);
  });
});
