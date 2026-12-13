// The worker that grows the forest's trees (make.ts: a second or so each, off the page's thread), and the flora's (kinds.ts). Asked a tree, it answers with it.
import { makeKind, type KindName } from './kinds.ts';
import { makeTree, type TreeName } from './make.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<{ key: string; name?: TreeName; kind?: KindName; variant: number }>) => void) | null; postMessage(message: unknown, transfer: Transferable[]): void };
scope.onmessage = ({ data: { key, name, kind, variant } }) => {
  const tree = kind ? makeKind(kind, variant) : makeTree(name ?? 'oak', variant);
  scope.postMessage({ key, tree }, [tree.full.buffer, tree.mid.buffer]);
};
