// The quick biomes the 3D planet draws (globeGlsl.ts groundAt), named: for the star system viewer's map (src/tuner/system/made.ts) and where the gate
// stands (place.ts). Pure.
import { edgeOf, wetEnough } from './climate.ts';
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** The quick biomes the 3D planet draws (globeGlsl.ts groundAt), named. */
export const BIOMES = ['sea', 'sea ice', 'ice', 'bare rock', 'tundra', 'taiga', 'woods', 'meadows', 'steppe', 'savanna', 'jungle', 'desert'] as const;
export type QuickBiome = (typeof BIOMES)[number];
/**
 * Its warmest season under so many °C, its ground is bare: the Earth's polar deserts, stones and earth over most of them even where it is flat, their
 * plants too few to see (docs/terrain/sources.md S142); tundra over it. One number for the land on foot, its grass, from space and on the maps.
 */
export const BARE_UNDER = 3;
/**
 * Which of them a place is, by its map (height over the sea, m; yearly warmth, °C; rain, m a year) and its climate there (globeMap.ts
 * `GlobeMap.climate`: half its year's swing, its rain's season, its driest moment): Köppen's thresholds (docs/TERRAIN_RULES.md 4.8, climate.ts), as
 * globeGlsl.ts groundAt blends by them, without the noise that breaks their borders there (a change to one is a change to the other).
 */
export function biomeAt(above: number, warm: number, rain: number, climate: ArrayLike<number>): QuickBiome {
  // Its warmest and coldest seasons.
  const [summer, winter] = [warm + climate[0]!, warm - climate[0]!];
  if (above <= 0) return summer < 0.5 ? 'sea ice' : 'sea';
  if (summer < -1) return 'ice';
  if (summer < BARE_UNDER) return 'bare rock';
  // Its rain over Köppen's dry edge: under half of it a desert, under it a steppe.
  const wets = rain / edgeOf(warm, climate[1]!);
  if (wets < 0.5) return 'desert';
  const wet = smooth(1, 2.6, wets) * smooth(7, 10, summer);
  // Tropical (its coldest season over 18 °C): a jungle where its driest month is wet enough, else savanna.
  const tropical = winter >= 18;
  const jungle = (rain * climate[2]! * 1000) / 12 >= wetEnough(rain * 1000);
  if (wet > 0.565) return warm < -1 ? 'taiga' : tropical ? (jungle ? 'jungle' : 'savanna') : 'woods';
  if (summer < 8) return 'tundra';
  if (wets < 1 || tropical) return warm >= 18 ? 'savanna' : 'steppe';
  return 'meadows';
}
/** Whether its summers are dry and its winters mild, Köppen's mediterranean (Cs, 4.8): two thirds of its rain or more in its winter half (its rain's
 * season adding nearly nothing to its dry edge), its coldest season over −3 °C. Its woods and meadows are then the game's mediterranean. */
export const summerDry = (warm: number, climate: ArrayLike<number>) => climate[1]! < 0.035 && warm - climate[0]! > -3;
