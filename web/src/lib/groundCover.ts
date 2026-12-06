// What lies on the near ground (the owner's requests, 2026-12-06: "redo the snow accumulation effect too, as well as the
// water puddles", and no more flat ovals; the graphics card's alone, as everything new), in its perspective: patches of
// moss, lichen, silt or bare earth, ragged, no two alike; over them what lies flat (lib/mount.ts `flat`), then water and
// snow on the ground's own relief (lib/puddles.ts: its hollows and rises, by seed).
// Water stands in the hollows up to its level, its shore where the relief crosses it, the soil soaked dark along it. It
// mirrors what is beyond it (the sky, the clouds, the land, the gate and its light: lib/glCompositor.ts's mirror), the
// more the lower one looks across it, and shows its bed at one's feet; a mirror only in a dead calm (the owner's rule):
// the least wind ruffles it, gusts sweep darker ripples over it, a gale breaks what it mirrors up. A hurricane's gusts
// blow the puddles away (the owner's rule too): each sinks into its hollow while it streams off as a low mist, then the
// ground is bare, and none fills again until the wind has calmed down (`holdNext`; shared weather.ts `tearsWater`); a
// marsh's still water and a flood are too deep to go. Rain rings the water, a frost freezes it over.
// Snow dusts the ground between its clods and tufts, gathers in the hollows, joins into a cover, lit by the sun along its
// rolls and edges; it melts the same way back. On what stands on the ground it piles up from below (`snowDepth`,
// lib/glLand.ts `Shape.cap`). lib/glCover.ts draws both. Pure.
import type { Rgb } from '@stargate/shared';
import { levelFor, type PuddleField } from './puddles.ts';

type Rgb01 = [number, number, number];
type Box = { x: number; y: number; w: number; h: number };
const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const to01 = (c: Rgb, k = 1): Rgb01 => [clamp((c.r * k) / 255), clamp((c.g * k) / 255), clamp((c.b * k) / 255)];
const round = (c: Rgb01): Rgb01 => c.map((v) => Math.round(v * 255) / 255) as Rgb01;

/** The near ground as it is seen (lib/puddles.ts puddleField's perspective): its far edge, how far down it goes, the view's middle, px. */
export type GroundPlane = { top: number; depth: number; middle: number };

export const planeOf = (edge: readonly [number, number][], view: { width: number; height: number }): GroundPlane => {
  const top = Math.min(...edge.map(([, y]) => y));
  return { top, depth: Math.max(1, view.height - top), middle: view.width / 2 };
};

/** The ground's height there (its relief's); Infinity where water never lies. */
export function heightAt(field: PuddleField, x: number, y: number): number {
  const i = Math.round((x - field.x0) / field.dx);
  const j = Math.round((y - field.y0) / field.dy);
  return i < 0 || j < 0 || i >= field.cols || j >= field.rows ? Infinity : field.height[j * field.cols + i]!;
}

// ------------------------------------------------------------------------------------------ patches of soil

/** Patches of a colour of the scene's (`fill`, a slot) on the near ground: how wide (px at its far edge, half of it), the share of the ground they cover, how opaque. */
export type Soil = { fill: string; size: number; share: number; opacity: number };

/** At most this many kinds of patches are drawn (lib/glCover.ts). */
export const SOILS = 4;

export type SoilLook = { clip: string; plane: GroundPlane; seed: number; layers: { color: Rgb01; opacity: number; size: number; cut: number }[] };

/** The level under which a share of lib/glCover.ts's patches' noise lies (about even round a half, spread 0.17). */
export const soilCut = (share: number) => {
  const p = clamp(share, 0.005, 0.6);
  // (The normal distribution's quantile, Abramowitz and Stegun 26.2.23.)
  const t = Math.sqrt(-2 * Math.log(Math.min(p, 1 - p)));
  const z = t - (2.515517 + 0.802853 * t + 0.010328 * t * t) / (1 + 1.432788 * t + 0.189269 * t * t + 0.001308 * t ** 3);
  return 0.5 + 0.17 * (p < 0.5 ? -z : z);
};

