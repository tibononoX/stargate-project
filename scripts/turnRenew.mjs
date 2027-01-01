// A turn that waits takes up its own scripts as they change, in the place it has in line (the owner, 2026-12-29: "laptop's not getting a 2nd job as it should":
// the jobs that waited went by the script they had begun with, for an hour, and each session had to be told to ask again). It is started again, the same words in a
// program of its own, and waits for that one; where the new script falls before it has the place, the old one waits on as it was.
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import path from 'node:path';

/** How often it looks; so long untouched, they are all there (several files are brought over at once), ms. */
const LOOK_MS = 10_000;
const STILL_MS = 8000;
const TOLD = 'STARGATE_RENEWED';

/** What the turns' scripts are, and when the last was written. */
function scripts(at) {
  const files = readdirSync(at).filter((f) => /^(?:turn|laptop)\w*\.mjs$/.test(f)).sort().map((f) => path.join(at, f));
  const sum = createHash('sha1');
  files.forEach((f) => sum.update(readFileSync(f)));
  return { sum: sum.digest('hex'), last: Math.max(...files.map((f) => statSync(f).mtimeMs)) };
}

/** Whether a job has waited already, started again by its newer scripts or given back by the laptop: what is asked of one before it takes its place is not asked of it then, half an hour later. */
export const waited = (env = process.env) => Boolean(env[TOLD] || env.STARGATE_HERE === 'back' || env.STARGATE_LATER);

/** The place it takes over, told by the one that started it: `me` has its number and its hour. Gives whether that one is still there; undefined, it is a turn like any other. */
export function renewed(me, env = process.env) {
  const told = env[TOLD]?.split('|');
  delete env[TOLD];
  if (!told) return undefined;
  [me.id, me.asked] = [told[0], Number(told[1])];
  return () => {
    try {
      return process.kill(Number(told[2]), 0);
    } catch {
      return false;
    }
  };
}

/** Looked at by a turn that waits, `me`, whose ticket is `file`: undefined, it waits on; else how the one that took its place ended. */
export function renews(me, file, { at = import.meta.dirname, look = LOOK_MS, still = STILL_MS } = {}) {
  let had = scripts(at).sum;
  let then = Date.now();
  return async () => {
    if (Date.now() - then < look) return undefined;
    then = Date.now();
    let now;
    try {
      now = scripts(at);
    } catch {
      return undefined; // (One is being written.)
    }
    if (now.sum === had || then - now.last < still) return undefined;
    had = now.sum;
    console.log('[turn] its scripts are newer: it waits on by them, in its place');
    const env = { ...process.env, [TOLD]: `${me.id}|${me.asked}|${process.pid}` };
    const code = await new Promise((done) => {
      const child = spawn(process.execPath, process.argv.slice(1), { stdio: 'inherit', env });
      child.on('error', () => done(1));
      child.on('exit', (c) => done(c ?? 1));
    });
    // (Still this one's: the new one never had it.)
    let mine = false;
    try {
      mine = JSON.parse(readFileSync(file, 'utf8')).pid === process.pid;
    } catch { /* taken, and given back */ }
    if (mine) console.error('[turn] the newer scripts did not take its place: it waits on as it was');
    return mine ? undefined : code;
  };
}
