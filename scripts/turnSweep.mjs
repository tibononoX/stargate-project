// The files that fill the disks go by themselves (the owner, 2026-12-30: "How can we automatically delete the files that takes space automatically, so I don't have to manually tell you to
// deleted them when they overfill drives?"). Once an hour at most, as a job starts, in a program of its own beside it: what is old of four kinds, and sooner where the disk is low.
//   cache       what the graphics driver keeps of the programs it compiled: the oldest go until 8 GB is left (the owner's other games make theirs again)
//   builds      the sessions' builds in `stargate-build` nobody wrote in for 3 days: what cargo made in the folders it marked as its own, nothing else there
//   trees       the same in the sessions' own checkouts, `.claude/worktrees/*/rust/target` (the owner, 2027-01-01: "Extend the sweep": some 60 GB stood there, second builds unused for days)
//   leftovers   what our own tests and scripts left in the temporary folder, by its name, 2 days old
//   node scripts/turnSweep.mjs --list          what it would take now, and why; deletes nothing
// What went is told in a line of `swept.jsonl`, beside the turns, which the overview reads (rust/overview/src/read/swept.rs).
import { spawn, spawnSync } from 'node:child_process';
import { appendFileSync, existsSync, lstatSync, readFileSync, readdirSync, renameSync, rmSync, statSync, statfsSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const GB = 2 ** 30;
const [HOUR, DAY] = [3600_000, 86_400_000];
/** What stays: GB of the cache, days since the last file written for the others; as usual, and with the disk under so many GB free (the marks of the overview's own notice, `marks` of rust/overview/src/read/machine.rs). */
export const USUAL = { cache: 8, builds: 3, trees: 3, leftovers: 2 };
export const LOW = { cache: 3, builds: 1, trees: 1, leftovers: 1 };
export const UNDER = { cache: 10, builds: 30, trees: 30, leftovers: 10 };
export const KINDS = Object.keys(USUAL);
/** A shader written so lately is a game's that runs. */
const FRESH_MS = 10 * 60_000;
/** Not looked into, under `stargate-build`: the owner's tickets and plan, the turns, what is kept for the friends and the tests, and what has a limit of its own. */
export const NEVER = ['overview', 'turns', 'tests-passed', 'answers', 'release', 'progress', 'laptop', 'sccache'];
/** How far down there a build is looked for: `<session>/<try>/target/<another machine's>`. */
const DEEP = 5;

/** The folder of the sessions' checkouts, from a script of one of them or of the main folder. */
const TREES = path.join(path.dirname(import.meta.dirname).split(/[\\/]\.claude[\\/]worktrees[\\/]/)[0], '.claude', 'worktrees');
/** Where the four are. In a trial, the turns in a folder of its own, only what `STARGATE_SWEEP` names: `cache`, `builds`, `trees` and `temp` in it; without it, nothing is swept. */
export function roots(dir, env = process.env) {
  if (env.STARGATE_SWEEP) return { cache: path.join(env.STARGATE_SWEEP, 'cache'), builds: path.join(env.STARGATE_SWEEP, 'builds'), trees: path.join(env.STARGATE_SWEEP, 'trees'), leftovers: path.join(env.STARGATE_SWEEP, 'temp') };
  if (env.STARGATE_TURNS) return undefined;
  return { cache: env.LOCALAPPDATA && path.join(env.LOCALAPPDATA, 'NVIDIA', 'DXCache'), builds: path.dirname(dir), trees: TREES, leftovers: os.tmpdir() };
}
const freeOf = (at) => { const s = statfsSync(at); return (s.bavail * s.bsize) / GB; };
/** What stays of a kind, by how much is free where it lies. */
export const limit = (kind, free) => (free < UNDER[kind] ? LOW : USUAL)[kind];

/** All that is under `at`, no link followed: its size, a file of two names counted once, and when the last file came; given up at the first one since `since`. */
export function weigh(at, since = Infinity) {
  let [size, last] = [0, 0];
  const twice = new Set();
  const look = (f) => {
    const s = lstatSync(f);
    if (s.isSymbolicLink()) return true;
    if (s.isDirectory()) return readdirSync(f).every((n) => look(path.join(f, n)));
    const [one, came] = [`${s.ino} ${s.size}`, Math.max(s.mtimeMs, s.birthtimeMs)];
    if (s.nlink < 2 || !twice.has(one)) size += s.size;
    if (s.nlink > 1) twice.add(one);
    last = Math.max(last, came);
    return came < since;
  };
  return { old: look(at), size, last };
}

/** Deletes a file or a folder; whether it is gone. A folder is put aside under another name first: Windows refuses that while a file in it is open, and who builds there meanwhile begins a new one. What could not go then
 *  has that name, and goes another time. */
const ASIDE = /^stargate-cleared-\d+-/;
export function away(at) {
  try {
    const aside = ASIDE.test(path.basename(at)) || !lstatSync(at).isDirectory() ? at : path.join(path.dirname(at), `stargate-cleared-${process.pid}-${path.basename(at)}`);
    if (aside !== at) renameSync(at, aside);
    rmSync(aside, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 });
    return true;
  } catch {
    return false; // (In use.)
  }
}

