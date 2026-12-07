// A characters' file read, whole: what reader.ts's worker does.
import { motionOf, type Motion } from './anim/motion.ts';
import { modelOf, type Model } from './rig/model.ts';

export type ReadJob = { kind: 'motion'; file: ArrayBuffer } | { kind: 'model'; file: ArrayBuffer; pictures: readonly (ImageData | null)[] };
/** A file read, and what of it is handed over rather than copied. */
export function readFile(job: ReadJob): { out: Motion | Model; give: ArrayBuffer[] } {
  if (job.kind === 'model') {
    const out = modelOf(job.file, job.pictures);
    return { out, give: [out.corners, out.triangles.buffer as ArrayBuffer] };
  }
  const out = motionOf(job.file);
  return { out, give: [out.numbers, out.last, out.from, out.runs, out.traits, out.means, out.weigh].map((a) => a.buffer as ArrayBuffer) };
}
