// A release of the game, made on the owner's computer and sent to the site, which gives it to its page and to the launcher (docs/RELEASES.md; the owner, 2026-12-29:
// "Can we have both the browser version AND a way to download the standalone game, from the VPS itself?"). It goes out on the owner's word alone.
//   node scripts/release.mjs                  makes one of the trunk as it is, and sends it: the two below, one after the other. Its version is worked out (version.mjs)
//   node scripts/release.mjs make             built from one commit, the Windows game, its launcher and the page, the first two opened once, packed: nothing leaves this computer
//   node scripts/release.mjs send             what was made last, sent and made the current one
//   node scripts/release.mjs back             the site goes back to the release before
//   node scripts/release.mjs there            what the site has
//   node scripts/release.mjs --setup=<the site's address>    once: makes the key they are signed with, and its public half, releases.pub, to be committed
//   ... --dev  of the game being made, `a0.3.0-dev`, for whoever picked Dev in the launcher: a line of releases of its own; the friends' stays as it is
//   ... --fix  of `live`, an urgent fix made on it   ... --big  a0.9.0 to a1.0.0   ... --finished  the game is: 1.0.0, without its `a`; the owner alone says these two
//   ... --of=<commit>  another than the trunk's last   ... --to=<address>  another site (a try)   ... --who=<name>  whose turns its builds take
//   ... --open-page  the page opened too, till its world is there: six minutes
// All of it lies in stargate-build/release/, beside the repository and never in it: key.pem (the key: whoever has it can give the friends a game of theirs; lost, no launcher
// already given takes another release), site.json, source/ (the commit, checked out), built/ (its build), made/ (the last one, packed), looked/ (the pictures of its opening).
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash, createPrivateKey, createPublicKey, generateKeyPairSync, sign, verify } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { promisify } from 'node:util';
import { brotliCompress, constants, gzip } from 'node:zlib';
import { address } from './progress.mjs';
import { all, named, planned, turnedTo, wentOut } from './version.mjs';

