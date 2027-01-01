// The subtitles inside the owner's videos of the show, read fast.
//
//   node F:/devWeb/stargate-react/scripts/showSubs.mjs --find=<regex> [--in="4.05"] [--around=3] [--all]   in all that is kept: every episode, 40 lines at most unless --all
//   ... --in="4.05" [--at=23:12]                                                                           where its video is; what is said within a minute of that moment
//   ... <file or folder>... [--lang=eng] [--find=<regex>] [--kept=<folder>]                             videos, read and kept
//
// How to look something up in the show: docs/SHOW_LOOKUP.md. --in is an episode as our docs write it ("4.05", "Atl 1.01", "Uni 2.12"), a season ("4", "Atl 1") or a show ("SG-1", "Atl", "Uni").
// --find tells which lines say it, each with its file and its moment; without it, it says what each file has. A video is read once: its lines are kept as an
// .srt in the owner's own folder, outside the repository, which is public: the lines are not ours, and never go in it.
//
// ffmpeg reads a video from end to end to gather them, 4 GB for 30 KB of text. A Matroska file has an index, its Cues; most name every subtitle with
// its place, so we go to those places alone. A file whose index leaves them out is read by ffmpeg, as before.

import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, statSync, writeFileSync } from 'node:fs';
import { open } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/** Where the lines already read are kept. */
export const KEPT = 'F:/Stargate/shows-subs';
/** Where the owner's videos are: a kept file lies under its own folder as its video does here. */
const VIDEOS = 'M:/Videos/Series/The Stargate Universe';
/** How many times a video is opened at once: 4 took 1.6 s a video on the owner's hard disk, 16 took 1.2, 64 no less. */
const HANDS = 16;

const ID = { segment: 0x18538067, seekHead: 0x114d9b74, seek: 0x4dbb, seekId: 0x53ab, seekAt: 0x53ac, info: 0x1549a966, scale: 0x2ad7b1, tracks: 0x1654ae6b,
  track: 0xae, number: 0xd7, type: 0x83, codec: 0x86, lang: 0x22b59c, name: 0x536e, encodings: 0x6d80, cues: 0x1c53bb6b, cue: 0xbb, cueTime: 0xb3,
  place: 0xb7, cueTrack: 0xf7, cueCluster: 0xf1, cueIn: 0xf0, cueLasts: 0xb2, cluster: 0x1f43b675, group: 0xa0, block: 0xa1, simple: 0xa3, lasts: 0x9b };

/** A number of Matroska's own making at `at`: its length is told by its first bits, kept in an id and cut from a size. */
export function vint(buf, at, keep) {
  const first = buf[at];
  if (!first) throw new Error('not a Matroska number');
  const n = Math.clz32(first) - 23;
  let value = keep ? first : first & (0xff >> n);
  let ones = (first & (0xff >> n)) === 0xff >> n;
  for (let i = 1; i < n; i++) { value = value * 256 + buf[at + i]; ones &&= buf[at + i] === 0xff; }
  return { value: !keep && ones ? Infinity : value, n };
}

/** The elements lying side by side in a buffer: where each begins (`at`), and what it holds (`from`, `to`). */
export function* elements(buf, at = 0, end = buf.length) {
  while (at < end) {
    const id = vint(buf, at, true);
    const size = vint(buf, at + id.n, false);
    const from = at + id.n + size.n;
    yield { id: id.value, at, from, to: Math.min(end, from + size.value), size: size.value };
    at = from + size.value;
  }
}

const uint = (buf, e) => { let v = 0; for (let i = e.from; i < e.to; i++) v = v * 256 + buf[i]; return v; };
const text = (buf, e) => buf.toString('utf8', e.from, e.to).replace(/\0+$/, '');
const inside = (buf, e) => [...elements(buf, e.from, e.to)];
const one = (buf, list, id, read, none) => { const e = list.find((x) => x.id === id); return e ? read(buf, e) : none; };

async function read(file, at, length) {
  const buf = Buffer.allocUnsafe(length);
  const { bytesRead } = await file.read(buf, 0, length, at);
  return buf.subarray(0, bytesRead);
}

/** One element of the file, whole, by its place. */
async function whole(file, at, id) {
  const head = await read(file, at, 16);
  const is = vint(head, 0, true);
  if (is.value !== id) throw new Error('its index points beside');
  const size = vint(head, is.n, false);
  return read(file, at + is.n + size.n, size.value);
}

