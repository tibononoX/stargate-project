// A species' colours in its world (docs/seeded-trees-plan/03-colours-glow-and-names.md): its world's pigment, by its star and how much light it gives (shared
// palette.ts plantColor: the owner's rule, violet under a red dwarf to green under a Sun), its own shade within it, and what its place asks: wax, hairs, dark
// leaves; then its young leaves', its autumn's and its dead ones'. Pure.
import { inPigment, plantColor } from '@stargate/shared';
import type { V3 } from './growth.ts';
import { lightOf, meanOf, moistOf, type TreePlace, type TreeWorld } from './world.ts';
import type { Habit } from './year.ts';

const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const mix = (a: V3, b: V3, t: number): V3 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
const times = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const bright = (c: V3) => 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];

/** A colour turned so many degrees round the wheel (to the yellow under 0 for a green, to the blue over it), as bright as it was. */
export function turned(c: V3, degrees: number): V3 {
  const a = (degrees * Math.PI) / 180, [cos, third, root] = [Math.cos(a), (1 - Math.cos(a)) / 3, Math.sin(a) / Math.sqrt(3)];
  const out: V3 = [0, 1, 2].map((k) => Math.max(0, c[k]! * (cos + third) + c[(k + 1) % 3]! * (third - root) + c[(k + 2) % 3]! * (third + root))) as V3;
  return times(out, bright(c) / Math.max(1e-4, bright(out)));
}
/** Dry grass's colour, which every pale green has some of (shared palette.ts landCover's straw). */
export const STRAW: V3 = [0.788, 0.702, 0.416];
const plantsOf = (star: number, sun: number): V3 => {
  const p = plantColor(star, sun);
  return [p.r / 255, p.g / 255, p.b / 255];
};
/**
 * A green painted for the Sun's light, as its world's plants have it. A leaf's: each channel by as much as its plants' differ from ours (inPigment, as the game's
 * woods: canopy.ts leavesNow). A pale one's: as much pigment and as much straw as it is made of, its own world's pigment in it, or a red dwarf's pale leaves were hot pink.
 */
export function inWorld(green: V3, w: TreeWorld): V3 {
  const [ours, theirs] = [plantsOf(5778, 1), plantsOf(w.star, w.sun)];
  const deep = inPigment({ r: 255 * green[0], g: 255 * green[1], b: 255 * green[2] }, plantColor(w.star, w.sun));
  // (The pigment and the straw nearest that green, by least squares.)
  const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const [pp, ps, ss, gp, gs] = [dot(ours, ours), dot(ours, STRAW), dot(STRAW, STRAW), dot(green, ours), dot(green, STRAW)], det = pp * ss - ps * ps;
  const pigment = Math.max(0, (gp * ss - gs * ps) / det);
  const pale: V3 = [0, 1, 2].map((k) => green[k]! + pigment * (theirs[k]! - ours[k]!)) as V3;
  return mix([deep.r / 255, deep.g / 255, deep.b / 255], pale.map((v) => Math.max(0.02, v)) as V3, 0.85 * clamp((bright(green) - 0.3) / 0.18));
}
/** A green under our Sun: the Sun's plants' pigment and so much straw in it (0 a deep leaf's, 0.4 a pale one's). */
export const greenOf = (straw: number): V3 => times(mix(plantsOf(5778, 1), STRAW, straw), 1.06 + 0.2 * straw);
/** A world's grass, as the game's lands have it (landCover): its plants' pigment and some straw, more where it is dry (0 to 1). */
export function grassIn(w: TreeWorld, dry: number): V3 {
  return times(mix(plantsOf(w.star, w.sun), STRAW, 0.3 + 0.45 * dry), 1.25 - 0.35 * dry);
}

/** What sets a species' leaves apart from its world's others: wax, silver hairs, another colour all year; or nothing. */
export type Guise = 'plain' | 'wax' | 'silver' | 'red';
/** Its leaves' two tones; what each is multiplied by as they open, as they turn, and dead (kinds.ts Look `tone`); how many dead ones it holds all winter. */
export type Colours = { cols: [V3, V3]; guise: Guise; autumn: 'gold' | 'red' | 'brown'; shade: { hue: number; light: number }; fresh: [V3, V3]; turns: [V3, V3]; dead: [V3, V3]; held: number };
const GOLD: [V3, V3] = [[0.56, 0.47, 0.1], [0.47, 0.33, 0.09]], RED: [V3, V3] = [[0.5, 0.14, 0.08], [0.4, 0.09, 0.07]], BROWN: [V3, V3] = [[0.4, 0.31, 0.14], [0.34, 0.25, 0.12]];
/** The most a leaf gives back of any colour, as painted: a grey one, a pure one. */
const MOST = [0.66, 0.44] as const;
const DEAD: V3 = [0.36, 0.24, 0.14], SILVER: V3 = [0.6, 0.63, 0.57];

