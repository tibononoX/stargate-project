// The owner's tickets (rust/overview's page "Issues", docs/WORKFLOW.md "The owner's overview"): a bug or a thing to review, with its words, its
// pictures, videos and game logs. The owner opens, answers and closes them in the overview; a session does with this.
//
//   node scripts/issue.mjs list [--all]                                     those not closed (all of them)
//   node scripts/issue.mjs show 4                                           one, with all that was said and where its files lie
//   node scripts/issue.mjs --who=<short name> open --title="…" [--text="…"] [--about="Light and looks"] [--file=<path>]… [--review]    prints its number
//   node scripts/issue.mjs --who=<short name> say 4 --text="…" [--file=<path>]…
//   node scripts/issue.mjs --who=<short name> hand 4                         I am on it
//   node scripts/issue.mjs --who=<short name> review 4 --text="<what was mended, and how to see it>" [--file=<path>]…    for the owner to look at
//   node scripts/issue.mjs --who=<short name> fixed 4 --text="<how it was checked>"        drop 4 --text="<why>"        reopen 4 --text="<why>"
//
// A ticket is a folder, stargate-build/overview/issues/<number>/, beside the repository and never in it: `ticket.jsonl`, a line for each thing that
// happened to it, and a copy of each file. Lines are only ever added.
import { appendFileSync, copyFileSync, constants, existsSync, mkdirSync, readFileSync, readdirSync, statSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { folder } from './turn.mjs';

/** What each word makes of a ticket. */
const STATES = { hand: 'hand', review: 'review', fixed: 'fixed', drop: 'dropped', reopen: 'open' };
const SAID = { open: 'Open', hand: 'In hand', review: 'To review', fixed: 'Fixed', dropped: 'Dropped' };
const CLOSED = ['fixed', 'dropped'];
/** Those that say nothing alone: the owner would have to guess. */
const WORDS = ['review', 'fixed', 'drop', 'reopen'];
const KINDS = [['picture', ['png', 'jpg', 'jpeg', 'bmp', 'gif', 'webp']], ['video', ['mp4', 'mkv', 'webm', 'mov', 'avi']], ['log', ['txt', 'log', 'jsonl']]];

export function kind(name) {
  const end = path.extname(name).slice(1).toLowerCase();
  return KINDS.find(([, ends]) => ends.includes(end))?.[0] ?? 'file';
}

/** What is asked: throws, in plain words, on what is not understood. */
export function asked(args) {
  const o = { files: [], words: [] };
  for (const a of args) {
    const [, k, , v] = /^--([a-z]+)(=([\s\S]*))?$/.exec(a) ?? [];
    if (['all', 'review'].includes(k) && v === undefined) o[k] = true;
    else if (k === 'file' && v) o.files.push(v);
    else if (['who', 'title', 'text', 'about'].includes(k) && v?.trim()) o[k] = v.trim();
    else if (!a.startsWith('--')) o.words.push(a);
    else throw new Error(`not understood: ${a}`);
  }
  const [what, n] = o.words;
  if (o.words.length > 2 || !['list', 'show', 'open', 'say', ...Object.keys(STATES)].includes(what)) throw new Error('one of: list, show, open, say, hand, review, fixed, drop, reopen');
  if (!['list', 'open'].includes(what) && !/^[1-9]\d*$/.test(n ?? '')) throw new Error(`${what}: which ticket, by its number`);
  if (!['list', 'show'].includes(what) && (!/^[a-z0-9-]+$/.test(o.who ?? '') || o.who === 'owner')) throw new Error('--who: the session\'s short name, small letters, figures and dashes');
  if (what === 'open' && !o.title) throw new Error('open: with --title');
  if (o.about && what !== 'open') throw new Error('--about: as it is opened');
  if (what === 'say' && !o.text && !o.files.length) throw new Error('say: with --text or --file');
  if (WORDS.includes(what) && !o.text) throw new Error(`${what}: with --text, so the owner knows what to look at or why`);
  return { ...o, what, n: Number(n) };
}

/** A ticket as its lines leave it. */
export function ticket(n, lines) {
  const t = { n, title: '', text: '', about: '', state: 'open', by: '', hand: '', said: [], files: [] };
  for (const l of lines) {
    if (l.do === 'open') Object.assign(t, { title: l.title, text: l.text ?? '', about: l.about ?? '', by: l.who, at: l.at });
    else if (l.do === 'state') {
      t.state = l.to;
      if (l.to === 'hand') t.hand = l.who;
    } else if (l.do === 'file') t.files.push(l.name);
    if (l.do !== 'open' && (l.text || l.do === 'state')) t.said.push({ at: l.at, who: l.who, text: l.text ?? '', ...(l.do === 'state' && { to: l.to }) });
  }
  return t;
}

const root = () => path.join(process.env.STARGATE_OVERVIEW ?? path.join(path.dirname(folder()), 'overview'), 'issues');
const file = (dir, n) => path.join(dir, String(n), 'ticket.jsonl');

export function numbers(dir) {
  try {
    return readdirSync(dir).filter((d) => /^\d+$/.test(d) && existsSync(file(dir, d))).map(Number).sort((a, b) => a - b);
  } catch (e) {
    if (e.code === 'ENOENT') return [];
    throw e;
  }
}
export function read(dir, n) {
  const lines = [];
  for (const l of readFileSync(file(dir, n), 'utf8').split('\n')) {
    // (A line being written just now is read the next time.)
    try {
      if (l) lines.push(JSON.parse(l));
    } catch { /* half a line */ }
  }
  return ticket(n, lines);
}

/** The next number, its folder made: whoever makes the folder has the number, so two never share one. */
function taken(dir) {
  mkdirSync(dir, { recursive: true });
  for (let n = Math.max(0, ...readdirSync(dir).map(Number).filter(Number.isInteger)) + 1; ; n += 1) {
    try {
      mkdirSync(path.join(dir, String(n)));
      return n;
    } catch (e) {
      if (e.code !== 'EEXIST') throw e;
    }
  }
}
/** A file copied beside its ticket, under a name none there has. */
function kept(into, from) {
  const { name, ext } = path.parse(from);
  for (let k = 1; ; k += 1) {
    const as = k === 1 ? `${name}${ext}` : `${name}-${k}${ext}`;
    if (as.toLowerCase() === 'ticket.jsonl') continue;
    try {
      copyFileSync(from, path.join(into, as), constants.COPYFILE_EXCL);
      return as;
    } catch (e) {
      if (e.code !== 'EEXIST') throw e;
    }
  }
}

/** Does what is asked in the folder `dir`; gives the ticket's number. */
export function done(dir, a, at) {
  const missing = a.files.find((f) => !statSync(f, { throwIfNoEntry: false })?.isFile());
  if (missing) throw new Error(`no such file: ${missing}`);
  if (a.what !== 'open' && !existsSync(file(dir, a.n))) throw new Error(`no ticket ${a.n}`);
  const n = a.what === 'open' ? taken(dir) : a.n;
  const base = { at, who: a.who };
  const lines = [];
  if (a.what === 'open') lines.push({ ...base, do: 'open', title: a.title, text: a.text ?? '', ...(a.about && { about: a.about }) });
  for (const f of a.files) {
    const name = kept(path.join(dir, String(n)), f);
    lines.push({ ...base, do: 'file', name, kind: kind(name) });
  }
  if (a.what === 'say' && a.text) lines.push({ ...base, do: 'say', text: a.text });
  if (STATES[a.what]) lines.push({ ...base, do: 'state', to: STATES[a.what], text: a.text ?? '' });
  if (a.what === 'open' && a.review) lines.push({ ...base, do: 'state', to: 'review', text: '' });
  appendFileSync(file(dir, n), lines.map((l) => `${JSON.stringify(l)}\n`).join(''));
  return n;
}

function shown(dir, n) {
  const t = read(dir, n);
  const when = (at) => new Date(at).toLocaleString('en-GB', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  console.log(`${n}. ${t.title}\n${SAID[t.state]}${t.hand && t.state === 'hand' ? `, ${t.hand}` : ''}. Opened by ${t.by}, ${when(t.at)}`);
  if (t.text) console.log(`\n${t.text}`);
  for (const f of t.files) console.log(`  ${path.join(dir, String(n), f)}`);
  for (const s of t.said) console.log(`\n${when(s.at)} ${s.who}${s.to ? ` (${SAID[s.to].toLowerCase()})` : ''}: ${s.text}`);
}

function main() {
  const dir = root();
  try {
    const a = asked(process.argv.slice(2));
    if (a.what === 'list') {
      const all = numbers(dir).map((n) => read(dir, n)).filter((t) => a.all || !CLOSED.includes(t.state));
      const about = [...new Set(all.map((t) => t.about))];
      all.sort((a, b) => about.indexOf(a.about) - about.indexOf(b.about));
      for (const t of all) console.log(`${String(t.n).padStart(4)}  ${SAID[t.state].padEnd(9)} ${t.about ? `${t.about}: ` : ''}${t.title}  (${t.state === 'hand' ? t.hand : t.by}${t.files.length ? `, ${t.files.length} files` : ''})`);
      if (!all.length) console.log('No ticket open.');
    } else if (a.what === 'show') {
      if (!existsSync(file(dir, a.n))) throw new Error(`no ticket ${a.n}`);
      shown(dir, a.n);
    } else console.log(`Ticket ${done(dir, a, Date.now())}`);
  } catch (e) {
    console.error(e.message);
    process.exitCode = 1;
  }
}
if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) main();
