// Species made up from a seed (docs/SEEDED_TREES_PLAN.md): a place's climate leans each number, a few free genes choose within it, what goes together in
// real trees goes together here (docs/seeded-trees-plan/01: height and thickness, crown and openness, leaf and rain); then each tree of it, its own.
// Phase 1: broad trees and columns; a world's own numbers, colours and names come with phase 2, the other kinds of tree with phase 3.
import { leafOf, type Leaf, type LeafPlace } from './foliage.ts';
import { faults, grow, stepOf, stream, type Genes, type Skeleton, type V3 } from './growth.ts';
import { treeFrom, type Matter } from './grownMesh.ts';
import { EVEN, type Calendar, type Look } from './kinds.ts';
import { BARK, LEAF, LEAF2, MAT, TUFT, type Tree } from './make.ts';

/** A place, each 0 to 1: how wet, how warm, how windy it is, how far apart its trees stand. */
export type Climate = { wet: number; warm: number; wind: number; open: number };
export const CLIMATES = {
  mild: { label: 'Mild woods', wet: 0.7, warm: 0.55, wind: 0.1, open: 0.25 },
  wet: { label: 'Wet and warm, close', wet: 1, warm: 1, wind: 0, open: 0.1 },
  cold: { label: 'Cold and windy', wet: 0.45, warm: 0.2, wind: 0.75, open: 0.5 },
  dry: { label: 'Dry, warm and open', wet: 0.3, warm: 1, wind: 0.1, open: 0.95 },
  meadow: { label: 'Mild, trees alone', wet: 0.65, warm: 0.5, wind: 0.2, open: 0.9 },
} as const satisfies Record<string, Climate & { label: string }>;
export type ClimateName = keyof typeof CLIMATES;

export type Species = { seed: number; genes: Genes; matter: Matter; year: readonly [Look, Look, Look, Look]; calendar: Calendar; /** Its form, in a word. */ form: 'broad' | 'column' | 'flat' };

const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const mix = (a: V3, b: V3, t: number): V3 => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
const times = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];

/**
 * A trunk's radius at its foot by its height, m: closed woods' trees slender, open land's stout (measured on half a million trees, Jucker 2025:
 * at 30 cm through, 21.4 m high in closed woods, 11.5 in the open; the thicker, the taller, to the power 0.56, 0.66 for one straight stem).
 */
export const footFor = (tall: number, open: number, led: boolean) => 0.15 * (tall / lerp(21.4, 11.5, open)) ** (1 / (led ? 0.66 : 0.56));

/** A climate as its leaves feel it (phase 2: a real place's numbers, and its world's): °C, rain over what the air dries up, m/s. */
const placeOf = (c: Climate, tall: number, kept: boolean): LeafPlace => ({ mean: lerp(1, 27, c.warm), hottest: lerp(1, 27, c.warm) + lerp(12, 5, c.wet), moist: 0.15 + 2.2 * c.wet * c.wet, wind: lerp(2, 8, c.wind), air: 1, gravity: 1, light: 1, poor: 0, tall, kept });
/** An oak's leaf, a poplar's. */
const OAK_LEAF: Leaf = { ratio: 0.58, belly: 1.25, lobes: 4, deep: 0.42, teeth: 0, tip: 0, leaflets: 0, long: 0.1, mass: 88, area: 6, tilt: 50, hang: 0.1 };
const POPLAR_LEAF: Leaf = { ratio: 0.82, belly: 0.72, lobes: 0, deep: 0, teeth: 0.1, tip: 0.3, leaflets: 0, long: 0.08, mass: 80, area: 5.5, tilt: 55, hang: 0.18 };

