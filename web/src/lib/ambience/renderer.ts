// Who runs the soundscape's render jobs (render.ts): a worker, off the page's thread (a thunder is up to 170 ms of
// work: on the page's thread the picture froze that long), started when there is work, ended after a minute without;
// where there is none (the tests, an old browser, a worker that fails), in place, at once.
import { runJob, type Job, type Rendered } from './render.ts';

export interface Renderer {
  /** Runs a job; `done` gets what it makes (at once in place, later from the worker). */
  run(job: Job, done: (out: Rendered) => void): void;
  /** What it has done so far (the performance log). */
  readonly work?: RenderWork;
}
/** Jobs run, the time they took (ms), how many of them on the page's own thread. */
export type RenderWork = { jobs: number; ms: number; onPage: number };

export const inPlace: Renderer = { run: (job, done) => done(runJob(job)) };

/** What the renderer asks of a worker (the browser's, or the tests' own). */
export type JobWorker = Pick<Worker, 'postMessage' | 'terminate'> & { onmessage: ((e: MessageEvent) => void) | null; onerror: ((e: ErrorEvent) => void) | null };

/** How long the worker waits for more work before it is ended (ms): its memory given back. */
export const WORKER_IDLE = 60_000;

export class WorkerRenderer implements Renderer {
  readonly work: RenderWork = { jobs: 0, ms: 0, onPage: 0 };
  private worker: JobWorker | null = null;
  private failed = false;
  private next = 1;
  private readonly waiting = new Map<number, { job: Job; done: (out: Rendered) => void }>();
  private idle: ReturnType<typeof setTimeout> | null = null;

  constructor(private readonly make: () => JobWorker) {}

  run(job: Job, done: (out: Rendered) => void) {
    if (!this.worker && !this.failed) this.start();
    if (!this.worker) return this.here(job, done);
    if (this.idle) clearTimeout(this.idle);
    this.idle = null;
    const id = this.next++;
    this.waiting.set(id, { job, done });
    this.worker.postMessage({ id, job });
  }

  private start() {
    try {
      const worker = this.make();
      worker.onmessage = (e: MessageEvent<{ id: number; out: Rendered; ms: number }>) => {
        this.work.jobs++;
        this.work.ms += e.data.ms;
        const asked = this.waiting.get(e.data.id);
        this.waiting.delete(e.data.id);
        if (this.waiting.size === 0) this.idle = setTimeout(() => this.end(), WORKER_IDLE);
        asked?.done(e.data.out);
      };
      worker.onerror = () => this.fail();
      this.worker = worker;
    } catch {
      this.fail();
    }
  }

  private end() {
    this.worker?.terminate();
    this.worker = null;
    this.idle = null;
  }

  /** The worker can't run here: what it was asked, and all that follows, in place. */
  private fail() {
    this.failed = true;
    this.end();
    const left = [...this.waiting.values()];
    this.waiting.clear();
    for (const { job, done } of left) this.here(job, done);
  }

  private here(job: Job, done: (out: Rendered) => void) {
    const start = performance.now();
    const out = runJob(job);
    this.work.jobs++;
    this.work.onPage++;
    this.work.ms += performance.now() - start;
    done(out);
  }
}

/** The page's renderer: the worker where the browser has them. */
export const pageRenderer = (): Renderer => (typeof Worker === 'undefined' ? inPlace : new WorkerRenderer(() => new Worker(new URL('./renderWorker.ts', import.meta.url), { type: 'module' })));
