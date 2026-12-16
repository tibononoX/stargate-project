// Species made up from a seed (docs/SEEDED_TREES_PLAN.md): a place's climate leans each number, its world's gravity, air and star another way (world.ts), a few
// free genes choose within it, what goes together in real trees goes together here (docs/seeded-trees-plan/01: height and thickness, crown and openness,
// leaf and rain); its colours are its world's (pigment.ts), its year its place's (year.ts); then each tree of it, its own.
// Phases 1 and 2: broad trees and columns; the other kinds of tree come with phase 3.
import { agedBy, ANCIENT, DEAD, GROWN, HALF, isDead, OLD, RELIC, YOUNG } from './ageing.ts';
import { barkAt, barkOf, stemBark } from './bark.ts';
import { coniferOf } from './conifers.ts';
import { leafOf, type Leaf, type LeafPlace } from './foliage.ts';
import { faults, grow, stepOf, stream, type Genes, type Skeleton, type V3 } from './growth.ts';
import { treeFrom, type Matter } from './grownMesh.ts';
import type { Look } from './kinds.ts';
import type { Tree } from './make.ts';
import { growForked, growPlume, plumeFaults, type Forked, type Plume } from './plume.ts';
import { tuftAt, tuftOf } from './tufts.ts';
import { growSpire, spireFaults, type Spire } from './spire.ts';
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

export type Form = 'broad' | 'column' | 'flat' | 'giant' | 'small' | 'spire' | 'palm' | 'fern' | 'forked';
/** How its trees are built: a crown grown bud by bud (growth.ts), a straight stem in rings of boughs (spire.ts), a tuft of leaves on a stem, or on each of its forks (plume.ts). */
export type Build = { as: 'crown' } | { as: 'spire'; spire: Spire } | { as: 'plume'; plume: Plume; forked: Forked };
/** What of it makes its trees: all the worker is sent. `young`: how much stouter than the grown its young stand (a heavy world's); `most`: the tallest any could be there, m. */
export type Grows = { seed: number; genes: Genes; build: Build; matter: Matter; young: number; most: number };
/** Its own way to stand among others (stands.ts), each 0 to 1: the shade it bears; whether it comes first, on ground laid open; how much of it stands in the roof (a tree fern, a wood's palm: mostly under it). */
export type Ways = { shade: number; first: number; roof: number };
/**
 * What a place in a world's lands asks of the species that fills it (camera/worldTrees.ts), as little as it can: of what kind; tall so many times its climate's own; and, of a broad one, whether
 * it is a giant, an umbrella, a column, swollen, on props, on planks, weeping, evergreen, mossy (none said: its seed's). A `larch`: a spire that sheds.
 */
export type Want = { kind: 'broad' | 'spire' | 'larch' | 'pine' | 'cypress' | 'palm' | 'fern' | 'forked'; tall?: number; giant?: boolean; flat?: boolean; column?: boolean; bottle?: boolean; stilts?: boolean; planks?: boolean; weeps?: boolean; keeps?: boolean; mossy?: boolean };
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