/** The driver's cache, the oldest first until `most` GB is left; one in use is passed over. `take` deletes one, and says whether it went. */
export function cache(dir, most, now, take) {
  const all = readdirSync(dir).map((n) => path.join(dir, n)).flatMap((at) => { const s = lstatSync(at, { throwIfNoEntry: false }); return s?.isFile() ? [{ at, size: s.size, last: s.mtimeMs }] : []; });
  let left = all.reduce((n, f) => n + f.size, 0);
  const why = `the oldest of ${(left / GB).toFixed(1)} GB, ${most} stay`;
  return all.sort((a, b) => a.last - b.last).filter((f) => {
    if (left <= most * GB || now - f.last < FRESH_MS || !take(Object.assign(f, { why }))) return false;
    left -= f.size;
    return true;
  });
}

const folders = (dir) => { try { return readdirSync(dir, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name); } catch { return []; } };
const read = (file) => { try { return readFileSync(file, 'utf8'); } catch { return ''; } };
/** Its folders for a kind of build (`live`), known by what cargo keeps there. */
const profile = (at) => ['.cargo-lock', '.fingerprint', 'deps'].some((n) => existsSync(path.join(at, n)));
/** Every kind of build in the folders cargo marked as its own. (Others mark theirs with the same file: it says by whom.) A folder that was there before cargo built in it gets no mark, as eight of the sessions' had not, the
 *  biggest among them; it is known by what cargo writes there of the compiler (the owner, 2026-12-30: "Yes, cover them"). */
