// Species made up from a seed (docs/SEEDED_TREES_PLAN.md): a place's climate leans each number, its world's gravity, air and star another way (world.ts), a few
// free genes choose within it, what goes together in real trees goes together here (docs/seeded-trees-plan/01: height and thickness, crown and openness,
// leaf and rain); its colours are its world's (pigment.ts), its year its place's (year.ts); then each tree of it, its own.
// Phases 1 and 2: broad trees and columns; the other kinds of tree come with phase 3.
import { agedBy, ANCIENT, DEAD, GROWN, HALF, isDead, RELIC, YOUNG } from './ageing.ts';
import { barkAt, barkOf } from './bark.ts';
import { leafOf, type Leaf, type LeafPlace } from './foliage.ts';
import { faults, grow, stepOf, stream, type Genes, type Skeleton, type V3 } from './growth.ts';
import { treeFrom, type Matter } from './grownMesh.ts';
import type { Look } from './kinds.ts';
import type { Tree } from './make.ts';
import { coloursOf, greenOf, type Colours } from './pigment.ts';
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
/** What of it makes its trees: all the worker is sent. `young`: how much stouter than the grown its young stand (a heavy world's); `most`: the tallest any could be there, m. */
export type Grows = { seed: number; genes: Genes; matter: Matter; young: number; most: number };
/** Its own way to stand among others (stands.ts), each 0 to 1: the shade it bears; whether it comes first, on ground laid open. */
export type Ways = { shade: number; first: number };
export type Species = Grows & { ways: Ways; /** Its form, in a word. */ form: Form; mark: WorldMark; colours: Colours; habit: Habit; /** Its own pace, -1 to 1: some weeks before others, or after. */ early: number; year: LeafYear };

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
/** A species of a world, by its number there: no two worlds' first alike. */
export const seedIn = (world: number, nth: number) => (world ? (Math.imul(world, 2654435761) ^ Math.imul(nth + 1, 40503)) >>> 1 : nth);

