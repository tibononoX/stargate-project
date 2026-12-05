// A black hole sun's shape (features/BlackHole.tsx draws it with SVG, lib/glSky.ts on the graphics card): the parts of
// its accretion disc in photon-ring radii, the dome's outline measured from the owner's reference (NASA's
// visualisation), and what its seed draws (the streaks along its orbits, the face-on vortex's arms), in the order the
// SVG always drew them, so both read the same numbers. Pure.
import type { Rgb } from '@stargate/shared';

/** Its shape, in photon-ring radii; the ring is `ring` of the sun's drawn radius. */
export const BLACK_HOLE = {
  ring: 0.62,
  /** The dome: its inner edge, its top, how far it reaches. */
  domeIn: 1.25,
  domeTop: 2.55,
  domeReach: 5.8,
  /** The disc: how far out, how thick (half, at its middle). */
  disc: 5.7,
  discHalf: 0.3,
  /** The ring below: its inner edge, its half-width and its depth, and where it is cut off under the band. */
  underIn: 1.2,
  underX: 1.78,
  underY: 2.1,
  underCut: 0.6,
  /** Face on: the vortex's reach and its arms. */
  swirl: 4.6,
  /** Face on: seen from a little above its plane, squashed this much. */
  squash: 0.82,
  /** Face on: where its arms start (ring radii). */
  armIn: 1.15,
};

/**
 * The dome's outline, as a share of its height, out from its middle (in ring radii, scaled with it): measured on the
 * owner's reference (NASA's visualisation): full shoulders, long low tails into the disc.
 */
export const DOME_PROFILE: [number, number][] = [
  [0, 1],
  [0.9, 0.965],
  [1.67, 0.85],
  [2.5, 0.545],
  [3.5, 0.26],
  [4.44, 0.11],
  [5.33, 0.04],
  [5.8, 0],
];

/** The profile's slope at each of its points (the Hermite curve's tangents): flat at the top. */
export const DOME_SLOPES: number[] = DOME_PROFILE.map((_, k) => {
  const pts = DOME_PROFILE;
  const a = pts[Math.max(0, k - 1)]!;
  const b = pts[Math.min(pts.length - 1, k + 1)]!;
  return k === 0 ? 0 : (b[1] - a[1]) / (b[0] - a[0]);
});

/** The dome's height at `x` (ring radii) for a dome `top` high, `scale` as wide as the measured one (smooth: cubic Hermite). */
export function domeAt(x: number, top: number, scale = 1): number {
  const ax = Math.abs(x) / scale;
  const pts = DOME_PROFILE;
  if (ax >= pts[pts.length - 1]![0]) return 0;
  let i = 0;
  while (i < pts.length - 2 && ax > pts[i + 1]![0]) i++;
  const [x0, y0] = pts[i]!;
  const [x1, y1] = pts[i + 1]!;
  const h = x1 - x0;
  const t = (ax - x0) / h;
  const t2 = t * t;
  const t3 = t2 * t;
  const v = (2 * t3 - 3 * t2 + 1) * y0 + (t3 - 2 * t2 + t) * h * DOME_SLOPES[i]! + (-2 * t3 + 3 * t2) * y1 + (t3 - t2) * h * DOME_SLOPES[i + 1]!;
  return top * Math.max(0, v);
}

/** A seeded run of numbers in [0, 1). */
export const randomOf = (seed: number) => {
  let n = (seed * 2654435761) >>> 0;
  return () => ((n = (Math.imul(n, 1664525) + 1013904223) >>> 0), n / 2 ** 32);
};

const mixRgb = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });

/** Edge on, its colours by heat: the disc's own light (`color`) warmed, as such pictures show it. */
export const edgeColors = (color: Rgb) => ({
  hot: mixRgb(color, { r: 255, g: 232, b: 165 }, 0.85),
  mid: mixRgb(color, { r: 255, g: 125, b: 28 }, 0.9),
  cool: mixRgb(color, { r: 140, g: 26, b: 8 }, 0.92),
});

/** Face on, its colours: pale arms, a bright ring. */
export const faceColors = (color: Rgb) => ({
  pale: mixRgb(color, { r: 226, g: 228, b: 234 }, 0.8),
  bright: mixRgb(color, { r: 255, g: 250, b: 242 }, 0.6),
});

/** A streak along an orbit: its curve (a dome's `top` and `scale`, or an arc's radii), its width (ring radii), its opacity. */
export type DomeStreak = { top: number; scale: number; width: number; opacity: number };
export type ArcStreak = { rx: number; ry: number; width: number; opacity: number };

/**
 * Edge on, the streaks its seed draws, in the order the SVG drew them: along the dome, along the ring below, along the
 * disc's far half, then its near half.
 */
export function edgeStreaks(seed: number): { dome: DomeStreak[]; under: ArcStreak[]; far: ArcStreak[]; near: ArcStreak[] } {
  const B = BLACK_HOLE;
  const rnd = randomOf(seed);
  const dome = Array.from({ length: 9 }, (_, i) => {
    const t = (i + 0.3 + 0.4 * rnd()) / 9;
    const top = B.domeIn + (B.domeTop - B.domeIn) * t;
    const width = 0.015 + 0.025 * rnd();
    return { top, scale: Math.pow(top / B.domeTop, 0.8), width, opacity: (0.1 + 0.35 * rnd()) * (1 - 0.6 * t) };
  });
  const under = Array.from({ length: 5 }, (_, i) => {
    const t = (i + 0.3 + 0.4 * rnd()) / 5;
    const width = 0.015 + 0.025 * rnd();
    return { rx: B.underIn + (B.underX - B.underIn) * t, ry: B.underIn + (B.underY - B.underIn) * t, width, opacity: (0.1 + 0.35 * rnd()) * (1 - 0.5 * t) };
  });
  const disc = () =>
    Array.from({ length: 7 }, (_, i) => {
      const rx = 1.4 + ((B.disc - 1.6) * (i + 0.3 + 0.4 * rnd())) / 7;
      const width = 0.015 + 0.025 * rnd();
      return { rx, ry: rx * (B.discHalf / B.disc), width, opacity: (0.1 + 0.35 * rnd()) * 0.8 };
    });
  const far = disc();
  const near = disc();
  return { dome, under, far, near };
}

/** One arm of the face-on vortex: where it starts (radians), how wide (radians), its pitch, its light, a filament along it. */
export type Arm = { start: number; width: number; k: number; light: number; filament: boolean };

/** Face on, the arms its seed draws (6 to 9). */
export function faceArms(seed: number): Arm[] {
  const rnd = randomOf(seed + 7);
  const arms = 6 + Math.floor(rnd() * 4);
  const pitch = 0.2 + 0.06 * rnd();
  const turn = rnd() * 2 * Math.PI;
  return Array.from({ length: arms }, (_, i) => ({
    start: turn + (2 * Math.PI * i) / arms + (rnd() - 0.5) * 0.4,
    width: 0.35 + 0.55 * rnd(),
    k: pitch * (0.85 + 0.3 * rnd()),
    light: 0.45 + 0.55 * rnd(),
    filament: rnd() < 0.5,
  }));
}

/** The four bands each arm is laid in, from wide and faint to narrow (shares of its width), each this opaque. */
export const ARM_BANDS = [1, 0.75, 0.5, 0.28];
export const ARM_BAND_OPACITY = 0.2;

/** How soft it is seen through the air (px): about a twelfth of its photon ring's radius (the owner's request). */
export const holeBlur = (r: number) => Math.max(0.5, 0.085 * BLACK_HOLE.ring * r);
