// Whether a job's Rust code compiles, looked at while the job waits in line (the owner, 2026-12-25, of slips told as "a small slip of mine": "that happens a lot
// throughout all sessions, how can we mitigate that"; "Build it"). In the 48 hours before, 214 turns of 1969 failed, 136 of them within a minute, after 20 hours in
// line in all. scripts/turn.mjs starts this program beside a job that waits: it only looks (`cargo check`), makes nothing, one at a time for all the sessions, on
// few threads, after everything else on the computer, and never beside a timing or the owner's game.
import { spawn, spawnSync, execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

/** By the mode the owner picked: under Slower, as little as can be. */
const THREADS = { slow: 1 };
const OTHERWISE = 3;
/** How often it looks whether it is to give way; how long the files must have been left alone before it looks again at code that was being written. */
const LOOK_MS = 1000;
const QUIET_MS = 30_000;
/** Written on at each look, the session is still at it: nothing is said. */
const LOOKS = 3;
/** Past this it hangs, or waits for something: nothing is said. */
const LONG_MS = 8 * 60_000;
const wait = (ms) => new Promise((r) => setTimeout(r, ms)); // Not an animation: a script's own wait.

/** A shell's script as it will run: of a `case` on one of its arguments, the part asked for; and a command kept under a name (`R="node .../rustTests.mjs"`, then `$R desk:sea`) where it is called. (2026-12-29: a hand-over's tests
 *  in seven parts, one script for all, were neither foretold rightly nor sent to the laptop.) What it is given (`"$@"`, `$1`) is put in its place, but in one with parts or arguments moved of its own. (2027-01-01: four jobs
 *  of tests whose script hands on what it is told.) */
export function told(text, args = []) {
  let out = text.replace(/\bcase\s+"?\$(\d)"?\s+in\b([\s\S]*?)\besac\b/g, (whole, n, arms) => {
    const arg = args[n - 1];
    const all = [...arms.matchAll(/(?:^|;;)\s*\(?([^()\n;]+)\)([\s\S]*?)(?=;;|$)/g)];
    const hit = arg !== undefined && all.find(([, names]) => names.split('|').some((x) => ['*', arg].includes(x.trim().replace(/^["']|["']$/g, ''))));
    return hit ? hit[2] : whole;
  });
  for (const [all, name, , command] of out.matchAll(/^[ \t]*(?:export[ \t]+)?(\w+)=(["'])((?:node|cargo)\s[^"'$`\n]*)\2/gm)) {
    if (out.match(new RegExp(`\\b${name}=`, 'g')).length === 1) out = out.replace(all, `${name}=`).replace(new RegExp(`\\$(?:${name}\\b|\\{${name}\\})`, 'g'), () => command);
  }
  if (args.length && !/\w\s*\(\)\s*\{|\b(?:shift|set)\b/.test(out)) out = out.replace(/"\$[@*]"|\$[@*]/g, () => args.join(' ')).replace(/\$([1-9])\b/g, (v, n) => args[n - 1] ?? v);
  return out;
}

/** What a command says, and the scripts it runs: most of the sessions' jobs are a script of their own. */
export function textOf(command, cwd = process.cwd()) {
  const words = command.flatMap((c) => c.split(/\s+/)).map((w) => w.replace(/^["']|["']$/g, ''));
  const files = words.map((w, i) => [w, words.slice(i + 1)]).filter(([w]) => /\.(sh|mjs|js|ps1|cmd|bat)$/i.test(w));
  const read = ([f, args]) => {
    // (The tests' own script, the game's driver: what they say of themselves is no step of a job's.)
    if (/\b(rustTests|drive)\.mjs$/.test(f)) return '';
    try {
      const file = path.resolve(cwd, f);
      const text = statSync(file).size < 200_000 ? readFileSync(file, 'utf8') : '';
      return /\.sh$/i.test(f) ? told(text, args) : text;
    } catch {
      return '';
    }
  };
  return [command.join(' '), ...files.map(read)].join('\n');
}
/** The checkout whose Rust code a job builds; undefined, it builds none, or it is not known which. */
export function builds(text, root) {
  if (!/\bcargo(\.exe)?\s+(\+\S+\s+)?(b|build|c|check|t|test|clippy|r|run|bench)\b|\brustTests\.mjs["']?[ \t]+(?:--(?!list\b)[\w=-]+[ \t]+)*["']?\w|\bdrive\.mjs\b[^\n]*\s--build\b/.test(text)) return undefined;
  // (A script may go to a folder of its own first.)
  const to = [...text.matchAll(/(?:^|[\s;&(])cd\s+["']?((?:[A-Za-z]:|\/[A-Za-z])\/[^\s"';&|)]+)/g)].map((m) => m[1].replace(/^\/([A-Za-z])\//, '$1:/'));
  let at = to.length ? path.resolve(to[0]) : root;
  while (at && !existsSync(path.join(at, 'rust', 'Cargo.toml'))) at = path.dirname(at) === at ? undefined : path.dirname(at);
  return at?.replaceAll('\\', '/');
}
/** What does not compile, by cargo's short words, each once: a crate is looked at with its tests too. What is wrong with cargo itself is not the session's. */
export const errors = (said) => [...new Set(said.split(/\r?\n/).filter((l) => /^\S.*:\d+:\d+: error(\[E\d+\])?:/.test(l)))];

/** What the code is now: another answer, it was written on meanwhile. */
function state(root) {
  const git = (...a) => execFileSync('git', ['-C', root, '--no-optional-locks', ...a], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], maxBuffer: 1 << 26 });
  const changed = git('status', '--porcelain', '-uall', '--', 'rust').split('\n').filter(Boolean);
  const when = changed.map((l) => {
    try {
      return statSync(path.join(root, l.slice(3).replace(/^.* -> /, '').replace(/^"|"$/g, ''))).mtimeMs;
    } catch {
      return 0;
    }
  });
  return { is: createHash('sha1').update(JSON.stringify([git('rev-parse', 'HEAD'), changed, when])).digest('hex'), last: Math.max(0, ...when) };
}
const alive = (pid) => {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return e.code === 'EPERM';
  }
};
const read = (file) => {
  try {
    return JSON.parse(readFileSync(file, 'utf8'));
  } catch {
    return {};
  }
};
/** A timing or the owner's game runs or is about to: nothing beside it. */
function quiet(dir) {
  return existsSync(path.join(dir, 'paused.json')) || readdirSync(dir).some((f) => f.endsWith('.ticket') && ((t) => t.play || (t.timing && t.started))(read(path.join(dir, f))));
}
/** One at a time, whoever's it is: a file with the number of the program that looks. */
function mine(lock) {
  try {
    writeFileSync(lock, String(process.pid), { flag: 'wx' });
    return true;
  } catch {
    try {
      if (!alive(Number(readFileSync(lock, 'utf8')))) rmSync(lock, { force: true });
    } catch { /* just let go of */ }
    return false;
  }
}

/**
 * One folder serves all the checkouts, or each would hold 700 MB: but cargo names our own crates the same in all of them and goes by the files' times, so that one's
 * could pass for another's. What it knows of them is taken away as the checkout changes (a minute to look at them all again, half of it after a change); the crates of others stay.
 */
export function anew(into, root) {
  const last = path.join(into, 'last.txt');
  if (existsSync(last) && readFileSync(last, 'utf8') === root) return;
  const names = readdirSync(path.join(root, 'rust'), { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => {
    const file = path.join(root, 'rust', d.name, 'Cargo.toml');
    return existsSync(file) ? /^\s*name\s*=\s*"([^"]+)"/m.exec(readFileSync(file, 'utf8'))?.[1] : undefined;
  });
  const known = path.join(into, 'live', '.fingerprint');
  for (const f of existsSync(known) ? readdirSync(known) : []) if (names.includes(f.replace(/-[0-9a-f]+$/, ''))) rmSync(path.join(known, f), { recursive: true, force: true });
  mkdirSync(into, { recursive: true });
  writeFileSync(last, root);
}

/** One look: what cargo said, and how it ended; undefined, it gave way. */
async function look(dir, root) {
  const into = process.env.STARGATE_CHECK_INTO ?? path.join(path.dirname(dir), 'check');
  anew(into, root);
  const { mode } = read(path.join(dir, 'mode.json'));
  const env = { ...process.env, CARGO_TARGET_DIR: into, CARGO_BUILD_JOBS: String(THREADS[mode] ?? OTHERWISE), CARGO_INCREMENTAL: '0', CARGO_TERM_COLOR: 'never' };
  delete env.RUSTFLAGS;
  const [cmd, ...first] = process.env.STARGATE_CARGO ? JSON.parse(process.env.STARGATE_CARGO) : ['cargo'];
  const child = spawn(cmd, [...first, 'check', '--profile', 'live', '--workspace', '--all-targets', '--keep-going', '--message-format=short'], { cwd: path.join(root, 'rust'), env, stdio: ['ignore', 'ignore', 'pipe'], windowsHide: true });
  let said = '';
  child.stderr.setEncoding('utf8').on('data', (d) => (said += d));
  const over = new Promise((done) => {
    child.on('error', () => done(undefined));
    child.on('close', done);
  });
  const until = Date.now() + LONG_MS;
  for (;;) {
    const code = await Promise.race([over.then((c) => ({ c })), wait(LOOK_MS)]);
    if (code) return { code: code.c, said };
    const late = Date.now() > until;
    if (quiet(dir) || late || !alive(process.ppid)) {
      spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
      child.kill();
      await over;
      if (late) return process.exit(0);
      return undefined;
    }
  }
}

/** `<turns> <checkout> <who> <where to say it>`: what is wrong goes in that file, an empty list where nothing is; nothing said where it cannot tell. */
async function main([dir, root, who, out]) {
  // (What it starts takes it over: Windows hands down no class but a lower one.)
  try {
    os.setPriority(os.constants.priority.PRIORITY_LOW);
  } catch { /* it goes on as it is */ }
  const lock = path.join(dir, 'check.lock');
  process.on('exit', () => {
    try {
      if (readFileSync(lock, 'utf8') === String(process.pid)) rmSync(lock, { force: true });
    } catch { /* not its own */ }
  });
  for (let looks = 0; looks < LOOKS; ) {
    while (quiet(dir) || !mine(lock)) {
      await wait(LOOK_MS);
      if (!alive(process.ppid)) return;
    }
    const [before, at] = [state(root), Date.now()];
    const seen = await look(dir, root);
    const after = state(root);
    rmSync(lock, { force: true });
    if (!alive(process.ppid)) return;
    if (seen && before.is === after.is) {
      const wrong = seen.code === 0 ? [] : errors(seen.said);
      if (seen.code !== 0 && !wrong.length) return;
      appendFileSync(path.join(dir, 'checks.jsonl'), `${JSON.stringify({ at: Date.now(), who, root, took: Date.now() - at, wrong: wrong.length, first: wrong[0]?.slice(0, 200) })}\n`);
      mkdirSync(path.dirname(out), { recursive: true });
      writeFileSync(out, JSON.stringify(wrong));
      return;
    }
    // (It gave way to a timing: that is no look.)
    if (!seen) continue;
    looks += 1;
    while (Date.now() - state(root).last < QUIET_MS) {
      await wait(5 * LOOK_MS);
      if (!alive(process.ppid)) return;
    }
  }
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2)).then(() => process.exit(0), () => process.exit(0));
