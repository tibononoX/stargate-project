// Play in 3D's far trees gathered together, as the far grass is (the owner's rule, 2026-12-14: terrain rule 9, decision 12; docs/biomes-plan/11, phase 3):
// past where a tree's dot is some 7 px from the next, the trees thin out, each at its own distance by its own chance, and those left stand for their
// neighbours, each drawn as a picture of a group of its wood's trees (GROUPS.sizes), as many on the whole as there are. Every one left is a real tree, where
// it stands: the woods keep their glades and edges. The pictures are baked once from the trees' own far pictures (forest.ts), a wood of each cover's trees
// as often as they stand there (canopy.ts CROWN_SHARES), each pixel told which kind it is, so that each keeps its own year (its tint, its leaves, its
// flowers) as the dots do. Pure.
import { seededRandom } from '@stargate/shared';
import { GROWN, HALF, OLD } from '../trees/ageing.ts';
import { CROWN_COVERS, CROWN_SHARES, SHADE } from './canopy.ts';
import { CONIFERS, FOREST_KINDS, GROVES, SIZES, type ForestKind } from './treePlaces.ts';

/**
 * The groups: how many trees each stands for (`sizes`, after the one a dot is); its pictures seen from so many heights over the level (`views`, their sines
 * evenly from the level up), so many of each (`variants`), so many px square (`px`: a group is some 10 px across where it is first drawn, 64 px enough for
 * its smaller copies); from how far each tree stands for so many more (`from`, as LEVEL_AT's distances, m for a tree of its own size seen at SEEN_AT: some
 * 7 px from one tree's dot to the next's): its trees' share there 1 / (far / from)², a group of the one size or the next, each tree its own; trees `apart`
 * m in a thick wood (canopy.ts SHADE); `up`: how high over its foot a picture's middle is, m, for a tree of its own size.
 */
export const GROUPS = { sizes: [4, 16, 64], views: 4, variants: 2, px: 64, from: 1000, apart: SHADE.apart, up: 8, led: 0.6 } as const;
/** Its sizes' sides: a group's trees in a square of them, each anywhere in its own share of it. */
const SIDES = GROUPS.sizes.map((n) => Math.round(Math.sqrt(n)));
/**
 * The pictures: each crown cover's, led by a broadleaf or by a conifer (`led`: its trees GROUPS.led its leader's sort, the rest as its cover has them, so that a
 * wood's stands of firs stay firs and its broadleaves broadleaves, the trees left standing as they stand there), each size's views' variants.
 */
export const GROUP_LAYERS = CROWN_COVERS.length * 2 * GROUPS.sizes.length * GROUPS.views * GROUPS.variants;
/** Which of them a cover's (CROWN_COVERS), leader's (1 a conifer), size's, view's, variant's is. */
export const groupLayer = (cover: number, led: number, size: number, view: number, variant: number) => (((cover * 2 + led) * GROUPS.sizes.length + size) * GROUPS.views + view) * GROUPS.variants + variant;
/** How far a picture reaches from its middle each way, m, for a tree of its own size: a group of so many (its size's place). */
export const groupReach = (size: number) => GROUPS.apart * (SIDES[size]! / 2 + 0.6) + 16;

/** A tree of a group's picture: where its foot is from the group's middle, m (across, towards the eye's side and away); which of the pool it is, its turn, its size. */
export type GroupTree = { x: number; z: number; kind: ForestKind; age: number; turn: number; size: number };
/** The ages of a group's trees, each as likely: what stands in a wood's roof, seen from afar. */
const ITS_AGES = [HALF, GROWN, GROWN, GROWN, OLD, OLD] as const;
/**
 * A group's trees: so many (its size's) in a square of shares GROUPS.apart wide, each anywhere in the middle of its own; each kind as often as its cover has
 * it (CROWN_SHARES) among those its world grows (`grows`: none, the cover's own all the same), each at an age of its own, any way round, its own size.
 */
