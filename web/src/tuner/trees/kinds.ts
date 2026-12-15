// The flora's trees (docs/FLORA.md; which stand where: docs/biomes-plan/08-what-grows-in-each.md), each in three ages, young, grown and old, at its
// real height (the owner, 2026-12-13: "you can also vary the model's height or size to make some more or less tall"), and its year. Grown by make.ts's
// makers. None of them stands in Play in 3D's forest yet: each is shown on the 3D model viewer first (the biomes plan's B5). The first family, woods,
// meadows and mountains (the plan's phase 2), is here; the others follow it. Pure.
import { bamboo, BARK, beads, bracken, bush, cactus, conifer, domes, flower, LEAF, LEAF2, lilies, log, MAT, matStone, mound, mushrooms, palm, pads, pencils, runners, stalks, stump, treeOf, TUFT, tuft, twiggy, wrack, witnessBroadleaf, type Broadleaf, type Conifer, type Tree } from './make.ts';

type V3 = [number, number, number];
const times = (c: V3, s: number): V3 => [c[0] * s, c[1] * s, c[2] * s];
const mix = (a: V3, b: V3, t: number): V3 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

/**
 * A tree's look at one moment of its year: its leaves' colours, as so many times those it is painted in (`tone`: the first for a leaf whose own number
 * is 0, the second for 1, mixed between), how many of its leaves are on it (0 to 1: those whose number is under it), and its flowers or its fruit on so
 * many of its cards (a share of them, from the first numbers up: fruit first, then flowers), with their colour.
 */
/** `onBuds`: its flowers and fruit on its buds alone (make.ts `buds`), its leaves leaves. */
export type Look = { tone: readonly [V3, V3]; leaves: number; bloom?: { colour: V3; share: number }; fruit?: { colour: V3; share: number }; onBuds?: boolean };
/** The four moments of its year, as its climate makes them (docs/flora/03-why-plants-look-so.md, "The year"). */
export type Calendar = 'cold' | 'rain';
export const SEASONS: Record<Calendar, readonly [string, string, string, string]> = { cold: ['Spring', 'Summer', 'Autumn', 'Winter'], rain: ['The first rain', 'The rains', 'Drying', 'The dry season'] };
/** The same all year: leaves as painted. */
export const EVEN: Look = { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1 };

/** Its three ages (the flora's part 02, "One model, three ages"): what the game's three shapes of a kind become. */
export const AGES = ['Young', 'Grown', 'Old'] as const;
/** The families of biomes, in the order of the plan's phases, as far as they are made. */
export const FAMILIES = ['Woods, meadows, mountains', 'Savanna, thorn scrub, deserts', 'Jungles, warm shores', 'Water and salt', 'Cold and dry lands', 'Mild coasts', 'Wet ground', 'Bare worlds', 'Grass, place by place'] as const;

export type Kind = {
  label: string;
  family: number;
  /** How high each age is to stand, m, and how wide the grown one's crown is (the flora's part 02): what its models are held to. */
  high: readonly [number, number, number];
  wide: number;
  calendar: Calendar;
  year: readonly [Look, Look, Look, Look];
  ages: readonly [() => ReturnType<typeof conifer>, () => ReturnType<typeof conifer>, () => ReturnType<typeof conifer>];
};

// ------------------------------------------------------------------------------------------------ how each looks through its year

/** A broadleaf's year that turns `autumn` (its two tones), keeping `kept` of its leaves in winter, dead and brown (oaks and beeches do, young ones most). */
const turning = (spring: readonly [V3, V3], autumn: readonly [V3, V3], kept = 0, fall = 0.9): Kind['year'] => [
  { tone: spring, leaves: 1 },
  EVEN,
  { tone: autumn, leaves: fall },
    { tone: [[1.75, 0.82, 0.95], [1.55, 0.72, 0.85]], leaves: kept },
];
/** An evergreen's: pale new tips in spring, a little bluer and darker in winter. */
const evergreen = (tips: V3 = [1.22, 1.3, 1]): Kind['year'] => [{ tone: [[1, 1, 1], tips], leaves: 1 }, EVEN, { tone: [[1, 1, 1], [0.96, 0.97, 0.97]], leaves: 1 }, { tone: [[0.9, 0.93, 1], [0.86, 0.9, 0.98]], leaves: 1 }];

// ------------------------------------------------------------------------------------------------ the first family's trees

// (Each kind's twigs, bare in winter: the oak's grey-brown, the beech's grey, the birch's purplish brown, the larch's buff, the hawthorn's dark.)
const OAK = { bark: times(BARK, 0.95), barkMat: MAT.oak, leafMat: MAT.oakLeaf, cols: [LEAF, LEAF2] as [V3, V3], twigCol: [0.42, 0.37, 0.31] as V3 };
const BEECH = { bark: [0.5, 0.48, 0.38] as V3, barkMat: MAT.beech, leafMat: MAT.beechLeaf, cols: [times(LEAF, 1.12), LEAF] as [V3, V3], twigCol: [0.47, 0.43, 0.39] as V3 };
const BIRCH = { bark: [0.88, 0.86, 0.8] as V3, barkMat: MAT.birch, leafMat: MAT.birchLeaf, cols: [mix(LEAF, TUFT, 0.55), LEAF] as [V3, V3], twigCol: [0.4, 0.28, 0.26] as V3 };
// (A spruce as photographs of many show it, docs/flora/06: its boughs level half way, rising near the top, sagging low down, their ends turned up,
// a comb of twigs hanging under each; the young one's spread flat; `fat` and `cards` unused.)
const SPRUCE = { bark: [0.36, 0.3, 0.26] as V3, barkMat: MAT.scales, cols: [LEAF2, [0.18, 0.25, 0.13]] as [V3, V3], wide: 0.3, fat: [0.6, 0.26, 0.4] as [number, number, number], cards: [0, 0] as [number, number] };
const LARCH = { level: 0.75, bark: [0.42, 0.3, 0.24] as V3, barkMat: MAT.oak, mat: MAT.tufts, cols: [[0.36, 0.48, 0.2], [0.29, 0.4, 0.17]] as [V3, V3], twigCol: [0.55, 0.45, 0.33] as V3 };
const PINE = { bark: [0.52, 0.33, 0.2] as V3, barkMat: MAT.pine, leafMat: MAT.needles, cols: [[0.2, 0.31, 0.2], [0.15, 0.24, 0.15]] as [V3, V3] };
const DWARF_PINE = { bark: [0.3, 0.28, 0.26] as V3, barkMat: MAT.scales, leafMat: MAT.needles, cols: [[0.17, 0.26, 0.13], [0.12, 0.19, 0.1]] as [V3, V3] };
// The savanna's (docs/flora/08): the umbrella thorn's dark furrowed bark and grey-green dust of leaves; the baobab's smooth grey-pink wood and hands
// of leaves; the bush tree's corky squares and blue-green leaves in tufts.
const ACACIA = { bark: [0.25, 0.21, 0.18] as V3, barkMat: MAT.oak, leafMat: MAT.feather, cols: [[0.37, 0.45, 0.27], [0.3, 0.37, 0.22]] as [V3, V3], twigCol: [0.3, 0.25, 0.21] as V3 };
const BAOBAB = { bark: [0.56, 0.52, 0.51] as V3, barkMat: MAT.beech, leafMat: MAT.beechLeaf, cols: [[0.33, 0.44, 0.22], [0.27, 0.36, 0.18]] as [V3, V3], twigCol: [0.52, 0.46, 0.43] as V3 };
const BUSH = { bark: [0.36, 0.32, 0.28] as V3, barkMat: MAT.scales, leafMat: MAT.beechLeaf, cols: [[0.34, 0.43, 0.32], [0.27, 0.35, 0.26]] as [V3, V3], twigCol: [0.34, 0.29, 0.26] as V3 };
// The woods' and meadows' low plants (docs/flora/07): a hazel's leaves, berry shrubs dark green, ferns bright, meadow greens, a cushion lime, lichen
// ash-white, a log's and a dead tree's barks.
const HAZEL: [V3, V3] = [[0.3, 0.44, 0.17], [0.23, 0.35, 0.13]];
const BERRY: [V3, V3] = [[0.25, 0.38, 0.14], [0.18, 0.3, 0.1]];
const FERN: [V3, V3] = [[0.32, 0.5, 0.18], [0.24, 0.4, 0.14]];
const MEADOW: [V3, V3] = [[0.3, 0.45, 0.17], [0.23, 0.36, 0.13]];
const SPRING: [V3, V3] = [[0.28, 0.45, 0.17], [0.22, 0.37, 0.13]];
const [CUSHION, LICHEN]: [V3, V3] = [[0.32, 0.46, 0.16], [0.82, 0.84, 0.76]];
// (The ground's own shapes: a hummock's moss and heath, olive and brown; a windthrow mound's loam, then its moss.)
const [HUMMOCK, LOAM, MOSSED]: [V3, V3, V3] = [[0.4, 0.41, 0.22], [0.33, 0.24, 0.16], [0.3, 0.36, 0.16]];
const SNAG = { bark: [0.62, 0.6, 0.56] as V3, barkMat: MAT.beech, leafMat: MAT.beechLeaf, cols: HAZEL };
// (A woods' plant's year: light green in spring, yellow in autumn, bare in winter.)
const BUSH_YEAR: readonly [Look, Look, Look, Look] = [
  { tone: [[1.1, 1.15, 0.9], [1.05, 1.1, 0.9]], leaves: 0.9 },
  EVEN,
  { tone: [[1.45, 1.15, 0.6], [1.6, 1, 0.5]], leaves: 0.6 },
  { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 },
];
/** A flower's year: in flower, then gone to seed, then its rosette fading, gone in winter; `at` the season it flowers in. */
const flowering = (at: number, bloom: V3, seed: V3): readonly [Look, Look, Look, Look] =>
  [0, 1, 2, 3].map((s) => (s === at ? { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: bloom, share: 1 }, onBuds: true } : s === at + 1 ? { tone: [[1.1, 1.05, 0.85], [1.1, 1.02, 0.85]], leaves: 1, fruit: { colour: seed, share: 1 }, onBuds: true } : s < at ? EVEN : { tone: [[1.3, 1.1, 0.7], [1.2, 1, 0.7]], leaves: s === 3 ? 0 : 0.4 })) as unknown as readonly [Look, Look, Look, Look];
// The mild coasts' (docs/flora/14, 15): an olive's silver, a stone pine's dark needles on red plates, a cypress's black scales, a laurel's dark
// gloss, a gum's grey hanging leaves on white bark, a giant fir's dark brushes on red stringy bark, a moss maple's big hands.
const OLIVE = { bark: [0.48, 0.46, 0.42] as V3, barkMat: MAT.oak, leafMat: MAT.lance, cols: [[0.46, 0.52, 0.4], [0.36, 0.42, 0.32]] as [V3, V3], twigCol: [0.42, 0.4, 0.36] as V3 };
const STONE = { bark: [0.48, 0.3, 0.2] as V3, barkMat: MAT.pine, leafMat: MAT.needles, cols: [[0.24, 0.36, 0.15], [0.18, 0.28, 0.12]] as [V3, V3], twigCol: [0.4, 0.3, 0.22] as V3 };
const CYPRESS = { bark: [0.4, 0.32, 0.26] as V3, barkMat: MAT.scales, mat: MAT.sprig, cols: [[0.15, 0.25, 0.11], [0.11, 0.19, 0.08]] as [V3, V3] };
const LAUREL = { bark: [0.42, 0.37, 0.32] as V3, barkMat: MAT.oak, leafMat: MAT.beechLeaf, cols: [[0.17, 0.28, 0.11], [0.12, 0.21, 0.08]] as [V3, V3], twigCol: [0.36, 0.32, 0.28] as V3 };
// (A gum's bark pale grey, as a smooth gum's is (some 0.4 of the light), not white: at 0.84, its crown of narrow leaves too thin to see from afar,
// its trees read as dead white snags (the owner, 2026-12-14); darker again, "still showing their white trunks way too much" far off (2026-12-15). Its leaves grey-green, long ovals tapering: narrow lances had left too little of them in
// its far pictures.)
const GUM = { bark: [0.43, 0.41, 0.36] as V3, barkMat: MAT.beech, leafMat: MAT.beechLeaf, cols: [[0.3, 0.38, 0.27], [0.24, 0.31, 0.22]] as [V3, V3], twigCol: [0.38, 0.35, 0.3] as V3 };
const FIR = { bark: [0.44, 0.28, 0.2] as V3, barkMat: MAT.oak, mat: MAT.sprig, cols: [[0.16, 0.27, 0.12], [0.12, 0.21, 0.09]] as [V3, V3] };
const MAPLE = { bark: [0.36, 0.3, 0.24] as V3, barkMat: MAT.moss, leafMat: MAT.hand, cols: [[0.34, 0.5, 0.18], [0.26, 0.41, 0.14]] as [V3, V3] };
// The wet ground's (docs/flora/16, 17): a willow's narrow leaves silver below, a poplar's, a swamp cypress's soft feathers, a mangrove's thick dark
// leaves; lily pads, reeds blue-green, cattails, papyrus.
const WILLOW = { bark: [0.4, 0.35, 0.28] as V3, barkMat: MAT.oak, leafMat: MAT.lance, cols: [[0.42, 0.54, 0.27], [0.33, 0.44, 0.21]] as [V3, V3], twigCol: [0.55, 0.45, 0.28] as V3 };
const POPLAR = { bark: [0.45, 0.42, 0.38] as V3, barkMat: MAT.oak, mat: MAT.beechLeaf, cols: [[0.3, 0.46, 0.18], [0.24, 0.38, 0.15]] as [V3, V3], twigCol: [0.4, 0.36, 0.3] as V3 };
const SWAMP = { level: 0.75, bark: [0.45, 0.38, 0.32] as V3, barkMat: MAT.oak, mat: MAT.tufts, cols: [[0.36, 0.5, 0.22], [0.28, 0.42, 0.18]] as [V3, V3], twigCol: [0.5, 0.42, 0.32] as V3 };
const MANGROVE = { bark: [0.38, 0.33, 0.28] as V3, barkMat: MAT.beech, leafMat: MAT.beechLeaf, cols: [[0.18, 0.3, 0.12], [0.14, 0.24, 0.1]] as [V3, V3], twigCol: [0.34, 0.3, 0.26] as V3 };
const [LILY, REED, CATTAIL, PAPYRUS, IRIS]: [[V3, V3], [V3, V3], [V3, V3], [V3, V3], [V3, V3]] = [[[0.28, 0.46, 0.18], [0.22, 0.38, 0.14]], [[0.34, 0.47, 0.3], [0.27, 0.39, 0.24]], [[0.32, 0.46, 0.2], [0.25, 0.38, 0.16]], [[0.38, 0.56, 0.2], [0.3, 0.47, 0.16]], [[0.3, 0.46, 0.22], [0.24, 0.38, 0.18]]];
const REED_STRAW: V3 = [0.6, 0.55, 0.38];
// The deserts' (docs/flora/09): thorn bushes grey with fine leaves for a few weeks, grey-green shrubs, the wand shrub's rods, saxaul's green threads;
// cacti green or blue-green; an agave blue-grey; grass green at its foot, straw at its tips; red earth.
const THORNY = { bark: [0.45, 0.42, 0.38] as V3, twigCol: [0.43, 0.4, 0.36] as V3, cols: [[0.36, 0.45, 0.2], [0.28, 0.36, 0.16]] as [V3, V3], leafMat: MAT.feather };
const GREY = { bark: [0.4, 0.37, 0.33] as V3, twigCol: [0.38, 0.35, 0.31] as V3, cols: [[0.47, 0.52, 0.4], [0.37, 0.42, 0.32]] as [V3, V3], leafMat: MAT.birchLeaf };
const WAND = { bark: [0.42, 0.4, 0.36] as V3, twigCol: [0.4, 0.38, 0.34] as V3, cols: [[0.36, 0.46, 0.2], [0.28, 0.38, 0.16]] as [V3, V3], leafMat: MAT.birchLeaf };
const SAXAUL = { bark: [0.5, 0.47, 0.42] as V3, twigCol: [0.45, 0.42, 0.37] as V3, cols: [[0.4, 0.5, 0.25], [0.32, 0.42, 0.2]] as [V3, V3], leafMat: MAT.needles };
const [SAGUARO, BARREL, PEAR, EARTH]: [V3, V3, V3, V3] = [[0.3, 0.42, 0.24], [0.36, 0.44, 0.27], [0.48, 0.58, 0.4], [0.62, 0.36, 0.22]];
const AGAVE: [V3, V3] = [[0.5, 0.6, 0.55], [0.4, 0.5, 0.46]];
const [TUSSOCK, GRASS]: [[V3, V3], [V3, V3]] = [[[0.38, 0.46, 0.2], [0.3, 0.38, 0.16]], [[0.36, 0.48, 0.18], [0.28, 0.4, 0.15]]];
const STRAW: V3 = [0.6, 0.55, 0.38];
// (Grass: bright green with the first rain, red heads in the rains, gold with silver heads drying, pale straw in the dry.)
const GRASS_YEAR: readonly [Look, Look, Look, Look] = [
  { tone: [[0.92, 1.12, 0.85], [0.95, 1.15, 0.85]], leaves: 1 },
  { tone: [[1, 1, 1], [1.05, 1.04, 0.95]], leaves: 1, bloom: { colour: [0.55, 0.26, 0.2], share: 1 }, onBuds: true },
  { tone: [[1.95, 1.25, 1.5], [2.1, 1.32, 1.6]], leaves: 1, fruit: { colour: [0.82, 0.77, 0.62], share: 1 }, onBuds: true },
  { tone: [[2.05, 1.45, 2.5], [2.15, 1.5, 2.7]], leaves: 1 },
];
// The grass, place by place (docs/flora/02): each place's green, and its year as the colours it turns to, a blade's two tones apart (`toward`).
const toward = (cols: [V3, V3], a: V3, b: V3 = a): readonly [V3, V3] => {
  const mid = mix(cols[0], cols[1], 0.5);
  return [[a[0] / mid[0], a[1] / mid[1], a[2] / mid[2]], [b[0] / mid[0], b[1] / mid[1], b[2] / mid[2]]];
};
const SWARD: [V3, V3] = [[0.36, 0.5, 0.18], [0.28, 0.41, 0.15]];
const SHADE: [V3, V3] = [[0.3, 0.45, 0.17], [0.22, 0.36, 0.13]];
const HEATH_GRASS: [V3, V3] = [[0.4, 0.46, 0.24], [0.32, 0.38, 0.2]];
const SALT_GRASS: [V3, V3] = [[0.4, 0.5, 0.36], [0.32, 0.42, 0.3]];
const [PALE_STRAW, GOLD, OLIVE_DULL, BROWN, GREY_BROWN]: [V3, V3, V3, V3, V3] = [[0.74, 0.7, 0.46], [0.6, 0.53, 0.32], [0.38, 0.39, 0.2], [0.42, 0.33, 0.2], [0.46, 0.41, 0.33]];
// The jungle's (docs/flora/11): the giant's pale smooth column, the canopy tree's paler brown, the mossy tree's fur of moss, cecropia's white bark and
// silver hands; the palms' ringed grey trunks, the tree fern's shaggy dark one; bamboo's green poles.
const JUNGLE: [V3, V3] = [[0.27, 0.41, 0.16], [0.2, 0.31, 0.12]];
const GIANT = { bark: [0.68, 0.66, 0.6] as V3, barkMat: MAT.beech, leafMat: MAT.beechLeaf, cols: JUNGLE, twigCol: [0.5, 0.48, 0.44] as V3 };
const CANOPY = { bark: [0.56, 0.5, 0.42] as V3, barkMat: MAT.beech, leafMat: MAT.beechLeaf, cols: [[0.31, 0.45, 0.17], [0.23, 0.34, 0.13]] as [V3, V3], twigCol: [0.45, 0.4, 0.34] as V3 };
const MOSSY = { bark: [0.36, 0.3, 0.24] as V3, barkMat: MAT.moss, leafMat: MAT.birchLeaf, cols: [[0.21, 0.31, 0.13], [0.15, 0.23, 0.1]] as [V3, V3], twigCol: [0.3, 0.32, 0.18] as V3 };
const CECROPIA = { bark: [0.75, 0.74, 0.68] as V3, barkMat: MAT.beech, leafMat: MAT.hand, cols: [[0.44, 0.52, 0.38], [0.34, 0.42, 0.29]] as [V3, V3] };
const FRONDS: [V3, V3] = [[0.31, 0.46, 0.18], [0.22, 0.34, 0.13]];
const DEAD: [V3, V3] = [[0.44, 0.33, 0.2], [0.33, 0.24, 0.15]];
// (A fan palm's grey-green fans; its dead ones a grey-brown petticoat hanging close round its trunk.)
const FANS: [V3, V3] = [[0.35, 0.43, 0.33], [0.27, 0.35, 0.26]];
const PETTICOAT = { up: -1.35, low: -1.52, bend: 0.05, stalk: 0.15, wide: 0.42, cols: [[0.42, 0.36, 0.27], [0.32, 0.27, 0.2]] as [V3, V3] };
const THORN = { bark: [0.38, 0.33, 0.28] as V3, barkMat: MAT.oak, leafMat: MAT.oakLeaf, cols: [[0.33, 0.43, 0.2], [0.26, 0.34, 0.16]] as [V3, V3], twigCol: [0.33, 0.28, 0.25] as V3 };
/** A young broadleaf: one stem, its boughs rising, leafy nearly to the ground (the conifer's maker, the kind's own leaves). */
type Of = { bark: V3; barkMat: number; leafMat?: number; cols: [V3, V3]; twigCol?: V3 };
const young = (seed: number, of: Of, o: Partial<Conifer> & Pick<Conifer, 'tall' | 'r0'>) =>
    conifer(seed, { from: 0.18, top: 0.94, per: 0.8, n: [4, 3], long: 0.18, pow: 0.65, add: 0.45, rise: 0.38, fat: [0.6, 0.38, 0.48], cards: [15, 13], sprig: [0.38, 0.02], wide: 0.42, twigs: 4, egg: 1, ...o, bark: of.bark, barkMat: of.barkMat, mat: of.leafMat, cols: of.cols, twigCol: of.twigCol });
