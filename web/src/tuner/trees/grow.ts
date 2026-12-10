// The forest's trees for the page: grown once each in a worker (treeWorker.ts), kept for the visit; in place where there is no worker.
import { makeTree, type Tree, type TreeName } from './make.ts';

const grown = new Map<string, Promise<Tree>>();
let worker: Worker | null = null;
const waiting = new Map<string, (tree: Tree) => void>();

/** The tree of that name, or one of its variants (make.ts VARIANTS), grown once. */
export function growTree(name: TreeName, variant = 0): Promise<Tree> {
  const key = `${name} ${variant}`;
  let tree = grown.get(key);
  if (tree) return tree;
  tree =
    typeof Worker === 'undefined'
      ? Promise.resolve().then(() => makeTree(name, variant))
      : new Promise<Tree>((done) => {
          if (!worker) {
            worker = new Worker(new URL('./treeWorker.ts', import.meta.url), { type: 'module' });
            worker.onmessage = ({ data }: MessageEvent<{ key: string; tree: Tree }>) => {
              waiting.get(data.key)?.(data.tree);
              waiting.delete(data.key);
            };
          }
          waiting.set(key, done);
          worker.postMessage({ key, name, variant });
        });
  grown.set(key, tree);
  return tree;
}
