// The Rust game's tests, but those that would only say again what they said (the owner, 2026-12-28; docs/workflow/15-tests-not-run-twice.md). A test program is left out
// when nothing it is built from or reads has changed since it last passed, whichever session ran it, in whatever folder. From the folder of the branch, in a turn:
//   node scripts/rustTests.mjs desk:rings,sea world forms:cacti desk:lib     (a crate whole, or its programs named)
//   node scripts/rustTests.mjs quick                                         (the quick ones, as a piece is handed over: some four minutes)
//   node scripts/rustTests.mjs long                                          (every one of the game's and the editor's: the night's round)
//   node scripts/rustTests.mjs --again desk:hud                              (after a mend: what of the last run here failed or had not run, and what is named with it)
//   ... --all: every one, passed or not; --list: what would run and how long, no turn needed; --foretell: the same in figures, for the turns (scripts/turnTests.mjs)
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, closeSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, openSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { DOUBT, SHUT, begin, cargo, cut, doubtful, isLost, laptop, loses, lots, needs, over as overThere } from './laptop.mjs';
import { cards, keepCard } from './laptopCard.mjs';
import { tells } from './laptopThere.mjs';
import { folder } from './turn.mjs';
import { tell as tellTurn } from './turnTests.mjs';

/** The night's round, by `merging` alone: whole crates, for a hand-over leaves to it all that is not its own (the owner, 2027-01-01; docs/workflow/15-tests-not-run-twice.md). */
export const LONG = ['rules', 'sim', 'ui', 'sound', 'forms', 'world', 'draw', 'frames', 'ascended', 'desk'];
/** The quick ones a piece is handed over with, beside its own. */
export const QUICK = ['rules', 'sim', 'ui', 'draw:lib', 'desk:lib'];
/** The words asked for, "long" and "quick" by what they are. */
export const spelled = (words) => words.flatMap((w) => (w === 'long' ? LONG : w === 'quick' ? QUICK : [w]));
/** Those that draw or open whole worlds: one test at a time, or eight worlds fill the card. */
const ALONE = new Set(['desk', 'ascended', 'draw', 'frames']);
/** A pass is trusted so long, days: the driver, the system and what is in no file of ours change too. */
const DAYS = 7;

