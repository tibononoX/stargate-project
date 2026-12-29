// What a turn runs, held to its share of the processor and stopped where it hangs: scripts/turnCap.ps1, started beside it, which Windows alone can do.
import { spawn } from 'node:child_process';
import { existsSync, readFileSync, rmSync } from 'node:fs';
import path from 'node:path';
import { MODES } from './turnLoad.mjs';
import { counter } from './turnShare.mjs';
import { long, timeTold } from './turnTold.mjs';

/** What a turn runs is stopped, and its session told, where nothing of it used the processor for so long: a timing hung thirteen minutes on 2026-12-24, with all
 *  the others waiting (the owner: "Prevent sessions from having hanging stuff like this"). */
const STILL_MS = Number(process.env.STARGATE_STILL ?? 3 * 60_000);
/** And where it goes on past four times what its session told, but fifteen minutes at least, thirty where nothing was told: of the 996 turns until then, none did. */
export const longest = (purpose, tested = 0) => {
  const told = timeTold(purpose);
  // (Twice what its tests take: two of those stopped so were told four and seven minutes, and were doing their tests.)
  return Math.max(told ? Math.max(4 * told, 15 * 60_000) : 30 * 60_000, 2 * tested);
};
/** Why the helper stopped what this turn ran, in words for its session; undefined, it did not. */
export function stopped(dir, purpose, tested) {
  const file = path.join(dir, `${process.pid}.stopped`);
  if (!existsSync(file)) return undefined;
  const why = readFileSync(file, 'utf8');
  rmSync(file, { force: true });
  const what = why === 'still' ? `it hung: nothing of it used the processor for ${long(STILL_MS)}` : `it still ran after ${long(longest(purpose, tested))}, far past the time told`;
  return `[turn] STOPPED: ${what}, with the others waiting. Find out why before you ask again, never the same command as it is: give the part that waits a time limit of its own, or tell a truer time.`;
}

/** Has this program, and all that it starts, the open copies `kept` too, held to the mode's share of the processor (scripts/turnCap.ps1). Without it the turn goes on, not held. Whether it is; with `share`, a file, its helper hands out so many places to compile as are told there. */
export async function holds(dir, timing, { kept = [], ticket = '', purpose, tested, share } = {}) {
  if (process.platform !== 'win32') return false;
  // (Nor is one left that was written as the turn was ending already, with nothing more to run: another program is given its number one day, and would read there that it hung.)
  const none = () => rmSync(path.join(dir, `${process.pid}.stopped`), { force: true });
  none();
  process.on('exit', none);
  // (By `start`, on its own: it outlives the turn by a moment, to let go of what does too, where Node ends what it started itself.)
  const child = spawn('cmd', ['/d', '/c', 'start', '/b', 'powershell', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(import.meta.dirname, 'turnCap.ps1'), '-Of', String(process.pid), '-Dir', dir, '-Slow', String(MODES.slow.cap), '-Normal', String(timing ? 0 : MODES.normal.cap), '-Full', String(MODES.full.cap), ...(process.env.STARGATE_TURNS ? [] : ['-Server']), ...(kept.length ? ['-Also', kept.join(',')] : ['-Ticket', ticket, '-Still', String(Math.ceil(STILL_MS / 1000)), '-Long', String(Math.ceil(longest(purpose, tested) / 1000)), ...(share ? ['-Share', share, '-Jobs', counter(ticket)] : [])])], { stdio: ['ignore', 'pipe', 'ignore'], windowsHide: true });
  const held = await new Promise((done) => {
    child.on('error', () => done(false));
    child.stdout.once('end', () => done(false));
    child.stdout.once('data', () => done(true));
    setTimeout(() => done(false), 10_000).unref(); // Not an animation: a script's own wait.
  });
  child.stdout.destroy();
  child.unref();
  if (!held) console.log("[turn] could not be held under the share of the processor that the owner picked: it goes on without");
  return held;
}
