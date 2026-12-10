// The worker that grows the forest's trees (make.ts: a second or so each, off the page's thread). Asked a tree, it answers with it.
import { makeTree, type TreeName } from './make.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<{ key: string; name: TreeName; variant: number }>) => void) | null; postMessage(message: unknown, transfer: Transferable[]): void };
scope.onmessage = ({ data: { key, name, variant } }) => {
  const tree = makeTree(name, variant);
  scope.postMessage({ key, tree }, [tree.full.buffer, tree.mid.buffer]);
};