export function speciesOf(seed: number, c: Climate): Species {
  const r = stream(seed, 12);
  const [led, fine, droop, bold, spread, bark, , hue, autumn] = [r(), r(), r(), r(), r(), r(), r(), r(), r()] as const;
  const column = led > 0.66 && c.open < 0.7;
  const flat = !column && c.open > 0.6 && c.wet < 0.5 ? lerp(0.45, 1, droop) : 0;
  const tall = lerp(5, 32, c.wet ** 0.8 * (0.45 + 0.55 * c.warm)) * lerp(0.8, 1.2, bold) * (1 - 0.35 * c.wind) * (1 - 0.3 * c.open);
  const genes: Genes = {
    tall,
    wide: tall * lerp(0.36, 0.85, c.open) * (column ? 0.8 : 1.15) * lerp(0.8, 1.25, spread),
    base: column ? lerp(0.08, 0.3, 1 - c.open) : lerp(0.5, 0.2, c.open) * lerp(0.85, 1.15, fine),
    foot: footFor(tall, c.open, column),
    widest: column ? 0.3 : lerp(0.58, 0.42, c.open),
    under: 2,
    over: column ? 1.4 : 2,
    flat,
    lead: column ? lerp(0.55, 0.6, led) : flat ? lerp(0.462, 0.478, led) : lerp(0.47, 0.495, led),
    angle: column ? lerp(0.45, 1.1, droop) : lerp(0.7, 1.05, c.open),
    space: column ? 0.25 : lerp(0.4, 0.62, c.open),
    rise: column ? 0.35 : lerp(0.18, 0.02, flat),
    riseSide: column ? lerp(0.2, 0.05, droop) : flat ? 0 : droop > 0.82 && c.wet > 0.5 ? -0.14 : lerp(0.1, -0.02, droop),
    shed: column ? 0.12 : lerp(0.18, 0.34, 1 - c.open),
    wander: lerp(0.18, 0.42, (1 - c.wet) * 0.7 + 0.3 * c.wind),
    crook: (0.2 * (1 - c.wet) + 0.1 * c.wind) * (column ? 0.4 : 1),
    lop: 0.5,
    years: flat ? 24 : 20,
    vigour: flat ? 2.4 : 1.9,
  };
  // Its year: shed for the cold, or for the dry, or kept.
  const cold = c.warm < 0.75 && c.wet > 0.35, dry = !cold && c.wet < 0.5 && fine > 0.35;
  // Its leaves, from its place (foliage.ts), thick ones darker; its bark by a draw of its own, pale ones rarer.
  const leaf = leafOf(placeOf(c, tall, !cold && !dry), stream(seed, 13));
  const thick = clamp((leaf.mass - 80) / 120);
  const pale = bark > 0.78;
  // (A straight stem gains two joints a year at most: years enough to reach its top.)
  if (column) genes.years = Math.round(genes.tall / stepOf(genes) / 2 + 5);
  const matter: Matter = {
    bark: pale ? [0.62, 0.6, 0.54] : mix(BARK, [0.42, 0.37, 0.31], bark),
    barkMat: pale || bark < 0.2 ? MAT.beech : MAT.oak,
    cols: [times(mix(mix(LEAF, TUFT, 0.35 * hue), [0.4, 0.45, 0.3], 0.5 * (1 - c.wet)), 1 - 0.22 * thick), times(mix(mix(LEAF2, LEAF, hue), [0.31, 0.36, 0.24], 0.5 * (1 - c.wet)), 1 - 0.28 * thick)],
    twigCol: [0.42, 0.37, 0.31],
    leaf: genes.riseSide < -0.07 ? { ...leaf, hang: Math.max(0.6, leaf.hang) } : leaf,
  };
  const red = autumn > 0.75;
  const gold: [V3, V3] = red ? [[2.2, 0.75, 0.5], [1.9, 0.55, 0.45]] : [lerp3([2.1, 1.5, 0.55], [1.8, 1.05, 0.55], autumn), lerp3([2, 1.25, 0.5], [1.7, 0.85, 0.55], autumn)];
  const year: Species['year'] = cold
    ? [{ tone: [[1.4, 1.45, 0.9], [1.25, 1.35, 0.9]], leaves: 1 }, EVEN, { tone: gold, leaves: 0.88 }, { tone: [[1.75, 0.82, 0.95], [1.55, 0.72, 0.85]], leaves: 0 }]
    : dry
      ? [{ tone: [[1.3, 1.4, 0.9], [1.2, 1.3, 0.9]], leaves: 0.85 }, EVEN, { tone: [[1.6, 1.25, 0.75], [1.4, 1.1, 0.75]], leaves: 0.7 }, { tone: [[1.7, 1.1, 0.8], [1.5, 1, 0.8]], leaves: 0.05 }]
      : [{ tone: [[1, 1, 1], [1.25, 1.25, 0.95]], leaves: 1 }, EVEN, EVEN, { tone: [[0.94, 0.95, 1], [0.9, 0.92, 0.98]], leaves: 1 }];
  return { seed, genes, matter, year, calendar: cold ? 'cold' : c.wet < 0.5 ? 'rain' : 'cold', form: column ? 'column' : flat ? 'flat' : 'broad' };
}
const lerp3 = mix;

