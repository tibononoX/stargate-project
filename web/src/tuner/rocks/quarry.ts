// A world's rocks for the page: made once in a worker (rockWorker.ts) when they are asked for, with their grain; in place where there is no worker, or it fails.
import type { Rock } from '@stargate/shared';
import { grainBlocks } from './grain.ts';
import { rocksOf, type Quarried } from './make.ts';

export type Quarry = Quarried & { grain: ReturnType<typeof grainBlocks> };
/** The rocks of a world: its bedrock, its seed; `tint`: the number its corners are told by (camera/things.ts). */
export function quarry(rock: Rock, seed: number, tint: number): Promise<Quarry> {
  const here = (): Quarry => ({ ...rocksOf(rock, seed, tint), grain: grainBlocks() });
  if (typeof Worker === 'undefined') return Promise.resolve().then(here);
  return new Promise<Quarry>((done) => {
    const worker = new Worker(new URL('./rockWorker.ts', import.meta.url), { type: 'module' });
    const end = (made: Quarry) => {
      worker.terminate();
      done(made);
    };
    worker.onmessage = ({ data }: MessageEvent<Quarry>) => end(data);
    worker.onerror = () => end(here());
    worker.postMessage({ rock, seed, tint });
  });
}
