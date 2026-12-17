// Which of a place's species bear their leaves in tufts, and their numbers (docs/seeded-trees-plan/08-every-kind-of-tree.md): palms where it never freezes, of feathers or of fans; tree ferns where
// it is wet, mild and shaded; forked trees of sword leaves (a dragon tree's, a screw pine's) where it is dry or by warm shores. What each is at an age. Pure.
import { ANCIENT, GROWN, HALF, OLD, RELIC, YOUNG } from './ageing.ts';
import { reachOf, type Frond } from './fronds.ts';
import { stream, type Genes } from './growth.ts';
import type { Forked, Plume } from './plume.ts';
import { meanOf, moistOf, type TreePlace, type WorldMark } from './world.ts';

const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

export type Tuft = { as: 'palm' | 'fern' | 'forked'; frond: Frond; plume: Plume; forked: Forked; tall: number; foot: number; stems: number; wide: number };
/** Of a place's species, how many are palms, tree ferns, forked trees. */
export function tuftShares(p: TreePlace, open: number): { palm: number; fern: number; forked: number } {
  const mean = meanOf(p.warmth), winter = Math.min(...p.warmth), moist = moistOf(p);
  return {
    palm: clamp((winter - 5) / 6) * clamp((mean - 16) / 5) * (moist > 1 ? 0.15 : 0.05 + 0.05 * open),
    fern: clamp((winter - 1) / 6) * clamp((moist - 1.1) / 0.5) * (1 - open) * 0.075,
    forked: clamp((winter - 2) / 6) * clamp((1.1 - moist) / 0.5) * (0.05 + 0.07 * open) + 0.015 * clamp((winter - 12) / 6),
  };
}
export function tuftOf(seed: number, p: TreePlace, mark: WorldMark, open: number, want?: Tuft['as']): Tuft | null {
  const r = stream(seed, 25), s = tuftShares(p, open), which = r();
  const as = want ? want : which < s.palm ? 'palm' : which < s.palm + s.fern ? 'fern' : which < s.palm + s.fern + s.forked ? 'forked' : null;
  if (!as) return null;
  const [size, a, b, c, d, e, f, g, h] = Array.from({ length: 9 }, r) as [number, number, number, number, number, number, number, number, number];
  const wet = clamp(0.66 * Math.sqrt(moistOf(p))), none: Forked = { forks: 0, first: 1, split: 2, spread: 0, shorter: 1 };
  if (as === 'fern') {
    const tall = lerp(1.8, 7.5, size ** 1.4) * mark.height, frond: Frond = { make: 'lace', many: Math.round(lerp(15, 27, a)), long: lerp(1.9, 3.5, b) * mark.reach, up: lerp(0.65, 1, c), low: lerp(-0.25, 0.1, d), arch: lerp(0.8, 1.35, e), droop: lerp(0.05, 0.2, f), wide: lerp(0.27, 0.35, g), skirt: Math.round(11 * h * h) };
    return { as, frond, plume: { lean: 0.12 * a, swell: lerp(0.4, 1.1, b) }, forked: none, tall, foot: lerp(0.08, 0.14, c) * mark.stout, stems: 1, wide: 2 * reachOf(frond) };
  }
  if (as === 'forked') {
    const tall = lerp(3.5, 11, size) * (0.75 + 0.35 * wet) * mark.height, forked: Forked = { forks: 2 + Math.round(1.6 * a), first: lerp(0.28, 0.52, b), split: c < 0.6 ? 2 : 3, spread: lerp(0.42, 0.75, d), shorter: lerp(0.7, 0.88, e) };
    const frond: Frond = { make: 'sword', many: Math.round(lerp(24, 42, f)), long: lerp(0.45, 1.15, g) * mark.reach, up: 1.4, low: lerp(-0.7, 0.2, h), arch: lerp(0.15, 1.1, a), droop: 0, wide: lerp(0.055, 0.11, b), skirt: Math.round(12 * c * c * (1 - wet)) };
    return { as, frond, plume: { lean: 0, swell: 0 }, forked, tall, foot: lerp(0.016, 0.032, e) * tall * mark.stout, stems: 1, wide: 2 * (tall * (1 - forked.first) * 0.55 * mark.reach + reachOf(frond)) };
  }
  // (A close wet wood's palms are slim, many of them low, some several from one foot; an open land's stout, leaning, skirted.)
  const tall = lerp(4.5, 24, size ** 1.25) * (0.62 + 0.42 * wet) * mark.height, fans = a < lerp(0.6, 0.25, clamp(2 * wet - 0.7)), clumps = !fans && b < 0.35 * (1 - open);
  const frond: Frond = fans
    ? { make: 'fan', many: Math.round(lerp(20, 38, c)), long: lerp(0.9, 1.7, d) * mark.reach, up: 1.4, low: lerp(-1, -0.3, e), arch: lerp(0.2, 0.7, f), droop: lerp(0.15, 0.75, g), wide: lerp(0.6, 0.85, h), skirt: Math.round(18 * clamp(1.4 * b - 0.35) * (1 - 0.6 * wet)) }
    : { make: 'feather', many: Math.round(lerp(13, 28, c)), long: lerp(2.3, 4.6, d) * mark.reach * clamp((tall / 13) ** 0.35, 0.75, 1.2) * (clumps ? 0.75 : 1), up: 1.4, low: lerp(-0.95, -0.1, e), arch: lerp(0.65, 1.55, f), droop: lerp(0.1, 0.95, g), wide: lerp(0.15, 0.25, h), skirt: Math.round((open ? 10 : 3) * b * b) };
  return { as, frond, plume: { lean: (0.02 + 0.3 * h * h) * (0.35 + 0.65 * open), swell: lerp(0, 0.9, g * g) }, forked: none, tall, foot: lerp(0.07, 0.2, 0.35 * open + 0.65 * f) * clamp((tall / 14) ** 0.45, 0.6, 1.3) * mark.stout * (clumps ? 0.6 : 1), stems: clumps ? 3 + Math.round(3 * e) : 1, wide: 2 * reachOf(frond) };
}

