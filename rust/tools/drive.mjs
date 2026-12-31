// Orders given to a copy of the game or of the Ascended Editor that is open, and its answers (rust/docs/recipes/driving-an-open-copy.md).
//   node tools/drive.mjs <folder> --open=<its .exe> [its options]     opened, driven from that folder; back once its world is in (in a turn, which it keeps until it is closed)
//   ... --do=<file>     and these orders done in it, a line each: read before it is opened (a line wrong: said, and nothing opened), closed after, whatever goes wrong
//   node tools/drive.mjs <folder> 'click "Page"' 'wait settled' screen     an order each, done in turn; none: a line each from the standard input
//   node tools/drive.mjs <folder> --build --do=<file>     in a turn: the game built (`--build=ascended`: the editor) in your own CARGO_TARGET_DIR, set aside so that your next
//                   build may begin, opened, that list done, closed; a build that fails: its errors, and nothing opened. In the place of `--open=`
//   a line `do "aboard"`     the orders of rust/looks/aboard.txt in its place: a short list for each main thing of the game, for all
//   ... --before=<.exe, or a name kept>     the same list in that one first, then in this one; each pair of pictures told by how much of it differs, those that do on one sheet.
//                   Its pictures are kept in <folder>/before: named again with the same folder, that one is opened only for views it has not taken yet
//   ... --keep=before     what was built kept under that name, the last one kept let go of; with no --do, that alone
//   ... --whole     all that each order said, with how long it took, in the place of the short answer (it is in answer.txt either way)
//   ... --most=600     how long its answer is waited for, s (110 if none: under the two minutes a command is given; 900 with --do); after it, it goes on by itself (with --do: closed)
// It ends with 0: all done; 1: one could not be done, those that hung on it left; 2: no copy is driven from there; 3: still at it.
import { spawn, spawnSync } from 'node:child_process';
import { closeSync, copyFileSync, existsSync, mkdirSync, openSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';
import * as turn from '../../scripts/turn.mjs';
import * as before from './before.mjs';
import { compared, pictures } from './paired.mjs';

const RUST = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const MOST = 110;
/** The same for a list done in a copy opened for it (`--do`), and how long it is given to close at the end, s. */
const DOES = 900;
const CLOSES = 15;
/** One that was closed may take so long to be gone, s: waited for before another is refused its place. */
const ENDS = 8;

/** The lists kept for all, one for each main thing of the game. */
const LOOKS = path.join(RUST, 'looks');
/** A list's lines, `do "aboard"` replaced by those of the shared list of that name, which may do others. */
export function whole_of(lines, from = LOOKS, within = []) {
  return lines.flatMap((line) => {
    const name = /^\s*do\s+"?([^"]+?)"?\s*$/i.exec(line)?.[1];
    if (!name) return [line];
    const file = path.join(from, `${name}.txt`);
    if (within.includes(name)) throw new Error(`do "${name}": it does itself (${[...within, name].join(', ')})`);
    if (!/^[\w -]+$/.test(name) || !existsSync(file)) {
      const there = existsSync(from) ? readdirSync(from).filter((f) => f.endsWith('.txt')).map((f) => `"${f.slice(0, -4)}"`) : [];
      throw new Error(`no list "${name}" in rust/looks: ${there.join(', ') || 'none'}`);
    }
    return whole_of(readFileSync(file, 'utf8').split(/\r?\n/), from, [...within, name]);
  });
}