/** The patches on the near ground, in the light of the hour (`colorOf`: a slot's colour now). */
export function soilLook(soils: readonly Soil[], scene: { clip: string; plane: GroundPlane; seed: number; colorOf: (slot: string) => Rgb }): SoilLook | null {
  if (soils.length === 0) return null;
  return { clip: scene.clip, plane: scene.plane, seed: scene.seed % 997, layers: soils.slice(0, SOILS).map((s) => ({ color: round(to01(scene.colorOf(s.fill))), opacity: s.opacity, size: s.size, cut: soilCut(s.share) })) };
}

// ------------------------------------------------------------------------------------------ water

/** How far over the water's level the soil is soaked by it (the relief's units). */
export const SOAKED = 0.1;

export type WaterLook = {
  /** The relief it stands on, or null: open water (the sea). */
  field: PuddleField | null;
  clip: string;
  plane: GroundPlane;
  /** Its level on the relief; how far a hurricane lowers it (`Hold`), and whether any is left then. */
  level: number;
  takes: number;
  keeps: boolean;
  /** What the wind does to it: its gusts are strong enough to blow it away, it is calm enough for it to stand, it had blown it away already. */
  tears: boolean;
  settles: boolean;
  blown: boolean;
  /** What stands beyond it is mirrored about this line, px: the ground where the gate stands. */
  line: number;
  /** Its bed (the sea's own colour), and the sky where there is no mirror (a canvas of its own); ice. */
  bed: Rgb01;
  sky: Rgb01;
  frost: Rgb01;
  /** The rain on it, mm an hour; the share of its places ringed at a time, how frozen it is: 0 to 1. */
  rain: number;
  rings: number;
  ice: number;
  /** The wind at the gate, m/s (its gusts come each frame), and the way it blows across the view: -1 left to 1 right. */
  wind: number;
  across: number;
  /** Where it and its soaked shores lie, px. */
  box: Box;
  /** The mist it streams off as, in the light. */
  mist: Rgb01;
  /** Its world's: another world's water starts afresh. */
  seed: number;
};

/**
 * How ruffled a wind of `speed` m/s makes water, 0 to 1: a mirror only in a dead calm (shared weather.ts windSpeed's least,
 * 0.6 m/s, which moves nothing), its first ripples in a light air, covered with them by a light breeze, all waves in a
 * strong one.
 */
export const ruffled = (speed: number) => 1 - Math.exp(-((Math.max(0, speed - CALM) / 3.8) ** 1.15));
const CALM = 0.7;

/**
 * The standing water's hold on the ground: how much of it is left, whether the wind has taken it; the mist it streams off
 * as, rising from it and trailing downwind (0 to 1 each).
 */
export type Hold = { left: number; gone: boolean; mist: number; trail: number };

/** How long a hurricane's gusts take to empty the puddles, s; a steady rain to fill them again once the wind has calmed. */
const BLOWS = 9;
const FILLS = 32;

/**
 * Its hold after `dt` s more. Once the wind is strong enough (`tears`), the next gust takes it all, within a few seconds,
 * as a mist; then nothing stands there until the wind has calmed (`settles`), when it fills again, the faster the harder
 * it rains. `gust`: the gusts' factor now; `speed`: the wind with them, m/s. First seen (`was` null) as the wind has
 * left it.
 */
