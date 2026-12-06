// The worker that makes the soundscape's buffers (render.ts), one job at a time, off the page's thread: renderer.ts
// starts it when there is work and ends it when there has been none for a while.
import { runJob, type Job } from './render.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<{ id: number; job: Job }>) => void) | null; postMessage(message: unknown, transfer: Transferable[]): void };
scope.onmessage = ({ data: { id, job } }) => {
  const start = performance.now();
  const out = runJob(job);
  const ms = performance.now() - start;
  // Handed over, not copied.
  scope.postMessage({ id, out, ms }, [...out.channels, ...(out.roll ?? []), ...(out.envelope ? [out.envelope] : [])].map((c) => c.buffer as ArrayBuffer));
};
