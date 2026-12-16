// The worker that makes a real world's small map for the tree maker (realWorld.ts: some second), off the page's thread. Asked a seed, it answers with its world.
import { realWorld, type RealWorld } from './realWorld.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<number>) => void) | null; postMessage(message: RealWorld): void };
scope.onmessage = ({ data }) => scope.postMessage(realWorld(data));
