// The characters' files (their models, how people move) read in a worker: on the page's thread each took some 60 ms, a
// frame or several lost as the game loads. Where there is no worker, in place. The worker ends once it has had nothing
// to read for a while.
import type { Motion } from './anim/motion.ts';
import { readFile, type ReadJob } from './readFile.ts';
import type { Model } from './rig/model.ts';

const IDLE = 5000;
let worker: Worker | null = null;
let ends = 0;
let jobs = 0;
const waiting = new Map<number, { ok: (out: Motion | Model) => void; no: (e: Error) => void }>();
function ask(job: ReadJob): Promise<Motion | Model> {
  if (typeof Worker === 'undefined') return Promise.resolve(readFile(job).out);
  if (!worker) {
    worker = new Worker(new URL('./readerWorker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = ({ data }: MessageEvent<{ id: number; out?: Motion | Model; error?: string }>) => {
      const w = waiting.get(data.id);
      waiting.delete(data.id);
      if (data.out) w?.ok(data.out);
      else w?.no(new Error(data.error));
      if (!waiting.size) ends = window.setTimeout(end, IDLE);
    };
    // (It did not start: each is asked for again later, models.ts.)
    worker.onerror = () => {
      for (const w of waiting.values()) w.no(new Error("The characters' reader did not start"));
      waiting.clear();
      end();
    };
  }
  window.clearTimeout(ends);
  const id = ++jobs;
  return new Promise((ok, no) => {
    waiting.set(id, { ok, no });
    worker!.postMessage({ id, job }, [job.file]);
  });
}
function end() {
  worker?.terminate();
  worker = null;
}

export const reader = {
  motion: (file: ArrayBuffer) => ask({ kind: 'motion', file }) as Promise<Motion>,
  model: (file: ArrayBuffer, pictures: readonly (ImageData | null)[]) => ask({ kind: 'model', file, pictures }) as Promise<Model>,
};