/** What the head of a video says: its subtitle tracks, and the places of each one's lines. */
export async function look(file) {
  const head = await read(file, 0, 65536);
  let at = 0;
  for (;;) {
    const id = vint(head, at, true), size = vint(head, at + id.n, false);
    at += id.n + size.n;
    if (id.value === ID.segment) break;
    at += size.value;
  }
  const base = at;
  const places = new Map();
  for (const e of elements(head, base)) {
    if (e.id === ID.cluster) break;
    if (!places.has(e.id)) places.set(e.id, e.at - base);
    if (e.id === ID.seekHead) {
      for (const s of inside(head, e)) {
        if (s.id !== ID.seek) continue;
        const parts = inside(head, s);
        places.set(one(head, parts, ID.seekId, uint), one(head, parts, ID.seekAt, uint));
      }
    }
    if (e.to >= head.length) break;
  }
  const part = async (id) => (places.has(id) ? whole(file, base + places.get(id), id) : Buffer.alloc(0));
  const [info, tracks, cues] = [await part(ID.info), await part(ID.tracks), await part(ID.cues)];
  const scale = one(info, [...elements(info)], ID.scale, uint, 1_000_000) / 1e6;
  const subs = [...elements(tracks)].filter((e) => e.id === ID.track).map((e) => {
    const p = inside(tracks, e);
    return { number: one(tracks, p, ID.number, uint), type: one(tracks, p, ID.type, uint), codec: one(tracks, p, ID.codec, text), lang: one(tracks, p, ID.lang, text, 'eng'),
      name: one(tracks, p, ID.name, text, ''), packed: p.some((x) => x.id === ID.encodings), at: [] };
  }).filter((t) => t.type === 17);
  const by = new Map(subs.map((t) => [t.number, t]));
  for (const c of elements(cues)) {
    if (c.id !== ID.cue) continue;
    const p = inside(cues, c);
    for (const e of p) {
      if (e.id !== ID.place) continue;
      const q = inside(cues, e);
      const t = by.get(one(cues, q, ID.cueTrack, uint));
      if (t) t.at.push({ ms: one(cues, p, ID.cueTime, uint) * scale, cluster: base + one(cues, q, ID.cueCluster, uint), in: one(cues, q, ID.cueIn, uint), lasts: one(cues, q, ID.cueLasts, uint) });
    }
  }
  return { subs, scale };
}

/** The line at its place in its cluster. The index counts from where the cluster's head ends, and that head is 4 bytes and a size of 1 to 8: rather than
 *  go and read it, which costs the disk a turn more for each line, each length is tried and the one that gives a whole line of this track is right. */
export function lineAt(buf, track, scale, a) {
  for (let n = 1; n <= 8; n++) {
    try {
      const e = elements(buf, 4 + n).next().value;
      if (e.id !== ID.group && e.id !== ID.simple) continue;
      const parts = e.id === ID.group ? inside(buf, e) : [e];
      const b = parts.find((x) => x.id === ID.block || x.id === ID.simple);
      if (!b || b.from + b.size > buf.length || vint(buf, b.from, false).value !== track.number) continue;
      const from = b.from + vint(buf, b.from, false).n + 3;
      const lasts = (a.lasts ?? one(buf, parts, ID.lasts, uint, 2000)) * scale;
      return { from: a.ms, to: a.ms + lasts, text: buf.toString('utf8', from, b.to).trim() };
    } catch { /* not this length */ }
  }
  throw new Error('its index points beside');
}

/** A track's lines, each read at its own place. Nothing if the index does not tell the places. Windows takes the reads of one opening of a file one after the
 *  other; through several openings the disk has many before it and takes them in its own best order. */
export async function lines(hands, track, scale) {
  if (!track.at.length || track.packed || track.at.some((a) => a.in === undefined)) return null;
  const all = [];
  let next = 0;
  await Promise.all(hands.map(async (file) => {
    while (next < track.at.length) {
      const a = track.at[next++];
      all.push(lineAt(await read(file, a.cluster + a.in, 2048), track, scale, a));
    }
  }));
  return all.sort((x, y) => x.from - y.from);
}

const pad = (n, w = 2) => String(n).padStart(w, '0');
export function clock(ms, comma = ',') {
  const t = Math.round(ms);
  return `${pad(Math.floor(t / 3_600_000))}:${pad(Math.floor(t / 60_000) % 60)}:${pad(Math.floor(t / 1000) % 60)}${comma === '' ? '' : comma + pad(t % 1000, 3)}`;
}
export const srt = (all) => all.map((l, i) => `${i + 1}\n${clock(l.from)} --> ${clock(l.to)}\n${l.text}\n`).join('\n');

