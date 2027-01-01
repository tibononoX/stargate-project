// The lore's page, /lore: our encyclopedia of Stargate (docs/LORE.md) to search and to wander in (the owner, 2027-01-01: "You can make a webpage we'll publish on our VPS for that
// encyclopedia, to browse it properly"). Its words are the docs' own pages, read once as the server starts: no second copy of them to keep true. The game will read the same ones
// (docs/rust-plan/35-the-first-loop/08-the-encyclopedia.md). No gate address is on it: in the game, they are to be found.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import express from 'express';
import { HttpError } from './http.js';

/** Where it is on the site. */
export const LORE_PATH = '/lore';

/** Words; a link to another entry, as [its id, the words]; or the episodes that say what comes before. */
export type Part = string | [id: string, words: string] | { from: string[] };
export interface Entry {
  id: string;
  name: string;
  kind: string;
  also: string[];
  /** One fact to each, the first saying what it is. */
  facts: Part[][];
  /** What more is told of it, subject by subject. */
  more: { name: string; facts: Part[][] }[];
  volume: number;
  section: number;
  /** The entries that speak of it; for an episode, those that rest on it. */
  by: string[];
  /** The others that one of its names may mean too: a people, its world, the episode of that name. */
  same: string[];
  /** Whose it is, by its place in `peoples`; the last of them is nobody's. */
  whose: number;
}
export interface Lore {
  /** Its file's name without its number, its short name, and what it holds. */
  volumes: { key: string; name: string; holds: string; sections: string[] }[];
  entries: Entry[];
  /** An episode's mark (6.04, Atl 1.01, Ark) -> its entry. */
  episodes: Record<string, string>;
  /** The peoples an entry may be of, each with its colour, in the order they stand round the net map; the last is for what is no one people's. */
  peoples: { name: string; colour: string }[];
  /** The peoples whose lines the timeline draws, from left to right, each with its entry and its colour. */
  lines: { name: string; id: string; colour: string }[];
  times: { name: string; rows: Time[] }[];
}
export interface Time {
  when: string;
  /** How many years before the last of them, as far as a number is told. */
  ago: number | null;
  title: string;
  /** The lines it is on, by their place in `lines`; and those that stop there. */
  on: number[];
  ends: number[];
  /** Where a line comes out of another: the new one, then the one it leaves. */
  out: [number, number][];
  what: Part[];
}
export interface Page {
  /** Its file's. */
  name: string;
  short?: string;
  holds?: string;
  text: string;
}

const MARK = /^(Atl |Uni )?\d{1,2}\.\d\d$|^(Film 1994|Ark|Continuum)$/;
/** The marks of one bracket, a bare number being of the series named before it; none if it holds anything else. */
export function marks(words: string): string[] {
  let series = '';
  const all: string[] = [];
  for (const one of words.split(/,\s*/)) {
    const m = MARK.exec(one);
    if (!m) return [];
    if (m[1]) series = m[1];
    all.push(m[1] || m[2] ? one : series + one);
  }
  return all;
}

