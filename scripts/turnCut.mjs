// What a power cut leaves of the line (the owner, 2027-01-01, after one at 17:32: "let sessions continue where they where before the cut"). A turn's ticket is written again every few seconds, and Windows
// keeps what was just written in memory for a while: 14 of the 15 that waited were left full of zeros, and with them the places the jobs had. So each job's place is written once more as it is taken, apart
// and onto the disk itself (`<id>.asked`); asked for again after the computer has started anew, the job has it back. One ended by its session, or that fell by itself, has not.
import { readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';

/** How long after the computer's start its jobs may ask for their places again; the same for one left behind by a job that was ended from outside. */
export const BACK_MS = 3 * 3600_000;
const file = (dir, id) => path.join(dir, `${id}.asked`);

/** The place a job has just taken, kept through a cut. */
export function keepsPlace(dir, { id, who, root, kind, timing, what, asked }) {
  writeFileSync(file(dir, id), JSON.stringify({ id, who, root, kind, timing, what, asked }), { flush: true });
}
/** Its job is over, or has gone. */
export const freesPlace = (dir, id) => rmSync(file(dir, id), { force: true });

/** Gives `me` the place a job of its session had before the cut: the same command's, else the oldest of the same kind in the same checkout. Whether there was one. `began`, when the computer was started. */
export function backAfterCut(dir, me, now, began = now - os.uptime() * 1000) {
  const all = readdirSync(dir).filter((f) => f.endsWith('.asked')).flatMap((f) => {
    try {
      const a = JSON.parse(readFileSync(path.join(dir, f), 'utf8'));
      if (now - Math.max(a.asked, a.asked < began ? began : 0) < BACK_MS) return [a];
      // (One that waits still for hours has its ticket: only its place after a cut is given up.)
      rmSync(path.join(dir, f), { force: true });
    } catch { /* being written, or taken by another */ }
    return [];
  });
  const mine = all.filter((a) => a.asked < began && a.who === me.who && a.root === me.root && Boolean(a.timing) === Boolean(me.timing) && (a.what === me.what || a.kind === me.kind));
  mine.sort((a, b) => (b.what === me.what) - (a.what === me.what) || a.asked - b.asked);
  for (const a of mine) {
    try {
      rmSync(file(dir, a.id)); // (Whoever takes it away has it: two may ask at once.)
    } catch {
      continue;
    }
    [me.id, me.asked] = [a.id, a.asked];
    return true;
  }
  return false;
}
