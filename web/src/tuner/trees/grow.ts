// The forest's trees for the page: grown once each in workers (treeWorker.ts), kept for the visit; in place where there is no worker, or one fails.
import { makeKind, type KindName } from './kinds.ts';
import { makeTree, type Tree, type TreeName } from './make.ts';

const grown = new Map<string, Promise<Tree>>();
/** At most so many grow at once, and no more than a fifth of the computer's threads (some seven seconds of work for all twelve, the broadleaves' leaves most of it), each worker with how many it has to do. */
const HANDS = 4;
const workers: { worker: Worker; left: number }[] = [];
type Waiting = { done: (tree: Tree) => void; make: () => Tree; by: { left: number } };
const waiting = new Map<string, Waiting>();
const given = (key: string, tree: (w: Waiting) => Tree) => {
  const w = waiting.get(key);
  if (!w) return;
  waiting.delete(key);
  w.by.left--;
  w.done(tree(w));
};

/** One of the workers, the one with the least to do; another while there may be more. */
function hand(): { worker: Worker; left: number } {
  const least = [...workers].sort((a, b) => a.left - b.left)[0];
  const most = Math.max(1, Math.min(HANDS, Math.floor((globalThis.navigator?.hardwareConcurrency ?? 5 * HANDS) / 5)));
  if (least && (least.left === 0 || workers.length >= most)) return least;
  const worker = new Worker(new URL('./treeWorker.ts', import.meta.url), { type: 'module' });
  const one = { worker, left: 0 };
  worker.onmessage = ({ data }: MessageEvent<{ key: string; tree: Tree }>) => given(data.key, () => data.tree);
  worker.onerror = () => {
        for (const [key, w] of waiting) if (w.by === one) given(key, () => w.make());
  };
  workers.push(one);
  return one;
}

/** The tree of that name, or one of its variants (make.ts VARIANTS), grown once. */
export const growTree = (name: TreeName, variant = 0): Promise<Tree> => grow(`${name} ${variant}`, { name, variant }, () => makeTree(name, variant));
/** One of the flora's kinds in one of its ages (kinds.ts), grown once. */
export const growKind = (kind: KindName, age: number): Promise<Tree> => grow(`kind ${kind} ${age}`, { kind, variant: age }, () => makeKind(kind, age));

function grow(key: string, ask: { name?: TreeName; kind?: KindName; variant: number }, make: () => Tree): Promise<Tree> {
  let tree = grown.get(key);
  if (tree) return tree;
  tree =
    typeof Worker === 'undefined'
      ? Promise.resolve().then(make)
      : new Promise<Tree>((done) => {
          const by = hand();
          by.left++;
          waiting.set(key, { done, make, by });
          by.worker.postMessage({ key, ...ask });
        });
  grown.set(key, tree);
  return tree;
}
