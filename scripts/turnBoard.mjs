// The turns' board (docs/WORKFLOW.md): a page on this computer alone that shows, live, what each session does, who has a turn, who waits, and what
// each has ahead. The owner, 2026-12-23: "so I can see which session does what and what's ahead". It only reads: the turns (scripts/turn.mjs), the
// Claude app's own list of sessions, and the task list each session keeps while it works. Nothing is asked of a session, nothing leaves the computer.
//   node F:/devWeb/stargate-react/scripts/turnBoard.mjs      then http://127.0.0.1:5190
import { closeSync, existsSync, openSync, readdirSync, readFileSync, readSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { AT_ONCE, GATHER_MS, doorClosed, folder, line, read } from './turn.mjs';

export const PORT = 5190;
const PARTS = { desk: 'the game', ascended: 'the editor', draw: 'the drawing', world: 'the land', forms: 'the plants', tools: 'the docs tool', sim: 'the play', rules: 'the rules', sound: 'the sound', ui: 'the screens' };

/** A command in plain words: what the session said it is for, else what can be read off it, else the command. */
export function plain({ what = '', purpose }) {
  if (purpose) return purpose;
  const of = [...new Set([...what.matchAll(/(?:-p|--package)[ =]([a-z]+)/g)].map((m) => PARTS[m[1]] ?? m[1]))].slice(0, 3).join(', ');
  if (/npm(\.cmd)? run check/.test(what)) return 'The full check';
  if (/cargo\S* (\S+ )*?(test|nextest)\b/.test(what)) return `Tests${of ? ` of ${of}` : ''}`;
  if (/cargo\S* (\S+ )*?(build|run|check|clippy)\b/.test(what)) return `Building${of ? ` ${of}` : ''}`;
  if (/vitest/.test(what)) return 'Tests of the web code';
  if (/--(shot|rings|reference)\b/.test(what)) return 'Pictures';
  if (/--(time|tour|pops)\b/.test(what)) return 'A flight, measured';
  const script = /^(?:bash|sh|node|powershell\S*)(?: -\S+)* \S*?([^/\\\s]+\.(?:sh|m?js|ps1))\b/.exec(what)?.[1];
  if (script) return `A script of its own, ${script}`;
  return what.length > 70 ? `${what.slice(0, 68)}…` : what;
}

/** The turns that wait, in the order they are to start. */
export function queue(tickets, now) {
  const running = tickets.filter((t) => t.started);
  const waits = tickets.filter((t) => !t.started);
  const timings = line(waits.filter((t) => t.timing), running);
  const heavy = line(waits.filter((t) => !t.timing), running);
  return doorClosed(tickets, now) ? [...timings, ...heavy] : [...heavy, ...timings];
}

/** How long such a turn took before: the middle one of the last seven like it by that session, in ms; none known, undefined. */
export function usual(done, t) {
  const same = done.filter((d) => d.who === t.who && d.code === 0 && plain(d) === plain(t)).slice(-7).map((d) => d.ended - d.started).sort((a, b) => a - b);
  return same.length ? same[Math.floor(same.length / 2)] : undefined;
}

/** A task list after one more call of the app's list tool: the whole anew, or steps passed. */
export function stepped(plan, call) {
  if (Array.isArray(call.items)) return call.items.map((i) => ({ text: String(i.content), state: i.status }));
  // (The turn's end: the app ticks off the step in hand.)
  if (call.ended) return plan.map((i) => (i.state === 'in_progress' ? { ...i, state: 'completed' } : { ...i }));
  const next = plan.map((i) => ({ ...i }));
  const start = (k) => {
    for (const i of next) if (i.state === 'in_progress') i.state = 'pending';
    if (next[k]) next[k].state = 'in_progress';
  };
  for (const k of call.done ?? []) if (next[k - 1]) next[k - 1].state = 'completed';
  if (call.advance) {
    for (const i of next) if (i.state === 'in_progress') i.state = 'completed';
    const k = next.findIndex((i) => i.state === 'pending');
    if (k >= 0) next[k].state = 'in_progress';
  }
  if (call.start) start(call.start - 1);
  return next;
}

const MARKS = ['__update_plan"', '__wrap_up"'];
/** What a line of a session's record does to its task list, and when: undefined for every other line. */
export function call(text) {
  if (!MARKS.some((m) => text.includes(m))) return undefined;
  try {
    const o = JSON.parse(text);
    if (o.type !== 'assistant' || o.isSidechain) return undefined;
    const c = o.message.content.filter((c) => c.type === 'tool_use' && /__(update_plan|wrap_up)$/.test(c.name)).at(-1);
    return c && { at: Date.parse(o.timestamp), input: /wrap_up$/.test(c.name) ? { ended: true } : c.input };
  } catch {
    return undefined;
  }
}

/** Whether the end of a session's record is the end of its turn: it does nothing until it is spoken to, or a job of its own wakes it. */
export function stopped(tail) {
  return tail.lastIndexOf('"subtype":"stop_hook_summary"') > Math.max(tail.lastIndexOf('"type":"assistant"'), tail.lastIndexOf('"type":"user"'));
}

// Each record is read from its end, once, then only what is added to it (they are hundreds of MB).
const records = new Map();
const CHUNK = 48 << 20;
function follow(file) {
  const size = statSync(file).size;
  let r = records.get(file);
  const slice = (from, to) => {
    const fd = openSync(file, 'r');
    try {
      const b = Buffer.alloc(to - from);
      return b.subarray(0, readSync(fd, b, 0, b.length, from));
    } finally {
      closeSync(fd);
    }
  };
  const take = (buf) => {
    let at = 0;
    for (;;) {
      const hits = MARKS.map((m) => buf.indexOf(m, at)).filter((h) => h >= 0);
      if (!hits.length) return;
      const hit = Math.min(...hits);
      const from = buf.lastIndexOf(10, hit) + 1;
      const end = buf.indexOf(10, hit);
      const c = call(buf.toString('utf8', from, end < 0 ? buf.length : end));
      if (c) r.calls.push(c);
      if (end < 0) return;
      at = end;
    }
  };
  const grown = !r || size !== r.read;
  if (!r || size < r.read) {
    r = { read: size, calls: [], rest: Buffer.alloc(0) };
    for (let to = size, tries = 0; to > 0 && tries < 4; tries++) {
      const from = Math.max(0, to - CHUNK);
      const later = r.calls;
      r.calls = [];
      take(slice(from, to));
      r.calls.push(...later);
      if (r.calls.some((c) => Array.isArray(c.input.items))) break;
      to = from + (from ? 1 << 20 : 0);
      if (!from) break;
    }
    records.set(file, r);
  } else if (size > r.read) {
    const buf = Buffer.concat([r.rest, slice(r.read, size)]);
    const end = buf.lastIndexOf(10) + 1;
    take(buf.subarray(0, end));
    r.rest = Buffer.from(buf.subarray(end));
    r.read = size;
  }
  if (grown) r.stopped = stopped(slice(Math.max(0, size - (1 << 20)), size).toString('utf8'));
  const first = r.calls.findLastIndex((c) => Array.isArray(c.input.items));
  if (first > 0) r.calls.splice(0, first);
  return { plan: r.calls.reduce((p, c) => stepped(p, c.input), []), at: r.calls.at(-1)?.at, stopped: r.stopped };
}

const json = (f) => {
  try {
    return JSON.parse(readFileSync(f, 'utf8'));
  } catch {
    return undefined;
  }
};
const dirs = (d) => (existsSync(d) ? readdirSync(d, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => path.join(d, e.name)) : []);
const key = (p) => path.resolve(p ?? '.').toLowerCase();

/** The Claude app's sessions on this repository, the ones at work in the last hours. */
function sessions(repo, now) {
  const base = path.join(process.env.LOCALAPPDATA ?? '', 'Claude-Data');
  const files = dirs(base).flatMap((d) => dirs(path.join(d, 'claude-code-sessions'))).flatMap(dirs).flatMap((d) => readdirSync(d).filter((f) => /^local_.*\.json$/.test(f)).map((f) => path.join(d, f)));
  const projects = dirs(path.join(os.homedir(), '.claude', 'projects'));
  const out = [];
  for (const f of files) {
    if (now - statSync(f).mtimeMs > 8 * 3600_000) continue;
    const s = json(f);
    if (!s || s.isArchived || !key(s.originCwd ?? s.cwd).startsWith(key(repo))) continue;
    const record = projects.map((p) => path.join(p, `${s.cliSessionId}.jsonl`)).find(existsSync);
    if (!record) continue;
    const last = Math.max(s.lastActivityAt ?? 0, statSync(record).mtimeMs);
    if (now - last > 6 * 3600_000) continue;
    out.push({ id: s.sessionId, title: s.title, trees: [s.worktreePath, s.cwd].filter(Boolean).map(key), last, ...follow(record) });
  }
  return out;
}

const slug = (t) => t.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

/** All the page shows. */
export function state(dir, repo, now = Date.now()) {
  const tickets = read(dir, now, false);
  const doneFile = path.join(dir, 'done.jsonl');
  const done = existsSync(doneFile) ? readFileSync(doneFile, 'utf8').split('\n').filter(Boolean).slice(-400).map((l) => JSON.parse(l)) : [];
  const people = sessions(repo, now);
  const whose = (t) => people.find((s) => slug(s.title) === t.who) ?? people.find((s) => t.root && s.trees.includes(key(t.root)));
  const show = (t) => ({ who: t.who, title: whose(t)?.title ?? t.who, session: whose(t)?.id, doing: plain(t), command: t.what, timing: !!t.timing, asked: t.asked, started: t.started, usual: usual(done, t) });
  const midnight = new Date(now).setHours(0, 0, 0, 0);
  const today = done.filter((d) => d.ended >= midnight);
  const timings = tickets.filter((t) => t.timing && !t.started);
  return {
    now,
    slots: AT_ONCE,
    running: tickets.filter((t) => t.started).sort((a, b) => a.started - b.started).map(show),
    next: queue(tickets, now).map(show),
    gather: timings.length && !doorClosed(tickets, now) ? Math.min(...timings.map((t) => t.asked)) + GATHER_MS : undefined,
    done: done.slice(-40).reverse().map((d) => ({ ...show(d), usual: undefined, ended: d.ended, ok: d.code === 0 })),
    today: { turns: today.length, failed: today.filter((d) => d.code !== 0).length, waited: today.reduce((n, d) => n + d.started - d.asked, 0), worked: today.reduce((n, d) => n + d.ended - d.started, 0) },
    sessions: people.sort((a, b) => b.last - a.last).map((s) => ({ id: s.id, title: s.title, last: s.last, listAt: s.at, stopped: s.stopped, plan: s.plan })),
  };
}

function serve() {
  const dir = folder();
  const repo = path.join(path.dirname(path.dirname(dir)), 'stargate-react');
  const port = Number(process.env.PORT ?? PORT);
  createServer((q, a) => {
    // (No other site may read it through the browser: only this address is answered.)
    if (!/^(127\.0\.0\.1|localhost):\d+$/.test(q.headers.host ?? '')) return a.writeHead(403).end();
    const send = (type, body) => a.writeHead(200, { 'content-type': type, 'cache-control': 'no-store' }).end(body);
    try {
      if (q.url === '/state') return send('application/json', JSON.stringify(state(dir, repo)));
      if (q.url === '/') return send('text/html; charset=utf-8', readFileSync(path.join(import.meta.dirname, 'turnBoard.html')));
    } catch (e) {
      return a.writeHead(500).end(String(e.message));
    }
    return a.writeHead(404).end();
  }).listen(port, '127.0.0.1', () => console.log(`the turns' board: http://127.0.0.1:${port}`));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) serve();
