import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, utimesSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { away, builds, cache, due, goesOn, jobs, leftovers, limit, line, ofTrees, ours, pieces, profiles, roots, sweep, sweeps, used, weigh } from './turnSweep.mjs';

vi.setConfig({ testTimeout: 30_000 });
const [GB, HOUR, DAY] = [2 ** 30, 3600_000, 86_400_000];
const now = Date.now();
let top;
beforeEach(() => { top = mkdtempSync(path.join(os.tmpdir(), 'turn-sweep-')); });
afterEach(() => rmSync(top, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 }));
// (Windows gives a file its day of birth itself, and `weigh` goes by the later of the two: what is old here is old by a `now` some days on.)
const later = (days) => now + days * DAY;
const put = (file, bytes = 10) => {
  const at = path.join(top, file);
  mkdirSync(path.dirname(at), { recursive: true });
  writeFileSync(at, 'x'.repeat(bytes));
  return at;
};
const made = (dir) => { writeFileSync(path.join(top, dir, 'CACHEDIR.TAG'), '# This file is a cache directory tag created by cargo.\n'); };
/** A build of the game, as cargo leaves one, with a copy kept beside it and a picture. */
const build = (dir) => {
  for (const f of ['.cargo-lock', '.fingerprint/world-1/lib', 'deps/libworld.rlib', 'incremental/world-1/a.o', 'desk.d', 'desk.exe', 'before.exe', 'seen.png', 'worlds/3000.bin']) put(`${dir}/${f}`);
};
const none = { jobs: () => [], programs: () => [] };

test('the oldest of the driver\'s cache go until what stays is left, never one just written, one in use passed over', () => {
  const ages = { old: 5, older: 9, oldest: 12, new: 0.01 };
  for (const [n, hours] of Object.entries(ages)) utimesSync(put(`c/${n}`, 1000), new Date(now - hours * HOUR), new Date(now - hours * HOUR));
  const names = (most, take) => cache(path.join(top, 'c'), most / GB, now, take).map((f) => path.basename(f.at));
  expect(names(4000, () => true)).toEqual([]);
  expect(names(2000, () => true)).toEqual(['oldest', 'older']);
  expect(names(2000, (f) => !f.at.endsWith('older'))).toEqual(['oldest', 'old']);
  expect(names(0, () => true)).toEqual(['oldest', 'older', 'old']);
  expect(names(0, (f) => away(f.at))).toHaveLength(3);
  expect(readdirSync(path.join(top, 'c'))).toEqual(['new']);
});

test('sooner where the disk is low, each by its own', () => {
  expect(['cache', 'builds', 'leftovers'].map((k) => [limit(k, 100), limit(k, 29), limit(k, 9)])).toEqual([[8, 8, 3], [3, 1, 1], [2, 2, 1]]);
});

test('a build is what cargo marked as its own, wherever a session put it, and never in the folders kept apart', () => {
  for (const dir of ['sea/live', 'land/try/target/live', 'land/try/target/wasm32-unknown-unknown/release', 'mine/live', 'overview/live', 'release/built/live', 'sound/turns/live']) build(dir);
  for (const dir of ['sea', 'land/try/target', 'land/try/target/wasm32-unknown-unknown', 'overview', 'release/built', 'sound/turns']) made(dir);
  put('shader/live/deps/a');
  writeFileSync(path.join(top, 'shader/CACHEDIR.TAG'), '# This file is a cache directory tag created by sccache.\n');
  put('sea/pictures/a.png');
  // By what it writes of the compiler as well, where a folder made before cargo came to it has no mark.
  for (const dir of ['hill/live', 'dune/live', 'answers/live']) build(dir);
  for (const dir of ['hill', 'answers']) writeFileSync(path.join(top, dir, '.rustc_info.json'), '{"rustc_fingerprint":52781,"outputs":{}}');
  writeFileSync(path.join(top, 'dune/.rustc_info.json'), '{"other":1}');
  // (A link leads elsewhere.)
  symlinkSync(path.join(top, 'sea'), path.join(top, 'linked'), 'junction');
  symlinkSync(path.join(top, 'mine/live'), path.join(top, 'sea/debug'), 'junction');
  const found = profiles(top).map((p) => path.relative(top, p).replaceAll('\\', '/')).sort();
  expect(found).toEqual(['hill/live', 'land/try/target/live', 'land/try/target/wasm32-unknown-unknown/release', 'sea/live']);
});