const broad = (seed: number, of: Of, o: Omit<Broadleaf, 'bark' | 'barkMat' | 'cols'>) => witnessBroadleaf(seed, { twigs: 6, ...o, ...of, leafMat: o.leafMat ?? of.leafMat });

export const KINDS = {
  oak: {
    label: 'Oak',
    family: 0,
    high: [11, 22, 27],
    wide: 13,
    calendar: 'cold',
    year: turning([[1.35, 1.22, 0.78], [1.2, 1.3, 0.88]], [[1.9, 1.05, 0.62], [1.75, 0.8, 0.6]], 0.04),
    ages: [
      () => young(224, OAK, { tall: 9.5, r0: 0.16, from: 0.2, per: 0.75, long: 0.19, pow: 0.6, add: 0.5, rise: 0.4, fat: [0.6, 0.42, 0.5], cards: [16, 14], sprig: [0.4, 0.02] }),
      () => broad(324, OAK, { low: 0.5, fill: 2, grid: 1.5, trunk: 9.5, limbs: 4, reach: 3.5, rise: 6.6, r0: 0.46, clump: 2.4, leafLong: 0.62, cards: 280, flat: 0.88 }),
      () => broad(424, OAK, { low: 0.5, fill: 2, grid: 1.8, trunk: 10.5, limbs: 7, reach: 3.4, rise: 9.5, r0: 0.8, clump: 2.6, leafLong: 0.87, cards: 140, flat: 0.9, tier: 0.6 }),
    ],
  },
  beech: {
    label: 'Beech',
    family: 0,
    high: [12, 24, 30],
    wide: 12,
    calendar: 'cold',
    year: turning([[1.5, 1.6, 1], [1.35, 1.45, 0.95]], [[2.3, 1.1, 0.5], [1.95, 0.72, 0.45]], 0.05, 0.95),
    ages: [
      () => young(225, BEECH, { tall: 10, r0: 0.14, from: 0.16, per: 0.85, n: [5, 3], long: 0.17, pow: 0.75, add: 0.4, rise: 0.3, fat: [0.6, 0.22, 0.45], cards: [14, 13], sprig: [0.36, 0.02] }),
      () => broad(25, BEECH, { low: 0.55, fill: 2, grid: 1.5, trunk: 11, limbs: 5, reach: 3.1, rise: 8, r0: 0.38, clump: 2.2, leafLong: 0.6, cards: 210, flat: 0.95 }),
      () => broad(725, BEECH, { low: 0.55, fill: 2, grid: 1.8, trunk: 9.5, limbs: 7, reach: 3.3, rise: 11.5, r0: 0.6, clump: 2.4, leafLong: 0.78, cards: 150, flat: 0.95, tier: 0.6 }),
    ],
  },
  birch: {
    label: 'Birch',
    family: 0,
    high: [9, 18, 21],
    wide: 8,
    calendar: 'cold',
    year: turning([[1.3, 1.45, 0.9], [1.2, 1.35, 0.85]], [[2.15, 1.55, 0.6], [2.05, 1.3, 0.5]], 0, 0.85),
    ages: [
      () => young(226, BIRCH, { tall: 7.5, r0: 0.08, from: 0.2, per: 1.15, long: 0.16, pow: 0.8, add: 0.4, rise: 0.4, fat: [0.6, 0.32, 0.47], cards: [15, 15], sprig: [0.28, 0.02] }),
      () => broad(526, BIRCH, { low: 0.45, fill: 2, grid: 1.3, trunk: 6.8, limbs: 5, reach: 2.2, rise: 7, r0: 0.18, clump: 1.35, leafLong: 0.38, cards: 200, flat: 1.15, weep: 0.5 }),
      () => broad(126, BIRCH, { low: 0.45, fill: 2, grid: 1.4, trunk: 8, limbs: 6, reach: 3, rise: 8, r0: 0.27, clump: 1.6, leafLong: 0.43, cards: 190, flat: 1.1, weep: 0.8 }),
    ],
  },
  spruce: {
    label: 'Spruce',
    family: 0,
    high: [8, 24, 29],
    wide: 11,
    calendar: 'cold',
    year: evergreen(),
    ages: [
      () => conifer(41, { ...SPRUCE, tall: 7, from: 0.03, top: 0.94, per: 1.5, n: [7, 5], long: 0.22, pow: 0.85, add: 0.4, rise: 0, ragged: 0.25, sprig: [0.5, 0], r0: 0.12, tip: 0.4, arms: { turn: 0.55, perMetre: 5.2, comb: 0.2 } }),
      () => conifer(69, { ...SPRUCE, tall: 22, from: 0.04, top: 0.95, per: 0.95, n: [7, 4], long: 0.17, pow: 0.9, add: 0.5, rise: 0, ragged: 0.3, sprig: [0.95, 0], r0: 0.32, tip: 0.5, arms: { turn: 0.8, perMetre: 6.6, comb: 0.75 } }),
      () => conifer(57, { ...SPRUCE, tall: 27, from: 0.12, top: 0.96, per: 0.8, n: [7, 4], long: 0.17, pow: 0.85, add: 0.55, rise: 0, ragged: 0.3, sprig: [1.1, 0], r0: 0.45, tip: 0.6, arms: { turn: 0.85, perMetre: 6.5, comb: 0.9, bare: 0.25 } }),
    ],
  },
  larch: {
    label: 'Larch',
    family: 0,
    high: [7, 20, 25],
    wide: 9,
    calendar: 'cold',
    year: [{ tone: [[1.55, 1.6, 1], [1.4, 1.5, 0.95]], leaves: 1 }, EVEN, { tone: [[2.55, 1.85, 0.5], [2.3, 1.5, 0.42]], leaves: 1 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      () => conifer(163, { ...LARCH, tall: 6.5, from: 0.12, top: 0.95, per: 0.95, n: [5, 3], long: 0.2, pow: 0.8, add: 0.35, rise: 0, fat: [0.6, 0.14, 0.28], cards: [9, 9], sprig: [0.42, 0.04], wide: 0.3, r0: 0.1, twigs: 3 }),
      () => conifer(63, { ...LARCH, tall: 20, from: 0.16, top: 0.95, per: 0.62, n: [5, 3], long: 0.15, pow: 0.6, add: 0.85, rise: -0.06, fat: [0.6, 0.14, 0.3], cards: [9, 10], sprig: [0.5, 0.04], wide: 0.3, r0: 0.3, twigs: 3 }),
      () => conifer(263, { ...LARCH, tall: 24, from: 0.34, top: 0.94, per: 0.45, n: [5, 3], long: 0.14, pow: 0.4, add: 0.9, rise: -0.04, fat: [0.6, 0.14, 0.3], cards: [9, 10], sprig: [0.55, 0.04], wide: 0.3, r0: 0.42, twigs: 3, tip: 0.6 }),
    ],
  },
  pine: {
    label: 'Pine',
    family: 0,
    high: [7, 19, 22],
    wide: 11,
    calendar: 'cold',
    year: evergreen([1.25, 1.3, 1.05]),
    ages: [
      () => conifer(151, { ...PINE, mat: PINE.leafMat, level: 0.7, tall: 6.5, from: 0.06, top: 0.94, per: 0.8, n: [5, 4], long: 0.22, pow: 0.7, add: 0.45, rise: 0.12, fat: [0.6, 0.3, 0.4], cards: [11, 10], sprig: [0.45, 0.04], wide: 0.4, r0: 0.11 }),
      () => broad(51, PINE, { trunk: 11, limbs: 6, reach: 3.2, rise: 3.6, r0: 0.3, clump: 1.5, leafLong: 0.5, cards: 190, flat: 0.5, twigs: 0 }),
      () => broad(251, PINE, { trunk: 15.5, limbs: 7, reach: 4.2, rise: 3.2, r0: 0.42, clump: 1.75, leafLong: 0.55, cards: 165, flat: 0.45, tier: 0.35, twigs: 0 }),
    ],
  },
  dwarfPine: {
    label: 'Dwarf pine',
    family: 0,
    high: [1, 1.8, 2.5],
    wide: 6,
    calendar: 'cold',
    year: evergreen([1.25, 1.3, 1.05]),
    ages: [
      () => broad(181, DWARF_PINE, { trunk: 0.1, limbs: 4, reach: 0.7, rise: 0.22, r0: 0.11, clump: 0.36, leafLong: 0.28, cards: 70, flat: 0.75, tier: 0.5, twigs: 0 }),
      () => broad(81, DWARF_PINE, { trunk: 0.25, limbs: 6, reach: 1.5, rise: 0.62, r0: 0.11, clump: 0.58, leafLong: 0.32, cards: 80, flat: 0.7, tier: 0.5, twigs: 0 }),
      () => broad(281, DWARF_PINE, { trunk: 0.3, limbs: 8, reach: 2.3, rise: 0.8, r0: 0.15, clump: 0.7, leafLong: 0.34, cards: 70, flat: 0.65, tier: 0.5, twigs: 0 }),
    ],
  },
  blossom: {
    label: 'Small blossoming tree',
    family: 0,
    high: [3, 6, 8],
    wide: 6,
    calendar: 'cold',
    year: [
      { tone: [[1.3, 1.4, 0.9], [1.2, 1.3, 0.88]], leaves: 1, bloom: { colour: [0.93, 0.91, 0.86], share: 0.72 } },
      EVEN,
      { tone: [[2.1, 0.95, 0.6], [1.7, 0.7, 0.5]], leaves: 0.9, fruit: { colour: [0.62, 0.09, 0.07], share: 0.3 } },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0, fruit: { colour: [0.45, 0.07, 0.06], share: 0.16 } },
    ],
    ages: [
      () => broad(183, THORN, { trunk: 0.8, limbs: 4, reach: 0.85, rise: 1.05, r0: 0.11, clump: 0.62, leafLong: 0.21, cards: 100, flat: 0.85, twigs: 6 }),
      () => broad(83, THORN, { trunk: 1.5, limbs: 5, reach: 1.6, rise: 1.8, r0: 0.16, clump: 1, leafLong: 0.22, cards: 210, flat: 0.85 }),
      () => broad(283, THORN, { trunk: 1.9, limbs: 6, reach: 2.1, rise: 2.3, r0: 0.26, clump: 1.25, leafLong: 0.24, cards: 200, flat: 0.85 }),
    ],
  },
  bush: {
    label: 'Leafy bush',
    family: 0,
    high: [1, 2.2, 3],
    wide: 3.2,
    calendar: 'cold',
    year: BUSH_YEAR,
    ages: [
      // An uneven heap leafy to the ground: thin stems from one foot arching out, leaves in heaps at different heights; bare, a fan of rods.
      () => bush(420, { stems: 6, open: 0.5, long: 0.95, thick: 0.02, heaps: 4, heap: 0.32, cards: 26, leafLong: 0.2, leafMat: MAT.beechLeaf, cols: HAZEL, bark: [0.4, 0.33, 0.27] }),
      () => bush(421, { stems: 10, open: 0.5, long: 2.05, thick: 0.035, heaps: 6, heap: 0.55, cards: 40, leafLong: 0.26, leafMat: MAT.beechLeaf, cols: HAZEL, bark: [0.4, 0.33, 0.27] }),
      () => bush(422, { stems: 14, open: 0.55, long: 2.9, thick: 0.05, heaps: 7, heap: 0.75, cards: 46, leafLong: 0.3, leafMat: MAT.beechLeaf, cols: HAZEL, bark: [0.4, 0.33, 0.27] }),
    ],
  },
  dwarfShrub: {
    label: 'Berry shrub',
    family: 0,
    high: [0.15, 0.3, 0.4],
    wide: 1.5,
    calendar: 'cold',
    // (Pale green in spring, its berries blue-black in late summer, crimson to wine in autumn, evergreen under the snow.)
    year: [
      { tone: [[1.1, 1.2, 0.9], [1.05, 1.15, 0.9]], leaves: 1 },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, fruit: { colour: [0.2, 0.18, 0.4], share: 1 }, onBuds: true },
      { tone: [[1.9, 0.7, 0.75], [1.6, 0.55, 0.6]], leaves: 1 },
      { tone: [[0.85, 0.85, 0.85], [0.8, 0.8, 0.82]], leaves: 1 },
    ],
    ages: [
      // A bumpy springy mat: countless thin upright twigs, small leaves all along them, berries.
      () => tuft(430, { patch: 0.3, blades: 40, high: 0.13, foot: 0, spread: 0.2, arch: 0.15, wide: 0.035, cols: BERRY, mat: MAT.birchLeaf, stems: 6, stemHigh: 0.12, headLong: 0.03 }),
      () => tuft(431, { patch: 0.7, blades: 160, high: 0.24, foot: 0, spread: 0.25, arch: 0.2, wide: 0.05, cols: BERRY, mat: MAT.birchLeaf, stems: 30, stemHigh: 0.22, headLong: 0.035 }),
      () => tuft(432, { patch: 1.2, blades: 320, high: 0.32, foot: 0, spread: 0.25, arch: 0.2, wide: 0.06, cols: BERRY, mat: MAT.birchLeaf, stems: 60, stemHigh: 0.3, headLong: 0.04 }),
    ],
  },
  fern: {
    label: 'Wood fern',
    family: 0,
    high: [0.38, 0.65, 0.7],
    wide: 2,
    calendar: 'cold',
    // (Bright green in spring, darker, yellow then brown in autumn, lying flat by winter.)
    year: [
      { tone: [[1.15, 1.25, 0.85], [1.1, 1.2, 0.85]], leaves: 1 },
      EVEN,
      { tone: [[1.5, 1.2, 0.55], [1.55, 0.95, 0.5]], leaves: 0.85 },
      { tone: [[1.4, 0.95, 0.6], [1.3, 0.85, 0.55]], leaves: 0.2 },
    ],
    ages: [
      // A green funnel of feathers from one point, arching over, tips out and down; last year's a brown skirt under it.
      () => palm(440, { tall: 0.02, r0: 0.03, r1: 0.03, bark: [0.3, 0.25, 0.18], crown: { n: 8, up: 1.25, low: 0.45, bend: 1, long: 0.5, wide: 0.12, segs: 5, mat: MAT.fern, cols: FERN } }),
      () => palm(441, { tall: 0.03, r0: 0.04, r1: 0.04, bark: [0.3, 0.25, 0.18], crown: { n: 14, up: 1.2, low: 0.35, bend: 1.1, long: 1, wide: 0.22, segs: 5, mat: MAT.fern, cols: FERN }, skirt: { n: 5, up: 0.15, low: -0.15, bend: 0.4, long: 0.8, cols: DEAD } }),
      () => palm(442, { tall: 0.03, r0: 0.05, r1: 0.05, bark: [0.3, 0.25, 0.18], crown: { n: 18, up: 1.2, low: 0.35, bend: 1.1, long: 1.2, wide: 0.28, segs: 5, mat: MAT.fern, cols: FERN }, skirt: { n: 7, up: 0.15, low: -0.15, bend: 0.4, long: 1, cols: DEAD } }),
    ],
  },
  flowerCup: {
    label: 'Cup flowers',
    family: 0,
    high: [0.2, 0.35, 0.5],
    wide: 0.8,
    calendar: 'cold',
    year: flowering(0, [0.95, 0.85, 0.2], [0.45, 0.42, 0.25]),
    ages: [
      // Thin stems from a low rosette, a cup turned to the sky on each: a clump, then a drift.
      () => flower(450, { form: 'cup', clumps: 1, drift: 0, stems: 4, high: 0.18, head: 0.035, leaves: 6, leafLong: 0.08, cols: MEADOW }),
      () => flower(451, { form: 'cup', clumps: 5, drift: 0.7, stems: 6, high: 0.3, head: 0.04, leaves: 6, leafLong: 0.1, cols: MEADOW }),
      () => flower(452, { form: 'cup', clumps: 12, drift: 1.6, stems: 7, high: 0.42, head: 0.045, leaves: 7, leafLong: 0.12, cols: MEADOW }),
    ],
  },
  flowerSpike: {
    label: 'Spike flowers',
    family: 0,
    high: [0.6, 1.2, 1.7],
    wide: 0.9,
    calendar: 'cold',
    year: flowering(1, [0.8, 0.35, 0.6], [0.88, 0.86, 0.84]),
    ages: [
      // A rod, its top third or half in florets; gone to seed, thin pods and white fluff.
      () => flower(460, { form: 'spike', clumps: 1, drift: 0, stems: 2, high: 0.55, head: 0.18, leaves: 6, leafLong: 0.16, cols: MEADOW }),
      () => flower(461, { form: 'spike', clumps: 3, drift: 0.6, stems: 4, high: 1.1, head: 0.38, leaves: 7, leafLong: 0.22, cols: MEADOW }),
      () => flower(462, { form: 'spike', clumps: 6, drift: 1.2, stems: 5, high: 1.55, head: 0.5, leaves: 8, leafLong: 0.26, cols: MEADOW }),
    ],
  },
  flowerUmbel: {
    label: 'Umbel flowers',
    family: 0,
    high: [0.42, 1.1, 1.5],
    wide: 0.8,
    calendar: 'cold',
    year: flowering(0, [0.92, 0.92, 0.88], [0.42, 0.35, 0.22]),
    ages: [
      // Small flat clouds of white flowers on tall stems.
      () => flower(470, { form: 'umbel', clumps: 1, drift: 0, stems: 3, high: 0.45, head: 0.06, leaves: 6, leafLong: 0.18, cols: MEADOW }),
      () => flower(471, { form: 'umbel', clumps: 3, drift: 0.7, stems: 5, high: 1, head: 0.1, leaves: 7, leafLong: 0.26, cols: MEADOW }),
      () => flower(472, { form: 'umbel', clumps: 6, drift: 1.3, stems: 6, high: 1.38, head: 0.12, leaves: 8, leafLong: 0.3, cols: MEADOW }),
    ],
  },
  flowerGlobe: {
    label: 'Globe flowers',
    family: 0,
    high: [0.11, 0.4, 0.8],
    wide: 0.8,
    calendar: 'cold',
    year: flowering(1, [0.75, 0.35, 0.6], [0.85, 0.85, 0.82]),
    ages: [
      // Round heads all round, clover to thistle.
      () => flower(480, { form: 'globe', clumps: 1, drift: 0, stems: 4, high: 0.12, head: 0.025, leaves: 6, leafLong: 0.06, cols: MEADOW }),
      () => flower(481, { form: 'globe', clumps: 5, drift: 0.7, stems: 5, high: 0.35, head: 0.035, leaves: 6, leafLong: 0.12, cols: MEADOW }),
      () => flower(482, { form: 'globe', clumps: 8, drift: 1.4, stems: 5, high: 0.7, head: 0.05, leaves: 7, leafLong: 0.2, cols: MEADOW }),
    ],
  },
  springCarpet: {
    label: 'Spring carpet',
    family: 0,
    high: [0.15, 0.3, 0.4],
    wide: 4,
    calendar: 'cold',
    // (Three or four weeks before the trees' leaves come, then gone, leaves and all.)
    year: [{ tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.35, 0.4, 0.85], share: 1 }, onBuds: true }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // Bells along one side of nodding stems, a haze of one colour just over the ground.
      () => tuft(490, { patch: 0.8, blades: 70, high: 0.12, foot: 0, spread: 0.45, arch: 0.6, wide: 0.05, cols: SPRING, stems: 16, stemHigh: 0.14, head: MAT.spike, headLong: 0.06 }),
      () => tuft(491, { patch: 2, blades: 260, high: 0.22, foot: 0, spread: 0.45, arch: 0.6, wide: 0.06, cols: SPRING, stems: 70, stemHigh: 0.27, head: MAT.spike, headLong: 0.09 }),
      () => tuft(492, { patch: 2.6, blades: 380, high: 0.28, foot: 0, spread: 0.45, arch: 0.6, wide: 0.065, cols: SPRING, stems: 110, stemHigh: 0.36, head: MAT.spike, headLong: 0.1 }),
    ],
  },
  cushion: {
    label: 'Cushion plant',
    family: 0,
    high: [0.028, 0.09, 0.14],
    wide: 0.35,
    calendar: 'cold',
    year: [EVEN, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.88, 0.45, 0.65], share: 1 } }, EVEN, EVEN],
    ages: [
      // A tight green dome like a stone with a skin, pink stars lying on it at midsummer.
      () => domes(500, { domes: 1, wide: 0.1, high: 0.04, spread: 0, lump: 0.06, skin: CUSHION, mat: MAT.cushion }),
      () => domes(501, { domes: 1, wide: 0.3, high: 0.08, spread: 0, lump: 0.08, skin: CUSHION, mat: MAT.cushion }),
      () => domes(502, { domes: 3, wide: 0.6, high: 0.13, spread: 0.25, lump: 0.1, skin: CUSHION, mat: MAT.cushion }),
    ],
  },
  palePuff: {
    label: 'Pale lichen puffs',
    family: 0,
    high: [0.045, 0.1, 0.13],
    wide: 0.9,
    calendar: 'cold',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // Grey-white sponges packed together.
      () => domes(510, { domes: 3, wide: 0.12, high: 0.06, spread: 0.1, lump: 0.25, skin: LICHEN, mat: MAT.lichen }),
      () => domes(511, { domes: 10, wide: 0.2, high: 0.085, spread: 0.35, lump: 0.25, skin: LICHEN, mat: MAT.lichen }),
      () => domes(512, { domes: 18, wide: 0.25, high: 0.105, spread: 0.6, lump: 0.25, skin: LICHEN, mat: MAT.lichen }),
    ],
  },
  mushroom: {
    label: 'Mushrooms',
    family: 0,
    high: [0.08, 0.14, 0.2],
    wide: 0.4,
    calendar: 'cold',
    // (From the first autumn rains to the first frosts; none else.)
    year: [{ tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }, EVEN, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // Fly agarics, a hand at most: buttons, then domes, then plates.
      () => mushrooms(520, { n: 3, size: 0.06, spread: 0.08, cap: [0.75, 0.12, 0.08], foot: [0.92, 0.9, 0.85], form: 'dome' }),
      () => mushrooms(521, { n: 5, size: 0.1, spread: 0.15, cap: [0.75, 0.12, 0.08], foot: [0.92, 0.9, 0.85], form: 'dome' }),
      () => mushrooms(522, { n: 7, size: 0.14, spread: 0.2, cap: [0.75, 0.12, 0.08], foot: [0.92, 0.9, 0.85], form: 'plate' }),
    ],
  },
  log: {
    label: 'Fallen trunk',
    family: 0,
    high: [0.4, 1.15, 1.6],
    wide: 9,
    calendar: 'cold',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A fallen bough, its bark on; a trunk sunk by a third, moss on its back, its root plate standing up; old, bigger, mossier.
      () => log(530, { long: 3, r: 0.14, bark: [0.4, 0.33, 0.27], stubs: 2, plate: 0, mossy: false }),
      () => log(531, { long: 9, r: 0.3, bark: [0.38, 0.32, 0.26], stubs: 4, plate: 0.95, mossy: true }),
      () => log(532, { long: 13, r: 0.42, bark: [0.36, 0.3, 0.25], stubs: 5, plate: 1.25, mossy: true }),
    ],
  },
  stump: {
    label: 'Stump',
    family: 0,
    high: [0.4, 0.7, 1],
    wide: 1.4,
    calendar: 'cold',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A broken trunk's foot, flaring into its roots, splinters on top, moss on what faces the sky.
      () => stump(540, { high: 0.25, r: 0.15, roots: 4, bark: [0.38, 0.32, 0.26] }),
      () => stump(541, { high: 0.42, r: 0.28, roots: 5, bark: [0.38, 0.32, 0.26] }),
      () => stump(542, { high: 0.75, r: 0.4, roots: 6, bark: [0.36, 0.3, 0.25] }),
    ],
  },
  snag: {
    label: 'Standing dead tree',
    family: 0,
    high: [8, 15, 22],
    wide: 8,
    calendar: 'cold',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A pale grey pole with broken stubs, no twig left.
      () => broad(550, SNAG, { trunk: 6, limbs: 3, reach: 1.4, rise: 2.2, r0: 0.14, clump: 0.6, leafLong: 0.2, cards: 0, twigs: 0 }),
      () => broad(551, SNAG, { trunk: 9, limbs: 4, reach: 3.5, rise: 5.2, r0: 0.35, clump: 1.2, leafLong: 0.3, cards: 0, twigs: 0 }),
      () => broad(552, SNAG, { trunk: 14, limbs: 5, reach: 4, rise: 7.5, r0: 0.5, clump: 1.4, leafLong: 0.3, cards: 0, twigs: 0, grid: 1.3, brackets: 6 }),
    ],
  },
  acacia: {
    label: 'Umbrella thorn',
    family: 1,
    high: [3, 8, 10],
    wide: 14,
    calendar: 'rain',
    // (New leaves and cream puffs of flowers with the first rain; grey-green in the rains; thinner and yellower; nearly bare at the end of the dry
    // season, its coiled pods left.)
    year: [
      { tone: [[1.15, 1.25, 0.9], [1.08, 1.18, 0.86]], leaves: 0.85, bloom: { colour: [0.96, 0.92, 0.7], share: 0.22 } },
      { tone: [[0.96, 1, 0.96], [0.92, 0.96, 0.93]], leaves: 1 },
      { tone: [[1.35, 1.25, 0.78], [1.25, 1.12, 0.72]], leaves: 0.55 },
      { tone: [[1.5, 1.2, 0.72], [1.4, 1.05, 0.66]], leaves: 0.15, fruit: { colour: [0.5, 0.38, 0.24], share: 0.08 } },
    ],
    ages: [
      // A thorny ball below the browsers' reach; a table on a fan of struts, all its limbs ending at one level; old, the plate breaking in two or three.
      () => broad(130, ACACIA, { trunk: 0.4, limbs: 5, reach: 0.95, rise: 1.0, r0: 0.07, clump: 0.72, leafLong: 0.26, cards: 84, flat: 0.85, tier: 0.8, twigs: 4 }),
      () => broad(30, ACACIA, { trunk: 2.4, limbs: 6, reach: 4.6, rise: 2.6, r0: 0.24, clump: 2, leafLong: 0.4, cards: 130, flat: 0.24, tier: 0.22, twigs: 5 }),
      () => broad(230, ACACIA, { trunk: 3.6, limbs: 5, reach: 5.2, rise: 3.4, r0: 0.36, clump: 2.4, leafLong: 0.38, cards: 160, flat: 0.22, tier: 0.18, twigs: 5, grid: 1.3 }),
    ],
  },
  baobab: {
    label: 'Baobab',
    family: 1,
    high: [7, 13, 16],
    wide: 14,
    calendar: 'rain',
    // (Bare some eight months: leaves only in the rains, big white flowers hanging as they come. Its velvet fruit, one on a cord, wants a card of its own.)
    year: [
      { tone: [[1.2, 1.3, 0.9], [1.12, 1.22, 0.86]], leaves: 0.4, bloom: { colour: [0.97, 0.95, 0.9], share: 0.12 } },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1 },
      { tone: [[1.4, 1.25, 0.75], [1.3, 1.1, 0.7]], leaves: 0.3 },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 },
    ],
    ages: [
      // A slim cone like any tree's; a huge bottle of grey folded skin narrowing at once into stubby limbs; old, many stems fused in a ring.
      () => broad(140, BAOBAB, { trunk: 3.6, limbs: 5, reach: 2.4, rise: 1.8, r0: 0.5, clump: 1, leafLong: 0.32, cards: 50, flat: 0.8, twigs: 3, bottle: { stems: 3, swell: 0.08, neck: 0.55 }, limbR: 0.55, grid: 1.5 }),
      () => broad(40, BAOBAB, { trunk: 7.5, limbs: 7, reach: 5, rise: 2.6, r0: 1.9, clump: 1.3, leafLong: 0.34, cards: 70, flat: 0.8, twigs: 3, bottle: { stems: 6, swell: 0.2, neck: 0.42 }, limbR: 0.3, grid: 2.2 }),
      () => broad(240, BAOBAB, { trunk: 8.5, limbs: 8, reach: 6, rise: 3, r0: 2.5, clump: 1.4, leafLong: 0.36, cards: 66, flat: 0.8, twigs: 3, bottle: { stems: 8, swell: 0.24, neck: 0.38 }, limbR: 0.26, grid: 2.6 }),
    ],
  },
  bushTree: {
    label: 'Crooked bush tree',
    family: 1,
    high: [4, 8, 11],
    wide: 6,
    calendar: 'rain',
    // (New leaves red, copper and gold before the rain; green; yellow-brown; bare two to four months.)
    year: [
      { tone: [[1.9, 0.8, 0.55], [1.65, 1.05, 0.5]], leaves: 0.9 },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1 },
      { tone: [[1.6, 1.2, 0.62], [1.45, 0.95, 0.56]], leaves: 0.7 },
      { tone: [[1.55, 0.95, 0.6], [1.4, 0.8, 0.55]], leaves: 0.08 },
    ],
    ages: [
      // A bent stem under a loose small head, every one crooked its own way.
      () => broad(150, BUSH, { trunk: 1.2, limbs: 3, reach: 1.2, rise: 1.2, r0: 0.09, clump: 0.8, leafLong: 0.28, cards: 85, flat: 0.75, crook: 0.14, low: 0.6, twigs: 4 }),
      () => broad(50, BUSH, { trunk: 2.6, limbs: 4, reach: 2, rise: 2.9, r0: 0.2, clump: 1.05, leafLong: 0.32, cards: 130, flat: 0.75, crook: 0.16, low: 0.6, twigs: 5 }),
      () => broad(250, BUSH, { trunk: 3.4, limbs: 5, reach: 2.6, rise: 3.7, r0: 0.3, clump: 1.2, leafLong: 0.34, cards: 125, flat: 0.75, crook: 0.18, low: 0.55, twigs: 5, grid: 1.2 }),
    ],
  },
  thornBush: {
    label: 'Thorn bush',
    family: 1,
    high: [0.9, 2.6, 4],
    wide: 4,
    calendar: 'rain',
    // (Cream flowers before its leaves; small leaves some six weeks; bare and grey the rest.)
    year: [
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0, bloom: { colour: [0.93, 0.88, 0.7], share: 0.45 } },
      { tone: [[1.05, 1.08, 0.9], [1, 1.04, 0.9]], leaves: 1 },
      { tone: [[1.3, 1.2, 0.75], [1.2, 1.12, 0.75]], leaves: 0.25 },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 },
    ],
    ages: [
      // A spiny tuft; a grey dome of crossing zigzag twigs, seen through; old, wider, its middle hollow.
      () => twiggy(310, { ...THORNY, stems: 5, open: 0.55, long: 0.22, thick: 0.02, depth: 3, spread: 1.7, twigs: 3, twigLong: 0.18, leaves: 6, leafLong: 0.13 }),
      () => twiggy(311, { ...THORNY, stems: 7, open: 0.5, long: 0.72, thick: 0.045, depth: 3, spread: 1.7, twigs: 4, twigLong: 0.4, leaves: 7, leafLong: 0.18 }),
      () => twiggy(312, { ...THORNY, stems: 9, open: 0.7, long: 1.25, thick: 0.07, depth: 3, spread: 1.7, twigs: 4, twigLong: 0.5, leaves: 7, leafLong: 0.2 }),
    ],
  },
  greyShrub: {
    label: 'Grey desert shrub',
    family: 1,
    high: [0.6, 1.4, 2.4],
    wide: 1.8,
    calendar: 'rain',
    // (Grey all year; greener, full of yellow flowers after the rain.)
    year: [
      { tone: [[0.95, 1.12, 0.85], [0.92, 1.1, 0.85]], leaves: 1, bloom: { colour: [0.92, 0.78, 0.2], share: 0.25 } },
      { tone: [[0.97, 1.06, 0.9], [0.95, 1.04, 0.9]], leaves: 1 },
      EVEN,
      { tone: [[1.06, 1.04, 1], [1.04, 1.02, 1]], leaves: 0.85 },
    ],
    ages: [
      // An open vase of thin straight stems, a dusting of small leaves at their ends.
      () => twiggy(320, { ...GREY, stems: 7, open: 0.4, long: 0.18, thick: 0.01, depth: 2, spread: 0.9, twigs: 1, twigLong: 0.1, leaves: 5, leafLong: 0.09, straight: true }),
      () => twiggy(321, { ...GREY, stems: 9, open: 0.5, long: 0.46, thick: 0.018, depth: 2, spread: 1, twigs: 1, twigLong: 0.16, leaves: 6, leafLong: 0.12, straight: true }),
      () => twiggy(322, { ...GREY, stems: 12, open: 0.65, long: 0.8, thick: 0.03, depth: 2, spread: 1, twigs: 2, twigLong: 0.22, leaves: 6, leafLong: 0.14, straight: true }),
    ],
  },
  wandShrub: {
    label: 'Wand shrub',
    family: 1,
    high: [1.6, 3.8, 4.6],
    wide: 3,
    calendar: 'rain',
    // (Bare grey rods most of the year; red flowers at their tips, then leaves all along them within days of a rain.)
    year: [
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.86, 0.18, 0.12], share: 1 }, onBuds: true },
      EVEN,
      { tone: [[1.3, 1.15, 0.7], [1.2, 1.1, 0.7]], leaves: 0.3 },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 },
    ],
    ages: [
      // Straight thorny rods from one foot, fanning out a little.
      () => twiggy(330, { ...WAND, stems: 14, open: 0.3, long: 1.4, thick: 0.015, depth: 0, spread: 0, twigs: 0, twigLong: 0.1, along: 4, tips: 2, straight: true }),
      () => twiggy(331, { ...WAND, stems: 45, open: 0.4, long: 3.3, thick: 0.025, depth: 0, spread: 0, twigs: 0, twigLong: 0.1, along: 6, tips: 3, straight: true }),
      () => twiggy(332, { ...WAND, stems: 60, open: 0.45, long: 4, thick: 0.03, depth: 0, spread: 0, twigs: 0, twigLong: 0.1, along: 7, tips: 3, straight: true }),
    ],
  },
  saxaul: {
    label: 'Saxaul',
    family: 1,
    high: [2, 4, 6],
    wide: 4,
    calendar: 'cold',
    // (Green thread-like twigs, some of them shed in autumn and winter.)
    year: [EVEN, EVEN, { tone: [[1.15, 1.1, 0.8], [1.1, 1.05, 0.8]], leaves: 0.8 }, { tone: [[1.05, 1, 0.9], [1, 0.98, 0.9]], leaves: 0.55 }],
    ages: [
      // A twisted grey trunk, forking twigs, green threads hanging from them: the thorn bush on a trunk.
      () => twiggy(340, { ...SAXAUL, trunk: 0.4, trunkR: 0.05, stems: 4, open: 0.55, long: 0.45, thick: 0.03, depth: 2, spread: 1.3, twigs: 2, twigLong: 0.3, leaves: 6, leafLong: 0.3, droop: 0.6 }),
      () => twiggy(341, { ...SAXAUL, trunk: 1.2, trunkR: 0.12, stems: 5, open: 0.65, long: 1.1, thick: 0.07, depth: 2, spread: 1.4, twigs: 2, twigLong: 0.4, leaves: 7, leafLong: 0.4, droop: 0.6 }),
      () => twiggy(342, { ...SAXAUL, trunk: 1.8, trunkR: 0.2, stems: 6, open: 0.7, long: 1.6, thick: 0.1, depth: 2, spread: 1.4, twigs: 2, twigLong: 0.5, leaves: 7, leafLong: 0.45, droop: 0.6 }),
    ],
  },
  columnCactus: {
    label: 'Column cactus',
    family: 1,
    high: [2, 8, 13],
    wide: 2,
    calendar: 'rain',
    // (Green always; white flowers at its tips, then red fruit.)
    year: [
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.94, 0.93, 0.86], share: 1 }, onBuds: true },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, fruit: { colour: [0.75, 0.15, 0.15], share: 1 }, onBuds: true },
      EVEN,
      EVEN,
    ],
    ages: [
      // A single post for decades; arms only then, out a hand's breadth and raised; old, more of them.
      () => cactus(350, { tall: 2, r: 0.18, ribs: 14, depth: 0.12, skin: SAGUARO, tips: 3 }),
      () => cactus(351, { tall: 8, r: 0.3, ribs: 16, depth: 0.1, skin: SAGUARO, arms: 3, armAt: [0.4, 0.6], armR: 0.2, armUp: 2.2, tips: 4 }),
      () => cactus(352, { tall: 13, r: 0.36, ribs: 18, depth: 0.1, skin: SAGUARO, arms: 6, armAt: [0.35, 0.6], armR: 0.24, armUp: 3.4, tips: 4 }),
    ],
  },
  barrelCactus: {
    label: 'Barrel cactus',
    family: 1,
    high: [0.35, 1, 1.6],
    wide: 0.7,
    calendar: 'rain',
    // (A crown of yellow flowers on its top, then yellow fruit.)
    year: [
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.95, 0.75, 0.2], share: 1 }, onBuds: true },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, fruit: { colour: [0.88, 0.8, 0.3], share: 1 }, onBuds: true },
      EVEN,
      EVEN,
    ],
    ages: [
      // A ribbed drum, leaning to the sun's side when old.
      () => cactus(360, { tall: 0.3, r: 0.18, ribs: 14, depth: 0.16, skin: BARREL, dome: 0.55, tips: 6 }),
      () => cactus(361, { tall: 1, r: 0.33, ribs: 20, depth: 0.14, skin: BARREL, dome: 0.5, tips: 10 }),
      () => cactus(362, { tall: 1.6, r: 0.36, ribs: 24, depth: 0.14, skin: BARREL, dome: 0.5, lean: 0.25, tips: 10 }),
    ],
  },
  padCactus: {
    label: 'Prickly pear',
    family: 1,
    high: [0.6, 1.2, 2],
    wide: 1.4,
    calendar: 'rain',
    // (Yellow flowers along its rims, then purple fruit.)
    year: [
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.95, 0.82, 0.25], share: 1 }, onBuds: true },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, fruit: { colour: [0.5, 0.15, 0.32], share: 1 }, onBuds: true },
      EVEN,
      EVEN,
    ],
    ages: [
      // A heap of oval pads, each from the last one's rim, turned any way; wider than high.
      () => pads(370, { pads: 8, long: 0.2, wide: 0.15, skin: PEAR, spread: 1.2, tips: 1 }),
      () => pads(371, { pads: 40, long: 0.26, wide: 0.18, skin: PEAR, spread: 1.2, tips: 2 }),
      () => pads(372, { pads: 80, long: 0.3, wide: 0.2, skin: PEAR, spread: 1.2, tips: 2 }),
    ],
  },
  spikyRosette: {
    label: 'Agave',
    family: 1,
    high: [0.5, 1.2, 6],
    wide: 2.2,
    calendar: 'rain',
    // (Blue-grey always, redder when dry; once in its life a mast, yellow plates on it.)
    year: [
      EVEN,
      EVEN,
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.95, 0.8, 0.25], share: 1 }, onBuds: true },
      { tone: [[1.12, 0.98, 0.95], [1.08, 0.96, 0.94]], leaves: 1 },
    ],
    ages: [
      // A burst of stiff swords from one point, upright to level; old, its mast.
      () => palm(380, { tall: 0.05, r0: 0.08, r1: 0.08, bark: [0.45, 0.42, 0.33], crown: { n: 16, up: 1.4, low: 0.2, bend: -0.1, long: 0.38, wide: 0.07, segs: 2, mat: MAT.strap, cols: AGAVE, stiff: true } }),
      () => palm(381, { tall: 0.08, r0: 0.12, r1: 0.12, bark: [0.45, 0.42, 0.33], crown: { n: 26, up: 1.45, low: 0.12, bend: -0.15, long: 1.15, wide: 0.11, segs: 2, mat: MAT.strap, cols: AGAVE, stiff: true } }),
      () => palm(382, { tall: 0.08, r0: 0.13, r1: 0.13, bark: [0.45, 0.42, 0.33], crown: { n: 30, up: 1.45, low: 0.1, bend: -0.15, long: 1.25, wide: 0.12, segs: 2, mat: MAT.strap, cols: AGAVE, stiff: true }, mast: { high: 5.6, arms: 9 } }),
    ],
  },
  tussock: {
    label: 'Tussock',
    family: 1,
    high: [0.35, 0.65, 0.85],
    wide: 0.8,
    calendar: 'rain',
    year: GRASS_YEAR,
    ages: [
      // A fountain of blades, upright in the middle, arching over at its rim, dead ones a skirt; its seed stems half as high again.
      () => tuft(390, { blades: 14, high: 0.3, foot: 0.06, spread: 0.7, arch: 0.6, wide: 0.06, cols: TUSSOCK, dead: 0.1, deadCol: STRAW }),
      () => tuft(391, { blades: 26, high: 0.45, foot: 0.1, spread: 0.85, arch: 0.8, wide: 0.08, cols: TUSSOCK, dead: 0.2, deadCol: STRAW, stems: 6, stemHigh: 0.62 }),
      () => tuft(392, { blades: 34, high: 0.58, foot: 0.14, spread: 0.9, arch: 0.85, wide: 0.09, cols: TUSSOCK, dead: 0.3, deadCol: STRAW, stems: 9, stemHigh: 0.82 }),
    ],
  },
  savannaGrass: {
    label: 'Savanna grass, a patch',
    family: 1,
    high: [0.35, 0.75, 0.9],
    wide: 5,
    calendar: 'rain',
    year: GRASS_YEAR,
    ages: [
      // Canes and long blades to the thigh at most, heads drooping: a patch of it, 5 m across.
      () => tuft(400, { patch: 2.5, blades: 260, high: 0.33, foot: 0, spread: 0.3, arch: 0.5, wide: 0.07, cols: GRASS, dead: 0.05, deadCol: STRAW }),
      () => tuft(401, { patch: 2.5, blades: 360, high: 0.5, foot: 0, spread: 0.35, arch: 0.6, wide: 0.08, cols: GRASS, dead: 0.1, deadCol: STRAW, stems: 60, stemHigh: 0.74 }),
      () => tuft(402, { patch: 2.5, blades: 420, high: 0.62, foot: 0, spread: 0.4, arch: 0.7, wide: 0.09, cols: GRASS, dead: 0.15, deadCol: STRAW, stems: 90, stemHigh: 0.88 }),
    ],
  },
  termiteMound: {
    label: 'Termite mound',
    family: 1,
    high: [1, 2.6, 4.5],
    wide: 3,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // Red earth: a low cone; a tall one with buttresses at its foot, a spire off its shoulder; old, taller, two spires.
      () => mound(410, { high: 1, wide: 1.3, lobes: 3, spires: 0, earth: EARTH }),
      () => mound(411, { high: 2.6, wide: 2.2, lobes: 5, spires: 1, earth: EARTH }),
      () => mound(412, { high: 4.5, wide: 3, lobes: 6, spires: 2, earth: EARTH }),
    ],
  },
  bigPaddle: {
    label: 'Banana',
    family: 2,
    high: [1.5, 3.8, 5.4],
    wide: 5,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A false trunk of rolled leaf-feet, no wood; a few enormous oars from its top, pale midribs, torn into strips; the old ones bent and brown.
      () => palm(570, { tall: 0.6, r0: 0.08, r1: 0.07, bark: [0.42, 0.45, 0.25], barkMat: MAT.spruceBark, crown: { n: 6, up: 1.4, low: 0.4, bend: 1.1, long: 1.3, wide: 0.22, segs: 6, mat: MAT.paddle, cols: [[0.36, 0.55, 0.2], [0.28, 0.45, 0.16]] } }),
      () => palm(571, { tall: 2.2, r0: 0.15, r1: 0.12, bark: [0.42, 0.45, 0.25], barkMat: MAT.spruceBark, crown: { n: 9, up: 1.4, low: 0.25, bend: 1.3, long: 2.5, wide: 0.32, segs: 7, mat: MAT.paddle, cols: [[0.36, 0.55, 0.2], [0.28, 0.45, 0.16]] }, skirt: { n: 3, up: -0.5, low: -1.1, bend: 0.6, long: 1.8, cols: DEAD } }),
      () => palm(572, { tall: 3.4, r0: 0.2, r1: 0.15, bark: [0.42, 0.45, 0.25], barkMat: MAT.spruceBark, crown: { n: 11, up: 1.4, low: 0.25, bend: 1.3, long: 3.4, wide: 0.4, segs: 7, mat: MAT.paddle, cols: [[0.36, 0.55, 0.2], [0.28, 0.45, 0.16]] }, skirt: { n: 4, up: -0.5, low: -1.2, bend: 0.6, long: 2.4, cols: DEAD } }),
    ],
  },
  bigHeart: {
    label: 'Elephant ear',
    family: 2,
    high: [0.6, 1.4, 2],
    wide: 2.6,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // Shields held up at a slant, each on its own stalk from one point at the ground, the blade hanging from the stalk's end, its point down.
      () => palm(580, { tall: 0.04, r0: 0.05, r1: 0.05, bark: [0.3, 0.4, 0.2], crown: { n: 5, up: 1.3, low: 0.7, bend: 0.25, long: 0.9, wide: 0.22, segs: 3, mat: MAT.heart, stalk: 0.6, thick: 0.015, hang: 0.6, cols: [[0.3, 0.5, 0.2], [0.24, 0.42, 0.16]] } }),
      () => palm(581, { tall: 0.05, r0: 0.08, r1: 0.08, bark: [0.3, 0.4, 0.2], crown: { n: 7, up: 1.35, low: 0.6, bend: 0.3, long: 2, wide: 0.42, segs: 3, mat: MAT.heart, stalk: 0.6, thick: 0.025, hang: 0.65, cols: [[0.3, 0.5, 0.2], [0.24, 0.42, 0.16]] } }),
      () => palm(582, { tall: 0.06, r0: 0.1, r1: 0.1, bark: [0.3, 0.4, 0.2], crown: { n: 9, up: 1.35, low: 0.6, bend: 0.3, long: 2.9, wide: 0.55, segs: 3, mat: MAT.heart, stalk: 0.6, thick: 0.035, hang: 0.65, cols: [[0.3, 0.5, 0.2], [0.24, 0.42, 0.16]] } }),
    ],
  },
  beachCreeper: {
    label: 'Beach creeper',
    family: 2,
    high: [0.06, 0.08, 0.11],
    wide: 8,
    calendar: 'rain',
    // (Evergreen; pink trumpets in the rains.)
    year: [EVEN, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.85, 0.4, 0.65], share: 1 }, onBuds: true }, EVEN, EVEN],
    ages: [
      // Green cords laid down the sand, rooting as they go, two-lobed thick leaves along them.
      () => runners(590, { runners: 3, long: 1.5, leaves: 8, leafLong: 0.06, flowers: 1, cols: [[0.34, 0.5, 0.2], [0.27, 0.42, 0.16]] }),
      () => runners(591, { runners: 6, long: 4, leaves: 22, leafLong: 0.09, flowers: 3, cols: [[0.34, 0.5, 0.2], [0.27, 0.42, 0.16]] }),
      () => runners(592, { runners: 9, long: 7, leaves: 34, leafLong: 0.12, flowers: 4, cols: [[0.34, 0.5, 0.2], [0.27, 0.42, 0.16]] }),
    ],
  },
  driftwood: {
    label: 'Driftwood',
    family: 2,
    high: [0.31, 1, 1.3],
    wide: 8,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // Silver-grey, worn smooth, no bark, its roots like antlers.
      () => log(600, { long: 1.6, r: 0.08, bark: [0.72, 0.7, 0.66], stubs: 2, plate: 0, mossy: false, barkMat: MAT.beech }),
      () => log(601, { long: 5, r: 0.2, bark: [0.72, 0.7, 0.66], stubs: 3, plate: 0, mossy: false, barkMat: MAT.beech, antlers: 5 }),
      () => log(602, { long: 9, r: 0.32, bark: [0.74, 0.72, 0.68], stubs: 4, plate: 0, mossy: false, barkMat: MAT.beech, antlers: 7 }),
    ],
  },
  weedLine: {
    label: 'Weed line',
    family: 2,
    high: [0.06, 0.09, 0.12],
    wide: 6,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A wavy dark line along the tide's edge, black-brown and crisp, red and green bits in it.
      () => wrack(610, { pile: 0.01, long: 2, wide: 0.15, cards: 14, cols: [[0.2, 0.16, 0.1], [0.42, 0.14, 0.12], [0.22, 0.34, 0.14]] }),
      () => wrack(611, { pile: 0.04, long: 5, wide: 0.3, cards: 45, cols: [[0.2, 0.16, 0.1], [0.42, 0.14, 0.12], [0.22, 0.34, 0.14]] }),
      () => wrack(612, { pile: 0.08, long: 8, wide: 0.45, cards: 90, cols: [[0.2, 0.16, 0.1], [0.42, 0.14, 0.12], [0.22, 0.34, 0.14]] }),
    ],
  },
  glasswort: {
    label: 'Glasswort',
    family: 3,
    high: [0.08, 0.19, 0.29],
    wide: 0.55,
    calendar: 'cold',
    // (Bright green; red to purple in autumn; brown sticks in winter.)
    year: [
      { tone: [[1.05, 1.15, 0.95], [1.1, 1.18, 0.95]], leaves: 1 },
      EVEN,
      { tone: [[2, 0.5, 1.9], [1.8, 0.45, 2.3]], leaves: 1 },
      { tone: [[1.5, 0.85, 0.85], [1.4, 0.8, 0.8]], leaves: 1 },
    ],
    ages: [
      // Fat green beads in strings, branched like a candlestick, no leaf: a low fleshy mat with bare salt between.
      () => beads(560, { candles: 6, joints: 3, high: 0.09, r: 0.012, patch: 0.15, cols: [[0.38, 0.58, 0.22], [0.3, 0.48, 0.18]] }),
      () => beads(561, { candles: 10, joints: 4, high: 0.19, r: 0.016, patch: 0.5, cols: [[0.38, 0.58, 0.22], [0.3, 0.48, 0.18]] }),
      () => beads(562, { candles: 18, joints: 5, high: 0.3, r: 0.019, patch: 0.85, cols: [[0.38, 0.58, 0.22], [0.3, 0.48, 0.18]] }),
    ],
  },
  cottonGrass: {
    label: 'Cotton grass',
    family: 4,
    high: [0.25, 0.45, 0.6],
    wide: 0.6,
    calendar: 'cold',
    // (Its white tufts some five weeks of early summer; its leaves red-brown in autumn.)
    year: [
      EVEN,
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.95, 0.95, 0.93], share: 1 }, onBuds: true },
      { tone: [[1.7, 0.95, 0.75], [1.6, 0.85, 0.7]], leaves: 1 },
      { tone: [[1.6, 1.4, 1.1], [1.5, 1.35, 1.1]], leaves: 1 },
    ],
    ages: [
      // A tussock of thread-thin leaves, stems over it, one white tuft on each: white dots floating over the ground.
      () => tuft(620, { blades: 10, high: 0.18, foot: 0.05, spread: 0.6, arch: 0.6, wide: 0.03, cols: [[0.36, 0.48, 0.2], [0.28, 0.4, 0.16]], dead: 0.15, deadCol: [0.55, 0.5, 0.38], stems: 5, stemHigh: 0.23, head: MAT.globe, headLong: 0.04 }),
      () => tuft(621, { blades: 18, high: 0.3, foot: 0.09, spread: 0.7, arch: 0.7, wide: 0.035, cols: [[0.36, 0.48, 0.2], [0.28, 0.4, 0.16]], dead: 0.2, deadCol: [0.55, 0.5, 0.38], stems: 11, stemHigh: 0.42, head: MAT.globe, headLong: 0.045 }),
      () => tuft(622, { blades: 24, high: 0.38, foot: 0.13, spread: 0.75, arch: 0.75, wide: 0.04, cols: [[0.36, 0.48, 0.2], [0.28, 0.4, 0.16]], dead: 0.25, deadCol: [0.55, 0.5, 0.38], stems: 15, stemHigh: 0.57, head: MAT.globe, headLong: 0.05 }),
    ],
  },
  featherGrass: {
    label: 'Feather grass',
    family: 4,
    high: [0.25, 0.5, 0.72],
    wide: 0.9,
    calendar: 'cold',
    // (Green; silver plumes from late spring to midsummer; straw; grey.)
    year: [
      EVEN,
      { tone: [[1.05, 1.05, 0.95], [1.05, 1.05, 0.95]], leaves: 1, bloom: { colour: [0.86, 0.87, 0.83], share: 1 }, onBuds: true },
      { tone: [[1.95, 1.25, 1.5], [2.1, 1.32, 1.6]], leaves: 1, fruit: { colour: [0.76, 0.69, 0.46], share: 1 }, onBuds: true },
      { tone: [[1.6, 1.5, 1.6], [1.6, 1.5, 1.7]], leaves: 1 },
    ],
    ages: [
      // The bunch grass, its stems ending in long curved silver plumes: a shining mist to the knee.
      () => tuft(630, { blades: 14, high: 0.22, foot: 0.06, spread: 0.7, arch: 0.7, wide: 0.05, cols: TUSSOCK, dead: 0.15, deadCol: STRAW, stems: 6, stemHigh: 0.26, head: MAT.spike, headLong: 0.12, headWide: 0.12 }),
      () => tuft(631, { blades: 24, high: 0.36, foot: 0.1, spread: 0.85, arch: 0.8, wide: 0.06, cols: TUSSOCK, dead: 0.2, deadCol: STRAW, stems: 14, stemHigh: 0.5, head: MAT.spike, headLong: 0.18, headWide: 0.12 }),
      () => tuft(632, { blades: 30, high: 0.46, foot: 0.14, spread: 0.9, arch: 0.85, wide: 0.07, cols: TUSSOCK, dead: 0.25, deadCol: STRAW, stems: 20, stemHigh: 0.72, head: MAT.spike, headLong: 0.22, headWide: 0.12 }),
    ],
  },
  giantRosette: {
    label: 'Giant rosette',
    family: 4,
    high: [1, 2.8, 4.5],
    wide: 1.6,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A monk in a brown robe with a pale green head: a short fat trunk wrapped in its own dead leaves, a rosette of woolly silver straps on top.
      () => palm(640, { tall: 0.4, r0: 0.16, r1: 0.14, bark: [0.3, 0.25, 0.2], crown: { n: 36, up: 1.5, low: 0.2, bend: -0.05, long: 0.5, wide: 0.07, segs: 2, mat: MAT.strap, cols: [[0.66, 0.72, 0.58], [0.55, 0.62, 0.48]], stiff: true }, robe: { rings: 2, n: 14, long: 0.45, cols: [[0.45, 0.36, 0.25], [0.34, 0.27, 0.19]] } }),
      () => palm(641, { tall: 2.2, r0: 0.3, r1: 0.26, bark: [0.3, 0.25, 0.2], crown: { n: 60, up: 1.5, low: 0.15, bend: -0.05, long: 0.62, wide: 0.08, segs: 2, mat: MAT.strap, cols: [[0.66, 0.72, 0.58], [0.55, 0.62, 0.48]], stiff: true }, robe: { rings: 6, n: 18, long: 0.55, cols: [[0.45, 0.36, 0.25], [0.34, 0.27, 0.19]] } }),
      () => palm(642, { tall: 3.8, r0: 0.36, r1: 0.3, bark: [0.3, 0.25, 0.2], crown: { n: 70, up: 1.5, low: 0.15, bend: -0.05, long: 0.7, wide: 0.08, segs: 2, mat: MAT.strap, cols: [[0.66, 0.72, 0.58], [0.55, 0.62, 0.48]], stiff: true }, robe: { rings: 9, n: 20, long: 0.6, cols: [[0.45, 0.36, 0.25], [0.34, 0.27, 0.19]] } }),
    ],
  },
  tumbleweed: {
    label: 'Tumbleweed',
    family: 4,
    high: [0.33, 0.6, 0.85],
    wide: 0.75,
    calendar: 'cold',
    // (Green and rooted in summer; straw or red-brown, loose, the rest.)
    year: [{ tone: [[1, 1, 1], [1, 1, 1]], leaves: 0.6 }, EVEN, { tone: [[1.6, 1.1, 0.7], [1.5, 1, 0.65]], leaves: 0.2 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // A round tangle with no foot.
      () => twiggy(650, { ball: true, stems: 10, open: 0, long: 0.07, thick: 0.006, depth: 1, spread: 1.6, bark: [0.6, 0.5, 0.36], twigs: 3, twigLong: 0.05, twigCol: [0.62, 0.52, 0.38], leaves: 3, leafLong: 0.05, leafMat: MAT.needles, cols: [[0.36, 0.48, 0.22], [0.3, 0.4, 0.18]] }),
      () => twiggy(651, { ball: true, stems: 12, open: 0, long: 0.13, thick: 0.008, depth: 1, spread: 1.6, bark: [0.6, 0.5, 0.36], twigs: 3, twigLong: 0.09, twigCol: [0.62, 0.52, 0.38], leaves: 3, leafLong: 0.07, leafMat: MAT.needles, cols: [[0.36, 0.48, 0.22], [0.3, 0.4, 0.18]] }),
      () => twiggy(652, { ball: true, stems: 14, open: 0, long: 0.2, thick: 0.01, depth: 1, spread: 1.6, bark: [0.6, 0.5, 0.36], twigs: 3, twigLong: 0.12, twigCol: [0.62, 0.52, 0.38], leaves: 3, leafLong: 0.08, leafMat: MAT.needles, cols: [[0.36, 0.48, 0.22], [0.3, 0.4, 0.18]] }),
    ],
  },
  olive: {
    label: 'Olive', family: 5, high: [3.2, 6.5, 7.5], wide: 7, calendar: 'cold',
    // (The same all year, grey-green over, white under; cream flowers in spring; black fruit in winter.)
    year: [{ tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.9, 0.88, 0.75], share: 0.15 } }, EVEN, EVEN, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, fruit: { colour: [0.15, 0.12, 0.15], share: 0.12 } }],
    ages: [
      // A silver cloud on a twisted stump: a short bulging trunk splitting low, limbs at 40 to 60°, leaves in loose round heaps.
      () => broad(660, OLIVE, { trunk: 0.8, limbs: 4, reach: 1, rise: 0.9, r0: 0.12, clump: 0.7, leafLong: 0.26, cards: 90, flat: 0.75, crook: 0.2, twigs: 3 }),
      () => broad(661, OLIVE, { trunk: 1.3, limbs: 5, reach: 2.3, rise: 1.9, r0: 0.45, clump: 1.15, leafLong: 0.3, cards: 160, flat: 0.75, crook: 0.25, twigs: 4 }),
      () => broad(662, OLIVE, { trunk: 1.6, limbs: 6, reach: 2.8, rise: 2.4, r0: 0.7, clump: 1.3, leafLong: 0.32, cards: 160, flat: 0.75, crook: 0.3, twigs: 4, grid: 1.3 }),
    ],
  },
  stonePine: {
    label: 'Stone pine', family: 5, high: [4.5, 14, 20], wide: 14, calendar: 'cold',
    year: evergreen([1.15, 1.2, 1]),
    ages: [
      // A blue-green ball on the ground; then a dark parasol on a red mast, all its limbs from one height, flat below, domed above.
      () => broad(670, STONE, { trunk: 0.8, limbs: 5, reach: 1.2, rise: 1.2, r0: 0.12, clump: 1, leafLong: 0.38, cards: 70, flat: 0.8, twigs: 3 }),
      () => broad(671, STONE, { trunk: 8, low: 0.92, limbs: 6, reach: 4.4, rise: 3, r0: 0.36, clump: 2.6, leafLong: 0.45, cards: 120, flat: 0.42, tier: 0.45, twigs: 4, grid: 1.4 }),
      () => broad(672, STONE, { trunk: 12, low: 0.92, limbs: 7, reach: 5.5, rise: 3.4, r0: 0.5, clump: 3, leafLong: 0.5, cards: 120, flat: 0.4, tier: 0.4, twigs: 4, grid: 1.8 }),
    ],
  },
  cypress: {
    label: 'Cypress', family: 5, high: [5.5, 19, 25], wide: 3.2, calendar: 'cold',
    year: evergreen([1.1, 1.15, 1]),
    ages: [
      // A black flame: one hidden stem, all its twigs rising steeply against it, green to the ground.
      () => conifer(680, { ...CYPRESS, tall: 4, from: 0.02, top: 0.97, per: 2.4, n: [4, 3], long: 0.06, pow: 0.5, add: 0.25, rise: 0.9, fat: [1, 0.8, 0.9], cards: [9, 5], sprig: [0.26, 0.02], wide: 0.45, r0: 0.08 }),
      () => conifer(681, { ...CYPRESS, tall: 18, from: 0.02, top: 0.97, per: 1.1, n: [4, 3], long: 0.04, pow: 0.5, add: 0.25, rise: 0.9, fat: [1, 0.8, 0.9], cards: [10, 5], sprig: [0.38, 0.02], wide: 0.45, r0: 0.25 }),
      () => conifer(682, { ...CYPRESS, tall: 24, from: 0.03, top: 0.97, per: 0.9, n: [4, 3], long: 0.045, pow: 0.5, add: 0.25, rise: 0.85, fat: [1, 0.8, 0.9], cards: [10, 5], sprig: [0.42, 0.02], wide: 0.45, r0: 0.35 }),
    ],
  },
  laurel: {
    label: 'Laurel', family: 5, high: [5.2, 13, 18], wide: 11, calendar: 'cold',
    // (The same; lime new leaves in spring.)
    year: [{ tone: [[1, 1, 1], [1.5, 1.6, 0.9]], leaves: 1 }, EVEN, EVEN, EVEN],
    ages: [
      // A dense round head, nearly black, shining: leaves thick on the outside only.
      () => broad(690, LAUREL, { trunk: 1.4, limbs: 4, reach: 1.2, rise: 1.6, r0: 0.1, clump: 1, leafLong: 0.3, cards: 110, flat: 0.9, twigs: 3 }),
      () => broad(691, LAUREL, { trunk: 3.5, limbs: 5, reach: 3.2, rise: 4, r0: 0.32, clump: 2.1, leafLong: 0.42, cards: 230, flat: 0.9, twigs: 4, grid: 1.3 }),
      () => broad(692, LAUREL, { trunk: 5, limbs: 6, reach: 4, rise: 6, r0: 0.45, clump: 2.4, leafLong: 0.45, cards: 220, flat: 0.9, twigs: 4, grid: 1.6 }),
    ],
  },
  gum: {
    label: 'Gum tree', family: 5, high: [8, 30, 45], wide: 14, calendar: 'cold',
    year: [EVEN, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.92, 0.9, 0.78], share: 0.08 } }, EVEN, EVEN],
    ages: [
      // A pale column, limbs forking far out, bundles of hanging leaves at the ends of long pale arms: its crown open but a grey-green mass over the upper
      // third, as wide as a third of its height (its narrow leaves, a quarter of a laurel's on as many cards, had left it a sparse tuft: twice the cards).
      () => broad(700, GUM, { trunk: 4, limbs: 3, reach: 2, rise: 2.6, r0: 0.14, clump: 1.2, leafLong: 0.42, cards: 90, flat: 0.62, weep: 0.4, twigs: 3 }),
      () => broad(701, GUM, { trunk: 14, limbs: 5, reach: 5, rise: 8.5, r0: 0.6, clump: 2.3, leafLong: 0.55, cards: 300, flat: 0.62, weep: 0.45, twigs: 4, grid: 1.8 }),
      () => broad(702, GUM, { trunk: 22, limbs: 6, reach: 8, rise: 11.5, r0: 0.9, clump: 3, leafLong: 0.6, cards: 320, flat: 0.62, weep: 0.45, twigs: 4, grid: 2.4 }),
    ],
  },
  giantFir: {
    label: 'Giant fir', family: 5, high: [10, 52, 70], wide: 17, calendar: 'cold',
    year: evergreen([1.15, 1.25, 1]),
    ages: [
      // A spruce among ferns; then a column going up out of sight, no green for its first 20 m, boughs level or drooping in uneven storeys.
      () => conifer(710, { ...FIR, tall: 10, from: 0.12, top: 0.95, per: 0.9, n: [5, 3], long: 0.18, pow: 0.7, add: 0.4, rise: -0.05, fat: [0.6, 0.2, 0.35], cards: [8, 5], sprig: [0.6, 0.03], wide: 0.3, r0: 0.18 }),
      () => conifer(711, { ...FIR, tall: 52, from: 0.38, top: 0.96, per: 0.24, n: [5, 3], long: 0.1, pow: 0.6, add: 0.6, rise: -0.08, fat: [0.8, 0.3, 0.45], cards: [3, 1.4], sprig: [1.7, 0.02], wide: 0.3, r0: 1.15, ragged: 0.4 }),
      () => conifer(712, { ...FIR, tall: 70, from: 0.42, top: 0.96, per: 0.2, n: [5, 3], long: 0.09, pow: 0.6, add: 0.6, rise: -0.1, fat: [0.8, 0.3, 0.45], cards: [3, 1.4], sprig: [1.8, 0.02], wide: 0.3, r0: 1.6, ragged: 0.5 }),
    ],
  },
  mossMaple: {
    label: 'Moss maple', family: 5, high: [5.5, 17, 22], wide: 16, calendar: 'cold',
    // (Lime in spring; green; clear gold in autumn; bare in winter, all moss.)
    year: [{ tone: [[1.3, 1.4, 0.9], [1.25, 1.35, 0.9]], leaves: 0.9 }, EVEN, { tone: [[2.1, 1.7, 0.5], [2.3, 1.6, 0.45]], leaves: 0.8 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // A many-armed tree in green fleece: long limbs arching over, moss on them as thick as an arm, beards, ferns standing on its limbs.
      () => broad(720, MAPLE, { trunk: 1.6, limbs: 4, reach: 1.8, rise: 1.8, r0: 0.15, clump: 1, leafLong: 0.45, cards: 40, flat: 0.6, twigs: 3, beards: 8 }),
      () => broad(721, MAPLE, { trunk: 5, limbs: 5, reach: 5, rise: 6.2, r0: 0.42, clump: 2, leafLong: 0.55, cards: 90, flat: 0.6, twigs: 4, grid: 1.4, beards: 40, perched: 6 }),
      () => broad(722, MAPLE, { trunk: 6.5, limbs: 6, reach: 6, rise: 8, r0: 0.6, clump: 2.3, leafLong: 0.6, cards: 90, flat: 0.6, twigs: 4, grid: 1.8, beards: 55, perched: 8 }),
    ],
  },
  heather: {
    label: 'Heather', family: 5, high: [0.15, 0.35, 0.5], wide: 1.4, calendar: 'cold',
    // (Dark olive; purple-pink in late summer; its rust-brown flowers kept all winter.)
    year: [EVEN, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.72, 0.38, 0.62], share: 1 }, onBuds: true }, { tone: [[1.1, 1, 0.9], [1.1, 1, 0.9]], leaves: 1, fruit: { colour: [0.5, 0.3, 0.22], share: 1 }, onBuds: true }, { tone: [[1.15, 0.95, 0.85], [1.1, 0.9, 0.8]], leaves: 1, fruit: { colour: [0.42, 0.27, 0.2], share: 1 }, onBuds: true }],
    ages: [
      // A lumpy springy blanket: wiry twigs set with scales, tiny bells along their ends.
      () => tuft(730, { patch: 0.18, blades: 50, high: 0.13, foot: 0, spread: 0.5, arch: 0.3, wide: 0.03, cols: [[0.25, 0.32, 0.15], [0.19, 0.25, 0.12]], mat: MAT.needles, stems: 16, stemHigh: 0.14, head: MAT.spike, headLong: 0.05, headWide: 0.25 }),
      () => tuft(731, { patch: 0.45, blades: 160, high: 0.3, foot: 0, spread: 0.5, arch: 0.3, wide: 0.04, cols: [[0.25, 0.32, 0.15], [0.19, 0.25, 0.12]], mat: MAT.needles, stems: 60, stemHigh: 0.33, head: MAT.spike, headLong: 0.07, headWide: 0.25 }),
      () => tuft(732, { patch: 0.65, blades: 260, high: 0.42, foot: 0, spread: 0.5, arch: 0.3, wide: 0.045, cols: [[0.25, 0.32, 0.15], [0.19, 0.25, 0.12]], mat: MAT.needles, stems: 100, stemHigh: 0.47, head: MAT.spike, headLong: 0.08, headWide: 0.25 }),
    ],
  },
  gorse: {
    label: 'Gorse', family: 5, high: [0.75, 1.45, 2.3], wide: 2.6, calendar: 'cold',
    // (Green always; a blaze of yellow in spring; black pods in summer.)
    year: [{ tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.96, 0.82, 0.15], share: 0.35 } }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, fruit: { colour: [0.15, 0.13, 0.12], share: 0.1 } }, EVEN, EVEN],
    ages: [
      // A dark green bristling hump: stout stems forking close, every twig a brush of thorns.
      () => bush(740, { stems: 7, open: 0.6, long: 0.55, thick: 0.015, heaps: 4, heap: 0.25, cards: 30, leafLong: 0.18, leafMat: MAT.sprig, cols: [[0.2, 0.32, 0.12], [0.15, 0.25, 0.1]], bark: [0.36, 0.3, 0.24] }),
      () => bush(741, { stems: 12, open: 0.7, long: 1.4, thick: 0.03, heaps: 6, heap: 0.5, cards: 50, leafLong: 0.24, leafMat: MAT.sprig, cols: [[0.2, 0.32, 0.12], [0.15, 0.25, 0.1]], bark: [0.36, 0.3, 0.24] }),
      () => bush(742, { stems: 16, open: 0.75, long: 2.1, thick: 0.04, heaps: 7, heap: 0.65, cards: 56, leafLong: 0.28, leafMat: MAT.sprig, cols: [[0.2, 0.32, 0.12], [0.15, 0.25, 0.1]], bark: [0.36, 0.3, 0.24] }),
    ],
  },
  bracken: {
    label: 'Bracken', family: 5, high: [0.6, 1.2, 1.6], wide: 3, calendar: 'cold',
    // (Bright, then dark green; yellow, then russet in autumn; fallen brown sheets in winter.)
    year: [{ tone: [[1.15, 1.25, 0.9], [1.1, 1.2, 0.9]], leaves: 0.8 }, EVEN, { tone: [[1.9, 1.3, 0.6], [1.7, 0.95, 0.5]], leaves: 1 }, { tone: [[1.55, 0.95, 0.6], [1.45, 0.85, 0.55]], leaves: 0.25 }],
    ages: [
      // Each frond by itself from the ground, its blade bent level at the top: a flat green table at one's hip.
      () => bracken(750, { fronds: 5, high: 0.5, wide: 0.45, wings: 6, patch: 0.8, cols: [[0.34, 0.52, 0.18], [0.26, 0.42, 0.14]] }),
      () => bracken(751, { fronds: 14, high: 1.05, wide: 0.8, wings: 7, patch: 2, cols: [[0.34, 0.52, 0.18], [0.26, 0.42, 0.14]] }),
      () => bracken(752, { fronds: 22, high: 1.4, wide: 1, wings: 8, patch: 2.6, cols: [[0.34, 0.52, 0.18], [0.26, 0.42, 0.14]] }),
    ],
  },
  flowerBush: {
    label: 'Flowering bush', family: 5, high: [1.3, 3, 4], wide: 4, calendar: 'cold',
    // (Evergreen; pink heads in late spring.)
    year: [{ tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.88, 0.45, 0.62], share: 0.3 } }, EVEN, EVEN, { tone: [[0.92, 0.95, 1], [0.9, 0.93, 1]], leaves: 1 }],
    ages: [
      // A dark mound with lamps on it: whorls of long leaves like fingers, flower heads at the ends.
      () => bush(760, { stems: 7, open: 0.5, long: 0.9, thick: 0.025, heaps: 5, heap: 0.35, cards: 30, leafLong: 0.3, leafMat: MAT.lance, cols: [[0.18, 0.3, 0.12], [0.14, 0.23, 0.09]], bark: [0.4, 0.34, 0.28] }),
      () => bush(761, { stems: 12, open: 0.55, long: 2.6, thick: 0.05, heaps: 7, heap: 0.7, cards: 50, leafLong: 0.38, leafMat: MAT.lance, cols: [[0.18, 0.3, 0.12], [0.14, 0.23, 0.09]], bark: [0.4, 0.34, 0.28] }),
      () => bush(762, { stems: 15, open: 0.6, long: 3.8, thick: 0.07, heaps: 8, heap: 0.9, cards: 56, leafLong: 0.42, leafMat: MAT.lance, cols: [[0.18, 0.3, 0.12], [0.14, 0.23, 0.09]], bark: [0.4, 0.34, 0.28] }),
    ],
  },
  willow: {
    label: 'Weeping willow', family: 6, high: [4.6, 15, 20], wide: 14, calendar: 'cold',
    // (First green of all; silver; yellow; bare, its twigs a gold haze.)
    year: [{ tone: [[1.3, 1.45, 0.85], [1.25, 1.4, 0.85]], leaves: 0.9 }, { tone: [[1, 1, 1], [1.15, 1.2, 1.15]], leaves: 1 }, { tone: [[1.9, 1.6, 0.6], [1.8, 1.5, 0.55]], leaves: 0.7 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // A thick cracked leaning trunk, limbs at 30 to 45°, curtains of thin twigs falling from them.
      () => broad(770, WILLOW, { trunk: 1.6, limbs: 3, reach: 1, rise: 1.8, r0: 0.1, clump: 0.8, leafLong: 0.3, cards: 50, flat: 0.75, weep: 0.4, twigs: 3, strands: 3 }),
      () => broad(771, WILLOW, { trunk: 3.5, limbs: 5, reach: 3.2, rise: 7.5, r0: 0.5, clump: 1.6, leafLong: 0.36, cards: 110, flat: 0.7, weep: 0.6, twigs: 4, strands: 11, crook: 0.12, grid: 1.4 }),
      () => broad(772, WILLOW, { trunk: 4.6, limbs: 6, reach: 4.2, rise: 10, r0: 0.7, clump: 1.8, leafLong: 0.4, cards: 110, flat: 0.7, weep: 0.7, twigs: 4, strands: 12, crook: 0.15, grid: 1.8 }),
    ],
  },
  poplar: {
    label: 'Poplar', family: 6, high: [7.5, 25, 31], wide: 5, calendar: 'cold',
    // (Sticky bronze leaves; shining green, white fluff in early summer; clear yellow; bare.)
    year: [{ tone: [[1.25, 1.05, 0.7], [1.2, 1.1, 0.8]], leaves: 0.9 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.95, 0.95, 0.92], share: 0.08 } }, { tone: [[2.1, 1.8, 0.5], [2.2, 1.7, 0.45]], leaves: 0.8 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // A column: every bough rising at 15 to 25° from its stem.
      () => conifer(780, { ...POPLAR, tall: 6, from: 0.08, top: 0.96, per: 1.4, n: [4, 3], long: 0.07, pow: 0.6, add: 0.3, rise: 0.8, fat: [0.9, 0.7, 0.8], cards: [6, 4], sprig: [0.35, 0.02], wide: 0.45, r0: 0.1, twigs: 3 }),
      () => conifer(781, { ...POPLAR, tall: 24, from: 0.06, top: 0.96, per: 0.75, n: [4, 3], long: 0.05, pow: 0.6, add: 0.3, rise: 0.8, fat: [0.9, 0.7, 0.8], cards: [8, 4], sprig: [0.5, 0.02], wide: 0.45, r0: 0.4, twigs: 3 }),
      () => conifer(782, { ...POPLAR, tall: 30, from: 0.07, top: 0.96, per: 0.6, n: [4, 3], long: 0.05, pow: 0.6, add: 0.3, rise: 0.75, fat: [0.9, 0.7, 0.8], cards: [8, 4], sprig: [0.55, 0.02], wide: 0.45, r0: 0.6, twigs: 3 }),
    ],
  },
  swampCypress: {
    label: 'Swamp cypress', family: 6, high: [7.5, 27, 33], wide: 13, calendar: 'cold',
    // (Lime feathers; green; orange-brown to fox-red; bare half the year.)
    year: [{ tone: [[1.35, 1.45, 0.85], [1.3, 1.4, 0.85]], leaves: 0.9 }, EVEN, { tone: [[2.3, 1.2, 0.5], [2.1, 1, 0.45]], leaves: 0.8 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // A cone when young, flat and broken when old; boughs level, few, feathery.
      () => conifer(790, { ...SWAMP, tall: 6, from: 0.1, top: 0.95, per: 1.2, n: [5, 3], long: 0.18, pow: 0.8, add: 0.35, rise: 0, fat: [0.6, 0.15, 0.3], cards: [9, 8], sprig: [0.45, 0.04], wide: 0.3, r0: 0.12, twigs: 3 }),
      () => conifer(791, { ...SWAMP, tall: 26, from: 0.3, top: 0.95, per: 0.5, n: [5, 3], long: 0.16, pow: 0.6, add: 0.7, rise: -0.04, fat: [0.6, 0.15, 0.3], cards: [9, 9], sprig: [0.55, 0.04], wide: 0.3, r0: 0.5, twigs: 3 }),
      () => conifer(792, { ...SWAMP, tall: 32, from: 0.38, top: 0.94, per: 0.4, n: [5, 3], long: 0.17, pow: 0.4, add: 0.9, rise: -0.04, fat: [0.6, 0.15, 0.3], cards: [9, 9], sprig: [0.6, 0.04], wide: 0.3, r0: 0.8, twigs: 3, tip: 0.6 }),
    ],
  },
  mangrove: {
    label: 'Mangrove', family: 6, high: [2.3, 9, 11], wide: 9, calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // Arching roots from its trunk to the mud, forking once; a short leaning trunk; leaves in shining tufts.
      () => broad(800, MANGROVE, { trunk: 0.6, limbs: 3, reach: 0.6, rise: 0.6, r0: 0.05, clump: 0.5, leafLong: 0.3, cards: 30, flat: 0.7, twigs: 2, stilts: { n: 4, from: 0.4, out: 0.5 } }),
      () => broad(801, MANGROVE, { trunk: 3.6, limbs: 5, reach: 2.4, rise: 2.2, r0: 0.17, clump: 1.4, leafLong: 0.36, cards: 110, flat: 0.7, tier: 0.8, twigs: 3, stilts: { n: 14, from: 2.2, out: 2.6 } }),
      () => broad(802, MANGROVE, { trunk: 4.6, limbs: 6, reach: 3, rise: 3, r0: 0.25, clump: 1.6, leafLong: 0.4, cards: 110, flat: 0.7, tier: 0.8, twigs: 3, stilts: { n: 18, from: 2.8, out: 3.2 } }),
    ],
  },
  lilyPad: {
    label: 'Lily pads', family: 6, high: [0.06, 0.075, 0.08], wide: 2, calendar: 'cold',
    // (Red-bronze leaves in late spring; green, flowers all summer; yellow; gone in winter.)
    year: [{ tone: [[1.5, 0.95, 0.8], [1.4, 0.9, 0.75]], leaves: 0.8 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.96, 0.92, 0.94], share: 1 }, onBuds: true }, { tone: [[1.7, 1.5, 0.6], [1.6, 1.4, 0.55]], leaves: 0.8 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // Round notched pads on the water, overlapping, flowers among them.
      () => lilies(810, { pads: 8, size: 0.2, spread: 0.3, flowers: 1, cols: LILY }),
      () => lilies(811, { pads: 30, size: 0.3, spread: 0.8, flowers: 3, cols: LILY }),
      () => lilies(812, { pads: 60, size: 0.34, spread: 1.4, flowers: 5, cols: LILY }),
    ],
  },
  reed: {
    label: 'Reeds', family: 6, high: [1.2, 2.6, 3.4], wide: 1.6, calendar: 'cold',
    // (New green spears among last year's straw; blue-green; plumes purple; pale gold all winter, the plumes silver.)
    year: [{ tone: [[1.1, 1.2, 0.9], [1.6, 1.45, 1.1]], leaves: 1 }, EVEN, { tone: [[1.3, 1.2, 0.85], [1.4, 1.25, 0.8]], leaves: 1, bloom: { colour: [0.5, 0.32, 0.42], share: 1 }, onBuds: true }, { tone: [[1.9, 1.7, 1.1], [2, 1.75, 1.15]], leaves: 1, fruit: { colour: [0.82, 0.8, 0.74], share: 1 }, onBuds: true }],
    ages: [
      // Single upright stems, a leaf every 15 cm on alternate sides, a plume on each.
      () => stalks(820, { stalks: 12, high: 1.1, patch: 0.4, leaves: 5, leafLong: 0.3, head: MAT.spike, headLong: 0.18, headWide: 0.25, cols: REED, straw: REED_STRAW }),
      () => stalks(821, { stalks: 28, high: 2.4, patch: 0.9, leaves: 8, leafLong: 0.45, head: MAT.spike, headLong: 0.3, headWide: 0.25, cols: REED, straw: REED_STRAW }),
      () => stalks(822, { stalks: 40, high: 3.1, patch: 1.3, leaves: 9, leafLong: 0.5, head: MAT.spike, headLong: 0.38, headWide: 0.25, cols: REED, straw: REED_STRAW }),
    ],
  },
  cattail: {
    label: 'Cattails', family: 6, high: [1, 2, 2.6], wide: 1.4, calendar: 'cold',
    // (Green; chocolate clubs from June; straw in winter, the clubs bursting into white fluff.)
    year: [EVEN, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.32, 0.2, 0.12], share: 1 }, onBuds: true }, { tone: [[1.3, 1.15, 0.8], [1.3, 1.1, 0.8]], leaves: 1, fruit: { colour: [0.35, 0.22, 0.14], share: 1 }, onBuds: true }, { tone: [[1.9, 1.7, 1.1], [2, 1.75, 1.15]], leaves: 1, fruit: { colour: [0.92, 0.9, 0.86], share: 1 }, onBuds: true }],
    ages: [
      // Long blades from the foot, one stalk in three bearing a club.
      () => stalks(830, { stalks: 6, high: 0.9, patch: 0.4, leaves: 0, leafLong: 0, blades: 12, every: 3, head: MAT.spike, headLong: 0.14, headWide: 0.14, cols: CATTAIL, straw: REED_STRAW }),
      () => stalks(831, { stalks: 15, high: 1.85, patch: 0.8, leaves: 0, leafLong: 0, blades: 30, every: 3, head: MAT.spike, headLong: 0.2, headWide: 0.14, cols: CATTAIL, straw: REED_STRAW }),
      () => stalks(832, { stalks: 24, high: 2.4, patch: 1.1, leaves: 0, leafLong: 0, blades: 45, every: 3, head: MAT.spike, headLong: 0.24, headWide: 0.14, cols: CATTAIL, straw: REED_STRAW }),
    ],
  },
  papyrus: {
    label: 'Papyrus', family: 6, high: [1.5, 4, 5], wide: 1.6, calendar: 'rain',
    year: [EVEN, EVEN, EVEN, { tone: [[1, 1, 1], [1.5, 1.25, 0.8]], leaves: 1 }],
    ages: [
      // Green fireworks on sticks: bare stalks, a mop of threads on each.
      () => stalks(840, { stalks: 6, high: 1.3, patch: 0.4, leaves: 0, leafLong: 0, mop: 12, cols: PAPYRUS }),
      () => stalks(841, { stalks: 14, high: 3.7, patch: 0.8, leaves: 0, leafLong: 0, mop: 16, cols: PAPYRUS }),
      () => stalks(842, { stalks: 20, high: 4.6, patch: 1.1, leaves: 0, leafLong: 0, mop: 18, cols: PAPYRUS }),
    ],
  },
  tamarisk: {
    label: 'Tamarisk', family: 6, high: [1.5, 4, 6.5], wide: 4, calendar: 'cold',
    // (A pink haze from spring on; rust in autumn; bare in winter.)
    year: [{ tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.88, 0.6, 0.7], share: 0.5 } }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.88, 0.6, 0.7], share: 0.3 } }, { tone: [[1.6, 1.1, 0.7], [1.5, 1, 0.65]], leaves: 0.8 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    ages: [
      // Red-brown rods with grey-green plumes of scales.
      () => twiggy(850, { stems: 6, open: 0.4, long: 0.45, thick: 0.02, depth: 2, spread: 1, bark: [0.48, 0.3, 0.24], twigs: 2, twigLong: 0.2, twigCol: [0.5, 0.32, 0.26], leaves: 6, leafLong: 0.22, leafMat: MAT.sprig, cols: [[0.48, 0.55, 0.42], [0.38, 0.45, 0.34]] }),
      () => twiggy(851, { stems: 9, open: 0.45, long: 1.2, thick: 0.05, depth: 2, spread: 1, bark: [0.48, 0.3, 0.24], twigs: 2, twigLong: 0.4, twigCol: [0.5, 0.32, 0.26], leaves: 7, leafLong: 0.35, leafMat: MAT.sprig, cols: [[0.48, 0.55, 0.42], [0.38, 0.45, 0.34]] }),
      () => twiggy(852, { stems: 12, open: 0.5, long: 1.9, thick: 0.08, depth: 2, spread: 1, bark: [0.48, 0.3, 0.24], twigs: 2, twigLong: 0.5, twigCol: [0.5, 0.32, 0.26], leaves: 7, leafLong: 0.4, leafMat: MAT.sprig, cols: [[0.48, 0.55, 0.42], [0.38, 0.45, 0.34]] }),
    ],
  },
  iris: {
    label: 'Flag iris', family: 6, high: [0.6, 1.1, 1.4], wide: 1, calendar: 'cold',
    year: flowering(1, [0.96, 0.85, 0.2], [0.35, 0.4, 0.22]),
    ages: [
      // Upright swords from one point, yellow flowers on stems among them.
      () => flower(860, { form: 'cup', clumps: 1, drift: 0, stems: 2, high: 0.55, head: 0.07, leaves: 8, leafLong: 0.55, cols: IRIS, upright: 1 }),
      () => flower(861, { form: 'cup', clumps: 3, drift: 0.5, stems: 3, high: 1, head: 0.09, leaves: 10, leafLong: 0.9, cols: IRIS, upright: 1 }),
      () => flower(862, { form: 'cup', clumps: 5, drift: 0.8, stems: 4, high: 1.3, head: 0.1, leaves: 12, leafLong: 1.1, cols: IRIS, upright: 1 }),
    ],
  },
  pencilRoots: {
    label: 'Breathing roots', family: 6, high: [0.13, 0.19, 0.24], wide: 4, calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // Grey pencils standing straight out of the mud in rings round a mangrove: a nail board.
      () => pencils(870, { n: 60, high: 0.12, inner: 0.3, outer: 1, bark: [0.5, 0.48, 0.44] }),
      () => pencils(871, { n: 300, high: 0.17, inner: 0.6, outer: 2, bark: [0.5, 0.48, 0.44] }),
      () => pencils(872, { n: 700, high: 0.21, inner: 1, outer: 3, bark: [0.5, 0.48, 0.44] }),
    ],
  },
  matStone: {
    label: 'Stromatolites', family: 7, high: [0.24, 0.5, 1.15], wide: 2.4, calendar: 'rain',
    // (Not plants: the mats' own stone. Their living mat thicker and brighter in the warm wet season, grey and cracked in the dry.)
    year: [
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0.7 },
      { tone: [[1.2, 1.2, 1.15], [1.15, 1.2, 1.1]], leaves: 1 },
      { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0.7 },
      { tone: [[1.25, 1.2, 1.15], [1.2, 1.15, 1.1]], leaves: 0.3 },
    ],
    ages: [
      // Pillows in salty shallows; then domes, banded like an onion; old, columns swelling to round tops, clustered, a metre and more high.
      () => matStone(880, { heads: 5, high: 0.25, wide: 0.5, spread: 0.6, form: 'pillow', stone: [0.6, 0.55, 0.48], film: [0.22, 0.26, 0.14] }),
      () => matStone(881, { heads: 7, high: 0.5, wide: 0.55, spread: 0.9, form: 'dome', stone: [0.6, 0.55, 0.48], film: [0.22, 0.26, 0.14] }),
      () => matStone(882, { heads: 9, high: 1.05, wide: 0.5, spread: 1, form: 'column', stone: [0.62, 0.57, 0.5], film: [0.22, 0.26, 0.14] }),
    ],
  },
  meadowGrass: {
    label: 'Meadow grass, a patch', family: 8, high: [0.2, 0.45, 0.65], wide: 3, calendar: 'cold',
    // (Yellow-green; deep green, fine heads on a blade in twelve; straw-green, gone to seed; dull olive.)
    year: [
      { tone: toward(SWARD, [0.45, 0.53, 0.18], [0.42, 0.52, 0.2]), leaves: 1 },
      { tone: toward(SWARD, [0.29, 0.45, 0.15], [0.31, 0.46, 0.16]), leaves: 1, bloom: { colour: [0.58, 0.5, 0.48], share: 1 }, onBuds: true },
      { tone: toward(SWARD, [0.5, 0.48, 0.3], [0.45, 0.47, 0.28]), leaves: 1, fruit: { colour: [0.7, 0.62, 0.42], share: 1 }, onBuds: true },
      { tone: toward(SWARD, OLIVE_DULL, [0.42, 0.4, 0.24]), leaves: 1 },
    ],
    ages: [
      // Young: grazed or mown, short; grown: as it stands most of the year; old: left long, ungrazed. Thick (1), fine heads.
      () => tuft(890, { patch: 1, blades: 190, high: 0.17, foot: 0, spread: 0.4, arch: 0.5, wide: 0.035, cols: SWARD }),
      () => tuft(891, { patch: 1.5, blades: 420, high: 0.32, foot: 0, spread: 0.45, arch: 0.55, wide: 0.04, cols: SWARD, stems: 100, stemHigh: 0.42, head: MAT.bud, headLong: 0.07, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(892, { patch: 1.5, blades: 460, high: 0.45, foot: 0, spread: 0.5, arch: 0.65, wide: 0.045, cols: SWARD, dead: 0.05, deadCol: STRAW, stems: 115, stemHigh: 0.62, head: MAT.bud, headLong: 0.09, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
    ],
  },
  woodGrass: {
    label: "The woods' floor grass", family: 8, high: [0.12, 0.21, 0.26], wide: 3, calendar: 'cold',
    // (Fresh; dark; yellowing; flat and brown. Thin, no heads; none under beeches.)
    year: [
      { tone: toward(SHADE, [0.34, 0.5, 0.18]), leaves: 1 },
      { tone: toward(SHADE, [0.22, 0.36, 0.13], [0.24, 0.37, 0.14]), leaves: 1 },
      { tone: toward(SHADE, [0.5, 0.46, 0.26], [0.38, 0.4, 0.2]), leaves: 1 },
      { tone: toward(SHADE, BROWN, [0.38, 0.32, 0.2]), leaves: 1 },
    ],
    ages: [
      // Soft blades flopping over in thin tufts, a sixth as thick as a meadow's.
      () => tuft(900, { patch: 1, blades: 30, high: 0.13, foot: 0.12, spread: 0.7, arch: 0.9, wide: 0.03, cols: SHADE, clumps: 6 }),
      () => tuft(901, { patch: 1.5, blades: 70, high: 0.22, foot: 0.15, spread: 0.75, arch: 0.95, wide: 0.035, cols: SHADE, clumps: 12 }),
      () => tuft(902, { patch: 1.5, blades: 90, high: 0.28, foot: 0.18, spread: 0.8, arch: 1, wide: 0.035, cols: SHADE, clumps: 13 }),
    ],
  },
  woodlandGrass: {
    label: 'Open woodland grass', family: 8, high: [0.35, 0.65, 0.95], wide: 3, calendar: 'cold',
    // (Green; straw-gold, heads on a blade in eight; straw; grey-brown.)
    year: [
      { tone: toward(SWARD, [0.38, 0.52, 0.18]), leaves: 1 },
      { tone: toward(SWARD, GOLD, [0.54, 0.51, 0.33]), leaves: 1, bloom: { colour: [0.66, 0.56, 0.36], share: 1 }, onBuds: true },
      { tone: toward(SWARD, PALE_STRAW, [0.66, 0.62, 0.4]), leaves: 1, fruit: { colour: [0.76, 0.7, 0.5], share: 1 }, onBuds: true },
      { tone: toward(SWARD, GREY_BROWN, [0.5, 0.45, 0.36]), leaves: 1 },
    ],
    ages: [
      // To the knee and more, its heads above it.
      () => tuft(910, { patch: 1, blades: 150, high: 0.3, foot: 0, spread: 0.4, arch: 0.6, wide: 0.05, cols: SWARD, stems: 20, stemHigh: 0.29, head: MAT.bud, headLong: 0.08, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(911, { patch: 1.5, blades: 340, high: 0.48, foot: 0, spread: 0.45, arch: 0.65, wide: 0.055, cols: SWARD, dead: 0.06, deadCol: STRAW, stems: 125, stemHigh: 0.57, head: MAT.bud, headLong: 0.1, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(912, { patch: 1.5, blades: 380, high: 0.66, foot: 0, spread: 0.5, arch: 0.75, wide: 0.06, cols: SWARD, dead: 0.1, deadCol: STRAW, stems: 140, stemHigh: 0.9, head: MAT.bud, headLong: 0.12, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
    ],
  },
  alpineTurf: {
    label: 'Alpine turf', family: 8, high: [0.06, 0.12, 0.18], wide: 1.5, calendar: 'cold',
    // (Straw then green; green, a few dark heads; gold; under snow.)
    year: [
      { tone: toward(SWARD, [0.52, 0.5, 0.32], [0.36, 0.5, 0.18]), leaves: 1 },
      { tone: toward(SWARD, [0.32, 0.47, 0.16]), leaves: 1, bloom: { colour: [0.36, 0.26, 0.28], share: 1 }, onBuds: true },
      { tone: toward(SWARD, [0.58, 0.52, 0.3], GOLD), leaves: 1 },
      { tone: toward(SWARD, PALE_STRAW), leaves: 0 },
    ],
    ages: [
      // Short, dense and fine, a head on a blade in twenty: a patch of it 1.5 m across.
      () => tuft(920, { patch: 0.5, blades: 380, high: 0.073, foot: 0, spread: 0.5, arch: 0.4, wide: 0.022, cols: SWARD }),
      () => tuft(921, { patch: 0.75, blades: 950, high: 0.08, foot: 0, spread: 0.55, arch: 0.45, wide: 0.025, cols: SWARD, stems: 130, stemHigh: 0.12, head: MAT.bud, headLong: 0.025, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(922, { patch: 0.75, blades: 1050, high: 0.115, foot: 0, spread: 0.55, arch: 0.5, wide: 0.028, cols: SWARD, stems: 145, stemHigh: 0.17, head: MAT.bud, headLong: 0.03, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
    ],
  },
  steppeGrass: {
    label: 'Steppe grass', family: 8, high: [0.25, 0.55, 0.8], wide: 3, calendar: 'cold',
    // (Green; silver plumes for a month, then straw; grey; brown. Bunches, bare ground between.)
    year: [
      { tone: toward(TUSSOCK, [0.38, 0.48, 0.2]), leaves: 1 },
      { tone: toward(TUSSOCK, [0.44, 0.46, 0.36], [0.53, 0.51, 0.41]), leaves: 1, bloom: { colour: [0.86, 0.87, 0.83], share: 1 }, onBuds: true },
      { tone: toward(TUSSOCK, [0.6, 0.58, 0.48], [0.56, 0.54, 0.46]), leaves: 1, fruit: { colour: [0.72, 0.68, 0.56], share: 1 }, onBuds: true },
      { tone: toward(TUSSOCK, BROWN, [0.46, 0.38, 0.26]), leaves: 1 },
    ],
    ages: [
      // Half as thick as a meadow, in bunches; plumes to 0.8 m.
      () => tuft(930, { patch: 1, blades: 90, high: 0.2, foot: 0.1, spread: 0.6, arch: 0.6, wide: 0.04, cols: TUSSOCK, clumps: 9, dead: 0.1, deadCol: STRAW, stems: 14, stemHigh: 0.19, head: MAT.spike, headLong: 0.1, headWide: 0.08, nod: 2, stemThick: 0.0025 }),
      () => tuft(931, { patch: 1.5, blades: 210, high: 0.3, foot: 0.13, spread: 0.65, arch: 0.65, wide: 0.045, cols: TUSSOCK, clumps: 18, dead: 0.15, deadCol: STRAW, stems: 40, stemHigh: 0.45, head: MAT.spike, headLong: 0.16, headWide: 0.08, nod: 2, stemThick: 0.0025 }),
      () => tuft(932, { patch: 1.5, blades: 240, high: 0.42, foot: 0.15, spread: 0.7, arch: 0.7, wide: 0.05, cols: TUSSOCK, clumps: 18, dead: 0.2, deadCol: STRAW, stems: 50, stemHigh: 0.67, head: MAT.spike, headLong: 0.2, headWide: 0.08, nod: 2, stemThick: 0.0025 }),
    ],
  },
  coldSteppeGrass: {
    label: 'Short cold steppe', family: 8, high: [0.06, 0.1, 0.14], wide: 3, calendar: 'cold',
    // (Yellow-green; yellow; straw; snow-blown. On gravel, a third as thick, no heads.)
    year: [
      { tone: toward(TUSSOCK, [0.44, 0.5, 0.2]), leaves: 1 },
      { tone: toward(TUSSOCK, [0.54, 0.5, 0.32], [0.5, 0.48, 0.31]), leaves: 1 },
      { tone: toward(TUSSOCK, PALE_STRAW, [0.66, 0.6, 0.38]), leaves: 1 },
      { tone: toward(TUSSOCK, [0.68, 0.64, 0.5]), leaves: 0.6 },
    ],
    ages: [
      // Small stiff bunches on gravel.
      () => tuft(940, { patch: 1, blades: 70, high: 0.07, foot: 0.06, spread: 0.55, arch: 0.35, wide: 0.022, cols: TUSSOCK, clumps: 12, dead: 0.2, deadCol: STRAW }),
      () => tuft(941, { patch: 1.5, blades: 150, high: 0.11, foot: 0.07, spread: 0.6, arch: 0.4, wide: 0.025, cols: TUSSOCK, clumps: 24, dead: 0.25, deadCol: STRAW }),
      () => tuft(942, { patch: 1.5, blades: 170, high: 0.145, foot: 0.08, spread: 0.6, arch: 0.45, wide: 0.028, cols: TUSSOCK, clumps: 26, dead: 0.3, deadCol: STRAW }),
    ],
  },
  gladeGrass: {
    label: 'Monsoon glade grass', family: 8, high: [0.45, 0.75, 1], wide: 3, calendar: 'rain',
    // (Green in the rains, silver heads; straw in the dry.)
    year: [
      { tone: toward(GRASS, [0.36, 0.52, 0.18]), leaves: 1 },
      { tone: toward(GRASS, [0.32, 0.46, 0.16]), leaves: 1, bloom: { colour: [0.84, 0.84, 0.8], share: 1 }, onBuds: true },
      { tone: toward(GRASS, GOLD, [0.58, 0.54, 0.36]), leaves: 1, fruit: { colour: [0.82, 0.8, 0.72], share: 1 }, onBuds: true },
      { tone: toward(GRASS, PALE_STRAW), leaves: 1 },
    ],
    ages: [
      // Thigh-high grass in the forest's gaps, silver heads over it.
      () => tuft(950, { patch: 1, blades: 160, high: 0.38, foot: 0, spread: 0.35, arch: 0.6, wide: 0.06, cols: GRASS, stems: 25, stemHigh: 0.37, head: MAT.bud, headLong: 0.1, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(951, { patch: 1.5, blades: 340, high: 0.52, foot: 0, spread: 0.4, arch: 0.65, wide: 0.065, cols: GRASS, dead: 0.06, deadCol: STRAW, stems: 70, stemHigh: 0.64, head: MAT.bud, headLong: 0.14, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(952, { patch: 1.5, blades: 380, high: 0.68, foot: 0, spread: 0.45, arch: 0.7, wide: 0.07, cols: GRASS, dead: 0.1, deadCol: STRAW, stems: 85, stemHigh: 0.9, head: MAT.bud, headLong: 0.16, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
    ],
  },
  dryGrass: {
    label: 'Mediterranean grass', family: 8, high: [0.12, 0.22, 0.32], wide: 3, calendar: 'cold',
    // (Green from the autumn's rain to spring, heads on a blade in six in spring; straw all summer.)
    year: [
      { tone: toward(SWARD, [0.38, 0.52, 0.18]), leaves: 1, bloom: { colour: [0.62, 0.6, 0.44], share: 1 }, onBuds: true },
      { tone: toward(SWARD, PALE_STRAW, [0.7, 0.64, 0.42]), leaves: 1, fruit: { colour: [0.78, 0.72, 0.52], share: 1 }, onBuds: true },
      { tone: toward(SWARD, [0.42, 0.52, 0.2], [0.6, 0.56, 0.36]), leaves: 1 },
      { tone: toward(SWARD, [0.34, 0.5, 0.18]), leaves: 1 },
    ],
    ages: [
      // Thin, a third as thick, in bunches between stones and shrubs.
      () => tuft(960, { patch: 1, blades: 70, high: 0.1, foot: 0.12, spread: 0.5, arch: 0.5, wide: 0.03, cols: SWARD, clumps: 10, stems: 12, stemHigh: 0.1, head: MAT.bud, headLong: 0.04, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(961, { patch: 1.5, blades: 150, high: 0.15, foot: 0.14, spread: 0.55, arch: 0.55, wide: 0.032, cols: SWARD, clumps: 20, stems: 75, stemHigh: 0.19, head: MAT.bud, headLong: 0.05, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(962, { patch: 1.5, blades: 170, high: 0.21, foot: 0.15, spread: 0.6, arch: 0.6, wide: 0.034, cols: SWARD, clumps: 22, dead: 0.1, deadCol: STRAW, stems: 85, stemHigh: 0.28, head: MAT.bud, headLong: 0.06, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
    ],
  },
  heathGrass: {
    label: 'Heath grass', family: 8, high: [0.16, 0.25, 0.34], wide: 3, calendar: 'cold',
    // (Green; tawny; russet; bleached. Tough and wiry, no heads.)
    year: [
      { tone: toward(HEATH_GRASS, [0.38, 0.46, 0.22]), leaves: 1 },
      { tone: toward(HEATH_GRASS, [0.52, 0.42, 0.27], [0.46, 0.43, 0.26]), leaves: 1 },
      { tone: toward(HEATH_GRASS, [0.44, 0.3, 0.2], [0.42, 0.33, 0.22]), leaves: 1 },
      { tone: toward(HEATH_GRASS, [0.7, 0.66, 0.54], [0.64, 0.6, 0.48]), leaves: 1 },
    ],
    ages: [
      // Stiff thin blades in bunches, a third as thick as a meadow's.
      () => tuft(970, { patch: 1, blades: 70, high: 0.16, foot: 0.1, spread: 0.45, arch: 0.25, wide: 0.022, cols: HEATH_GRASS, clumps: 9, dead: 0.2, deadCol: STRAW }),
      () => tuft(971, { patch: 1.5, blades: 150, high: 0.24, foot: 0.12, spread: 0.5, arch: 0.3, wide: 0.024, cols: HEATH_GRASS, clumps: 18, dead: 0.25, deadCol: STRAW }),
      () => tuft(972, { patch: 1.5, blades: 170, high: 0.32, foot: 0.13, spread: 0.5, arch: 0.32, wide: 0.026, cols: HEATH_GRASS, clumps: 20, dead: 0.3, deadCol: STRAW }),
    ],
  },
  cliffTurf: {
    label: 'Cliff-top turf', family: 8, high: [0.04, 0.06, 0.08], wide: 1.5, calendar: 'cold',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // Salt-pruned to a few centimetres, the thickest of all, green all year: a patch of it 1.5 m across.
      () => tuft(980, { patch: 0.5, blades: 420, high: 0.05, foot: 0, spread: 0.6, arch: 0.3, wide: 0.02, cols: SWARD }),
      () => tuft(981, { patch: 0.75, blades: 1100, high: 0.068, foot: 0, spread: 0.65, arch: 0.3, wide: 0.022, cols: SWARD }),
      () => tuft(982, { patch: 0.75, blades: 1200, high: 0.091, foot: 0, spread: 0.65, arch: 0.35, wide: 0.024, cols: SWARD }),
    ],
  },
  wetGrass: {
    label: 'Wet meadow grass', family: 8, high: [0.4, 0.7, 0.95], wide: 3, calendar: 'cold',
    // (Deep green, heads on a blade in eight; straw in winter.)
    year: [
      { tone: toward(SWARD, [0.3, 0.47, 0.16]), leaves: 1 },
      { tone: toward(SWARD, [0.27, 0.43, 0.15]), leaves: 1, bloom: { colour: [0.5, 0.42, 0.4], share: 1 }, onBuds: true },
      { tone: toward(SWARD, [0.34, 0.44, 0.17], [0.46, 0.46, 0.26]), leaves: 1, fruit: { colour: [0.6, 0.52, 0.36], share: 1 }, onBuds: true },
      { tone: toward(SWARD, PALE_STRAW, [0.66, 0.6, 0.4]), leaves: 1 },
    ],
    ages: [
      // Lush, wide blades, thicker than a meadow's.
      () => tuft(990, { patch: 1, blades: 230, high: 0.34, foot: 0, spread: 0.4, arch: 0.7, wide: 0.06, cols: SWARD, stems: 30, stemHigh: 0.34, head: MAT.bud, headLong: 0.09, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(991, { patch: 1.5, blades: 500, high: 0.5, foot: 0, spread: 0.45, arch: 0.75, wide: 0.065, cols: SWARD, stems: 190, stemHigh: 0.6, head: MAT.bud, headLong: 0.12, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
      () => tuft(992, { patch: 1.5, blades: 550, high: 0.66, foot: 0, spread: 0.5, arch: 0.8, wide: 0.07, cols: SWARD, dead: 0.05, deadCol: STRAW, stems: 210, stemHigh: 0.8, head: MAT.bud, headLong: 0.14, headWide: 0.16, nod: 2.5, stemThick: 0.0022 }),
    ],
  },
  saltGrass: {
    label: 'Salt marsh grass', family: 8, high: [0.3, 0.55, 0.8], wide: 3, calendar: 'cold',
    // (Grey-green; green, one-sided spikes on a blade in fifteen; red-brown; straw. One level, stiff.)
    year: [
      { tone: toward(SALT_GRASS, [0.42, 0.5, 0.38]), leaves: 1 },
      { tone: toward(SALT_GRASS, [0.34, 0.48, 0.24]), leaves: 1, bloom: { colour: [0.6, 0.58, 0.42], share: 1 }, onBuds: true },
      { tone: toward(SALT_GRASS, [0.4, 0.27, 0.18], [0.42, 0.32, 0.22]), leaves: 1, fruit: { colour: [0.5, 0.36, 0.24], share: 1 }, onBuds: true },
      { tone: toward(SALT_GRASS, PALE_STRAW, [0.66, 0.6, 0.42]), leaves: 1 },
    ],
    ages: [
      // Stiff upright blades, all to one level, the thickest grass but the cliff tops'.
      () => tuft(1000, { patch: 1, blades: 260, high: 0.27, foot: 0, spread: 0.15, arch: 0.15, wide: 0.035, cols: SALT_GRASS, stems: 18, stemHigh: 0.27, head: MAT.spike, headLong: 0.08, headWide: 0.08, nod: 2, stemThick: 0.0025 }),
      () => tuft(1001, { patch: 1.5, blades: 580, high: 0.45, foot: 0, spread: 0.18, arch: 0.18, wide: 0.04, cols: SALT_GRASS, stems: 40, stemHigh: 0.48, head: MAT.spike, headLong: 0.12, headWide: 0.08, nod: 2, stemThick: 0.0025 }),
      () => tuft(1002, { patch: 1.5, blades: 620, high: 0.66, foot: 0, spread: 0.2, arch: 0.2, wide: 0.045, cols: SALT_GRASS, stems: 45, stemHigh: 0.72, head: MAT.spike, headLong: 0.15, headWide: 0.08, nod: 2, stemThick: 0.0025 }),
    ],
  },
  giant: {
    label: 'Jungle giant',
    family: 2,
    high: [14, 48, 55],
    wide: 36,
    calendar: 'rain',
    // (Green; bare a few weeks at a time of its own, in flower then: here with the first rain.)
    year: [
      { tone: [[1.1, 1.15, 0.95], [1.05, 1.1, 0.92]], leaves: 0.25, bloom: { colour: [0.95, 0.86, 0.82], share: 0.25 } },
      EVEN,
      EVEN,
      { tone: [[1.08, 1.05, 0.9], [1.04, 1.02, 0.9]], leaves: 1 },
    ],
    ages: [
      // A thin pole with leaves at its tip, waiting for light; an umbrella on a pale mast, walls of root at its foot, its leaves in level layers.
      () => broad(160, GIANT, { trunk: 11, low: 0.85, limbs: 3, reach: 1.6, rise: 1.6, r0: 0.16, clump: 1.3, leafLong: 0.48, cards: 80, flat: 0.6, twigs: 0 }),
      () => broad(60, GIANT, { trunk: 34, low: 0.93, limbs: 5, reach: 11, rise: 7, r0: 1.3, clump: 4.2, leafLong: 0.75, cards: 150, flat: 0.32, tier: 0.35, grid: 3, limbR: 0.7, twigs: 0, planks: { n: 6, high: 7, out: 7 } }),
      () => broad(260, GIANT, { trunk: 38, low: 0.93, limbs: 6, reach: 13, rise: 8, r0: 1.6, clump: 4.6, leafLong: 0.8, cards: 140, flat: 0.3, tier: 0.3, grid: 3.5, limbR: 0.65, twigs: 0, planks: { n: 7, high: 10, out: 10 }, lianas: 6, perched: 8 }),
    ],
  },
  canopyTree: {
    label: 'Canopy tree',
    family: 2,
    high: [16, 36, 40],
    wide: 12,
    calendar: 'rain',
    // (Always green; new leaves pink or red on some branches before the rains, a little yellow at the end of the dry.)
    year: [
      { tone: [[1, 1, 1], [1.7, 0.95, 0.95]], leaves: 1 },
      EVEN,
      EVEN,
      { tone: [[1.12, 1.08, 0.85], [1.08, 1.04, 0.85]], leaves: 1 },
    ],
    ages: [
      // A pole with one tuft; a round head on a long mast, small fins at its foot; old, its head wider.
      () => broad(170, CANOPY, { trunk: 11, low: 0.8, limbs: 3, reach: 1.8, rise: 2.4, r0: 0.18, clump: 1.6, leafLong: 0.62, cards: 75, flat: 0.75, grid: 1.4, twigs: 0 }),
      () => broad(70, CANOPY, { trunk: 22, low: 0.75, limbs: 4, reach: 3.4, rise: 7, r0: 0.5, clump: 2.8, leafLong: 0.7, cards: 230, flat: 0.75, fill: 1, grid: 1.6, twigs: 0, planks: { n: 5, high: 1.6, out: 1.6 }, lianas: 3, perched: 2 }),
      () => broad(270, CANOPY, { trunk: 25, low: 0.75, limbs: 5, reach: 4, rise: 8, r0: 0.75, clump: 3, leafLong: 0.75, cards: 200, flat: 0.75, fill: 1, grid: 2.2, twigs: 0, planks: { n: 6, high: 2.4, out: 2.5 }, lianas: 5, perched: 4 }),
    ],
  },
  mossyTree: {
    label: 'Mossy cloud-forest tree',
    family: 2,
    high: [3, 8, 11],
    wide: 9,
    calendar: 'rain',
    // (The same all year; small red flowers in the rains.)
    year: [EVEN, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 1, bloom: { colour: [0.78, 0.2, 0.18], share: 0.035 } }, EVEN, EVEN],
    ages: [
      // All look old: a gnarled candelabrum in a green fur coat, its leaves in small flat heaps.
      () => broad(180, MOSSY, { trunk: 0.75, limbs: 4, reach: 1.2, rise: 0.8, r0: 0.12, clump: 0.65, leafLong: 0.25, cards: 100, flat: 0.55, crook: 0.18, twigs: 0 }),
      () => broad(80, MOSSY, { trunk: 2.2, low: 0.6, limbs: 5, reach: 3.2, rise: 2.8, r0: 0.34, clump: 1.4, leafLong: 0.3, cards: 280, flat: 0.55, crook: 0.2, twigs: 0, beards: 30, perched: 3 }),
      () => broad(280, MOSSY, { trunk: 3, low: 0.6, limbs: 6, reach: 4, rise: 3.6, r0: 0.5, clump: 1.7, leafLong: 0.34, cards: 250, flat: 0.55, crook: 0.22, grid: 1.3, twigs: 0, beards: 45, perched: 5 }),
    ],
  },
  umbrellaLeaf: {
    label: 'Umbrella-leaf tree',
    family: 2,
    high: [4, 10, 13],
    wide: 8,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, { tone: [[1.1, 1.06, 0.88], [1.05, 1.02, 0.88]], leaves: 0.85 }],
    ages: [
      // The first tree in a gap: a pale pole, a few limbs like a candelabrum, big silver hands at their ends.
      () => broad(190, CECROPIA, { trunk: 1.7, limbs: 2, reach: 0.8, rise: 0.7, r0: 0.07, clump: 0.7, leafLong: 0.55, cards: 14, flat: 0.5, twigs: 0 }),
      () => broad(90, CECROPIA, { trunk: 6, limbs: 4, reach: 2.6, rise: 2.2, r0: 0.14, clump: 1.4, leafLong: 0.7, cards: 22, flat: 0.5, twigs: 0 }),
      () => broad(290, CECROPIA, { trunk: 8, limbs: 5, reach: 3.2, rise: 2.6, r0: 0.2, clump: 1.5, leafLong: 0.75, cards: 22, flat: 0.5, twigs: 0 }),
    ],
  },
  palm: {
    label: 'Feather palm',
    family: 2,
    high: [5, 14, 20],
    wide: 7,
    calendar: 'rain',
    // (Evergreen.)
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A short trunk, a fountain on it; a burst on a line; old, tall and thin at the top, few fronds, leaning.
      () => palm(185, { tall: 3, r0: 0.16, r1: 0.15, bark: [0.5, 0.46, 0.4], crown: { n: 14, up: 1.3, low: 0.15, bend: 1, long: 3, wide: 0.45, segs: 6, mat: MAT.frond, cols: FRONDS } }),
      () => palm(85, { tall: 12, r0: 0.2, r1: 0.15, bark: [0.5, 0.46, 0.4], crown: { n: 18, up: 1.3, low: -0.4, bend: 1.15, long: 3.6, wide: 0.5, segs: 7, mat: MAT.frond, cols: FRONDS } }),
      () => palm(285, { tall: 18, r0: 0.22, r1: 0.13, lean: 1.6, bark: [0.52, 0.48, 0.42], crown: { n: 12, up: 1.25, low: -0.5, bend: 1.2, long: 3.4, wide: 0.48, segs: 7, mat: MAT.frond, cols: FRONDS } }),
    ],
  },
  fanPalm: {
    label: 'Fan palm',
    family: 2,
    high: [5, 13, 20],
    wide: 4,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A ball of stiff grey-green hands on a pole, a brown skirt of dead ones under it.
      () => palm(189, { tall: 3.6, r0: 0.24, r1: 0.22, bark: [0.4, 0.37, 0.33], crown: { n: 18, up: 1.4, low: -0.5, bend: 0.2, long: 1.7, wide: 0.75, segs: 2, mat: MAT.fan, stalk: 0.5, thick: 0.03, cols: FANS } }),
      () => palm(89, { tall: 11, r0: 0.26, r1: 0.22, bark: [0.4, 0.37, 0.33], crown: { n: 26, up: 1.4, low: -0.7, bend: 0.2, long: 2, wide: 0.8, segs: 2, mat: MAT.fan, stalk: 0.5, thick: 0.03, cols: FANS }, skirt: { ...PETTICOAT, n: 12, long: 1.7 } }),
      () => palm(289, { tall: 18, r0: 0.3, r1: 0.24, bark: [0.42, 0.38, 0.34], crown: { n: 24, up: 1.4, low: -0.7, bend: 0.2, long: 2, wide: 0.8, segs: 2, mat: MAT.fan, stalk: 0.5, thick: 0.03, cols: FANS }, skirt: { ...PETTICOAT, n: 16, long: 1.9 } }),
    ],
  },
  treeFern: {
    label: 'Tree fern',
    family: 2,
    high: [1.5, 4, 7],
    wide: 5,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      // A big fern on the ground; a green parasol of lace on a shaggy trunk, dead fronds a brown skirt; old, taller, leaning.
      () => palm(191, { tall: 0.3, r0: 0.16, r1: 0.14, bark: [0.24, 0.17, 0.12], barkMat: MAT.scales, crown: { n: 16, up: 1.05, low: 0.15, bend: 0.9, long: 1.7, wide: 0.42, segs: 6, mat: MAT.fern, cols: FRONDS } }),
      () => palm(91, { tall: 3, r0: 0.2, r1: 0.14, bark: [0.24, 0.17, 0.12], barkMat: MAT.scales, crown: { n: 22, up: 1, low: 0.05, bend: 1, long: 2.5, wide: 0.42, segs: 7, mat: MAT.fern, cols: FRONDS }, skirt: { n: 10, up: -0.7, low: -1.2, bend: 0.2, long: 1.5, cols: DEAD } }),
      () => palm(291, { tall: 5.6, r0: 0.24, r1: 0.15, lean: 0.8, bark: [0.24, 0.17, 0.12], barkMat: MAT.scales, crown: { n: 24, up: 1, low: 0.05, bend: 1, long: 3.2, wide: 0.42, segs: 7, mat: MAT.fern, cols: FRONDS }, skirt: { n: 12, up: -0.7, low: -1.25, bend: 0.2, long: 1.8, cols: DEAD } }),
    ],
  },
  bamboo: {
    label: 'Bamboo clump',
    family: 2,
    high: [6, 12, 16],
    wide: 8,
    calendar: 'rain',
    // (Green; yellows and drops many leaves in the long dry.)
    year: [EVEN, EVEN, { tone: [[1.12, 1.1, 0.85], [1.08, 1.05, 0.85]], leaves: 0.85 }, { tone: [[1.35, 1.25, 0.7], [1.25, 1.15, 0.68]], leaves: 0.6 }],
    ages: [
      // A green fountain: jointed poles close at the foot, arching over in their top third, plumes of paper-strip leaves.
      () => bamboo(201, { culms: 12, foot: 0.6, tall: 6, arch: 1.6, r: 0.03, bark: [0.44, 0.52, 0.22], cols: [[0.45, 0.56, 0.22], [0.36, 0.46, 0.18]], sprays: 5, leafLong: 0.45, cards: 12 }),
      () => bamboo(101, { culms: 24, foot: 1.1, tall: 12.4, arch: 2.6, r: 0.05, bark: [0.44, 0.52, 0.22], cols: [[0.45, 0.56, 0.22], [0.36, 0.46, 0.18]], sprays: 6, leafLong: 0.55, cards: 14 }),
      () => bamboo(301, { culms: 32, foot: 1.5, tall: 16.2, arch: 3.2, r: 0.07, bark: [0.46, 0.53, 0.24], cols: [[0.45, 0.56, 0.22], [0.36, 0.46, 0.18]], sprays: 6, leafLong: 0.6, cards: 14 }),
    ],
  },
  // The ground's own shapes (docs/biomes-plan/10), low things to step on. A tundra's and a moor's earth hummocks (thufur: 0.5 to 2 m across, 20 cm
  // high and more, steep-sided, S241), heaved by the frost, under moss and heath.
  earthHummock: {
    label: 'Earth hummock',
    family: 0,
    high: [0.15, 0.3, 0.45],
    wide: 1,
    calendar: 'cold',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      () => domes(520, { domes: 1, wide: 0.5, high: 0.15, spread: 0, lump: 0.05, skin: HUMMOCK, mat: MAT.moss }),
      () => domes(521, { domes: 1, wide: 1, high: 0.3, spread: 0, lump: 0.06, skin: HUMMOCK, mat: MAT.moss }),
      () => domes(522, { domes: 2, wide: 1.4, high: 0.45, spread: 0.3, lump: 0.08, skin: HUMMOCK, mat: MAT.moss }),
    ],
  },
  // Where a tree fell its roots tore up the ground: the mound of their plate (0.6 m high and 2 m wide in the middle, to 3 m: S242, S243), bare earth
  // while it is new, mossed over the centuries it outlasts its log.
  tipMound: {
    label: 'Windthrow mound',
    family: 1,
    high: [0.6, 0.8, 1.2],
    wide: 2.6,
    calendar: 'rain',
    year: [EVEN, EVEN, EVEN, EVEN],
    ages: [
      () => domes(530, { domes: 1, wide: 1.6, high: 0.6, spread: 0, lump: 0.12, skin: LOAM, mat: MAT.earth }),
      () => domes(531, { domes: 2, wide: 2, high: 0.8, spread: 0.3, lump: 0.1, skin: MOSSED, mat: MAT.moss }),
      () => domes(532, { domes: 2, wide: 2.6, high: 1.2, spread: 0.4, lump: 0.1, skin: MOSSED, mat: MAT.moss }),
    ],
  },
} as const satisfies Record<string, Kind>;
export type KindName = keyof typeof KINDS;
export const KIND_NAMES = Object.keys(KINDS) as KindName[];

/** A kind in one of its ages (0 young, 1 grown, 2 old), in full and at its middle level, each leaf with its own number for the year. */
export function makeKind(name: KindName, age: number): Tree {
  const kind: Kind = KINDS[name];
  return treeOf(kind.ages[Math.min(2, Math.max(0, age))]!, true, true);
}
