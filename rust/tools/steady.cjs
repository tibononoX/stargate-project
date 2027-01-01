// Starts a program cargo built under a name that stays (.cargo/config.toml, `runner`: cargo test and cargo run give it every program they start).
//
// A test program is named by cargo with a hash, world-3f9c0a1b2c3d4e5f.exe, another in each build folder and after many a change; and NVIDIA's driver keeps the
// shaders it compiled apart for each program's file name: 16 to 19 GB a day went to them on the owner's disk (2026-12-24, docs/recipes/every-build-tried.md,
// "Its caches"). So a test is started as test-<its crate>-<its name>.exe, the same file under a second name (a hard link: no copy, no place on the disk), in a
// folder of its own beside it, steady\<its name with its hash>, so that no two programs meet on one name. Any other program is started as it is.
// Its .pdb goes with it, under the name it has: the program looks for it by that beside itself, and without it knows no function's name (desk's memory tests
// passed from 2026-12-24 to 2026-12-31 whatever asked for memory, as they tell who asks by the names).
// (The name begins with neither desk nor ascended: the sessions' turns take those for open copies of the game.)
'use strict';
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

/** The path to start `program` by: its steady name, made if it is not there or leads to an older build; itself where it is no test of cargo's or no link can be made. */
function steady(program, crate = process.env.CARGO_PKG_NAME) {
  const [, name] = /^(.+)-[0-9a-f]{16}\.exe$/i.exec(path.basename(program)) ?? [];
  if (!name || path.basename(path.dirname(program)) !== 'deps') return program;
  const as = `test-${!crate || crate === name ? name : `${crate}-${name}`}.exe`;
  const kept = path.join(path.dirname(program), 'steady', path.basename(program, path.extname(program)));
  const same = (link, of = program) => {
    const [a, b] = [of, link].map((p) => fs.statSync(p, { bigint: true, throwIfNoEntry: false }));
    return b !== undefined && a.ino === b.ino && a.dev === b.dev;
  };
  const names = program.replace(/\.exe$/i, '.pdb');
  const named = (folder) => {
    const link = path.join(folder, path.basename(names));
    if (!fs.existsSync(names) || same(link, names)) return;
    fs.rmSync(link, { force: true });
    fs.linkSync(names, link);
  };
  // (The last build's still runs, so its name cannot be had: another folder, the name the same.)
  for (const folder of [kept, `${kept}-${process.pid}`]) {
    const link = path.join(folder, as);
    try {
      fs.mkdirSync(folder, { recursive: true });
      named(folder);
      if (same(link)) return link;
      fs.rmSync(link, { force: true });
      fs.linkSync(program, link);
      if (folder === kept) tidy(kept);
      return link;
    } catch {
      // (Two runs begun at once: the other made it meanwhile.)
      if (same(link)) return link;
    }
  }
  return program;
}

/** The folders made while an older build still ran, taken away once it runs no more. */
function tidy(kept) {
  for (const other of fs.readdirSync(path.dirname(kept))) {
    if (!other.startsWith(`${path.basename(kept)}-`)) continue;
    try {
      fs.rmSync(path.join(path.dirname(kept), other), { recursive: true, force: true });
    } catch { /* It runs still. */ }
  }
}

/** Crates whose tests draw: more than four worlds at once fill the graphics card. */
const DRAW = ['ascended', 'desk', 'draw'];
/** So many tests at once as the turn may take threads now (scripts/turnShare.mjs), eight at most, where it was told the usual four and no other number. */
function threads(env, crate = env.CARGO_PKG_NAME) {
  if (!env.STARGATE_SHARE || env.RUST_TEST_THREADS !== '4' || DRAW.includes(crate)) return env;
  let n = 0;
  try { n = Number(fs.readFileSync(env.STARGATE_SHARE, 'utf8')); } catch { /* None told: as it was. */ }
  return n > 4 ? { ...env, RUST_TEST_THREADS: String(Math.min(n, 8)) } : env;
}

/** The program started with its arguments, in this one's place: its windows, its words, its Ctrl+C and its exit code are its own. */
function run([program, ...args]) {
  // (Ctrl+C reaches both: the program says how it ends, this one waits for it.)
  for (const s of ['SIGINT', 'SIGBREAK']) process.on(s, () => {});
  const child = spawn(steady(path.resolve(program)), args, { stdio: 'inherit', env: threads(process.env) });
  child.on('error', (e) => {
    console.error(`${program} did not start: ${e.message}`);
    process.exitCode = 101;
  });
  child.on('exit', (code) => (process.exitCode = code ?? 1));
}

module.exports = { steady, threads, run };
