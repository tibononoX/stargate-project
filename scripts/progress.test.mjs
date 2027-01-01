import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { MOST, PICTURE, checked, friendsPage } from '../server/src/friends.ts';
import { address, cards, list, named, send, setUp } from './progress.mjs';

vi.setConfig({ testTimeout: 60_000 });
const ffmpeg = spawnSync('ffmpeg', ['-version'], { windowsHide: true }).status === 0;
let at;
let server;
let url;
let key;
beforeEach(async () => {
  at = mkdtempSync(path.join(os.tmpdir(), 'friends-'));
  mkdirSync(path.join(at, 'mine'));
  const hash = setUp(path.join(at, 'mine'), 'http://127.0.0.1:1');
  server = createServer(friendsPage({ dir: path.join(at, 'theirs'), key: hash }));
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  url = `http://127.0.0.1:${server.address().port}`;
  expect(setUp(path.join(at, 'mine'), url)).toBe(hash);
  key = JSON.parse(readFileSync(path.join(at, 'mine', 'site.json'), 'utf8')).key;
});
afterEach(async () => {
  server.closeAllConnections();
  await new Promise((r) => server.close(r));
  rmSync(at, { recursive: true, force: true });
});

const webp = Buffer.concat([Buffer.from('RIFF\0\0\0\0WEBP'), Buffer.alloc(20)]);
const asks = (method, what, body, by = key) => fetch(`${url}/in/${what}`, { method, body, headers: { Authorization: `Bearer ${by}` } });
const card = (more = {}) => ({ id: 'a1', at: 5, area: 'The land', names: ['Clear ice'], says: '', live: false, pictures: [], ...more });
const put = (cards) => asks('PUT', 'list', JSON.stringify({ list: { live: null, areas: ['The land'], cards } }));

test('whoever has its address sees the page, and nothing else of what is kept', async () => {
  expect([(await fetch(`${url}/`)).status, (await fetch(`${url}/list.json`)).status]).toEqual([200, 404]);
  expect((await put([card()])).status).toBe(200);
  const page = await fetch(`${url}/`);
  expect([page.status, (await page.text()).includes('/progress/page.js')]).toEqual([200, true]);
  for (const [k, words] of [['x-robots-tag', 'noindex'], ['referrer-policy', 'no-referrer'], ['content-security-policy', "default-src 'none'"], ['cache-control', 'private']]) expect(page.headers.get(k)).toContain(words);
  expect((await (await fetch(`${url}/list.json`)).json()).cards).toEqual([card()]);
  for (const wrong of ['in/list', 'in/have', 'in', 'pictures/a-s.webp', '../link.txt', '%2e%2e/list.txt', '..%2flink.txt', 'p/..%2f..%2flink.txt', 'p/none.webp', 'friends.ts']) {
    const r = await fetch(`${url}/${wrong}`);
    expect([wrong, r.status, await r.text()]).toEqual([wrong, 404, 'not found']);
    expect(r.headers.get('x-robots-tag')).toContain('noindex');
  }
  expect((await fetch(`${url}/list.json`, { method: 'POST' })).status).toBe(405);
});

test('a link of its first day, with a code, leads to it still, and a page open under one goes on', async () => {
  await put([card()]);
  const code = 'aB3-'.repeat(8);
  for (const old of [code, `${code}/`]) {
    const r = await fetch(`${url}/${old}`);
    expect([r.status, r.url]).toEqual([200, `${url}/`]);
  }
  expect((await (await fetch(`${url}/${code}/list.json`)).json()).cards).toEqual([card()]);
  expect((await fetch(`${url}/${code}/in/have`)).status).toBe(404);
});

test('nothing is taken without the key, nor what is no picture or no list', async () => {
  expect([(await asks('GET', 'have', undefined, 'x')).status, (await asks('PUT', 'pictures/a-s.webp', webp, 'y')).status, (await fetch(`${url}/in/have`)).status]).toEqual([404, 404, 404]);
  expect((await asks('PUT', 'pictures/a-s.webp', webp)).status).toBe(200);
  for (const [name, bytes, code] of [['a.jpg', webp, 400], ['..%2fa.webp', webp, 400], ['a-l.webp', 'an <svg>, not a picture', 400], ['a-l.webp', Buffer.alloc(MOST.picture + 1), 413]]) expect([name, (await asks('PUT', `pictures/${name}`, bytes)).status]).toEqual([name, code]);
  const shown = card({ pictures: [{ small: 'a-s.webp', large: 'a-l.webp', size: [16, 9] }] });
  expect((await put([shown])).status, 'one of its pictures is not there').toBe(400);
  expect((await asks('PUT', 'list', 'no JSON')).status).toBe(400);
  const has = () => true;
  for (const wrong of [{ says: 5 }, { names: ['x'.repeat(201)] }, { pictures: [{ small: '../a.webp', large: 'a-l.webp', size: [1, 1] }] }, { at: 'now' }, { live: 'yes' }, { version: 2 }]) expect(checked({ live: null, areas: [], cards: [card(wrong)] }, has)).toBe(false);
  for (const [live, is] of [[null, true], [{ at: 5, next: false }, true], [{ at: 5, next: false, all: [{ version: '0.2.0', at: 5 }] }, true], [{ at: 5, next: false, all: [{ version: '0.2.0' }] }, false], [{ at: '5', next: false }, false], [undefined, false]]) expect(checked({ live, areas: [], cards: [card()] }, has)).toBe(is);
  // What no card shows any more is gone.
  await asks('PUT', 'pictures/a-l.webp', webp);
  expect(await (await put([shown])).json()).toEqual({ cards: 1, gone: 0 });
  const p = await fetch(`${url}/p/a-s.webp`);
  expect([p.status, p.headers.get('content-type')]).toEqual([200, 'image/webp']);
  expect(await (await put([card()])).json()).toEqual({ cards: 1, gone: 2 });
  expect(readdirSync(path.join(at, 'theirs', 'pictures'))).toEqual([]);
});