const GAME = 'Stargate Galaxy.exe';
const LAUNCHER = 'Stargate Galaxy Launcher.exe';
/** What is small already is sent as it is, and the page's text, which the site reads. */
const AS_IT_IS = /\.(mp3|ttf|png|webp)$|^index\.html$/;
/** What is told as new in a first release: the last so many things that came in. */
const FIRST = 30;
const sum = (what) => createHash('sha256').update(what).digest('hex');
const mb = (bytes) => `${(bytes / 1e6).toFixed(1)} MB`;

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
const git = (at, ...args) => execFileSync('git', args, { cwd: at, encoding: 'utf8', windowsHide: true, maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const beside = () => path.join(path.dirname(path.dirname(git(import.meta.dirname, 'rev-parse', '--path-format=absolute', '--git-common-dir'))), 'stargate-build');
export const folder = () => process.env.STARGATE_RELEASE ?? path.join(beside(), 'release');

// ---- The key

const keyOf = (dir) => {
  const file = path.join(dir, 'key.pem');
  if (!existsSync(file)) throw new Error(`no key in ${dir}: --setup=<the site's address>, or its copy put back there`);
  return createPrivateKey(readFileSync(file));
};
export const halfOf = (key) => createPublicKey(key).export({ format: 'der', type: 'spki' }).toString('base64');
/** The key, made once and never again over one that is there; its public half written in `pub`. */
export function setUp(dir, url, pub) {
  mkdirSync(dir, { recursive: true });
  const file = path.join(dir, 'key.pem');
  // (`wx`: refused where there is one.)
  if (!existsSync(file)) writeFileSync(file, generateKeyPairSync('ec', { namedCurve: 'prime256v1' }).privateKey.export({ format: 'pem', type: 'pkcs8' }), { flag: 'wx', mode: 0o600 });
  put(path.join(dir, 'site.json'), { url: address(url) });
  writeFileSync(pub, `${halfOf(keyOf(dir))}\n`);
  return file;
}
export function signed(what, key) {
  const text = JSON.stringify(what);
  return { text, signature: sign('sha256', Buffer.from(text), { key, dsaEncoding: 'ieee-p1363' }).toString('base64') };
}

// ---- Made

const PACKS = {
  gzip: (raw) => promisify(gzip)(raw, { level: 9 }),
  br: (raw) => promisify(brotliCompress)(raw, { params: { [constants.BROTLI_PARAM_QUALITY]: 9, [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_SIZE_HINT]: raw.length } }),
};
/** A folder's files as the list names them, each packed (`br` for a browser, `gzip` for the launcher) into `to` under its sum. */
export async function packed(from, how, to) {
  const all = readdirSync(from, { recursive: true, withFileTypes: true }).filter((f) => f.isFile()).map((f) => path.relative(from, path.join(f.parentPath, f.name)).replaceAll('\\', '/')).sort();
  const files = [];
  const next = async () => {
    for (let name = all.shift(); name !== undefined; name = all.shift()) {
      const raw = readFileSync(path.join(from, name));
      const small = AS_IT_IS.test(name) ? raw : await PACKS[how](raw);
      // (Not smaller for it: as it is. Never the page's text, which is so already.)
      const [as, bytes] = small.length < raw.length ? [how, small] : ['none', raw];
      const s = sum(bytes);
      if (!existsSync(path.join(to, s))) writeFileSync(path.join(to, s), bytes);
      files.push({ path: name, size: raw.length, sum: sum(raw), packed: { how: as, size: bytes.length, sum: s } });
    }
  };
  await Promise.all([next(), next(), next(), next()]);
  return files.sort((a, b) => (a.path < b.path ? -1 : 1));
}

/** Whether a raw picture shows something: a game that opens on black, or on one colour, is not given. */
export function shows(rgba) {
  const seen = new Set();
  for (let k = 0; k + 3 < rgba.length; k += 4 * 97) seen.add((rgba[k] >> 3 << 10) | (rgba[k + 1] >> 3 << 5) | (rgba[k + 2] >> 3));
  return seen.size > 100;
}

/** The shaders' code in a folder and all below it, `<its text's sum>.dxil`: how many, and how large. */
export function codes(folder) {
  const all = existsSync(folder) ? readdirSync(folder, { recursive: true, withFileTypes: true }).filter((f) => f.isFile() && f.name.endsWith('.dxil')) : [];
  return { files: all.length, bytes: all.reduce((sum, f) => sum + statSync(path.join(f.parentPath, f.name)).size, 0) };
}
/** Something done as a new player, in a folder of their own, our tools out of its reach. */
async function asNew(say, what) {
  const player = mkdtempSync(path.join(os.tmpdir(), 'release-'));
  try {
    return await what(player, { cwd: player, env: { LOCALAPPDATA: player, DXC: undefined, 'ProgramFiles(x86)': path.join(player, 'none') } });
  } finally {
    // (Held a moment more by what has just ended, it may stay behind: that is not to hide why the game did not open.)
    try {
      rmSync(player, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
    } catch (e) {
      say(`left behind: ${player} (${e.code})`);
    }
  }
}

/** A heavy job, in a turn as any other on this computer. */
function turn(who, kind, about, what, args, { cwd, env = {} }) {
  return new Promise((done, fails) => {
    const child = spawn(process.execPath, [path.join(import.meta.dirname, 'turn.mjs'), `--who=${who}`, `--kind=${kind}`, `--for=${about}`, '--', what, ...args], { cwd, env: { ...process.env, ...env }, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
    let said = '';
    for (const from of [child.stdout, child.stderr]) from.on('data', (d) => (said += d));
    child.on('error', fails);
    child.on('close', (code) => (code ? fails(new Error(`${about}: ended with ${code}\n${said.split('\n').slice(-25).join('\n')}`)) : done(said)));
  });
}

async function make(dir, wanted, who, say) {
  const at = (...names) => path.join(dir, ...names);
  const repo = import.meta.dirname;
  const { version, commit } = planned(wanted);
  const branch = wanted.dev ? 'dev' : 'live';
  const source = at('source');
  if (!existsSync(source)) git(repo, 'worktree', 'add', '--detach', source, commit);
  // (Its own checkout, in which nobody works: whatever is changed there is a build's.)
  git(source, 'checkout', '--detach', '--force', commit);
  const pub = path.join(source, 'releases.pub');
  const half = existsSync(pub) ? readFileSync(pub, 'utf8').trim() : '';
  if (half !== halfOf(keyOf(dir))) throw new Error(`${commit.slice(0, 9)} has not this key's releases.pub: no launcher built of it would take what it signs`);
  say(`version ${version}, of ${commit.slice(0, 9)}, ${git(source, 'log', '-1', '--format=%s').slice(0, 100)}`);

  const env = { CARGO_TARGET_DIR: at('built') };
  const [game, page, launcher, looked] = [at('game'), at('page'), at('launcher'), at('looked')];
  rmSync(looked, { recursive: true, force: true });
  mkdirSync(looked, { recursive: true });
  const rust = path.join(source, 'rust');
  // (Built of this very commit at the last try, stopped later on: not built again.)
  const done = json(at('built.json'), {});
  const already = (what) => done.commit === commit && done[what] === true;
  const isBuilt = (what) => put(at('built.json'), Object.assign(done.commit === commit ? done : Object.assign(done, { commit, game: false, shaders: false, page: false, launcher: false }), { [what]: true }));
  if (!already('game')) await turn(who, 'build', "The release's Windows game built; 10 min", process.execPath, ['tools/away.mjs', `--out=${game}`], { cwd: rust, env });
  isBuilt('game');
  say('the Windows game is built');
  // (Where it will ask for the next ones: the address it is given from, whatever `--to` says.)
  const site = json(at('site.json'))?.url;
  if (!site) throw new Error(`no site.json in ${dir}: --setup=<the site's address>`);
  if (!already('launcher')) await turn(who, 'build', "The release's launcher built; 3 min", process.execPath, ['tools/launcher.mjs', `--site=${site}`, `--out=${launcher}`], { cwd: rust, env });
  isBuilt('launcher');
  say(`the launcher is built, for ${site}`);
  // (The page's second compiler is kept apart from the computer's own, where this one has it: the owner, 2026-12-23, "yes, install it for the browser version only".)
  const second = path.join(beside(), 'browser', 'rustup');
  if (!already('page')) rmSync(page, { recursive: true, force: true });
  if (!already('page')) await turn(who, 'build', "The release's page built; 10 min", process.execPath, ['tools/web.mjs', '--threads', `--out=${page}`], { cwd: rust, env: { ...env, ...(existsSync(second) ? { RUSTUP_HOME: second } : {}) } });
  isBuilt('page');
  say('the page is built');

  // Every shader a player may meet, compiled by the game itself with the compiler it brings, and laid beside it: their first start has none of them to compile (the owner, 2027-01-01).
  const shaders = path.join(game, 'shaders');
  if (!already('shaders')) {
    rmSync(shaders, { recursive: true, force: true });
    await asNew(say, (_, as) => turn(who, 'build', "The release's shaders compiled, for the players not to; 4 min", path.join(game, GAME), [`--shaders=${shaders}`], as));
    if (!codes(shaders).files) throw new Error(`no shader was laid in ${shaders}`);
    isBuilt('shaders');
  }
  say(`the shaders are compiled: ${codes(shaders).files} files, ${mb(codes(shaders).bytes)}`);

  // Each opened once, as a player has it: the game with no window.
  await asNew(say, async (player, as) => {
    const shot = path.join(looked, 'game.rgba');
    await turn(who, 'pictures', "The release's Windows game opened once as a new player's, for a picture; 3 min", path.join(game, GAME), ['--world=3000', '--hour=10', '--size=1280x720', `--shot=${shot}`], as);
    if (!shows(readFileSync(shot))) throw new Error(`the game drew nothing: ${shot}`);
    // (For who looks: a raw picture is upside down.)
    spawnSync('ffmpeg', ['-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgba', '-s', '1280x720', '-i', shot, '-vf', 'vflip', path.join(looked, 'game.png')], { windowsHide: true });
    // (What it compiled it kept among the player's own: nothing, where all it asked for was brought.)
    const { files } = codes(player);
    say(files ? `WRONG: a new player's first start still compiles ${files} shaders: --shaders leaves them out` : "a new player's first start compiles no shader");
  });
  say('the Windows game opens and draws');
  // (No window: its page alone, drawn into a file. One that couldn't be opened would leave the players with none.)
  const drawn = path.join(looked, 'launcher.ppm');
  const { status, error } = spawnSync(path.join(launcher, LAUNCHER), [`--shot=${drawn}`, '--as=ready'], { windowsHide: true, timeout: 60_000 });
  const picture = existsSync(drawn) ? readFileSync(drawn) : Buffer.alloc(0);
  if (status !== 0 || picture.length !== 'P6 1080 645 255\n'.length + 1080 * 645 * 3) throw new Error(`the launcher drew nothing${error ? `: ${error.message}` : ''}`);
  spawnSync('ffmpeg', ['-v', 'error', '-y', '-i', drawn, path.join(looked, 'launcher.png')], { windowsHide: true });
  say('the launcher opens and draws');
  // (Only where it is asked for: six minutes each time, for a page that is tried apart; the owner, 2026-12-30.)
  if (wanted.opened) {
    const told = await turn(who, 'pictures', "The release's page opened once, till its world is there; 3 min", process.execPath, [path.join(repo, '..', 'rust', 'tools', 'page.mjs'), page, looked, '--address=world=3000&hour=10&quiet', 'wait ready 600', 'shot page.png'], { cwd: rust });
    const wrong = told.split('\n').filter((l) => /console error|^ *[\d.]+ s {2}stopped/.test(l));
    if (wrong.length || statSync(path.join(looked, 'page.png')).size < 100_000) throw new Error(`the page: ${wrong.join('\n') || 'it shows next to nothing'}`);
    say('the page opens and draws');
  }

  await pack(dir, { branch, version, commit }, { page, game, launcher });
  const { parts } = json(at('made', 'made.json'));
  const size = (files) => mb(files.reduce((all, f) => all + f.packed.size, 0));
  say(`packed: the game ${size(parts.game)}, its launcher ${size(parts.launcher)}, the page ${size(parts.page)}; pictures of them in ${looked}`);
}
/** What is sent, laid in made/: its files by their sums, and what the list will say of them. */
export async function pack(dir, { branch = 'live', version, commit }, from) {
  // (Told to each beside its files, not to the compiler: no version builds anything again.)
  writeFileSync(path.join(from.game, 'version.txt'), version);
  const html = path.join(from.page, 'index.html');
  writeFileSync(html, readFileSync(html, 'utf8').replace(/(<meta name="version" content=")[^"]*/, `$1${version}`));
  const made = path.join(dir, 'made');
  rmSync(made, { recursive: true, force: true });
  mkdirSync(path.join(made, 'files'), { recursive: true });
  const parts = { page: await packed(from.page, 'br', path.join(made, 'files')), game: await packed(from.game, 'gzip', path.join(made, 'files')), ...(from.launcher ? { launcher: await packed(from.launcher, 'gzip', path.join(made, 'files')) } : {}) };
  put(path.join(made, 'made.json'), { branch, version, commit, at: Date.now(), parts });
}

// ---- Sent

/** The cards with what is written by hand for the changelog alone, by a commit's id (`changes.json`, beside the key): `false`, not told; { kind?, names, says }, or several, in its
 *  place, or for a commit no card tells of. */
export function worded(cards, by) {
  const ids = Object.keys(by);
  const own = (id) => ids.find((i) => id.startsWith(i));
  const told = (id) => (by[id] ? [by[id]].flat().map((c) => ({ id, ...c })) : []);
  return [...ids.filter((i) => !cards.some((c) => c.id.startsWith(i))).flatMap(told), ...cards.flatMap((c) => (own(c.id) ? told(own(c.id)) : [c]))];
}
/** What came in between two releases, as the friends' page says it (scripts/progress.mjs): what the owner took off it is not told here either. `came`: the commits between; none: the last few things. */
export function news(cards, came, has) {
  const id = (c) => c.id.slice(0, 9);
  const all = came ? cards.filter((c) => came.has(id(c))) : cards.filter((c) => has.has(id(c))).slice(0, FIRST);
  return all.slice(0, 500).map((c) => ({ name: c.names.join(', ').slice(0, 200), says: c.says.slice(0, 1000) }));
}
/** What an entry is, by its own words: something new, the game smoother, or a fault gone. */
export function kind({ names, says }) {
  const text = `${names.join('. ')}. ${says}`;
  if (/\b(smooth(er|ly)|faster|quicker|lighter|less (work|memory|often)|fewer|hitch\w*|stutter\w*|jerks?|frame rate|runs better|slows? the game|slows down)\b/i.test(text)) return 'smoother';
  return /\b(no longer|no more|not an?|instead of|stays?|comes? back|had again|kept|whole|without|right)\b/i.test(text) ? 'fixed' : 'new';
}
const KINDS = ['new', 'smoother', 'fixed'];
/** The changelog: each version that went out, the newest first, what came in with it sorted by its kind. `versions`: each with `has`, the commits it brought, and `own`, what those say of
 *  themselves, for one that no card tells of (a mend made on `live`). Of the very first, the last few things: all before it was the game being made. */
export function log(cards, versions) {
  return versions.slice(0, 100).map(({ version, at, has, own = [] }, k) => {
    const came = cards.filter((c) => has.has(c.id.slice(0, 9)));
    const told = (came.length ? came : own).slice(0, k === versions.length - 1 ? FIRST : 500).map((c) => ({ kind: c.kind ?? kind(c), name: c.names.join(', ').slice(0, 200), says: c.says.slice(0, 1000) }));
    return { version, at, news: told.sort((a, b) => KINDS.indexOf(a.kind) - KINDS.indexOf(b.kind)) };
  });
}
/** What commits say of themselves to who plays. */
function ownWords(from, to) {
  const line = (text, name) => new RegExp(`^${name}: *(.+)$`, 'm').exec(text)?.[1].trim();
  const all = git(import.meta.dirname, 'log', '--no-merges', '--format=%B%x1e', `${from}..${to}`).split('\x1e').map((c) => c.replaceAll('\r', ''));
  return all.map((c) => ({ names: [line(c, 'Feature')], says: line(c, 'Friends') })).filter((c) => c.names[0] && c.says);
}
/** The versions that went out, and the one made now, each with what it brought since the one before. */
export function versionsOf(made, out) {
  const all = [{ version: made.version, commit: made.commit, at: made.at }, ...out.filter((v) => v.version !== made.version)];
  return all.map((v, k) => {
    const from = all[k + 1]?.commit ?? null;
    return { ...v, has: between(from, v.commit), own: from ? ownWords(from, v.commit) : [] };
  });
}
const between = (from, to) => new Set(git(import.meta.dirname, 'rev-list', from ? `${from}..${to}` : to).split('\n').map((c) => c.slice(0, 9)));

/** Where a branch's releases are on the site (server/src/releases.ts). */
const line = (url, branch) => `${url}/galaxy${branch === 'dev' ? '/dev' : ''}`;
/** What the site has of a branch: its current release, if it is one of ours. */
export async function there(url, key, branch = 'live') {
  const r = await fetch(`${line(url, branch)}/now.json`, { signal: AbortSignal.timeout(30_000) });
  const told = await r.json().catch(() => null);
  if (told?.error?.code === 'no_release') return { number: 0, kept: [] };
  if (!r.ok || !told?.release) throw new Error(`${url} takes no releases: a push with releases.pub in it is needed first`);
  const { text, signature } = told.release;
  if (!verify('sha256', Buffer.from(text), { key: createPublicKey(key), dsaEncoding: 'ieee-p1363' }, Buffer.from(signature, 'base64'))) throw new Error(`${url}: its release is not signed by this key`);
  const { number, version, commit, at } = JSON.parse(text);
  return { number, version: named(version), commit, at, kept: told.kept };
}
class Refused extends Error {
  constructor(what, status, error) {
    super(`${what}: ${status} ${error?.message ?? ''}`);
    this.code = error?.code;
  }
}
async function ask(at, what, body, headers = {}) {
  // (Never on to another address.)
  const r = await fetch(`${at}/in/${what}`, { method: 'PUT', body, headers, redirect: 'error', signal: AbortSignal.timeout(600_000) });
  const told = await r.json().catch(() => null);
  if (!r.ok || !told) throw new Refused(what.slice(0, 20), r.status, told?.error);
  return told;
}
const turnTo = (url, key, branch, number) => ask(line(url, branch), 'now', JSON.stringify(signed({ what: 'order', branch, now: number, at: Date.now() }, key)));

/** Sends what was made and makes it the current one; what was done. `pause`: ms before a file cut on the way is sent again; `changes`: its changelog (`log`). */
export async function send(dir, url, told = null, pause = 3000, changes = null) {
  const key = keyOf(dir);
  const made = json(path.join(dir, 'made', 'made.json'));
  if (!made) throw new Error('nothing made to send yet: node scripts/release.mjs make');
  const [branch, at] = [made.branch, line(url, made.branch)];
  const has = await there(url, key, branch);
  if (has.commit === made.commit) throw new Error(`the site has it already: release ${has.number}`);
  const list = { what: 'release', branch, number: Math.max(0, ...has.kept) + 1, version: made.version, commit: made.commit, at: made.at, news: told ?? [], ...(changes && { log: changes }), parts: made.parts };
  const begin = () => ask(at, 'list', JSON.stringify(signed(list, key)));
  let begun;
  try {
    begun = await begin();
  } catch (e) {
    // (One gone back from, and let go since, had a greater number than those kept.)
    const last = e.code === 'old_number' && Number(/\d+$/.exec(e.message)?.[0]);
    if (!last) throw e;
    list.number = last + 1;
    begun = await begin();
  }
  const did = { number: list.number, branch, version: made.version, commit: made.commit, files: begun.lacks.length, bytes: 0 };
  const lacks = [...begun.lacks];
  const next = async () => {
    for (let name = lacks.shift(); name; name = lacks.shift()) {
      const bytes = readFileSync(path.join(dir, 'made', 'files', name));
      for (let again = 0; ; again++) {
        try {
          await ask(at, `files/${name}`, bytes, { Authorization: `Bearer ${begun.ticket}`, 'Content-Type': 'application/octet-stream' });
          break;
        } catch (e) {
          // (Refused with a reason, it would be again; there already: its answer alone was lost.)
          if (e.code === 'not_found') break;
          if ((e instanceof Refused && e.code !== 'not_it' && e.code !== undefined) || again === 4) throw e;
          await new Promise((r) => setTimeout(r, pause * (again + 1)));
        }
      }
      did.bytes += bytes.length;
    }
  };
  await Promise.all([next(), next(), next()]);
  did.kept = (await turnTo(url, key, branch, list.number)).kept;
  // What a player gets now, looked at: the page, and the greatest file it asks for.
  const html = await (await fetch(`${at}/play`)).text();
  const game = await fetch(`${at}/r/${list.number}/${made.parts.page.reduce((a, b) => (a.size > b.size ? a : b)).path}`, { method: 'HEAD' });
  if (!html.includes(`${line('', branch)}/r/${list.number}/`) || !game.ok) throw new Error(`release ${list.number} is the current one, but the site does not give its page: look at it, or go back`);
  return did;
}
/** Goes back to the release before; what the site has then. */
export async function back(dir, url, branch = 'live') {
  const key = keyOf(dir);
  const { kept } = await there(url, key, branch);
  if (kept.length < 2) throw new Error('the site has none before this one');
  await turnTo(url, key, branch, kept[1]);
  return there(url, key, branch);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2);
  const option = (name) => args.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);
  const [does = 'all', ...more] = args.filter((a) => !a.startsWith('--'));
  const dir = folder();
  const say = (text) => console.log(`${new Date().toTimeString().slice(0, 8)}  ${text}`);
  try {
    const unknown = args.filter((a) => a.startsWith('--') && !/^--(setup|of|to|who)=./.test(a) && !['--dev', '--fix', '--big', '--finished', '--open-page'].includes(a));
    if (more.length || unknown.length || !['all', 'make', 'send', 'back', 'there'].includes(does)) throw new Error(`not one of its words: ${[...unknown, ...more, does].join(' ')}`);
    if (option('setup')) {
      const file = setUp(dir, option('setup'), path.join(import.meta.dirname, '..', 'releases.pub'));
      console.log(`The key is ${file}: keep a copy of it off this computer. Its public half is releases.pub, to be committed.`);
    } else {
      const [given, theirs] = [option('to'), json(path.join(dir, 'site.json'))?.url];
      const url = () => address(given ?? theirs ?? 'none');
      const branch = args.includes('--dev') ? 'dev' : 'live';
      // (Git holds the friends' releases alone: nothing of a dev one, nor of a try on another site.)
      const real = branch === 'live' && (!given || address(given) === theirs);
      if (does === 'all' || does === 'make') await make(dir, { dev: branch === 'dev', of: option('of') ?? null, fix: args.includes('--fix'), big: args.includes('--big'), finished: args.includes('--finished'), opened: args.includes('--open-page') }, option('who') ?? 'release', say);
      if (does === 'all' || does === 'send') {
        const [at, made] = [url(), json(path.join(dir, 'made', 'made.json'))];
        // (What was made for whoever picked Dev never goes to the friends for a word left out, nor the other way.)
        if (made && made.branch !== branch) throw new Error(`what was made last is ${made.version}, for ${made.branch}: ${made.branch === 'dev' ? 'send it with --dev' : 'send it without --dev'}, or make another`);
        const has = await there(at, keyOf(dir), branch);
        // (Sent whole the last time, and git not told before something stopped it.)
        if (real && has.version && !all().some((v) => v.version === has.version)) wentOut(has);
        if (real && made && all().some((v) => v.version === made.version)) throw new Error(`${made.version} is out already: make another`);
        const cards = worded(json(path.join(beside(), 'progress', 'sent.json'), { cards: [] }).cards, json(path.join(dir, 'changes.json'), {}));
        const did = await send(dir, at, made && news(cards, has.commit ? between(has.commit, made.commit) : null, made && between(null, made.commit)), 3000, made && log(cards, versionsOf(made, all())));
        if (real) wentOut(did);
        say(`${did.version} is the current one of ${did.branch} on ${at}, its release ${did.number}: ${did.files} files sent, ${mb(did.bytes)}; kept there: ${did.kept.join(', ')}`);
      }
      if (does === 'back') {
        const now = await back(dir, url(), branch);
        if (real) turnedTo(now.commit);
        say(`${url()} is back to ${now.version}, its release ${now.number}`);
      }
      if (does === 'there') {
        const { number, version, commit, at, kept } = await there(url(), keyOf(dir), branch);
        say(number ? `${version}, its release ${number}, of ${commit.slice(0, 9)}, made ${new Date(at).toLocaleString('en-GB')}; kept: ${kept.join(', ')}` : 'none yet');
      }
    }
  } catch (e) {
    console.error(e.message, e.cause?.code ?? '');
    process.exitCode = 1;
  }
}
