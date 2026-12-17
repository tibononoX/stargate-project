// A species' bark, from its place and its world, in numbers (docs/seeded-trees-plan/03; the owner, 2026-12-16: "we don't want to base anything on our handmade trees
// anymore"): cork where it burns, paper and white in the cold and the sun, smooth or shedding in the warm wet, plates where it is dry, ridges else (part 01's and 02's
// relations); smooth when young, deeper with age, weathered off the dead. glTrees.ts paints it from these numbers (BARK_GLSL). Pure.
import { ANCIENT, DEAD, HALF, OLD, RELIC, YOUNG } from './ageing.ts';
import type { V3 } from './growth.ts';
import { meanOf, moistOf, type TreePlace, type WorldMark } from './world.ts';

/** `ringed`: a palm's stem; `shaggy`: a tree fern's, matted with roots (never a broad tree's: `stemBark`). */
export type BarkKind = 'ridged' | 'plated' | 'corky' | 'paper' | 'shedding' | 'smooth' | 'ringed' | 'shaggy';
/**
 * Its colour, and what shows in its furrows and where it has peeled; how deep its furrows are (0 to 1), how far apart, m, how many times longer than wide its ridges; how
 * much of it has peeled; how many dashes lie across it (a birch's, a cherry's); moss at its foot, lichen on it (each 0 to 1).
 */
export type Bark = { kind: BarkKind; col: V3; under: V3; furrow: number; wide: number; long: number; peel: number; dashes: number; moss: number; lichen: number; /** A palm's rings: how far apart, m, how deep. */ rings?: readonly [number, number] };

/** Those that a trunk which thickens grows. */
type Grows = Exclude<BarkKind, 'ringed' | 'shaggy'>;
const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const mix = (a: V3, b: V3, t: number): V3 => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
const times = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];

/** Wood's colours, as painted: from a dark brown to a light grey-brown; a warm red one; paper's white; what lies under bark that sheds (cream, a pale green, orange). */
const DARK: V3 = [0.25, 0.185, 0.14], LIGHT: V3 = [0.43, 0.385, 0.32], WARM: V3 = [0.42, 0.25, 0.17], WHITE: V3 = [0.78, 0.76, 0.69], GREY: V3 = [0.44, 0.43, 0.4];
const UNDER: readonly V3[] = [[0.66, 0.6, 0.47], [0.5, 0.54, 0.4], [0.62, 0.42, 0.26]];
const MOSSY: V3 = [0.27, 0.31, 0.19], CHARRED: V3 = [0.16, 0.135, 0.12];

/** A species' bark within what its place asks, by its own draws `r`. */
export function barkOf(p: TreePlace, mark: WorldMark, r: () => number): Bark {
  const [which, shade, tint, size, depth, under, some] = [r(), r(), r(), r(), r(), r(), r()] as const;
  const mean = meanOf(p.warmth), moist = moistOf(p), cold = clamp((5 - p.warmth[2]) / 12), wetWarm = clamp((mean - 16) / 6) * clamp((moist - 0.9) / 0.6), dry = clamp((0.9 - moist) / 0.5), burns = clamp((mark.bark - 1.7) / 2);
  // How many of a place's species have each.
  const odds: Record<Grows, number> = { ridged: 1 - 0.75 * wetWarm, plated: 0.35 + 0.7 * dry, corky: 0.1 + 2.5 * burns, paper: 0.05 + 0.5 * cold * (1 - burns), shedding: (0.18 + 0.5 * wetWarm + 0.3 * dry) * (1 - burns), smooth: (0.3 + 1.1 * wetWarm) * (1 - burns) };
  let left = which * Object.values(odds).reduce((a, b) => a + b, 0), kind: Grows = 'ridged';
  for (const [k, w] of Object.entries(odds) as [Grows, number][]) if ((left -= w) < 0) {
    kind = k;
    break;
  }
  const brown = mix(mix(DARK, LIGHT, shade), WARM, tint > 0.75 ? 0.6 : 0.15 * tint);
  const of: Record<Grows, Omit<Bark, 'kind' | 'moss' | 'lichen'>> = {
    ridged: { col: brown, under: times(brown, 0.62), furrow: lerp(0.45, 0.95, depth), wide: lerp(0.03, 0.065, size), long: lerp(6, 16, some), peel: 0, dashes: 0 },
    plated: { col: mix(brown, GREY, 0.3 * shade), under: times(brown, 0.58), furrow: lerp(0.4, 0.8, depth), wide: lerp(0.045, 0.09, size), long: lerp(1, 2.2, some), peel: 0, dashes: 0 },
    corky: { col: mix(brown, LIGHT, 0.4), under: times(brown, 0.5), furrow: lerp(0.8, 1, depth), wide: lerp(0.07, 0.12, size), long: lerp(2.5, 6, some), peel: 0, dashes: 0 },
    paper: { col: mix(WHITE, mix(WARM, WHITE, 0.45), tint * tint), under: mix(WARM, [0.24, 0.2, 0.17], 0.5 * under), furrow: 0.06, wide: 0.1, long: 1, peel: lerp(0.08, 0.3, size), dashes: lerp(0.5, 1, depth) },
    shedding: { col: mix(brown, GREY, 0.55), under: UNDER[Math.floor(under * UNDER.length)]!, furrow: 0.08, wide: 0.08, long: 2, peel: lerp(0.4, 0.75, size), dashes: 0 },
    smooth: { col: mix(GREY, brown, 0.45 * shade), under: times(GREY, 0.7), furrow: lerp(0, 0.12, depth), wide: 0.05, long: 5, peel: 0, dashes: some > 0.6 ? 0.45 : 0.08 },
  };
  const own = of[kind], burnt = (c: V3) => mix(mix(c, CHARRED, 0.55 * mark.burnt), MOSSY, 0.35 * mark.mossy);
  return { kind, ...own, col: burnt(own.col), under: burnt(own.under), moss: clamp(0.15 + 0.5 * (moist - 0.8)) * (1 - 0.8 * mark.burnt) + 0.4 * mark.mossy, lichen: clamp(0.5 * cold + 0.25 * moist - 0.2) * (kind === 'paper' || kind === 'shedding' ? 0.3 : 1) };
}