test('of an old build only what cargo made goes: a copy kept there, a picture, a world stay, and what a link leads to', () => {
  build('sea/live');
  made('sea');
  put('away/kept.txt');
  symlinkSync(path.join(top, 'away'), path.join(top, 'sea/live/deps/link'), 'junction');
  const live = path.join(top, 'sea/live');
  expect(pieces(live)).toEqual(['.fingerprint', 'deps', 'desk.d', 'desk.exe', 'incremental']);
  const take = (f) => away(f.at);
  expect(builds(top, 3, later(2.9), take, none)).toEqual([]);
  expect(builds(top, 3, later(3.1), take, none)).toMatchObject([{ at: live, size: 50 }]);
  expect(readdirSync(live).sort()).toEqual(['.cargo-lock', 'before.exe', 'seen.png', 'worlds']);
  expect(existsSync(path.join(top, 'away/kept.txt'))).toBe(true);
  expect(builds(top, 3, later(3.1), take, none)).toEqual([]);
});

/** A session's checkout, built in. */
const tree = (name) => {
  put(`trees/${name}/.git`);
  put(`trees/${name}/rust/Cargo.toml`);
  put(`trees/${name}/rust/cache/worlds/3000.bin`);
  put(`trees/${name}/rust/out/seen.png`);
  build(`trees/${name}/rust/target/live`);
  made(`trees/${name}/rust/target`);
};
test('of a session\'s checkout only what cargo made in its rust/target goes; never where the owner\'s game is built and run, nor by a link', () => {
  for (const n of ['sea', 'owners', 'gone', 'linked', 'unmarked']) tree(n);
  put('trees/owners/rust/target/dev-run/1/desk.exe');
  rmSync(path.join(top, 'trees/gone/.git'));
  rmSync(path.join(top, 'trees/unmarked/rust/target/CACHEDIR.TAG'));
  rmSync(path.join(top, 'trees/linked/rust/target'), { recursive: true });
  build('kept/live');
  made('kept');
  symlinkSync(path.join(top, 'kept'), path.join(top, 'trees/linked/rust/target'), 'junction');
  build('trees/sea/other/live');
  made('trees/sea/other');
  const live = path.join(top, 'trees/sea/rust/target/live');
  expect(ofTrees(path.join(top, 'trees'))).toEqual([live]);
  const at = roots(top, { STARGATE_SWEEP: top });
  const go = (days, jobs = [], open = [], free = 100) => sweep(at, top, later(days), (f) => away(f.at), { jobs: () => jobs, programs: () => open, free: () => free }).trees.map((f) => f.at);
  // Three days, or one where the disk is low; not while a job of that checkout names no folder, one builds there, or a program runs from it.
  const root = path.join(top, 'trees/sea');
  expect([go(2.9), go(0.9, [], [], 20), go(4, [{ who: 'x', root }]), go(4, [{ who: 'x', targets: [`${root}/rust/target`] }]), go(4, [], [path.join(live, 'desk.exe')])]).toEqual([[], [], [], [], []]);
  expect(go(1.1, [{ who: 'x', root, targets: ['F:/b/x'] }], [], 20)).toEqual([live]);
  expect(readdirSync(live).sort()).toEqual(['.cargo-lock', 'before.exe', 'seen.png', 'worlds']);
  for (const f of ['trees/sea/rust/cache/worlds/3000.bin', 'trees/sea/rust/out/seen.png', 'trees/sea/rust/Cargo.toml', 'trees/sea/other/live/deps/libworld.rlib', 'kept/live/deps/libworld.rlib', 'trees/owners/rust/target/live/deps/libworld.rlib']) expect(existsSync(path.join(top, f))).toBe(true);
});

test('one cut off on a disk that was low is gone on with by what it had found, though there is room by now', () => {
  for (const n of ['sea', 'land', 'hill']) tree(n);
  const at = roots(top, { STARGATE_SWEEP: top });
  const mark = path.join(top, 'sweep-begun.json');
  let many = 0;
  const go = (days, free, most = Infinity) => { many = 0; return goesOn(at, top, later(days), (f) => !path.dirname(f.at).includes('hill') && many < most && Boolean(++many) && away(f.at), { ...none, free: () => free }, () => many < most).trees.map((f) => path.basename(path.resolve(f.at, '../../..'))); };
  // (Five pieces each: the first is done, the second begun.)
  const first = go(1.1, 20, 7);
  expect([first.length, existsSync(mark)]).toEqual([2, true]);
  // Written in since: it is no longer what it had found.
  const other = path.join(top, 'trees/hill/rust/target/live/deps/libworld.rlib');
  utimesSync(other, new Date(later(1.5)), new Date(later(1.5)));
  expect([go(1.2, 90).length, existsSync(mark)]).toEqual([1, false]);
  expect(['sea', 'land'].map((n) => existsSync(path.join(top, `trees/${n}/rust/target/live/deps`)))).toEqual([false, false]);
  // Nothing was cut off: three days, as ever.
  expect([go(1.3, 90), existsSync(mark)]).toEqual([[], false]);
});

