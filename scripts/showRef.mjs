// Keeps references (what the owner sends to work from, pictures or videos; a still, a clip, a photo of a replica or a prop of the show) with the owner's own, tagged as
// the frame tiles (rust/frames) tag them, so that each is found again and never lost with a session's folder (docs/workflow/10-show-references.md). Outside the repository, which is public: never in it.
//
//   node F:/devWeb/stargate-react/scripts/showRef.mjs                                          the tags, with how many pictures each has
//   ... showRef.mjs --find="Gate, Stone"                                                       the pictures with all of them: file, note, where it came from
//   ... showRef.mjs --who=<short name> --tags="Gate, Stone" --source="<where it came from: a link, a video's path, whose photo>" [--note="<what to look at>"]
//                   [--name=<two or three words>] <picture or clip>...                         kept (copied), or, if it is there already, given the tags
//   ... showRef.mjs --who=<short name> --tags="Kawoosh" --at=12.5,1:03.2 [--note=...] <video>  those frames of a video of this computer, its path as the source
//   ... showRef.mjs --who=<short name> --ask="Chulak: its two suns" --about="<what to find, and why>"   pictures asked of the owner: amber in the frame tiles
//
// Its lines are the tool's (rust/frames/src/resources.rs, names.rs), with `by`, who kept it. Exit code 0 once all is kept, 1 if anything is not.
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmdirSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

/** The folder the owner chose in the frame tiles (2026-12-25: "they should be saved here, like if they were tagged by the editor"). */
export const HOME = 'F:/Stargate/shows-refs';
const PICTURES = ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif', 'tif', 'tiff'];
const CLIPS = ['mkv', 'mp4', 'webm', 'mov', 'avi', 'm4v'];
const KNOWN = ['who', 'tags', 'source', 'note', 'name', 'at', 'find', 'ask', 'about'];
/** A name's most letters, its extension with them (names.rs, `MOST`). */
const MOST = 40;

const kind = (file) => path.extname(file).slice(1).toLowerCase();
const same = (a, b) => a.trim().toLowerCase() === b.trim().toLowerCase();
const list = (text) => (text ?? '').split(',').map((t) => t.trim()).filter(Boolean);

/** Words as a name has them: small letters and figures, `-` between, accents dropped. */
export const slug = (text) => text.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');

/** `12-34.000`, or `1:23:28.337` with `:`. */
export function timeWritten(t, sep) {
  const ms = Math.round(Math.max(0, t) * 1000);
  const two = (n) => String(n).padStart(2, '0');
  const rest = `${two(Math.floor(ms / 60_000) % 60)}${sep}${two(Math.floor(ms / 1000) % 60)}.${String(ms % 1000).padStart(3, '0')}`;
  const h = Math.floor(ms / 3_600_000);
  return h > 0 ? `${h}${sep}${rest}` : rest;
}

/** Seconds, or `mm:ss.mmm`, or `h:mm:ss`. */
export function seconds(text) {
  const parts = text.trim().split(':');
  if (parts.length > 3 || !parts.every((p) => /^\d+(\.\d+)?$/.test(p))) throw new Error(`--at: "${text}" is not a time (12.5 or 1:03.2)`);
  return parts.reduce((t, p) => t * 60 + Number(p), 0);
}

/** What a video is called in a name: its show and episode (`sga-s01e01`), else its first words, 16 letters at most (names.rs, `video_short`). */
export function videoShort(source) {
  const parts = source.split(/[\\/]/).reverse();
  const stem = parts[0].replace(/\.[^.]*$/, '');
  const showOf = (part) => {
    const p = part.toLowerCase();
    const word = (w) => p.split(/[^a-z0-9]+/).includes(w);
    if (p.includes('atlantis') || word('sga')) return 'sga';
    if (/sg[- ]?1/.test(p)) return 'sg1';
    if ((p.includes('universe') && !p.includes('the stargate universe')) || word('sgu')) return 'sgu';
    if (p.includes('infinity')) return 'sgi';
    return p.includes('origins') ? 'sgo' : undefined;
  };
  const show = parts.slice(0, 4).map(showOf).find(Boolean);
  const e = /(?<![a-z0-9])s(\d{1,2})e(\d{1,3})/i.exec(stem) ?? /(?<![a-z0-9])(\d{1,2})x(\d{2,3})/i.exec(stem);
  const episode = e && `s${e[1].padStart(2, '0')}e${e[2].padStart(2, '0')}`;
  if (episode) return show ? `${show}-${episode}` : episode;
  return slug(stem).slice(0, 16).replace(/-+$/, '') || 'video';
}

/** `base` and the tags that fit, each whole, in `MOST` letters. */
export function named(base, tags, ext) {
  let tagged = '';
  for (const t of tags.map(slug).filter(Boolean)) {
    const more = tagged ? `${tagged}-${t}` : t;
    if (base.length + 1 + more.length + 1 + ext.length > MOST) break;
    tagged = more;
  }
  return `${base}${tagged && `_${tagged}`}.${ext}`;
}

