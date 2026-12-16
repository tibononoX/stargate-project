// Species made up from a seed (docs/SEEDED_TREES_PLAN.md): a place's climate leans each number, its world's gravity, air and star another way (world.ts), a few
// free genes choose within it, what goes together in real trees goes together here (docs/seeded-trees-plan/01: height and thickness, crown and openness,
// leaf and rain); its colours are its world's (pigment.ts), its year its place's (year.ts); then each tree of it, its own.
// Phases 1 and 2: broad trees and columns; the other kinds of tree come with phase 3.
import { leafOf, type Leaf, type LeafPlace } from './foliage.ts';
import { faults, grow, stepOf, stream, type Genes, type Skeleton, type V3 } from './growth.ts';
import { treeFrom, type Matter } from './grownMesh.ts';
import type { Look } from './kinds.ts';
import { BARK, LEAF, LEAF2, MAT, TUFT, type Tree } from './make.ts';
import { coloursOf, type Colours } from './pigment.ts';
import { densityOf, EARTH, lightOf, markOf, meanOf, moistOf, type TreePlace, type TreeWorld, type WorldMark } from './world.ts';
import { asks, atPhase, habitOf, leafYear, yearOf, type Habit, type LeafYear } from './year.ts';

/** Places of the Earth's to try species in: their warmth and rain at their summer's middle, their autumn's, their winter's, their spring's. */
export const CLIMATES = {
  mild: { label: 'Mild woods', warmth: [21, 12, 2, 11], rain: [0.8, 0.9, 0.8, 0.8], drying: 0.7, wind: 3, open: 0.25 },
  wet: { label: 'Wet and warm, close', warmth: [27, 26, 25, 26], rain: [3, 2.6, 2.8, 3], drying: 1.3, wind: 2, open: 0.1 },
  cold: { label: 'Cold and windy', warmth: [13, 5, -4, 4], rain: [0.6, 0.6, 0.5, 0.5], drying: 0.5, wind: 6.5, open: 0.5 },
  dry: { label: 'Dry, warm and open', warmth: [28, 26, 21, 26], rain: [1.7, 0.35, 0.02, 0.15], drying: 1.6, wind: 3, open: 0.95 },
  meadow: { label: 'Mild, trees alone', warmth: [20, 11, 1, 10], rain: [0.8, 0.8, 0.7, 0.7], drying: 0.7, wind: 3.5, open: 0.9 },
} as const satisfies Record<string, TreePlace & { label: string }>;
export type ClimateName = keyof typeof CLIMATES;

export type Form = 'broad' | 'column' | 'flat' | 'giant' | 'small';
/** What of it makes its trees: all the worker is sent. `young`: how much stouter than the grown its young stand (a heavy world's). */
export type Grows = { seed: number; genes: Genes; matter: Matter; young: number };
export type Species = Grows & { /** Its form, in a word. */ form: Form; mark: WorldMark; colours: Colours; habit: Habit; /** Its own pace, -1 to 1: some weeks before others, or after. */ early: number; year: LeafYear };

const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const mix = (a: V3, b: V3, t: number): V3 => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
const times = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];

/**
 * A trunk's radius at its foot by its height, m: closed woods' trees slender, open land's stout (measured on half a million trees, Jucker 2025:
 * at 30 cm through, 21.4 m high in closed woods, 11.5 in the open; the thicker, the taller, to the power 0.56, 0.66 for one straight stem).
 */
export const footFor = (tall: number, open: number, led: boolean) => 0.15 * (tall / lerp(21.4, 11.5, open)) ** (1 / (led ? 0.66 : 0.56));

