// What a world does to its trees (docs/seeded-trees-plan/02-what-a-world-does-to-its-trees.md, its figures and their sources): from its gravity, its air, its star and a
// place's climate, how much higher or lower they stand than on the Earth, how stout, how far their boughs reach, how thick their bark; and in words, what
// each of its numbers did. Pure.
import { usableLight } from '@stargate/shared';

/** A world, as its trees feel it: gravity, g; its air's pressure, bar, and its mean weight (29 the Earth's), oxygen's share of it (0 to 1), its carbon dioxide, millionths
 * of a bar; its star, K, and its sunlight (the Earth's 1); how much its star's flares reach its ground (0 to 1). */
export type TreeWorld = { gravity: number; pressure: number; mass: number; oxygen: number; co2: number; star: number; sun: number; harsh: number };
export const EARTH: TreeWorld = { gravity: 1, pressure: 1, mass: 29, oxygen: 0.21, co2: 420, star: 5778, sun: 1, harsh: 0 };

/** Four moments of a year: its summer's middle, its autumn's, its winter's, its spring's. */
export type Four = readonly [number, number, number, number];
/** A place: its warmth at each moment, °C, its rain then (as a year's rate, m), what its air could dry up in a year, m; its wind, m/s; how far apart its trees stand
 * (0 a closed wood, 1 each alone). */
export type TreePlace = { warmth: Four; rain: Four; drying: number; wind: number; open: number };

const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
export const meanOf = (v: Four) => (v[0] + v[1] + v[2] + v[3]) / 4;
/** Its rain over what its air could dry up. */
export const moistOf = (p: TreePlace) => meanOf(p.rain) / Math.max(0.05, p.drying);
/** Its air's weight against the Earth's at sea level. */
export const densityOf = (w: TreeWorld, warm = 15) => ((w.pressure * w.mass) / 29) * (288 / (273 + warm));
export const lightOf = (w: TreeWorld) => usableLight(w.star, w.sun);

/** How much a leaf makes of its air against the Earth's at that warmth: oxygen taken in by mistake for carbon dioxide, the more the warmer it is. */
function leafMakes(w: TreeWorld, mean: number): number {
  const t = clamp(mean, 5, 35), taken = 2600 * 0.57 ** ((t - 25) / 10);
  const makes = (oxygen: number, co2: number) => {
    const lost = (oxygen / (2 * taken)) * 1e6, inside = 0.7 * co2;
    return Math.max(0.02, (inside - lost) / (inside + 2 * lost));
  };
  return makes(w.oxygen * w.pressure, w.co2) / makes(EARTH.oxygen, EARTH.co2);
}
/** Of its light, with a ceiling: twice ours is worth a fifth more. */
const lightMakes = (light: number) => (1.5 * light) / (light + 0.5);
/** How long trees live between fires against the Earth's, by oxygen's share of the air: wood hardly burns under 18 %, burns wet at 28. */
const between = (share: number) => (share < 0.185 ? 1.3 : share < 0.21 ? lerp(1.3, 1, (share - 0.185) / 0.025) : Math.max(0.35, 1 - (0.65 * (share - 0.21)) / 0.09));
/** How much fire matters at a place: all where it is dry a part of the year, hardly in a wood that never dries. */
const burnable = (p: TreePlace) => clamp(1.35 - 0.6 * moistOf(p) + 0.5 * p.rain.filter((r, k) => r < 0.6 && p.warmth[k]! > 5).length * 0.5);

/** What a world makes of its trees at a place, the Earth's 1: how high, how stout at one height (its young stouter by `young`: they bear their weight more than the wind), how far their boughs reach; the tallest any could be, m; how much fire
 * shapes them (0 to 1, 0 the Earth's or less), how mossy old age leaves them where none burns; their bark, cm; how dim it is (0 to 1). */
