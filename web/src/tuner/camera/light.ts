// The light on the trial's land (glTrial.ts), from the game's own sky (lib/atmosphere.ts): the 2D scene multiplies all by one colour; here the same light, as level ground
// has it, is shared out between what shines from one way (the sun, or at night the brightest moon: shadows, warm sides) and the whole sky (the shade's blue). Nothing is added. Pure.
import type { Rgb } from '@stargate/shared';

export type V3 = readonly [number, number, number];
export type LandLight = {
  /** Which way it comes from (right, up, behind, as the land lies), a unit long. */
  from: V3;
  /** Its light on level ground; the sky's. Together: the 2D land's. */
  direct: V3;
  ambient: V3;
  /** The low sun's sky shining off all that is there: its colour, how much. */
  wash: { color: V3; amount: number };
};
const lum = (c: V3) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};

/** `light`: the land's, 0 to 1 a channel; `moonless`: the same without the moons; `sky`: the colour overhead; `sun`, `moons`: where they are (right, up, ahead); `shows`: how much of the sun the weather lets through. */
export function lightOf({ light, moonless, sky, sun, moons, shows, wash }: { light: V3; moonless: V3; sky: V3; sun: V3; moons: readonly { at: V3; size: number }[]; shows: number; wash: { color: Rgb; amount: number } | null }): LandLight {
  const day = shows * smooth(0.005, 0.11, sun[1]);
  const moon = moons.filter((m) => m.at[1] > 0.06).sort((a, b) => b.size * b.at[1] - a.size * a.at[1])[0];
  const byMoon = moon && day === 0 ? Math.max(0, 1 - lum(moonless) / Math.max(1e-5, lum(light))) * smooth(-0.02, -0.12, sun[1]) : 0;
  const from = byMoon > 0 ? moon!.at : sun;
  // (As dark as the game's own shadows on the ground: lib/character/light.ts `SHADOW`; a low sun's longer: here one walks in them.)
  const share = byMoon > 0 ? 0.44 * byMoon * smooth(0.06, 0.2, from[1]) : 0.44 * day;
  const hue = sky.map((c) => 0.45 + (0.55 * c) / Math.max(1e-4, lum(sky))) as unknown as V3;
  const tinted = hue.map((c) => c / lum(hue)) as unknown as V3;
  const ambient = light.map((c, i) => Math.min(c, c * (1 - share) * (1 + 1.3 * (tinted[i]! - 1) * share))) as unknown as V3;
  return {
    from: unit(from[1] > 0.04 ? [from[0], from[1], -from[2]] : [0, 1, 0]),
    direct: light.map((c, i) => c - ambient[i]!) as unknown as V3,
    ambient,
    wash: { color: wash ? [wash.color.r / 255, wash.color.g / 255, wash.color.b / 255] : [0, 0, 0], amount: wash?.amount ?? 0 },
  };
}

/**
 * The shade's light from the real sky (the owner's request, 2026-12-11; docs/land-up-close-plan/10-one-ground-at-every-distance.md, after phase 1):
 * the sky's own colour over the horizon as Play in 3D draws it (glSky360.ts `skyLight`, the eye's meter: any scale), the shade as bright as
 * lightOf made it, the sun's part the rest of the same light (nothing added, none below nothing): what is in the sun as lightOf made it. What a shadow
 * takes, each colour's as a share of all its light, no farther than SHADE_HUE from what it takes on the whole: the shade tinted the sky's way, every
 * colour of it darker by about as much. Before, the shade took the 2D land's light's colour, a little tinted by the 2D sky's, and a meadow world's olive came out in the
 * shade of a snowfield; then (2026-12-11 to 13) wholly the sky's colour: under a yellow sky the sun was left the blue alone, and every shadow was the
 * sky's colour as bright as the sunlit ground, a band a test run of 20 worlds took for holes in the ground. None measured (an old card draws no
 * floats): as lightOf made it.
 */
/** How far what a shadow takes of each colour, as a share of all its light, may be from what it takes on the whole: 35 % of it either way. */
export const SHADE_HUE = 0.35;
export function shadedBy(land: LandLight, sky: V3 | null): LandLight {
  const seen = sky ? lum(sky) : 0;
  if (!(seen > 1e-12)) return land;
  const all = land.ambient.map((a, i) => a + land.direct[i]!) as unknown as V3;
  const shade = lum(land.ambient);
  const taken = 1 - shade / Math.max(1e-12, lum(all));
  // (What the sky's colour would have the sun take of each colour, bent no farther than that from what it takes on the whole.)
  const takes = sky!.map((c, i) => Math.min(taken * (1 + SHADE_HUE), Math.max(taken * (1 - SHADE_HUE), 1 - (shade * c) / seen / Math.max(1e-12, all[i]!))));
  // (As bright as lightOf made each part on the whole.)
  const k = lum(land.direct) / Math.max(1e-12, lum(all.map((c, i) => c * takes[i]!) as unknown as V3));
  const direct = all.map((c, i) => Math.min(c, c * takes[i]! * k)) as unknown as V3;
  return { ...land, ambient: all.map((c, i) => c - direct[i]!) as unknown as V3, direct };
}

/**
 * With no air (an airless world: a black hole's planets, a moon), no sky to light the shade: what the ground round it throws back alone, BOUNCE of all the
 * light, the sun the rest (no light comes from nowhere, docs/LOOK_RULES.md). The 2D's light had kept its own shade there, brighter than its sun (P3W-451,
 * 2026-12-13: a cyan shade over a black sky, the shadows hardly darker than the sunlit ground).
 */
export const BOUNCE = 0.08;
export function withoutSky(land: LandLight): LandLight {
  const all = land.ambient.map((a, i) => a + land.direct[i]!) as unknown as V3;
  return { ...land, ambient: all.map((c) => c * BOUNCE) as unknown as V3, direct: all.map((c) => c * (1 - BOUNCE)) as unknown as V3 };
}
