// Today's trees as they are grown: a species' skeleton at an age, by its own number, as `makeGrown` grows it (species.ts) before it is meshed. Read from the
// species written whole (`species.jsonl`), so that each is grown from the very numbers the Rust side is held to. `grown.jsonl`: what a skeleton tells of itself,
// the sums of its joints and sixteen of them whole; too many joints to write each.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { agedBy } from '../../../../web/src/tuner/trees/ageing.ts';
import { faults, grow, stream, type Genes, type Skeleton } from '../../../../web/src/tuner/trees/growth.ts';
import { growForked, growPlume, plumeFaults } from '../../../../web/src/tuner/trees/plume.ts';
import { genesAt, spireAt, spireGenes, type Species } from '../../../../web/src/tuner/trees/species.ts';
import { growSpire, spireFaults } from '../../../../web/src/tuner/trees/spire.ts';
import { tuftAt } from '../../../../web/src/tuner/trees/tufts.ts';
import type { Out } from './out.ts';

const AGE_NAMES = ['Young', 'Half', 'Grown', 'Old', 'Ancient', 'Dead', 'Relic'];
const TRIES = 6;

/** `makeGrown`, as far as its skeleton (species.ts: said again here, its mesh left out). */
function skeleton(species: Species, tree: number, age: number): { t: Skeleton; tries: number } {
  const { build } = species, tuft = build.as === 'plume' ? tuftAt(species.genes, species.matter.frond!, build.plume, build.forked, age) : null;
  const at = tuft ? tuft.genes : build.as === 'spire' ? spireGenes(species.genes, age, species.young, species.most) : genesAt(species.genes, age, species.young, species.most);
  const spire = build.as === 'spire' ? spireAt(build.spire, age) : null;
  let best: Skeleton | null = null;
  let tries = 0;
  while (tries < TRIES) {
    const seed = Math.imul(species.seed, 7919) + tree * 101 + tries * 100003;
    const r = stream(seed, 31);
    const bell = () => (r() + r() + r()) / 1.5 - 1;
    const v = bell();
    const g: Genes = tree === 0 && tries === 0 ? at : { ...at, tall: at.tall * Math.exp(0.15 * v), wide: at.wide * Math.exp(-0.06 * v + 0.16 * bell()), foot: at.foot * Math.exp(0.2 * v + 0.08 * bell()), base: at.base * Math.exp(0.15 * bell()), lop: at.lop * (0.4 + 1.5 * r()), crook: at.crook * (0.4 + 1.3 * r()) };
    const t = tuft ? (build.as === 'plume' && build.forked.forks ? growForked(seed, g, tuft.forked) : growPlume(seed, g, tuft.plume)) : spire ? growSpire(seed, g, spire) : grow(seed, g);
    tries++;
    const bad = (tuft ? plumeFaults : spire ? spireFaults : faults)(t, g);
    if (!best || !bad.length) best = t;
    if (!bad.length) break;
  }
  return { t: agedBy(best!, age, species.seed * 31 + tree), tries };
}

function told(t: Skeleton) {
  const { joints, ...rest } = t, n = joints.length;
  const sum = (f: (j: Skeleton['joints'][number]) => number) => joints.reduce((s, j) => s + f(j), 0);
  const sums = [sum((j) => j.p[0]), sum((j) => j.p[1]), sum((j) => j.p[2]), sum((j) => j.r), sum((j) => j.parent), sum((j) => j.main), sum((j) => j.order), sum((j) => j.far), sum((j) => Number(!!j.bare)), sum((j) => Number(!!j.broke)), sum((j) => j.head ?? 0), sum((j) => j.sides.length)];
  const some = Array.from({ length: 16 }, (_, k) => Math.floor((k * (n - 1)) / 15)).map((i) => ({ i, bare: false, broke: false, head: 0, ...joints[i]! }));
  return { ...rest, n, sums, some };
}

export function grown(out: Out, folder: string): void {
  const put = out.lines('grown');
  const all = readFileSync(join(folder, 'species.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l) as { world: number; kind: string; species: Species });
  all.forEach(({ world, kind, species }, nth) => {
    // (Each as it is described, grown; one in eight at every age, another tree of it, and a third where age breaks it.)
    const which: [number, number][] = [[2, 0]];
    if (nth % 8 === 0) for (let age = 0; age < 7; age++) which.push([age, 1], ...(age >= 4 ? ([[age, 2]] as [number, number][]) : []));
    for (const [age, tree] of which) {
      const { t, tries } = skeleton(species, tree, age);
      put({ world, kind, age: AGE_NAMES[age], tree, tries, ...told(t) });
    }
  });
}
