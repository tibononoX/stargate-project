// The worker that grows the forest's trees (make.ts: a second or so each, off the page's thread), the flora's (kinds.ts) and those grown from a seed
// (species.ts). Asked a tree, it answers with it.
import { makeKind, type KindName } from './kinds.ts';
import { makeTree, type TreeName } from './make.ts';
import { buffersOf, packed, type PackedTree } from './packed.ts';
import { makeGrown, type Grows } from './species.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<{ key: string; name?: TreeName; kind?: KindName; species?: Grows; tree?: number; variant: number; pack?: boolean }>) => void) | null; postMessage(message: unknown, transfer: Transferable[]): void };
scope.onmessage = ({ data: { key, name, kind, species, tree: nth, variant, pack } }) => {
  // (For Play in 3D, packed here: packed.ts.)
  if (pack) {
    const grown = species ? makeGrown(species, nth ?? 0, variant) : { tree: makeKind(kind!, variant), facts: {} as { end?: PackedTree['end']; perch?: PackedTree['perch'] } };
    const { end, perch } = grown.facts, tree: PackedTree = { ...packed(grown.tree), ...(end ? { end } : {}), ...(perch ? { perch } : {}) };
    return scope.postMessage({ key, tree }, buffersOf(tree));
  }
  if (species) {
    const grown = makeGrown(species, nth ?? 0, variant);
    return scope.postMessage({ key, tree: grown }, [grown.tree.full.buffer, grown.tree.mid.buffer]);
  }
  const tree = kind ? makeKind(kind, variant) : makeTree(name ?? 'oak', variant);
  scope.postMessage({ key, tree }, [tree.full.buffer, tree.mid.buffer]);
};
