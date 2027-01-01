// The laptop's side of the fourth place for jobs (docs/workflow/16-the-laptop.md): it is sent there and started by scripts/laptop.mjs, over the home network, as a user with no rights but its folder.
//   node there.mjs open                       whether it takes a job: yes, no (paused there), closed (its own overview is), full (its mode lets one at a time), short (of memory, just now)
//   node there.mjs joined                     the desktop's overview holds this one open: a line each way as anything changes (`joined`)
//   node there.mjs has <checkout> <about>      a job begins: what is held of its checkout, and with what it is built; `about`, its ticket
//   node there.mjs take <checkout>             what changed of it, from its input (`pack` of scripts/laptop.mjs)
//   node there.mjs run <checkout> <id> ...     cargo with those words in it, until its input ends: the job was stopped, or the network lost; `drive ...`: the game it built opened with no screen, its list done
//   node there.mjs wrote <checkout>            what its last run wrote in the checkout, packed
//   node there.mjs over <checkout> <id> <code> the job is done
// What it does is kept in `turns` as scripts/turn.mjs keeps the turns, `<id>.ticket`, `<id>.steps` and `done.jsonl`: the laptop's own overview reads them the same way.
import { execFileSync, spawn } from 'node:child_process';
import { appendFileSync, closeSync, existsSync, mkdirSync, openSync, readFileSync, readSync, readdirSync, renameSync, rmSync, statSync, statfsSync, utimesSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { gunzipSync, gzipSync } from 'node:zlib';

/** Free on the disk, GB, under which the checkouts not used for the longest time are taken away. */
const ROOM_GB = 40;
const text = (file) => (existsSync(file) ? readFileSync(file, 'utf8') : '');
const json = (said, otherwise) => {
  try {
    return JSON.parse(said);
  } catch {
    return otherwise;
  }
};
/** Written whole or not at all, for who reads it meanwhile. */
export function put(file, what) {
  writeFileSync(`${file}.next`, JSON.stringify(what));
  renameSync(`${file}.next`, file);
}

const homes = (base) => path.join(base, 'w');
const free = (base) => { const s = statfsSync(base); return (s.bavail * s.bsize) / 2 ** 30; };

/** The files of a checkout as they were last sent, path to hash; none, or cut short in the middle, nothing. */
export const held = (base, name) => json(text(path.join(homes(base), name, 'tree.json')), {});

/** Takes what was sent: a line of JSON, `{ files: [[path, size]], gone: [path], tree }`, then the files one after the other. */
export function take(base, name, packed) {
  const all = gunzipSync(packed);
  const cut = all.indexOf(10);
  const { files, gone, tree } = JSON.parse(all.subarray(0, cut).toString());
  const home = path.join(homes(base), name);
  const src = path.join(home, 'src');
  mkdirSync(src, { recursive: true });
  // (Forgotten until all is there: sent in part, it is sent again whole.)
  rmSync(path.join(home, 'tree.json'), { force: true });
  const inside = (p) => {
    const at = path.resolve(src, p);
    if (!at.startsWith(src + path.sep)) throw new Error(`outside the checkout: ${p}`);
    return at;
  };
  let at = cut + 1;
  for (const [p, size] of files) {
    const to = inside(p);
    mkdirSync(path.dirname(to), { recursive: true });
    // (Its time is now, whatever it was there: cargo builds again what is newer than its build.)
    writeFileSync(to, all.subarray(at, at + size));
    at += size;
  }
  if (at !== all.length) throw new Error('cut short');
  for (const p of gone) rmSync(inside(p), { force: true });
  put(path.join(home, 'tree.json'), tree);
}

/** Makes room: the checkouts longest unused go first, never `name` nor one a job is at. */
export function cleared(base, name, room = () => free(base)) {
  const busy = tickets(base).map((t) => t.checkout);
  const dir = homes(base);
  if (!existsSync(dir)) return [];
  const used = (n) => statSync(path.join(dir, n, 'tree.json'), { throwIfNoEntry: false })?.mtimeMs ?? 0;
  const old = readdirSync(dir).filter((n) => n !== name && !busy.includes(n)).sort((a, b) => used(a) - used(b));
  const out = [];
  while (old.length && room() < ROOM_GB) {
    const n = old.shift();
    rmSync(path.join(dir, n), { recursive: true, force: true, maxRetries: 5 });
    out.push(n);
  }
  return out;
}

/** What the card's driver keeps of the programs it compiled, in this user's own folder: made again for each build of the game, never let go of. 16 GB in a night and a morning, of the 118 of its owner's disk C:
 *  (2026-12-30). The oldest go until no more than `most` GB is left; not one written in the last ten minutes, nor one in use. How many. */
export function faded(kept = path.join(process.env.LOCALAPPDATA ?? path.join(os.homedir(), 'AppData', 'Local'), 'NVIDIA', 'DXCache'), most = 3, now = Date.now()) {
  if (!existsSync(kept)) return 0;
  const all = readdirSync(kept).map((n) => path.join(kept, n)).flatMap((f) => { const s = statSync(f, { throwIfNoEntry: false }); return s?.isFile() ? [{ f, size: s.size, at: s.mtimeMs }] : []; }).sort((a, b) => a.at - b.at);
  let [left, gone] = [all.reduce((n, a) => n + a.size, 0), 0];
  for (const { f, size, at } of all) {
    if (left <= most * 2 ** 30 || now - at < 10 * 60_000) break;
    try { rmSync(f); left -= size; gone++; } catch { /* in use: another time */ }
  }
  return gone;
}

/** Where a copy driven there writes, in its checkout; `LIST` of scripts/laptopDrive.mjs beside it. */
export const DRIVEN = 'rust/out/driven';
const BACK_MB = 150;
/** What the last run wrote in a checkout, `[path, contents]`: all that is newer than its beginning (`began`), but what a program keeps for itself. */
export function wrote(base, name) {
  const [src, since] = [path.join(homes(base), name, 'src'), statSync(path.join(homes(base), name, 'began'), { throwIfNoEntry: false })?.mtimeMs ?? Infinity];
  const files = [];
  let size = 0;
  const walk = (dir) => {
    for (const e of readdirSync(dir, { withFileTypes: true })) {
      const at = path.join(dir, e.name);
      if (e.isDirectory()) { if (!['target', 'node_modules', '.git', 'cache', 'logs'].includes(e.name)) walk(at); continue; }
      const s = statSync(at);
      if (s.mtimeMs <= since) continue;
      if ((size += s.size) > BACK_MB * 1e6) throw new Error(`more than ${BACK_MB} MB`);
      files.push([path.relative(src, at).replaceAll('\\', '/'), readFileSync(at)]);
    }
  };
  if (existsSync(src)) walk(src);
  return files;
}

const kill = (pid) => {
  try {
    if (process.platform === 'win32') execFileSync('taskkill', ['/PID', String(pid), '/T', '/F'], { stdio: 'ignore', timeout: 10_000 });
    else process.kill(-pid, 'SIGKILL');
  } catch { /* over already */ }
};

const turns = (base) => path.join(base, 'turns');
const ticketOf = (base, id) => path.join(turns(base), `${id}.ticket`);
/** Its owner lets no job in, by the laptop's own overview (the owner, 2026-12-29: "a button to accept or reject jobs from the laptop interface itself"). */
export const paused = (base) => existsSync(path.join(turns(base), 'laptop-off.json'));
/** The jobs it does. */
const tickets = (base) => (existsSync(turns(base)) ? readdirSync(turns(base)) : []).filter((f) => f.endsWith('.ticket')).map((f) => ({ ...json(text(path.join(turns(base), f)), {}), id: path.basename(f, '.ticket') }));
/** Its own overview is open: it says so every four seconds, by the age of a file, as that is another user's program (the owner, 2026-12-29: "it shouldn't connect or do jobs if the overviewer is not running"). */
export const watched = (base, now = Date.now()) => Math.abs(now - (statSync(path.join(turns(base), 'overview-open.json'), { throwIfNoEntry: false })?.mtimeMs ?? 0)) < SHUT_MS;
const SHUT_MS = 15_000;
/** How much of it the jobs may take, as its owner picked it in its own overview ("add the same "Slower, Slow, Normal" modes on the laptop too"), by scripts/turnLoad.mjs's words. */
const slower = (base) => json(text(path.join(turns(base), 'mode.json')), {}).mode === 'slow';
/** GB of memory free, under which no job begins here (`FREE_GB` of scripts/laptop.mjs). */
const FREE_GB = 4;
/** Whether it takes a job now; `mine`, not counted. `short`, its memory is taken for the moment: none is sent to be refused (the owner, 2027-01-01: "Laptop's idle again"). */
export const opens = (base, mine, memory = os.freemem() / 2 ** 30) => (!watched(base) ? 'closed' : paused(base) ? 'no' : slower(base) && tickets(base).some((t) => t.id !== mine) ? 'full' : memory < FREE_GB ? 'short' : 'yes');
/** The desktop is there: each of its calls says so, for the laptop's own overview (the owner, 2026-12-29: "add a "connected" status in the header of the laptop's overview"). */
export function called(base, now = Date.now()) {
  try {
    mkdirSync(turns(base), { recursive: true });
    writeFileSync(path.join(turns(base), 'desktop-called.json'), JSON.stringify({ at: now }));
  } catch { /* Two calls at once: the other says it. */ }
}
/** The jobs the desktop has here, as it calls, "<id>=<ms>,...", each with how long it should take: its card here says what the card there does (the owner, 2026-12-29: "should carry the same
 *  information"), and one it speaks of no more is nobody's. */
export function says(base, words, now = Date.now()) {
  const file = path.join(turns(base), 'desktop-says.json');
  const all = Object.fromEntries(Object.entries(json(text(file), {})).filter(([, t]) => now - t.at < 60 * 60_000));
  for (const [, id, ms] of words.matchAll(/([\w-]+)=(\d+)/g)) all[id] = { at: now, lasts: Number(ms) };
  try { put(file, all); } catch { /* read just then: at the next call */ }
  // (Between two calls of cargo nothing else says that the job is there still.)
  for (const [, id] of words.matchAll(/([\w-]+)=\d+/g)) try { utimesSync(ticketOf(base, id), new Date(), new Date()); } catch { /* not begun, or over */ }
}
/** Whether the desktop, which speaks of each job every twenty seconds, has not spoken of this one for three minutes, having done so before (an older one never does): it is off, or the network is (a power cut,
 *  2026-12-29: two jobs went on for nobody). */
export const nobodys = (base, id, now = Date.now()) => now - (json(text(path.join(turns(base), 'desktop-says.json')), {})[id]?.at ?? now) > 3 * 60_000;
/** The desktop's overview holds a line open to here, for each to know at once what changed with the other (the owner, 2026-12-31: "right now it's showing 2 jobs on the laptop and only one in desktop [...] I think
 *  it could be almost real-time at very little cost"). It says its jobs here, `{"jobs":{"<id>":<ms>},"paused":false}`, as they change and every few seconds; this side, as often, whether it takes one. Its list is the
 *  truth: kept in `desktop-joined.json` for the overview here, and a job that neither it nor the job's own turn speaks of (`says`) any more is ended and put away. */
export function joined(base, say, now = Date.now) {
  const file = path.join(turns(base), 'desktop-joined.json');
  let [heard, at, last, sent] = [now(), 0, '', 0];
  // (What its overview took last of its processor and the rest, as it writes it: the owner, 2027-01-01, "live laptop stats display on the desktop".)
  const live = () => {
    const from = path.join(turns(base), 'overview-live.json');
    const since = statSync(from, { throwIfNoEntry: false })?.mtimeMs ?? 0;
    if (since === sent || Math.abs(now() - since) > LIVE_MS) return;
    const is = json(text(from), undefined);
    if (is) sent = since;
    return is;
  };
  return {
    hears(line) {
      const { jobs, paused: rests } = json(line, {}) ?? {};
      if (!jobs) return;
      heard = now();
      mkdirSync(turns(base), { recursive: true });
      says(base, Object.entries(jobs).map(([id, ms]) => `${id}=${Math.round(ms)}`).join(','), heard);
      try { put(file, { at: heard, jobs: Object.keys(jobs), paused: Boolean(rests) }); } catch { /* read just then: in a moment */ }
      const spoken = json(text(path.join(turns(base), 'desktop-says.json')), {});
      for (const t of tickets(base)) {
        if (t.id in jobs || heard - (spoken[t.id]?.at ?? t.started ?? heard) < LEFT_MS) continue;
        if (t.pid) kill(t.pid);
        over(base, t.id, 1, heard, { lost: true });
      }
    },
    /** Says how it is, if that is new or was said a while ago, and what it is at as that comes. Whether the desktop is still there. */
    looks() {
      const is = opens(base);
      const dials = live();
      if (is !== last || dials || now() - at >= SAYS_MS) {
        [last, at] = [is, now()];
        say(JSON.stringify({ opens: is, ...(dials && { live: dials }) }));
      }
      return now() - heard < GONE_MS;
    },
    /** The line was closed, not lost: the desktop is there by its calls alone. */
    ends: () => rmSync(file, { force: true }),
  };
}
const [LEFT_MS, SAYS_MS, GONE_MS, LIVE_MS] = [45_000, 5000, 30_000, 10_000];
const drawn = (kind) => ['open', 'pictures'].includes(kind);
/** A job begins, beside those of `about.with`: what any other left behind, lost, is ended and put away. */
export function begins(base, about, now = Date.now()) {
  mkdirSync(turns(base), { recursive: true });
  const { waited = 0, with: beside = [], ...told } = about;
  // (The same job once more: its script calls cargo again.)
  const again = json(text(ticketOf(base, about.id)), undefined);
  for (const t of tickets(base).filter((t) => t.id !== about.id && !beside.includes(t.id))) {
    if (t.pid) kill(t.pid);
    over(base, t.id, 1, now, { lost: true });
  }
  // (Written once more by one that was cut off, after it was put away.)
  for (const f of readdirSync(turns(base)).filter((f) => f.endsWith('.steps') && ![about.id, ...beside].includes(path.basename(f, '.steps')))) rmSync(path.join(turns(base), f), { force: true });
  put(ticketOf(base, about.id), { ...told, kind: told.kind ?? 'tests', plan: ['build', drawn(told.kind) ? 'game' : 'test'], root: '', asked: again?.asked ?? now - waited, started: again?.started ?? now });
  doing(turns(base), about.id, 'Receiving its files');
}
/** It is done, or was lost: its line with the others, its files taken away. */
export function over(base, id, code, now = Date.now(), more = {}) {
  const [ticket, steps] = [ticketOf(base, id), path.join(turns(base), `${id}.steps`)];
  const t = json(text(ticket), undefined);
  const done = path.join(turns(base), 'done.jsonl');
  // (Once, whoever writes its card anew: one test that hung was told as failed a thousand times in a night, the owner, 2027-01-01: "Why so many fails on laptop?")
  const told = t && text(done).split('\n').some((l) => l.includes(`"${id}"`) && json(l, {}).started === t.started);
  if (t && !told) {
    const { pid, checkout, ...kept } = t;
    appendFileSync(done, `${JSON.stringify({ ...kept, ended: now, code, steps: json(text(steps), {}).steps, ...more })}\n`);
  }
  for (const f of [ticket, steps]) rmSync(f, { force: true });
}

/** What it is at while it neither builds nor tests, in its own words, as the overview shows them (the owner, 2026-12-29: "add more verbose to the card for laptops "uploading/downloading" etc"). */
export function doing(dir, id, words) {
  const file = path.join(dir, `${id}.steps`);
  try { put(file, { steps: json(text(file), {}).steps ?? [], now: `> ${words}` }); } catch { /* read just then: the next time */ }
}
/** What a job is at, written in `<id>.steps` of a folder of turns as scripts/turnCap.ps1 does for one here: hears what cargo says of `crate`. */
export function tells(dir, id, now = Date.now, began = now()) {
  if (!id || !existsSync(dir)) return () => {};
  const file = path.join(dir, `${id}.steps`);
  const steps = json(text(file), {}).steps ?? [];
  let line = '';
  let test;
  let at = '';
  const step = (kind) => steps.at(-1)?.kind !== kind && steps.push({ kind, from: steps.length ? now() - began : 0, marks: [] });
  return (d, name) => {
    if (name === 'game') { step('game'); try { put(file, { steps, now: '> The game is open' }); } catch { /* read just then */ } return; }
    const lines = (line + d).split(/\r?\n/);
    line = lines.pop().slice(-2000);
    let any = false;
    for (const l of lines) {
      const crate = /^\s*(Compiling|Checking) (\S+)/.exec(l);
      const runs = /^\s*Running (unittests )?(\S+) \(/.exec(l);
      if (crate) { step(crate[1] === 'Checking' ? 'check' : 'build'); steps.at(-1).marks.push([crate[2], now() - began]); at = crate[2]; }
      else if (/^\s*(?:Updating|Downloading|Downloaded) /.test(l)) at = '> Fetching code libraries';
      else if (runs) { step('test'); test = runs[1] ? name : `${name}-${path.basename(runs[2].replaceAll('\\', '/'), '.rs')}`; at = test; }
      else if (test && /^test result:/.test(l)) steps.at(-1).marks.push([test, now() - began]);
      else continue;
      any = true;
    }
    if (any) try { put(file, { steps, now: at }); } catch { /* read just then: the next time */ }
  };
}

/** What each test program that draws takes of the card, the most of it, MB: `hears` what cargo says, `mb` what the card holds just now. `told`, the line by which the desktop keeps it (scripts/laptopCard.mjs); another
 *  that draws beside it, `shared`, nobody's figure is told. What is still held half a second after one began may be the one's before. */
export function carded(now = Date.now) {
  const most = {};
  let [unit, since, line, any] = [undefined, 0, '', false];
  return {
    hears(d) {
      const lines = (line + d).split(/\r?\n/);
      line = lines.pop().slice(-2000);
      for (const l of lines) {
        const run = /^\s*Running (?:unittests )?(\S+) \((?:.*[\\/])?([^\\/]+?)-[0-9a-f]{16}(?:\.exe)?\)/.exec(l);
        if (!run) continue;
        const file = run[1].replaceAll('\\', '/');
        unit = file.startsWith('tests/') ? run[2] : /(^|\/)lib\.rs$/.test(file) ? 'lib' : `bin-${run[2]}`;
        since = now();
        most[unit] ??= 0;
      }
    },
    mb(n) {
      if (!Number.isFinite(n)) return;
      any = true;
      if (unit && now() - since > 500) most[unit] = Math.max(most[unit], n);
    },
    told: (shared) => (shared ? '[laptop] graphics card shared\n' : any && unit ? `[laptop] graphics memory, MB: ${Object.entries(most).map((e) => e.join('=')).join(' ')}\n` : ''),
  };
}

/** What is started for `words` in a checkout's home: cargo, or the driver of the game built there. (No other copy is looked for, nor told to anybody: `--unseen`, rust/tools/drive.mjs.) */
export function program(home, words) {
  if (words[0] !== 'drive') return ['cargo', words];
  const at = path.join(home, 'src', DRIVEN);
  rmSync(at, { recursive: true, force: true });
  mkdirSync(at, { recursive: true });
  return [process.execPath, ['tools/drive.mjs', at, `--open=${path.join(home, 'target', 'live', process.platform === 'win32' ? 'desk.exe' : 'desk')}`, `--do=${path.join(home, 'src', DRIVEN)}-there.txt`, '--unseen', ...words.slice(1)]];
}

/** What was written in the open file `from` since the last time, piece by piece; undefined, no more. What Windows has made room for and not yet filled reads as zeros: left for the next time, but for the `last`. */
export function written(from) {
  const some = Buffer.alloc(1 << 16);
  let at = 0;
  return (last = false) => {
    const n = readSync(from, some, 0, some.length, at);
    const empty = last ? -1 : some.subarray(0, n).indexOf(0);
    const d = Buffer.from(some.subarray(0, empty < 0 ? n : empty));
    at += d.length;
    return d.length ? d : undefined;
  };
}

function run(base, name, id, words) {
  const home = path.join(homes(base), name);
  const ticket = json(text(ticketOf(base, id)), { id, started: Date.now() });
  // (Under what the laptop's owner does, and all it starts with it.)
  os.setPriority(os.constants.priority.PRIORITY_BELOW_NORMAL);
  // (Beside another, or held to half of the processor, it asks for half of its threads: each compiler and each test at work takes memory too.)
  const half = slower(base) || tickets(base).some((t) => t.id !== id) ? String(Math.ceil(os.cpus().length / 2)) : undefined;
  // (The driver asks who else has a copy open: nobody there.)
  const env = { ...process.env, CARGO_TARGET_DIR: path.join(home, 'target'), STARGATE_TURNS: path.join(home, 'turns'), STARGATE_TURN: ticket.who, ...(half && { CARGO_BUILD_JOBS: half, RUST_TEST_THREADS: half }) };
  // (Both of cargo's voices to one file, as scripts/rustTests.mjs has them, so that each result stays under its program's name.)
  // (Its own, written on at its end: a program left from the run before, still at it, or one that wrote from a place of its own, left another's words out. 2027-01-01: the results of four programs.)
  for (const f of readdirSync(home).filter((f) => /^said.*\.txt$/.test(f))) try { rmSync(path.join(home, f), { force: true }); } catch { /* still written in: the next time */ }
  const log = path.join(home, `said-${id}-${Date.now()}.txt`);
  const fd = openSync(log, 'a');
  writeFileSync(path.join(home, 'began'), '');
  // (A folder that git leaves out is not sent: a picture asked for in `out/` has nowhere to go.)
  for (const w of words) {
    const [, to] = /^--\w+=((?:[\w.-]+\/)+)/.exec(w) ?? [];
    if (to && !to.split('/').includes('..')) mkdirSync(path.join(home, 'src', 'rust', to), { recursive: true });
  }
  // (A program's own answer is apart from cargo's words, as it is here: a script may keep it in a file.)
  const apart = ['run', 'drive'].includes(words[0]);
  const [cmd, args] = program(home, words);
  const child = spawn(cmd, args, { cwd: path.join(home, 'src', 'rust'), stdio: ['ignore', apart ? 'pipe' : fd, apart ? 'pipe' : fd], env, detached: process.platform !== 'win32', windowsHide: true });
  closeSync(fd);
  ticket.pid = child.pid;
  // (Held to its owner's mode, picked meanwhile too, as the turns of the desktop are: the last threads, which both jobs share. It ends with cargo.)
  if (process.platform === 'win32') spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(base, 'turnCap.ps1'), '-Of', String(child.pid), '-Dir', turns(base), '-Slow', '50', '-Normal', '75', '-Full', '100'], { stdio: 'ignore', windowsHide: true }).on('error', () => { /* then it is not held */ });
  const beats = () => { try { put(ticketOf(base, id), ticket); } catch { /* read just then */ } };
  beats();
  const has = () => existsSync(ticketOf(base, id));
  doing(turns(base), id, words[0] === 'drive' ? 'The game is open' : 'Starting the build');
  const hears = tells(turns(base), id, Date.now, ticket.started);
  if (words[0] === 'drive') hears('', 'game');
  const crate = words[words.indexOf('-p') + 1];
  // (Whole programs of a crate that draws, as scripts/rustTests.mjs asks for them.)
  const card = words[0] === 'test' && words.includes('--no-fail-fast') && ['ascended', 'desk', 'draw', 'ui'].includes(crate) ? carded() : undefined;
  const smi = card && spawn('nvidia-smi', ['--query-gpu=memory.used', '--format=csv,noheader,nounits', '-lms', '250'], { stdio: ['ignore', 'pipe', 'ignore'], windowsHide: true }).on('error', () => { /* then it is not known */ });
  smi?.stdout.on('data', (d) => card.mb(Number(d.toString().trim().split(/\s+/).at(-1))));
  let shared = false;
  const from = openSync(log, 'r');
  const more = written(from);
  const read = (last = false) => {
    for (let d; (d = more(last));) {
      process.stdout.write(d);
      hears(d.toString('latin1'), crate);
      card?.hears(d.toString('latin1'));
    }
  };
  child.stdout?.on('data', (d) => process.stdout.write(d));
  child.stderr?.on('data', (d) => { process.stderr.write(d); hears(d.toString('latin1'), crate); });
  const reads = setInterval(() => read(), 300); // Not an animation: a script's own look.
  // (Put away as nobody's, it is not written anew. 2026-12-31: a program its card's driver never let end was listed there for two hours, thirty times put away.)
  const beat = setInterval(() => { if (!lost && has()) beats(); }, 30_000); // Not an animation: a script's own look.
  let lost = false;
  let shut = false;
  let ended = false;
  let since;
  const stop = () => { lost = true; since ??= Date.now(); kill(child.pid); };
  let missed = 0;
  // (Again at each look while it is there: once was not always enough on a full computer.)
  const looks = setInterval(() => { shared ||= Boolean(card) && tickets(base).some((t) => t.id !== id && t.draws); if (!shut && !watched(base)) { shut = true; stop(); } else if (lost || nobodys(base, id) || (missed = has() ? 0 : missed + 1) > 1) stop(); if (Date.now() - since > 30_000) ends(1); }, 2000); // Not an animation: a script's own look.
  process.stdout.on('error', () => { /* nobody hears it any more */ });
  process.stdin.on('end', stop).on('error', stop).resume();
  // (Or what it runs cannot be ended, which nothing here can help: it is let go of.)
  const ends = (code) => {
    if (ended) return;
    ended = true;
    clearInterval(beat);
    clearInterval(looks);
    clearInterval(reads);
    read(true);
    smi?.kill();
    if (card && !lost) process.stdout.write(card.told(shared));
    if (lost) over(base, id, 1, Date.now(), { lost });
    // (`SHUT` of scripts/laptop.mjs.)
    process.stdout.write('', () => process.exit(shut ? 97 : code));
  };
  child.on('error', (e) => { console.error(`error: ${e.message}`); ends(127); });
  child.on(apart ? 'close' : 'exit', (code) => ends(code ?? 1));
}