export function speciesOf(seed: number, p: TreePlace, w: TreeWorld = EARTH, want?: Want): Species {
  const r = stream(seed, 12);
  const [led, fine, droop, bold, spread, , , hue, great] = [r(), r(), r(), r(), r(), r(), r(), r(), r()] as const;
  const mark = markOf(w, p), here = yearOf(p), mean = meanOf(p.warmth), moist = moistOf(p);
  // Its place as its shape answers to it, each 0 to 1; its trees further apart where it burns, or where it is dim.
  const c = { wet: clamp(0.66 * Math.sqrt(moist)), warm: clamp((mean + 2) / 25), wind: clamp((p.wind - 2.5) / 5.5), open: p.open + (1 - p.open) * clamp(0.4 * mark.burnt + 0.25 * mark.dim) };
  const asks_ = want?.kind, tufted = asks_ === 'palm' || asks_ === 'fern' || asks_ === 'forked';
  const tuft = want && !tufted ? null : tuftOf(seed, p, mark, c.open, tufted ? asks_ : undefined);
  const cone = tuft || asks_ === 'broad' ? null : coniferOf(seed, p, mark, w.gravity, c.open, tufted ? undefined : asks_);
  /** What was said of it, or its own draw. */
  const said = (as: boolean | undefined, own: boolean) => (want && as !== undefined ? as : own);
  const column = cone ? cone.as === 'cypress' : !tuft && said(want?.column, led > 0.66 && c.open < 0.7);
  // (Umbrellas: most trees of an open land that is dry, or dry a part of its year.)
  const parched = Math.max(clamp((0.6 - c.wet) / 0.2), clamp(asks(here).dry / 0.3));
  const flat = cone ? cone.flat : !tuft && !column && said(want?.flat, c.open > 0.6 && stream(seed, 18)() < 0.78 * parched) ? lerp(0.45, 1, droop) : 0;
  // A few stand far over their wood, where it is wet and nothing burns or blows.
  const giant = !cone && !tuft && !flat && said(want && !!want.giant, great > 0.92 && moist > 1.1 && mean > 8 && mark.burnt < 0.1 && c.wind < 0.3 && c.open < 0.5);
  const usual = lerp(5, 32, c.wet ** 0.8 * (0.45 + 0.55 * c.warm)) * lerp(0.8, 1.2, bold) * (1 - 0.35 * c.wind) * (1 - 0.3 * c.open) * mark.height;
  const size = want?.tall ?? 1;
  const tall = size * (tuft ? Math.min(0.7 * mark.ceiling, tuft.tall) : cone ? Math.min(0.7 * mark.ceiling, cone.tall) : giant ? Math.min(0.9 * mark.ceiling, usual * lerp(1.35, 1.7, fine)) : Math.min(0.7 * mark.ceiling, usual));
  // Its way to stand: those that bear shade come late and keep their low boughs; those that come first want all the light, and drop them (docs/seeded-trees-plan/01, 07).
  const [bears, comes, trunks] = [stream(seed, 20)(), stream(seed, 21)(), stream(seed, 22)] as const;
  // (A tree fern, a wet wood's palm: born in shade; an open land's: not.)
  // (A pine, a larch: the first on bare ground, never in shade; a spruce, a fir bears it.)
  const light = cone && (cone.as === 'pine' || cone.sheds), dark = cone?.as === 'spire' && !cone.sheds;
  const ways: Ways = tuft ? { shade: tuft.as === 'fern' ? 0.85 : tuft.as === 'palm' ? 0.75 * (1 - c.open) + 0.1 * bears : 0.1, first: 0.3 + 0.5 * comes, roof: tuft.as === 'fern' ? 0.1 : tuft.as === 'palm' ? lerp(0.35, 1, c.open) : 1 } : light ? { shade: 0.15 * bears, first: 0.7 + 0.3 * comes, roof: 1 } : dark ? { shade: 0.5 + 0.5 * bears, first: 0.5 * comes, roof: 1 } : { shade: clamp(lerp(bears, 0.15, 0.6 * c.open)), first: clamp(1.05 - bears + 0.5 * (comes - 0.5)), roof: 1 };
  // Several trunks from one foot: one species in ten or so of a wood, one in three where it is dry or burns, and its trees sprout again from the root (07).
  const several = !cone && !tuft && !giant && !want?.bottle && !want?.stilts && !want?.planks && trunks() < (0.1 + 0.3 * clamp((0.6 - c.wet) / 0.25) + 0.2 * mark.burnt) * (column ? 0.4 : 1), stems = several ? 2 + Math.floor(2.99 * trunks()) : 1;
  // Swollen with water, where a long dry season follows rains and nothing freezes; on props in hot wet ground; with planks under the tall ones of a hot wet wood.
  const [swells, props, boards] = [stream(seed, 27), stream(seed, 28), stream(seed, 29)], hot = clamp((mean - 18) / 4) * clamp((Math.min(...p.warmth) - 6) / 6);
  const bottle = !cone && !tuft && !several && said(want?.bottle, c.open > 0.5 && swells() < 0.15 * hot * clamp(asks(here).dry / 0.25)) ? lerp(0.45, 1, swells()) : 0;
  const soaked = hot * clamp((moist - 1.1) / 0.5), stilts = !cone && !giant && said(want?.stilts, tuft ? tuft.as === 'forked' && props() < 0.4 : !several && tall < 25 && props() < 0.11 * soaked) ? lerp(0.35, 1, props()) : 0;
  const planks = (want?.planks || !cone) && !tuft && !stilts && said(want?.planks, tall > 17 && boards() < (giant ? 0.9 : 0.4) * soaked) ? lerp(0.5, 1, boards()) : 0;
  const weeps = !cone && !tuft && !column && !flat && said(want?.weeps, droop > 0.82 && c.wet > 0.5);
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
    bottle,
    stilts,
    planks,
    shed: (column ? 0.12 : lerp(0.18, 0.34, 1 - c.open)) + 0.06 * mark.burnt,
    wander: lerp(0.18, 0.42, (1 - c.wet) * 0.7 + 0.3 * c.wind),
    crook: (0.2 * (1 - c.wet) + 0.1 * c.wind) * (column ? 0.4 : 1),
    lop: 0.5,
    years: flat ? 24 : 20,
    vigour: flat ? 2.4 : 1.9,
  };
  // (As wide as it is high, it has more to fill: more to give, or it never gets to its top.)
  if (!flat && !column && !bottle) genes.vigour += 0.55 * clamp((genes.wide / genes.tall - 0.6) / 0.35);
  // (A straight stem gains two joints a year at most: years enough to reach its top.)
  // (A pine's: a high bare stem, its crown a few flat masses on top.)
  if (cone?.as === 'pine') Object.assign(genes, { base: clamp(cone.bare + 0.1 * mark.burnt, 0.1, 0.66), wide: tall * cone.wide * (flat ? 1.35 : 1) * mark.reach, foot: footFor(tall, c.open, true) * mark.stout * 1.25, shed: 0.36, lop: 0.8, over: cone.led ? 1.5 : 2.4, under: 1.5, widest: 0.4, ...(flat ? {} : { lead: cone.led ? lerp(0.54, 0.565, fine) : lerp(0.49, 0.51, fine), angle: lerp(0.95, 1.25, droop) * Math.sqrt(mark.reach), rise: 0.12, riseSide: 0.11, space: 0.42, vigour: 1.8, years: 20 }) });
  // (A narrow crown grows by short joints: years enough to reach its top.)
  if (cone?.as === 'pine') genes.years = Math.max(genes.years, Math.round((genes.tall / stepOf(genes)) * (cone.led && !flat ? 0.5 : 0.62) + 5));
  // (A bottle: no taller for its girth, its limbs few, short and level, a thin crown.)
  if (bottle) Object.assign(genes, { tall: 0.82 * tall, wide: 0.82 * tall * lerp(0.6, 0.95, spread) * mark.reach, base: lerp(0.42, 0.62, fine), flat: Math.min(flat, 0.35), lead: 0.48, shed: 0.4, vigour: 1.7, years: 17 });
  if (tuft) Object.assign(genes, { wide: tuft.wide, foot: tuft.foot, stems: tuft.stems, base: 1 - Math.min(0.5, tuft.frond.long / tall), crook: 0.5 * genes.crook });
  if (cone?.as === 'cypress') Object.assign(genes, { base: 0.5 * genes.base, wide: 0.72 * genes.wide });
  if (cone?.as === 'spire') Object.assign(genes, { wide: tall * cone.slim * lerp(0.9, 1.15, spread) * mark.reach, base: clamp(lerp(0.34, 0.03, c.open) * lerp(1.25, 0.55, ways.shade) + 0.1 * mark.burnt, 0.02, 0.5), crook: 0.25 * genes.crook });
  if (column) genes.years = Math.round(genes.tall / stepOf(genes) / 2 + 5);
  const habit = tuft ? 'keeps' : cone ? (cone.sheds ? 'cold' : 'keeps') : want?.keeps ? 'keeps' : habitOf(here, stream(seed, 14)()), early = 2 * stream(seed, 15)() - 1;
  // Its leaves, from its place (foliage.ts), thick ones darker, all painted green here: its world's pigment is put in them after (pigment.ts). Its bark (bark.ts).
  const blade = leafOf(leafPlace(p, w, tall, habit === 'keeps'), stream(seed, 13));
  // (Needles: many over each other, or they would be all sky; a larch's fewer, soft.)
  const leaf: Leaf = cone ? { ...blade, long: 0.04, ratio: 0.12, lobes: 0, deep: 0, teeth: 0, tip: 0, leaflets: 0, area: cone.as === 'pine' ? 3.4 : 6, tilt: cone.as === 'pine' ? 22 : 60, hang: 0.1, needles: cone.needles } : tuft ? { ...blade, lobes: 0, teeth: 0, tip: 0, leaflets: 0, ratio: 0.5, long: 0.08 } : blade;
  const thick = cone ? (cone.sheds ? 0 : 1) : clamp((leaf.mass - 80) / 120), deep = cone && !cone.sheds ? 0.8 : 1;
  const dry = 0.5 * (1 - c.wet), under: [V3, V3] = [times(greenOf(0.12 + 0.1 * hue + 0.3 * dry), (1 - 0.22 * thick) * deep), times(greenOf(0.04 + 0.08 * hue + 0.22 * dry), (0.97 - 0.28 * thick) * deep)];
  const colours = coloursOf(under, w, p, habit, stream(seed, 16));
  // (Its ridges no wider than its trunk can bear: a slim one's finer.)
  const trunk = barkOf(p, mark, stream(seed, 19)), rind = tuft && tuft.as !== 'forked' ? stemBark(trunk, tuft.as === 'fern', stream(seed, 26)) : trunk, bark = { ...rind, ...(want?.mossy ? { moss: Math.max(0.75, rind.moss) } : {}), wide: Math.min(rind.wide, 0.02 + 0.16 * genes.foot) };
  const matter: Matter = {
    kept: habit === 'keeps',
    bark,
    cols: colours.cols,
    twigCol: mix(bark.kind === 'paper' ? bark.under : bark.col, [0.4, 0.35, 0.29], 0.5),
    leaf: weeps ? { ...leaf, hang: Math.max(0.6, leaf.hang) } : leaf,
    ...(tuft ? { frond: tuft.frond } : {}),
  };
  const form: Form = tuft ? tuft.as : cone?.as === 'spire' ? 'spire' : giant ? 'giant' : column ? 'column' : flat ? 'flat' : tall < 7 ? 'small' : 'broad';
  const build: Build = cone?.as === 'spire' ? { as: 'spire', spire: cone.spire } : tuft ? { as: 'plume', plume: tuft.plume, forked: tuft.forked } : { as: 'crown' };
  return { seed, ways, genes, build, matter, young: mark.young, most: 0.95 * mark.ceiling, form, mark, colours, habit, early, year: leafYear(here, habit, early) };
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
    return toTop({ ...g, tall: g.tall * 0.7, wide: g.wide * 0.64, base: g.base * 0.8, foot: g.foot * 0.7 ** 1.45 * (1 + 0.5 * (young - 1)), lead: g.lead > 0.52 ? g.lead : 0.5 * g.lead + 0.5 * 0.525, over: Math.min(g.over, 1.75), widest: Math.min(g.widest, 0.42), flat: g.flat * 0.7, rise: 0.5 * g.rise + 0.12, riseSide: Math.max(g.riseSide, 0.5 * g.riseSide + 0.05), crook: g.crook * 0.75, shed: 0.5 * g.shed + 0.07, years: Math.max(24, Math.round(0.8 * g.years)) });
  if (age === YOUNG) return toTop({ ...g, tall: g.tall * 0.42, wide: g.wide * 0.36, base: g.base * 0.55, foot: g.foot * 0.42 ** 1.35 * young, lead: Math.max(g.lead, 0.535), over: Math.min(g.over, 1.5), widest: 0.35, flat: g.flat * 0.35, angle: Math.min(g.angle, 0.9), space: 0.25, rise: 0.3, riseSide: Math.max(0.1, g.riseSide), crook: g.crook * 0.5, shed: 0.12, years: 16 });
  if (age === ANCIENT || age === RELIC) {
    const tall = Math.min(most, g.tall * 1.32);
    return toTop({ ...g, tall, wide: g.wide * 1.7, base: g.base * 0.75, foot: g.bottle ? 1.5 * g.foot : Math.max(3 * g.foot, 0.042 * tall), lead: g.lead - (g.lead > 0.52 ? 0.025 : 0.012), shed: g.shed * 1.1, wander: Math.min(0.5, g.wander * 1.25), crook: Math.min(0.3, g.crook * 1.5 + 0.03), lop: Math.min(1.1, g.lop * 1.8), years: g.years + 5, vigour: g.vigour * 1.1 });
  }
  return toTop({ ...g, tall: g.tall * 1.16, wide: g.wide * 1.32, foot: g.foot * 1.65, lead: g.lead - (g.lead > 0.52 ? 0.02 : 0.006), shed: g.shed * 0.9, crook: g.crook * 1.3, lop: g.lop * 1.7, years: g.years + 4, vigour: g.vigour * 1.1 });
}

