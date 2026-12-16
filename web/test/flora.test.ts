// The flora's trees (src/tuner/trees/kinds.ts, docs/FLORA.md): each kind in three ages at its real height, within its triangles, through its year;
// drawn by a program of their own, Play in 3D's left as it is.
import { describe, expect, it } from 'vitest';
import { FLORA_SOURCES, TREE_SOURCES } from '../src/tuner/trees/glTrees.ts';
import { AGES, KIND_NAMES, KINDS, makeKind, SEASONS, type Look } from '../src/tuner/trees/kinds.ts';
import { LEAVES, MAT, STRIDE, type Tree } from '../src/tuner/trees/make.ts';

/** How high it stands and how wide its crown is, m. */
function measure(t: Tree) {
  let [high, reach] = [0, 0];
  for (let i = 0; i < t.full.length; i += STRIDE) {
    high = Math.max(high, t.full[i + 1]!);
    reach = Math.max(reach, Math.hypot(t.full[i]!, t.full[i + 2]!));
  }
  return { high, wide: 2 * reach };
}
const triangles = (data: Float32Array) => data.length / STRIDE / 3;
/** What the flora's docs aim at (docs/flora/02-the-makers.md, "Their sizes in triangles"), in full and at the middle level: young, grown, old. */
const MOST = [
  [4500, 2500],
  [20000, 6000],
  [25000, 8000],
] as const;

