// The light on the trial's land (glTrial.ts), from the game's own sky (lib/atmosphere.ts): the 2D scene multiplies all by one colour; here the same light, as level ground
// has it, is shared out between what shines from one way (the sun, or at night the brightest moon: shadows, warm sides) and the whole sky (the shade's blue). Nothing is added. Pure.
import type { Rgb } from '@stargate/shared';
import { REFLECTS_GLSL, TONE_GLSL } from './globeGlsl.ts';

export type V3 = readonly [number, number, number];
export type LandLight = {
  /** Which way it comes from (right, up, behind, as the land lies), a unit long. */
  from: V3;
  /** Its light on level ground; the sky's. Together: the 2D land's. */
  direct: V3;
  ambient: V3;
  /** The low sun's sky shining off all that is there: its colour, how much. */
  wash: { color: V3; amount: number };
  /** The light the sunlit ground round about sends up onto a face turned down (groundLight): none till the land round the eye is known. */
  ground?: V3;
};
/**
 * The light the ground round about sends up onto a face turned down (`around`: what it reflects, colour by colour): its own light on level ground, the
 * stronger's as high as it stands and the sky's, times that (a Lambert ground as far as one sees). A face takes of it as much as it faces the ground,
 * (1 - its up) / 2. Without air, all the light the shade has but the stars' (docs/real-sky-plan/05).
 */
export const groundLight = ({ from, direct, ambient }: LandLight, around: V3): V3 => direct.map((d, i) => around[i]! * (d * Math.max(0, from[1]) + ambient[i]!)) as unknown as V3;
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

// (The shade's light once shared out of the 2D's, its tint from the real sky's colour (shadedBy, 2026-12-11 to 14), and an airless world's bounce
// (withoutSky): gone with the 2D's light for the land, docs/real-sky-plan/05 phase 2.)

/**
 * GLSL, once a shader (guarded): what a colour of the land reflects of the light, its colour as written (sRGB) made linear (IEC 61966-2-1, by its usual
 * cubic fit, within 0.002 of it: no power worked out a pixel): a mid-grey stone's 0.4, 13 %. Lit (its light's radiance off a white ground, as the sky's
 * is exposed: starLight), through the eye's curve (asSeen) as the sky is. Nothing tuned to look as before (the owner, 2026-12-14: "I just want
 * REALISTIC light behavior").
 */
export const LAND_SEEN_GLSL = `${TONE_GLSL}
${REFLECTS_GLSL}`;
/** What a colour as written (sRGB, 0 to 1) reflects of the light: LAND_SEEN_GLSL's `reflects`. */
export const reflects = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const times = (a: V3, b: V3): V3 => [a[0] * b[0], a[1] * b[1], a[2] * b[2]];
const scaled = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const plus = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
/**
 * The light on the land from its star, and its brightest moon, through its own air (docs/real-sky-plan/05 phase 2, the owner: "Light should come from the
 * star(s) and planetshine from moons/giants/other bodies only"): what the air leaves of each body's light where the eye is (`through`, by its height's
 * sine there: the air's own table, air.ts), the light the sky sends down there lit by each (`sky`: skyLight.ts's table), each as much as the body
 * gives (the star's light at the planet, `star`, less what a moon hides of it; the moon's, a share of it). Counted as the radiance it gives off a white
 * matte ground (over pi), exposed as the sky's light is (`eye`: its exposure and adaptation): the land's colour, what it reflects, times it, is
 * what the eye takes as it takes the sky's. The shadows the stronger's (the sun's, at night the moon's), the weaker's
 * light on level ground with the sky's. Nothing else: no light of the 2D's, none when nothing shines.
 */
/** Two lights closer together than this (the cosine of 3 degrees) cast one shadow: a close pair's suns, whose shadows hardly part (their median 4.9 degrees apart). */
export const TOGETHER = Math.cos((3 * Math.PI) / 180);
export function starLight({ sun, bodies, star, eclipsed, through, sky, eye, night = [0, 0, 0] }: {
  sun: V3;
  bodies: readonly { at: V3; light: V3 }[];
  /** The night's own light on level ground (world.ts nightLightOf: the airglow's, the starlight's), by colour. */
  night?: V3;
  star: V3;
  eclipsed: number;
  through: (sine: number) => V3;
  sky: (sine: number) => V3;
  eye: number;
}): LandLight {
  const k = eye / Math.PI;
  const sunLight = scaled(star, (1 - eclipsed) * k);
  const sunDirect = times(sunLight, through(sun[1]));
  let ambient = times(sunLight, sky(sun[1]));
  let direct = sunDirect;
  let from = sun;
  // (Every other body, its moons, its giant, its other suns (world.ts bodyLightsOf), each through the air its own way: the strongest of them all down its
  // way, one within TOGETHER of it with it (a close pair's suns: one shadow), the rest as they light level ground.)
  for (const body of bodies) {
    if (!(body.at[1] > -0.1)) continue;
    const bodyLight = times(scaled(star, k), body.light);
    const bodyDirect = times(bodyLight, through(body.at[1]));
    ambient = plus(ambient, times(bodyLight, sky(body.at[1])));
    if (lum(direct) > 0 && body.at[0] * from[0] + body.at[1] * from[1] + body.at[2] * from[2] > TOGETHER) direct = plus(direct, bodyDirect);
    else if (lum(bodyDirect) > lum(direct)) {
      ambient = plus(ambient, scaled(direct, Math.max(0, from[1])));
      [direct, from] = [bodyDirect, body.at];
    } else ambient = plus(ambient, scaled(bodyDirect, Math.max(0, body.at[1])));
  }
  // (And the night's own light, the airglow's and the stars', as the sky's: docs/real-sky-plan/05 phase 5.)
  ambient = plus(ambient, scaled(night, k));
  return { from: unit(from[1] > 0 ? [from[0], from[1], -from[2]] : [0, 1, 0]), direct, ambient, wash: { color: [0, 0, 0], amount: 0 } };
}
