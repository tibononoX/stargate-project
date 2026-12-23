// Turns at the computer, for the Claude sessions that work on it at the same time (docs/WORKFLOW.md; the owner, 2026-12-23). At most two heavy
// jobs run at once (a build, tests, pictures) while the others wait; a timing runs with nothing beside it, and timings are grouped in one quiet
// slot. Each call also prints the notes left for its session: a message sent to one is read only once its turn ends, hours later at times.
//   node F:/devWeb/stargate-react/scripts/turn.mjs --who=<name> -- cargo test -p world      waits for a turn, runs it, gives the turn back
//   ... --who=<name> --timing -- <command>       alone          ... list       who runs, who waits
//   ... --for="<what it is, in plain words>"       told in the owner's overview (rust/docs/systems/the-overview.md)
//   ... --who=<name>                              its notes      ... --who=<name> --to=<name|all> --say="<a note>"
//   ... --who=<name> --wait                       waits for a note to that name, shows it and ends (in the background: it wakes an idle session)
// Nothing runs by itself: a turn is one call, and ends with it. Every copy of this file keeps the same turns (beside the repository, never in it).
import { execFileSync, spawn } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, rmdirSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

/** Heavy jobs at once, and the threads each is given: together half of this computer's 16, the owner's share kept. */
export const AT_ONCE = 2;
export const THREADS = 4;
/** A timing waits this long for others to join it; two of them waiting, or nothing running, and it goes at once. */
export const GATHER_MS = 15 * 60_000;
/** A turn not touched for this long is a dead one's (each is touched every beat). */
export const STALE_MS = 10 * 60_000;
const BEAT_MS = 2000;
/** How often a session that waits for a note looks for one. */
const LOOK_MS = 3000;

const waiting = (t) => !t.started;
const byAsked = (a, b) => a.asked - b.asked || (a.id < b.id ? -1 : 1);

/** Whether the waiting timings hold back the heavy jobs that have not started. */
export function doorClosed(tickets, now) {
  const timings = tickets.filter((t) => t.timing && waiting(t));
  if (!timings.length) return false;
  return timings.length >= 2 || !tickets.some((t) => t.started) || now - Math.min(...timings.map((t) => t.asked)) >= GATHER_MS;
}

/** Those that wait in the order they go: a session with a job running lets those with none go first. */
export function line(waits, running) {
  const has = (t) => (running.some((r) => r.who === t.who) ? 1 : 0);
  return [...waits].sort((a, b) => has(a) - has(b) || byAsked(a, b));
}

/** Whether the ticket `id` may start now, among all of them. */
export function mayStart(tickets, id, now) {
  const me = tickets.find((t) => t.id === id);
  if (!me || me.started) return false;
  const running = tickets.filter((t) => t.started);
  if (me.timing) return !running.length && tickets.filter((t) => t.timing && waiting(t)).sort(byAsked)[0].id === id;
  if (running.some((t) => t.timing) || doorClosed(tickets, now)) return false;
  return line(tickets.filter((t) => !t.timing && waiting(t)), running).findIndex((t) => t.id === id) < AT_ONCE - running.length;
}

/** The notes for `who` it has not been shown: `lines` are the file's, `seen` how many it has read. */
export function unread(lines, who, seen) {
  return lines.slice(seen).map((l) => JSON.parse(l)).filter((n) => (n.to === who || n.to === 'all') && n.from !== who);
}

/** The options before `--`, and the command after it. */
export function told(args) {
  const cut = args.indexOf('--');
  const own = cut < 0 ? args : args.slice(0, cut);
  const get = (k) => own.find((a) => a.startsWith(`--${k}=`))?.slice(k.length + 3);
  const who = get('who');
  if (who !== undefined && !/^[a-z0-9-]+$/.test(who)) throw new Error('--who: small letters, figures and dashes, the session\'s short name');
  return { who, to: get('to'), say: get('say'), purpose: get('for'), timing: own.includes('--timing'), list: own.includes('list'), wait: own.includes('--wait'), command: cut < 0 ? [] : args.slice(cut + 1) };
}