export function groupTrees(cover: number, led: number, size: number, variant: number, grows: (kind: ForestKind) => boolean): GroupTree[] {
  const random = seededRandom(5161, groupLayer(cover, led, size, 0, variant));
  const all = Object.entries(CROWN_SHARES[CROWN_COVERS[cover]!]) as [ForestKind, number][];
  const shares = all.some(([k]) => grows(k)) ? all.filter(([k]) => grows(k)) : all;
  // (Its leader's sort among them: none, its cover's all.)
  const sorts = shares.filter(([k]) => CONIFERS.includes(k) === (led === 1));
  const side = SIDES[size]!;
  const out: GroupTree[] = [];
  const pickOf = (from: [ForestKind, number][], at: number) => {
    let pick = at * from.reduce((a, [, s]) => a + s, 0);
    return from.find(([, s]) => (pick -= s) < 0)?.[0] ?? from[0]![0];
  };
  for (let j = 0; j < side; j++)
    for (let i = 0; i < side; i++) {
      const kind = random() < GROUPS.led && sorts.length ? pickOf(sorts, random()) : pickOf(shares, random());
      out.push({ x: (i + 0.15 + 0.7 * random() - side / 2) * GROUPS.apart, z: (j + 0.15 + 0.7 * random() - side / 2) * GROUPS.apart, kind, age: ITS_AGES[Math.floor(random() * ITS_AGES.length)]!, turn: 2 * Math.PI * random(), size: SIZES[0] + SIZES[1] * random() });
    }
  return out;
}

/**
 * Which crown cover's groups a tree left standing is drawn with, by its grove (treePlaces.ts GROVES) and its kind: its grove's own where that has its kind,
 * else the cover that has it most (a heath's and a rainforest's trees are in the woods' grove), else its grove's. GLSL: GROUP_COVER, grove by kind.
 */
export function groupCover(grove: number, kind: ForestKind): number {
  const own = CROWN_COVERS.indexOf(GROVES[grove] as (typeof CROWN_COVERS)[number]);
  const has = (c: number) => (CROWN_SHARES[CROWN_COVERS[c]!] as Partial<Record<ForestKind, number>>)[kind] ?? 0;
  if (own >= 0 && has(own) > 0) return own;
  let best = -1;
  CROWN_COVERS.forEach((_, c) => (has(c) > 0 && (best < 0 || has(c) > has(best)) ? (best = c) : 0));
  return best >= 0 ? best : Math.max(0, own);
}
/** How many trees each tree left stands for, so far off (as `far` in forest.ts: m over its size, times the view's zoom): none past one under GROUPS.from. */
export const standsFor = (far: number) => Math.max(1, (far / GROUPS.from) ** 2);
/**
 * GLSL: groupCover as a table, grove by kind; standsFor; whether a tree whose own chance is `chance` is left, so far off; which of the sizes a tree left is
 * drawn as (-1: its own dot), by its second chance `pick`: the one under how many it stands for or the next, as many trees as there are on the whole.
 */
export const GROUPS_GLSL = `const int GROUP_COVER[${GROVES.length * FOREST_KINDS.length}] = int[](${GROVES.flatMap((_, g) => FOREST_KINDS.map((k) => groupCover(g, k))).join(', ')});
const float GROUP_REACH[${GROUPS.sizes.length}] = float[](${GROUPS.sizes.map((_, i) => groupReach(i).toFixed(2)).join(', ')});
float standsFor(float far) { return max(1.0, pow(far / ${GROUPS.from.toFixed(1)}, 2.0)); }
bool leftAt(float far, float chance) { return chance * standsFor(far) < 1.0; }
int groupOf(float far, float pick) {
  float n = standsFor(far);
  float lower = 1.0;
${GROUPS.sizes.map((s, i) => `  if (n < ${s.toFixed(1)}) return pick < (n - lower) / (${s.toFixed(1)} - lower) ? ${i} : ${i - 1};\n  lower = ${s.toFixed(1)};`).join('\n')}
  return ${GROUPS.sizes.length - 1};
}`;
