// The threads a turn may take, followed as the others come and go (the owner, 2026-12-29: "jobs running alone [...] stay stuck to their initial allocation while they actually
// could use more"; each was told four as it began: of 900 turns, tests alone left the processor at 44 %, a build at 52, the middle ones). How many is written beside the
// turns, `<id>.share`; its helper (scripts/turnCap.ps1) hands out so many of a counter that cargo takes a place of for each compiler and gives back, so a build under way takes
// more within seconds. It gives none back while it has crates to compile: what it runs beyond its share then goes after the others (`StepBack` there). A program of tests reads it as it starts (rust/tools/steady.cjs). A timing has none of it.
import { rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { MODES } from './turnLoad.mjs';

/** What each has at least, and is told where nothing follows it: a crate's own compiler, a test that shares out its work and the game itself take more. */
export const THREADS = 4;
/** Two of them are left to Windows and the owner's programs, where the mode leaves none. */
const LEFT = 2;
/** Tests at once at most: each may open a world of its own. */
const TESTS = 8;
/** Under so much memory free, GB, nobody takes more than the least: each compiler has a gigabyte or two. */
const FREE_GB = 12;

/** The threads each of `jobs` turns may take, by the owner's mode. */
export function shares(jobs, mode, free = os.freemem() / 2 ** 30, threads = os.cpus().length) {
  const cap = MODES[mode]?.cap ?? 0;
  const all = cap ? Math.round((threads * cap) / 100) : threads - LEFT;
  return free < FREE_GB ? THREADS : Math.max(THREADS, Math.floor(all / Math.max(jobs, 1)));
}

/** Keeps the turn `id`'s share true: `look` each beat, `running` those at work here now, `end` once it is over. What the command is to have in its environment: `env`, `held` whether its helper hands them out. */
export function follows(dir, id, running, mode) {
  const file = path.join(dir, `${id}.share`);
  let told;
  const look = () => {
    const n = shares(running().filter((t) => t.started && !t.away).length, mode());
    if (n === told) return;
    try {
      writeFileSync(file, String(n));
      told = n;
    } catch { /* Read at that moment: at the next beat. */ }
  };
  look();
  const env = (held, own = process.env) => ({
    CARGO_BUILD_JOBS: own.CARGO_BUILD_JOBS ?? String(THREADS),
    RUST_TEST_THREADS: own.RUST_TEST_THREADS ?? String(THREADS),
    VITEST_MAX_WORKERS: own.VITEST_MAX_WORKERS ?? String(Math.min(told ?? THREADS, TESTS)),
    ...(held && own.CARGO_BUILD_JOBS === undefined && { CARGO_MAKEFLAGS: `-j --jobserver-auth=${counter(id)}` }),
    ...(own.RUST_TEST_THREADS === undefined && { STARGATE_SHARE: file }),
  });
  return { look, env, file, end: () => rmSync(file, { force: true }) };
}
/** The name Windows has the counter by. */
export const counter = (id) => `stargate-turn-${id}`;
/** Left to no turn by another that it is started from. */
export const NEVER = ['CARGO_MAKEFLAGS', 'STARGATE_SHARE'];
