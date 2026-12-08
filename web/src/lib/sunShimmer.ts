// The low sun seen through the air (the owner's request of 2026-12-05, after a photograph of a sunset at sea): near
// the horizon its light crosses a long, turbulent path. Refraction lifts its lower edge more than its upper one, so
// the disc is flattened (about a fifth at the horizon, on Earth); the warm and cool layers by the ground bend each
// slice of it a little differently, so its edges ripple and shift, and where a layer bends the light away the disc
// is pinched, cut into slices. The lower the sun and the denser the air, the more of it; none in no air. The air's
// eddies have a size of their own, so a small sun is shaken whole, a big one nibbled at its sides, slowly. Pure: the
// outline at a moment, drawn by PlanetScene on the game clock's beat. Its figures are SHIMMER_DEFAULTS, tuned live
// on the dev page web/sun.html (src/tuner/SunTuner.tsx).

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const smooth01 = (v: number) => {
  const x = clamp01(v);
  return x * x * (3 - 2 * x);
};

import kept from '../defaults/sun.ts';
import { saved } from './saved.ts';

export type ShimmerParams = {
  /** Degrees above the horizon where it starts, for a sun of no size, and how many of its radii more. */
  reach: number;
  reachRadii: number;
  /** How the strength grows as it sinks (a power of the lowness: higher, later and sharper). */
  rise: number;
  /** Its strength, all of it. */
  strength: number;
  /** The disc's flattening on Earth's horizon (a share of its height), and the most under any air. */
  flatten: number;
  flattenMax: number;
  /** The sun's radius (degrees) whose shimmer is as the figures say; how fast it falls off for bigger ones; its limits. */
  grainRadius: number;
  grainPower: number;
  grainMin: number;
  grainMax: number;
  /** The whole slices' sideways shift (a share of the radius), and how much more a small sun gets of it (a power of the grain). */
  sway: number;
  swayPower: number;
  /** The sides' own ripple (a share of the width), and the least of it a big sun keeps. */
  sides: number;
  sidesMin: number;
  /** How many ripples up and down the disc (more: finer). */
  ripples: number;
  /** The pinches: how many, how deep, how thick (in the disc's height), the first one's height over the horizon and the gap between them (in its height), how much they drift. */
  pinches: number;
  pinchDepth: number;
  pinchWidth: number;
  pinchStart: number;
  pinchGap: number;
  pinchDrift: number;
  /** How much shallower they are on a big sun (a power of the grain). */
  bitePower: number;
  /** How fast it all moves, and the slowest and fastest by the sun's size. */
  speed: number;
  speedMin: number;
  speedMax: number;
  /** How much of the sun's glare goes when it is low: the close one and the wide one. */
  glareClose: number;
  glareWide: number;
  /** How much crisper the disc's rim gets when low (its fade starts later, a share of the radius). */
  rim: number;
  /** The air's smear of its outline: across and up and down (a share of the radius). */
  blurX: number;
  blurY: number;
};

export const SHIMMER_DEFAULTS: ShimmerParams = saved({
  reach: 6,
  reachRadii: 2.2,
  rise: 1.6,
  strength: 1,
  flatten: 0.18,
  flattenMax: 0.3,
  grainRadius: 4,
  grainPower: 0.55,
  grainMin: 0.35,
  grainMax: 1.6,
  sway: 0.08,
  swayPower: 1.4,
  sides: 0.05,
  sidesMin: 0.9,
  ripples: 1,
  pinches: 3,
  pinchDepth: 0.6,
  pinchWidth: 0.085,
  pinchStart: 0.16,
  pinchGap: 0.24,
  pinchDrift: 0.06,
  bitePower: 0.9,
  speed: 1,
  speedMin: 0.35,
  speedMax: 1.3,
  glareClose: 0.85,
  glareWide: 0.45,
  rim: 0.06,
  blurX: 0.03,
  blurY: 0.055,
}, kept);

export const SHIMMER_GROUPS = ['When', 'Size', 'Ripples', 'Pinches', 'Motion', 'Glare and blur'] as const;

type Slider = { key: keyof ShimmerParams; group: (typeof SHIMMER_GROUPS)[number]; label: string; min: number; max: number; step: number; hint: string };