export function holdNext(was: Hold | null, w: Pick<WaterLook, 'tears' | 'settles' | 'blown' | 'rain'>, gust: number, speed: number, dt: number): Hold {
  if (!was) return { left: w.blown ? 0 : 1, gone: w.blown, mist: 0, trail: 0 };
  const gone = w.settles ? false : was.gone || (w.tears && gust >= 1.05);
  const left = clamp(was.left + (gone ? -(dt / BLOWS) * clamp((speed / 32) ** 1.2, 0.5, 1.8) : (dt / FILLS) * (0.7 + w.rain / 25)));
  // The mist comes up at once and ends with the water; what is carried off follows it.
  const rises = gone ? smooth(0, 0.22, left) : 0;
  const mist = rises + (was.mist - rises) * Math.exp(-dt / 0.4);
  const trail = mist + (was.trail - mist) * Math.exp(-dt / 0.8);
  return { left, gone, mist: mist < 0.004 ? 0 : mist, trail: trail < 0.004 ? 0 : trail };
}

/** Where a water's mist is as it is blown away: over it, and carried downwind; a coarse picture over the ground and a little above it, both 0 to 1. */
export type MistField = { x: number; y: number; w: number; h: number; cols: number; rows: number; texels: Float32Array };

/** A cell of it (px); how high the mist stands where things are as big as at the ground's far edge, how far it trails (px). */
const MIST_CELL = [10, 5] as const;
const MIST_HIGH = 26;
const MIST_FAR = 340;

/** The mist of the water on a relief at its level, blown `across` the view (-1 left to 1 right). */
export function mistField(field: PuddleField, plane: GroundPlane, level: number, across: number): MistField {
  const [dx, dy] = MIST_CELL;
  const top = plane.top - 120;
  const cols = Math.ceil((2 * plane.middle) / dx);
  const rows = Math.ceil((plane.top + plane.depth - top) / dy);
  const over = new Float32Array(cols * rows);
  const scaleAt = (j: number) => 1 + 1.2 * clamp((top + (j + 0.5) * dy - plane.top) / plane.depth);
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < cols; i++) {
      // The share of the cell under water.
      let wet = 0;
      for (const u of [0.25, 0.75]) for (const v of [0.25, 0.75]) if (heightAt(field, (i + u) * dx, top + (j + v) * dy) < level) wet += 0.25;
      over[j * cols + i] = wet;
    }
  // Soft all round, standing up over the water, thinner the higher.
  const soften = (count: number, length: number, at: (line: number, i: number) => number, reach: (line: number) => number) => {
    const line = new Float32Array(length);
    for (let n = 0; n < count; n++) {
      const r = Math.max(1, Math.round(reach(n)));
      for (let pass = 0; pass < 2; pass++) {
        let sum = 0;
        for (let i = 0; i < length; i++) line[i] = over[at(n, i)]!;
        for (let i = -r; i < length; i++) {
          sum += (line[i + r] ?? 0) - (line[i - r - 1] ?? 0);
          if (i >= 0) over[at(n, i)] = Math.max(0, sum) / (2 * r + 1);
        }
      }
    }
  };
  soften(rows, cols, (j, i) => j * cols + i, (j) => (16 * scaleAt(j)) / dx);
  soften(cols, rows, (i, j) => j * cols + i, () => 14 / dy);
  for (let j = rows - 2; j >= 0; j--) {
    const keeps = Math.exp(-dy / (MIST_HIGH * scaleAt(j)));
    for (let i = 0; i < cols; i++) over[j * cols + i] = Math.max(over[j * cols + i]!, over[(j + 1) * cols + i]! * keeps);
  }
  for (let k = 0; k < over.length; k++) over[k] = Math.min(1, 1.5 * over[k]!);
  // And is carried off downwind.
  const texels = new Float32Array(cols * rows * 2);
  const way = across < 0 ? -1 : 1;
  for (let j = 0; j < rows; j++) {
    const keeps = Math.exp(-dx / (MIST_FAR * scaleAt(j) * (0.25 + 0.75 * Math.abs(across))));
    let carried = 0;
    for (let n = 0; n < cols; n++) {
      const i = way > 0 ? n : cols - 1 - n;
      const here = over[j * cols + i]!;
      carried = Math.max(carried * keeps, here) * 0.96 + 0.04 * here;
      texels[2 * (j * cols + i)] = here;
      texels[2 * (j * cols + i) + 1] = carried;
    }
  }
  return { x: 0, y: top, w: cols * dx, h: rows * dy, cols, rows, texels };
}

