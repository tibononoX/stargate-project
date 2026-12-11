// The air where the ear is in a 3D world (docs/SOUND_PLAN.md, "The spatial sound engine"): its pressure falls with height by the planet's scale height
// (p = p0 e^(-h/H)), and with it what it carries, by the 2D game's own rules (ambience/world.ts `airOf`: as loud as the square root of the pressure, the
// highs going first, nothing under `AIRLESS`); its absorption rises as it thins (`absorbOf`). Out of the air, out in space: nothing but what is heard
// through one's own body. And how far one is over the ground: what lives and grows there, and the rain on it, fade as one rises. Pure.
import type { Atmosphere } from '@stargate/shared';
import { airOf } from '../ambience/world.ts';

/** The air so high (m over the planet's mean ground) on a world whose air thins out over `scaleHeight` m: its pressure (bar), its level, its highs, its absorption. */
export function airAt(atmosphere: Atmosphere, high: number, scaleHeight: number) {
  const pressure = atmosphere.pressure * (scaleHeight > 0 ? Math.exp(-Math.max(0, high) / scaleHeight) : 0);
  return { ...airOf({ ...atmosphere, pressure }), pressure };
}

/**
 * How much of what lives and grows on the ground, and of what falls on it, is still heard so far over it (m): all of it standing there, half some 30 m
 * up, little past a few hundred. The wind is there all the way up.
 */
export const aloft = (high: number) => 1 / (1 + (Math.max(0, high) / 30) ** 1.3);

/**
 * A steady wind (the owner, 2026-12-11: "add a wind sound, but not dynamic (we don't have 3d weather engine yet)"): `BREEZE` m/s at `at` m over
 * open ground, a moderate breeze, the same all day; only where one is changes it.
 */
export const BREEZE = { speed: 6, at: 10 } as const;
/** The free air's, high over the ground: no stronger past this many times the breeze. */
const FREE_AIR = 2.5;

/**
 * The steady wind so high over the ground (m), as wind engineering has it (the log law, u ∝ ln(h / z0)): weaker near the ground, the more so the
 * rougher it is (`rough`, its roughness length z0, m: ice 0.001, grass 0.03, woods 1), stronger as one climbs, as the free air's past a few
 * kilometres; on a crest stronger, in a hollow sheltered (`rise`: how far the ground there stands over the land round it, m), less so the higher one is.
 */
export function breezeAt(high: number, rough: number, rise = 0): number {
  const z0 = Math.max(0.0002, rough);
  const h = Math.max(1.5, high);
  const profile = Math.log((h + z0) / z0) / Math.log((BREEZE.at + z0) / z0);
  const exposed = 1 + 0.3 * Math.max(-1, Math.min(1, rise / 40)) * (1 - Math.min(1, Math.max(0, high) / 150));
  return Math.min(FREE_AIR * BREEZE.speed, BREEZE.speed * profile * exposed);
}
