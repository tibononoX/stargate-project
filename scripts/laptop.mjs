// The laptop on the home network, a fourth place for the sessions' jobs (the owner, 2026-12-29: "do you think we could set it up on a network and use its power as a 4th slot?", "you can set up the laptop as a
// 4th slot"; docs/workflow/16-the-laptop.md). A job that only runs the Rust game's tests by scripts/rustTests.mjs may go there: what changed of its checkout is sent, cargo builds and tests it there, and all it says comes back. How it is
// reached is told in `laptop.json` beside the turns, never in the repository: `{ config, host, address, folder }`, ssh's own settings and the laptop's folder. No such file, or `laptop-off.json` there: no such place.
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { gzipSync } from 'node:zlib';

/** Those whose tests need nothing of this computer but their checkout: not `overview` and `tools`, which ask git, nor `frames`, which has ffmpeg read videos. */
export const CRATES = ['ascended', 'base', 'cache', 'desk', 'draw', 'forms', 'packet', 'rules', 'sim', 'sound', 'ui', 'world'];
/** Of them, those that draw by the graphics card, another there (tried on 2026-12-29: the libraries of desk and draw, `hud`, `memory` and `ships` pass there too, in the time they take here). */
const DRAW = ['ascended', 'desk', 'draw'];
/** Whether what `log` says of a crate that went wrong there may be the other card's doing: it is run again here before it counts. One that does not compile would not here either. */
export const doubtful = (crate, log) => DRAW.includes(crate) && !/^error: could not compile/m.test(log);
/** So many jobs at once there (the owner, 2026-12-29: "you can give it a 2nd slot, the laptop"). */
export const PLACES = 2;
/** GB of memory the laptop must have free for a job; for a `big` one. */
const FREE_GB = 4;
const BIG_GB = 7;
/** Whether a job takes so much memory there that nothing goes beside it: `memory` of desk takes six of its sixteen GB at its height; `opening` holds two worlds on its card of four GB, which
 *  ran out twice on 2026-12-29, both times beside another that draws. `tests` as for `goes`. */
export const big = (tests) => tests.words.some((w) => w === 'desk' || /^desk:(?:.*,)?(?:memory|opening)(?:,|$)/.test(w));
const SSH = process.platform === 'win32' ? 'C:/Windows/System32/OpenSSH/ssh.exe' : 'ssh';

export function laptop(dir) {
  if (existsSync(path.join(dir, 'laptop-off.json'))) return undefined;
  try {
    const l = JSON.parse(readFileSync(path.join(dir, 'laptop.json'), 'utf8'));
    return l.host && l.address && l.folder ? l : undefined;
  } catch {
    return undefined;
  }
}