export type WorldMark = { height: number; stout: number; young: number; reach: number; ceiling: number; burnt: number; mossy: number; bark: number; dim: number };
export function markOf(w: TreeWorld, p: TreePlace): WorldMark {
  const mean = meanOf(p.warmth), dense = densityOf(w, mean), fire = burnable(p);
  const push = dense * clamp(p.wind / 3, 0.6, 2);
  const load = 0.5 * w.gravity + 0.5 * push, earths = 0.5 + 0.5 * clamp(p.wind / 3, 0.6, 2) * (288 / (273 + mean));
  const light = lightOf(w), lives = lerp(1, between(w.oxygen), fire);
  const burnt = clamp((w.oxygen - 0.215) / 0.065) * fire;
  return {
    height: (leafMakes(w, mean) * lightMakes(light) * lives * (earths / load)) ** 0.25,
    stout: Math.sqrt(load / earths),
    young: Math.sqrt((0.7 * w.gravity + 0.3 * push) / (0.7 + 0.3 * (2 * earths - 1)) / (load / earths)),
    reach: clamp(w.gravity ** (-1 / 3), 0.7, 1.35),
    // (The tallest any could lift its water: the Earth's 125 m.)
    ceiling: 187 / (w.gravity + 0.5),
    burnt,
    mossy: clamp((0.19 - w.oxygen) / 0.02) * clamp(moistOf(p) - 0.7),
    bark: 1.2 + 3.6 * burnt + 0.6 * fire,
    dim: clamp(1 - light),
  };
}

/** What one of its numbers did, in words: what it is, and what came of it. */
export type Said = { key: keyof TreeWorld; what: string; did: string };
const percent = (k: number, up: string, down: string) => {
  const n = Math.round(100 * (k - 1));
  return n ? `${Math.abs(n)} % ${n > 0 ? up : down}` : '';
};
/** Each of a world's numbers that is not the Earth's, and what it does at a place: its trees with it against the same world with the Earth's. */
export function saidOf(w: TreeWorld, p: TreePlace): Said[] {
  const all = markOf(w, p);
  const without = (...keys: (keyof TreeWorld)[]) => markOf({ ...w, ...Object.fromEntries(keys.map((k) => [k, EARTH[k]])) }, p);
  const join = (...parts: (string | false)[]) => parts.filter(Boolean).join('; ') || 'nothing one would see';
  const out: Said[] = [];
  const high = (k: ReturnType<typeof without>) => percent(all.height / k.height, 'higher', 'lower');
  if (Math.abs(w.gravity - 1) > 0.03) {
    const k = without('gravity');
    out.push({ key: 'gravity', what: `Gravity ${w.gravity.toFixed(2)} g`, did: join(high(k), percent(all.stout / k.stout, 'stouter', 'slimmer'), `boughs ${percent(all.reach / k.reach, 'longer', 'shorter')}`, `none could pass ${Math.round(all.ceiling)} m`) });
  }
  if (Math.abs(w.oxygen - EARTH.oxygen) > 0.005) {
    const k = without('oxygen');
    out.push({ key: 'oxygen', what: `Oxygen ${(100 * w.oxygen).toFixed(0)} %`, did: join(high(k), all.burnt > 0.2 && `it burns often: bark ${all.bark.toFixed(1)} cm, bare higher up, trees further apart`, all.mossy > 0.1 && 'nothing burns: old, mossy trees') });
  }
  if (Math.abs(Math.log2(w.co2 / EARTH.co2)) > 0.3) out.push({ key: 'co2', what: `Carbon dioxide ${(w.co2 / EARTH.co2).toFixed(1)} times ours`, did: join(high(without('co2'))) });
  if (Math.abs(w.pressure - 1) > 0.05) {
    const k = without('pressure');
    out.push({ key: 'pressure', what: `Air at ${w.pressure.toFixed(2)} bar`, did: join(high(k), percent(all.stout / k.stout, 'stouter, for the wind', 'slimmer, the wind light on them')) });
  }
  const light = lightOf(w);
  if (Math.abs(w.star - 5778) > 250 || Math.abs(w.sun - 1) > 0.05) {
    const k = without('star', 'sun');
    out.push({ key: 'star', what: `A star of ${Math.round(w.star / 50) * 50} K, ${light.toFixed(2)} of our light for leaves`, did: join(high(k), light < 0.55 && 'open crowns of thin, level leaves', light > 1.25 && 'deep crowns, small steep leaves', 'leaves of its colour') });
  }
  if (w.harsh > 0.15) out.push({ key: 'harsh', what: 'Its star flares, little stops them', did: 'more species waxy, hairy or red-leaved' });
  return out;
}