/** `base`: its two tones under the Sun; `r` its own draws. */
export function coloursOf(base: readonly [V3, V3], w: TreeWorld, p: TreePlace, habit: Habit, r: () => number): Colours {
  const [hue, light, guised, which, red, gold, young, holds] = [r(), r(), r(), r(), r(), r(), r(), r()] as const;
  const [mean, moist, sun] = [meanOf(p.warmth), moistOf(p), lightOf(w)];
  const dry = clamp((0.8 - moist) / 0.5), hot = clamp((mean - 18) / 8), dim = clamp(1 - sun);
  // How many of a place's species wear each: wax in dry, sunny or flared lands, silver hairs in hot dry bright ones, a red beech's red anywhere.
  const wax = 0.3 * Math.max(dry, w.harsh, clamp(sun - 1)) * (1 - 0.5 * dim), hairs = 0.2 * Math.max(dry * hot, 0.7 * w.harsh) * clamp(1.5 * sun), reds = 0.015 + 0.12 * w.harsh;
  const guise: Guise = guised < wax ? 'wax' : guised < wax + hairs ? 'silver' : guised < wax + hairs + reds ? 'red' : 'plain';
  const shade = { hue: 24 * (hue - 0.5), light: 0.3 * (light - 0.5) - 0.12 * clamp(moist - 1.2) * (1 - p.open) };
  const own = (c: V3): V3 => {
    const t = times(turned(inWorld(c, w), shade.hue), 1 + shade.light);
    if (guise === 'wax') return mix(t, times([0.86, 1, 1.02], 0.42 * (0.45 + 0.55 * Math.min(1, sun))), 0.45);
    if (guise === 'silver') return mix(t, times(SILVER, 0.6 + 0.4 * Math.min(1, sun)), 0.68);
    if (guise === 'red') return times([1.45, 0.62, 0.74], 0.82 * bright(t));
    return t;
  };
  // (Never neon, whatever its star: the purer its colour the less of it, its hue kept.)
  const held = (c: V3) => {
    const most = Math.max(...c), pure = 1 - Math.min(...c) / most;
    return times(c, Math.min(1, (MOST[0] + (MOST[1] - MOST[0]) * pure) / most));
  };
  const cols: [V3, V3] = [held(own(base[0])), held(own(base[1]))];
  // (A tone is what its leaf's colour is multiplied by: a colour to come to over what it has, a little of its own left in it.)
  const to = (want: readonly [V3, V3], left = 0.12) => cols.map((c, k) => want[k]!.map((v, j) => clamp((v * (1 - left) + c[j]! * left) / Math.max(0.02, c[j]!), 0, 12)) as unknown as V3) as [V3, V3];
  // Red autumns: one to three species in ten, more where winters are cold and its autumn bright.
  const cold = p.warmth[2] < 5, autumn = habit === 'dry' || !cold ? 'brown' : red < 0.1 + 0.2 * clamp(sun) * clamp((8 - p.warmth[2]) / 12) || guise === 'red' ? 'red' : 'gold';
  const golds: [V3, V3] = [mix(GOLD[0], GOLD[1], 0.8 * gold), mix(GOLD[1], BROWN[1], 0.6 * gold)];
  const flush = mean > 20 && moist > 1.1;
  return {
    cols,
    guise,
    autumn,
    shade,
    fresh: flush && young < 0.33 ? to([[0.5, 0.2, 0.14], [0.42, 0.17, 0.13]], 0.25) : flush && young < 0.66 ? [[1.9, 1.75, 1.7], [1.7, 1.6, 1.6]] : [[1.4, 1.45, 0.95], [1.25, 1.35, 0.95]],
    turns: to(autumn === 'red' ? RED : autumn === 'gold' ? golds : BROWN),
    dead: to([DEAD, times(DEAD, 0.85)], 0),
    // (One in five holds some dead brown leaves all winter, as young oaks and beeches do.)
    held: habit === 'cold' && holds < 0.2 ? 0.05 + 0.5 * holds : 0,
  };
}