describe("the flora's trees", () => {
  for (const name of KIND_NAMES)
    it(`${name}: its three ages stand at their heights, taller with the years, within their triangles; its leaves each with its own number`, { timeout: 30000 }, () => {
      const kind = KINDS[name];
      const ages = AGES.map((_, age) => makeKind(name, age));
      const sizes = ages.map(measure);
      sizes.forEach(({ high }, age) => expect(Math.abs(high / kind.high[age]! - 1), `${name} ${AGES[age]}: ${high.toFixed(1)} m`).toBeLessThan(0.16));
      expect(sizes[1]!.high).toBeGreaterThan(sizes[0]!.high);
      expect(sizes[2]!.high).toBeGreaterThan(sizes[1]!.high);
      expect(Math.abs(sizes[1]!.wide / kind.wide - 1), `${name} grown: ${sizes[1]!.wide.toFixed(1)} m wide`).toBeLessThan(0.25);
      ages.forEach((t, age) => {
        expect(triangles(t.full), `${name} ${AGES[age]} in full`).toBeLessThanOrEqual(MOST[age]![0]);
        expect(triangles(t.mid), `${name} ${AGES[age]} at its middle level`).toBeLessThanOrEqual(MOST[age]![1]);
      });
      // A leaf's material, and its own number (0 to 1) over it as 0.449 times it: the season's (glTrees.ts FLORA_GLSL `yearOf`).
      const known = new Set<number>(Object.values(MAT));
      const numbers: number[] = [];
      for (let i = 0; i < ages[1]!.full.length; i += STRIDE) {
        const mat = ages[1]!.full[i + 9]!;
        const m = Math.round(mat);
                expect(known.has(m), `material ${mat}`).toBe(true);
        if (LEAVES.includes(m)) numbers.push((mat - m) / 0.449);
        else expect(mat).toBe(m);
      }
      // (A termite mound has none; a cactus only its buds.)
      if (numbers.length) {
        expect(Math.min(...numbers)).toBeGreaterThanOrEqual(0);
        expect(Math.max(...numbers)).toBeLessThan(1 + 1e-4);
      }
      // (Spread out evenly: a season that keeps a share of its leaves keeps about that share. Counted once a card or a mushroom, not a corner.)
      const own = [...new Set(numbers.map((k) => Math.round(k * 1e4)))];
      if (own.length >= 100) {
        expect(own.filter((k) => k < 5000).length / own.length).toBeGreaterThan(0.4);
        expect(own.filter((k) => k < 5000).length / own.length).toBeLessThan(0.6);
      }
    });

  it('have a year of four looks: leaves a share of them, flowers and fruit together never more than all; the evergreens keep all theirs', () => {
    for (const name of KIND_NAMES) {
      const { year, calendar } = KINDS[name];
      expect(year).toHaveLength(SEASONS[calendar].length);
            for (const look of year as readonly Look[]) {
        expect(look.leaves).toBeGreaterThanOrEqual(0);
        expect(look.leaves).toBeLessThanOrEqual(1);
        expect((look.bloom?.share ?? 0) + (look.fruit?.share ?? 0)).toBeLessThanOrEqual(1);
      }
    }
    for (const name of ['spruce', 'pine', 'dwarfPine'] as const) expect(KINDS[name].year.every((l) => l.leaves === 1)).toBe(true);
    // Bare in winter, or nearly: oaks and beeches keep a few dead leaves.
    for (const name of ['oak', 'beech', 'birch', 'larch', 'blossom'] as const) expect(KINDS[name].year[3].leaves).toBeLessThanOrEqual(0.05);
    // The savanna's: the baobab bare in the dry season, the bush tree nearly; the umbrella thorn keeps a little, its pods.
    for (const name of ['baobab', 'bushTree'] as const) expect(KINDS[name].year[3].leaves).toBeLessThanOrEqual(0.1);
    for (const name of ['acacia', 'baobab', 'bushTree'] as const) expect(KINDS[name].calendar).toBe('rain');
    // The jungle's evergreen: its palms and tree ferns keep all their fronds every season; bamboo yellows and drops some in the long dry.
    for (const name of ['palm', 'fanPalm', 'treeFern', 'canopyTree', 'mossyTree'] as const) for (const look of KINDS[name].year) expect(look.leaves).toBe(1);
    expect(KINDS.bamboo.year[3].leaves).toBeLessThan(1);
    // The deserts': the cacti's flowers and fruit on their buds alone; the thorn bush and the wand shrub bare in the dry; grass keeps its blades,
    // straw in the dry.
    for (const name of ['columnCactus', 'barrelCactus', 'padCactus', 'wandShrub'] as const) expect((KINDS[name].year as readonly Look[]).some((l) => l.onBuds)).toBe(true);
    for (const name of ['thornBush', 'wandShrub'] as const) expect(KINDS[name].year[3].leaves).toBe(0);
    for (const name of ['tussock', 'savannaGrass'] as const) expect((KINDS[name].year as readonly Look[]).every((l) => l.leaves === 1)).toBe(true);
    // The woods' low plants: each flower in flower one season, gone to seed the next, gone in winter; mushrooms in autumn alone; the spring carpet
    // in spring alone; the bush bare in winter.
    for (const name of ['flowerCup', 'flowerSpike', 'flowerUmbel', 'flowerGlobe'] as const) {
      const year = KINDS[name].year as readonly Look[];
      expect(year.filter((l) => l.bloom).length).toBe(1);
      expect(year.findIndex((l) => l.fruit)).toBe(year.findIndex((l) => l.bloom) + 1);
      expect(year[3]!.leaves).toBe(0);
    }
    expect((KINDS.mushroom.year as readonly Look[]).map((l) => l.leaves)).toEqual([0, 0, 1, 0]);
    expect((KINDS.springCarpet.year as readonly Look[]).map((l) => l.leaves)).toEqual([1, 0, 0, 0]);
    expect(KINDS.bush.year[3].leaves).toBe(0);
    // The glasswort keeps its beads all year, red in autumn.
    expect((KINDS.glasswort.year as readonly Look[]).every((l) => l.leaves === 1)).toBe(true);
    // The cold lands': cotton grass white in early summer alone; feather grass silver, then straw; the tumbleweed bare in winter.
    expect((KINDS.cottonGrass.year as readonly Look[]).filter((l) => l.bloom).length).toBe(1);
    expect(KINDS.featherGrass.year[2].fruit).toBeTruthy();
    expect(KINDS.tumbleweed.year[3].leaves).toBe(0);
    // The wet ground's: the willow bare in winter, lily pads gone, the swamp cypress hung with its grey moss alone; reeds and cattails stand straw all winter.
    for (const name of ['willow', 'lilyPad'] as const) expect(KINDS[name].year[3].leaves).toBe(0);
    expect(KINDS.swampCypress.year[3].leaves).toBeLessThan(0.4);
    expect(KINDS.reed.year[3].leaves).toBe(1);
    // Stromatolites: their living mat thinnest in the dry season.
    expect(Math.min(...(KINDS.matStone.year as readonly Look[]).map((l) => l.leaves))).toBe(KINDS.matStone.year[3].leaves);
  });

  it("are drawn by a program of their own: Play in 3D's shaders keep their text", () => {
    const [vs, fs] = FLORA_SOURCES();
    const [vs0, fs0] = TREE_SOURCES();
    expect(fs).toContain('yearOf');
    expect(fs).toContain('cutFlora(v_mat, v_uv, is_)');
    // (Nine leaves a card, a pixel testing five: no loop that grows with the card.)
    expect(fs).toContain('int leafOf(int m, vec2 uv)');
    expect(vs).toContain('u_turn');
    for (const s of [vs0, fs0]) {
      expect(s).not.toContain('yearOf');
      expect(s).not.toContain('u_toneA');
      expect(s).not.toContain('u_turn');
    }
  });
});
