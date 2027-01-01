// The laptop on the home network, a fourth place for the sessions' jobs (the owner, 2026-12-29: "do you think we could set it up on a network and use its power as a 4th slot?", "you can set up the laptop as a
// 4th slot"; docs/workflow/16-the-laptop.md). A job that only runs the Rust game's tests, or searches with no window, may go there: what changed of its checkout is sent, cargo builds and tests it there, and all it says comes back. How it is
// reached is told in `laptop.json` beside the turns, never in the repository: `{ config, host, address, folder }`, ssh's own settings and the laptop's folder. No such file, or `laptop-off.json` there: no such place.
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { gunzipSync, gzipSync } from 'node:zlib';
import { cards, fit } from './laptopCard.mjs';
import { doing, tells } from './laptopThere.mjs';
import { LONG } from './rustTests.mjs';

/** Those whose tests need nothing of this computer but their checkout: not `overview`, which asks git, nor `frames`, which has ffmpeg read videos. */
export const CRATES = ['ascended', 'base', 'cache', 'desk', 'draw', 'forms', 'launcher', 'make', 'packet', 'painted', 'rules', 'sim', 'sound', 'tailor', 'today', 'tools', 'ui', 'world'];
/** The crates whose tests draw by its graphics card, another than here. */
const DRAWN = ['ascended', 'desk', 'draw', 'ui'];
/** What a test says that went wrong by the clock, the computer being slower, or by the card. */
const ITS = /\b(?:in time|too (?:long|late|slow)|timed? ?out|elapsed|deadline|waited|slower|took|seconds?|\d+(?:\.\d+)? ?m?s)\b|\b(?:adapter|wgpu|graphics card|device lost)\b/i;
/** Whether what `log` says of `crate`, that went wrong there, may be that computer's doing: it is run again here before it counts. A test of the world's that waits so long for the land ran out of time there (rivers,
 *  2026-12-29). One that does not compile would not here either, nor would a sum that comes out wrong: run again here all the same, eight of better-land's on 2026-12-30 waited ten minutes each to be told so. */