/** The same at an age (ageing.ts): hardly furrowed yet; deeper, broader, mossier; the dead's fallen off it in patches, its wood under it grey and cracked along. */
export function barkAt(b: Bark, age: number): Bark {
  if (age === HALF) return { ...b, furrow: 0.7 * b.furrow, wide: 0.8 * b.wide, peel: 0.8 * b.peel, moss: 0.7 * b.moss, lichen: 0.6 * b.lichen };
  if (age === YOUNG) return { ...b, furrow: 0.35 * b.furrow, wide: 0.6 * b.wide, peel: 0.5 * b.peel, moss: 0.4 * b.moss, lichen: 0.3 * b.lichen };
  if (age === OLD) return { ...b, furrow: Math.min(1, 1.15 * b.furrow), wide: 1.25 * b.wide, moss: Math.min(1, 1.2 * b.moss + 0.05) };
  if (age === ANCIENT) return { ...b, furrow: Math.min(1, 1.3 * b.furrow + 0.12), wide: 1.7 * b.wide, long: 0.8 * b.long, moss: Math.min(1, 1.4 * b.moss + 0.2), lichen: Math.min(1, b.lichen + 0.15) };
  if (age === RELIC) return { ...barkAt(b, DEAD), furrow: 0.4, wide: 0.1, long: 22, peel: 0.22 };
  if (age === DEAD) return { ...b, col: mix(b.col, [0.46, 0.43, 0.39], 0.78), under: times(mix(b.col, DARK, 0.4), 0.9), furrow: 0.3, wide: 0.06, long: 18, peel: 0.32, dashes: 0, moss: Math.min(1, b.moss + 0.1), lichen: Math.min(1, b.lichen + 0.2) };
  return b;
}
/** A stem that bears its leaves in a tuft: ringed and pale, or black-brown and matted. */
export function stemBark(b: Bark, shaggy: boolean, r: () => number): Bark {
  const [shade, tint, ring, deep] = [r(), r(), r(), r()] as const;
  if (shaggy) return { ...b, kind: 'shaggy', col: mix([0.2, 0.145, 0.105], [0.31, 0.22, 0.15], shade), under: [0.12, 0.09, 0.07], furrow: 0.95, wide: 0.022, long: 9, peel: 0, dashes: 0, moss: Math.min(1, b.moss + 0.25) };
  return { ...b, kind: 'ringed', col: mix(mix([0.36, 0.34, 0.3], [0.5, 0.46, 0.39], shade), WARM, 0.35 * tint), under: [0.24, 0.2, 0.17], furrow: 0.1, wide: 0.03, long: 14, peel: 0, dashes: 0, rings: [lerp(0.09, 0.24, ring), lerp(0.5, 1, deep)] };
}
/** The numbers glTrees.ts reads, three vec4 (its colour apart). */
export const barkNumbers = (b: Bark): number[] => [b.furrow, b.wide, b.long, b.peel, ...b.under, b.dashes, b.moss, b.lichen, ...(b.rings ?? [0, 0])];