test('what is not theirs, or hidden, or unnamed is left out; what is too old to be told is kept', () => {
  const c = (id, when, more = {}) => ({ id, at: when, area: null, names: [`N ${id}`], named: true, says: '', pictures: [], ...more });
  const told = { since: 10, areas: ['The land', 'The sky', 'Ready to play'], hidden: ['h', 'old2'], cards: [c('a', 30, { area: 'Ready to play', says: 'Own words.' }), c('h', 29), c('b', 28, { named: false }), c('n', 27), c('m', 26, { named: false })] };
  const before = [c('old1', 9, { area: 'The land' }), c('old2', 8), c('gone', 11)];
  const said = { a: { says: 'By hand.' }, n: false, m: { names: ['Given'], says: 'Its own.' } };
  const all = cards(told, before, said);
  expect(all.map((x) => [x.id, x.names[0], x.says])).toEqual([['a', 'N a', 'By hand.'], ['m', 'Given', 'Its own.'], ['old1', 'N old1', '']]);
  const l = list(all, told.areas, new Set());
  expect([l.areas, l.cards[0].area], "the plans' own name of a part says nothing to them").toEqual([['The land', 'Smoother to play'], 'Smoother to play']);
  expect(JSON.stringify(l), 'no commit is named').not.toContain('"old1"');
  // What is live: each card's own word; those too old to be told go by the release told of them before, one gone back from no more, else by when the newest of each came in.
  const live = { at: 40, next: true, all: [{ version: 'a0.2.0', at: 40, till: 9 }, { version: 'a0.1.0', at: 20, till: 7 }] };
  const old = [...before, c('old3', 9.5), c('old4', 5), c('old5', 4, { version: '0.2.0' }), c('old6', 3, { version: '0.3.0' })];
  const some = cards({ ...told, live, cards: [c('a', 30), c('n2', 10, { live: true, version: 'a0.2.0' })] }, old, {});
  expect(some.map((x) => [x.id, x.live, x.version])).toEqual([['a', false, ''], ['n2', true, 'a0.2.0'], ['old3', false, ''], ['old1', true, 'a0.2.0'], ['old4', true, 'a0.1.0'], ['old5', true, 'a0.2.0'], ['old6', true, 'a0.1.0']]);
  const sent = list(some, told.areas, new Set(), live);
  expect([sent.live, sent.cards[1].version, l.live]).toEqual([{ at: 40, next: true, all: [{ version: 'a0.2.0', at: 40 }, { version: 'a0.1.0', at: 20 }] }, 'a0.2.0', null]);
  const former = { at: 40, till: 9, next: false };
  expect([cards({ ...told, live: former, cards: [] }, [...before, c('old3', 9.5)], {}).map((x) => x.live), list([], [], new Set(), former).live]).toEqual([[false, true], { at: 40, next: false }]);
  for (const n of Object.values(named('F:\\x\\5280527e2064ec63-1.JPG'))) expect(n).toMatch(PICTURE);
  expect(() => address('http://friends.example')).toThrow();
  expect(address('https://friends.example/progress/')).toBe('https://friends.example/progress');
});

test.skipIf(!ffmpeg)('for real: pictures made small and sent once, nothing private with them, and taken back once hidden', async () => {
  const mine = path.join(at, 'mine');
  const jpg = path.join(at, 'abc-1.jpg');
  spawnSync('ffmpeg', ['-v', 'error', '-f', 'lavfi', '-i', 'testsrc2=size=2000x1000', '-frames:v', '1', '-metadata', 'comment=PRIVATE', jpg]);
  const one = (id, more = {}) => ({ id, at: 50, area: 'The land', names: ['Clear ice'], named: true, says: '', pictures: [{ file: jpg, size: [2000, 1000] }], ...more });
  const tell = (cards, hidden = []) => writeFileSync(path.join(mine, 'cards.json'), JSON.stringify({ since: 1, areas: ['The land'], hidden, cards }));
  tell([one('a', { pictures: [{ file: jpg, size: [2000, 1000] }, { file: path.join(at, 'gone.jpg'), size: [1, 1] }] })]);
  const did = await send(mine);
  expect([did.cards, did.pictures, did.wrong]).toEqual([1, 1, ['gone.jpg: gone']]);
  const seen = await (await fetch(`${url}/list.json`)).json();
  expect(seen.cards[0].pictures).toEqual([{ small: 'abc-1-s.webp', large: 'abc-1-l.webp', size: [2000, 1000] }]);
  const wide = (n) => Number(spawnSync('ffprobe', ['-v', 'error', '-show_entries', 'stream=width', '-of', 'csv=p=0', path.join(at, 'theirs', 'pictures', n)], { encoding: 'utf8' }).stdout.trim().split(',')[0]);
  expect(['abc-1-s.webp', 'abc-1-l.webp'].map(wide)).toEqual([640, 1600]);
  expect(readFileSync(path.join(at, 'theirs', 'pictures', 'abc-1-l.webp')).includes('PRIVATE')).toBe(false);
  expect((await send(mine)).pictures, 'sent once').toBe(0);
  tell([], ['a']);
  await send(mine);
  expect([readdirSync(path.join(at, 'theirs', 'pictures')), (await (await fetch(`${url}/list.json`)).json()).cards]).toEqual([[], []]);
  expect(existsSync(path.join(mine, 'sent.json'))).toBe(true);
  expect(createHash('sha256').update(key).digest('hex')).toHaveLength(64);
});
