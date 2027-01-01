// What came into the game, sent to the friends' page (server/src/friends.ts, docs/FRIENDS_PAGE.md; the owner, 2026-12-26: "send it to friends so that can track
// progress"). The owner's overview writes what there is and starts this when it changes. All of it lies in stargate-build/progress/, beside the repository: the key is never in it.
//   node scripts/progress.mjs                    sends what changed
//   node scripts/progress.mjs --setup=<address>  the site it goes to: makes its key, and says what the server is to be told
import { execFileSync, spawn } from 'node:child_process';
import { createHash, randomBytes } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { named as versioned } from './version.mjs';

/** A picture opened, and the one on its card: how wide at most, and how well it is kept. "Pictures need to be converted to webp and optimized for saving space" (the owner, 2026-12-26). */
export const SIZES = { large: { wide: 1600, quality: 70 }, small: { wide: 640, quality: 65 } };
/** So many of a card's. */
export const EACH = 4;
/** The plans' name of a part, where it says nothing to a friend: that one is speed, loading, controllers. */
const CALLED = { 'Ready to play': 'Smoother to play' };
const called = (area) => CALLED[area] ?? area;

const json = (file, none) => {
  try {
    return JSON.parse(readFileSync(file, 'utf8'));
  } catch {
    return none;
  }
};
const put = (file, what) => {
  writeFileSync(`${file}.part`, JSON.stringify(what));
  renameSync(`${file}.part`, file);
};
export function folder() {
  if (process.env.STARGATE_PROGRESS) return process.env.STARGATE_PROGRESS;
  const git = execFileSync('git', ['rev-parse', '--path-format=absolute', '--git-common-dir'], { cwd: import.meta.dirname, encoding: 'utf8', windowsHide: true }).trim();
  return path.join(path.dirname(path.dirname(git)), 'stargate-build', 'progress');
}

/** Its names on the site: the small one's and the large one's, by the file they are made of. */
export function named(file) {
  const base = path.basename(file).replace(/\.[a-z]+$/i, '').toLowerCase().replace(/[^a-z0-9-]/g, '');
  return { small: `${base}-s.webp`, large: `${base}-l.webp` };
}

/** The cards the friends see: those there are now, and those sent before that are too old for the overview to tell. `said`: what is written by hand for one, by its commit
 *  (`says`, `names`), or `false`, not for them. One that names nothing and has nothing written is none of theirs. `live`: in the release they have; `version`: the one it came out in, empty
 *  while in none. */
export function cards(told, before, said, hidden = new Set(told.hidden ?? [])) {
  const now = told.cards.map((c) => {
    const own = said[c.id];
    if (own === false || hidden.has(c.id) || (!c.named && !own?.names)) return undefined;
    return { id: c.id, at: c.at, area: c.area ?? '', names: (own?.names ?? c.names).slice(0, 12), says: own?.says ?? c.says ?? '', live: c.live === true, version: c.version ?? '', pictures: c.pictures.slice(0, EACH) };
  });
  // (Too old to be told: the release told of it before, if it is one still, else the first that has what came in then.)
  // (An overview of before the releases were numbered tells of one alone, with no number.)
  const out = told.live?.all ?? [];
  const came = (c) => (out.some((v) => v.version === versioned(c.version ?? '')) ? versioned(c.version) : (out.findLast((v) => c.at <= v.till)?.version ?? ''));
  const old = (before ?? []).filter((c) => c.at < told.since && !hidden.has(c.id) && said[c.id] !== false).map((c) => ({ ...c, version: came(c), live: told.live && !told.live.all ? c.at <= told.live.till : came(c) !== '' }));
  return [...now.filter(Boolean), ...old].sort((a, b) => b.at - a.at);
}
/** The list as the site is given it, of the pictures it has: a card's name there is not its commit's. */
export function list(all, areas, has, live) {
  const id = (c) => createHash('sha256').update(c.id).digest('hex').slice(0, 12);
  const pictures = (c) => c.pictures.map((p) => ({ ...named(p.file), size: p.size })).filter((p) => has.has(p.small) && has.has(p.large));
  const each = all.map((c) => ({ id: id(c), at: c.at, area: called(c.area), names: c.names, says: c.says, live: c.live, version: c.version, pictures: pictures(c) }));
  return { live: live ? { at: live.at, next: live.next, ...(live.all && { all: live.all.map((v) => ({ version: v.version, at: v.at })) }) } : null, areas: areas.map(called).filter((a) => each.some((c) => c.area === a)), cards: each };
}

