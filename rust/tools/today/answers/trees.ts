// A world's own plants as its rules read them: the covers of a small map of it, where each kind of tree grows, the species that fills it, its forms, the bulges of
// its ground. Many more worlds than the kept eight, half of which have no tree. `trees.jsonl`.
import { seededPlanet, starSystem } from '@stargate/shared';
import { bulgeNumbers, bulgesFor } from '../../../../web/src/tuner/camera/bulges.ts';
import { COVERS } from '../../../../web/src/tuner/camera/cover.ts';
import { coversOf } from '../../../../web/src/tuner/camera/coverMap.ts';
import { formsOf } from '../../../../web/src/tuner/camera/forms.ts';
import { globeMap } from '../../../../web/src/tuner/camera/globeMap.ts';
import { rolesOf, treesOf } from '../../../../web/src/tuner/camera/worldTrees.ts';
import type { Species } from '../../../../web/src/tuner/trees/species.ts';
import { STORED } from './facts.ts';
import type { Out } from './out.ts';

/** Enough for a world's climates. */
const SIZE = 24;

export function trees(out: Out, many: number): void {
  const put = out.lines('trees');
  // (Each species whole, all its numbers: what its trees are grown, meshed and coloured by. `species.jsonl`.)
  whole = out.lines('species');
  const grown = Array.from({ length: 10 * many }, (_, k) => k + 1).filter((s) => starSystem(seededPlanet(s), s).planet.life === 'complex').slice(0, many);
  for (const seed of new Set([...STORED, ...grown])) put(treesIn(seed));
}

let whole: (line: unknown) => void = () => {};

function treesIn(seed: number) {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const body = system.planet;
  const map = globeMap(env, seed, body, system.star.age, SIZE);
  const { bits, tall } = formsOf(seed, body.gravity);
  const told = { seed, size: SIZE, forms: bits, tall, bulges: bulgeNumbers(bulgesFor(seed)), covers: Array.from(coversOf(map), (c) => COVERS[c] ?? null) };
  if (map.kit.noPlants > 0.5) return { ...told, none: true };
  const t = treesOf(map, bits, seed, env, system, body);
  for (const [kind, species] of Object.entries(t.species)) whole({ world: seed, kind, species });
  return {
    ...told, world: t.world, roles: rolesOf(map, bits), species: Object.entries(t.species).map(([kind, s]) => [kind, speciesTold(s)]),
    shares: t.shares, reach: t.reach, foot: t.foot, ancient: t.ancient, dead: t.dead,
  };
}
const speciesTold = ({ seed, ways, genes: { tall, wide, foot, stems, flat, bottle, stilts, planks }, form, habit, mark, colours: { guise, shade }, matter: { leaf, bark } }: Species) => ({
  seed, ways, genes: { tall, wide, foot, stems, flat, bottle, stilts, planks }, form, habit, mark, guise, shade,
  leaf: leaf.needles ? 'needles' : leaf.leaflets ? 'leaflets' : leaf.lobes ? 'lobes' : 'whole', bark: bark.kind, red: bark.col[0],
});