/** A spire's numbers at an age: young, a child's drawing of a fir, its boughs rising, its twigs flat, green to the ground; old, bare below, ragged, its twigs hanging long. */
export function spireGenes(g: Genes, age: number, young = 1, most = Infinity): Genes {
  if (age === YOUNG) return { ...g, tall: 0.34 * g.tall, wide: 0.46 * g.wide, base: 0.03, foot: g.foot * 0.34 ** 1.3 * young, crook: 0.5 * g.crook };
  if (age === HALF) return { ...g, tall: 0.67 * g.tall, wide: 0.74 * g.wide, base: 0.45 * g.base, foot: g.foot * 0.67 ** 1.4 * (1 + 0.5 * (young - 1)) };
  if (age === GROWN || age === DEAD) return g;
  if (age === ANCIENT || age === RELIC) return { ...g, tall: Math.min(most, 1.28 * g.tall), wide: 1.3 * g.wide, base: 0.06 + 0.9 * g.base, foot: Math.max(2.3 * g.foot, 0.03 * g.tall), crook: 1.6 * g.crook + 0.02 };
  return { ...g, tall: Math.min(most, 1.13 * g.tall), wide: 1.14 * g.wide, base: 0.04 + 1.1 * g.base, foot: 1.42 * g.foot };
}
export function spireAt(s: Spire, age: number): Spire {
  if (age === YOUNG) return { ...s, gap: 0.62 * s.gap, low: Math.max(0.25, s.low + 0.4), high: Math.max(0.8, s.high), sag: 0.3 * s.sag, hang: 0.2 * s.hang, ragged: 0.2 * s.ragged, between: 0.6 * s.between };
  if (age === HALF) return { ...s, gap: 0.85 * s.gap, low: s.low + 0.18, sag: 0.7 * s.sag, hang: 0.65 * s.hang, ragged: 0.5 * s.ragged };
  if (age === OLD) return { ...s, low: s.low - 0.08, hang: Math.min(1, 1.15 * s.hang), ragged: Math.min(0.8, s.ragged + 0.14), taper: 0.88 * s.taper };
  if (age === ANCIENT || age === RELIC) return { ...s, gap: 1.12 * s.gap, low: s.low - 0.14, hang: Math.min(1, 1.2 * s.hang), ragged: Math.min(0.9, s.ragged + 0.3), taper: 0.75 * s.taper };
  return s;
}

