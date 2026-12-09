// The quick biomes the 3D planet draws (globeGlsl.ts groundAt), named: for the star system viewer's map (src/tuner/system/made.ts) and where the gate
// stands (place.ts). Pure.
const RAD = Math.PI / 180;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** The quick biomes the 3D planet draws (globeGlsl.ts groundAt), named. */
export const BIOMES = ['sea', 'sea ice', 'ice', 'bare rock', 'tundra', 'taiga', 'woods', 'meadows', 'steppe', 'savanna', 'jungle', 'desert'] as const;
export type QuickBiome = (typeof BIOMES)[number];
/**
 * Which of them a place is, by its map (height over the sea, m; yearly warmth, °C; rain, m a year) and its latitude: the thresholds globeGlsl.ts
 * groundAt blends by, without the noise that breaks their borders there (a change to one is a change to the other).
 */
export function biomeAt(above: number, warm: number, rain: number, latitude: number): QuickBiome {
  // Its summer's warmth: the further from the equator, the more the seasons swing.
  const summer = warm + 4 + 14 * Math.abs(Math.sin(latitude * RAD));
  if (above <= 0) return summer < 0.5 ? 'sea ice' : 'sea';
  if (summer < -1) return 'ice';
  if (summer < 4) return 'bare rock';
  if (rain < 0.23) return 'desert';
  const wet = smooth(0.32, 1.1, rain) * smooth(7, 10, summer);
  const hot = warm > 18;
  if (wet > 0.565) return warm < -1 ? 'taiga' : hot && rain > 1.7 ? 'jungle' : 'woods';
  if (summer < 8) return 'tundra';
  if (hot && rain < 1.15) return 'savanna';
  return rain < 0.6 ? 'steppe' : 'meadows';
}