/** What was asked for: the folder, the orders, what is to be opened and its own options. */
export function asked(args) {
  const [folder, ...rest] = args;
  if (!folder || folder.startsWith('--')) throw new Error('drive.mjs <folder> [orders] (what it takes: its first lines)');
  const open = rest.find((a) => a.startsWith('--open='))?.slice(7);
  const list = rest.find((a) => a.startsWith('--do='))?.slice(5);
  const named = (what) => rest.find((a) => a.startsWith(`--${what}=`))?.slice(what.length + 3);
  const build = rest.includes('--build') ? 'desk' : named('build');
  const [before, keep] = [named('before'), named('keep')];
  if (build !== undefined && (open || !['desk', 'ascended'].includes(build))) throw new Error('--build (the game) or --build=ascended (the editor), in the place of --open=<its .exe>');
  if (list !== undefined && !open && !build) throw new Error('--do=<file> goes with --build or --open=<its .exe>; to a copy already open: drive.mjs <folder> < <file>');
  if (before !== undefined && list === undefined) throw new Error('--before=<.exe> goes with --do=<file>: the list done in both');
  if (keep !== undefined && (!build || !/^[\w-]+$/.test(keep))) throw new Error('--keep=<a name> goes with --build');
  const most = Number(rest.find((a) => a.startsWith('--most='))?.slice(7) ?? (list ? DOES : MOST));
  if (!(most > 0)) throw new Error('--most=<seconds>');
  const left = rest.filter((a) => !/^--(open|most|do|build|before|keep)=|^--(whole|build)$/.test(a));
  const opens = Boolean(open || build);
  return { folder: path.resolve(folder), open, build, before, keep, list, most, whole: rest.includes('--whole'), orders: opens ? [] : left, options: opens ? left : [] };
}
/** Whose it is, from its `ready`: the program's number, none if nothing there runs. */
export function driven(folder, runs = alive) {
  let told;
  try {
    told = readFileSync(path.join(folder, 'ready'), 'utf8');
  } catch {
    return null;
  }
  const pid = Number(/^pid: (\d+)$/m.exec(told)?.[1]);
  return pid && runs(pid, folder) ? pid : null;
}
/** Whether it runs still. By its number alone a shut one seems to run once Windows has given its number to another program: Windows is asked whether
 *  `ready` is held, as the program holds it (desk/src/driven/files.rs). */
function alive(pid, folder) {
  if (process.platform === 'win32') {
    try {
      closeSync(openSync(path.join(folder, 'ready'), 'r+'));
      return false;
    } catch (e) {
      return e.code !== 'ENOENT';
    }
  }
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return e.code === 'EPERM';
  }
}
/** Whether the last one there closed by itself, left with no order, from what it printed. */
function alone(folder) {
  try {
    const said = readFileSync(path.join(folder, 'log.txt'), 'utf8').match(/^closed by itself: .*$/m)?.[0];
    return said ? ` (the last one there ${said}; 'stay 10' keeps one open ten minutes)` : '';
  } catch {
    return '';
  }
}
/** An answer's end: 0 all of it done, 1 not. */
export const ended = (answer) => (answer.startsWith('done') ? 0 : 1);

let sends = 0;
/** Its orders written whole, then its answer waited for, as long as it runs. (Files are taken by their names' order: the one sent first, first.) */
export async function sent(folder, orders, { most = MOST, runs = alive, whole = false } = {}) {
  const pid = driven(folder, runs);
  if (!pid) return { code: 2, answer: `no program is driven from ${folder}${alone(folder)}: --open=<its .exe> opens one\n` };
  const name = path.join(folder, `${Date.now()}-${String(sends++ % 1e6).padStart(6, '0')}-${process.pid}`);
  writeFileSync(`${name}.new`, `${orders.join('\n')}\n`);
  renameSync(`${name}.new`, `${name}.orders`);
  const began = Date.now() - 50;
  const until = Date.now() + most * 1000;
  while (!existsSync(`${name}.answer`)) {
    if (!runs(pid, folder)) return { code: 2, answer: `it is shut, or it fell${alone(folder)}: ${path.join(folder, 'log.txt')}\n` };
    if (Date.now() > until) return { code: 3, answer: `still at it after ${most} s; its answer will be ${name}.answer\n` };
    await wait(20);
  }
  let answer = readFileSync(`${name}.answer`, 'utf8');
  // (Written before the short one: this list's, unless none of it was done.)
  const all = path.join(folder, 'answer.txt');
  if (whole && existsSync(all) && statSync(all).mtimeMs >= began) answer = readFileSync(all, 'utf8');
  for (const end of ['taken', 'answer']) rmSync(`${name}.${end}`, { force: true });
  for (let k = 0; orders.at(-1)?.trim() === 'close' && runs(pid, folder) && k < 400; k++) await wait(25);
  return { code: ended(answer), answer };
}

/** Who times something now, of the turns held, but whoever works in this checkout: a copy open beside it spoils its figures. */
export function timing(tickets, here = path.dirname(RUST)) {
  const own = (t) => t.root && path.resolve(t.root) === path.resolve(here);
  return tickets.find((t) => t.timing && t.started && !own(t))?.who;
}
/** Who waits for the open copies to be closed before timing, this checkout's own apart (scripts/turn.mjs, `copies`). */
export function held(tickets, here = path.dirname(RUST)) {
  const own = (t) => t.root && path.resolve(t.root) === path.resolve(here);
  return tickets.find((t) => t.timing && !t.started && t.copies?.length && !own(t))?.who;
}
/** How many wait in line for a turn while this checkout's open copy holds one. */
export function behind(tickets, here = path.dirname(RUST)) {
  const own = tickets.some((t) => t.kept && t.root && path.resolve(t.root) === path.resolve(here));
  return own ? tickets.filter((t) => !t.started).length : 0;
}
function tickets() {
  try {
    return turn.read(turn.folder(), Date.now(), false);
  } catch {
    return []; // (No turns kept on this computer.)
  }
}

