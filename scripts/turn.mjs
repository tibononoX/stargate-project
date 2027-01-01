// Turns at the computer, for the Claude sessions that work on it at the same time (docs/WORKFLOW.md; the owner, 2026-12-23). Two heavy
// jobs run at once (a build, tests, pictures), a third beside them where the processor has room, while the others wait; a timing runs with nothing beside it, and timings are grouped in one quiet
// slot. Each call also prints the notes left for its session: a message sent to one is read only once its turn ends, hours later at times.
//   node F:/devWeb/stargate-react/scripts/turn.mjs --who=<name> -- cargo test -p world      waits for a turn, runs it, gives the turn back
//   ... --who=<name> --timing -- <command>       alone, at any hour          ... list       who runs, who waits
//   ... --for="<what it is, in plain words>"       told in the owner's overview (rust/docs/systems/the-overview.md), last how long it should take
//   ... --who=<name>                              its notes      ... --who=<name> --to=<name|all> --say="<a note>"
//   ... --to=merging --say="..." --picture="<file>|<what it shows>"       with it, pictures of the piece, up to three (scripts/turnPictures.mjs)
//   ... --who=<name> --wait                       waits for a note to that name, shows it and ends (in the background: it wakes an idle session)
//   ... --who=<name> --unchecked -- <command>     without the look at its Rust code while it waits (scripts/turnCheck.mjs), nor at whether it is ready before (scripts/turnReady.mjs, turnList.mjs)
//   ... --play --until=<a program's number>       the owner's own game, for what starts it alone (rust/tools/launcher.ps1, rust/overview/src/opens.rs)
// Nothing runs by itself: a turn is one call, and ends with it; one that leaves a copy of the game or of the editor open, once that is closed (`keep`). Every copy of this file keeps the same turns (beside the repository, never in it).
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, rmdirSync, statSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { LATELY_MS, MODES, cardRoomy, joined, lately, roomy, takes, watch } from './turnLoad.mjs';
import { builds, textOf } from './turnCheck.mjs';
import { clears, targets } from './turnClear.mjs';
import { backAfterCut, freesPlace, keepsPlace } from './turnCut.mjs';
import { handOver, pictures } from './turnPictures.mjs';
import { renewed, renews, waited } from './turnRenew.mjs';
import { gone, plan, swept } from './turnSteps.mjs';
import { sweeps } from './turnSweep.mjs';
import { asks, away, free, gaveBack, instead, laptop, later, offered, wasLost } from './laptop.mjs';
import { holds, longest, stopped } from './turnHeld.mjs';
import { toSee } from './turnList.mjs';
import { folderFor, unready, usual } from './turnReady.mjs';
import { asksFrames, counted, doorClosed, fits, lonely, refused, until, untimed } from './turnTimed.mjs';
import { advice } from './laptopAdvice.mjs';
import { first, follow, round, wanted } from './turnTests.mjs';
import { NEVER, follows } from './turnShare.mjs';
import { asked, brief, ended, lasts, long, what } from './turnTold.mjs';

/** One more, while there is room for it (scripts/turnLoad.mjs, `roomy`; the owner's yes, 2026-12-24: "make turns more dynamic"). */
export const WITH_ROOM = 3;
/** Heavy jobs at once; the threads each may take go by how many run (scripts/turnShare.mjs). */
export const AT_ONCE = 2;
/** A run of pictures lets others go before it, while another one runs, for this long at most. */
export const PASSED_MS = 5 * 60_000;
/** Who may ask to go first: `merging`, for the owner's overview (the owner, 2026-12-23: "it needs to be up to date fast"); and a session whose feature the owner
 *  puts before the rest, until that is merged (the same day, of the worlds' clock at real time, merged since: "Can you move it as a priority feature?"): none now. */
const FIRST = ['merging'];
/** Who plays: their game goes before all, waits for what runs, then has all turns until it is closed (the owner, 2026-12-23: "it should wait for current turn to end
 *  and then open the game for me, keeping both slots frozen until I close it"). To the rest it is a timing: nothing beside it. */
const OWNER = 'owner';
/** A game that fell leaves its window open: with no game open nor built for this long, nobody plays. Long enough for a build that failed on a merge half
 *  made to be mended and made again: it lost its place after a minute (the owner, 2026-12-23: "the in line place is lost so other sessions end up taking slots anyway"). */
const NOBODY_MS = 10 * 60_000;
/** What a heavy job is: a run of the game for pictures takes the graphics card as well, so two of them are kept apart. */
// (`open`: a copy opened to be driven, which keeps its turn until it is closed: the owner, 2026-12-23, "a game run or AE run needs a slot until it's done".)
const KINDS = ['pictures', 'tests', 'build', 'open'];
const plays = (t) => t.kind === 'pictures' || t.kind === 'open';
/** A turn not touched for this long is a dead one's (each is touched every beat). */
export const STALE_MS = 10 * 60_000;
const BEAT_MS = 2000;
/** A copy open this long with somebody in line: a note to its session, once. */
const LONG_MS = 10 * 60_000;
/** How often one that is to run the game beside another asks what the card holds; how long after its start a turn may not have opened its own yet. */
const CARD_MS = 10_000;
const OPENING_MS = 3 * 60_000;
/** How often a session that waits for a note looks for one. */
const LOOK_MS = 3000;

/** One that was found not to compile while it waited keeps its place in line for this long, for its session to mend it and ask again. */
export const MENDS_MS = 15 * 60_000;

const waiting = (t) => !t.started;
const byAsked = (a, b) => a.asked - b.asked || (a.id < b.id ? -1 : 1);