export const doubtful = (log, crate) => !/^error: could not compile/m.test(log) && (!crate || DRAWN.includes(crate) || !/ panicked at /.test(log) || log.split(/ panicked at /).slice(1).some((p) => ITS.test(p.split('\n').slice(1, 5).join('\n'))));
export const DOUBT = 'what failed there may be its slower processor or its other graphics card';
/** So many jobs at once there (the owner, 2026-12-29: "you can give it a 2nd slot, the laptop"). */
export const PLACES = 2;
/** GB of memory the laptop must have free for a job; for a `big` one. */
const FREE_GB = 4;
const BIG_GB = 7;
/** Longer than so, one that takes both places is a long one. */
const LONG_MS = 15 * 60_000;
/** The crates whose programs may run there without their tests: they open no window and draw nothing. */
const RUNS = ['base', 'forms', 'packet', 'rules', 'sim', 'world'];
const CARGO = /\bcargo(?:\.exe)?[ \t]+((?:test|run|check|clippy)\b[^\n;|&<>()]*)/g;
/** The calls of cargo in a text that go there with it (scripts/laptopCargo.mjs), each its words. */
const calls = (rest) => [...rest.matchAll(CARGO)].map((m) => m[1].trim().replace(/\s\d$/, '').split(/\s+/).map((w) => w.replace(/^["']|["']$/g, '')));
/** The calls of the game's driver in a text, each its words; those that may go there: the game of the checkout built, a list done in it, closed (scripts/laptopDrive.mjs). */
const DRIVE = /(?:\bnode(?:\.exe)?[ \t]+)?["']?([^\s"'=;|&<>()]*\bdrive\.mjs)["']?[ \t]+([^\n;|&<>]*)/g;
const drives = (rest) => [...rest.replace(/\\\r?\n/g, ' ').matchAll(DRIVE)].map((m) => ({ file: m[1], words: m[2] }));
const driven = ({ words }) => /(^|\s)--build(\s|$)/.test(words) && /(^|\s)["']?--do=/.test(words) && !/--(?:open|build|before|keep|resume|logs|from-run|from-report)=|--(?:pads|resume)\b/.test(words);
const looksOnly = (words) => ['check', 'clippy'].includes(words[0]);
/** The docs' tool: `cargo run -p tools -- docs`, with its check or not. */
const docs = (words) => words[0] === 'run' && words.includes('tools') && words[words.indexOf('--') + 1] === 'docs' && words.includes('--');
/** Why a call of cargo cannot be done there; undefined, it can. */
export function may(words) {
  const crate = words[words.findIndex((w) => w === '-p' || w === '--package') + 1];
  // (Whether it compiles, and the compiler's advice, of any crate or all: nothing is run. The docs' tool reads the checkout and writes its made pages there, which come back.)
  const looks = looksOnly(words);
  if (looks && words.includes('--fix')) return 'it changes the files';
  if (!looks && (!words.some((w) => w === '-p' || w === '--package') || !CRATES.includes(crate))) return 'it is of no crate that is tested there';
  // (The game's pictures with no window.)
  const drawn = crate === 'desk' && words.includes('--quiet') && words.some((w) => w.startsWith('--shot='));
  if (words[0] === 'run' && !drawn && !docs(words) && !(RUNS.includes(crate) && words.some((w) => w === '--example' || w === '--bin'))) return 'it may open a window';
  if (words.some((w) => /[A-Za-z]:[\\/]|^\/[a-z]\/|(^|[=/\\])\.\.([/\\]|$)|^--(manifest-path|target-dir|target|config)\b/.test(w))) return 'it names a folder of this computer';
  return undefined;
}
/** The words of a job's calls of the tests' script, "long" by what it is. */
const whole = (tests) => tests.words.flatMap((w) => (w === 'long' ? LONG : [w])).filter((w) => w !== '--all');
/** What its card of four GB does not hold even alone: the flight to a moon, 2026-12-29. */
const full = (tests) => whole(tests).some((w) => w === 'desk' || /^desk:(?:.*,)?jumper(?:,|$)/.test(w)) || calls(tests.rest ?? '').some((c) => c[0] === 'test' && c.includes('desk') && (!c.some((w) => /^--(test|lib|bin)$/.test(w)) || c.includes('jumper')));
/** Whether a job takes so much there that nothing goes beside it (the owner, 2026-12-29: "Even if it means taking both slots like a timing would"): `memory` of desk takes six of its sixteen GB at its height; `opening`
 *  holds two worlds on its card of four GB, which ran out twice that day, both times beside another that draws; a program that searches takes all the threads. `tests` as for `goes`. */
export const big = (tests) => whole(tests).some((w) => w === 'desk' || /^desk:(?:.*,)?(?:memory|opening)(?:,|$)/.test(w))
  || calls(tests.rest ?? '').some((c) => (c[0] === 'run' && !docs(c)) || (c[0] === 'test' && c.includes('desk') && (!c.some((w) => /^--(test|lib|bin)$/.test(w)) || c.some((w) => /^(memory|opening)$|\$/.test(w)))));
/** Whether it opens worlds on its card of four GB: one at a time there, beside one that does not. (2026-12-30: the editor's grounds beside the desk's rings, twenty minutes of tests lost as the card was full.) The small
 *  tests in a crate's own files take next to nothing of it. */
export const draws = (tests) => whole(tests).some((w) => { const [crate, units] = w.split(':'); return DRAWN.includes(crate) && units !== 'lib'; })
  || drives(tests.rest ?? '').length > 0 || calls(tests.rest ?? '').some((c) => !looksOnly(c) && DRAWN.some((d) => c.includes(d)) && !(c[0] === 'test' && c.includes('--lib')));
/** How much of that card a job may take at once, MB, by what its programs took there (`known`, `cards` of scripts/laptopCard.mjs): the most of any; without end where one was never measured, or opens the game. */
export function card(tests, known) {
  const of = (crate, units) => (DRAWN.includes(crate) ? (units ?? known.units(crate)) : [])?.map((u) => (u === 'lib' ? 0 : known.mb(`${crate}:${u}`))) ?? [Infinity];
  const named = whole(tests).flatMap((w) => { const [crate, units] = w.split(':'); return of(crate, units?.split(',')); });
  const called = calls(tests.rest ?? '').filter((c) => !looksOnly(c) && !docs(c)).flatMap((c) => {
    const crate = DRAWN.find((d) => c.includes(d));
    const units = c.flatMap((w, k) => (w === '--test' ? [c[k + 1]] : w === '--lib' ? ['lib'] : []));
    return !crate ? [] : c[0] === 'test' ? of(crate, units.length ? units : undefined) : [Infinity];
  });
  return Math.max(0, ...named, ...called, ...(drives(tests.rest ?? '').length ? [Infinity] : []));
}
/** What such programs, `name:unit`, take of it: for those a job has still to run; of its card too, where what is `known` of it is given. */
export const needs = (words, rest = '', known = undefined) => ({ big: big({ words, rest }), draws: draws({ words, rest }), ...(known && { card: card({ words, rest }, known) }) });
/** The programs of a job in the order they are run there, each lot by a call of cargo: first those that keep the other place shut, then those that draw, or a job held both places to its end for one of its programs
 *  (the owner, 2026-12-30: "It looks like the laptop is being underused": 25 minutes at a fifth of its processor). */
export function lots(todo) {
  const rank = ({ name, unit }) => { const n = needs([`${name}:${unit}`]); return n.big ? 0 : n.draws ? 1 : 2; };
  const all = new Map();
  for (const t of todo) { const k = `${rank(t)} ${t.name}`; all.set(k, [...(all.get(k) ?? []), t]); }
  return [...all].sort(([a], [b]) => a[0] - b[0]).map(([, some]) => some);
}
const SSH = process.platform === 'win32' ? 'C:/Windows/System32/OpenSSH/ssh.exe' : 'ssh';

export function laptop(dir) {
  if (existsSync(path.join(dir, 'laptop-off.json'))) return undefined;
  try {
    const l = JSON.parse(readFileSync(path.join(dir, 'laptop.json'), 'utf8'));
    return l.host && l.address && l.folder ? { ...l, dir } : undefined;
  } catch {
    return undefined;
  }
}

/** What may stand beside the tests in a job's script: it takes next to nothing of this computer. */
const LIGHT = new Set('[ [[ awk basename break case cat cd cmp continue cp cut date declare diff dirname done echo egrep esac exit export false fi for git grep head in local ls mapfile mkdir mv printf read return rm rmdir sed seq set shift sleep sort tail tee test touch tr trap true uniq unset wait wc'.split(' '));
const FIRST = /^(?:(?:if|then|else|elif|while|until|do|!|time|timeout(?:\s+-\S+(?:\s+\d+\w*)?)*\s+\d+\w*|(?:bash|sh)\s+-l?c|\w+=\S*)(?:\s+|$))+/;
/** What else would be heavy here, or not the same there: other work of cargo's, a program built, the game, what is told to it by the environment. */
const HEAVY = /\bcargo(?:\.exe)?[ \t]+(?!and\b|or\b)[+$\w-]|\.exe\b|\b(?:drive\.mjs|vitest|npm|npx|python3?|powershell|eval|xargs)\b|\b(?:STARGATE_(?!WORLDS\b|ANSWERS\b|HERE\b)\w+|RUSTFLAGS|RUSTUP_\w+|CARGO_(?!TARGET_DIR\b|TERM_COLOR\b|INCREMENTAL\b|BUILD_JOBS\b)\w+)=/;
function light(rest) {
  const words = rest.replace(/(^|\s)#.*$/gm, '$1').replace(CARGO, '').replace(/\\\r?\n/g, ' ').replace(DRIVE, (said, file, more) => (driven({ words: more }) ? 'true' : said)).replace(/\S*\btools(?:\.exe)?["']?[ \t]+docs\b/g, 'true');
  if (HEAVY.test(words)) return false;
  const [own, plain] = [new Set([...words.matchAll(/(\w+)\s*\(\)\s*\{/g)].map((m) => m[1])), words.replace(/'[^']*'|"[^"]*"/g, 'Q').replace(/\$?\(\([^\n]*?\)\)/g, 'true').replace(/\$\{[^}\n]*\}/g, 'V')];
  return plain.replace(/\d?>{1,2}\s*(?:&\d|[^\s;|&]+)|<\s*\S+/g, '').split(/[\n;|(){}]|&&?/).every((p) => {
    const said = p.trim().replace(FIRST, '').trim();
    const [first, next] = said.split(/\s+/);
    // (Of a call of the tests' script, what stood before its name; a script read with the job's words.)
    return !first || LIGHT.has(first) || own.has(first) || /^\w+=\S*$/.test(first) || first === '$' || (/^node(\.exe)?$/.test(first) && (!next || /(^|[\\/])scripts[\\/]$|^Q?$/.test(next) || !/\.\w+$/.test(next))) || (/^(bash|sh)$/.test(first) && (!next || (/\.sh$/.test(next) && rest.split('\n')[0].includes(next))));
  });
}
/** Whether a job may go there: `tests` as `wanted` of scripts/turnTests.mjs gives them. All that is heavy in it is tests, or a search or count with no window. */
export const goes = (tests, env = process.env) => {
  const [crates, all] = [whole(tests).map((w) => w.split(':')[0]), calls(tests.rest)];
  return crates.length + all.length + drives(tests.rest).length > 0 && !full(tests) && !env.STARGATE_KEEP && crates.every((c) => CRATES.includes(c)) && all.every((c) => !may(c)) && light(tests.rest);
};

/** Whether the tests' script that `text` calls is one that sends its work there, two jobs at once: a checkout's own, older, would do it all here, beside the turns and uncounted, or end the other's job there. */
export const knows = (text, cwd = process.cwd()) => {
  // (A script may name its folder once: `S=F:/...; node $S/rustTests.mjs`.)
  const names = Object.fromEntries([...text.matchAll(/(?:^|[\s;])(\w+)=["']?([^\s;"'$]+)/g)].map((m) => [m[1], m[2]]));
  const named = (f) => f.replace(/\$\{?(\w+)\}?/g, (v, n) => names[n] ?? v).replace(/^\/([a-z])\//i, '$1:/');
  // (Wherever it goes first: the driver is the checkout's own, and so may the tests' script be.)
  const from = [cwd, ...[...text.matchAll(/(?:^|[\s;&(])cd\s+["']?([^\s"';&|)]+)/g)].map((m) => path.resolve(cwd, named(m[1])))].flatMap((d) => [d, path.join(d, 'rust')]);
  const there = (file) => from.map((d) => path.resolve(d, named(file))).filter((f) => existsSync(f));
  const say = (all, words) => all.length > 0 && all.every((f) => existsSync(f) && readFileSync(f, 'utf8').includes(words));
  const files = [...text.matchAll(/([^\s"'=]*rustTests\.mjs)/g)].map((m) => there(m[1]));
  const drivers = drives(text).map(({ file }) => there(file));
  return (files.length + drivers.length > 0 || calls(text).length > 0) && drivers.every((d) => say(d, 'laptopDrive.mjs')) && files.every((d) => say(d.map((f) => path.join(path.dirname(f), 'laptop.mjs')), 'PLACES'));
};

/** The jobs there now, of the turns `dir` keeps, by their numbers; not `id`. */
export const beside = (dir, id) => readdirSync(dir).filter((f) => f.endsWith('.ticket')).flatMap((f) => {
  try {
    const t = JSON.parse(readFileSync(path.join(dir, f), 'utf8'));
    return t.away && t.started && t.id !== id ? [t.id] : [];
  } catch {
    // (Being written: it is there.)
    return [path.basename(f, '.ticket')].filter((o) => o !== id);
  }
});

/** Whether the turn `me` may start there now, among `all`: two at a time, none beside a big one, those that draw as far as its card holds them together; those the owner put first before the others, then by when they
 *  were asked for. One that must wait for what is there holds back nobody. */
export function free(all, me) {
  const there = all.filter((t) => t.started && t.away);
  const may = (t) => t?.far && !t.started && !t.mends && there.length < PLACES && !there.some((o) => o.big || t.big || !fit(o, t));
  const mine = all.find((t) => t.id === me.id);
  if (!may(mine)) return false;
  const put = (t) => t.put ?? 1e9;
  // (One that would take both places for long lets the short ones that wait go first, or they would all stay here; not one that the owner put first.)
  const yields = (t) => Boolean(t.big && t.lasts > LONG_MS && t.put === undefined);
  const others = all.filter((t) => may(t) && t.id !== me.id);
  if (yields(mine) && others.some((t) => !yields(t))) return false;
  return !others.some((t) => yields(t) === yields(mine) && (put(t) < put(mine) || (put(t) === put(mine) && (t.asked < mine.asked || (t.asked === mine.asked && t.id < mine.id)))));
}

/** Whether it takes a job, by the owner's overview here, which holds a line open to it and writes what it says (rust/overview, `read/joined.rs`): at once, and no call of ours. Undefined, it is not told of now. */
export function heard(dir, now = Date.now()) {
  try {
    const { at, opens: is } = JSON.parse(readFileSync(path.join(dir, 'laptop-says.json'), 'utf8'));
    return Math.abs(now - at) < 12_000 ? is === 'yes' : undefined;
  } catch {
    return undefined;
  }
}
/** Asked first, then every so often by a turn that waits: whether it answers. */
export async function asks(l, every = 10_000, ask = answers, now = Date.now) {
  let yes = Boolean(l) && (heard(l.dir, now()) ?? (await ask(l)));
  let at = now();
  return () => {
    const told = heard(l?.dir, now());
    if (told !== undefined) return (yes = told);
    if (l && now() - at >= every) {
      at = now();
      ask(l).then((y) => (yes = y));
    }
    return yes;
  };
}

/** Whether the job `me` only runs tests, of crates that may be tested there, but by a script of its own round them (its words, `text`): it could go there, asked for plainly. (Of a day's jobs,
 *  2026-12-29, 59 could go there, and 224 more, sixteen hours of them, but for that.) */
export const hidden = (me, text, tests) => {
  const crates = tests?.calls ? tests.words.filter((w) => !w.startsWith('--')).map((w) => w.split(':')[0]) : [...text.matchAll(/\s-p\s+([\w-]+)/g)].map((m) => m[1]);
  return !me.far && !me.timing && me.lasts > 5 * 60_000 && Boolean(me.plan?.includes('test')) && me.plan.every((k) => ['build', 'test', 'check'].includes(k)) && crates.length > 0 && crates.every((c) => CRATES.includes(c));
};
const HIDDEN = '[turn] it only runs tests: with nothing else heavy in its script than scripts/rustTests.mjs, `cargo test -p`, `check` or `clippy`, `cargo run -p ... --example` or `-p tools -- docs`, no program started by its .exe nor folder of this computer named to them, such a job may be done on the laptop, beside those here (docs/workflow/16-the-laptop.md)';
/** Whether the job `me` builds the game, opens it and does a list in it, but with the build and the copy each by itself: as one command it could go there. */
const opened = (me, text) => !me.far && !me.timing && ['open', 'pictures'].includes(me.kind) && /\bcargo(?:\.exe)?[ \t]+build\b[^\n]*-p[ \t]+desk\b/.test(text) && drives(text).some(({ words }) => /--open=/.test(words) && /--do=/.test(words));
const OPENED = '[turn] it builds the game, then opens it for a list: as `node tools/drive.mjs <folder> --build --do=<file>` (in the place of the cargo build and of --open=), with nothing else heavy in its script, it may be done on the laptop, beside those here; the pictures come back in <folder> (docs/workflow/16-the-laptop.md)';
/** An hour: so long one that failed there may be tried here. */
const DOUBTS_MS = 60 * 60_000;
/** Whether a job told to stay here (`STARGATE_HERE`, `why`) does: one given back (`back`, by the turn itself), one that needs the card, one whose folder's last there failed. No other (the owner, 2027-01-01, "Build all
 *  three": in 36 hours up to five hours of jobs were kept here so, small sums among them, for a game that had fallen there). */
export const stays = (why, me, tests, past, now = Date.now()) => why === 'back' || draws(tests) || past.some((d) => d.away && d.code && d.root === me.root && now - d.ended < DOUBTS_MS);
/** What a job's own script says of staying here, as the command may. */
export const keeps = (text = '') => /\bSTARGATE_HERE=["']?(\w+)/.exec(text)?.[1];
/** The laptop, where the turn `me` may be done there, its ticket saying what it takes of it. */
export function offered(dir, me, tests, text, past, why = process.env.STARGATE_HERE || keeps(text)) {
  const could = tests && !me.timing && goes(tests) && knows(text) ? laptop(dir) : undefined;
  const far = could && why && stays(why, me, tests, past) ? undefined : could;
  if (far && why) console.log('[turn] STARGATE_HERE is not heeded: nothing in this job draws, so the laptop may do it (docs/workflow/16-the-laptop.md). Leave it out');
  const mb = far && draws(tests) ? card(tests, cards(dir, me.root)) : Infinity;
  Object.assign(me, { far: far ? true : undefined, big: (far && big(tests)) || undefined, draws: (far && draws(tests)) || undefined, card: Number.isFinite(mb) ? mb : undefined });
  return far;
}

/** What to tell a job that could go there, asked for another way. */
export const advice = (me, text, tests) => (hidden(me, text, tests) ? HIDDEN : opened(me, text) ? OPENED : undefined);

/** A session's title, by its short name, as the owner's overview has it (it alone writes that file): the laptop's says the same. */
export function titled(dir, who) {
  try {
    return JSON.parse(readFileSync(path.join(dir, 'names.json'), 'utf8'))[who];
  } catch {
    return undefined;
  }
}

/** Written down as one that the laptop gave back, for the owner's overview (2026-12-29: "make sure the desktop knows the history of the laptop's jobs"): it is no turn that ended, and no guess goes by it. */
export function gaveBack(dir, me, why) {
  const { who, purpose, kind, root, asked, started } = me;
  appendFileSync(path.join(dir, 'laptop-back.jsonl'), `${JSON.stringify({ who, purpose, kind, root, asked, started, ended: Date.now(), away: true, why })}\n`);
}

const lost = (dir, id) => path.join(dir, `${id}.lost`);
/** Said by the tests' script where the job was cut off there: its turn does it here instead. */
export const loses = (dir, id, why) => id && writeFileSync(lost(dir, id), why);
export const isLost = (dir, id) => existsSync(lost(dir, id));
/** Why, once; undefined, it was not. */
export function wasLost(dir, id) {
  const file = lost(dir, id);
  if (!existsSync(file)) return undefined;
  const why = readFileSync(file, 'utf8');
  rmSync(file, { force: true });
  return why;
}

/** What runs out of memory there would not here. */
const SHORT = /memory allocation of \d+ bytes failed|os error 1455|paging file is too small|out of memory|LNK1102/i;
/** How a run there ends that was stopped as the laptop's own overview was closed (scripts/laptopThere.mjs). */
export const SHUT = 97;
/** Whether a run that ended with `code`, having said `text` (a program's own, `runs`: it ends as it likes, ssh's own word being 255), says nothing of the code it was to test: the network, the disk there, a crate that could not be fetched. */
export const cut = (code, text, runs = false) => (runs ? [-1, 255, SHUT].includes(code) : ![0, 101].includes(code)) || (code !== 0 && SHORT.test(text)) || (code === 101 && !/^error\[E\d+\]|^test result:/m.test(text) && /failed to (?:download|get|fetch|query)|no matching package|not enough space on the disk|os error 112/i.test(text));

/** Whether it answers just now, and takes a job: its owner may have paused it on the laptop itself, by its own overview, or closed that. */
export const answers = async (l, ms = 1500) => (await opens(l, ms)) && (!l.host || ask(l, ['open'], undefined, 15_000).then((said) => said.trim() === 'yes', () => false));
const opens = (l, ms) => new Promise((done) => {
  const s = net.connect({ host: l.address, port: l.port ?? 22 });
  const over = (yes) => { s.destroy(); done(yes); };
  s.setTimeout(ms, () => over(false));
  s.once('connect', () => over(true)).once('error', () => over(false));
});

/** What a checkout is called there: its folder's name, and what tells it from another of that name; and from the same one's, where two of its jobs are there at once (`second`). */
export const named = (root) => `${path.basename(root).replace(/[^\w.-]/g, '-')}-${createHash('sha256').update(path.resolve(root).toLowerCase()).digest('hex').slice(0, 6)}${process.env.STARGATE_SECOND ? '-2' : ''}`;
/** Whether another job of the same checkout is there, in the folder it has: this one has a second, for the first may be building what is changed meanwhile. */
const second = (dir, me) => beside(dir, me.id).some((id) => {
  try {
    const t = JSON.parse(readFileSync(path.join(dir, `${id}.ticket`), 'utf8'));
    return t.root === me.root && !t.second && (t.started < me.started || (t.started === me.started && t.id < me.id));
  } catch {
    return true;
  }
});

const itsText = (from) => readFileSync(path.join(import.meta.dirname, from), 'utf8');
// (Read once: changed here while a job runs, it is not the one the job began with there.)
const SIDE = itsText('laptopThere.mjs');
/** The laptop's own side, by its version: two sessions' scripts are not always the same, and the older one, sent a moment later, took the place of the other as its job began (2026-12-30). By one name
 *  for all, whether it takes a job: asked before anything is sent, and by the overview. */
export const sideOf = (words, text = SIDE) => (['open', 'joined'].includes(words[0]) ? 'there.mjs' : `there-${createHash('sha256').update(text).digest('hex').slice(0, 8)}.mjs`);
const there = (l, words) => spawn(SSH, [...(l.config ? ['-F', l.config] : []), l.host, ...(l.node ?? [`${l.folder}/node/node.exe`]).map((w) => w.replaceAll('/', '\\')), `${l.folder}/${sideOf(words)}`, ...words], { stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
/** Runs one of its scripts to the end, `input` given to it. */
function ask(l, words, input, ms, sent) {
  return new Promise((done, fail) => {
    const child = there(l, words);
    const out = [];
    const wrong = [];
    const late = setTimeout(() => { child.kill(); fail(new Error('it did not answer in time')); }, ms); // Not an animation: a script's own wait.
    child.stdout.on('data', (d) => out.push(d));
    child.stderr.on('data', (d) => wrong.push(d));
    child.stdin.on('error', () => { /* said by how it ends */ });
    child.on('error', fail);
    child.on('close', (code) => {
      clearTimeout(late);
      if (code) fail(new Error(Buffer.concat(wrong).toString().trim().split('\n').at(-1) || `it ended with ${code}`));
      else done(Buffer.concat(out).toString());
    });
    // (A megabyte at a time where how far it is has to be told.)
    const next = (at) => at >= input.length ? child.stdin.end() : child.stdin.write(input.subarray(at, at + 1e6), (e) => { if (!e) { sent(Math.min(at + 1e6, input.length)); next(at + 1e6); } });
    if (sent) next(0);
    else child.stdin.end(input);
  });
}

/** What is to be sent of a checkout for the laptop to hold it as it is here: `tree` as `treeOf` of scripts/rustTests.mjs gives it, `has` what it holds. */
export function pack(root, tree, has) {
  const changed = [...tree].filter(([p, hash]) => has[p] !== hash).map(([p]) => p).filter((p) => existsSync(path.join(root, p)));
  const gone = Object.keys(has).filter((p) => !tree.has(p));
  if (!changed.length && !gone.length) return undefined;
  const files = changed.map((p) => readFileSync(path.join(root, p)));
  const head = JSON.stringify({ files: changed.map((p, k) => [p, files[k].length]), gone, tree: Object.fromEntries(tree) });
  return { count: changed.length + gone.length, packed: gzipSync(Buffer.concat([Buffer.from(`${head}\n`), ...files]), { level: 1 }) };
}

/** Puts the checkout there as it is, for the job `about` (its ticket, for the laptop's own overview); `tool`, the compiler here: another there would not test the same. `says`, told what it is at. */
export async function send(l, root, tree, tool, about, says = () => {}) {
  says('Asking what the laptop has of it');
  const has = JSON.parse(await ask(l, ['has', named(root), Buffer.from(JSON.stringify(about)).toString('base64url')], undefined, 60_000));
  const needs = about.big ? BIG_GB : FREE_GB;
  if (has.memory < needs) throw new Error(`it has ${has.memory.toFixed(1)} GB of memory free, ${needs} are needed`);
  if (has.tool !== tool) throw new Error(`it builds with ${has.tool}, not ${tool}`);
  const it = pack(root, tree, has.tree);
  if (it) {
    const mb = (n) => (it.packed.length < 1e6 ? (n / 1e6).toFixed(1) : Math.round(n / 1e6));
    const whole = `${it.count} file${it.count > 1 ? 's' : ''}, `;
    says(`Sending ${whole}0 of ${mb(it.packed.length)} MB`);
    await ask(l, ['take', named(root)], it.packed, 10 * 60_000, (n) => says(n < it.packed.length ? `Sending ${whole}${mb(n)} of ${mb(it.packed.length)} MB` : `Unpacking ${whole}${mb(n)} MB`));
  }
  says('Starting it on the laptop');
  return it ? { count: it.count, mb: it.packed.length / 1e6 } : { count: 0, mb: 0 };
}

/** cargo there, in the place of cargo here: a program that says the same and ends as it does; ended, so is what runs there, its input being cut. */
export const cargo = (l, root, id, words) => there(l, ['run', named(root), id, ...words]);
/** One of its programs run there to its end, or until its turn's time is over: how it ended, and the last of all it said; `tell`, each part of it as it comes, and from which of its voices. */
export async function ran(l, dir, root, id, words, crate, tell = () => {}) {
  const hears = tells(dir, id);
  let said = '';
  const code = await new Promise((done) => {
    const run = cargo(l, root, id, words);
    const late = setTimeout(() => run.kill(), Number(process.env.STARGATE_AWAY)); // Not an animation: a script's own wait.
    for (const from of ['stdout', 'stderr']) run[from].on('data', (d) => { tell(d, from); said = (said + d.toString('latin1')).slice(-200_000); hears(d.toString('latin1'), crate); });
    run.on('error', () => done(-1));
    run.on('close', (c) => { clearTimeout(late); done(c ?? -1); });
  });
  return { code, said };
}
/** Speaks of the job every so often while it runs there, `lasts` how long it should take now: one that is spoken of no more is stopped there (`nobodys`). What ends that. */
export function speaks(l, id, lasts, every = 20_000) {
  const say = () => ask(l, ['open', '-', `${id}=${Math.round(lasts() ?? 0)}`], undefined, 15_000).catch(() => { /* out of reach: the job is lost by another way */ });
  const often = setInterval(say, every); // Not an animation: a script's own look.
  often.unref();
  return () => clearInterval(often);
}
/** Said there once the job is done, or cut off: what it had started there ended with the line to it, and could not say so itself. */
export const over = (l, root, id, code, ms = 20_000) => ask(l, ['over', named(root), id, String(code)], undefined, ms).catch(() => { /* its next job puts this one away */ });

/** The laptop's own side and what holds it to its owner's mode, as they are here: some kilobytes, sent with each job, written there where they differ, whole or not at all: another job may be starting by them. */
export const bring = (l) => {
  const own = Object.fromEntries([['there.mjs', SIDE], [sideOf([]), SIDE], ['turnCap.ps1', itsText('turnCap.ps1')]]);
  const takes = `const f=require('fs'),p=[];process.stdin.on('data',d=>p.push(d)).on('end',()=>{for(const n of f.readdirSync('${l.folder}'))if(/^there-[0-9a-f]{8}[.]mjs$/.test(n)&&Date.now()-f.statSync('${l.folder}/'+n).mtimeMs>6048e5)f.rmSync('${l.folder}/'+n);for(const [n,t] of Object.entries(JSON.parse(Buffer.concat(p)))){const to='${l.folder}/'+n,by=to+process.pid;if(f.existsSync(to)&&f.readFileSync(to,'utf8')===t)continue;f.writeFileSync(by,t);f.renameSync(by,to)}})`;
  execFileSync(SSH, [...(l.config ? ['-F', l.config] : []), l.host, `${l.folder.replaceAll('/', '\\')}\\node\\node.exe`, '-e', `"${takes}"`], { input: JSON.stringify(own), timeout: 30_000, windowsHide: true, stdio: ['pipe', 'ignore', 'pipe'] });
};
/** Puts the job's checkout there, by its ticket, but for what is known better `now`: before each call of cargo, only what changed since the last. */
export function begin(l, dir, root, id, tree, tool, now = {}) {
  bring(l);
  const { who, purpose, kind, asked, started, lasts, tested, big, draws: drawing, brief } = { ...JSON.parse(readFileSync(path.join(dir, `${id}.ticket`), 'utf8')), ...now };
  return send(l, root, tree, tool, { id, who, whose: titled(dir, who), purpose, kind, lasts, tested, big, draws: drawing, brief, waited: started - asked, with: beside(dir, id) }, (words) => doing(dir, id, words));
}
/** What the last run there wrote in the checkout: `[path, contents]`. */
export const wrote = async (l, root) => JSON.parse(gunzipSync(Buffer.from(await ask(l, ['wrote', named(root)], undefined, 5 * 60_000), 'base64'))).map(([p, d]) => [p, Buffer.from(d, 'base64')]);

/** The folder that such a turn's programs look in first: a `cargo` for the shells alone, scripts/laptopCargo.mjs; Node finds cargo.exe, as our own scripts want it. */
export function before(dir) {
  const [at, cargo] = [path.join(dir, 'laptop-cargo'), path.join(import.meta.dirname, 'laptopCargo.mjs').replaceAll('\\', '/')];
  const said = `#!/bin/sh\nexec node "${cargo}" "$@"\n`;
  if (!existsSync(path.join(at, 'cargo')) || readFileSync(path.join(at, 'cargo'), 'utf8') !== said) {
    mkdirSync(at, { recursive: true });
    writeFileSync(path.join(at, 'cargo'), said, { mode: 0o755 });
  }
  return at;
}
/** A command that is cargo itself is started by no shell: the same stand-in, by its name. */
export const instead = ([cmd, ...rest]) => (/^cargo(\.exe)?$/.test(cmd) ? [process.execPath, path.join(import.meta.dirname, 'laptopCargo.mjs'), ...rest] : [cmd, ...rest]);
/** The turn `me` goes there, `ms` at most: its environment says so. What is to be called once it is over, with how it ended; with nothing, it was lost. */
export function away(env, dir, l, me, ms) {
  env.STARGATE_AWAY = String(ms);
  if (second(dir, me)) {
    me.second = true;
    writeFileSync(path.join(dir, `${me.id}.ticket`), JSON.stringify(me));
    env.STARGATE_SECOND = process.env.STARGATE_SECOND = '1';
  }
  const name = Object.keys(env).find((k) => /^path$/i.test(k)) ?? 'PATH';
  env[name] = [before(dir), env[name]].join(path.delimiter);
  const quiet = speaks(l, me.id, () => me.lasts);
  return async (code) => {
    quiet();
    await (code === undefined ? over(l, me.root ?? '.', me.id, 1, 5000) : over(l, me.root ?? '.', me.id, code));
    delete process.env.STARGATE_SECOND;
  };
}