export function profiles(builds) {
  const out = [];
  const look = (dir, deep) => {
    const own = /created by cargo/.test(read(path.join(dir, 'CACHEDIR.TAG'))) || /^\{"rustc_fingerprint":\d/.test(read(path.join(dir, '.rustc_info.json')));
    for (const n of folders(dir)) {
      const at = path.join(dir, n);
      if (profile(at)) own && out.push(at);
      else if (deep < DEEP && !n.startsWith('.') && !NEVER.includes(n.toLowerCase())) look(at, deep + 1);
    }
  };
  look(builds, 1);
  return out;
}

/** What cargo made in one: its own folders, and the programs it says so of, `desk.exe` by `desk.d`. A copy kept beside them, a picture or a world is not its. (What says that a crate is built goes first: a folder cleared by
 *  halves is built again, never trusted.) */
const PARTS = ['.fingerprint', 'build', 'deps', 'examples', 'incremental'];
export function pieces(at) {
  const all = readdirSync(at, { withFileTypes: true });
  const base = (n) => n.split('.')[0].replaceAll('-', '_');
  const told = new Set(all.filter((d) => d.isFile() && /^[^.]+\.d$/.test(d.name)).map((d) => base(d.name)));
  const made = (d) => (d.isDirectory() ? PARTS.includes(d.name) || ASIDE.test(d.name) : d.isFile() && /^[^.]+\.(d|exe|pdb|rlib|rmeta|wasm|lib|dll|dll\.lib|dll\.exp)$/.test(d.name) && told.has(base(d.name)));
  return all.filter(made).map((d) => d.name).sort((a, b) => (b === PARTS[0]) - (a === PARTS[0]));
}

/** The same in each checkout of a session under `trees`, in its `rust/target` alone, which git leaves out. Not where that is a link; nor where `rust/tools/dev.ps1` runs the game from, which has its copies there
 *  (`dev-run`): what the owner starts is built and opened so. */
export function ofTrees(trees) {
  const real = (at) => lstatSync(at, { throwIfNoEntry: false })?.isDirectory() === true;
  return folders(trees).map((n) => path.join(trees, n)).filter((at) => existsSync(path.join(at, '.git')) && existsSync(path.join(at, 'rust', 'Cargo.toml')) && real(path.join(at, 'rust')))
    .map((at) => path.join(at, 'rust', 'target')).filter((at) => real(at) && !existsSync(path.join(at, 'dev-run'))).flatMap(profiles);
}

const plain = (p) => p.replaceAll('\\', '/').replace(/^\/([a-z])\//i, '$1:/').toLowerCase();
const inside = (p, dir) => p === dir || p.startsWith(`${dir}/`);
/** Why a build is left alone, old as it is: a job that runs or waits names its folder; one that names none is of its session or its checkout, or speaks of it; a program runs from it. */
export function used(at, builds, jobs, programs) {
  const [p, all] = [plain(at), plain(builds)];
  const top = p.slice(all.length + 1).split('/')[0];
  if (jobs.some((t) => (t.targets ?? []).some((d) => inside(p, plain(d))))) return 'a job builds there';
  if (jobs.some((t) => !t.targets && (t.who === top || (t.root && inside(plain(t.root), `${all}/${top}`)) || `${plain(t.what ?? '')} `.match(/[a-z]:\/[^\s"';]+/g)?.some((w) => inside(w, `${all}/${top}`))))) return 'its session has a job';
  if (programs.some((w) => inside(plain(w), p))) return 'a program runs from it';
  return undefined;
}

/** The builds nobody wrote in for `most` days. `jobs()` and `programs()`, those there are, the jobs asked again before each; undefined, not known, and none goes. */
export function builds(dir, most, now, take, { jobs, programs, says = () => {} }, of = profiles) {
  const out = [];
  for (const at of of(dir)) {
    try {
      const { old, last, size: whole } = weigh(at, now - most * DAY);
      if (!old || !last) continue;
      const [all, open] = [jobs(), programs()];
      const why = all && open ? used(at, dir, all, open) : 'what runs is not known';
      const parts = pieces(at).map((n) => ({ at: path.join(at, n), size: weigh(path.join(at, n)).size }));
      if (!parts.length) continue;
      if (why) { says(at, why, whole); continue; }
      const went = parts.filter(take).reduce((n, p) => n + p.size, 0);
      // (No more than all of it: a program and its other name in `deps` are one file.)
      if (went) out.push({ at, size: Math.min(went, whole), last, why: `built last ${days(now - last)} ago, ${most} stay` });
    } catch { /* written or taken away meanwhile: another time */ }
  }
  return out;
}

/** The names our own tests and scripts give in the temporary folder, each with the tail it is given: mkdtemp's six letters (a word of six small ones is none), or a program's number. Those named by a word anybody
 *  might use (`share-`, `laptop-`, `drive-`...) are left out: not surely ours. */
const SIX = ['docs-check', 'merge-docs', 'release-test', 'rust-tests', 'rust-tests-log', 'rust-tests-test', 'showref', 'turn-pictures', 'turn-renew', 'turn-sweep', 'turn-tests', 'workflow-hook',
  ...['approach', 'desktop', 'frame', 'land', 'look', 'page', 'shot', 'sound', 'symbols', 'web'].map((n) => `stargate-${n}`)];
const OVERVIEW = 'asked|converted|copies|early|friends|git|gone|handed|loads|logs|long|many|mode|numbers|opening|own|past|pause|picture|pictured|pictured-same|pinned|pushed|record|runs|sessions|settled|swept|tickets|tokens';
const OURS = [
  new RegExp(`^(${SIX.join('|')})-(?=[a-z]*[A-Z0-9])[A-Za-z0-9]{6}$`),
  /^ascended (textures|heard) \d+$/,
  /^ascended-(saved|saved-cacti|tried|ships|ships-numbers|way|proposition)-\d+$/,
  /^ascended-(placed-\d+\.json|ride-\d+\.wav)$/,
  /^stargate-(away|checkouts|load|resume|runs|ships|stood|walked|walked-full|walked-many)-\d+$/,
  /^stargate-(driven|goals|places)-[a-z-]+-\d+$/,
  /^stargate-kept-\d+-[a-z-]+$/,
  /^desk-telemetry-\d+$/,
  /^frames-(test|shelf)-\d+-[a-z-]+$/,
  new RegExp(`^overview-(${OVERVIEW})-\\d+$`),
  /^overview-(still|laptop)-[a-z-]+-\d+$/,
  /^overview-apart-\d+\.txt$/,
  /^caches-tests-[0-9a-f]{8}$/,
];
export const ours = (name) => OURS.some((is) => is.test(name.replace(ASIDE, '')));

/** What they left there and nobody wrote in for `most` days. Never in the sessions' own work, `claude`, were that the temporary folder. */
export function leftovers(dir, most, now, take) {
  if (plain(dir).split('/').includes('claude')) return [];
  return readdirSync(dir).filter(ours).flatMap((n) => {
    const at = path.join(dir, n);
    try {
      const s = lstatSync(at);
      if (s.isSymbolicLink()) return [];
      const { old, size, last } = weigh(at, now - most * DAY);
      const since = last || Math.max(s.mtimeMs, s.birthtimeMs);
      const one = { at, size, last: since, why: `left by a test or a script, ${days(now - since)} old, ${most} stay` };
      return old && now - since > most * DAY && take(one) ? [one] : [];
    } catch {
      return []; // (Taken away meanwhile.)
    }
  });
}
const days = (ms) => `${(ms / DAY).toFixed(1)} days`;

/** The jobs there are, those that wait too; undefined, one could not be read. (A dead one's counts: its place goes at the next look of the turns.) */
export function jobs(dir) {
  const out = [];
  for (const f of readdirSync(dir).filter((f) => f.endsWith('.ticket'))) {
    for (let k = 0; ; k++) {
      try {
        out.push(JSON.parse(readFileSync(path.join(dir, f), 'utf8')));
        break;
      } catch (e) {
        if (e.code === 'ENOENT') break;
        if (k === 20) return undefined;
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 25);
      }
    }
  }
  return out;
}
/** Where the programs that run lie; undefined, Windows did not answer. */
function programs() {
  if (process.platform !== 'win32') return [];
  const out = spawnSync('powershell.exe', ['-NoProfile', '-Command', 'Get-CimInstance Win32_Process -Property ExecutablePath | ForEach-Object { $_.ExecutablePath }; exit 0'], { encoding: 'utf8', windowsHide: true, timeout: 60_000 }); // (Get-Process took ten times as long, and forty seconds on a full computer.)
  const all = out.status === 0 ? out.stdout.split(/\r?\n/).filter(Boolean) : [];
  return all.length ? all : undefined;
}

/** Goes through the four, `take` for each thing; what went, by kind. One that fails says nothing of the next. */
export function sweep(at, dir, now, take, more = {}) {
  let open;
  const about = { jobs: () => jobs(dir), programs: () => (open ??= programs()), ...more };
  const does = { cache, builds, trees: (...a) => builds(...a, ofTrees), leftovers };
  return Object.fromEntries(KINDS.map((kind) => {
    try {
      return [kind, at[kind] && existsSync(at[kind]) ? does[kind](at[kind], limit(kind, (more.free ?? freeOf)(at[kind])), now, take, about) : []];
    } catch {
      return [kind, []];
    }
  }));
}
/** The same, and first what the last one had begun on a disk that was low and was cut off in: by that moment and its days, or the others it had found would wait for three (2027-01-01: two of four were left so).
 *  `whole`, told at the end: nothing stopped it, and its mark goes. */
export function goesOn(at, dir, now, take, more = {}, whole = () => true) {
  const mark = path.join(dir, 'sweep-begun.json');
  let left;
  try { left = JSON.parse(read(mark)); } catch { /* none was cut off */ }
  const free = more.free ?? freeOf;
  const first = left && sweep(Object.fromEntries(left.low.map((k) => [k, at[k]])), dir, left.at, take, { ...more, free: () => 0 });
  const low = ['builds', 'trees'].filter((k) => at[k] && existsSync(at[k]) && free(at[k]) < UNDER[k]);
  if (low.length && whole()) writeFileSync(mark, JSON.stringify({ at: now, low }));
  const gone = sweep(at, dir, now, take, more);
  if (whole()) rmSync(mark, { force: true });
  return first ? Object.fromEntries(KINDS.map((k) => [k, [...first[k], ...gone[k]]])) : gone;
}
const sum = (all) => all.reduce((n, f) => n + f.size, 0);
/** What went, as it is written down: when, how much of each kind in bytes, how many, and which builds. None, nothing did. */
export function line(gone, at, now, took) {
  if (!KINDS.some((k) => gone[k].length)) return undefined;
  const of = (f) => Object.fromEntries(KINDS.map((k) => [k, f(gone[k])]));
  const named = (k) => gone[k].map((b) => path.relative(at[k], b.at).replaceAll('\\', '/'));
  return { at: now, took, freed: of(sum), many: of((all) => all.length), builds: named('builds'), trees: named('trees') };
}

/** Whether it is an hour since the last one, said to one alone: all that read the same mark ask for the same file, which one of them can make. */
export function due(dir, now) {
  const mark = path.join(dir, 'swept.json');
  let last = 0;
  try { last = JSON.parse(read(mark)).at; } catch { /* never yet, or being written: then its file is taken */ }
  if (now - last < HOUR) return false;
  const claim = path.join(dir, `swept-after-${last}`);
  try {
    writeFileSync(claim, '', { flag: 'wx' });
  } catch {
    // (Whoever had it fell before it wrote the mark: the next one may.)
    const s = statSync(claim, { throwIfNoEntry: false });
    if (s && now - s.mtimeMs > HOUR) rmSync(claim, { force: true });
    return false;
  }
  writeFileSync(mark, JSON.stringify({ at: now }));
  for (const f of readdirSync(dir)) if (/^swept-after-\d+$/.test(f) && f !== path.basename(claim)) rmSync(path.join(dir, f), { force: true });
  return true;
}

/** As the job `me` starts: begun beside it, never waited for, whatever happens; not for a timing nor for the owner's own game. */
export function sweeps(me, dir, now = Date.now()) {
  try {
    if (me.timing || me.play || !roots(dir) || !due(dir, now)) return false;
    spawn(process.execPath, [import.meta.filename, `--go=${dir}`], { detached: true, stdio: 'ignore', windowsHide: true }).on('error', () => {}).unref();
    return true;
  } catch {
    return false;
  }
}

function go(dir) {
  // (After everything else that runs.)
  os.setPriority(os.constants.priority.PRIORITY_LOW);
  const [at, began] = [roots(dir), Date.now()];
  // (Nothing goes on beside a timing, nor the owner's game: the rest another time.)
  const quiet = () => jobs(dir)?.some((t) => t.started && t.timing) === false;
  let stopped = false;
  const gone = goesOn(at, dir, began, (f) => (quiet() ? away(f.at) : ((stopped = true), false)), {}, () => !stopped);
  const said = line(gone, at, began, Date.now() - began);
  if (said) appendFileSync(path.join(dir, 'swept.jsonl'), `${JSON.stringify(said)}\n`);
}

function list(dir) {
  const [at, began] = [roots(dir), Date.now()];
  if (!at) return console.log('the turns are in a folder of their own (STARGATE_TURNS): nothing is swept without STARGATE_SWEEP');
  const size = (b) => (b >= GB / 10 ? `${(b / GB).toFixed(1)} GB` : `${(b / 2 ** 20).toFixed(1)} MB`);
  const left = { builds: [], trees: [] };
  const gone = sweep(at, dir, began, () => true, { says: (p, why, n) => { const k = inside(plain(p), plain(at.trees)) ? 'trees' : 'builds'; left[k].push(`  ${size(n).padStart(9)}  ${path.relative(at[k], p)}: old, but left alone, ${why}`); } });
  for (const kind of KINDS) {
    const all = gone[kind].sort((a, b) => b.size - a.size);
    const free = at[kind] && existsSync(at[kind]) ? `, ${Math.round(freeOf(at[kind]))} GB free there` : ', not there';
    console.log(`${kind}: ${all.length} to go, ${size(sum(all))} (${at[kind]}${free})`);
    for (const f of all.slice(0, 25)) console.log(`  ${size(f.size).padStart(9)}  ${path.relative(at[kind], f.at)}: ${kind === 'cache' ? `${days(began - f.last)} old, ` : ''}${f.why}`);
    if (all.length > 25) console.log(`  and ${all.length - 25} more`);
    if (left[kind]?.length) console.log(left[kind].join('\n'));
  }
  console.log(`looked at in ${((Date.now() - began) / 1000).toFixed(1)} s; nothing was deleted`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const to = process.argv.find((a) => a.startsWith('--go='))?.slice(5);
  if (to) go(to);
  else if (process.argv.includes('--list')) import('./turn.mjs').then((t) => list(t.folder())); // (Not waited for: it asks for this file, which would then never be done.)
  else console.log('--list: what it would take now, and why');
}
