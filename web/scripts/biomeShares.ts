// Each biome's share of the land by kind of world, over many seeds' maps, beside the Earth's (docs/biomes-plan/05, phase 0; the terrain rules'
// 5.2): what Play in 3D paints near one, by src/tuner/camera/coverMap.ts. On the mean world of each kind: each world counts once. From web/:
// npx tsx scripts/biomeShares.ts [first seed: 1] [how many: 100] [cells a face: 96]   (some 2 s a world at 96 cells, 0.2 at 32)
import { seededPlanet, starSystem } from '@stargate/shared';
import { COVERS, coverShares, EARTH_SHARES, KIND_NAMES, KINDS, kindOf, type WorldKind } from '../src/tuner/camera/coverMap.ts';
import { PLANT_COVERS } from '../src/tuner/camera/cover.ts';
import { globeSteps } from '../src/tuner/camera/globeMap.ts';
import { kitOf } from '../src/tuner/camera/kit.ts';

const [first, count, size] = [Number(process.argv[2] ?? 1), Number(process.argv[3] ?? 100), Number(process.argv[4] ?? 96)];
const sums = new Map<WorldKind, { worlds: number; shares: Float64Array }>();
// (What a world's kit forbids, phase 1: a plant where none grows, ice without water but a Mars's caps, a bare ground on another kind of world.)
const faults: string[] = [];
const at = (name: string) => COVERS.indexOf(name as never);
const started = performance.now();
for (let seed = first; seed < first + count; seed++) {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const { map } = globeSteps(env, seed, system.planet, system.star.age, size);
  const kind = kindOf(env, system.planet);
  const sum = sums.get(kind) ?? { worlds: 0, shares: new Float64Array(COVERS.length) };
  const shares = coverShares(map);
  shares.forEach((v, k) => (sum.shares[k] = sum.shares[k]! + v));
  const kit = kitOf(env, system.planet);
  const plants = PLANT_COVERS.reduce((s, p) => s + shares[at(p)]!, 0);
  if (!kit.plants && plants > 0) faults.push(`${seed}: plants ${(plants * 100).toFixed(2)} % without any`);
  if (!kit.water && shares[at('ice')]! > (kind === 'mars' ? 0.05 : 0)) faults.push(`${seed}: ice ${(shares[at('ice')]! * 100).toFixed(2)} % without water`);
  if (kit.water && shares[at('high ground')]! + shares[at('lava plain')]! + shares[at('dried sea bed')]! > 0) faults.push(`${seed}: a dry world's grounds on one with water`);
  if (kit.plants && shares[at('badlands')]! + shares[at('frost-broken stone')]! > 0) faults.push(`${seed}: badlands or frost-broken stone where plants grow`);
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
console.log(faults.length ? `What its kit forbids, ${faults.length}:\n${faults.join('\n')}` : 'What its kit forbids: none (no plant without plants, no ice without water but a Mars\u2019s caps, each bare ground on its own kind of world)');