/** Whether `t` may use what `o` makes: an earlier job of its own session, in the same folder, a build before its pictures. It waits until that one is over, and is
 *  never put before it (the owner, 2026-12-25: "make sure runs that depends on other runs can't be pushed further up than the ones they depend on"). Not a copy
 *  that is open, beside which its session goes on building; nor a timing, which makes nothing. */
export const uses = (t, o) => o.id !== t.id && o.who === t.who && o.root === t.root && byAsked(o, t) < 0 && !o.timing && !o.play && !t.play && o.kind !== 'open' && !(o.kept && o.started);

/** Those the owner put first by hand, `ids`, each with what it waits for of its own session just before it. */
export function lifted(ids, tickets) {
  const out = [];
  for (const id of ids) {
    const me = tickets.find((t) => t.id === id);
    if (!me) continue;
    for (const t of [...tickets.filter((o) => waiting(o) && uses(me, o)).sort(byAsked), me]) if (!out.includes(t.id)) out.push(t.id);
  }
  return out;
}

/** How far before the others a turn goes: those the owner put first by hand (`put`, `picked`), in their order; then `--first`; then all the others. */
const LAST = 1e9;
const rank = (t) => t.put ?? (t.first ? LAST - 1 : LAST);
/** What waited this long is passed no more by the sessions the owner favours (`fav`, `favoured`): they go sooner, the others still go. */
export const FAIR_MS = 20 * 60_000;
/** Where a turn stands by that, among `all` that wait: 0 before 1. */
const fair = (t, all, now) => (t.fav || now - t.asked >= FAIR_MS || !all.some((o) => o.fav) ? 0 : 1);

/** What waited this long is passed no more by the short jobs (`brief`, scripts/turnTold.mjs; the owner's yes, 2026-12-24: 89 turns under a minute had run 51
 *  minutes and waited 8 hours that morning; the same turns replayed with these first: half their wait, a minute more for the others). */
export const SOON_MS = 15 * 60_000;
const quick = (t, all, now) => (t.brief || now - t.asked >= SOON_MS || !all.some((o) => o.brief) ? 0 : 1);

/** Whether the turn `me`, which runs the game, waits for another that does to end: `games` of them run, its session has a copy open or being opened already,
 *  or it saw that the card holds too much (`full`). The owner's own game is not one of them. */
function gameHeld(tickets, me, games) {
  const running = tickets.filter((t) => t.started && plays(t) && !t.play);
  return running.length >= games || (running.length > 0 && !!me.full) || (me.kind === 'open' && running.some((t) => t.kind === 'open' && t.who === me.who));
}