/** A name not taken: itself, else with -2, -3... */
export function free(name, taken) {
  if (!taken(name)) return name;
  const ext = path.extname(name);
  for (let k = 2; ; k++) if (!taken(`${name.slice(0, -ext.length)}-${k}${ext}`)) return `${name.slice(0, -ext.length)}-${k}${ext}`;
}

function array(file) {
  if (!existsSync(file)) return [];
  const text = readFileSync(file, 'utf8');
  if (!text.trim()) return [];
  let a;
  try { a = JSON.parse(text); } catch (e) { throw new Error(`${file} can't be read (${e.message}): nothing is written over it`); }
  if (!Array.isArray(a)) throw new Error(`${file} is not a JSON array: nothing is written over it`);
  return a;
}

/** Written whole, as the tool writes it: its keys by name, a file beside it put in its place. */
function write(file, a) {
  const sorted = a.map((o) => Object.fromEntries(Object.entries(o).sort(([x], [y]) => (x < y ? -1 : 1))));
  writeFileSync(`${file}.showref`, `${JSON.stringify(sorted, null, 2)}\n`);
  renameSync(`${file}.showref`, file);
}

const pause = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
/** One session at a time changes the lists: a folder made is the lock; one left by a run that died is taken after a minute. */
function alone(home, act) {
  const lock = path.join(home, '.showref-lock');
  for (let tries = 0; ; tries++) {
    try { mkdirSync(lock); break; } catch (e) {
      if (e.code !== 'EEXIST') throw e;
      const since = statSync(lock, { throwIfNoEntry: false })?.mtimeMs ?? 0;
      if (Date.now() - since > 60_000) { try { rmdirSync(lock); } catch { /* another took it */ } } else if (tries > 300) throw new Error('another session is still writing the lists: try again', { cause: e });
      pause(100);
    }
  }
  try { return act(); } finally { rmdirSync(lock); }
}

/** A tag added if it is not there; its name as the list has it. */
function tagNamed(tags, name, about, day) {
  const there = tags.find((t) => same(t.tag ?? '', name));
  if (there) { if (about && !there.about) there.about = about; return there.tag; }
  tags.push({ tag: name, by: 'claude', day, ...(about && { about }) });
  return name;
}

/** The picture kept before that is this very file, byte for byte. */
function twin(home, folder, file) {
  const size = statSync(file).size;
  const dir = path.join(home, folder);
  if (!existsSync(dir)) return undefined;
  const n = readdirSync(dir).find((f) => { const s = statSync(path.join(dir, f)); return s.isFile() && s.size === size && readFileSync(path.join(dir, f)).equals(readFileSync(file)); });
  return n && `${folder}/${n}`;
}

function probed(video) {
  const j = JSON.parse(execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v:0', '-show_entries',
    'stream=width,height,sample_aspect_ratio,r_frame_rate,start_time:format=start_time', '-of', 'json', video], { encoding: 'utf8', windowsHide: true }));
  const s = j.streams[0];
  const part = (t) => { const [a, b] = (t ?? '').split(/[/:]/).map(Number); return a > 0 && b > 0 ? a / b : undefined; };
  const rate = part(s.r_frame_rate);
  if (!rate) throw new Error(`${video}: no frame rate`);
  const offset = Math.max(0, (Number(s.start_time) || 0) - (Number(j.format?.start_time) || 0));
  return { size: [Math.max(2, Math.round((s.width * (part(s.sample_aspect_ratio) ?? 1)) / 2) * 2), s.height], rate, offset };
}

/** The lines of the pictures given, the files made or copied; `[line, whether it was there already]`. */
function kept(home, o, files, index, tags, day) {
  const folder = (f) => { mkdirSync(path.join(home, f), { recursive: true }); return (n) => existsSync(path.join(home, f, n)); };
  if (o.at) {
    if (files.length !== 1) throw new Error('--at: one video');
    const source = path.resolve(files[0]);
    const v = probed(source);
    const taken = folder('pictures');
    return list(o.at).map(seconds).map((t) => {
      const frame = Math.max(0, Math.floor(t * v.rate + 0.06));
      const before = index.find((p) => p.source === source && p.frame === frame && existsSync(path.join(home, p.file)));
      if (before) return [before, true];
      const at = frame / v.rate;
      const file = free(named(`${videoShort(source)}_${timeWritten(at, '-')}`, tags, 'png'), taken);
      execFileSync('ffmpeg', ['-v', 'error', '-nostdin', '-n', '-ss', (v.offset + Math.max(0, (frame - 0.5) / v.rate)).toFixed(6), '-i', source,
        '-map', '0:v:0', '-frames:v', '1', '-vf', `scale=${v.size.join(':')}`, path.join(home, 'pictures', file)], { windowsHide: true });
      if (!taken(file)) throw new Error(`no frame at ${timeWritten(at, ':')} in ${source}`);
      return [{ file: `pictures/${file}`, source, video: path.basename(source), time: timeWritten(at, ':'), seconds: Math.round(at * 1000) / 1000, frame, size: v.size, day, by: o.who }, false];
    });
  }
  return files.map((f) => {
    const to = CLIPS.includes(kind(f)) ? 'clips' : 'pictures';
    const taken = folder(to);
    const there = path.relative(home, path.resolve(f)).split(path.sep).join('/');
    const had = !there.startsWith('..') && !path.isAbsolute(there) ? there : twin(home, to, f);
    if (had) return [index.find((p) => p.file === had) ?? { file: had, source: o.source, day, by: o.who }, true];
    const base = slug(o.name ?? path.basename(f, path.extname(f))).slice(0, 24).replace(/-+$/, '') || 'picture';
    const file = free(named(base, tags, kind(f)), taken);
    copyFileSync(f, path.join(home, to, file));
    return [{ file: `${to}/${file}`, source: o.source, day, by: o.who }, false];
  });
}