/** Where the relief lies under `level`, px, or null: nowhere. */
export function lowBox(field: PuddleField, level: number): Box | null {
  const { cols, rows, height, x0, y0, dx, dy } = field;
  let i0 = cols;
  let i1 = -1;
  let j0 = rows;
  let j1 = -1;
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < cols; i++)
      if (height[j * cols + i]! < level) {
        if (i < i0) i0 = i;
        if (i > i1) i1 = i;
        if (j < j0) j0 = j;
        if (j > j1) j1 = j;
      }
  return i1 < 0 ? null : { x: x0 + (i0 - 1) * dx, y: y0 + (j0 - 1) * dy, w: (i1 - i0 + 2) * dx, h: (j1 - j0 + 2) * dy };
}

/** What the water on the near ground is in. `rain`: what falls, mm an hour; `wind`: at the gate, m/s, `across` its share across the view; `mist`: the colour of spray in the light; `flood`: how much of it is a flood's (shared groundWetness), 0 to 1. */
export type WaterScene = { clip: string; plane: GroundPlane; line: number; ground: Rgb; sky: Rgb; snow: Rgb; mist: Rgb; rain: number; wind: number; across: number; temperature: number; seed: number; flood: number } & Pick<WaterLook, 'tears' | 'settles' | 'blown'>;

/** The water on the near ground at a level, or null: none. */
export function waterLook(field: PuddleField, level: number, scene: WaterScene): WaterLook | null {
  const box = Number.isFinite(level) ? lowBox(field, level + SOAKED) : null;
  if (!box || !lowBox(field, level)) return null;
  // A pond freezes over a few degrees below freezing.
  const ice = smooth(0, -4, scene.temperature);
  // What a hurricane leaves: a marsh's still water; nothing of puddles, their soaked shores neither; a flood whole.
  const still = levelFor(field, field.standing);
  const bare = field.sorted[0]! - SOAKED - 0.03;
  const takes = (level - Math.max(still, bare)) * (1 - smooth(0.05, 0.3, scene.flood));
  return {
    field,
    clip: scene.clip,
    plane: scene.plane,
    level,
    takes,
    keeps: level - takes > field.sorted[0]!,
    // (Ice is not blown away.)
    tears: scene.tears && ice < 0.5,
    settles: scene.settles,
    blown: scene.blown && ice < 0.5,
    line: scene.line,
    bed: round(to01(scene.ground, 0.5)),
    sky: round(to01(scene.sky)),
    frost: round(to01(scene.snow, 0.9)),
    rain: scene.rain,
    rings: scene.rain > 0.05 ? clamp(0.06 + 0.5 * (scene.rain / 25) ** 0.6) * (1 - ice) : 0,
    ice,
    wind: scene.wind,
    across: scene.across,
    box,
    mist: round(to01(scene.mist)),
    seed: scene.seed,
  };
}

/** The open sea from its horizon (`top`, px) down: as ruffled as a wind half as strong again makes a puddle, never a mirror (its swell comes from afar). */
export function seaLook(scene: { clip: string; top: number; view: { width: number; height: number }; sea: Rgb; sky: Rgb; snow: Rgb; rain: number; wind: number; across: number; temperature: number }): WaterLook {
  const { top, view } = scene;
  // (Salt water freezes colder.)
  const ice = smooth(-8, -16, scene.temperature);
  return {
    field: null,
    clip: scene.clip,
    plane: { top, depth: Math.max(1, view.height - top), middle: view.width / 2 },
    level: 1,
    takes: 0,
    keeps: true,
    tears: false,
    settles: true,
    blown: false,
    line: top,
    bed: round(to01(scene.sea)),
    sky: round(to01(scene.sky)),
    frost: round(to01(scene.snow, 0.9)),
    rain: scene.rain,
    rings: scene.rain > 0.05 ? clamp(0.06 + 0.5 * (scene.rain / 25) ** 0.6) * (1 - ice) : 0,
    ice,
    wind: Math.max(2, 1.5 * scene.wind),
    across: scene.across,
    box: { x: 0, y: top, w: view.width, h: view.height - top },
    mist: round(to01(scene.snow)),
    seed: 0,
  };
}