/** Whether a command opens a copy to be driven: by its words, or those of the script it runs. */
export function opens(command) {
  const says = (text) => /\bdrive\.mjs\b.*\s--open=/s.test(text);
  if (says(command.join(' '))) return true;
  return command.flatMap((w) => w.split(/[\s;&|()'"]+/)).filter((w) => /\.(sh|ps1|mjs)$/i.test(w) && !/(^|[\\/])(drive|turn)\.mjs$/.test(w)).some((w) => {
    try {
      return says(readFileSync(w, 'utf8'));
    } catch {
      return false; // (Not to be found from here.)
    }
  });
}

/** Whether what a turn is for says how long it should take; the owner's overview reads it out of the words (rust/overview/src/read/guess.rs). */
export const tellsTime = (purpose) => /\b(seconds|minutes?|min|hours?)\b/i.test(purpose ?? '');

/** The kind of a job that did not say: from what it is for, else from its command; undefined, told by neither. */
export function kindOf(purpose, command) {
  const words = [['pictures', /pictur|\bviews\b|--shot|--pops/i], ['tests', /\btest(s|ed|ing)?\b|clippy|\blint(ed)?\b|vitest|\bcheck(ed|ing|s)?\b/i], ['build', /\bbuil[dt]|\bbuilding\b/i]];
  if (/\bdrive\.mjs\b.*\s--open=/s.test(command ?? '')) return 'open';
  for (const text of [purpose, command]) for (const [kind, says] of words) if (says.test(text ?? '')) return kind;
  return undefined;
}

/** Those that wait in the order they go, each chosen beside those before it: those the owner put first; the overview's merge; the sessions they favour; the short jobs; then a run of pictures lets the others by while
 *  another runs; then a session with a job lets those with none go. */
export function line(waits, running, now) {
  const left = [...waits];
  const beside = [...running];
  const out = [];
  while (left.length) {
    const late = (t) => (plays(t) && now - t.asked < PASSED_MS && beside.some(plays) ? 1 : 0);
    const has = (t) => (beside.some((r) => r.who === t.who) ? 1 : 0);
    left.sort((a, b) => rank(a) - rank(b) || fair(a, waits, now) - fair(b, waits, now) || quick(a, waits, now) - quick(b, waits, now) || late(a) - late(b) || has(a) - has(b) || byAsked(a, b));
    beside.push(left[0]);
    out.push(left.shift());
  }
  return out;
}

/** The owner's pause (2026-12-23: "it'd wait for turns to end but not fill newly emptied slots until Started again"): a file, so it holds whatever ends or
 *  fails, which their overview alone writes and takes away (rust/overview, the page Turns): never a session. */
export const paused = (dir) => existsSync(path.join(dir, 'paused.json'));

/** The turns the owner put before all others by hand, the first of them first (2026-12-24: "a button for me to do that manually when needed"): a file that
 *  their overview alone writes (rust/overview, the page Turns, "Next in line"): never a session. */
export const picked = (dir) => told1(dir, 'first.json', 'ids');
/** The sessions of the kinds the owner favours, by their short names (the same day: "give more priority to specific categories"): the overview's file too,
 *  which knows a session's kind by its title. */
export const favoured = (dir) => told1(dir, 'favour.json', 'whos');
function told1(dir, file, key) {
  try {
    const list = JSON.parse(readFileSync(path.join(dir, file), 'utf8'))[key];
    return Array.isArray(list) ? list : [];
  } catch {
    return [];
  }
}

/** How much of the computer the sessions may take (scripts/turnLoad.mjs, `MODES`): a file as well, theirs alone too; none, as usual. */
export function mode(dir) {
  try {
    const { mode } = JSON.parse(readFileSync(path.join(dir, 'mode.json'), 'utf8'));
    return Object.hasOwn(MODES, mode) ? mode : 'normal';
  } catch {
    return 'normal';
  }
}
/** How many copies of the game may be open at once, for what opens one (rust/tools/drive.mjs). */
export const gamesNow = (dir = folder()) => MODES[mode(dir)].games;

/** Whether the ticket `id` may start now, among all of them; `stopped`, the owner paused the turns: only their own game does; `how`, the mode they
 *  picked: where it lets no timing start, or the owner has them off (`off`), those that wait hold nobody back; `most`, how many run at once, by the room there is for this one. */
export function mayStart(all, id, now, { stopped = false, how = 'normal', most = AT_ONCE, off } = {}) {
  const { games, timings } = MODES[how];
  // (What waits for its own session's job holds nobody back: a timing would keep out the very build it is of.)
  const tickets = all.filter((t) => t.started || (counted(t, timings, off) && !t.mends && !all.some((o) => uses(t, o))));
  const me = tickets.find((t) => t.id === id);
  if (!me || me.started) return false;
  const running = tickets.filter((t) => t.started);
  // (The owner may open two games side by side.)
  if (me.play) return running.every((t) => t.play);
  if (stopped) return false;
  if (tickets.some((t) => t.play)) return false;
  // (One that goes first is not held back by timings that wait, but by one that runs and by one put before it.)
  const timed = tickets.filter((t) => t.timing && waiting(t) && !t.loose);
  timed.sort((a, b) => rank(a) - rank(b) || fair(a, timed, now) - fair(b, timed, now) || byAsked(a, b));
  const first = tickets.some((t) => !t.timing && waiting(t) && rank(t) < rank(me));
  if (me.timing) return !running.length && !first && !me.copies?.length && timed[0]?.id === id;
  const ahead = (t) => rank(t) < Math.min(LAST, ...timed.map(rank));
  // (Shut for a timing, but to what should be over before it could start.)
  const shut = (t) => !ahead(t) && doorClosed(tickets, t.kind === 'open') && !fits(t, running, now);
  if (running.some((t) => t.timing) || shut(me)) return false;
  if (plays(me) && gameHeld(tickets, me, games)) return false;
  const goes = (t) => !t.timing && waiting(t) && !(plays(t) && gameHeld(tickets, t, games)) && !shut(t);
  // (Those before it that run the game too may take the last place there is for one.)
  const before = line(tickets.filter(goes), running, now);
  const place = before.findIndex((t) => t.id === id);
  if (plays(me) && before.slice(0, place).filter(plays).length + running.filter(plays).length >= games) return false;
  return place < most - running.length;
}

/** Whether what waits by `id` would wait for its own session's open copy without end: those hold every turn, or it is a timing, which needs them all, or another copy, a session having one at a time. */
export function stuck(tickets, id) {
  const me = tickets.find((t) => t.id === id);
  if (!me || me.started || me.play) return false;
  const running = tickets.filter((t) => t.started);
  return running.some((t) => t.kept && t.who === me.who) && (me.timing || me.kind === 'open' || (running.length >= AT_ONCE && running.every((t) => t.kept)));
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
  const until = get('until');
  const play = own.includes('--play');
  if (play !== (who === OWNER)) throw new Error(`--play: with --who=${OWNER}, for what starts the owner's own game`);
  if (play && !(Number(until) > 0)) throw new Error('--play: with --until=<the number of the program that ends with the game>');
  const kind = get('kind');
  if (kind !== undefined && !KINDS.includes(kind)) throw new Error(`--kind: ${KINDS.join(', ')}`);
  const first = own.includes('--first');
  if (first && !FIRST.includes(who)) throw new Error(`--first: for ${FIRST.join(' and ')} alone, for what the owner puts first (docs/WORKFLOW.md, 1)`);
  if (first && own.includes('--timing')) throw new Error('--first: not for a timing');
  return { who, kind, first, play, until: Number(until), to: get('to'), say: get('say'), purpose: get('for'), timing: play || own.includes('--timing'), list: own.includes('list'), wait: own.includes('--wait'), unchecked: own.includes('--unchecked'), keep: get('keep'), command: cut < 0 ? [] : args.slice(cut + 1) };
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
    try {
      rmdirSync(lock);
    } catch { /* held a moment by another program, or taken away: it is too old in ten seconds. Whoever asked keeps its place. */ }
  }
}

function alive(t, now) {
  // (The owner's game has its place as long as the window it is started from is open, whatever became of the program that asked.)
  if (t.play) return t.kept.some(runs);
  if (now - t.touched > STALE_MS) return false;
  try {
    process.kill(t.pid, 0);
    return true;
  } catch (e) {
    return e.code === 'EPERM';
  }
}

/** Whether a turn's file that cannot be read never will be: nobody has written it for two minutes (a power cut leaves them full of zeros: scripts/turnCut.mjs). */
const blank = (file) => Date.now() - (statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? Date.now()) > 2 * 60_000;

/** A turn's file, read. Each turn writes its own again every half minute, whoever looks: found half written, it is read again, a second at the most; undefined,
 *  it is gone. (On 2026-12-27 a running job was passed over so, and a fourth started beside three.) */
