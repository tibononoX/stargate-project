import { createPrivateKey, randomBytes } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { gunzipSync } from 'node:zlib';
import express from 'express';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { errorHandler } from '../server/src/http.ts';
import { publicKey, releases } from '../server/src/releases.ts';
import { back, codes, halfOf, kind, log, news, pack, send, setUp, shows, there, worded } from './release.mjs';

let at;
let dir;
let key;
let server;
let url;
/** What becomes of a file sent, before the site has it: let through, unless a test says otherwise. */
let on;
beforeEach(async () => {
  at = mkdtempSync(path.join(os.tmpdir(), 'release-test-'));
  dir = path.join(at, 'mine');
  const pub = path.join(at, 'releases.pub');
  setUp(dir, 'http://127.0.0.1:1', pub);
  key = createPrivateKey(readFileSync(path.join(dir, 'key.pem')));
  on = (_req, _res, next) => next();
  const site = express();
  site.put('/galaxy/in/files/:sum', (...a) => on(...a));
  const line = (branch, folder) => releases({ dir: path.join(at, folder), key: publicKey(readFileSync(pub, 'utf8')), now: () => new Date(), room: () => 2 ** 40, branch }).router;
  site.use('/galaxy/dev', line('dev', 'theirs-dev'));
  site.use('/galaxy', line('live', 'theirs'));
  site.use(errorHandler);
  await new Promise((r) => (server = site.listen(0, '127.0.0.1', r)));
  url = `http://127.0.0.1:${server.address().port}`;
});
afterEach(async () => {
  server.closeAllConnections();
  await new Promise((r) => server.close(r));
  rmSync(at, { recursive: true, force: true });
});

/** A build of that commit, packed as `make` does once both are built. */
async function made(commit, version = 'a0.1.0', branch = 'live') {
  const [page, game] = [path.join(at, 'page'), path.join(at, 'game')];
  for (const d of [page, game]) mkdirSync(path.join(d, 'sounds'), { recursive: true });
  writeFileSync(path.join(page, 'index.html'), `<meta name="version" content="">${'<script src="/assets/tools/galaxy/page.js"></script>'.repeat(20)}`);
  writeFileSync(path.join(page, 'site_bg.wasm'), `the game of ${commit} `.repeat(500));
  writeFileSync(path.join(game, 'Stargate Galaxy.exe'), `MZ ${commit} `.repeat(500));
  for (const d of [page, game]) writeFileSync(path.join(d, 'sounds', 'a.mp3'), 'a sound '.repeat(50));
  await pack(dir, { branch, version, commit }, { page, game });
}
const [A, B] = ['a'.repeat(40), 'b'.repeat(40)];

test('what is made is sent whole, once, and is what the page and the launcher get', async () => {
  expect(await there(url, key)).toEqual({ number: 0, kept: [] });
  await made(A);
  const changes = [{ version: 'a0.1.0', at: 5, news: [{ kind: 'new', name: 'Clear ice', says: 'Ice is clear.' }] }];
  const did = await send(dir, url, [{ name: 'Clear ice', says: 'Ice is clear.' }], 1, changes);
  expect([did.number, did.version, did.files, did.kept]).toEqual([1, 'a0.1.0', 5, [1]]); // (the sound, in both, once)
  const { release } = await (await fetch(`${url}/galaxy/now.json`)).json();
  const { commit, news: told, parts, log: kept } = JSON.parse(release.text);
  expect(kept).toEqual(changes);
  expect([commit, told, parts.page[0].packed.how]).toEqual([A, [{ name: 'Clear ice', says: 'Ice is clear.' }], 'none']);
  expect([...parts.page, ...parts.game].map((f) => [f.path, f.packed.how])).toEqual([['index.html', 'none'], ['site_bg.wasm', 'br'], ['sounds/a.mp3', 'none'], ['Stargate Galaxy.exe', 'gzip'], ['sounds/a.mp3', 'none'], ['version.txt', 'none']]);
  expect(readFileSync(path.join(at, 'page', 'index.html'), 'utf8')).toContain('<meta name="version" content="a0.1.0">');
  expect(readFileSync(path.join(at, 'game', 'version.txt'), 'utf8')).toBe('a0.1.0');
  expect(await (await fetch(`${url}/galaxy/r/1/site_bg.wasm`)).text()).toBe(readFileSync(path.join(at, 'page', 'site_bg.wasm'), 'utf8'));
  const exe = Buffer.from(await (await fetch(`${url}/galaxy/files/${parts.game[0].packed.sum}`)).arrayBuffer());
  expect(gunzipSync(exe)).toEqual(readFileSync(path.join(at, 'game', 'Stargate Galaxy.exe')));
  await expect(send(dir, url)).rejects.toThrow('has it already: release 1');
});