/** What was left there for the copy before, never taken or never read, taken away: its orders would be the new copy's first (ticket 110: a `close` shut it). */
export function cleared(folder) {
  for (const f of readdirSync(folder)) if (/^\d+-\d+-\d+\.(new|orders|taken|answer)$/.test(f)) rmSync(path.join(folder, f), { force: true });
}

/** A list as it is given to a copy opened for it: begun once its world is in, its end the copy's. */
export const whole = (list) => ['wait settled', ...list.filter((l) => l.trim() !== 'close'), 'close'];
/** That list done, and the copy closed whatever became of it: after `most` s a `close` alone, which goes before what is in hand; still there: ended (`ends`). */
export async function done(folder, list, { most = DOES, closes = CLOSES, runs = alive, ends = () => {}, whole: all = false } = {}) {
  const pid = driven(folder, runs);
  let { code, answer } = await sent(folder, whole(list), { most, runs, whole: all });
  if (code === 3) {
    const left = /answer will be (.+\.answer)$/m.exec(answer)?.[1];
    await sent(folder, ['close'], { most: closes, runs });
    if (left && existsSync(left)) answer += readFileSync(left, 'utf8');
  }
  for (let k = 0; pid && runs(pid, folder) && k < closes * 20; k++) await wait(50);
  if (pid && runs(pid, folder)) {
    ends(pid);
    return { code: code || 1, answer: `${answer}it did not close: ended\n` };
  }
  return { code, answer };
}

/** Where a copy opened for a list is to begin: what the program says of it (`--reads`), unless its caller chose. `{ options, list }`. */
export function begun(said, options, list) {
  const told = [...(said ?? '').matchAll(/^begins (--.*)$/gm)].map((m) => m[1].trim());
  if (!told.length || options.some((o) => /^--(at|from|spot|resume|from-report|from-run|gate|walk|fly|camera)\b/.test(o))) return { options, list };
  const named = (o) => o.split('=')[0];
  // (A spot has its world in it.)
  const over = new Set([...told.map(named), ...(told.some((o) => named(o) === '--spot') ? ['--world'] : [])]);
  const first = list.findIndex((l) => /^\s*world\b/i.test(l));
  // (Its first order is done by the opening itself: the world waited for in its place, not made twice.)
  const now = /^begins done/m.test(said) && first >= 0 ? list.with(first, 'wait settled') : list;
  return { options: [...options.filter((o) => !over.has(named(o))), ...told], list: now };
}

async function opened(folder, exe, options, most, { list: file, whole, begins }) {
  let list = file && readFileSync(file, 'utf8').split(/\r?\n/);
  if (file) {
    // (An older build knows no such option, and says something else: its list is read as it is given.)
    const said = reads(exe, file);
    if (said.startsWith('not all')) return { code: 1, answer: `nothing opened: ${said}` };
    ({ options, list } = begun(begins ?? said, options, list));
  }
  // (`--unseen`: with no screen, on the laptop, which has no turns to ask: scripts/laptopThere.mjs lets it in.)
  const alone = options.includes('--unseen');
  const who = !alone && timing(tickets());
  if (who) return { code: 1, answer: `${who} is timing now, and a copy open beside it spoils its figures: open yours once it is over (turn.mjs list)\n` };
  const there = driven(folder);
  if (there) return { code: 1, answer: `one is driven from ${folder} already (process ${there}): drive it, or close it\n` };
  // (Two sessions' at once, one while the owner has the turns in slow mode. One that was just closed is there still a second or two, its window gone.)
  const all = turn.gamesNow?.() ?? 1;
  let others = (!alone && turn.copies?.(turn.folder())) || [];
  for (let k = 0; others.length >= all && k < ENDS; k++) {
    await wait(1000);
    others = turn.copies(turn.folder());
  }
  if (others.length >= all) return { code: 1, answer: `open already: a copy of ${others.join(', and of ')}, ${all === 1 ? 'and one is at a time' : 'and two are at once at most'}: ask for yours in a turn of --kind=open, which waits for one to be closed (docs/WORKFLOW.md, 1)\n` };
  mkdirSync(folder, { recursive: true });
  cleared(folder);
  const prints = path.join(folder, 'log.txt');
  const log = openSync(prints, 'w');
  const child = spawn(path.resolve(exe), [`--drive=${folder}`, ...options], { cwd: RUST, detached: true, stdio: ['ignore', log, log] });
  let over = null;
  child.on('error', (e) => (over = e.message));
  child.on('exit', (code) => (over ??= `it ended with ${code}`));
  while (over === null && driven(folder) !== child.pid) await wait(50);
  if (over !== null) return { code: 1, answer: `${over}\n${readFileSync(prints, 'utf8').split('\n').slice(-12).join('\n')}` };
  child.unref();
  if (!alone) turn.copyOpened?.(child.pid, undefined, exe); // (Told to the turns: another session's timing waits until it is closed.)
  const { code, answer } = list ? await done(folder, list, { most, whole, ends: () => child.kill() }) : await sent(folder, [`wait settled ${most}`], { most });
  return { code, ran: true, answer: `${list ? 'was open' : 'open'}, process ${child.pid}, driven from ${folder}; what it prints: ${prints}\n${answer}` };
}