function ticket(file) {
  for (let k = 0; k < 40; k++) {
    try {
      return { ...JSON.parse(readFileSync(file, 'utf8')), touched: statSync(file).mtimeMs };
    } catch (e) {
      if (e.code === 'ENOENT') return undefined;
      if (blank(file)) return undefined;
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 25);
    }
  }
}

/** Those of this computer: a job on the laptop takes no place here, and holds nobody back. */
export const here = (all) => all.filter((t) => !t.away);

/** The turns asked for and held; those of a dead process are taken away, unless one only looks. */
export function read(dir, now, sweep = true) {
  const out = [];
  const [put, favours] = [picked(dir), favoured(dir)];
  for (const f of readdirSync(dir).filter((f) => f.endsWith('.ticket'))) {
    const file = path.join(dir, f);
    const t = ticket(file);
    if (!t) {
      if (sweep && blank(file)) rmSync(file, { force: true });
      continue;
    }
    if (favours.includes(t.who)) t.fav = true;
    if (alive(t, now)) out.push(t);
    else if (sweep) rmSync(file, { force: true });
  }
  // (What uses a build that did not compile waits for it to be mended, or pictures would be taken of the build before.)
  const kept = places(dir, now);
  for (const t of out) if (!t.started && !t.play && kept.some((p) => p.who === t.who && p.root === t.root && p.asked < t.asked)) t.mends = true;
  lifted(put, out).forEach((id, k) => {
    out.find((t) => t.id === id).put = k;
  });
  return out;
}

/** The places kept for what is being mended: `<id>.place`, with whose it is, its checkout, its kind and when it was first asked for. */
export function places(dir, now) {
  const out = [];
  for (const f of readdirSync(dir).filter((f) => f.endsWith('.place'))) {
    const file = path.join(dir, f);
    try {
      const p = JSON.parse(readFileSync(file, 'utf8'));
      if (now - p.at < MENDS_MS) out.push(p);
      else rmSync(file, { force: true });
    } catch { /* being written, or just taken */ }
  }
  return out;
}
/** Asked again, it has the place it had: its number too, by which the owner's overview knows it. Gives the place's file, to be taken away once its ticket is there: between the two, what waits for it would start. */
export function placed(dir, me, now) {
  const mine = places(dir, now).filter((p) => p.who === me.who && p.root === me.root && p.kind === me.kind && !me.timing).sort(byAsked)[0];
  if (!mine) return undefined;
  [me.id, me.asked] = [mine.id, mine.asked];
  return path.join(dir, `${mine.id}.place`);
}
/** Looks at the Rust code of a job that waits, in a program of its own; what it answers is asked for at each beat: the errors, once it is done. */
function checks(dir, me, command) {
  const root = me.root && builds(textOf(command), me.root);
  if (!root) return undefined;
  const out = path.join(dir, `${me.id}.checked`);
  const child = spawn(process.execPath, [path.join(import.meta.dirname, 'turnCheck.mjs'), dir, root, me.who, out], { stdio: 'ignore', windowsHide: true });
  child.on('error', () => {});
  let over = false;
  child.on('exit', () => (over = true));
  const end = () => {
    // (All of it, the compiler too: the job itself starts now.)
    if (!over && process.platform === 'win32') spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
    else if (!over) child.kill();
    rmSync(out, { force: true });
  };
  process.on('exit', end);
  return { end, over: () => over, wrong: () => (over && existsSync(out) ? JSON.parse(readFileSync(out, 'utf8')) : []) };
}

/** Those there are now, for what a turn takes: while the owner paused them nobody waits for room. */
const ready = (dir) => here(read(dir, Date.now(), false)).filter((t) => t.started || !paused(dir));

const clock = (ms) => new Date(ms).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
const said1 = (t) => `${t.who.padEnd(12)} ${t.timing ? 'timing' : 'heavy '} ${t.started ? `${t.away ? 'on the laptop ' : ''}since ${clock(t.started)}` : `waits since ${clock(t.asked)}`}  ${(t.purpose ?? t.what).slice(0, 160)}${t.copies?.length && !t.started ? ` (waits for the open copies of ${t.copies.join(', ')} to be closed)` : ''}${t.kept && t.started && !t.play ? ' (its copy is open)' : ''}`;

const SLOW = `the owner has the turns in the mode Slower: ${MODES.slow.cap} % of the processor's threads for all of them, one game at a time, no timing until it is over`;
const PAUSED = 'the owner has paused the turns: what runs ends, nothing new starts until they start them again';
const OFF = 'the owner has turned the timings off: they wait in line, holding nobody back, until the owner lets them go, all together';
/** What the owner holds back of `me`, or of any, by their overview. */
const holding = (on, me) => (on.stopped ? PAUSED : MODES[on.how].timings && !counted(me, true, on.off) ? OFF : on.how === 'slow' ? SLOW : undefined);

/** The notes' lines, and how many of them `who` was shown. */
function mail(dir, who) {
  const file = path.join(dir, 'notes.jsonl');
  const mark = path.join(dir, `${who}.read`);
  return { mark, lines: existsSync(file) ? readFileSync(file, 'utf8').split('\n').filter(Boolean) : [], seen: existsSync(mark) ? Number(readFileSync(mark, 'utf8')) : 0 };
}

const note = (dir, from, to, text) => appendFileSync(path.join(dir, 'notes.jsonl'), `${JSON.stringify({ at: Date.now(), from, to, text })}\n`);

function notes(dir, who) {
  if (!who) return;
  const { mark, lines, seen } = mail(dir, who);
  if (!lines.length) return;
  for (const n of unread(lines, who, seen)) console.log(`[turn] NOTE from ${n.from}, ${clock(n.at)}:\n${n.text}\n`);
  writeFileSync(mark, String(lines.length));
}