/** A tufted species' numbers at an age: a palm has its whole tuft before it has a stem, and never thickens; a forked tree divides again at each. */
export function tuftAt(g: Genes, frond: Frond, plume: Plume, forked: Forked, age: number): { genes: Genes; frond: Frond; plume: Plume; forked: Forked } {
  const n = (k: number) => Math.max(5, Math.round(k * frond.many));
  if (forked.forks) {
    const by = (tall: number, foot: number, forks: number, long = 1) => ({ genes: { ...g, tall: tall * g.tall, foot: foot * g.foot }, frond: { ...frond, long: long * frond.long, skirt: age === YOUNG ? 0 : frond.skirt }, plume, forked: { ...forked, forks } });
    return age === YOUNG ? by(0.24, 0.42, 0, 1.1) : age === HALF ? by(0.56, 0.66, Math.max(1, forked.forks - 2)) : age === OLD ? by(1.13, 1.4, forked.forks + 1, 0.95) : age === ANCIENT || age === RELIC ? by(1.24, 2.5, forked.forks + 2, 0.85) : by(1, 1, forked.forks);
  }
  const by = (tall: number, many: number, long: number, skirt: number, lean: number, low = 0) => ({ genes: { ...g, tall: tall * g.tall, foot: g.foot * (age === ANCIENT || age === RELIC ? 1.2 : 1) }, frond: { ...frond, many: n(many), long: long * frond.long, low: frond.low + low, skirt: Math.round(skirt * frond.skirt) }, plume: { ...plume, lean }, forked });
  if (age === YOUNG) return { ...by(1, 0.55, 0.7, 0, 0, 0.5), genes: { ...g, tall: Math.max(0.25, 0.05 * g.tall) } };
  return age === HALF ? by(0.45, 0.85, 0.95, 0.3, 0.5 * plume.lean, 0.15) : age === GROWN ? by(1, 1, 1, 1, plume.lean) : age === OLD ? by(1.18, 0.85, 1, 1.3, plume.lean + 0.02) : age === ANCIENT || age === RELIC ? by(1.4, 0.62, 0.88, 1.8, plume.lean + 0.06, -0.1) : by(1, 1, 1, 1, plume.lean);
}
