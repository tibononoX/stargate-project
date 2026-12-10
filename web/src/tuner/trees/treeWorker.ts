// The worker that grows the forest's trees (make.ts: a second or so each, off the page's thread). Asked a name, it answers with the tree.
import { makeTree, type TreeName } from './make.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<{ name: TreeName }>) => void) | null; postMessage(message: unknown, transfer: Transferable[]): void };
scope.onmessage = ({ data: { name } }) => {
  const tree = makeTree(name);
  scope.postMessage({ name, tree }, [tree.full.buffer, tree.mid.buffer]);
};