/** What may stand beside the one call of the tests' script: it takes nothing of this computer. */
const BESIDE = /^(?:node(?:\.exe)?(?:\s+\S+)?|(?:bash|sh)\s+\S+\.sh|(?:cd|set|tail|head|grep|cut|tee|echo|sort)\b.*)?$/;
const REDIRECTED = /\d?>{1,2}\s*(?:&\d|[^\s;|&]+)/g;
/** Whether a job may go there: `tests` as `wanted` of scripts/turnTests.mjs gives them, all that it does. */
export const goes = (tests, env = process.env) => {
  const crates = tests.words.filter((w) => w !== '--all').map((w) => w.split(':')[0]);
  const alone = tests.rest.replace(REDIRECTED, '').split(/[\n;|]|&&/).every((p) => BESIDE.test(p.trim().replace(/^(?:bash|sh)\s+-l?c\s+/, '').replace(/^["']|["']$/g, '').trim()));
  return tests.calls === 1 && alone && crates.length > 0 && !env.STARGATE_KEEP && crates.every((c) => CRATES.includes(c));
};

/** Whether the tests' script that `text` calls is one that sends its work there, two jobs at once: a checkout's own, older, would do it all here, beside the turns and uncounted, or end the other's job there. */
export const knows = (text, cwd = process.cwd()) => {
  const files = [...text.matchAll(/([^\s"'=]*rustTests\.mjs)/g)].map((m) => path.resolve(cwd, m[1].replace(/^\/([a-z])\//i, '$1:/')));
  return files.length > 0 && files.map((f) => path.join(path.dirname(f), 'laptop.mjs')).every((f) => existsSync(f) && readFileSync(f, 'utf8').includes('PLACES'));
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

/** Whether the turn `me` may start there now, among `all`: two at a time, never two of one checkout, which has one folder there, nor any beside a big one; those the owner put first before the others, then by when they
 *  were asked for. One that must wait for what is there holds back nobody. */
export function free(all, me) {
  const there = all.filter((t) => t.started && t.away);
  const may = (t) => t?.far && !t.started && !t.mends && there.length < PLACES && !there.some((o) => o.root === t.root || o.big || t.big);
  const mine = all.find((t) => t.id === me.id);
  if (!may(mine)) return false;
  const put = (t) => t.put ?? 1e9;
  return !all.some((t) => may(t) && t.id !== me.id && (put(t) < put(mine) || (put(t) === put(mine) && (t.asked < mine.asked || (t.asked === mine.asked && t.id < mine.id)))));
}

/** Asked first, then every so often by a turn that waits: whether it answers. */
export async function asks(l, every = 10_000, ask = answers, now = Date.now) {
  let yes = Boolean(l) && (await ask(l));
  let at = now();
  return () => {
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
  return !me.far && !me.timing && me.lasts > 5 * 60_000 && Boolean(me.plan?.includes('test')) && me.plan.every((k) => k === 'build' || k === 'test') && crates.length > 0 && crates.every((c) => CRATES.includes(c));
};
export const HIDDEN = '[turn] it only runs tests: asked for as one plain call of scripts/rustTests.mjs, with no script of yours round it, such a job may be done on the laptop, beside those here (docs/workflow/16-the-laptop.md)';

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
/** Whether a run that ended with `code`, having said `text`, says nothing of the code it was to test: the network, the disk there, a crate that could not be fetched. */
export const cut = (code, text) => ![0, 101].includes(code) || (code === 101 && SHORT.test(text)) || (code === 101 && !/^error\[E\d+\]|^test result:/m.test(text) && /failed to (?:download|get|fetch|query)|no matching package|not enough space on the disk|os error 112/i.test(text));

/** Whether it answers just now, and takes a job: its owner may have paused it on the laptop itself, by its own overview, or closed that. */
export const answers = async (l, ms = 1500) => (await opens(l, ms)) && (!l.host || ask(l, ['open'], undefined, 15_000).then((said) => said.trim() === 'yes', () => false));
const opens = (l, ms) => new Promise((done) => {
  const s = net.connect({ host: l.address, port: l.port ?? 22 });
  const over = (yes) => { s.destroy(); done(yes); };
  s.setTimeout(ms, () => over(false));
  s.once('connect', () => over(true)).once('error', () => over(false));
});

/** What a checkout is called there: its folder's name, and what tells it from another of that name. */
export const named = (root) => `${path.basename(root).replace(/[^\w.-]/g, '-')}-${createHash('sha256').update(path.resolve(root).toLowerCase()).digest('hex').slice(0, 6)}`;

const there = (l, words) => spawn(SSH, [...(l.config ? ['-F', l.config] : []), l.host, ...(l.node ?? [`${l.folder}/node/node.exe`]).map((w) => w.replaceAll('/', '\\')), `${l.folder}/there.mjs`, ...words], { stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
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
  const own = Object.fromEntries([['there.mjs', 'laptopThere.mjs'], ['turnCap.ps1', 'turnCap.ps1']].map(([to, from]) => [to, readFileSync(path.join(import.meta.dirname, from), 'utf8')]));
  const takes = `const f=require('fs'),p=[];process.stdin.on('data',d=>p.push(d)).on('end',()=>{for(const [n,t] of Object.entries(JSON.parse(Buffer.concat(p)))){const to='${l.folder}/'+n,by=to+process.pid;if(f.existsSync(to)&&f.readFileSync(to,'utf8')===t)continue;f.writeFileSync(by,t);f.renameSync(by,to)}})`;
  execFileSync(SSH, [...(l.config ? ['-F', l.config] : []), l.host, `${l.folder.replaceAll('/', '\\')}\\node\\node.exe`, '-e', `"${takes}"`], { input: JSON.stringify(own), timeout: 30_000, windowsHide: true, stdio: ['pipe', 'ignore', 'pipe'] });
};