export const SHIMMER_SLIDERS: Slider[] = [
  { key: 'reach', group: 'When', label: 'Starts at', min: 0, max: 20, step: 0.1, hint: 'degrees over the horizon, for a sun of no size' },
  { key: 'reachRadii', group: 'When', label: 'Plus radii', min: 0, max: 6, step: 0.05, hint: 'how many of its own radii higher a big sun starts' },
  { key: 'rise', group: 'When', label: 'Rise', min: 0.5, max: 4, step: 0.05, hint: 'higher: it comes in later, then fast' },
  { key: 'strength', group: 'When', label: 'Strength', min: 0, max: 2, step: 0.01, hint: 'all of it' },
  { key: 'flatten', group: 'When', label: 'Flattening', min: 0, max: 0.5, step: 0.005, hint: 'how much shorter than wide on the horizon (Earth: 0.18)' },
  { key: 'flattenMax', group: 'When', label: 'Most flattening', min: 0, max: 0.6, step: 0.005, hint: 'under the thickest air' },
  { key: 'grainRadius', group: 'Size', label: 'Reference radius', min: 0.5, max: 20, step: 0.1, hint: 'degrees: a sun this size shows the figures as they are' },
  { key: 'grainPower', group: 'Size', label: 'Fall-off', min: 0, max: 1.5, step: 0.01, hint: 'higher: bigger suns calmer, smaller ones wilder' },
  { key: 'grainMin', group: 'Size', label: 'Least', min: 0.05, max: 1, step: 0.01, hint: 'the calmest a big sun gets' },
  { key: 'grainMax', group: 'Size', label: 'Most', min: 1, max: 3, step: 0.01, hint: 'the wildest a small sun gets' },
  { key: 'sway', group: 'Ripples', label: 'Slices shift', min: 0, max: 0.3, step: 0.002, hint: 'the slices moving sideways (share of the radius)' },
  { key: 'swayPower', group: 'Ripples', label: 'Shift by size', min: 0, max: 3, step: 0.05, hint: 'higher: a big sun keeps less of it' },
  { key: 'sides', group: 'Ripples', label: 'Sides ripple', min: 0, max: 0.25, step: 0.002, hint: 'its edges going in and out (share of the width)' },
  { key: 'sidesMin', group: 'Ripples', label: 'Big sun keeps', min: 0, max: 1.5, step: 0.01, hint: 'the least of the sides ripple a big sun keeps' },
  { key: 'ripples', group: 'Ripples', label: 'Fineness', min: 0.3, max: 3, step: 0.01, hint: 'more, smaller ripples up and down the disc' },
  { key: 'pinches', group: 'Pinches', label: 'How many', min: 0, max: 6, step: 1, hint: 'the layers that slice it' },
  { key: 'pinchDepth', group: 'Pinches', label: 'Depth', min: 0, max: 1.5, step: 0.01, hint: 'how far into the disc they cut' },
  { key: 'pinchWidth', group: 'Pinches', label: 'Thickness', min: 0.01, max: 0.3, step: 0.002, hint: "in the disc's height" },
  { key: 'pinchStart', group: 'Pinches', label: 'First one', min: 0, max: 1, step: 0.01, hint: "its height over the horizon (in the disc's height)" },
  { key: 'pinchGap', group: 'Pinches', label: 'Gap', min: 0.05, max: 0.8, step: 0.01, hint: 'between them' },
  { key: 'pinchDrift', group: 'Pinches', label: 'Drift', min: 0, max: 0.3, step: 0.005, hint: 'how far they wander up and down' },
  { key: 'bitePower', group: 'Pinches', label: 'Depth by size', min: 0, max: 3, step: 0.05, hint: 'higher: shallower on a big sun' },
  { key: 'speed', group: 'Motion', label: 'Speed', min: 0, max: 4, step: 0.01, hint: 'how fast it all moves' },
  { key: 'speedMin', group: 'Motion', label: 'Big sun', min: 0.05, max: 1, step: 0.01, hint: 'the slowest, for a big sun' },
  { key: 'speedMax', group: 'Motion', label: 'Small sun', min: 1, max: 3, step: 0.01, hint: 'the fastest, for a small sun' },
  { key: 'glareClose', group: 'Glare and blur', label: 'Close glare goes', min: 0, max: 1, step: 0.01, hint: 'how much of the bright ring round it fades when low' },
  { key: 'glareWide', group: 'Glare and blur', label: 'Wide glare goes', min: 0, max: 1, step: 0.01, hint: 'how much of its wide glow fades when low' },
  { key: 'rim', group: 'Glare and blur', label: 'Crisper rim', min: 0, max: 0.13, step: 0.002, hint: "the disc's soft rim made sharper when low" },
  { key: 'blurX', group: 'Glare and blur', label: 'Blur across', min: 0, max: 0.15, step: 0.001, hint: 'share of the radius' },
  { key: 'blurY', group: 'Glare and blur', label: 'Blur up and down', min: 0, max: 0.15, step: 0.001, hint: 'share of the radius' },
];

/**
 * How low the sun is for the air to show, 0 to 1 (on the horizon or below it). `radius`: the disc's radius in the
 * sky (degrees). The real sun's (a quarter of a degree) shows it from about 6° up; the game draws its sun far bigger
 * (several degrees), so the reach grows with the disc: the look of a photograph, the disc's own lengths above the
 * horizon, and not a sun already half set before its edges stir.
 */
const lowness = (altitude: number, radius: number, p: ShimmerParams) => {
  const reach = Math.max(0.01, p.reach + p.reachRadii * radius);
  return smooth01((reach - altitude) / reach);
};

/** How much the air bends: none without one, Earth's at 1 bar, more under a thick one (but never folding the disc). */
const bending = (pressure: number) => Math.min(1.6, Math.sqrt(Math.max(0, pressure)));

/** The real sun's radius in the sky, degrees. */
export const REAL_SUN_RADIUS = 0.27;