/** Both of a picture's, by ffmpeg, after everything else the computer does; what it says where it cannot. */
function made(file, to, name) {
  const out = Object.entries(SIZES).flatMap(([k, s]) => ['-map', '0:v:0', '-frames:v', '1', '-vf', `scale='min(${s.wide},iw)':-2:flags=lanczos`, '-c:v', 'libwebp', '-preset', 'photo', '-quality', String(s.quality), '-compression_level', '6', '-map_metadata', '-1', path.join(to, name[k])]);
  return new Promise((done) => {
    const child = spawn('ffmpeg', ['-nostdin', '-v', 'error', '-y', '-threads', '1', '-i', file, ...out], { stdio: ['ignore', 'ignore', 'pipe'], windowsHide: true });
    let words = '';
    child.stderr.on('data', (d) => (words += d));
    child.on('spawn', () => {
      try {
        os.setPriority(child.pid, os.constants.priority.PRIORITY_LOW);
      } catch {}
    });
    child.on('error', (e) => done(e.code === 'ENOENT' ? 'ffmpeg is not there' : e.message));
    child.on('close', (code) => done(code ? words.trim() || `ffmpeg ended with ${code}` : ''));
  });
}

/** Where it goes: over https, but on this computer. */
export function address(url) {
  const at = new URL(url);
  if (at.protocol !== 'https:' && !['localhost', '127.0.0.1'].includes(at.hostname)) throw new Error('the address: https://, or this computer');
  return `${at.origin}${at.pathname.replace(/\/+$/, '')}`;
}
/** Another key: 32 letters no one guesses. */
const secret = () => randomBytes(24).toString('base64url');

/** Sends what `dir` holds to the site it names; what was done. */
export async function send(dir, now = Date.now()) {
  const site = json(path.join(dir, 'site.json'));
  const told = json(path.join(dir, 'cards.json'));
  if (!site || !told) throw new Error(site ? 'nothing written to send yet' : 'no site yet: --setup=<its address>');
  const all = cards(told, json(path.join(dir, 'sent.json'))?.cards, json(path.join(dir, 'said.json'), {}));
  const ask = async (method, what, body) => {
    // (Never on to another address: the key goes with it.)
    const r = await fetch(`${address(site.url)}/in/${what}`, { method, body, redirect: 'error', headers: { Authorization: `Bearer ${site.key}` }, signal: AbortSignal.timeout(60_000) });
    if (!r.ok) throw new Error(`${method} ${what}: ${r.status} ${await r.text()}`);
    return r.json();
  };
  const has = new Set((await ask('GET', 'have')).pictures);
  const work = mkdtempSync(path.join(os.tmpdir(), 'progress-'));
  const did = { cards: all.length, pictures: 0, bytes: 0, wrong: [] };
  try {
    const lacks = [...new Map(all.flatMap((c) => c.pictures).map((p) => [p.file, named(p.file)]))].filter(([, n]) => !has.has(n.small) || !has.has(n.large));
    // (Two at a time.)
    const next = async () => {
      for (let one = lacks.shift(); one; one = lacks.shift()) {
        const [file, name] = one;
        const wrong = existsSync(file) ? await made(file, work, name) : 'gone';
        if (wrong) {
          did.wrong.push(`${path.basename(file)}: ${wrong}`);
          continue;
        }
        for (const n of [name.small, name.large]) {
          const from = path.join(work, n);
          did.bytes += statSync(from).size;
          await ask('PUT', `pictures/${n}`, readFileSync(from));
          rmSync(from);
          has.add(n);
        }
        did.pictures += 1;
      }
    };
    await Promise.all([next(), next()]);
    // (`link`: asked for by the site of the page's first day alone.)
    await ask('PUT', 'list', JSON.stringify({ link: site.link, list: list(all, told.areas, has, told.live) }));
    put(path.join(dir, 'sent.json'), { at: now, cards: all });
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
  return did;
}

/** One at a time: another that runs has it all already, or the overview asks again. Ten minutes on, it was killed. */
async function alone(dir, does) {
  const lock = path.join(dir, 'lock');
  if (existsSync(lock) && Date.now() - statSync(lock).mtimeMs > 600_000) rmSync(lock, { recursive: true, force: true });
  try {
    mkdirSync(lock);
  } catch {
    return 'another sends it now';
  }
  try {
    return await does();
  } finally {
    rmSync(lock, { recursive: true, force: true });
  }
}

export function setUp(dir, url) {
  mkdirSync(dir, { recursive: true });
  const file = path.join(dir, 'site.json');
  const site = { key: secret(), ...json(file, {}), url: address(url) };
  put(file, site);
  return createHash('sha256').update(site.key).digest('hex');
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const dir = folder();
  const url = process.argv.find((a) => a.startsWith('--setup='))?.slice(8);
  try {
    if (url) {
      console.log(`Written in ${dir}. The server is to be told FRIENDS_KEY_SHA256=${setUp(dir, url)}`);
    } else {
      const did = await alone(dir, () => send(dir));
      console.log(typeof did === 'string' ? did : `${did.cards} cards; ${did.pictures} pictures made and sent, ${(did.bytes / 1e6).toFixed(1)} MB${did.wrong.length ? `; not sent: ${did.wrong.join('; ')}` : ''}`);
    }
  } catch (e) {
    console.error(e.message, e.cause?.code ?? '');
    process.exitCode = 1;
  }
}
