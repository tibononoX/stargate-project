// The biomes named, for the planet viewer's map (src/tuner/system/made.ts) and where the gate stands (place.ts): the covers' chain, the one rule Play in
// 3D paints its land by near one (cover.ts coverWeights), without the field that breaks their borders, and the sea. Pure.
import { BARE_UNDER } from './biomeKit.ts';
import { COVERS, coverClimate, coverWeights, N_COVERS, type Cover } from './cover.ts';
import { EARTHLIKE, type KitNumbers } from './kit.ts';

export { BARE_UNDER };
/** The sea, its ice, and the covers (biomeKit.ts, in their order). */
export type QuickBiome = 'sea' | 'sea ice' | Cover;
export const BIOMES: readonly QuickBiome[] = ['sea', 'sea ice', ...COVERS];
const SHARES = new Float32Array(N_COVERS);
/**
 * Which of them a place is, by its map (height over the sea, m; yearly warmth, °C; rain, m a year), its climate there (globeMap.ts `GlobeMap.climate`:
 * half its year's swing, its rain's season, its driest moment), how mountainous it is (its map's fourth number) and its world's kit (kit.ts): the
 * cover the chain gives most of it, its field even; under the sea's level the sea, frozen where its summer stays cold (none on a world without water).
 */
export function biomeAt(above: number, warm: number, rain: number, climate: ArrayLike<number>, belts = 0, kit: KitNumbers = EARTHLIKE): QuickBiome {
  const summer = warm + climate[0]!;
  if (above <= 0 && kit.noWater < 0.5) return summer < 0.5 ? 'sea ice' : 'sea';
  coverWeights(coverClimate(summer, rain, climate[0]!, climate[1]!, climate[2]!, belts), 0, 0, SHARES, kit, above);
  let best = 0;
  for (let i = 1; i < N_COVERS; i++) if (SHARES[i]! > SHARES[best]!) best = i;
  return COVERS[best]!;
}
/** Whether its summers are dry and its winters mild, Köppen's mediterranean (Cs, 4.8): two thirds of its rain or more in its winter half (its rain's
 * season adding nearly nothing to its dry edge), its coldest season over −3 °C. Its woods and meadows are then the game's mediterranean. */
export const summerDry = (warm: number, climate: ArrayLike<number>) => climate[1]! < 0.035 && warm - climate[0]! > -3;