/** The games and editors open now, by their numbers: a timing's figures are wrong beside them. */
function open(which = /^"(desk|ascended|Stargate 3D Dev)/i) {
  try {
    const rows = execFileSync('tasklist', ['/FO', 'CSV', '/NH'], { encoding: 'utf8', maxBuffer: 1 << 24 }).split('\n');
    return new Map(rows.map((r) => r.split('","')).filter((r) => which.test(r[0])).map((r) => [Number(r[1]), r[0].slice(1)]));
  } catch {
    return new Map();
  }
}

/** A copy opened to be driven is told to the turns, for the timings to wait until it is closed (rust/tools/drive.mjs, in the turn it is opened by). `exe`: its
 *  program, by which it is known from another that has its number since. */
export function copyOpened(pid, dir = folder(), exe = undefined) {
  writeFileSync(path.join(dir, `${pid}.copy`), JSON.stringify({ pid, exe: exe && path.basename(exe), who: process.env.STARGATE_TURN ?? 'a session', turn: process.env.STARGATE_TICKET, root: root(), at: Date.now() }));
}

function runs(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return e.code === 'EPERM';
  }
}
/** The copies the turn `me` opened that are open still, by their numbers. (An older checkout's tool tells whose they are, not which turn's.) */
export function left(dir, me, open = runs) {
  const of = (c) => (c.turn === undefined ? c.who === me.who && c.at >= me.started : c.turn === me.id);
  const out = [];
  for (const f of readdirSync(dir).filter((f) => f.endsWith('.copy'))) {
    try {
      const c = JSON.parse(readFileSync(path.join(dir, f), 'utf8'));
      if (of(c) && open(c.pid)) out.push(c.pid);
    } catch { /* just taken away */ }
  }
  return out;
}

/** The turns done, the last thousand; a line that cannot be read is left out, no turn waits on one. */
function doneOf(dir) {
  const file = path.join(dir, 'done.jsonl');
  return existsSync(file) ? readFileSync(file, 'utf8').split('\n').filter(Boolean).slice(-1000).flatMap((l) => {
    try {
      return [JSON.parse(l)];
    } catch {
      return [];
    }
  }) : [];
}

/** What gives the ways a waiting turn may start (`mayStart`): the owner's pause and mode, and how many may run, by the processor of late and what such a job takes. */
function room(dir) {
  const busy = lately();
  let past = { size: -1, done: [] };
  const done = () => {
    const file = path.join(dir, 'done.jsonl');
    const size = existsSync(file) ? statSync(file).size : 0;
    if (size !== past.size) past = { size, done: doneOf(dir) };
    return past.done;
  };
  return (me, all, now) => {
    const lates = busy();
    const running = all.filter((t) => t.started);
    const on = { stopped: paused(dir), how: mode(dir), most: AT_ONCE, off: untimed(dir) };
    const { third } = MODES[on.how];
    if (on.stopped || !third || me.timing || running.length < AT_ONCE || running.length >= WITH_ROOM) return on;
    const young = running.filter((t) => now - t.started < LATELY_MS).map((t) => takes(done(), t));
    if (roomy({ busy: lates, young, need: takes(done(), me), free: os.freemem() / 2 ** 30, third })) on.most = WITH_ROOM;
    return on;
  };
}

