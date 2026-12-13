// Each biome's share of the land by kind of world, over many seeds' maps, beside the Earth's (docs/biomes-plan/05, phase 0; the terrain rules'
// 5.2): what Play in 3D paints near one, by src/tuner/camera/coverMap.ts. On the mean world of each kind: each world counts once. From web/:
// npx tsx scripts/biomeShares.ts [first seed: 1] [how many: 100] [cells a face: 96]   (some 2 s a world at 96 cells, 0.2 at 32)
import { seededPlanet, starSystem } from '@stargate/shared';
import { COVERS, coverShares, EARTH_SHARES, KIND_NAMES, KINDS, kindOf, type WorldKind } from '../src/tuner/camera/coverMap.ts';
import { globeSteps } from '../src/tuner/camera/globeMap.ts';

const [first, count, size] = [Number(process.argv[2] ?? 1), Number(process.argv[3] ?? 100), Number(process.argv[4] ?? 96)];
const sums = new Map<WorldKind, { worlds: number; shares: Float64Array }>();
const started = performance.now();
for (let seed = first; seed < first + count; seed++) {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const { map } = globeSteps(env, seed, system.planet, system.star.age, size);
  const kind = kindOf(env, system.planet);
  const sum = sums.get(kind) ?? { worlds: 0, shares: new Float64Array(COVERS.length) };
  coverShares(map).forEach((v, k) => (sum.shares[k] = sum.shares[k]! + v));
  sum.worlds++;
  sums.set(kind, sum);
}
const cell = (v: number | null) => (v === null ? '-' : (v * 100).toFixed(1)).padStart(9);
const name = (s: string) => s.padEnd(46);
console.log(`Each biome's share of the land, % (seeds ${first} to ${first + count - 1}, maps of ${size} cells a face, ${((performance.now() - started) / 1000).toFixed(0)} s)`);
console.log(name('') + COVERS.map((c) => c.slice(0, 8).padStart(9)).join(''));
console.log(name('the Earth (meadows: with steppe)') + COVERS.map((c) => cell(c === 'steppe' ? null : EARTH_SHARES[c])).join(''));
for (const kind of KINDS) {
  const sum = sums.get(kind);
  if (sum) console.log(name(`${KIND_NAMES[kind]} (${sum.worlds})`) + COVERS.map((_, k) => cell(sum.shares[k]! / sum.worlds)).join(''));
}