// ------------------------------------------------------------------------------------------ snow

export type SnowLook = {
  /** Its relief, or null (the ground behind the gate: a plain one). */
  field: PuddleField | null;
  clip: string;
  plane: GroundPlane;
  /** How much lies, 0 to 1. */
  amount: number;
  /** In the light, and in the shade of its own rolls (lit by the sky alone). */
  lit: Rgb01;
  shade: Rgb01;
  /** Where the light comes from along the ground (right, away), and how much its relief shows in it: most under a low sun. */
  sun: [number, number];
  relief: number;
  /** Crystals catching the sun, 0 to 1. */
  glint: number;
  seed: number;
};

export function snowLook(
  amount: number,
  scene: { field: PuddleField | null; clip: string; plane: GroundPlane; seed: number; snow: Rgb; sky: Rgb; sun: { across: number; ahead: number; altitude: number }; sunShows: number },
): SnowLook | null {
  if (amount <= 0.01) return null;
  const { sun } = scene;
  const len = Math.hypot(sun.across, sun.ahead) || 1;
  const up = smooth(-1, 4, sun.altitude) * scene.sunShows;
  // The sky's own colour, at its brightest, for the shade.
  const top = Math.max(scene.sky.r, scene.sky.g, scene.sky.b, 1);
  const lit = scene.snow;
  const shade = { r: lit.r * 0.78 * (0.6 + (0.4 * scene.sky.r) / top), g: lit.g * 0.8 * (0.6 + (0.4 * scene.sky.g) / top), b: lit.b * 0.84 * (0.6 + (0.4 * scene.sky.b) / top) };
  return {
    field: scene.field,
    clip: scene.clip,
    plane: scene.plane,
    amount: Math.round(amount * 200) / 200,
    lit: round(to01(lit)),
    shade: round(to01(shade)),
    sun: [Math.round((sun.across / len) * 25) / 25, Math.round((sun.ahead / len) * 25) / 25],
    relief: Math.round((0.18 + up * (0.35 + 0.65 * smooth(45, 6, sun.altitude))) * 50) / 50,
    glint: Math.round(up * 10) / 10,
    seed: scene.seed % 997,
  };
}

/**
 * Hailstones lying on the near ground (the owner's request, 2026-12-06): stone by stone as they fall and as they melt,
 * most where the ground is low, whole drifts of them once many lie.
 */
export type HailLook = {
  field: PuddleField | null;
  clip: string;
  plane: GroundPlane;
  /** How much lies, 0 to 1; how big a stone is, against an ordinary one. */
  amount: number;
  size: number;
  lit: Rgb01;
  shade: Rgb01;
  seed: number;
};

/** `power`: how violent the world's storms are (shared stormPower): their stones bigger. */
export function hailLook(amount: number, scene: { field: PuddleField | null; clip: string; plane: GroundPlane; seed: number; snow: Rgb; power: number }): HailLook | null {
  if (amount <= 0.01) return null;
  return {
    field: scene.field,
    clip: scene.clip,
    plane: scene.plane,
    amount: Math.round(amount * 200) / 200,
    size: Math.round((0.85 + 0.4 * smooth(1, 4, scene.power)) * 20) / 20,
    lit: round(to01(scene.snow)),
    shade: round(to01(scene.snow, 0.72)),
    seed: scene.seed % 997,
  };
}

/** How high snow is piled on what stands on the ground, 0 to 1 (lib/glLand.ts caps): nothing of a dusting. */
export const snowDepth = (amount: number) => Math.round(smooth(0.15, 1, amount) * 100) / 100;
