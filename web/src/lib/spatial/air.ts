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