/** A place and its world as leaves feel them (foliage.ts). */
const leafPlace = (p: TreePlace, w: TreeWorld, tall: number, kept: boolean): LeafPlace => ({ mean: meanOf(p.warmth), hottest: Math.max(...p.warmth) + 5, moist: moistOf(p), wind: p.wind, air: densityOf(w, meanOf(p.warmth)), gravity: w.gravity, light: lightOf(w), poor: 0, tall, kept });
/** An oak's leaf, a poplar's. */
const OAK_LEAF: Leaf = { ratio: 0.58, belly: 1.25, lobes: 4, deep: 0.42, teeth: 0, tip: 0, leaflets: 0, long: 0.1, mass: 88, area: 6, tilt: 50, hang: 0.1 };
const POPLAR_LEAF: Leaf = { ratio: 0.82, belly: 0.72, lobes: 0, deep: 0, teeth: 0.1, tip: 0.3, leaflets: 0, long: 0.08, mass: 80, area: 5.5, tilt: 55, hang: 0.18 };
/** A species of a world, by its number there: no two worlds' first alike. */
export const seedIn = (world: number, nth: number) => (world ? (Math.imul(world, 2654435761) ^ Math.imul(nth + 1, 40503)) >>> 1 : nth);

export function speciesOf(seed: number, p: TreePlace, w: TreeWorld = EARTH): Species {
  const r = stream(seed, 12);
  const [led, fine, droop, bold, spread, bark, , hue, great] = [r(), r(), r(), r(), r(), r(), r(), r(), r()] as const;
  const mark = markOf(w, p), here = yearOf(p), mean = meanOf(p.warmth), moist = moistOf(p);
  // Its place as its shape answers to it, each 0 to 1; its trees further apart where it burns, or where it is dim.
  const c = { wet: clamp(0.66 * Math.sqrt(moist)), warm: clamp((mean + 2) / 25), wind: clamp((p.wind - 2.5) / 5.5), open: p.open + (1 - p.open) * clamp(0.4 * mark.burnt + 0.25 * mark.dim) };
  const column = led > 0.66 && c.open < 0.7;
  // (Umbrellas: most trees of an open land that is dry, or dry a part of its year.)
  const parched = Math.max(clamp((0.6 - c.wet) / 0.2), clamp(asks(here).dry / 0.3));
  const flat = !column && c.open > 0.6 && stream(seed, 18)() < 0.78 * parched ? lerp(0.45, 1, droop) : 0;
  // A few stand far over their wood, where it is wet and nothing burns or blows.
  const giant = !flat && great > 0.92 && moist > 1.1 && mean > 8 && mark.burnt < 0.1 && c.wind < 0.3 && c.open < 0.5;
  const usual = lerp(5, 32, c.wet ** 0.8 * (0.45 + 0.55 * c.warm)) * lerp(0.8, 1.2, bold) * (1 - 0.35 * c.wind) * (1 - 0.3 * c.open) * mark.height;
  const tall = giant ? Math.min(0.9 * mark.ceiling, usual * lerp(1.35, 1.7, fine)) : Math.min(0.7 * mark.ceiling, usual);
  const weeps = !column && !flat && droop > 0.82 && c.wet > 0.5;
  const genes: Genes = {
    tall,
    wide: tall * lerp(0.36, 0.85, c.open) * (column ? 0.8 : giant ? 0.95 : 1.15) * lerp(0.8, 1.25, spread) * mark.reach,
    base: clamp((column ? lerp(0.08, 0.3, 1 - c.open) : lerp(0.5, 0.2, c.open) * lerp(0.85, 1.15, fine)) + 0.14 * mark.burnt, 0, 0.62),
    foot: footFor(tall, c.open, column) * mark.stout + 0.006 * (mark.bark - 1.6),
    widest: column ? 0.3 : lerp(0.58, 0.42, c.open),
    under: 2,
    over: column ? 1.4 : 2,
    flat,
    lead: column ? lerp(0.55, 0.6, led) : flat ? lerp(0.462, 0.478, led) : lerp(0.47, 0.495, led),
    // (A heavy world's boughs leave steeply and short, a light one's reach out level.)
    angle: (column ? lerp(0.45, 1.1, droop) : lerp(0.7, 1.05, c.open)) * Math.sqrt(mark.reach),
    space: column ? 0.25 : lerp(0.4, 0.62, c.open),
    rise: column ? 0.35 : lerp(0.18, 0.02, flat),
    riseSide: (column ? lerp(0.2, 0.05, droop) : flat ? 0 : weeps ? -0.14 * Math.sqrt(w.gravity) : lerp(0.1, -0.02, droop)) + (weeps ? 0 : 0.2 * (1 - mark.reach)),
    shed: (column ? 0.12 : lerp(0.18, 0.34, 1 - c.open)) + 0.06 * mark.burnt,
    wander: lerp(0.18, 0.42, (1 - c.wet) * 0.7 + 0.3 * c.wind),
    crook: (0.2 * (1 - c.wet) + 0.1 * c.wind) * (column ? 0.4 : 1),
    lop: 0.5,
    years: flat ? 24 : 20,
    vigour: flat ? 2.4 : 1.9,
  };
  // (A straight stem gains two joints a year at most: years enough to reach its top.)
  if (column) genes.years = Math.round(genes.tall / stepOf(genes) / 2 + 5);
  const habit = habitOf(here, stream(seed, 14)()), early = 2 * stream(seed, 15)() - 1;
  // Its leaves, from its place (foliage.ts), thick ones darker; its bark by a draw of its own: pale ones rarer, oftener in the cold; thick and dark where it
  // burns; green with moss where old woods never do.
  const leaf = leafOf(leafPlace(p, w, tall, habit === 'keeps'), stream(seed, 13));
  const thick = clamp((leaf.mass - 80) / 120);
  const pale = mark.burnt < 0.3 && bark > 0.78 - 0.18 * clamp((5 - p.warmth[2]) / 10);
  const under: [V3, V3] = [times(mix(mix(LEAF, TUFT, 0.35 * hue), [0.4, 0.45, 0.3], 0.5 * (1 - c.wet)), 1 - 0.22 * thick), times(mix(mix(LEAF2, LEAF, hue), [0.31, 0.36, 0.24], 0.5 * (1 - c.wet)), 1 - 0.28 * thick)];
  const colours = coloursOf(under, w, p, habit, stream(seed, 16));
  const matter: Matter = {
    bark: mix(mix(pale ? [0.62, 0.6, 0.54] : mix(BARK, [0.42, 0.37, 0.31], bark), [0.2, 0.165, 0.14], 0.65 * mark.burnt), [0.27, 0.31, 0.19], 0.4 * mark.mossy),
    barkMat: (pale || bark < 0.2) && mark.burnt < 0.3 ? MAT.beech : MAT.oak,
    cols: colours.cols,
    twigCol: [0.42, 0.37, 0.31],
    leaf: weeps ? { ...leaf, hang: Math.max(0.6, leaf.hang) } : leaf,
  };
  const form: Form = giant ? 'giant' : column ? 'column' : flat ? 'flat' : tall < 7 ? 'small' : 'broad';
  return { seed, genes, matter, young: mark.young, form, mark, colours, habit, early, year: leafYear(here, habit, early) };
}