test("the shaders' code is counted wherever it lies, and nothing else is", () => {
  const all = path.join(at, 'player', 'cache', 'dxil');
  expect(codes(all)).toEqual({ files: 0, bytes: 0 });
  mkdirSync(all, { recursive: true });
  for (const [name, text] of [['00ab.dxil', 'code'], ['00cd.dxil', 'longer code'], ['00ab.hlsl', 'its text']]) writeFileSync(path.join(all, name), text);
  expect(codes(path.join(at, 'player'))).toEqual({ files: 2, bytes: 15 });
});

test('the next one sends what changed alone; one order goes back, and the next after that is above all there were', async () => {
  await made(A);
  await send(dir, url);
  await expect(back(dir, url)).rejects.toThrow('none before');
  await made(B);
  expect((await send(dir, url)).files).toBe(2);
  expect((await back(dir, url)).number).toBe(1);
  expect((await there(url, key)).commit).toBe(A);
  await made('c'.repeat(40));
  expect(await send(dir, url)).toMatchObject({ number: 3, kept: [3, 1] });
  expect((await back(dir, url)).number).toBe(1);
  await made('d'.repeat(40));
  expect(await send(dir, url)).toMatchObject({ number: 4 });
});

test('a dev one goes beside the friends\', which stays as it is; each goes back alone', async () => {
  await made(A);
  await send(dir, url);
  await made(B, 'a0.2.0-dev', 'dev');
  expect(await send(dir, url)).toMatchObject({ branch: 'dev', number: 1, version: 'a0.2.0-dev', files: 5 });
  await made('c'.repeat(40), 'a0.2.0-dev', 'dev');
  expect(await send(dir, url)).toMatchObject({ number: 2, kept: [2, 1] });
  expect((await back(dir, url, 'dev')).commit).toBe(B);
  expect(await there(url, key)).toMatchObject({ commit: A, version: 'a0.1.0', kept: [1] });
  await expect(back(dir, url)).rejects.toThrow('none before');
});

test('a number let go by the site is not taken again', async () => {
  // (Its two kept are 1 and none above, its last 1: a site that says so is asked with the next.)
  await made(A);
  await send(dir, url);
  const fetched = globalThis.fetch;
  globalThis.fetch = async (to, o) => {
    const r = await fetched(to, o);
    return String(to).endsWith('now.json') ? new Response(JSON.stringify({ ...(await r.json()), kept: [0] })) : r;
  };
  try {
    await made(B);
    expect((await send(dir, url)).number).toBe(2);
  } finally {
    globalThis.fetch = fetched;
  }
});

test('a file cut on the way is sent again; a site that always cuts is given up, and nothing changes there', async () => {
  await made(A);
  let cuts = 2;
  on = (req, _res, next) => (cuts-- > 0 ? void req.socket.destroy() : next());
  expect(await send(dir, url, null, 1)).toMatchObject({ number: 1, files: 5 });
  await made(B);
  on = (req) => void req.socket.destroy();
  await expect(send(dir, url, null, 1)).rejects.toThrow();
  expect((await there(url, key)).commit).toBe(A);
});

test('the key is made once: asked again, the same; a site of another key, or that takes none, is told so', async () => {
  const before = readFileSync(path.join(dir, 'key.pem'), 'utf8');
  setUp(dir, 'https://a.site/', path.join(at, 'again.pub'));
  expect([readFileSync(path.join(dir, 'key.pem'), 'utf8'), readFileSync(path.join(at, 'again.pub'), 'utf8')]).toEqual([before, readFileSync(path.join(at, 'releases.pub'), 'utf8')]);
  expect(readFileSync(path.join(at, 'again.pub'), 'utf8').trim()).toBe(halfOf(key));
  expect(() => setUp(dir, 'http://a.site/', path.join(at, 'again.pub'))).toThrow('https');
  await made(A);
  const other = path.join(at, 'other');
  setUp(other, url, path.join(at, 'other.pub'));
  mkdirSync(path.join(other, 'made'));
  writeFileSync(path.join(other, 'made', 'made.json'), readFileSync(path.join(dir, 'made', 'made.json')));
  await expect(send(other, url)).rejects.toThrow('Not signed');
  await expect(there(`${url}/elsewhere`, key)).rejects.toThrow('takes no releases');
  expect(readdirSync(path.join(at, 'theirs', 'files'))).toEqual([]);
});