/** An .srt read back, for the files ffmpeg had to read. */
export function unsrt(raw) {
  const ms = (t) => { const [h, m, s] = t.replace(',', '.').split(':').map(Number); return Math.round((h * 3600 + m * 60 + s) * 1000); };
  return raw.replace(/\r/g, '').split(/\n\n+(?=\d+\n\d\d:)/).flatMap((b) => {
    const m = /(\d\d:\d\d:\d\d,\d{3}) --> (\d\d:\d\d:\d\d,\d{3})[^\n]*\n([\s\S]*)/.exec(b);
    return m ? [{ from: ms(m[1]), to: ms(m[2]), text: m[3].trim() }] : [];
  });
}

/** A video's lines in one tongue: by its index where it can be, else by ffmpeg. Nothing when it has none as text. */
export async function subtitles(name, lang = 'eng') {
  const hands = [await open(name)];
  try {
    const { subs, scale } = await look(hands[0]);
    const track = subs.filter((t) => t.lang === lang && t.codec === 'S_TEXT/UTF8').sort((a, b) => b.at.length - a.at.length)[0];
    if (!track) return { how: 'none', has: subs.map((t) => `${t.lang} ${t.codec}`), all: [] };
    while (hands.length < HANDS) hands.push(await open(name));
    const all = await lines(hands, track, scale);
    if (all) return { how: 'index', all };
    const raw = execFileSync('ffmpeg', ['-v', 'quiet', '-i', name, '-map', `0:s:${subs.indexOf(track)}`, '-c:s', 'srt', '-f', 'srt', '-'], { maxBuffer: 1 << 26, encoding: 'utf8' });
    return { how: 'ffmpeg', all: unsrt(raw) };
  } finally { await Promise.all(hands.map((f) => f.close())); }
}

/** Stargate Origins is not canon and is never read (the owner's hard rule, 2027-01-01; docs/LORE.md). */
export const canon = (p) => !/stargate origins/i.test(p);

/** The videos meant: a file as it is, a folder with all it holds. */
export const videos = (p) => (!canon(p) ? [] : statSync(p).isDirectory() ? readdirSync(p).sort().flatMap((f) => videos(path.join(p, f))) : /\.mkv$/i.test(p) ? [p] : []);

/** The same, from the folder of those already read if the video has not changed since; kept there if not. */
export async function keptOr(name, lang, kept) {
  const file = path.join(kept, lang, path.basename(path.dirname(path.dirname(name))), path.basename(path.dirname(name)), `${path.basename(name, path.extname(name))}.srt`);
  if (existsSync(file) && statSync(file).mtimeMs > statSync(name).mtimeMs) return { how: 'kept', all: unsrt(readFileSync(file, 'utf8')) };
  const got = await subtitles(name, lang);
  if (got.all.length) { mkdirSync(path.dirname(file), { recursive: true }); writeFileSync(file, srt(got.all)); }
  return got;
}

/** The episodes a file holds, as our docs write them: "4.05", "Atl 1.01"; two for a double one. */
export function marksOf(name) {
  const show = /Atlantis/i.test(name) ? 'Atl ' : /Stargate Universe[\\/]Saison|\d - Stargate Universe/i.test(name) ? 'Uni ' : '';
  const season = /S(\d\d)E\d\d/i.exec(path.basename(name));
  return season ? [...path.basename(name).split(' - ')[0].matchAll(/E(\d\d)/gi)].map((m) => `${show}${Number(season[1])}.${m[1]}`) : [];
}
/** Whether an episode is meant by "4.05", by its season "4" or by its show "SG-1", "Atl", "Uni"; by nothing, each is. */
export const meant = (mark, by = '') => !by || mark === by || mark.startsWith(`${by}.`) || mark.startsWith(`${by} `) || (/^sg-?1$/i.test(by) && /^\d/.test(mark));
/** Every kept file of a tongue, show by show, in the order of the seasons. */
export function keptFiles(kept, lang) {
  const all = (d) => readdirSync(d, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name, 'en', { numeric: true })).flatMap((e) => (e.isDirectory() ? all(path.join(d, e.name)) : /\.srt$/i.test(e.name) ? [path.join(d, e.name)] : []));
  return existsSync(path.join(kept, lang)) ? all(path.join(kept, lang)).filter(canon) : [];
}
const bare = (t) => t.replace(/<[^>]+>/g, '').replace(/\s+/g, ' ');

/** So many lines at most are told unless all are asked for: who reads them pays for each ("gate" is said 3,400 times, 250 KB). */
const MOST = 40;
const secs = (t) => String(t).split(':').reduce((n, x) => n * 60 + Number(x), 0);

