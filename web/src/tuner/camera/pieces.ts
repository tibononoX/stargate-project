// Which pieces of the trial's land the eye can see, or soon will: all round, as it may turn. The nearest first. Pure.
import { PIECE } from './land.ts';

/** How far the land goes round whom, m: the middles of its pieces within it (detail.ts `near`). */
export function heldTo(who: { x: number; z: number }, FAR = 270): [number, number][] {
  const out: [number, number, number][] = [];
  for (let px = Math.floor((who.x - FAR) / PIECE); px <= (who.x + FAR) / PIECE; px++)
    for (let pz = Math.floor((who.z - FAR) / PIECE); pz <= (who.z + FAR) / PIECE; pz++) {
      const near = Math.hypot((px + 0.5) * PIECE - who.x, (pz + 0.5) * PIECE - who.z);
      if (near < FAR) out.push([px, pz, near]);
    }
  return out.sort((a, b) => a[2] - b[2]).map(([px, pz]) => [px, pz]);
}