/** A program of its own that keeps the turn of what left a copy open, until it is closed: its session drives the copy meanwhile. */
async function keep(dir, id) {
  const file = path.join(dir, `${id}.ticket`);
  const { load, code = 0, ...me } = JSON.parse(readFileSync(file, 'utf8'));
  me.pid = process.pid;
  const write = () => writeFileSync(file, JSON.stringify(me));
  let over = !me.play;
  process.on('exit', () => over && rmSync(file, { force: true }));
  // (Before the turn is taken over: its helper ends with the program that ran it.)
  if (!me.play) await holds(dir, false, { kept: me.kept });
  write();
  const from = Date.now();
  const seen = watch(() => ready(dir), id, false);
  const beat = setInterval(write, 30_000);
  let asked = false;
  let played = from;
  while (me.kept.some(runs)) {
    await wait(BEAT_MS);
    if (!me.play && !me.slow && mode(dir) === 'slow') me.slow = true;
    if (me.play) {
      if (Date.now() - played > NOBODY_MS / 4 && open(/^"(desk|cargo|rustc)/i).size) played = Date.now();
      if (Date.now() - played > NOBODY_MS) break;
      continue;
    }
    const line = asked || Date.now() - from < LONG_MS ? 0 : read(dir, Date.now(), false).filter((t) => !t.started).length;
    if (!line) continue;
    asked = true;
    await locked(dir, () => note(dir, 'turns', me.who, `Your copy (process ${me.kept.join(', ')}) has been open for ${LONG_MS / 60_000} minutes and holds a turn, with ${line} in line. Close it if you have done with it.`));
  }
  clearInterval(beat);
  over = true;
  for (const pid of me.kept) rmSync(path.join(dir, `${pid}.copy`), { force: true });
  await ends(dir, me, code, joined(load, from - me.started, seen(), Date.now() - from));
  return 0;
}
/** The turn `me` handed over to `keep`; whether it was taken. */
async function handed(dir, file, me) {
  const child = spawn(process.execPath, [import.meta.filename, `--keep=${me.id}`], { detached: true, stdio: 'ignore', windowsHide: true, env: { ...process.env, STARGATE_TURNS: dir } });
  child.on('error', () => {});
  child.unref();
  for (let k = 0; k < 100; k++) {
    try {
      if (JSON.parse(readFileSync(file, 'utf8')).pid === child.pid) return true;
    } catch { /* being written */ }
    await wait(100);
  }
  child.kill();
  return false;
}
/** The owner's own game: what runs is waited for, unless they press Enter, then all turns are kept until its window is closed. What starts it goes on once this ends. */
async function played(dir, me, write, file) {
  let now = false;
  if (process.stdin.isTTY) process.stdin.once('data', () => (now = true));
  let said = '';
  const told = new Set();
  while (!me.started) {
    const all = await locked(dir, () => {
      write();
      const all = here(read(dir, Date.now()));
      if (now || mayStart(all, me.id, Date.now())) {
        me.started = Date.now();
        write();
      }
      // (A copy a session left open ends by its hand alone.)
      for (const t of me.started ? [] : all.filter((t) => t.kept && !t.play && !told.has(t.id))) {
        told.add(t.id);
        note(dir, 'turns', t.who, `The owner waits to play, and your open copy (process ${t.kept.join(', ')}) keeps them waiting: close it now.`);
      }
      return all.filter((t) => t.started && !t.play);
    }).catch(() => undefined);
    if (me.started) break;
    // (Something failed, a file held a moment by another program: asked again. Were this to end, the game would be built with no turn.)
    if (!all) {
      await wait(BEAT_MS / 4);
      continue;
    }
    const line = all.map((t) => `  - ${t.who}, since ${clock(t.started)}: ${(t.purpose ?? t.what).slice(0, 110)}${t.kept ? ' (its copy is open)' : ''}`).join('\n');
    if (line !== said) console.log(`\nThe game opens by itself once these are done. Nothing else starts before it.\n${line}\nTo open it now, beside them: Enter.`);
    said = line;
    await wait(BEAT_MS / 4);
  }
  process.stdin.pause();
  writeFileSync(file, JSON.stringify(me));
  return handed(dir, file, me);
}
/** A turn over, written with those done. */
function ends(dir, me, code, load) {
  const { pid, id, ...kept } = me;
  const steps = gone(dir, id, me.started);
  return locked(dir, () => appendFileSync(path.join(dir, 'done.jsonl'), `${JSON.stringify({ ...kept, kept: kept.kept ? true : undefined, ended: Date.now(), code, load, steps })}\n`));
}

/** Whose copies are open, but those of the checkout `own`, whose session times by them if it likes; those closed are forgotten. The owner's own game
 *  is told by nobody, so never waited for. `programs`: what gives the programs that run, asked only where a copy was told; all of them, a session names its
 *  copy as it likes (the owner, 2026-12-24: a "covers.exe" was taken for closed, and flew on beside a timing). None given: Windows did not answer. */
export function copies(dir, own, programs = () => open(/./)) {
  const files = readdirSync(dir).filter((f) => f.endsWith('.copy'));
  if (!files.length) return [];
  const all = programs();
  const there = (c) => (all.size ? all.has(c.pid) && (!c.exe || all.get(c.pid).toLowerCase() === c.exe.toLowerCase()) : runs(c.pid));
  const out = [];
  for (const f of files) {
    try {
      const c = JSON.parse(readFileSync(path.join(dir, f), 'utf8'));
      if (!there(c)) rmSync(path.join(dir, f), { force: true });
      else if (!own || c.root !== own) out.push(c.who);
    } catch { /* being written, or just taken away */ }
  }
  return [...new Set(out)].sort();
}

async function main() {
  const t = told(process.argv.slice(2));
  const dir = folder();
  mkdirSync(dir, { recursive: true });
  if (t.keep) return keep(dir, t.keep);
  if (t.say !== undefined) {
    if (!t.who || !t.to) throw new Error('--say needs --who and --to');
    const seen = pictures(process.argv.slice(2));
    if (seen.length && t.to !== 'merging') throw new Error('--picture: with a finished piece\'s note, --to=merging');
    handOver(dir, t.who, t.say, seen, Date.now());
    await locked(dir, () => note(dir, t.who, t.to, t.say));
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
  if (!t.command.length && !t.play) {
    const all = (await locked(dir, () => read(dir, Date.now()))).sort((a, b) => (a.started ? 0 : 1) - (b.started ? 0 : 1) || byAsked(a, b));
    if (t.list || !t.who) console.log([paused(dir) && PAUSED, untimed(dir) !== undefined && OFF, mode(dir) === 'slow' && SLOW].filter(Boolean).map((s) => `${s}\n`).join('') + (all.length ? all.map(said1).join('\n') : 'nothing runs, nobody waits'));
    return 0;
  }
  if (!t.who) throw new Error('--who=<the session\'s short name>');
  const frames = !t.timing && asksFrames(t.purpose, t.command.join(' '), textOf(t.command));
  if (frames) {
    console.error(`[turn] ${refused(frames)}`);
    return 1;
  }
  const doing = textOf(t.command);
  const lacks = t.play ? undefined : folderFor(doing, { known: () => usual(dir, t.who, root()) });
  if (lacks?.folder) {
    process.env.CARGO_TARGET_DIR = lacks.folder;
    console.log(`[turn] no build folder was named: yours, ${lacks.folder}`);
  }
  const wrong = !t.play && !waited() && (lacks?.wrong ?? (!t.unchecked && (await unready(t.command, doing))));
  if (wrong) {
    console.error(`[turn] ${wrong}`);
    return 1;
  }
  if (!t.play && !tellsTime(t.purpose)) console.log('[turn] say last in --for how long it should take ("..., two minutes"): the owner sees by it when the next ones start');
  const me = { id: `${Date.now()}-${process.pid}`, who: t.who, timing: t.timing, play: t.play || undefined, kept: t.play ? [t.until] : undefined, first: t.first || undefined, kind: t.timing ? undefined : opens(t.command) ? 'open' : (t.kind ?? kindOf(t.purpose, t.command.join(' '))), pid: process.pid, what: t.command.join(' ').slice(0, 300), purpose: t.purpose, root: t.play ? undefined : root(), asked: Date.now() };
  const text = me.root && textOf(t.command);
  const builder = text && builds(text, me.root);
  if (builder) me.targets = targets(text, builder);
  if (text) me.plan = plan(text);
  const starter = renewed(me);
  swept(dir, me.asked);
  const place = t.play || starter ? undefined : placed(dir, me, Date.now());
  const back = !t.play && !starter && !place && backAfterCut(dir, me, Date.now());
  const file = path.join(dir, `${me.id}.ticket`);
  const write = () => {
    writeFileSync(file, JSON.stringify(me));
  };
  const past = doneOf(dir);
  const tests = text && builder ? wanted(text) : undefined;
  const about = tests?.calls ? { ...round(past, t.who, plan(tests.rest)), later: !!plan(tests.after), rest: tests.rest } : undefined;
  const beyond = about && { ...about, ...round(past, t.who, plan(tests.rest), true) };
  const { tested, there: afar } = about ? first(tests, about, beyond, builder) : {};
  me.tested = tested;
  // (Nothing heavy but tests, or a search, that need no more than their checkout: it may go to the laptop. docs/workflow/16-the-laptop.md)
  const far = offered(dir, me, tests, text, past);
  me.later = (far && Number(process.env.STARGATE_LATER)) || undefined;
  me.brief = brief(past, me);
  me.lasts = lasts(past, me);
  const off = asked(past, me);
  if (off) console.log(off);
  const other = text && laptop(dir) && advice(me, text, tests, builder);
  if (other) console.log(other);
  // (The owner's game: its place goes with its window, not with this program.)
  let over = !t.play;
  process.on('exit', () => over && rmSync(file, { force: true }));
  if (!t.play) {
    keepsPlace(dir, me);
    process.on('exit', () => freesPlace(dir, me.id));
  }
  await locked(dir, write);
  if (back) console.log('[turn] back in the place it had in line before the computer stopped');
  if (place) {
    rmSync(place, { force: true });
    console.log('[turn] back in the place it had in line');
  }
  if (t.play) {
    await played(dir, me, write, file);
    return 0;
  }
  let said = false;
  let own = false;
  const ways = room(dir);
  const answers = await asks(far);
  let card = 0;
  let check;
  const newer = renews(me, file);
  const alone = lonely();
  while (!me.started) {
    if (starter && !starter()) return 1; // (Stopped by its session.)
    const wrong = check?.wrong() ?? [];
    if (wrong.length) {
      const { id, who, kind, asked } = me;
      writeFileSync(path.join(dir, `${id}.place`), JSON.stringify({ id, who, root: me.root, kind, asked, at: Date.now() }));
      console.error(`[turn] NOT RUN: it does not compile, seen while it waited. Its place in line is kept for ${long(MENDS_MS)}: mend all of these, then ask again the same way (if they are nothing to this job, with --unchecked).\n${wrong.slice(0, 25).join('\n')}${wrong.length > 25 ? `\n... and ${wrong.length - 25} more` : ''}`);
      return 1;
    }
    if (t.timing) {
      // (Looked at before the lock is taken: Windows takes a tenth of a second to list its programs. None is opened meanwhile, but in a turn.)
      const whose = copies(dir, me.root);
      if (whose.length && whose.join() !== me.copies?.join()) console.log(`[turn] waits for the open copies of ${whose.join(', ')} to be closed`);
      me.copies = whose.length ? whose : undefined;
      me.loose = alone(whose, read(dir, Date.now(), false), Date.now());
    }
    // (The same for the card, a tenth of a second: asked by what runs the game, beside another that does, seldom.)
    if (plays(me) && Date.now() - card > CARD_MS) {
      const others = read(dir, Date.now(), false).filter((o) => o.started && plays(o) && !o.play);
      me.full = others.length && !cardRoomy(others.filter((o) => Date.now() - o.started < OPENING_MS).length) ? true : undefined;
      card = Date.now();
    }
    await locked(dir, () => {
      write();
      const now = Date.now();
      const every = read(dir, now);
      const all = here(every);
      const on = ways(me, all, now);
      me.away = (!on.stopped && answers() && free(every, me)) || undefined;
      if (me.away || (!(far && process.env.STARGATE_THERE) && mayStart(all, me.id, now, on))) {
        me.until = me.away ? undefined : until(me, all.filter((o) => counted(o, MODES[on.how].timings, on.off)), now);
        me.started = now;
        // (The laptop has its own times.)
        if (me.away && afar) me.lasts = me.tested = afar;
        me.mode = on.how; // (The one it began in: what the turns do is compared by it.)
        me.slow = on.how === 'slow' || undefined;
        write();
      } else if (stuck(all, me.id)) own = true;
      else if (!said) {
        said = true;
        if (!t.unchecked && !t.timing && !starter) check = checks(dir, me, t.command);
        console.log(`[turn] waits${holding(on, me) ? `: ${holding(on, me)}` : ''}. Now:\n${all.filter((o) => o.id !== me.id).map(said1).join('\n')}`);
      }
    });
    if (own) {
      console.error(`[turn] NOT RUN: ${t.timing ? 'your own open copy holds a turn, and a timing needs all' : me.kind === 'open' ? 'your own copy is open, and one is open at a time' : 'open copies hold both turns, and one is yours'}. Close it, then ask again.`);
      return 1;
    }
    if (me.started) break;
    const code = !check || check.over() ? await newer() : undefined;
    if (code !== undefined) {
      over = false;
      return code;
    }
    await wait(BEAT_MS);
  }
  check?.end();
  if (said) console.log(`[turn] starts, after ${Math.round((me.started - me.asked) / 1000)} s`);
  const cleared = clears(me, ready(dir), Date.now());
  if (cleared) console.log(`[turn] ${cleared} old scraps of the compiler cleared from your build folder, untouched for 8 hours`);
  sweeps(me, dir);
  const beside = t.timing ? [...open()].map(([pid, name]) => `${name} (${pid})`) : [];
  if (beside.length) console.log(`[turn] open beside this timing: ${beside.join(', ')}. Its figures count only once they are closed.`);
  const env = { ...process.env, STARGATE_TURN: t.who, STARGATE_TICKET: me.id, STARGATE_LOADED: path.join(dir, `${me.id}.loaded`), STARGATE_TICKETS: `${process.env.STARGATE_TICKETS ?? ';'}${me.id};`, STARGATE_FOR: t.play ? '' : what(me.purpose) };
  // (A timing keeps the threads the game has for the owner.)
  // (Where the owner's overview says whether hidden runs are seen, rust/desk/src/shown.rs, and open copies heard, ear.rs. A timing is seen and not heard; the owner's own game is told nothing.)
  for (const [k, file] of [['STARGATE_SHOW', 'show.json'], ['STARGATE_SOUND', 'sound.json']]) (k === 'STARGATE_SHOW' ? t.play : t.timing) ? delete env[k] : (env[k] = path.join(dir, file));
  // (By it the game and its tools tell frame figures or none: rust/desk/src/bench.rs. The owner's own game is told nothing.)
  t.play ? delete env.STARGATE_TIMING : (env.STARGATE_TIMING = t.timing ? '1' : '0');
  for (const k of NEVER) delete env[k];
  const most = me.tested;
  const there = me.away && away(env, dir, far, me, longest(me.purpose, most));
  const share = t.timing || me.away ? undefined : follows(dir, me.id, () => ready(dir), () => mode(dir));
  const held = !me.away && (await holds(dir, t.timing, { ticket: me.id, purpose: me.purpose, tested: most, share: share?.file }));
  Object.assign(env, share?.env(held));
  const beat = setInterval(write, 30_000);
  const deaf = tests?.calls === 1 ? follow(dir, me, me.away ? beyond : about, write) : undefined;
  const slows = setInterval(() => { me.slow ||= mode(dir) === 'slow' || undefined; share?.look(); }, BEAT_MS); // Not an animation: a script's own look.
  const seen = watch(() => ready(dir), me.id, t.timing);
  let code = await new Promise((done) => {
    const [cmd, ...rest] = there ? instead(t.command) : t.command;
    // (npm and the like are .cmd files, which Windows starts through its shell only.)
    const child = /^(npm|npx)$/.test(cmd) ? spawn(`${cmd}.cmd`, rest, { stdio: 'inherit', env, shell: true }) : spawn(cmd, rest, { stdio: 'inherit', env });
    child.on('error', (e) => {
      console.error(`[turn] ${e.message}`);
      done(1);
    });
    child.on('exit', (c) => done(c ?? 1));
  });
  clearInterval(beat);
  clearInterval(slows);
  share?.end();
  deaf?.();
  const hung = stopped(dir, me.purpose, most);
  if (hung) {
    code = 124;
    console.error(hung);
  }
  if (t.timing && me.slow) console.log('[turn] the owner put the turns in the mode Slower during this timing: its figures do not count. Ask for it again; it waits until that is over.');
  const load = me.away ? (seen(), undefined) : seen();
  const why = me.away && wasLost(dir, me.id);
  if (there) await there(why ? undefined : code);
  if (why) {
    // (It goes back to the place it had, for this computer, or for either where the laptop was only short of memory, what had passed not run again; one asked for there alone, a trial of it, ends.)
    const { id, who, kind, asked } = me;
    const again = later(why);
    gaveBack(dir, me, why);
    rmSync(file, { force: true });
    gone(dir, id);
    console.log(`[turn] the laptop did not do it (${why}): ${process.env.STARGATE_THERE ? 'asked for there alone, it ends' : again ? 'it is back in line, and may go there again in five minutes' : 'it waits for its turn here'}`);
    if (process.env.STARGATE_THERE) return code || 1;
    writeFileSync(path.join(dir, `${id}.place`), JSON.stringify({ id, who, root: me.root, kind, asked, at: Date.now() }));
    if (again) process.env.STARGATE_LATER = String(again);
    else process.env.STARGATE_HERE = 'back';
    return main();
  }
  const kept = left(dir, me);
  if (kept.length) {
    writeFileSync(file, JSON.stringify({ ...me, kind: 'open', timing: false, kept, load, code }));
    over = !(await handed(dir, file, me));
  }
  // (How long one that failed took says nothing of the next.)
  if (!kept.length && !t.play && code === 0) console.log(ended(me, Date.now()));
  const see = t.play ? [] : toSee(doing);
  if (see.length) console.log(`[turn] look at each picture for what it must show; one without it is a miss: say so, never take it for an answer\n${see.join('\n')}`);
  if (over) await ends(dir, me, code, load);
  else console.log('[turn] its copy stays open and keeps this turn until it is closed: close it as soon as you have done with it');
  await locked(dir, () => notes(dir, t.who));
  return code;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  // (What reads its words may be gone, a pipe closed: a turn is waited for all the same. The owner's game, 2026-12-23: its asker fell at its second word, as the
  // first of two jobs ended, and the game opened beside the other.)
  for (const out of [process.stdout, process.stderr]) out.on('error', () => {});
  main().then((c) => process.exit(c), (e) => {
    console.error(`[turn] ${e.message}`);
    process.exit(1);
  });
}