test('one file written since, however deep, and the build stays', () => {
  build('sea/live');
  made('sea');
  utimesSync(path.join(top, 'sea/live/incremental/world-1/a.o'), new Date(later(2)), new Date(later(2)));
  expect(builds(top, 3, later(4), () => true, none)).toEqual([]);
  expect(builds(top, 3, later(5.1), () => true, none)).toHaveLength(1);
});

test('a build is left alone while a job names it, its session has one that names none, or a program runs from it', () => {
  const [at, all] = ['F:\\b\\sea\\live', 'F:\\b'];
  const why = (t, open = []) => used(at, all, [t], open);
  expect(why({ who: 'land', targets: ['f:/b/sea'] })).toMatch(/a job builds/);
  expect(why({ who: 'land', targets: ['/f/b/sea/live/'] .map((t) => t.replace(/\/$/, '')) })).toMatch(/a job builds/);
  expect([why({ who: 'land', targets: ['f:/b/seaside'] }), why({ who: 'sea', targets: ['f:/b/other'] })]).toEqual([undefined, undefined]);
  expect([why({ who: 'sea' }), why({ who: 'land', what: 'bash F:/b/sea/run.sh' }), why({ who: 'land', what: 'node a.mjs --out=F:\\b\\sea' })].every((w) => /its session/.test(w))).toBe(true);
  expect(why({ who: 'land', what: 'bash F:/b/seaside/run.sh' })).toBeUndefined();
  expect([why({ who: 'land' }, ['F:\\b\\sea\\live\\desk.exe']), why({ who: 'land' }, ['F:\\b\\sea\\live-2\\desk.exe'])]).toEqual(['a program runs from it', undefined]);
});

test('with the jobs or the programs not known, no build goes; and it is said why an old one stays', () => {
  build('sea/live');
  made('sea');
  const said = [];
  const go = (about) => builds(top, 3, later(4), () => true, { ...none, ...about, says: (at, why) => said.push(why) });
  expect([go({ jobs: () => undefined }), go({ programs: () => undefined }), go({ jobs: () => [{ who: 'sea' }] })]).toEqual([[], [], []]);
  expect(said).toEqual(['what runs is not known', 'what runs is not known', 'its session has a job']);
});

test('a file of two names is weighed once, a link not at all', () => {
  put('a/one', 100);
  put('b/far', 1000);
  symlinkSync(path.join(top, 'b'), path.join(top, 'a/link'), 'junction');
  expect(weigh(path.join(top, 'a'))).toMatchObject({ old: true, size: 100 });
  expect(weigh(path.join(top, 'a'), now - DAY).old).toBe(false);
});

test('only the names our own tests and scripts give are theirs', () => {
  const yes = ['rust-tests-log-aB3dEf', 'stargate-page-x9Yz12', 'frames-test-1964-clicks', 'ascended heard 30264', 'ascended-ride-12.wav', 'stargate-driven-at-once-77', 'overview-early-4312', 'overview-still-owner-9', 'stargate-cleared-12-rust-tests-aB3dEf', 'caches-tests-0a1b2c3d'];
  const no = ['claude', 'share-aB3dEf', 'laptop-aB3dEf', 'rust-tests-', 'rust-tests-things', 'my-rust-tests-aB3dEf', 'rust-tests-aB3dEf.zip', 'stargate-galaxy-removed-12.exe', 'stargate-launcher-0a.lock', 'Stargate', 'ascended-tests', 'overview-report-2025',
    'overview-held', 'tmpaB3dEf', 'stargate-cleared-12-share-aB3dEf', 'msedge_url_fetcher_1_2', 'today.jsonl'];
  expect([yes.filter((n) => !ours(n)), no.filter(ours)]).toEqual([[], []]);
});

test('what a test left goes once nobody wrote in it for so long; the sessions\' own work never', () => {
  put('t/rust-tests-aB3dEf/deep/a', 100);
  mkdirSync(path.join(top, 't/turn-renew-aB3dEf'));
  put('t/claude/rust-tests-aB3dEf/a');
  put('t/other/a');
  put('far/a');
  symlinkSync(path.join(top, 'far'), path.join(top, 't/rust-tests-Zz3dEf'), 'junction');
  const go = (dir, days) => leftovers(path.join(top, dir), 2, later(days), (f) => away(f.at)).map((f) => path.basename(f.at));
  expect([go('t', 1.9), go('t/claude', 9)]).toEqual([[], []]);
  expect(go('t', 2.1)).toEqual(['rust-tests-aB3dEf', 'turn-renew-aB3dEf']);
  expect([readdirSync(path.join(top, 't')).sort(), existsSync(path.join(top, 'far/a'))]).toEqual([['claude', 'other', 'rust-tests-Zz3dEf'], true]);
});

