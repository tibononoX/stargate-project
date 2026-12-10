// The forest's trees for the page: grown once each in a worker (treeWorker.ts), kept for the visit; in place where there is no worker.
import { makeTree, type Tree, type TreeName } from './make.ts';

const grown = new Map<TreeName, Promise<Tree>>();
let worker: Worker | null = null;
const waiting = new Map<TreeName, (tree: Tree) => void>();

/** The tree of that name, grown once. */
export function growTree(name: TreeName): Promise<Tree> {
  let tree = grown.get(name);
  if (tree) return tree;
  tree =
    typeof Worker === 'undefined'
      ? Promise.resolve().then(() => makeTree(name))
      : new Promise<Tree>((done) => {
          if (!worker) {
            worker = new Worker(new URL('./treeWorker.ts', import.meta.url), { type: 'module' });
            worker.onmessage = ({ data }: MessageEvent<{ name: TreeName; tree: Tree }>) => {
              waiting.get(data.name)?.(data.tree);
              waiting.delete(data.name);
            };
          }
          waiting.set(name, done);
          worker.postMessage({ name });
        });
  grown.set(name, tree);
  return tree;
}