/** Two species as ours are, to judge the grower by: their heights, widths, leaves and barks, grown (kinds.ts `oak`, `poplar`). */
export const LIKE = {
  oak: {
    seed: 1,
    genes: { tall: 22, wide: 14, base: 0.3, foot: 0.46, widest: 0.5, under: 2.2, over: 2.1, flat: 0, lead: 0.482, angle: 0.85, space: 0.5, rise: 0.12, riseSide: 0.04, shed: 0.28, wander: 0.3, crook: 0.06, lop: 0.5, years: 20, vigour: 1.9 },
    matter: { bark: times(BARK, 0.95), barkMat: MAT.oak, cols: [LEAF, LEAF2], twigCol: [0.42, 0.37, 0.31], leaf: OAK_LEAF },
    year: [{ tone: [[1.35, 1.22, 0.78], [1.2, 1.3, 0.88]], leaves: 1 }, EVEN, { tone: [[1.9, 1.05, 0.62], [1.75, 0.8, 0.6]], leaves: 0.9 }, { tone: [[1.75, 0.82, 0.95], [1.55, 0.72, 0.85]], leaves: 0.04 }],
    calendar: 'cold',
    form: 'broad',
  },
  poplar: {
    seed: 2,
    genes: { tall: 25, wide: 5, base: 0.08, foot: 0.4, widest: 0.35, under: 2.4, over: 1.5, flat: 0, lead: 0.57, angle: 0.42, space: 0.2, rise: 0.35, riseSide: 0.3, shed: 0.12, wander: 0.16, crook: 0.02, lop: 0.3, years: 32, vigour: 2 },
    matter: { bark: [0.45, 0.42, 0.38], barkMat: MAT.oak, cols: [[0.3, 0.46, 0.18], [0.24, 0.38, 0.15]], twigCol: [0.4, 0.36, 0.3], leaf: POPLAR_LEAF },
    year: [{ tone: [[1.25, 1.05, 0.7], [1.2, 1.1, 0.8]], leaves: 0.9 }, EVEN, { tone: [[2.1, 1.8, 0.5], [2.2, 1.7, 0.45]], leaves: 0.8 }, { tone: [[1, 1, 1], [1, 1, 1]], leaves: 0 }],
    calendar: 'cold',
    form: 'column',
  },
} as const satisfies Record<string, Species>;

/** A species' numbers at an age (0 young, 1 grown, 2 old): the young slender, leafy low and pointed; the old broader than taller, stout, its crown open. */
export function genesAt(g: Genes, age: number): Genes {
  if (age === 1) return g;
  const toTop = (o: Genes): Genes => (o.lead > 0.52 ? { ...o, years: Math.max(o.years, Math.round(o.tall / stepOf(o) / 2 + 5)) } : o);
  if (age === 0) return toTop({ ...g, tall: g.tall * 0.42, wide: g.wide * 0.36, base: g.base * 0.55, foot: g.foot * 0.42 ** 1.35, lead: Math.max(g.lead, 0.535), over: Math.min(g.over, 1.5), widest: 0.35, flat: g.flat * 0.35, angle: Math.min(g.angle, 0.9), space: 0.25, rise: 0.3, riseSide: Math.max(0.1, g.riseSide), crook: g.crook * 0.5, shed: 0.12, years: 16 });
  return toTop({ ...g, tall: g.tall * 1.16, wide: g.wide * 1.32, foot: g.foot * 1.65, lead: g.lead - (g.lead > 0.52 ? 0.02 : 0.006), shed: g.shed * 0.9, crook: g.crook * 1.3, lop: g.lop * 1.7, years: g.years + 4, vigour: g.vigour * 1.1 });
}

/** What became of a tree: how many tries it took, what was wrong with those left (and with it, if none was good), its time, ms. */
export type Grown = { tree: Tree; facts: { tries: number; wrong: string[]; grew: number; meshed: number; tall: number } };
const TRIES = 6;

/** One tree of a species, by its own seed: so much taller, broader, more bent or lopsided than its kin; grown again when its check finds a fault. */
export function makeGrown(species: Species, tree: number, age: number): Grown {
  const started = performance.now();
  const at = genesAt(species.genes, age);
  let [best, wrong]: [Skeleton | null, string[]] = [null, []];
  let tries = 0;
  while (tries < TRIES) {
    const seed = Math.imul(species.seed, 7919) + tree * 101 + tries * 100003;
    const r = stream(seed, 31);
    const bell = () => (r() + r() + r()) / 1.5 - 1;
    const v = bell();
    // (Tree 0 is the species as it is described.)
    const g: Genes = tree === 0 && tries === 0 ? at : { ...at, tall: at.tall * Math.exp(0.15 * v), wide: at.wide * Math.exp(-0.06 * v + 0.16 * bell()), foot: at.foot * Math.exp(0.2 * v + 0.08 * bell()), base: at.base * Math.exp(0.15 * bell()), lop: at.lop * (0.4 + 1.5 * r()), crook: at.crook * (0.4 + 1.3 * r()) };
    const t = grow(seed, g);
    tries++;
    const bad = faults(t, g);
    if (!best || !bad.length) best = t;
    if (!bad.length) break;
    wrong = [...wrong, bad.join(', ')];
  }
  const grew = performance.now() - started;
  const tree3d = treeFrom(best!, species.matter, species.seed * 31 + tree, age);
  return { tree: tree3d, facts: { tries, wrong, grew: Math.round(grew), meshed: Math.round(performance.now() - started - grew), tall: best!.top } };
}