test.skipIf(process.platform !== 'win32')('a folder with a file open in it stays whole', () => {
  // (As another program opens one, which lets nobody delete it meanwhile: node's own way lets them.)
  const file = put('t/rust-tests-aB3dEf/a');
  put('t/rust-tests-aB3dEf/b');
  const held = `$f = [IO.File]::Open('${file}', 'Open', 'Read', 'None'); node -e "import('${new URL('./turnSweep.mjs', import.meta.url).href}').then((m) => console.log(m.away(process.argv[1])))" '${path.dirname(file)}'; $f.Close()`;
  expect(spawnSync('powershell.exe', ['-NoProfile', '-Command', held], { encoding: 'utf8', windowsHide: true }).stdout.trim()).toBe('false');
  expect(readdirSync(path.dirname(file))).toEqual(['a', 'b']);
  expect(away(path.dirname(file))).toBe(true);
});

test('once an hour, for one alone of all that ask at once', () => {
  expect([due(top, now), due(top, now), due(top, now + 0.9 * HOUR), due(top, now + 1.1 * HOUR), due(top, now + 1.2 * HOUR)]).toEqual([true, false, false, true, false]);
  // Another read the same mark, and has asked first.
  const asked = path.join(top, `swept-after-${now + 1.1 * HOUR}`);
  writeFileSync(asked, '');
  utimesSync(asked, new Date(now + 2.1 * HOUR), new Date(now + 2.1 * HOUR));
  expect(due(top, now + 2.2 * HOUR)).toBe(false);
  // It fell before it wrote the mark: put right, for the next one.
  expect([due(top, now + 4 * HOUR), due(top, now + 4 * HOUR), due(top, now + 4 * HOUR)]).toEqual([false, true, false]);
  expect(readdirSync(top).filter((f) => f.startsWith('swept-after-'))).toHaveLength(1);
});

test('many programs that ask at the same moment: one sweeps', async () => {
  const code = `import(${JSON.stringify(new URL('./turnSweep.mjs', import.meta.url).href)}).then((m) => { while (Date.now() < ${Date.now() + 2500}); console.log(m.due(${JSON.stringify(top)}, Date.now())); })`;
  const said = await Promise.all(Array.from({ length: 6 }, () => new Promise((done) => {
    const c = spawn(process.execPath, ['-e', code], { windowsHide: true });
    let out = '';
    c.stdout.on('data', (d) => (out += d));
    c.on('close', () => done(out.trim()));
  })));
  expect(said.sort()).toEqual(['false', 'false', 'false', 'false', 'false', 'true']);
});

test('turns of a trial sweep nothing but what the trial names; a timing and the owner\'s game never do', () => {
  expect(roots('F:/b/turns', { STARGATE_TURNS: 'x' })).toBeUndefined();
  expect(roots('F:/b/turns', { STARGATE_TURNS: 'x', STARGATE_SWEEP: top })).toEqual({ cache: path.join(top, 'cache'), builds: path.join(top, 'builds'), trees: path.join(top, 'trees'), leftovers: path.join(top, 'temp') });
  expect(roots('F:/b/turns', { LOCALAPPDATA: 'C:/l' })).toMatchObject({ cache: path.join('C:/l', 'NVIDIA', 'DXCache'), builds: 'F:/b', trees: path.join(path.dirname(import.meta.dirname).split(path.join(path.sep, '.claude', 'worktrees', path.sep))[0], '.claude', 'worktrees') });
  const was = { ...process.env };
  try {
    process.env.STARGATE_TURNS = top;
    delete process.env.STARGATE_SWEEP;
    expect(sweeps({}, top)).toBe(false);
    process.env.STARGATE_SWEEP = top;
    expect([sweeps({ timing: true }, top), sweeps({ play: true }, top), existsSync(path.join(top, 'swept.json'))]).toEqual([false, false, false]);
    expect(sweeps({}, path.join(top, 'none'))).toBe(false);
  } finally {
    for (const k of ['STARGATE_TURNS', 'STARGATE_SWEEP']) was[k] === undefined ? delete process.env[k] : (process.env[k] = was[k]);
  }
});