/** What a build that failed says, its errors alone: each from its first line to the empty one after it. */
export const errors = (said) => said.split(/\r?\n\r?\n/).map((part) => part.slice(Math.max(0, part.search(/^error/m)))).filter((part) => /^error/.test(part)).slice(0, 12).join('\n\n');
/** A program built in one's own folder: where it is, or what is wrong. */
function built(program) {
  const target = process.env.CARGO_TARGET_DIR;
  if (!target) return { wrong: 'your own CARGO_TARGET_DIR first: F:/devWeb/stargate-build/<name> (docs/WORKFLOW.md, 4)' };
  const { status, stderr, error } = spawnSync('cargo', ['build', '--profile', 'live', '-p', program], { cwd: RUST, encoding: 'utf8', maxBuffer: 1 << 28 });
  if (status !== 0) return { wrong: `not built, nothing opened\n${error?.message ?? (errors(stderr) || stderr.slice(-2000))}` };
  return { exe: path.join(path.resolve(target), 'live', program + (process.platform === 'win32' ? '.exe' : '')) };
}
/** Copied to a folder of its own, those that were there gone. */
function aside(exe, folder) {
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  const to = path.join(folder, path.basename(exe));
  copyFileSync(exe, to);
  return to;
}
const kept = () => path.join(path.resolve(process.env.CARGO_TARGET_DIR ?? '.'), 'kept');
/** What a program says of a list it is given (`--reads`). */
const reads = (exe, list) => spawnSync(path.resolve(exe), [`--reads=${path.resolve(list)}`], { cwd: RUST, encoding: 'utf8', timeout: 20_000 }).stdout ?? '';
/** What the one of before lacks of the list's pictures taken by it, and kept: `{ code, answer, now, of }`, `now` its clock, `of` the list's pictures. */
async function first(a, was, open) {
  const folder = path.join(a.folder, 'before');
  const kept = before.read(folder);
  const own = a.options.find((o) => o.startsWith('--now='));
  // (The clock the same in both, and at every run after; and going on.)
  const now = own ?? kept?.now ?? `--now=${Date.now()}`;
  const by = { exe: was, sum: before.sum(was), options: a.options.filter((o) => !/^--(who|now)=/.test(o)), now };
  const lines = readFileSync(a.list, 'utf8').split(/\r?\n/);
  const orders = before.facts(reads(a.open, a.list)).filter((o) => o.line !== 'close');
  // (A program that does not say what each order hangs on: the list whole.)
  const all = orders.length ? before.stretches(orders) : [{ all: true, context: [], lines, pictures: [] }];
  const of = orders.length ? all.flatMap((s) => s.pictures) : undefined;
  const { missing, why } = before.lacks(folder, kept, all, by);
  if (!missing.length) return { code: 0, now, of, answer: `before: all ${of.length} pictures kept, not opened\n` };
  if (!by.sum) return { code: 2, answer: `no such program: ${a.before} (nor one kept by that name: --build --keep=${a.before}), and ${missing.flatMap((s) => s.pictures).join(', ')} not kept from it\n` };
  mkdirSync(folder, { recursive: true });
  const list = path.join(folder, 'list.txt');
  writeFileSync(list, (missing.length === all.length ? lines : before.takes(all, missing)).join('\n'));
  before.clears(folder, missing);
  // (Both begin where this one's says: one of before may not say it.)
  const one = await open(folder, was, [...a.options, ...(own ? [] : [now, '--pace=1'])], a.most, { ...a, list, begins: reads(a.open, list) });
  if (one.ran && orders.length) before.keeps(folder, kept, missing.filter((s) => s.pictures.length), by, { whole: one.code < 2, day: new Date().toISOString().slice(0, 10) });
  const for_ = kept ? ` for ${missing.flatMap((s) => s.pictures).join(', ')}${why ? `: ${why}` : ''}` : '';
  return { code: one.code, now, of, answer: `before${for_}: ${one.answer}` };
}
/** The list done in the one of before, for what is not kept of it, then in this one, a folder each; then their pictures, pair by pair. `open`: how a copy is opened. */
export async function both(a, open = opened) {
  const was = existsSync(a.before) ? path.resolve(a.before) : path.join(kept(), a.before, path.basename(a.open));
  const far = apartNamed(readFileSync(a.list, 'utf8'));
  if (far) return { code: 1, answer: `${far}: a picture's name alone, with --before: each of the two has a folder of its own\n` };
  const { now, of, ...one } = await first(a, was, open);
  const [old, folder] = ['before', 'after'].map((name) => path.join(a.folder, name));
  if (one.code > 1 || !existsSync(old)) return one;
  if (existsSync(folder)) for (const f of pictures(folder)) rmSync(path.join(folder, f), { force: true });
  const two = await open(folder, a.open, a.options.includes(now) ? a.options : [...a.options, now, '--pace=1'], a.most, a);
  const [code, answer] = [Math.max(one.code, two.code), `${one.answer}after: ${two.answer}`];
  if (two.code > 1 || !existsSync(folder)) return { code, answer };
  return { code, answer: answer + compared(old, folder, path.join(a.folder, 'compared.png'), of) };
}
/** A picture asked for by its whole path, of a list: both would write it. */
export const apartNamed = (list) => /(?:^|\s)"?((?:[A-Za-z]:|[\\/])\S*\.png)/m.exec(list)?.[1];