async function main([what, name, ...rest]) {
  const base = import.meta.dirname;
  process.env.PATH = [path.join(base, 'rust', 'bin'), path.join(base, 'node'), process.env.PATH].join(path.delimiter);
  process.env.CARGO_HOME = path.join(base, 'cargo');
  if (name && !/^[\w.-]+$/.test(name)) throw new Error(`no checkout is named ${name}`);
  called(base);
  if (what === 'open') {
    if (rest[0]) says(base, rest[0]);
    console.log(opens(base));
  }
  else if (what === 'joined') {
    const line = joined(base, (words) => process.stdout.write(`${words}\n`));
    let rest = '';
    const shut = () => { line.ends(); process.exit(0); };
    process.stdin.on('data', (d) => { const all = (rest + d).split('\n'); rest = all.pop(); all.forEach(line.hears); }).on('end', shut).on('error', shut);
    process.stdout.on('error', shut);
    setInterval(() => { if (!line.looks()) process.exit(0); }, 400); // Not an animation: a script's own look.
  } else if (what === 'has') {
    const about = JSON.parse(Buffer.from(rest[0], 'base64url').toString());
    const no = { no: 'it was paused on the laptop itself', closed: 'its own overview was closed', full: 'it is set to one job at a time' }[opens(base, about.id)];
    if (no) throw new Error(no);
    begins(base, { ...about, checkout: name });
    faded();
    console.log(JSON.stringify({ tool: execFileSync('rustc', ['-V'], { encoding: 'utf8' }).trim(), free: Math.round(free(base)), memory: os.freemem() / 2 ** 30, tree: held(base, name) }));
  }
  else if (what === 'take') {
    const parts = [];
    for await (const d of process.stdin) parts.push(d);
    const gone = cleared(base, name);
    take(base, name, Buffer.concat(parts));
    console.log(JSON.stringify({ taken: true, gone }));
  } else if (what === 'run') run(base, name, rest[0], rest.slice(1));
  else if (what === 'wrote') process.stdout.write(gzipSync(JSON.stringify(wrote(base, name).map(([p, d]) => [p, d.toString('base64')]))).toString('base64'));
  else if (what === 'over') over(base, rest[0], Number(rest[1]));
  else throw new Error('open, joined, has, take, run, wrote or over');
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2)).catch((e) => { console.error(e.message); process.exit(2); });