/** Every file as it is in the folder now, changed or new ones too: path to the hash of what it holds. */
export function treeOf(root) {
  const git = (args, env) => execFileSync('git', args, { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28, env: { ...process.env, ...env }, stdio: ['ignore', 'pipe', 'ignore'] });
  const dir = mkdtempSync(path.join(os.tmpdir(), 'rust-tests-'));
  try {
    // (An index of its own: the folder's is never touched.)
    const index = path.join(dir, 'index');
    copyFileSync(git(['rev-parse', '--path-format=absolute', '--git-path', 'index']).trim(), index);
    git(['add', '-A'], { GIT_INDEX_FILE: index });
    const files = new Map();
    for (const line of git(['ls-files', '-s', '-z'], { GIT_INDEX_FILE: index }).split('\0')) {
      const m = /^\d+ (\w+) \d\t(.*)$/s.exec(line);
      if (m) files.set(m[2], m[1]);
    }
    return files;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

/** Our crates from cargo's own word: `{ name: { dir, on, dev, units } }`, `dir` from the repository's root. */
export function cratesOf(meta, root) {
  const at = (p) => path.relative(root, p).replaceAll('\\', '/');
  const ours = new Set(meta.packages.map((p) => p.name));
  return Object.fromEntries(meta.packages.map((p) => {
    const on = (dev) => [...new Set(p.dependencies.filter((d) => ours.has(d.name) && d.path && (d.kind === 'dev') === dev).map((d) => d.name))];
    const units = p.targets.flatMap((t) => (t.test === false ? [] : t.kind.includes('test') ? [t.name] : t.kind.some((k) => /lib$/.test(k)) ? ['lib'] : t.kind.includes('bin') ? [`bin-${t.name}`] : []));
    return [p.name, { dir: at(path.dirname(p.manifest_path)), on: on(false), dev: on(true), units }];
  }));
}

/** A crate and all it rests on, its tests' own needs too. */
function closure(crates, name) {
  const seen = new Set([name]);
  const ahead = [...crates[name].on, ...crates[name].dev];
  while (ahead.length) {
    const n = ahead.pop();
    if (seen.has(n)) continue;
    seen.add(n);
    ahead.push(...crates[n].on);
  }
  return seen;
}

const isDoc = (f) => /\.md$/i.test(f);

/** The tree looked up by folder, and what each file of Rust names, each worked out once for all the programs asked about. */
export function shelf(crates, tree, read) {
  const dirs = new Map();
  for (const f of tree.keys()) for (let at = f.lastIndexOf('/'); at > 0; at = f.lastIndexOf('/', at - 1)) {
    const d = f.slice(0, at);
    if (dirs.has(d)) dirs.get(d).push(f); else dirs.set(d, [f]);
  }
  const under = (d) => dirs.get(d) ?? [];
  const homes = new Set(Object.values(crates).map((c) => c.dir));
  const rust = path.posix.dirname([...homes][0]);
  const all = under(rust).filter((g) => !isDoc(g) && !g.startsWith(`${rust}/docs/`) && !/\/(tests|examples)\//.test(g));
  const told = new Map();
  /** What a file reads by its own words: what it names in quotes and is there, a folder as all it holds. Too much rather than too little. */
  const named = (f) => {
    if (told.has(f)) return told.get(f);
    const got = new Set();
    const text = read(f);
    const own = [...homes].find((d) => f.startsWith(`${d}/`));
    // (One that goes through the crates' folders by itself reads any of them; a build.rs lists the crates its own rests on, all there already.)
    if (!f.endsWith('/build.rs') && /CARGO_MANIFEST_DIR[^;]*join\("\.\."\);/.test(text) && text.includes('read_dir(&root)')) for (const g of all) got.add(g);
    for (const [, said] of text.matchAll(/"([^"\n\\]*\/[^"\n\\]*)"/g)) {
      const to = said.split('{')[0].replace(/^\//, '');
      if (!to || /^[a-z]+:\/\//.test(to)) continue;
      for (const base of [own, path.posix.dirname(f), rust]) {
        if (!base) continue;
        const p = path.posix.normalize(`${base}/${to}`).replace(/\/$/, '');
        if (p === rust || p === '.' || p.startsWith('..')) continue;
        if (tree.has(p)) got.add(p);
        else if (!homes.has(p)) for (const g of under(p)) if (!isDoc(g)) got.add(g);
      }
    }
    told.set(f, [...got]);
    return told.get(f);
  };
  return { crates, tree, rust, under, named };
}

/** Every file a test program is built from or reads. */
export function inputs({ crates, tree, rust, under, named }, name, unit) {
  const got = new Set();
  const ahead = [];
  const add = (f) => {
    if (got.has(f) || !tree.has(f)) return;
    got.add(f);
    if (f.endsWith('.rs')) ahead.push(f);
  };
  for (const f of ['Cargo.toml', 'Cargo.lock', '.cargo/config.toml', 'rust-toolchain.toml']) add(`${rust}/${f}`);
  for (const c of closure(crates, name)) {
    const { dir } = crates[c];
    for (const f of under(dir)) {
      const own = f.slice(dir.length + 1);
      if (isDoc(f) || /^(examples|benches)\//.test(own)) continue;
      // (Of the tests: the program's own file, and what lies in folders beside it, which all may share.)
      if (own.startsWith('tests/') && (c !== name || (!own.slice(6).includes('/') && own !== `tests/${unit}.rs`))) continue;
      add(f);
    }
  }
  while (ahead.length) for (const g of named(ahead.pop())) add(g);
  return [...got].sort();
}

/** What it all comes to: the same for the same files, wherever they are. */
export function print(files, tree, tool) {
  const h = createHash('sha256').update(tool);
  for (const f of files) h.update(`\0${f} ${tree.get(f)}`);
  return h.digest('hex').slice(0, 24);
}

/** What was asked for: `[crate, unit]` each. */
export function asked(words, crates) {
  const out = [];
  for (const w of spelled(words)) {
    const [name, some] = w.split(':');
    if (!crates[name]) throw new Error(`no crate ${name}: ${Object.keys(crates).join(', ')}`);
    for (const u of some ? some.split(',') : crates[name].units) {
      if (!crates[name].units.includes(u)) throw new Error(`${name} has no test program ${u}: ${crates[name].units.join(', ')}`);
      if (!out.some(([a, b]) => a === name && b === u)) out.push([name, u]);
    }
  }
  return out;
}

/** What cargo wrote, by test program: `{ unit: { done, ok, seconds, passed, said } }`; `done`, it came to its end. */
export function results(text) {
  const out = {};
  let at;
  for (const line of text.split(/\r?\n/)) {
    const run = /^\s*Running (?:unittests )?(\S+) \((?:.*[\\/])?([^\\/]+?)-[0-9a-f]{16}(?:\.exe)?\)/.exec(line);
    if (run) {
      const file = run[1].replaceAll('\\', '/');
      const unit = file.startsWith('tests/') ? run[2] : /(^|\/)lib\.rs$/.test(file) ? 'lib' : `bin-${run[2]}`;
      at = out[unit] = { done: false, ok: false, seconds: 0, passed: 0, said: [] };
      continue;
    }
    if (!at) continue;
    const end = /^test result: (\w+)\. (\d+) passed;.* finished in ([\d.]+)s/.exec(line);
    if (end) Object.assign(at, { done: true, ok: end[1] === 'ok', passed: Number(end[2]), seconds: Number(end[3]) });
    else at.said.push(line);
  }
  return out;
}

/** Of a failed one: which test, and the lines from where it stopped. */
function why(said) {
  const out = [];
  let left = 0;
  for (const l of said) {
    if (/ --- FAILED|\.\.\. FAILED|panicked at/.test(l)) left = /panicked/.test(l) ? 4 : 1;
    if (left-- > 0 && l.trim()) out.push(`    ${l.slice(0, 300)}`);
  }
  return out.slice(0, 30);
}

const long = (s) => (s < 90 ? `${Math.round(s)} s` : `${Math.round(s / 60)} min`);

/** The passes kept: a folder a program, a file a pass, named by its print. */
function kept(dir, name, unit) {
  const at = path.join(dir, `${name}-${unit}`);
  const of = existsSync(at) ? readdirSync(at).filter((f) => f.endsWith('.json')) : [];
  const all = of.flatMap((f) => { try { return [{ ...JSON.parse(readFileSync(path.join(at, f), 'utf8')), print: f.slice(0, -5) }]; } catch { return []; } }).sort((a, b) => b.at - a.at);
  return { at, all };
}
export function passed(dir, name, unit, mark, now = Date.now()) {
  return kept(dir, name, unit).all.find((p) => p.print === mark && now - p.at < DAYS * 86_400_000);
}
export function keep(dir, name, unit, mark, told) {
  const { at, all } = kept(dir, name, unit);
  mkdirSync(at, { recursive: true });
  const next = path.join(at, `${mark}.${process.pid}.next`);
  writeFileSync(next, JSON.stringify(told));
  renameSync(next, path.join(at, `${mark}.json`));
  for (const old of all.filter((p) => p.print !== mark).slice(29)) rmSync(path.join(at, `${old.print}.json`), { force: true });
}

/** How long a program takes in the one place or the other, seconds: the middle one of its last five there, for the laptop takes from half to twice as long as this computer, and either varies as
 *  much by what runs beside (the owner, 2027-01-01: "look into our job time estimates"; by the very last one, wherever that was, until then: docs/workflow/1-a-turn.md). Never there, by the other's. */
export function usually(all, away = false) {
  const there = all.filter((p) => Boolean(p.away) === away);
  const of = (there.length ? there : all).slice(0, 5).map((p) => p.seconds).sort((a, b) => a - b);
  return of[Math.floor(of.length / 2)];
}
/** One of a crate none of whose programs was ever seen to pass, seconds. */
const NEW = 30;
/** What `todo` comes to but those that `ran`: ms by their usual times (`last`), one never seen by its crate's middle one (`crate`); how many crates are not begun, each to be built before its
 *  first; `unsure`, most of them nothing is known of. */
export function stillTo(todo, ran = new Set()) {
  const over = (t) => ran.has(`${t.name}:${t.unit}`);
  const begun = new Set(todo.filter(over).map((t) => t.name));
  const blind = todo.filter((t) => t.last === undefined && t.crate === undefined).length;
  return { ...(2 * blind > todo.length ? { unsure: true } : {}), left: Math.round(1000 * todo.filter((t) => !over(t)).reduce((s, t) => s + (t.last ?? t.crate ?? NEW), 0)), crates: new Set(todo.map((t) => t.name).filter((n) => !begun.has(n))).size };
}

/** The last run of a folder, its programs each as it ended: `{ at, all: { 'crate:unit': 'passed' | 'failed' | 'asked' } }`; undefined, none kept, or older than a pass is trusted. */
const lastOf = (dir, root) => path.join(dir, 'last', `${createHash('sha256').update(path.resolve(root).toLowerCase()).digest('hex').slice(0, 16)}.json`);
export function lastRun(dir, root, now = Date.now()) {
  try {
    const last = JSON.parse(readFileSync(lastOf(dir, root), 'utf8'));
    return now - last.at < DAYS * 86_400_000 ? last : undefined;
  } catch {
    return undefined;
  }
}
export function keepRun(dir, root, all, now = Date.now()) {
  const file = lastOf(dir, root);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(`${file}.${process.pid}.next`, JSON.stringify({ at: now, all }));
  renameSync(`${file}.${process.pid}.next`, file);
}
/** What a run begins with, `asked` as 'crate:unit': one that asks for no more than the last did, where something of it is still to pass, goes on with it; else a new one. */
export function goesOn(last, asked) {
  const more = last && Object.values(last.all).some((s) => s !== 'passed') && asked.every((a) => a in last.all);
  return { ...(more ? last.all : {}), ...Object.fromEntries(asked.map((a) => [a, 'asked'])) };
}
/** After a mend: what is run again, and what passed before it and is not. */
export function again(last, named) {
  const all = Object.entries(last.all);
  const runs = [...new Set([...all.filter(([, s]) => s !== 'passed').map(([a]) => a), ...named])];
  return { runs, before: all.map(([a]) => a).filter((a) => !runs.includes(a)) };
}

async function main(args) {
  const words = args.filter((a) => !a.startsWith('--'));
  const odd = args.find((a) => a.startsWith('--') && !['--all', '--list', '--foretell', '--again'].includes(a));
  const mended = args.includes('--again');
  if ((!words.length && !mended) || odd) throw new Error(`${odd ? `${odd}? ` : ''}what to test: quick, long, or crates and their programs (desk:rings,sea world); --again, --all, --list`);
  const foretell = args.includes('--foretell');
  const list = args.includes('--list') || foretell;
  if (!list && !process.env.STARGATE_TURN) throw new Error('tests take a turn: node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=tests --for="..." -- node scripts/rustTests.mjs ... (--list needs none)');
  const root = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
  const rust = path.join(root, 'rust');
  const crates = cratesOf(JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--no-deps', '--offline'], { cwd: rust, encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'ignore'] })), root);
  const tool = execFileSync('rustc', ['-V'], { cwd: rust, encoding: 'utf8' }).trim();
  const dir = path.join(path.dirname(folder()), 'tests-passed');
  const texts = new Map();
  const read = (f) => { if (!texts.has(f)) texts.set(f, readFileSync(path.join(root, f), 'utf8')); return texts.get(f); };
  const marks = () => { const s = shelf(crates, treeOf(root), read); return (name, unit) => print(inputs(s, name, unit), s.tree, tool); };

  const mark = marks();
  const todo = [];
  let saved = 0;
  let left = 0;
  const last = lastRun(dir, root) ?? (mended && words.length ? { all: {} } : undefined);
  if (mended && !last) throw new Error('--again: no run of this folder is kept, name what to test');
  // (A program of the last run that is there no more is left out.)
  const there = ([name, unit]) => crates[name]?.units.includes(unit);
  const { runs, before } = mended ? again(last, asked(words, crates).map((a) => a.join(':'))) : { runs: asked(words, crates).map((a) => a.join(':')), before: [] };
  const run = mended ? { ...last.all, ...Object.fromEntries(runs.map((a) => [a, 'asked'])) } : goesOn(last, runs);
  for (const [name, unit] of runs.map((a) => a.split(':')).filter(there)) {
    const m = mark(name, unit);
    const was = args.includes('--all') ? undefined : passed(dir, name, unit, m);
    const { all } = kept(dir, name, unit);
    const [here, there] = [usually(all), usually(all, true)];
    const last = process.env.STARGATE_AWAY ? there : here;
    if (was) { left++; run[`${name}:${unit}`] = 'passed'; saved += was.seconds; if (list && !foretell) console.log(`  as it was  ${name}:${unit}, passed ${new Date(was.at).toLocaleString('sv').slice(0, 16)} by ${was.who}`); }
    else { todo.push({ name, unit, mark: m, last, there }); if (list && !foretell) console.log(`  to run     ${name}:${unit}${last === undefined ? '' : `, ${long(last)} as a rule`}`); }
  }
  for (const t of existsSync(dir) ? todo.filter((x) => x.last === undefined) : []) {
    const known = readdirSync(dir).filter((d) => d.startsWith(`${t.name}-`)).flatMap((d) => kept(dir, t.name, d.slice(t.name.length + 1)).all[0]?.seconds ?? []).sort((a, b) => a - b);
    if (known.length) t.crate = known[Math.floor(known.length / 2)];
  }
  if (foretell) {
    // (`there`, the same on the laptop.)
    console.log(JSON.stringify({ ...stillTo(todo), there: stillTo(todo.map((t) => ({ ...t, last: t.there }))).left }));
    return 0;
  }
  const known = todo.reduce((s, t) => s + (t.last ?? 0), 0);
  // (What passed and nothing has touched since is as good as run now.)
  const old = before.map((a) => a.split(':')).filter(there).filter(([name, unit]) => !passed(dir, name, unit, mark(name, unit))).map((a) => a.join(':'));
  if (old.length) console.log(`passed before the mend, not run since, to be told so to merging: ${old.join(', ')}`);
  if (!list) keepRun(dir, root, run);
  console.log(`${left} left out, unchanged since they passed (${long(saved)}); ${todo.length} to run${known ? `, some ${long(known)} by their usual times` : ''}`);
  if (list || !todo.length) return 0;

  // (In the laptop's place, the turn says so: what changed of the folder is sent there, and cargo runs there. docs/workflow/16-the-laptop.md.)
  const far = process.env.STARGATE_AWAY ? laptop(folder()) : undefined;
  const id = process.env.STARGATE_TICKET;
  const gone = async (why) => { loses(folder(), id, why); if (far) await overThere(far, root, id, 1, 5000); console.log(`[laptop] ${why}: the rest is done here`); return 1; };
  if (process.env.STARGATE_AWAY) {
    if (isLost(folder(), id)) return 1;
    if (!far) return gone('it was switched off');
    try {
      const { count, mb } = await begin(far, folder(), root, id, treeOf(root), tool);
      console.log(`[laptop] done there: ${count} files sent, ${mb.toFixed(1)} MB`);
    } catch (e) {
      return gone(e.message);
    }
  }
  const hears = far && tells(folder(), id);

  let doubt = false;
  const ran = new Set();
  const of = stillTo(todo).crates;
  const still = () => needs(todo.filter((t) => !ran.has(`${t.name}:${t.unit}`)).map((t) => `${t.name}:${t.unit}`), '', cards(folder(), root));
  const tellLeft = () => tellTurn(folder(), process.env.STARGATE_TICKET, { at: Date.now(), of, ...(far && { needs: still() }), ...stillTo(todo, ran) });
  tellLeft();
  const logs = mkdtempSync(path.join(os.tmpdir(), 'rust-tests-log-'));
  let wrong = 0;
  for (const [k, some] of (far ? lots(todo) : [...new Set(todo.map((t) => t.name))].map((n) => todo.filter((t) => t.name === n))).entries()) {
    const [{ name }] = some;
    // (Its card there says what it takes from here on.)
    if (far && k) try { await begin(far, folder(), root, id, treeOf(root), tool, { big: still().big || undefined, draws: still().draws || undefined }); } catch (e) { return gone(e.message); }
    const flags = some.flatMap(({ unit }) => (unit === 'lib' ? ['--lib'] : unit.startsWith('bin-') ? ['--bin', unit.slice(4)] : ['--test', unit]));
    const log = path.join(logs, `${name}${k || ''}.txt`);
    // (Both of cargo's voices to one file, so that each result stays under its program's name.)
    const fd = openSync(log, 'a');
    const words = ['test', '--profile', 'live', '--no-fail-fast', '-p', name, ...flags, ...(ALONE.has(name) ? ['--', '--test-threads=1'] : [])];
    const child = far ? cargo(far, root, id, words) : spawn('cargo', words, { cwd: rust, stdio: ['ignore', fd, fd], env: { RUST_TEST_THREADS: '8', ...process.env } });
    if (far) for (const from of [child.stdout, child.stderr]) from.on('data', (d) => { appendFileSync(log, d); hears(d.toString('latin1'), name); });
    const late = far && setTimeout(() => child.kill(), Number(process.env.STARGATE_AWAY)); // Not an animation: a script's own wait.
    closeSync(fd);
    const over = new Promise((ok) => { child.on('error', () => ok(-1)); child.on('close', ok); });
    const told = new Set();
    /** Those that ended since the last time, told and kept as they come: a run stopped half way loses only the one it was at. */
    const tell = (all) => {
      const got = results(readFileSync(log, 'utf8'));
      const next = some.filter(({ unit }) => !told.has(unit) && (all || got[unit]?.done));
      if (!next.length) return got;
      // (Read again: what was changed while they ran has not been tested.)
      texts.clear();
      const now = marks();
      for (const { unit, mark: m } of next) {
        told.add(unit);
        ran.add(`${name}:${unit}`);
        const r = got[unit];
        if (!r) { wrong++; console.log(`  NOT RUN  ${name}:${unit}`); continue; }
        const same = now(name, unit) === m;
        console.log(`  ${r.ok ? 'passed' : 'FAILED'}  ${name}:${unit}, ${r.passed} tests, ${long(r.seconds)}${same ? '' : ' (changed since: not kept)'}`);
        run[`${name}:${unit}`] = r.ok ? 'passed' : 'failed';
        if (!r.ok) { wrong++; console.log(why(r.said).join('\n')); }
        else if (same) keep(dir, name, unit, m, { at: Date.now(), who: process.env.STARGATE_TURN ?? 'a session', seconds: r.seconds, tests: r.passed, ...(far && { away: true }) });
      }
      keepRun(dir, root, run);
      tellLeft();
      return got;
    };
    // (What cannot be read just now is read the next time.)
    const often = setInterval(() => { try { tell(false); } catch { /* the next time */ } }, 30_000);
    const code = await over;
    clearInterval(often);
    clearTimeout(late);
    if (far && cut(code, readFileSync(log, 'utf8'))) {
      tell(false);
      return gone(code === SHUT ? 'its own overview was closed' : 'it was cut off');
    }
    const got = tell(true);
    if (far) keepCard(folder(), name, readFileSync(log, 'utf8'), some.map((t) => t.unit).filter((u) => !got[u]?.ok));
    if (far && some.some(({ unit }) => !got[unit]?.ok) && doubtful(readFileSync(log, 'utf8'), name)) doubt = true;
    if (some.some(({ unit }) => !got[unit])) console.log(readFileSync(log, 'utf8').split(/\r?\n/).filter((l) => /^error/.test(l)).slice(0, 8).join('\n'));
  }
  if (doubt) return gone(DOUBT);
  if (far && wrong) console.log('[laptop] it failed there, and would here: a sum, not a time nor a picture. STARGATE_HERE=1 before the command runs it here');
  console.log(wrong ? `${wrong} wrong; all they said: ${logs}` : 'all passed');
  if (!wrong) rmSync(logs, { recursive: true, force: true });
  return wrong ? 1 : 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try { process.exitCode = await main(process.argv.slice(2)); } catch (e) { console.error(e.message); process.exitCode = 2; }
}