/** Where the turns are kept: beside the repository, the same for every worktree. */
export function folder() {
  if (process.env.STARGATE_TURNS) return process.env.STARGATE_TURNS;
  const git = execFileSync('git', ['rev-parse', '--path-format=absolute', '--git-common-dir'], { cwd: import.meta.dirname, encoding: 'utf8' }).trim();
  return path.join(path.dirname(path.dirname(git)), 'stargate-build', 'turns');
}

function root() {
  try {
    return execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  } catch {
    return undefined;
  }
}

const wait = (ms) => new Promise((r) => setTimeout(r, ms)); // Not an animation: a script's own wait.

async function locked(dir, work) {
  const lock = path.join(dir, 'lock');
  for (;;) {
    try {
      mkdirSync(lock);
      break;
    } catch (e) {
      if (e.code !== 'EEXIST' && e.code !== 'EPERM') throw e;
      try {
        if (Date.now() - statSync(lock).mtimeMs > 10_000) rmdirSync(lock);
      } catch { /* another took it away first */ }
      await wait(40);
    }
  }
  try {
    return work();
  } finally {
    rmdirSync(lock);
  }
}

function alive(t, now) {
  if (now - t.touched > STALE_MS) return false;
  try {
    process.kill(t.pid, 0);
    return true;
  } catch (e) {
    return e.code === 'EPERM';
  }
}

/** The turns asked for and held; those of a dead process are taken away, unless one only looks. */
export function read(dir, now, sweep = true) {
  const out = [];
  for (const f of readdirSync(dir).filter((f) => f.endsWith('.ticket'))) {
    const file = path.join(dir, f);
    let t;
    try {
      t = { ...JSON.parse(readFileSync(file, 'utf8')), touched: statSync(file).mtimeMs };
    } catch {
      continue;
    }
    if (alive(t, now)) out.push(t);
    else if (sweep) rmSync(file, { force: true });
  }
  return out;
}

const clock = (ms) => new Date(ms).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
const said1 = (t) => `${t.who.padEnd(12)} ${t.timing ? 'timing' : 'heavy '} ${t.started ? `since ${clock(t.started)}` : `waits since ${clock(t.asked)}`}  ${(t.purpose ?? t.what).slice(0, 160)}`;

/** The notes' lines, and how many of them `who` was shown. */
function mail(dir, who) {
  const file = path.join(dir, 'notes.jsonl');
  const mark = path.join(dir, `${who}.read`);
  return { mark, lines: existsSync(file) ? readFileSync(file, 'utf8').split('\n').filter(Boolean) : [], seen: existsSync(mark) ? Number(readFileSync(mark, 'utf8')) : 0 };
}

function notes(dir, who) {
  if (!who) return;
  const { mark, lines, seen } = mail(dir, who);
  if (!lines.length) return;
  for (const n of unread(lines, who, seen)) console.log(`[turn] NOTE from ${n.from}, ${clock(n.at)}:\n${n.text}\n`);
  writeFileSync(mark, String(lines.length));
}

