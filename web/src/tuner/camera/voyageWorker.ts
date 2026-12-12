// The wormhole's own thread (voyageRun.ts): it goes on drawing while the page is busy making a world.
import { VoyageRun, type ToVoyage } from './voyageRun.ts';

const run = new VoyageRun((m) => (self as unknown as Worker).postMessage(m));
self.onmessage = (e: MessageEvent<ToVoyage>) => run.take(e.data);