const blend = (a: V3, b: V3, t: number) => mix(a, b, clamp(t));
/** A species as its year has it at `phase` (year.ts): its leaves' tones, how many of them are on it. */
export function lookOf(s: Pick<Species, 'colours' | 'year' | 'habit'>, phase: number): Look {
  const [leaves, fresh, turned] = [atPhase(s.year.leaves, phase), atPhase(s.year.fresh, phase), atPhase(s.year.turned, phase)];
  const { colours: c, habit } = s;
  if (habit === 'keeps') {
    // (A little darker in the cold is the light's part: the crown's newest shoots alone show here.)
    const tone = (k: 0 | 1) => blend([1, 1, 1], c.fresh[k], k ? fresh : 0.6 * fresh);
    return { tone: [tone(0), tone(1)], leaves: 1 };
  }
  if (leaves < Math.max(0.03, c.held)) return { tone: c.dead, leaves: c.held };
  // (Those still on it when most have gone are dead already.)
  const tone = (k: 0 | 1) => blend(blend(blend([1, 1, 1], c.fresh[k], fresh), c.turns[k], turned), c.dead[k], turned > 0.9 ? 1 - leaves / 0.5 : 0);
  return { tone: [tone(0), tone(1)], leaves };
}

/** Two species as ours are, to judge the grower by: their heights, widths, leaves and barks, grown (kinds.ts `oak`, `poplar`), in mild woods. */
const like = (seed: number, form: Form, genes: Genes, matter: Matter, colours: Pick<Colours, 'fresh' | 'turns' | 'dead' | 'held'>): Species => ({
  seed, form, genes, matter, young: 1, mark: markOf(EARTH, CLIMATES.mild), habit: 'cold', early: 0,
  colours: { cols: matter.cols as [V3, V3], guise: 'plain', autumn: 'gold', shade: { hue: 0, light: 0 }, ...colours },
  year: leafYear(yearOf(CLIMATES.mild), 'cold'),
});
export const LIKE: Record<'oak' | 'poplar', Species> = {
  oak: like(
    1,
    'broad',
    { tall: 22, wide: 14, base: 0.3, foot: 0.46, widest: 0.5, under: 2.2, over: 2.1, flat: 0, lead: 0.482, angle: 0.85, space: 0.5, rise: 0.12, riseSide: 0.04, shed: 0.28, wander: 0.3, crook: 0.06, lop: 0.5, years: 20, vigour: 1.9 },
    { bark: times(BARK, 0.95), barkMat: MAT.oak, cols: [LEAF, LEAF2], twigCol: [0.42, 0.37, 0.31], leaf: OAK_LEAF },
    { fresh: [[1.35, 1.22, 0.78], [1.2, 1.3, 0.88]], turns: [[1.9, 1.05, 0.62], [1.75, 0.8, 0.6]], dead: [[1.75, 0.82, 0.95], [1.55, 0.72, 0.85]], held: 0.04 },
  ),
  poplar: like(
    2,
    'column',
    { tall: 25, wide: 5, base: 0.08, foot: 0.4, widest: 0.35, under: 2.4, over: 1.5, flat: 0, lead: 0.57, angle: 0.42, space: 0.2, rise: 0.35, riseSide: 0.3, shed: 0.12, wander: 0.16, crook: 0.02, lop: 0.3, years: 32, vigour: 2 },
    { bark: [0.45, 0.42, 0.38], barkMat: MAT.oak, cols: [[0.3, 0.46, 0.18], [0.24, 0.38, 0.15]], twigCol: [0.4, 0.36, 0.3], leaf: POPLAR_LEAF },
    { fresh: [[1.25, 1.05, 0.7], [1.2, 1.1, 0.8]], turns: [[2.1, 1.8, 0.5], [2.2, 1.7, 0.45]], dead: [[1.6, 1.1, 0.6], [1.5, 1, 0.6]], held: 0 },
  ),
};