/** The games and editors open now: a timing's figures are wrong beside them. */
function open() {
  try {
    const rows = execFileSync('tasklist', ['/FO', 'CSV', '/NH'], { encoding: 'utf8', maxBuffer: 1 << 24 }).split('\n');
    return rows.map((r) => r.split('","')).filter((r) => /^"(desk|ascended|Stargate 3D Dev)/i.test(r[0])).map((r) => `${r[0].slice(1)} (${r[1]})`);
  } catch {
    return [];
  }
}

async function main() {
  const t = told(process.argv.slice(2));
  const dir = folder();
  mkdirSync(dir, { recursive: true });
  if (t.say !== undefined) {
    if (!t.who || !t.to) throw new Error('--say needs --who and --to');
    await locked(dir, () => appendFileSync(path.join(dir, 'notes.jsonl'), `${JSON.stringify({ at: Date.now(), from: t.who, to: t.to, text: t.say })}\n`));
    return 0;
  }
  if (t.wait) {
    if (!t.who || t.command.length) throw new Error('--wait: with --who, and no command');
    // (Those to all wake nobody: shown with the next one of its own.)
    const file = path.join(dir, 'notes.jsonl');
    let size = -1;
    for (;;) {
      const now = existsSync(file) ? statSync(file).size : 0;
      const { lines, seen } = await locked(dir, () => mail(dir, t.who));
      if (now !== size && unread(lines, t.who, seen).some((n) => n.to === t.who)) break;
      size = now;
      await wait(LOOK_MS);
    }
  }
  await locked(dir, () => notes(dir, t.who));
  if (t.wait) return 0;
  if (!t.command.length) {
    const all = (await locked(dir, () => read(dir, Date.now()))).sort((a, b) => (a.started ? 0 : 1) - (b.started ? 0 : 1) || byAsked(a, b));
    if (t.list || !t.who) console.log(all.length ? all.map(said1).join('\n') : 'nothing runs, nobody waits');
    return 0;
  }
  if (!t.who) throw new Error('--who=<the session\'s short name>');
  const me = { id: `${Date.now()}-${process.pid}`, who: t.who, timing: t.timing, pid: process.pid, what: t.command.join(' ').slice(0, 300), purpose: t.purpose, root: root(), asked: Date.now() };
  const file = path.join(dir, `${me.id}.ticket`);
  const write = () => writeFileSync(file, JSON.stringify(me));
  process.on('exit', () => rmSync(file, { force: true }));
  await locked(dir, write);
  let said = false;
  while (!me.started) {
    await locked(dir, () => {
      write();
      const now = Date.now();
      const all = read(dir, now);
      if (mayStart(all, me.id, now)) {
        me.started = now;
        write();
      } else if (!said) {
        said = true;
        console.log(`[turn] waits. Now:\n${all.filter((o) => o.id !== me.id).map(said1).join('\n')}`);
      }
    });
    if (!me.started) await wait(BEAT_MS);
  }
  if (said) console.log(`[turn] starts, after ${Math.round((me.started - me.asked) / 1000)} s`);
  const beside = t.timing ? open() : [];
  if (beside.length) console.log(`[turn] open beside this timing: ${beside.join(', ')}. Its figures count only once they are closed.`);
  const env = { ...process.env, CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS ?? String(THREADS), RUST_TEST_THREADS: process.env.RUST_TEST_THREADS ?? String(THREADS), VITEST_MAX_WORKERS: process.env.VITEST_MAX_WORKERS ?? String(THREADS) };
  // (A timing keeps the threads the game has for the owner.)
  if (t.timing) for (const k of ['CARGO_BUILD_JOBS', 'RUST_TEST_THREADS', 'VITEST_MAX_WORKERS']) if (process.env[k] === undefined) delete env[k];
  const beat = setInterval(write, 30_000);
  const code = await new Promise((done) => {
    const [cmd, ...rest] = t.command;
    // (npm and the like are .cmd files, which Windows starts through its shell only.)
    const child = /^(npm|npx)$/.test(cmd) ? spawn(`${cmd}.cmd`, rest, { stdio: 'inherit', env, shell: true }) : spawn(cmd, rest, { stdio: 'inherit', env });
    child.on('error', (e) => {
      console.error(`[turn] ${e.message}`);
      done(1);
    });
    child.on('exit', (c) => done(c ?? 1));
  });
  clearInterval(beat);
  const { pid, id, ...kept } = me;
  await locked(dir, () => {
    appendFileSync(path.join(dir, 'done.jsonl'), `${JSON.stringify({ ...kept, ended: Date.now(), code })}\n`);
    notes(dir, t.who);
  });
  return code;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().then((c) => process.exit(c), (e) => {
    console.error(`[turn] ${e.message}`);
    process.exit(1);
  });
}
