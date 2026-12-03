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
