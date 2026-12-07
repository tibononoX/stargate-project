// A characters' file read, whole: what reader.ts's worker does.
import { motionOf, type Motion } from './anim/motion.ts';
import { unpacked } from './pack.ts';
import { readModel, type Model } from './rig/model.ts';

export type ReadJob = { kind: 'motion' | 'model'; file: ArrayBuffer };
/** A file read, and what of it is handed over rather than copied. */
export async function readFile(job: ReadJob): Promise<{ out: Motion | Model; give: ArrayBuffer[] }> {
  if (job.kind === 'model') {
    const out = await readModel(job.file);
    return { out, give: [out.corners, out.triangles.buffer as ArrayBuffer] };
  }
  const out = motionOf(await unpacked(job.file));
  return { out, give: [out.numbers, out.last, out.from, out.runs, out.traits, out.means, out.weigh].map((a) => a.buffer as ArrayBuffer) };
}