/** What is found, in as few words as tell it: an episode's mark once, its lines under it, two places that touch as one. `episodes`: { mark, all: [{ s, text }] }. */
export function told(episodes, { find, around = 0, at, most = MOST }) {
  const is = find && new RegExp(find, 'i');
  const out = [];
  const many = [];
  let lines = 0;
  for (const { mark, all } of episodes) {
    const hits = all.flatMap((l, i) => ((is ? is.test(l.text) : at === undefined || Math.abs(l.s - secs(at)) <= 60) ? [i] : []));
    if (!hits.length) continue;
    many.push([mark, hits.length]);
    let last = -1;
    for (const i of hits) {
      if (lines >= most) break;
      for (let k = Math.max(last + 1, i - around); k <= Math.min(all.length - 1, i + around); k++) {
        const clock = `${Math.floor(all[k].s / 60)}:${String(Math.floor(all[k].s % 60)).padStart(2, '0')}`;
        out.push(`${last < 0 ? `${mark}\n` : around && k > last + 1 ? ' ..\n' : ''}${around && hits.includes(k) ? '>' : ' '}${clock} ${all[k].text}`);
        last = k;
        lines++;
      }
    }
  }
  const n = many.reduce((s, [, c]) => s + c, 0);
  if (lines >= most && n) out.push(`The first ${lines} lines of ${n} found, in ${many.length} episodes; most in ${many.sort((x, y) => y[1] - x[1]).slice(0, 8).map(([m, c]) => `${m} (${c})`).join(', ')}. Ask for less: more words, --in="4.05"; or --all.`);
  else if (is) out.push(`${n} found`);
  return out;
}

/** What is asked of all that is kept: no video is opened. */
function inKept({ find, lang = 'eng', kept = KEPT, around, at, all, ...opt }) {
  const files = keptFiles(kept, lang).map((name) => ({ name, marks: marksOf(name) })).filter(({ marks }) => marks.some((m) => meant(m, opt.in)));
  if (!files.length) return console.log(`Nothing kept of "${opt.in ?? lang}" in ${kept}`);
  const whole = all !== undefined;
  if (find || at || whole) {
    const episodes = files.map(({ name, marks }) => ({ mark: marks.join(', '), all: unsrt(readFileSync(name, 'utf8')).map((l) => ({ s: l.from / 1000, text: bare(l.text) })) }));
    console.log(told(episodes, { find, at, around: Number(around ?? 0), most: whole ? Infinity : MOST }).join('\n'));
  }
  if (files.length === 1 && !find) console.log(`${path.join(VIDEOS, path.relative(path.join(kept, lang), files[0].name)).replace(/\\/g, '/').replace(/\.srt$/, '.mkv')}`);
}

async function main(args) {
  const opt = Object.fromEntries(args.filter((a) => a.startsWith('--')).map((a) => [a.slice(2).split('=')[0], a.slice(a.indexOf('=') + 1)]));
  const given = args.filter((a) => !a.startsWith('--'));
  if (!given.length && (opt.find || opt.in)) return inKept(opt);
  const files = given.flatMap(videos);
  if (!files.length) { console.log('node scripts/showSubs.mjs --find=<regex> [--in="4.05"] [--around=3], or <file or folder>... [--lang=eng] [--find=<regex>] [--kept=<folder>] (docs/SHOW_LOOKUP.md)'); return; }
  const find = opt.find && new RegExp(opt.find, 'i');
  for (const name of files) {
    const short = path.basename(name, path.extname(name));
    const began = Date.now();
    try {
      const { how, all, has } = await keptOr(name, opt.lang ?? 'eng', opt.kept ?? KEPT);
      if (find) for (const l of all) { const t = bare(l.text); if (find.test(t)) console.log(`${short.slice(0, 34)} | ${clock(l.from, '')} | ${t}`); }
      if (!find || how === 'none') console.log(`${short.slice(0, 60)} | ${how === 'none' ? `none as text (${has.join(', ') || 'no subtitles'})` : `${all.length} lines, by ${how}, ${((Date.now() - began) / 1000).toFixed(1)} s`}`);
    } catch (e) { console.log(`${short.slice(0, 60)} | not read: ${e.message}`); }
  }
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  // Node reads 4 things at once unless told otherwise before it starts: so it starts itself again, told.
  if (process.env.UV_THREADPOOL_SIZE) await main(process.argv.slice(2));
  else process.exitCode = spawnSync(process.execPath, process.argv.slice(1), { stdio: 'inherit', env: { ...process.env, UV_THREADPOOL_SIZE: String(HANDS) } }).status ?? 1;
}