export const slug = (name: string) =>
  name
    .normalize('NFD')
    .replace(/[\u0300-\u036f'’]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');

/** A line's facts: each ends with the bracket of its episodes and a full stop. The full stop or comma after a bracket goes before it. */
function facts(words: string): Part[][] {
  const all: Part[][] = [[]];
  let from = 0;
  const say = (t: string) => t && all.at(-1)!.push(t);
  for (const m of words.matchAll(/ ?\(([^()]*)\)([.;:,]*)/g)) {
    const said = marks(m[1]!);
    if (!said.length) continue;
    say(words.slice(from, m.index) + m[2]!);
    all.at(-1)!.push({ from: said });
    from = m.index + m[0].length;
    if (m[2] === '.') {
      all.push([]);
      if (words[from] === ' ') from++;
    }
  }
  say(words.slice(from));
  return all.filter((f) => f.length);
}

/** The year the show's story stops: years ago are counted from there. */
const LAST = 2011;
/** How long ago, in years: "5 to 10 million years ago" is 5 million, "1997" is 14; null where no number is told. */
export function ago(when: string): number | null {
  const year = /^(1[89]|20)\d\d$/.exec(when);
  if (year) return LAST - Number(when);
  if (/hundreds of thousands/i.test(when)) return 300_000;
  const m = /(?:^|\s)([\d,]+|a) (million |)?(?:to [\d,]+ (million )?)?years ago/.exec(when);
  if (!m || (m[1] === 'a' && !m[2])) return null;
  return (m[1] === 'a' ? 1 : Number(m[1]!.replace(/,/g, ''))) * (m[2] || m[3] ? 1e6 : 1);
}

/** What more is told of the entry above it, on one subject. */
const MORE = /^ {2}- \*([^*]+)\*: (.*)$/;
const LINE = /^- \*\*([^*]+)\*\*(?: \*\(([^*]*)\)\*)?: (.*)$/;
const rows = (text: string) => text.split(/\r?\n/).filter((l) => l.startsWith('| ') && !/^\|\s*-/.test(l)).map((l) => l.replace(/\\\|/g, '¦').split('|').slice(1, -1).map((c) => c.replace(/¦/g, '|').trim()));
/** A page's words with nothing of its writing left: links, bold, code. */
const plain = (t: string) => t.replace(/\[([^\]]+)\]\((?:[^()]|\([^()]*\))*\)/g, '$1').replace(/\*\*|`/g, '').replace(/\\\*/g, '');

/** What is left of a world's line: nothing of its address, which the game keeps to be found, nor of how we know it. */
const ofWorld = (note: string) =>
  plain(note.replace(/ ?†/g, '').trim())
    .split(/(?<=\.)\s+/)
    .filter((s) => !/address|designation|glyph|dialling|GateWorld|seed|sources differ|\d\d-\d\d-/i.test(s))
    .join(' ');

/** Too common a word, with a capital or not, to be a link to somebody's or something's entry. */
const COMMON = new Set(['Young', 'Park', 'Host', 'Ford', 'First', 'Second', 'Third', 'Fifth', 'Crystals', 'Queens', 'Runners']);

/** The peoples, as the lore's index has them ("Whose each entry is"): each one's colour, its own entry, the volumes and sections that are all of it, and what stands elsewhere. */
export const peoplesOf = (index: string) =>
  rows(index.split(/^## Whose each entry is$/m)[1]?.split(/^## /m)[0] ?? '')
    .slice(1)
    .map(([name = '', colour = '', entry = '', all = '', and = '']) => ({ name, colour: plain(colour), entry, all: new Set(all.split('; ')), and: new Set(and.split('; ')) }));

/** `index` is the lore's own, docs/LORE.md. */
export function readLore(volumes: Page[], timeline = '', worlds: Page[] = [], index = ''): Lore {
  const peoples = peoplesOf(index);
  const lore: Lore = { volumes: [], entries: [], episodes: {}, peoples: peoples.map(({ name, colour }) => ({ name, colour })), lines: [], times: [] };
  const taken = new Map<string, Entry>();
  // ("The city", "The plague": a plain word, which means that one in its own volume alone.)
  // (Of two entries one word may mean, the one of that very name has it, then the one also called so, then the one it is a part of.)
  const names = new Map<string, { id: string; sure: number; only?: number }>();
  const link = (name: string, id: string, volume: number, sure = 3) => {
    if (name.length > 1 && !COMMON.has(name) && sure > (names.get(name)?.sure ?? 0)) names.set(name, { id, sure, ...(/^The [a-z]+$/.test(name) ? { only: volume } : {}) });
  };
  const add = (e: Omit<Entry, 'id' | 'by' | 'more' | 'same' | 'whose'>, id = slug(e.name)) => {
    while (taken.has(id)) id += '-2';
    const made: Entry = { ...e, id, more: [], by: [], same: [], whose: -1 };
    taken.set(id, made);
    lore.entries.push(made);
    return made;
  };

  for (const { name, short, holds = '', text } of volumes) {
    // (A show whose episodes fill two pages, "SG-1, 1 to 5" and "SG-1, 6 to 10", is one volume.)
    // (One the index does not name yet goes by its own title.)
    const called = (short ?? /^# (.*)$/m.exec(text)?.[1]?.trim() ?? name).replace(/, \d+ to \d+$/, '');
    const open = lore.volumes.findIndex((o) => o.name === called);
    const v = open >= 0 ? open : lore.volumes.push({ key: name.replace(/^\d+-|\.md$/g, ''), name: called, holds, sections: [''] }) - 1;
    for (const l of text.split(/\r?\n/)) {
      const head = /^###? (.*)$/.exec(l);
      if (head) lore.volumes[v]!.sections.push(head[1]!);
      const more = MORE.exec(l);
      if (more) lore.entries.at(-1)!.more.push({ name: more[1]!, facts: facts(plain(more[2]!)) });
      const m = LINE.exec(l);
      if (!m) continue;
      const [, called, about = '', words] = m as unknown as [string, string, string | undefined, string];
      const at = { volume: v, section: lore.volumes[v]!.sections.length - 1, facts: facts(plain(words)) };
      const own = marks(about);
      if (own.length) {
        const e = add({ name: called, kind: own.join(', '), also: [], ...at }, slug(own[0]!.replace('.', '-')));
        for (const one of own) lore.episodes[one] = e.id;
        continue;
      }
      const [what = '', also = ''] = about.split(/; also /);
      const kind = what.replace(/; /g, ', ');
      const e = add({ name: called, kind, also: also ? also.split(', ') : [], ...at });
      if (/what-is-not-sure/.test(name)) continue;
      // (Several in one line, "Lya, Anteaus, Opher and Nafrayu": each is one's way there.)
      const each = called.startsWith('The ') ? [] : called.split(/, | and /);
      // (A tongue leaves its name to who speaks it: "an Ancient device".)
      const sure = (n: string) => (kind === 'tongue' ? 0.5 : n === called ? 3 : e.also.includes(n) ? 2 : 1);
      // ("The Lucian Alliance": said without its "The" too.)
      if (/^The [A-Z]\S+ [A-Z]/.test(called)) each.push(called.slice(4));
      for (const n of [called, ...each, ...e.also]) if (/^(The |the )?[A-Z0-9]/.test(n)) link(n.replace(/^the /, 'The '), e.id, v, sure(n));
      if (/^(people|machines)/.test(kind) && /^[A-Z]\S+[^s]s$/.test(called)) link(called.slice(0, -1), e.id, v, 1);
      if (/people|SG-1|powerful/i.test(lore.volumes[v]!.sections.at(-1)!) && /^[A-Z]\S+( [A-Z]\S+)+$/.test(called) && !called.startsWith('The ')) link(called.split(' ').at(-1)!, e.id, v, 1);
    }
  }

  for (const { name, holds = '', text } of worlds) {
    // (The lists of worlds alone: the pages hold our notes on addresses too.)
    const lists = text.split(/^## /m).slice(1).filter((p) => /^\| Name \| Address \|.*\| Notes \|/m.test(p));
    const sections = lists.map((p) => p.split(/\r?\n/)[0]!.replace(/ \(\d+\)$/, ''));
    const v = lore.volumes.push({ key: name.toLowerCase(), name, holds, sections: ['', ...sections] }) - 1;
    for (const [i, part] of lists.entries())
      for (const r of rows(part)) {
        const note = r.length === 7 && r[0] !== 'Name' ? ofWorld(r[6]!) : '';
        if (!note) continue;
        const called = plain(r[0]!).replace(/ †$/, '');
        const known = taken.get(slug(called));
        if (known) known.facts.push(...facts(note));
        else link(called, add({ name: called, kind: 'world', also: [], volume: v, section: i + 1, facts: facts(note) }).id, v);
      }
  }

  // Every name said in another's line leads to it, the longest first.
  const either = [...names.keys()].sort((a, b) => b.length - a.length).map((n) => n.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/^The /, '[Tt]he '));
  const said = either.length ? new RegExp(`(?<![\\w'-])(?:${either.join('|')})(?![\\w-]|'[a-rt-z])`, 'g') : null;
  const linked = (parts: Part[], self: string, volume: number): Part[] =>
    parts.flatMap((p) => {
      if (typeof p !== 'string' || !said) return [p];
      const all: Part[] = [];
      let from = 0;
      for (const m of p.matchAll(said)) {
        const { id, only = volume } = names.get(m[0].replace(/^the /, 'The '))!;
        if (id === self || only !== volume) continue;
        all.push(p.slice(from, m.index), [id, m[0]]);
        from = m.index + m[0].length;
      }
      return [...all, p.slice(from)].filter((x) => x !== '');
    });
  const speaks = (id: string, of: Part[]) => {
    for (const p of of) for (const to of Array.isArray(p) ? [p[0]] : typeof p === 'string' ? [] : p.from.map((m) => lore.episodes[m])) {
      const e = to && to !== id ? taken.get(to) : undefined;
      if (e && !e.by.includes(id)) e.by.push(id);
    }
  };
  for (const e of lore.entries) {
    e.facts = e.facts.map((f) => linked(f, e.id, e.volume));
    for (const m of e.more) m.facts = m.facts.map((f) => linked(f, e.id, e.volume));
    for (const f of [e, ...e.more].flatMap((m) => m.facts)) speaks(e.id, f);
  }

  // Whose each is: the people that names it, its section's, its volume's; else the one its own name tells ("Wraith stunner"), if it tells one.
  const tells = peoples.map((p) => (p.entry ? new RegExp(`(?<![\\w'])${p.name.replace(/s$/, 's?')}(?![\\w'])`) : null));
  for (const e of lore.entries) {
    const { name, sections } = lore.volumes[e.volume]!;
    const find = (is: (p: (typeof peoples)[number]) => boolean) => peoples.findIndex(is);
    const told = tells.flatMap((t, i) => (t?.test(e.name) ? [i] : []));
    e.whose = [find((p) => p.and.has(e.name)), find((p) => p.all.has(`${name}: ${sections[e.section]}`)), find((p) => p.all.has(name)), told.length === 1 ? told[0]! : -1].find((i) => i >= 0) ?? peoples.length - 1;
  }

  // Those one word may mean lead to one another.
  const meant = new Map<string, Set<Entry>>();
  for (const e of lore.entries)
    for (const n of [e.name, ...e.also]) {
      const word = slug(n).replace(/^the-/, '');
      meant.set(word, (meant.get(word) ?? new Set()).add(e));
    }
  for (const all of meant.values()) for (const e of all) for (const o of all) if (o !== e && !e.same.includes(o.id)) e.same.push(o.id);

  // The timeline's lines: those its page puts in order, then any other people its events name.
  const inOrder = /^\*\*The lines\*\*, from left to right: (.*)\.$/m.exec(timeline)?.[1]?.split(', ') ?? [];
  const drawn = timeline.split(/^## /m).slice(1).filter((p) => /^\| When \| Who \| What \| From \|/m.test(p)).flatMap((p) => rows(p).slice(1)).flatMap((r) => (r[1] ?? '').split(', ').map((w) => w.replace(/ \(.*$/, '')));
  lore.lines = [...new Set([...inOrder, ...drawn])].flatMap((name) => {
    const p = peoples.find((o) => o.name === name);
    return p && drawn.includes(name) ? [{ name, id: names.get(p.entry)?.id ?? '', colour: p.colour }] : [];
  });
  for (const part of timeline.split(/^## /m).slice(1)) {
    const table = rows(part).slice(1);
    // (What is said of our sources is ours alone.)
    if (!/^\| When \| Who \| What \| From \|/m.test(part)) continue;
    lore.times.push({
      name: part.split(/\r?\n/)[0]!,
      rows: table.map(([when = '', who = '', what = '', from = '']) => {
        const own = from.split(', ').filter((m) => MARK.test(m)).join(', ');
        const [, title = '', told = ''] = /^\*\*(.*?)\.?\*\* (.*)$/.exec(what) ?? [];
        const at = (name: string) => lore.lines.findIndex((l) => l.name === name);
        const on = who.split(', ').map((w) => {
          const [, name = '', how = ''] = /^([^(]+?)(?: \((.*)\))?$/.exec(w) ?? [];
          return { at: at(name), end: how === 'end', out: how.startsWith('from ') ? at(how.slice(5)) : -1 };
        });
        return { when, ago: ago(when), title, on: on.map((w) => w.at), ends: on.filter((w) => w.end).map((w) => w.at), out: on.filter((w) => w.out >= 0).map((w): [number, number] => [w.at, w.out]), what: linked(facts(plain(told) + (own ? ` (${own})` : '')).flat(), '', -1) };
      }),
    });
  }
  return lore;
}

// server/src or server/dist -> the docs, the page's own files and the game's letters.
const REPO = fileURLToPath(new URL('../../', import.meta.url));
const OWN = [path.join(REPO, 'lore', 'page'), path.join(REPO, 'rust', 'ui', 'src', 'fonts')];

/** The volumes' short names, as the lore's own index gives them, by file. */
export const shortNames = (index: string) => new Map([...index.split(/\r?\n/).filter((l) => l.startsWith('|')).join('\n').matchAll(/\[([^\]]+)\]\(lore\/([^)]+)\)(?: \| ([^|\n]*) \|)?/g)].map((m) => [m[2]!, { short: m[1]!, holds: (m[3] ?? '').trim() }]));

/** The docs' own pages, read; null where they are not (an image made without them). */
export function loreOf(docs = path.join(REPO, 'docs')): Lore | null {
  const at = path.join(docs, 'lore');
  if (!existsSync(at)) return null;
  const text = (...f: string[]) => readFileSync(path.join(docs, ...f), 'utf8');
  const index = text('LORE.md');
  const names = shortNames(index);
  // (Every list of worlds there is: of its pages, those with such a table alone are read.)
  const worlds = readdirSync(path.join(docs, 'lore-planets')).filter((f) => f.endsWith('.md')).sort();
  const volumes = readdirSync(at).filter((f) => f.endsWith('.md')).sort();
  return readLore(
    volumes.map((f) => ({ name: f, ...names.get(f), text: text('lore', f) })),
    text('LORE_TIMELINE.md'),
    [{ name: 'Worlds', holds: 'Every world of the show with a gate, its land and who lives there', text: worlds.map((f) => text('lore-planets', f)).join('\n') }],
    index,
  );
}

export function lorePage({ lore = loreOf(), own = OWN }: { lore?: Lore | null; own?: string[] } = {}): express.Router {
  const router = express.Router({ caseSensitive: true });
  if (!lore) return router;
  const files = new Map(own.filter((d) => existsSync(d)).flatMap((d) => readdirSync(d).map((f) => [f, path.join(d, f)] as const)));
  const json = JSON.stringify(lore);
  const packed = gzipSync(json);
  router.use((_req, res, next) => {
    res.setHeader('X-Robots-Tag', 'noindex, nofollow, noarchive');
    next();
  });
  router.get('/', (_req, res) => void res.setHeader('Cache-Control', 'no-cache').type('html').send(readFileSync(files.get('index.html')!, 'utf8')));
  router.get('/all.json', (req, res) => {
    res.setHeader('Cache-Control', 'no-cache');
    res.setHeader('Vary', 'Accept-Encoding');
    if (!req.acceptsEncodings('gzip')) return void res.type('json').send(json);
    res.setHeader('Content-Encoding', 'gzip');
    res.type('json').send(packed);
  });
  router.get('/still/:file', (req, res) => {
    const file = files.get(req.params.file);
    if (!file || !/\.(css|js|svg|ttf)$/.test(file)) throw new HttpError(404, 'not_found', 'Not found');
    res.setHeader('Cache-Control', file.endsWith('.ttf') ? 'public, max-age=604800' : 'no-cache');
    res.sendFile(path.basename(file), { root: path.dirname(file) });
  });
  return router;
}