async function main() {
  const a = asked(process.argv.slice(2));
  if (a.list) {
    const lines = readFileSync(a.list, 'utf8').split(/\r?\n/);
    const all = whole_of(lines);
    if (all.length !== lines.length) {
      mkdirSync(a.folder, { recursive: true });
      a.list = path.join(a.folder, 'whole-list.txt');
      writeFileSync(a.list, all.join('\n'));
    }
  }
  // (The turn is the laptop's: all of it is done there. What it cannot do is done here again, by the turn.)
  if (process.env.STARGATE_AWAY && a.build === 'desk' && a.list) {
    const { there } = await import('../../scripts/laptopDrive.mjs');
    mkdirSync(a.folder, { recursive: true });
    const did = await there(path.dirname(RUST), a.folder, readFileSync(a.list, 'utf8').split(/\r?\n/), [`--most=${a.most}`, ...(a.whole ? ['--whole'] : []), ...a.options]);
    process.stdout.write(did.wrong ? `not built, nothing opened\n${errors(did.wrong) || did.wrong.slice(-2000)}\n` : did.answer);
    process.exit(did.code);
  }
  if (a.build) {
    const { exe, wrong } = built(a.build);
    if (wrong) {
      console.log(wrong);
      process.exit(1);
    }
    if (a.keep) {
      rmSync(kept(), { recursive: true, force: true });
      console.log(`kept: ${aside(exe, path.join(kept(), a.keep))}`);
      if (!a.list) process.exit(0);
    }
    a.open = aside(exe, path.join(a.folder, 'program'));
  }
  const orders = whole_of(a.open || a.orders.length ? a.orders : readFileSync(0, 'utf8').split(/\r?\n/));
  const { code, answer } = a.before ? await both(a) : a.open ? await opened(a.folder, a.open, a.options, a.most, a) : await sent(a.folder, orders, a);
  process.stdout.write(answer);
  const now = a.open || orders.at(-1)?.trim() === 'close' ? [] : tickets();
  if (now.some((t) => t.play)) console.log(`the owner ${now.some((t) => t.play && t.started) ? 'is playing' : 'waits to play'}: shut this copy now ('close')`);
  else if (timing(now)) console.log(`${timing(now)} has begun a timing: shut this copy now ('close'), its figures are wrong beside it`);
  else if (held(now)) console.log(`${held(now)} waits to time something until the open copies are closed: shut this one as soon as you can ('close')`);
  else if (behind(now)) console.log(`${behind(now)} in line for a turn, and this copy holds one until it is closed: shut it as soon as you have done with it ('close')`);
  process.exit(code);
}
if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  main().catch((e) => {
    console.error(e.message);
    process.exit(1);
  });
}