/** A species' numbers at an age (0 young, 1 grown, 2 old; `young`: how much stouter its young are for their world): the young slender, leafy low and pointed; the old broader than taller, stout, its crown open. */
export function genesAt(g: Genes, age: number, young = 1): Genes {
  if (age === 1) return g;
  const toTop = (o: Genes): Genes => (o.lead > 0.52 ? { ...o, years: Math.max(o.years, Math.round(o.tall / stepOf(o) / 2 + 5)) } : o);
  if (age === 0) return toTop({ ...g, tall: g.tall * 0.42, wide: g.wide * 0.36, base: g.base * 0.55, foot: g.foot * 0.42 ** 1.35 * young, lead: Math.max(g.lead, 0.535), over: Math.min(g.over, 1.5), widest: 0.35, flat: g.flat * 0.35, angle: Math.min(g.angle, 0.9), space: 0.25, rise: 0.3, riseSide: Math.max(0.1, g.riseSide), crook: g.crook * 0.5, shed: 0.12, years: 16 });
  return toTop({ ...g, tall: g.tall * 1.16, wide: g.wide * 1.32, foot: g.foot * 1.65, lead: g.lead - (g.lead > 0.52 ? 0.02 : 0.006), shed: g.shed * 0.9, crook: g.crook * 1.3, lop: g.lop * 1.7, years: g.years + 4, vigour: g.vigour * 1.1 });
}

/** What became of a tree: how many tries it took, what was wrong with those left (and with it, if none was good), its time, ms. */
export type Grown = { tree: Tree; facts: { tries: number; wrong: string[]; grew: number; meshed: number; tall: number } };
const TRIES = 6;

/** One tree of a species, by its own seed: so much taller, broader, more bent or lopsided than its kin; grown again when its check finds a fault. */
export function makeGrown(species: Grows, tree: number, age: number): Grown {
  const started = performance.now();
  const at = genesAt(species.genes, age, species.young);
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
