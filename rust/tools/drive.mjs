// Orders given to a copy of the game or of the Ascended Editor that is open, and its answers (rust/docs/recipes/driving-an-open-copy.md).
//   node tools/drive.mjs <folder> --open=<its .exe> [its options]     opened, driven from that folder; back once its world is in (in a turn, which it keeps until it is closed)
//   ... --do=<file>     and these orders done in it, a line each: read before it is opened (a line wrong: said, and nothing opened), closed after, whatever goes wrong
//   node tools/drive.mjs <folder> 'click "Page"' 'wait settled' screen     an order each, done in turn; none: a line each from the standard input
//   ... --whole     all that each order said, with how long it took, in the place of the short answer (it is in answer.txt either way)
//   ... --most=600     how long its answer is waited for, s (110 if none: under the two minutes a command is given; 900 with --do); after it, it goes on by itself (with --do: closed)
// It ends with 0: all done; 1: one could not be done, those that hung on it left; 2: no copy is driven from there; 3: still at it.
import { spawn, spawnSync } from 'node:child_process';
import { closeSync, existsSync, mkdirSync, openSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';
import * as turn from '../../scripts/turn.mjs';

const RUST = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const MOST = 110;
/** The same for a list done in a copy opened for it (`--do`), and how long it is given to close at the end, s. */
const DOES = 900;
const CLOSES = 15;
/** One that was closed may take so long to be gone, s: waited for before another is refused its place. */
const ENDS = 8;

/** What was asked for: the folder, the orders, what is to be opened and its own options. */
export function asked(args) {
  const [folder, ...rest] = args;
  if (!folder || folder.startsWith('--')) throw new Error('drive.mjs <folder> [orders] (what it takes: its first lines)');
  const open = rest.find((a) => a.startsWith('--open='))?.slice(7);
  const list = rest.find((a) => a.startsWith('--do='))?.slice(5);
  if (list !== undefined && !open) throw new Error('--do=<file> goes with --open=<its .exe>; to a copy already open: drive.mjs <folder> < <file>');
  const most = Number(rest.find((a) => a.startsWith('--most='))?.slice(7) ?? (list ? DOES : MOST));
  if (!(most > 0)) throw new Error('--most=<seconds>');
  const left = rest.filter((a) => !/^--(open|most|do)=|^--whole$/.test(a));
  return { folder: path.resolve(folder), open, list, most, whole: rest.includes('--whole'), orders: open ? [] : left, options: open ? left : [] };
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

async function opened(folder, exe, options, most, { list: file, whole }) {
  const list = file && readFileSync(file, 'utf8').split(/\r?\n/);
  if (file) {
    // (An older build knows no such option, and says something else: its list is read as it is given.)
    const read = spawnSync(path.resolve(exe), [`--reads=${path.resolve(file)}`], { cwd: RUST, encoding: 'utf8', timeout: 20_000 });
    if (read.stdout?.startsWith('not all')) return { code: 1, answer: `nothing opened: ${read.stdout}` };
  }
  const who = timing(tickets());
  if (who) return { code: 1, answer: `${who} is timing now, and a copy open beside it spoils its figures: open yours once it is over (turn.mjs list)\n` };
  const there = driven(folder);
  if (there) return { code: 1, answer: `one is driven from ${folder} already (process ${there}): drive it, or close it\n` };
  // (Two sessions' at once, one while the owner has the turns in slow mode. One that was just closed is there still a second or two, its window gone.)
  const all = turn.gamesNow?.() ?? 1;
  let others = turn.copies?.(turn.folder()) ?? [];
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
  turn.copyOpened?.(child.pid, undefined, exe); // (Told to the turns: another session's timing waits until it is closed.)
  const { code, answer } = list ? await done(folder, list, { most, whole, ends: () => child.kill() }) : await sent(folder, [`wait settled ${most}`], { most });
  return { code, answer: `${list ? 'was open' : 'open'}, process ${child.pid}, driven from ${folder}; what it prints: ${prints}\n${answer}` };
}

async function main() {
  const a = asked(process.argv.slice(2));
  const orders = a.open || a.orders.length ? a.orders : readFileSync(0, 'utf8').split(/\r?\n/);
  const { code, answer } = a.open ? await opened(a.folder, a.open, a.options, a.most, a) : await sent(a.folder, orders, a);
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
