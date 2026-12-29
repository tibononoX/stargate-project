// The laptop's side of the fourth place for jobs (docs/workflow/16-the-laptop.md): it is sent there and started by scripts/laptop.mjs, over the home network, as a user with no rights but its folder.
//   node there.mjs open                       whether it takes jobs
//   node there.mjs has <checkout> <about>      a job begins: what is held of its checkout, and with what it is built; `about`, its ticket
//   node there.mjs take <checkout>             what changed of it, from its input (`pack` of scripts/laptop.mjs)
//   node there.mjs run <checkout> <id> ...     cargo with those words in it, until its input ends: the job was stopped, or the network lost
//   node there.mjs over <checkout> <id> <code> the job is done
// What it does is kept in `turns` as scripts/turn.mjs keeps the turns, `<id>.ticket`, `<id>.steps` and `done.jsonl`: the laptop's own overview reads them the same way.
import { execFileSync, spawn } from 'node:child_process';
import { appendFileSync, closeSync, existsSync, mkdirSync, openSync, readFileSync, readSync, readdirSync, renameSync, rmSync, statSync, statfsSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { gunzipSync } from 'node:zlib';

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

/** Makes room: the checkouts longest unused go first, never `name`. */
export function cleared(base, name, room = () => free(base)) {
  const dir = homes(base);
  if (!existsSync(dir)) return [];
  const used = (n) => statSync(path.join(dir, n, 'tree.json'), { throwIfNoEntry: false })?.mtimeMs ?? 0;
  const old = readdirSync(dir).filter((n) => n !== name).sort((a, b) => used(a) - used(b));
  const out = [];
  while (old.length && room() < ROOM_GB) {
    const n = old.shift();
    rmSync(path.join(dir, n), { recursive: true, force: true, maxRetries: 5 });
    out.push(n);
  }
  return out;
}

const kill = (pid) => {
  try {
    if (process.platform === 'win32') execFileSync('taskkill', ['/PID', String(pid), '/T', '/F'], { stdio: 'ignore' });
    else process.kill(-pid, 'SIGKILL');
  } catch { /* over already */ }
};

const turns = (base) => path.join(base, 'turns');
const ticketOf = (base, id) => path.join(turns(base), `${id}.ticket`);
/** Its owner lets no job in, by the laptop's own overview (the owner, 2026-12-29: "a button to accept or reject jobs from the laptop interface itself"). */
export const paused = (base) => existsSync(path.join(turns(base), 'laptop-off.json'));
/** A job begins: one at a time, so what a lost one left behind is ended and put away. */
export function begins(base, about, now = Date.now()) {
  mkdirSync(turns(base), { recursive: true });
  for (const f of readdirSync(turns(base)).filter((f) => f.endsWith('.ticket'))) {
    const t = json(text(path.join(turns(base), f)), {});
    if (t.pid) kill(t.pid);
    over(base, path.basename(f, '.ticket'), 1, now, { lost: true });
  }
  // (Written once more by one that was cut off, after it was put away.)
  for (const f of readdirSync(turns(base)).filter((f) => f.endsWith('.steps'))) rmSync(path.join(turns(base), f), { force: true });
  const { waited = 0, ...told } = about;
  put(ticketOf(base, about.id), { ...told, kind: 'tests', plan: ['build', 'test'], root: '', asked: now - waited, started: now });
  doing(turns(base), about.id, 'Receiving its files');
}
/** It is done, or was lost: its line with the others, its files taken away. */
export function over(base, id, code, now = Date.now(), more = {}) {
  const [ticket, steps] = [ticketOf(base, id), path.join(turns(base), `${id}.steps`)];
  const t = json(text(ticket), undefined);
  if (t) {
    const { pid, ...kept } = t;
    appendFileSync(path.join(turns(base), 'done.jsonl'), `${JSON.stringify({ ...kept, ended: now, code, steps: json(text(steps), {}).steps, ...more })}\n`);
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
    const lines = (line + d).split(/\r?\n/);
    line = lines.pop().slice(-2000);
    let any = false;
    for (const l of lines) {
      const crate = /^\s*Compiling (\S+)/.exec(l);
      const runs = /^\s*Running (unittests )?(\S+) \(/.exec(l);
      if (crate) { step('build'); steps.at(-1).marks.push([crate[1], now() - began]); at = crate[1]; }
      else if (/^\s*(?:Updating|Downloading|Downloaded) /.test(l)) at = '> Fetching code libraries';
      else if (runs) { step('test'); test = runs[1] ? name : `${name}-${path.basename(runs[2].replaceAll('\\', '/'), '.rs')}`; at = test; }
      else if (test && /^test result:/.test(l)) steps.at(-1).marks.push([test, now() - began]);
      else continue;
      any = true;
    }
    if (any) try { put(file, { steps, now: at }); } catch { /* read just then: the next time */ }
  };
}

function run(base, name, id, words) {
  const home = path.join(homes(base), name);
  const ticket = json(text(ticketOf(base, id)), { id, started: Date.now() });
  // (Under what the laptop's owner does, and all it starts with it.)
  os.setPriority(os.constants.priority.PRIORITY_BELOW_NORMAL);
  const env = { ...process.env, CARGO_TARGET_DIR: path.join(home, 'target'), STARGATE_TURN: ticket.who };
  // (Both of cargo's voices to one file, as scripts/rustTests.mjs has them, so that each result stays under its program's name.)
  const log = path.join(home, 'said.txt');
  const fd = openSync(log, 'w');
  const child = spawn('cargo', words, { cwd: path.join(home, 'src', 'rust'), stdio: ['ignore', fd, fd], env, detached: process.platform !== 'win32', windowsHide: true });
  closeSync(fd);
  ticket.pid = child.pid;
  const beats = () => { try { put(ticketOf(base, id), ticket); } catch { /* read just then */ } };
  beats();
  doing(turns(base), id, 'Starting the build');
  const hears = tells(turns(base), id, Date.now, ticket.started);
  const crate = words[words.indexOf('-p') + 1];
  const from = openSync(log, 'r');
  const some = Buffer.alloc(1 << 16);
  const read = () => {
    for (let n; (n = readSync(from, some, 0, some.length, null)) > 0;) {
      const d = Buffer.from(some.subarray(0, n));
      process.stdout.write(d);
      hears(d.toString('latin1'), crate);
    }
  };
  const reads = setInterval(read, 300); // Not an animation: a script's own look.
  const beat = setInterval(beats, 30_000); // Not an animation: a script's own look.
  let lost = false;
  const stop = () => { lost = true; kill(child.pid); };
  process.stdout.on('error', () => { /* nobody hears it any more */ });
  process.stdin.on('end', stop).on('error', stop).resume();
  const ends = (code) => {
    clearInterval(beat);
    clearInterval(reads);
    read();
    if (lost) over(base, id, 1, Date.now(), { lost });
    process.stdout.write('', () => process.exit(code));
  };
  child.on('error', (e) => { console.error(`error: ${e.message}`); ends(127); });
  child.on('exit', (code) => ends(code ?? 1));
}

async function main([what, name, ...rest]) {
  const base = import.meta.dirname;
  process.env.PATH = [path.join(base, 'rust', 'bin'), path.join(base, 'node'), process.env.PATH].join(path.delimiter);
  process.env.CARGO_HOME = path.join(base, 'cargo');
  if (name && !/^[\w.-]+$/.test(name)) throw new Error(`no checkout is named ${name}`);
  if (what === 'open') console.log(paused(base) ? 'no' : 'yes');
  else if (what === 'has') {
    if (paused(base)) throw new Error('it was paused on the laptop itself');
    begins(base, JSON.parse(Buffer.from(rest[0], 'base64url').toString()));
    console.log(JSON.stringify({ tool: execFileSync('rustc', ['-V'], { encoding: 'utf8' }).trim(), free: Math.round(free(base)), memory: os.freemem() / 2 ** 30, tree: held(base, name) }));
  }
  else if (what === 'take') {
    const parts = [];
    for await (const d of process.stdin) parts.push(d);
    const gone = cleared(base, name);
    take(base, name, Buffer.concat(parts));
    console.log(JSON.stringify({ taken: true, gone }));
  } else if (what === 'run') run(base, name, rest[0], rest.slice(1));
  else if (what === 'over') over(base, rest[0], Number(rest[1]));
  else throw new Error('open, has, take, run or over');
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2)).catch((e) => { console.error(e.message); process.exit(2); });
