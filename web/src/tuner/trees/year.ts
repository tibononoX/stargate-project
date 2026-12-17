// A species' year where it stands (docs/seeded-trees-plan/04-their-seasons.md): when its buds open, its leaves turn and fall, by the warmth and the water at its foot, not a
// date; whether it sheds them at all, by what its year asks. Worked out once a species and a place, some hundred steps a year. Pure.
import { meanOf, type Four, type TreePlace } from './world.ts';

/** What a species does with its leaves: keeps them, sheds them for the cold, or for the dry. */
export type Habit = 'keeps' | 'cold' | 'dry';
export const STEPS = 96;
/** A step, in days of the Earth's year: a year of any length is lived as a whole one. */
const DAYS = 365 / STEPS;
const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));

/** A smooth year through its four moments, at `phase` (as the game's, camera/treeYear.ts lookNow: 0 its spring's equinox, a quarter its summer's middle). */
export function through(v: Four, phase: number): number {
  const a = 2 * Math.PI * (phase - 0.25);
  return meanOf(v) + ((v[0] - v[2]) / 2) * Math.cos(a) + ((v[1] - v[3]) / 2) * Math.sin(a) + ((v[0] - v[1] + v[2] - v[3]) / 4) * Math.cos(2 * a);
}

/** A place's year: its warmth, °C, its rain (a year's rate, m) and how full of water its ground is (0 to 1), step by step. */
export type YearHere = { warmth: number[]; rain: number[]; water: number[] };
/** How much water a ground holds for roots, m. */
const HOLDS = 0.15;
export function yearOf(p: TreePlace): YearHere {
  const at = (v: Four) => Array.from({ length: STEPS }, (_, k) => through(v, k / STEPS));
  const warmth = at(p.warmth), rain = at(p.rain).map((r) => Math.max(0, r));
  // (The air dries by its warmth then: none under freezing; its year's sum the place's.)
  const pull = warmth.map((t) => Math.max(0, t + 2)), sum = pull.reduce((a, b) => a + b, 0) / STEPS || 1;
  const water: number[] = new Array(STEPS).fill(0);
  let w = HOLDS / 2;
  for (let k = 0; k < 3 * STEPS; k++) {
    const i = k % STEPS, dry = (p.drying * pull[i]!) / sum;
    w = clamp(w + (rain[i]! - dry * Math.min(1, (2 * w) / HOLDS)) / STEPS, 0, HOLDS);
    water[i] = w / HOLDS;
  }
  return { warmth, rain, water };
}

/** What a place's year asks of leaves: the share of it too cold for them, the share warm enough to grow, the share its ground is dry. */
export function asks({ warmth, water }: YearHere) {
  const share = (f: (k: number) => boolean) => warmth.filter((_, k) => f(k)).length / STEPS;
  return { cold: share((k) => warmth[k]! < 5), grows: share((k) => warmth[k]! > 10 && water[k]! > 0.2), dry: share((k) => warmth[k]! >= 5 && water[k]! < 0.2) };
}
/** How cold a winter's middle a broad leaf that is kept can bear, °C: from where none is lost to where none lives (needles do: phase 3). */
export const BEARS = [2, -5] as const;
/** A broadleaf's habit, by one free draw: shed for a long bad season where the good one is long enough to pay for new leaves, and wherever the cold would kill
 * them (birches and aspens shed theirs at the last tree line); kept else. */
export function habitOf(c: YearHere, draw: number): Habit {
  const { cold, grows, dry } = asks(c);
  const killed = clamp((BEARS[0] - Math.min(...c.warmth)) / (BEARS[0] - BEARS[1]));
  if (cold > 0.12 && (cold >= dry || killed > 0.5)) return draw < Math.max(killed, grows > 0.28 ? 0.88 : 0.4) ? 'cold' : 'keeps';
  if (dry > 0.15) return draw < (dry > 0.6 ? 0.3 : 0.6) ? 'dry' : 'keeps';
  return 'keeps';
}

/** Its leaves step by step: how many are on it, how fresh they are (1 just open), how far turned (1 wholly). */
export type LeafYear = { leaves: number[]; fresh: number[]; turned: number[] };
/** `early`: a species' own pace, -1 to 1: some weeks before others or after. */
export function leafYear(c: YearHere, habit: Habit, early = 0): LeafYear {
  const out: LeafYear = { leaves: new Array(STEPS).fill(1), fresh: new Array(STEPS).fill(0), turned: new Array(STEPS).fill(0) };
  if (habit === 'keeps') {
    // (A little of its crown always new; most when the good season begins.)
    const { warmth, water } = c;
    for (let k = 0; k < STEPS; k++) {
      const before = (k - 8 + STEPS) % STEPS, better = (warmth[k]! - warmth[before]!) / 6 + (water[k]! - water[before]!) * 2;
      out.fresh[k] = clamp(0.1 + better, 0.05, 0.7) * (warmth[k]! > 5 ? 1 : 0);
    }
    return out;
  }
  // (Where summers are cold, less warmth opens them, and holds them: a larch at the trees' limit leafs out in what summer it has. From 15 °C at their middle on, as everywhere.)
  const peak = Math.max(...c.warmth), base = Math.min(5, peak - 5), before_ = (k: number) => c.warmth[(k - 1 + STEPS) % STEPS]!;
  const spring = c.warmth.reduce((s, t, k) => s + (t > base && t >= before_(k) ? (t - base) * DAYS : 0), 0), enough = Math.min(130 - 70 * early, 0.4 * spring), chill = Math.min(11 + 2 * early, base + 0.6 * (peak - base));
  let [leaves, fresh, turned, sum] = [1, 0, 0, 0];
  // (Twice round, so that its year begins as it ends.)
  for (let n = 0; n < 3 * STEPS; n++) {
    const k = n % STEPS, t = c.warmth[k]!, w = c.water[k]!, before = before_(k);
    const cooling = t < before;
    let grows: boolean;
    if (habit === 'cold') {
      // Warmth since the cold's end, degree-days over 5; it turns as the days cool under some 11.
      sum = cooling || t < base ? (t < base ? 0 : sum) : sum + (t - base) * DAYS;
      grows = leaves > 0.02 && turned < 0.02 ? !(cooling && t < chill) : sum > enough && !cooling;
    } else grows = leaves > 0.02 && turned < 0.02 ? w > 0.16 - 0.06 * early : w > 0.34 - 0.08 * early;
    if (grows) {
      if (leaves < 0.02) [turned, fresh] = [0, 1];
      leaves = clamp(leaves + DAYS / 18);
      fresh = clamp(fresh - DAYS / 45);
      if (turned > 0 && leaves >= 0.02) turned = clamp(turned - DAYS / 5);
    } else {
      fresh = 0;
      turned = clamp(turned + DAYS / 24);
      if (turned > 0.65) leaves = clamp(leaves - DAYS / 22);
    }
    out.leaves[k] = leaves;
    out.fresh[k] = leaves > 0.02 ? fresh : 0;
    out.turned[k] = leaves > 0.02 ? turned : 0;
  }
  return out;
}
/** A step's value at `phase`, smoothly. */
export function atPhase(v: readonly number[], phase: number): number {
  const x = (((phase % 1) + 1) % 1) * STEPS, k = Math.floor(x) % STEPS, t = x - Math.floor(x);
  return v[k]! * (1 - t) + v[(k + 1) % STEPS]! * t;
}
