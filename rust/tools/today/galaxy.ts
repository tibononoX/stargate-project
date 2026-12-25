// The gate system calibrated (web/src/lib/galaxy/), and the suns of the worlds the show names: what `rules/src/galaxy/` reads, the same for every player. Made
// again, if today's changes, by:
//   npx tsx --conditions=development rust/tools/today/galaxy.ts
import { writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { LORE_WORLDS, loreAddress, seededPlanet, starSystem } from '@stargate/shared';
import { chart } from '../../../web/src/lib/galaxy/atlas.ts';
import { addressPlace } from '../../../web/src/lib/galaxy/places.ts';
import { seedOf } from './ours.ts';

const at = resolve(import.meta.dirname, '../../rules/src/galaxy');
const put = (name: string, v: number[]) => writeFileSync(join(at, name), new Uint8Array(Float64Array.from(v).buffer));
const { delays, far, round, high } = chart().system;
put('chart.f64', [...delays, ...far, ...round, ...high]);
// (Each: its seed, where it is, how bright, how hot.)
const suns = LORE_WORLDS.flatMap((w) => {
  const seed = seedOf(w.name);
  const place = seed === undefined ? null : addressPlace(loreAddress(w, seed).address);
  if (seed === undefined || !place) return [];
  const { star } = starSystem(seededPlanet(seed), seed);
  return [seed, ...place, star.luminosity, star.temperature];
});
put('suns.f64', suns);
console.log([delays, far, round, high].map((v) => v.length), suns.length / 6);