/** The disc's height over its width (1 high in the sky, about 0.82 on Earth's horizon). */
export function sunFlattening(altitude: number, pressure: number, radius = REAL_SUN_RADIUS, p = SHIMMER_DEFAULTS): number {
  return 1 - Math.min(p.flattenMax, p.flatten * bending(pressure) * lowness(altitude, radius, p) ** 1.5);
}

/** How strongly the disc's edges ripple and slice, 0 to 1: a low sun in a dense air, more in the wind. */
export function sunShimmer(altitude: number, pressure: number, wind = 0, radius = REAL_SUN_RADIUS, p = SHIMMER_DEFAULTS): number {
  return clamp01(p.strength * lowness(altitude, radius, p) ** p.rise * Math.min(1, bending(pressure)) * (0.85 + 0.3 * wind));
}

const ROWS = 72;

/**
 * How coarse the air's turbulence is against the disc: its eddies and layers have a size in the sky of their own,
 * so a small sun is shaken and sliced whole and fast, a big one only nibbled at its sides, slowly (the eddies cross
 * it in more time). `radius`: the disc's, degrees.
 */
export function sunGrain(radius: number, p = SHIMMER_DEFAULTS): number {
  return Math.min(p.grainMax, Math.max(p.grainMin, (p.grainRadius / Math.max(0.05, radius)) ** p.grainPower));
}

/**
 * The sun's disc outline at `t` (seconds): a path round its slices, centre (cx, cy), radius r (its width), its
 * height `ratio` of it, rippling by `shimmer` (0: a plain ellipse). `horizon`: the horizon's height (px, the same
 * frame), where the bending layers lie just above. `seed` gives each planet its own air. `grain` (`sunGrain`): how
 * coarse the turbulence is against the disc: under 1 subtler and slower, mostly at its sides; over 1 stronger.
 */
export function sunOutline(cx: number, cy: number, r: number, ratio: number, shimmer: number, t: number, seed = 0, horizon = cy + r * ratio, grain = 1, p = SHIMMER_DEFAULTS): string {
  const ry = r * ratio;
  const phase = (seed % 1000) * 0.37;
  // The horizon in the disc's own height (-1 its top, 1 its bottom).
  const ground = (horizon - cy) / ry;
  // A big disc: the eddies take longer to cross it, and are finer against it.
  const time = t * p.speed * Math.min(p.speedMax, Math.max(p.speedMin, grain));
  const fine = p.ripples / Math.sqrt(grain);
  // The whole slices shift and the layers cut deep only on a small disc; a big one keeps its edges' ripple.
  const sway = Math.min(p.grainMax, grain ** p.swayPower);
  const bite = Math.min(1.4, grain ** p.bitePower);
  const sides = Math.min(1.4, Math.max(p.sidesMin, Math.sqrt(grain)));
  const thick = Math.min(1.3, Math.max(0.55, grain));
  const right: string[] = [];
  const left: string[] = [];
  for (let i = 0; i <= ROWS; i++) {
    // From the top (-1) to the bottom (1) of the disc.
    const v = -1 + (2 * i) / ROWS;
    const y = cy + v * ry;
    let half = r * Math.sqrt(Math.max(0, 1 - v * v));
    let shift = 0;
    if (shimmer > 0) {
      // The slices nearer the ground cross more air: they ripple more.
      const near = Math.exp(-Math.max(0, ground - v) / 1.2);
      const s = shimmer * (0.35 + 0.65 * near);
      shift = r * p.sway * s * sway * (0.6 * Math.sin(8.5 * fine * v + 4.7 * time + phase) + 0.4 * Math.sin(19 * fine * v - 7.3 * time + 2 * phase));
      // Its sides' own ripple, which a big disc keeps.
      half *= 1 + p.sides * s * sides * Math.sin(13 * fine * v + 6.1 * time + phase);
      // The layers just above the ground that bend the light away, drifting slowly: the pinches that slice it
      // (thinner on a big disc, and shallower: notches in its sides).
      for (let k = 0; k < p.pinches; k++) {
        const at = ground - (p.pinchStart + p.pinchGap * k) * Math.min(1.3, grain) - p.pinchDrift * Math.sin(0.35 * time + 2.1 * k + phase);
        const width = p.pinchWidth * (1 + 0.3 * Math.sin(0.9 * time + k + phase)) * Math.max(0.3, 1 - 0.2 * k) * thick;
        const depth = shimmer * bite * p.pinchDepth * Math.max(0.2, 1 - 0.3 * k) * (0.7 + 0.3 * Math.sin(1.7 * time + 3 * k));
        half *= 1 - Math.min(0.92, clamp01(depth)) * Math.exp(-(((v - at) / width) ** 2));
      }
    }
    const fmt = (n: number) => n.toFixed(2);
    right.push(`${fmt(cx + shift + half)} ${fmt(y)}`);
    left.push(`${fmt(cx + shift - half)} ${fmt(y)}`);
  }
  return `M${right.join('L')}L${left.reverse().join('L')}Z`;
}
