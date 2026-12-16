// The worker of the tree maker's lands, off the page's thread: asked a seed, it answers with its world (realWorld.ts: some second); asked a patch of forest, with where its trees
// stand (patch.ts, today's rule; stands.ts, the new one). Each reads the game's own lands (camera/), which a page of its own would set up for its own address.
import { patchOf, type PatchAsk, type Stands } from './patch.ts';
import { realWorld, type RealWorld } from './realWorld.ts';
import { standsOf } from './stands.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<number | PatchAsk>) => void) | null; postMessage(message: RealWorld | Stands[]): void };
scope.onmessage = ({ data }) => scope.postMessage(typeof data === 'number' ? realWorld(data) : data.rule === 'new' ? standsOf(data) : patchOf(data));