test('one kind that fails says nothing of the next; what went is told in a line, nothing in none', () => {
  put('temp/rust-tests-aB3dEf/a', 100);
  writeFileSync(path.join(top, 'cache'), 'not a folder');
  const at = roots(top, { STARGATE_SWEEP: top });
  const gone = sweep(at, top, later(3), () => true, none);
  expect(line(gone, at, 5, 7)).toEqual({ at: 5, took: 7, freed: { cache: 0, builds: 0, trees: 0, leftovers: 100 }, many: { cache: 0, builds: 0, trees: 0, leftovers: 1 }, builds: [], trees: [] });
  expect(line({ cache: [], builds: [], trees: [], leftovers: [] }, at, 5, 7)).toBeUndefined();
});

test('a job cut short in the middle of its ticket makes the jobs unknown', () => {
  put('1.steps');
  writeFileSync(path.join(top, '1.ticket'), '{"who":"sea"}');
  expect(jobs(top)).toEqual([{ who: 'sea' }]);
  writeFileSync(path.join(top, '2.ticket'), '{"who":');
  expect(jobs(top)).toBeUndefined();
});

test.skipIf(process.platform !== 'win32')('a job of the turns starts it, in a program of its own, on the trial\'s own folders', async () => {
  const turns = path.join(top, 'turns');
  mkdirSync(turns);
  build('builds/sea/live');
  build('builds/land/live');
  for (const n of ['sea', 'land']) made(`builds/${n}`);
  put('temp/rust-tests-aB3dEf/a', 100);
  put('temp/mine/a');
  // (Born long ago as well, which only Windows' own tools can say of a file.)
  const old = `Get-ChildItem -LiteralPath '${top}' -Recurse -File -Force | ForEach-Object { $_.CreationTime = $_.LastWriteTime = (Get-Date).AddDays(-20) }`;
  spawnSync('powershell.exe', ['-NoProfile', '-Command', old], { windowsHide: true });
  const env = { ...process.env, STARGATE_TURNS: turns, STARGATE_SWEEP: top };
  // First what it would take: told, and nothing goes. A job in line builds in one of the two.
  writeFileSync(path.join(turns, '1.ticket'), JSON.stringify({ id: '1', who: 'x', pid: process.pid, asked: now, targets: [path.join(top, 'builds/land')] }));
  const list = spawnSync(process.execPath, [path.join(import.meta.dirname, 'turnSweep.mjs'), '--list'], { env, encoding: 'utf8', windowsHide: true }).stdout;
  for (const words of ['cache: 0 to go', 'builds: 1 to go', 'sea\\live: built last 20.0 days ago, 3 stay', 'land\\live: old, but left alone, a job builds there', 'leftovers: 1 to go', 'nothing was deleted']) expect(list).toContain(words);
  const there = () => [existsSync(path.join(top, 'builds/sea/live/deps')), existsSync(path.join(top, 'temp/rust-tests-aB3dEf'))];
  expect(there()).toEqual([true, true]);
  // Nor beside a timing that began meanwhile.
  writeFileSync(path.join(turns, '2.ticket'), JSON.stringify({ id: '2', who: 'y', timing: true, started: now }));
  spawnSync(process.execPath, [path.join(import.meta.dirname, 'turnSweep.mjs'), `--go=${turns}`], { env, windowsHide: true });
  expect([there(), existsSync(path.join(turns, 'swept.jsonl'))]).toEqual([[true, true], false]);
  rmSync(path.join(turns, '2.ticket'));
  // (By another session than the build's: one's own old build stays while it has a job, and this one may still run as it is looked at.)
  const turn = spawnSync(process.execPath, [path.join(import.meta.dirname, 'turn.mjs'), '--who=hill', '--kind=tests', '--for=a trial, one minute', '--', process.execPath, '-e', ''], { env, encoding: 'utf8', windowsHide: true });
  expect(turn.status).toBe(0);
  const said = path.join(turns, 'swept.jsonl');
  await vi.waitUntil(() => existsSync(said), { timeout: 20_000, interval: 100 });
  expect(JSON.parse(readFileSync(said, 'utf8'))).toMatchObject({ freed: { cache: 0, builds: 50, leftovers: 100 }, many: { builds: 1, leftovers: 1 }, builds: ['sea/live'] });
  expect([readdirSync(path.join(top, 'builds/sea/live')).sort(), existsSync(path.join(top, 'builds/land/live/deps/libworld.rlib')), readdirSync(path.join(top, 'temp'))]).toEqual([['.cargo-lock', 'before.exe', 'seen.png', 'worlds'], true, ['mine']]);
  // The next job, within the hour, sweeps no more.
  expect(due(turns, Date.now())).toBe(false);
  // (A turn is a second or two, and one of twenty was seen on a full computer.)
}, 120_000);