export function speciesOf(seed: number, p: TreePlace, w: TreeWorld = EARTH): Species {
  const r = stream(seed, 12);
  const [led, fine, droop, bold, spread, , , hue, great] = [r(), r(), r(), r(), r(), r(), r(), r(), r()] as const;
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
  // Its way to stand: those that bear shade come late and keep their low boughs; those that come first want all the light, and drop them (docs/seeded-trees-plan/01, 07).
  const [bears, comes, trunks] = [stream(seed, 20)(), stream(seed, 21)(), stream(seed, 22)] as const;
  const ways: Ways = { shade: clamp(lerp(bears, 0.15, 0.6 * c.open)), first: clamp(1.05 - bears + 0.5 * (comes - 0.5)) };
  // Several trunks from one foot: one species in ten or so of a wood, one in three where it is dry or burns, and its trees sprout again from the root (07).
  const several = !giant && trunks() < (0.1 + 0.3 * clamp((0.6 - c.wet) / 0.25) + 0.2 * mark.burnt) * (column ? 0.4 : 1), stems = several ? 2 + Math.floor(2.99 * trunks()) : 1;
  const weeps = !column && !flat && droop > 0.82 && c.wet > 0.5;
  const genes: Genes = {
    tall,
    wide: tall * lerp(0.36, 0.85, c.open) * (column ? 0.8 : giant ? 0.95 : 1.15) * lerp(0.8, 1.25, spread) * mark.reach,
    base: clamp((column ? lerp(0.08, 0.3, 1 - c.open) : lerp(0.5, 0.2, c.open) * lerp(0.85, 1.15, fine)) * lerp(1.2, 0.72, ways.shade) + 0.14 * mark.burnt, 0, 0.62),
    // (Several trunks: each a little slimmer than one alone would be, so more wood in all at their foot.)
    foot: (footFor(tall, c.open, column) * mark.stout + 0.006 * (mark.bark - 1.6)) * (1 + 0.18 * (stems - 1)),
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
    stems,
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
  // Its leaves, from its place (foliage.ts), thick ones darker, all painted green here: its world's pigment is put in them after (pigment.ts). Its bark (bark.ts).
  const leaf = leafOf(leafPlace(p, w, tall, habit === 'keeps'), stream(seed, 13));
  const thick = clamp((leaf.mass - 80) / 120);
  const dry = 0.5 * (1 - c.wet), under: [V3, V3] = [times(greenOf(0.12 + 0.1 * hue + 0.3 * dry), 1 - 0.22 * thick), times(greenOf(0.04 + 0.08 * hue + 0.22 * dry), 0.97 - 0.28 * thick)];
  const colours = coloursOf(under, w, p, habit, stream(seed, 16));
  // (Its ridges no wider than its trunk can bear: a slim one's finer.)
  const rind = barkOf(p, mark, stream(seed, 19)), bark = { ...rind, wide: Math.min(rind.wide, 0.02 + 0.16 * genes.foot) };
  const matter: Matter = {
    bark,
    cols: colours.cols,
    twigCol: mix(bark.kind === 'paper' ? bark.under : bark.col, [0.4, 0.35, 0.29], 0.5),
    leaf: weeps ? { ...leaf, hang: Math.max(0.6, leaf.hang) } : leaf,
  };
  const form: Form = giant ? 'giant' : column ? 'column' : flat ? 'flat' : tall < 7 ? 'small' : 'broad';
  return { seed, ways, genes, matter, young: mark.young, most: 0.95 * mark.ceiling, form, mark, colours, habit, early, year: leafYear(here, habit, early) };
}

const blend = (a: V3, b: V3, t: number) => mix(a, b, clamp(t));
/** A species as its year has it at `phase` (year.ts): its leaves' tones, how many of them are on it; a dead one, none, ever. */
export function lookOf(s: Pick<Species, 'colours' | 'year' | 'habit'>, phase: number, age: number = GROWN): Look {
  if (isDead(age)) return { tone: s.colours.dead, leaves: 0 };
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

/** A species' numbers at an age (ageing.ts; `young`: how much stouter its young are for their world; `most`: no higher, m): the young slender, leafy low and pointed, the half-grown between it and the grown; the old broader than taller, stout, its crown open;
 * the ancient higher and vast, its trunk three times as thick and more, gnarled, its great boughs few; the dead as they died, grown or ancient. */
export function genesAt(g: Genes, age: number, young = 1, most = Infinity): Genes {
  if (age === GROWN || age === DEAD) return g;
  const toTop = (o: Genes): Genes => (o.lead > 0.52 ? { ...o, years: Math.max(o.years, Math.round(o.tall / stepOf(o) / 2 + 5)) } : o);
  if (age === HALF)
    return toTop({ ...g, tall: g.tall * 0.7, wide: g.wide * 0.64, base: g.base * 0.8, foot: g.foot * 0.7 ** 1.45 * (1 + 0.5 * (young - 1)), lead: g.lead > 0.52 ? g.lead : 0.5 * g.lead + 0.5 * 0.525, over: Math.min(g.over, 1.75), widest: Math.min(g.widest, 0.42), flat: g.flat * 0.7, rise: 0.5 * g.rise + 0.12, riseSide: Math.max(g.riseSide, 0.5 * g.riseSide + 0.05), crook: g.crook * 0.75, shed: 0.5 * g.shed + 0.07, years: 18 });
  if (age === YOUNG) return toTop({ ...g, tall: g.tall * 0.42, wide: g.wide * 0.36, base: g.base * 0.55, foot: g.foot * 0.42 ** 1.35 * young, lead: Math.max(g.lead, 0.535), over: Math.min(g.over, 1.5), widest: 0.35, flat: g.flat * 0.35, angle: Math.min(g.angle, 0.9), space: 0.25, rise: 0.3, riseSide: Math.max(0.1, g.riseSide), crook: g.crook * 0.5, shed: 0.12, years: 16 });
  if (age === ANCIENT || age === RELIC) {
    const tall = Math.min(most, g.tall * 1.32);
    return toTop({ ...g, tall, wide: g.wide * 1.7, base: g.base * 0.75, foot: Math.max(3 * g.foot, 0.042 * tall), lead: g.lead - (g.lead > 0.52 ? 0.025 : 0.012), shed: g.shed * 1.1, wander: Math.min(0.5, g.wander * 1.25), crook: Math.min(0.3, g.crook * 1.5 + 0.03), lop: Math.min(1.1, g.lop * 1.8), years: g.years + 5, vigour: g.vigour * 1.1 });
  }
  return toTop({ ...g, tall: g.tall * 1.16, wide: g.wide * 1.32, foot: g.foot * 1.65, lead: g.lead - (g.lead > 0.52 ? 0.02 : 0.006), shed: g.shed * 0.9, crook: g.crook * 1.3, lop: g.lop * 1.7, years: g.years + 4, vigour: g.vigour * 1.1 });
}

/** What a tree is made of at an age (bark.ts barkAt); a dead one's twigs weathered as its wood. */
const matterAt = (m: Matter, age: number): Matter => ({ ...m, bark: barkAt(m.bark, age), ...(isDead(age) ? { twigCol: mix(m.twigCol, [0.4, 0.37, 0.33], 0.7) } : {}) });

/** What became of a tree: how many tries it took, what was wrong with those left (and with it, if none was good), its time, ms. */
export type Grown = { tree: Tree; facts: { tries: number; wrong: string[]; grew: number; meshed: number; tall: number; /** Where a young tree may grow on it, a dead one broken or fallen (ageing.ts); the far end of what lies of it. */ perch?: V3; end?: V3 } };
const TRIES = 6;

/** One tree of a species, by its own seed: so much taller, broader, more bent or lopsided than its kin; grown again when its check finds a fault. */
export function makeGrown(species: Grows, tree: number, age: number): Grown {
  const started = performance.now();
  const at = genesAt(species.genes, age, species.young, species.most);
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
  const salt = species.seed * 31 + tree, left = agedBy(best!, age, salt), tree3d = treeFrom(left, matterAt(species.matter, age), salt, age);
  return { tree: tree3d, facts: { tries, wrong, grew: Math.round(grew), meshed: Math.round(performance.now() - started - grew), tall: left.top, ...(left.perch ? { perch: left.perch } : {}), ...(left.end ? { end: left.end } : {}) } };
}