test('what is new is what came in since the release the site has; at the first, the last few things', () => {
  const cards = [{ id: 'bbbbbbbbb', names: ['Old river bends', 'Pools'], says: 'Slow rivers.' }, { id: 'aaaaaaaaa', names: ['Clear ice'], says: '' }, { id: 'ccccccccc', names: ['To come'], says: '' }];
  expect(news(cards, new Set(['bbbbbbbbb']))).toEqual([{ name: 'Old river bends, Pools', says: 'Slow rivers.' }]);
  expect(news(cards, null, new Set(['bbbbbbbbb', 'aaaaaaaaa'])).map((n) => n.name)).toEqual(['Old river bends, Pools', 'Clear ice']);
});

test('the changelog has each version, the newest first, what is new before what is smoother and what is mended; a mend on live by its own words', () => {
  const cards = [
    { id: 'ddddddddd1', names: ['Cliffs in snow'], says: 'Snowy cliffs no longer have white slabs.' },
    { id: 'ccccccccc', names: ['Lighter woods in flight'], says: '' },
    { id: 'bbbbbbbbb', names: ['Sand beaches'], says: 'Many coasts are real beaches now.' },
    ...Array.from({ length: 40 }, (_, k) => ({ id: `a${String(k).padStart(8, '0')}`, names: [`First ${k}`], says: '' })),
  ];
  const first = new Set(cards.slice(3).map((c) => c.id));
  const versions = [
    { version: 'a0.2.1', at: 3, has: new Set(['eeeeeeeee']), own: [{ names: ['Surer first loading'], says: 'It no longer stops the game.' }] },
    { version: 'a0.2.0', at: 2, has: new Set(['bbbbbbbbb', 'ccccccccc', 'ddddddddd']) },
    { version: 'a0.1.0', at: 1, has: first },
  ];
  const all = log(cards, versions);
  expect(all.map((v) => [v.version, v.at, v.news.length])).toEqual([['a0.2.1', 3, 1], ['a0.2.0', 2, 3], ['a0.1.0', 1, 30]]);
  expect(all[1].news.map((n) => [n.kind, n.name])).toEqual([['new', 'Sand beaches'], ['smoother', 'Lighter woods in flight'], ['fixed', 'Cliffs in snow']]);
  expect(all[0].news).toEqual([{ kind: 'fixed', name: 'Surer first loading', says: 'It no longer stops the game.' }]);
  expect(kind({ names: ['Three free cameras'], says: 'It speeds up and slows down like a ship.' })).toBe('smoother');
});

test('the changelog takes what is written by hand for it: left out, in other words, in several entries, or of a commit no card tells of', () => {
  const card = (id, name) => ({ id, names: [name], says: 'So.' });
  const all = worded([card('aaaaaaaaa1', 'A'), card('bbbbbbbbb', 'B'), card('ccccccccc', 'C')], {
    aaaaaaaaa: false,
    bbbbbbbbb: [{ kind: 'new', names: ['B1'], says: 'No longer.' }, { names: ['B2'], says: 'Faster.' }],
    ddddddddd: { names: ['3D clouds'], says: 'Thick.' },
  });
  expect(all.map((c) => c.names[0])).toEqual(['3D clouds', 'B1', 'B2', 'C']);
  const came = new Set(['aaaaaaaaa', 'bbbbbbbbb', 'ddddddddd']);
  expect(log(all, [{ version: 'a0.2.0', at: 2, has: came }, { version: 'a0.1.0', at: 1, has: new Set() }])[0].news.map((n) => [n.kind, n.name])).toEqual([['new', '3D clouds'], ['new', 'B1'], ['smoother', 'B2']]);
});

test('a picture of one colour is a game that drew nothing', () => {
  expect(shows(Buffer.alloc(1280 * 720 * 4))).toBe(false);
  expect(shows(randomBytes(1280 * 720 * 4))).toBe(true);
});
