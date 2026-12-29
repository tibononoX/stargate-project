// The laptop on the home network, a fourth place for the sessions' jobs (the owner, 2026-12-29: "do you think we could set it up on a network and use its power as a 4th slot?", "you can set up the laptop as a
// 4th slot"; docs/workflow/16-the-laptop.md). A job that only runs the Rust game's tests by scripts/rustTests.mjs may go there: what changed of its checkout is sent, cargo builds and tests it there, and all it says comes back. How it is
// reached is told in `laptop.json` beside the turns, never in the repository: `{ config, host, address, folder }`, ssh's own settings and the laptop's folder. No such file, or `laptop-off.json` there: no such place.
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { gzipSync } from 'node:zlib';

/** Those whose tests need nothing of this computer but their checkout: not `overview` and `tools`, which ask git, nor `frames`, which has ffmpeg read videos. */
export const CRATES = ['ascended', 'base', 'cache', 'desk', 'draw', 'forms', 'packet', 'rules', 'sim', 'sound', 'ui', 'world'];
/** Of them, those that draw by the graphics card, another there (tried on 2026-12-29: the libraries of desk and draw, `hud`, `memory` and `ships` pass there too, in the time they take here). */
const DRAW = ['ascended', 'desk', 'draw'];
/** Whether what `log` says of a crate that went wrong there may be the other card's doing: it is run again here before it counts. One that does not compile would not here either. */
export const doubtful = (crate, log) => DRAW.includes(crate) && !/^error: could not compile/m.test(log);
/** GB of memory the laptop must have free: `memory` of desk takes six at its height. */
const FREE_GB = 7;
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

/** Whether the tests' script that `text` calls is one that sends its work there: a checkout's own, from before 2026-12-29, would do it all here, beside the turns and uncounted. */
export const knows = (text, cwd = process.cwd()) => {
  const files = [...text.matchAll(/([^\s"'=]*rustTests\.mjs)/g)].map((m) => path.resolve(cwd, m[1].replace(/^\/([a-z])\//i, '$1:/')));
  return files.length > 0 && files.every((f) => existsSync(f) && readFileSync(f, 'utf8').includes('STARGATE_AWAY'));
};

/** Whether the turn `me` may start there now, among `all`: one at a time, those the owner put first before the others, then by when they were asked for. */
export function free(all, me) {
  const mine = all.find((t) => t.id === me.id);
  if (!mine?.far || mine.started || mine.mends || all.some((t) => t.started && t.away)) return false;
  const put = (t) => t.put ?? 1e9;
  return !all.some((t) => t.far && !t.started && !t.mends && t.id !== me.id && (put(t) < put(mine) || (put(t) === put(mine) && (t.asked < mine.asked || (t.asked === mine.asked && t.id < mine.id)))));
}

/** Asked first, then every so often by a turn that waits: whether it answers. */
export async function asks(l, every = 10_000, ask = answers) {
  let yes = Boolean(l) && (await ask(l));
  let at = Date.now();
  return () => {
    if (l && Date.now() - at >= every) {
      at = Date.now();
      ask(l).then((y) => (yes = y));
    }
    return yes;
  };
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

/** Whether a run that ended with `code`, having said `text`, says nothing of the code it was to test: the network, the disk there, a crate that could not be fetched. */
export const cut = (code, text) => ![0, 101].includes(code) || (code === 101 && !/^error\[E\d+\]|^test result:/m.test(text) && /failed to (?:download|get|fetch|query)|no matching package|not enough space on the disk|os error 112/i.test(text));

/** Whether it answers just now, and takes jobs: its owner may have paused it on the laptop itself, by its own overview. */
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
  if (has.memory < FREE_GB) throw new Error(`it has ${has.memory.toFixed(1)} GB of memory free, ${FREE_GB} are needed`);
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
/** Said there once the job is done, or cut off: what it had started there ended with the line to it, and could not say so itself. */
export const over = (l, root, id, code, ms = 20_000) => ask(l, ['over', named(root), id, String(code)], undefined, ms).catch(() => { /* its next job puts this one away */ });

/** The laptop's own side, sent as it is here: once a job, some kilobytes. */
export const bring = (l) => {
  const to = `${l.folder}/there.mjs`;
  const own = readFileSync(path.join(import.meta.dirname, 'laptopThere.mjs'), 'utf8');
  if (l.bring) return l.bring(own);
  execFileSync(SSH, [...(l.config ? ['-F', l.config] : []), l.host, `${l.folder.replaceAll('/', '\\')}\\node\\node.exe`, '-e', `"process.stdin.pipe(require('fs').createWriteStream('${to}'))"`], { input: own, timeout: 30_000, windowsHide: true, stdio: ['pipe', 'ignore', 'pipe'] });
  return undefined;
};