/** What a tree is made of at an age (bark.ts barkAt); a dead one's twigs weathered as its wood. */
const matterAt = (m: Matter, age: number): Matter => ({ ...m, bark: barkAt(m.bark, age), ...(isDead(age) ? { twigCol: mix(m.twigCol, [0.4, 0.37, 0.33], 0.7) } : {}) });

/** What became of a tree: how many tries it took, what was wrong with those left (and with it, if none was good), its time, ms. */
export type Grown = { tree: Tree; facts: { tries: number; wrong: string[]; grew: number; meshed: number; tall: number; /** Where a young tree may grow on it, a dead one broken or fallen (ageing.ts); the far end of what lies of it. */ perch?: V3; end?: V3 } };
const TRIES = 6;

/** One tree of a species, by its own seed: so much taller, broader, more bent or lopsided than its kin; grown again when its check finds a fault. */
export function makeGrown(species: Grows, tree: number, age: number): Grown {
  const started = performance.now();
  const { build } = species, tuft = build.as === 'plume' ? tuftAt(species.genes, species.matter.frond!, build.plume, build.forked, age) : null;
  const at = tuft ? tuft.genes : build.as === 'spire' ? spireGenes(species.genes, age, species.young, species.most) : genesAt(species.genes, age, species.young, species.most);
  const spire = build.as === 'spire' ? spireAt(build.spire, age) : null;
  let [best, wrong]: [Skeleton | null, string[]] = [null, []];
  let tries = 0;
  while (tries < TRIES) {
    const seed = Math.imul(species.seed, 7919) + tree * 101 + tries * 100003;
    const r = stream(seed, 31);
    const bell = () => (r() + r() + r()) / 1.5 - 1;
    const v = bell();
    // (Tree 0 is the species as it is described.)
    const g: Genes = tree === 0 && tries === 0 ? at : { ...at, tall: at.tall * Math.exp(0.15 * v), wide: at.wide * Math.exp(-0.06 * v + 0.16 * bell()), foot: at.foot * Math.exp(0.2 * v + 0.08 * bell()), base: at.base * Math.exp(0.15 * bell()), lop: at.lop * (0.4 + 1.5 * r()), crook: at.crook * (0.4 + 1.3 * r()) };
    const t = tuft ? (build.as === 'plume' && build.forked.forks ? growForked(seed, g, tuft.forked) : growPlume(seed, g, tuft.plume)) : spire ? growSpire(seed, g, spire) : grow(seed, g);
    tries++;
    const bad = (tuft ? plumeFaults : spire ? spireFaults : faults)(t, g);
    if (!best || !bad.length) best = t;
    if (!bad.length) break;
    wrong = [...wrong, bad.join(', ')];
  }
  const grew = performance.now() - started;
  const salt = species.seed * 31 + tree, left = agedBy(best!, age, salt), tree3d = treeFrom(left, { ...matterAt(species.matter, age), ...(tuft ? { frond: tuft.frond } : {}) }, salt, age);
  return { tree: tree3d, facts: { tries, wrong, grew: Math.round(grew), meshed: Math.round(performance.now() - started - grew), tall: left.top, ...(left.perch ? { perch: left.perch } : {}), ...(left.end ? { end: left.end } : {}) } };
}
