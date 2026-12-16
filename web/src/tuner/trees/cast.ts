// Which of a place's species make its wood, and how many of its trees each is (docs/SEEDED_TREES_PLAN.md: "two to four main trees a wood", "a world's two main trees must
// differ in height, outline or leaf"): the first plain one, then each time the one most unlike those taken; a rare one; a wet close wood's giant. Pure.
import type { Cover } from '../camera/cover.ts';
import type { Species } from './species.ts';
import { markOf, meanOf, moistOf, type TreePlace, type TreeWorld } from './world.ts';

/** How unlike two species look, 0 the same: what people notice first weighs most (height, outline, leaf), then colour and bark. */
export function unlike(a: Species, b: Species): number {
  const kin = (s: Species) => (s.matter.leaf.needles ? 3 : s.matter.leaf.leaflets ? 2 : s.matter.leaf.lobes ? 1 : 0), ln = (x: number, y: number) => Math.abs(Math.log(x / y));
  return (
    0.8 * Math.abs(a.ways.shade - b.ways.shade) + 2 * ln(a.genes.tall, b.genes.tall) + 1.2 * Number(a.form !== b.form) + 1.4 * Math.abs(a.genes.bottle - b.genes.bottle) + 0.6 * Number(a.genes.stilts > 0 !== b.genes.stilts > 0) + 0.7 * Number(a.genes.stems > 1 !== b.genes.stems > 1) + 0.7 * Number(kin(a) !== kin(b)) + ln(a.genes.wide / a.genes.tall, b.genes.wide / b.genes.tall) +
    0.6 * Number(a.colours.guise !== b.colours.guise) + Math.abs(a.colours.shade.hue - b.colours.shade.hue) / 24 + 2 * Math.abs(a.colours.shade.light - b.colours.shade.light) + 0.35 * Number(a.matter.bark.kind !== b.matter.bark.kind) + Math.abs(a.matter.bark.col[0] - b.matter.bark.col[0])
  );
}

/** Of a hundred trees, how many are the first, the second...; the last of them the rare one: a wood's, a savanna's, a jungle's (more mixed). */
const SHARES: Partial<Record<Cover, readonly number[]>> & { wood: readonly number[] } = { wood: [48, 30, 18, 4], savanna: [72, 24, 4], jungle: [27, 23, 20, 16, 10, 4] };
/** `nth`: which of the species given. */
export type Part = { nth: number; share: number; giant: boolean };

export function castOf(species: readonly Species[], cover: Cover): Part[] {
  const shares = SHARES[cover] ?? SHARES.wood, left = new Set(species.keys());
  const usual = (k: number) => species[k]!.form !== 'giant' && species[k]!.colours.guise !== 'red';
  const taken: number[] = [];
  const take = (from: number[]) => {
    const nearest = (k: number) => Math.min(...taken.map((t) => unlike(species[k]!, species[t]!)));
    const next = taken.length ? from.reduce((a, b) => (nearest(b) > nearest(a) ? b : a), from[0]!) : from[0]!;
    taken.push(next);
    left.delete(next);
  };
  // (The rare one: any of those left but a giant, the most unlike of all.)
  // (From the place's first few alone, some more each time: they come as often as its climate has them; the odd one of twelve is not every wood's second tree.)
  shares.forEach((_, n) => {
    const last = n === shares.length - 1, all = [...left].filter((k) => (last ? species[k]!.form !== 'giant' : usual(k))), some = last ? all : all.filter((k) => k < 3 + 2 * n);
    if (all.length) take(some.length ? some : all);
  });
  const all = taken.map((nth, n) => ({ nth, share: shares[n]!, giant: false })), giant = species.findIndex((s) => s.form === 'giant');
  return giant >= 0 && cover !== 'savanna' ? [...all, { nth: giant, share: 0, giant: true }] : all;
}

/** A place's land as the game would have it, by its climate, where no map says. */
export function coverFor(p: TreePlace): Cover {
  const mean = meanOf(p.warmth);
  return p.open > 0.6 ? 'savanna' : mean > 19 && moistOf(p) > 1 ? 'jungle' : mean < 5 ? 'taiga' : 'woods';
}
/**
 * How many trees in one are ancient, and how many stand dead (J, but a wood's dead: treePlaces.ts SNAGS, 4 in 100): one ancient a hectare or so, more where nothing ever burns,
 * hardly any where it often does; the dead few there too, and few where they soon rot.
 */
export function eldersOf(w: TreeWorld, p: TreePlace, cover: Cover): { ancient: number; dead: number } {
  const m = markOf(w, p);
  return {
    ancient: (cover === 'savanna' ? 0.02 : cover === 'taiga' ? 0.003 : cover === 'jungle' ? 0.012 : 0.007) * (1 + 1.5 * m.mossy) * (1 - 0.85 * m.burnt),
    dead: (cover === 'jungle' ? 0.015 : cover === 'savanna' ? 0.025 : 0.04) * (1 + 0.5 * m.mossy) * (1 - 0.75 * m.burnt),
  };
}
/** How many of the trees its land's rule grows stand there: fewer where it burns or is dim (docs/seeded-trees-plan/02), or where its trees are said to stand apart. */
export function standingShare(w: TreeWorld, p: TreePlace, mapped: boolean): number {
  const m = markOf(w, p), apart = mapped || p.open > 0.6 ? 0 : Math.max(0, (p.open - 0.3) / 0.4);
  return (1 - 0.35 * m.burnt) * (1 - 0.2 * m.dim) * (1 - 0.6 * apart);
}