/** What the arguments ask, done in `home`; the lines to print. */
export function run(args, home = HOME, day = new Date().toISOString().slice(0, 10)) {
  const o = {};
  const files = [];
  for (const a of args) {
    const m = /^--([a-z]+)=([\s\S]*)$/.exec(a);
    if (m && KNOWN.includes(m[1])) o[m[1]] = m[2].trim();
    else if (a.startsWith('--')) throw new Error(`not understood: ${a}`);
    else files.push(a);
  }
  if (!existsSync(home)) throw new Error(`${home} is not there: ask the owner where the show's pictures are now`);
  const [tagsFile, indexFile] = [path.join(home, 'tags.json'), path.join(home, 'index.json')];
  const count = (index, tag) => index.filter((p) => p.tags?.some((t) => same(t, tag))).length;

  if (!files.length && !o.ask) {
    if (o.tags) throw new Error('which pictures? Give their files');
    const [tags, index] = [array(tagsFile), array(indexFile)];
    const want = list(o.find);
    if (!want.length) return [`${home}: ${index.length} kept`, ...tags.map((t) => { const n = count(index, t.tag); return `${n ? String(n).padStart(5) : 'asked'}  ${t.tag}${t.about ? `: ${t.about}` : ''}`; })];
    const found = index.filter((p) => want.every((w) => p.tags?.some((t) => same(t, w))));
    return [`${found.length} with ${want.join(', ')}`, ...found.map((p) => `${home}/${p.file}  [${p.tags.join(', ')}]${p.note ? `  ${p.note}` : ''}  (${p.video ? `${p.video} ${p.time}` : p.source})`)];
  }

  if (!/^[a-z0-9-]{1,24}$/.test(o.who ?? '')) throw new Error('--who=<your short name>');
  if (o.ask) {
    if (files.length || !o.about) throw new Error('--ask="<the tag>" --about="<what to find, and why>", with no file');
    return alone(home, () => {
      const tags = array(tagsFile);
      const name = tagNamed(tags, o.ask, o.about, day);
      write(tagsFile, tags);
      return [`asked: ${name}`];
    });
  }
  const with_ = list(o.tags);
  if (!with_.length) throw new Error('--tags="Gate, Stone": what it shows (the tags there are: run it with nothing)');
  if (!o.at && !o.source) throw new Error('--source="<where it came from: a link, a video, whose photo>"');
  for (const f of files) {
    if (!statSync(f, { throwIfNoEntry: false })?.isFile()) throw new Error(`${f} is not there`);
    if (![...PICTURES, ...CLIPS].includes(kind(f))) throw new Error(`${f}: a picture (${PICTURES.join(', ')}) or a clip (${CLIPS.join(', ')})`);
  }
  return alone(home, () => {
    const [tags, index] = [array(tagsFile), array(indexFile)];
    const were = tags.length;
    const names = with_.map((t) => tagNamed(tags, t, o.about, day));
    const lines = [];
    for (const [line, before] of kept(home, o, files, index, names, day)) {
      if (!index.includes(line)) index.push(line);
      line.tags = [...(line.tags ?? []), ...names.filter((n) => !(line.tags ?? []).some((t) => same(t, n)))];
      if (o.note) line.note = o.note;
      lines.push(`${before ? 'there already, tagged' : 'kept'}: ${home}/${line.file}  [${line.tags.join(', ')}]`);
    }
    write(tagsFile, tags);
    write(indexFile, index);
    if (tags.length > were) lines.push(`new tags: ${tags.slice(were).map((t) => t.tag).join(', ')}`);
    return lines;
  });
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try { console.log(run(process.argv.slice(2)).join('\n')); } catch (e) { console.error(`showRef: ${e.message}`); process.exitCode = 1; }
}
