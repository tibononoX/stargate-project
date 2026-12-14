// The kinds of place the land up close is judged on, found on worlds' maps (src/tuner/camera/shotPlaces.ts; docs/LAND_UP_CLOSE_PLAN.md phase 0):
// printed as JSON, a list a world, for scripts/bench/landShots.mjs, or as a table. From web/:
// npx tsx scripts/landPlaces.ts [seeds, by commas: 3000] [json]
import { planetBody, seededPlanet, starSystem } from '@stargate/shared';
import { globeSteps } from '../src/tuner/camera/globeMap.ts';
import { shotPlaces, type ShotPlace } from '../src/tuner/camera/shotPlaces.ts';

const seeds = (process.argv[2] ?? '3000').split(',').map(Number);
const json = process.argv[3] === 'json';
const out: Record<number, ShotPlace[]> = {};
for (const seed of seeds) {
  const env = seededPlanet(seed);
  const body = planetBody(env, seed);
  const { map, steps } = globeSteps(env, seed, body, starSystem(env, seed).star.age);
  out[seed] = shotPlaces({ map, climate: steps.climate, cut: steps.cut, volcanoes: steps.volcanoes, water: steps.water });
  if (!json) {
    console.log(`world ${seed}`);
    for (const p of out[seed]!) console.log(`  ${p.kind.padEnd(24)} ${p.latitude.toFixed(3).padStart(8)} ${p.longitude.toFixed(3).padStart(9)}`);
  }
}
if (json) console.log(JSON.stringify(out));
