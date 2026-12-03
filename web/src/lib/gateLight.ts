// The gate's stone under the planet's light (features/gate/GateArt.tsx applies it as an SVG colour matrix).

/**
 * How much of each channel the stone keeps: the land's light, a little brighter (the gate stays readable at
 * night), or null at full daylight (no filter at all).
 */
export function gateShade(light: { r: number; g: number; b: number } | null): [number, number, number] | null {
  if (!light || (light.r > 250 && light.g > 250 && light.b > 250)) return null;
  const k = (v: number) => Math.round(Math.min(1, 0.16 + 0.9 * Math.pow(v / 255, 0.85)) * 1000) / 1000;
  return [k(light.r), k(light.g), k(light.b)];
}

/**
 * Centres of the chevrons in the gate art (800 × 800), measured from the art: chevrons 1 to 8 in the order
 * they lock, then the lock chevron at the top. 7 and 8 are below the ground line on planets.
 */
export const CHEVRON_CENTERS: readonly (readonly [number, number])[] = [
  [631, 123], [756, 335], [712, 579], [88, 579], [44, 335], [169, 123], [525, 737], [276, 737], [400, 36],
];
/** The centre of the ring (and the event horizon) in the gate art. */
export const GATE_CENTER = [400, 398] as const;

export type GateLights = {
  /** Lit chevrons, as indexes into CHEVRON_CENTERS. */
  chevrons: number[];
  /** The event horizon is there (open or closing). */
  horizon: boolean;
};

/** Which chevrons are lit: the first `count` of the eight, and the lock chevron. */
export function gateLights(count: number, lockLit: boolean, horizon: boolean): GateLights {
  const chevrons = Array.from({ length: Math.max(0, Math.min(8, count)) }, (_, i) => i);
  if (lockLit) chevrons.push(8);
  return { chevrons, horizon };
}

export const CHEVRON_LIGHT = '255, 140, 45';
export const HORIZON_LIGHT = '95, 155, 255';

/** How strongly the gate's own lights show: faint by day, full at night (null light: indoors, Earth). */
export function glowStrength(light: { r: number; g: number; b: number } | null): number {
  if (!light) return 0.45;
  const lum = (0.2126 * light.r + 0.7152 * light.g + 0.0722 * light.b) / 255;
  return Math.round((0.25 + 0.75 * (1 - lum)) * 1000) / 1000;
}
