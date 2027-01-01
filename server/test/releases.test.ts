import { generateKeyPairSync } from 'node:crypto';
import fs from 'node:fs';
import http from 'node:http';
import type { AddressInfo } from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { gunzipSync } from 'node:zlib';
import express from 'express';
import request from 'supertest';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { loadConfig } from '../src/config.js';
import { errorHandler } from '../src/http.js';
import { isPlain, KEPT, publicKey, releases } from '../src/releases.js';
import { testApp } from './helpers.js';
import { HTML, line, made, ours, pair, signed, sumOf } from './releaseMade.js';

let dir: string;
let room: number;
let clock: Date;
/** The site opened (again) on what is kept in `dir`. */
const site = () => {
  const app = express();
  app.use('/galaxy', releases({ dir, key: publicKey(line(ours.publicKey)), now: () => clock, room: () => room }).router);
  app.use(errorHandler);
  return app;
};
type App = ReturnType<typeof site>;
beforeEach(() => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'releases-'));
  room = 100 * 2 ** 30;
  clock = new Date('2026-12-30T12:00:00Z');
});
afterEach(() => fs.rmSync(dir, { recursive: true, force: true }));

const list = (app: App, what: unknown) => request(app).put('/galaxy/in/list').send(what as object);
const give = (app: App, ticket: string, name: string, bytes: Buffer) => request(app).put(`/galaxy/in/files/${name}`).set('Authorization', `Bearer ${ticket}`).set('Content-Type', 'application/octet-stream').send(bytes);
const now = (app: App, number: number, key = ours.privateKey) => {
  clock = new Date(clock.getTime() + 1000);
  return request(app).put('/galaxy/in/now').send(signed({ what: 'order', branch: 'live', now: number, at: clock.getTime() }, key));
};
async function sent(app: App, r: ReturnType<typeof made>) {
  const { body } = await list(app, signed(r.list));
  for (const s of body.lacks as string[]) expect((await give(app, body.ticket, s, r.blobs.get(s)!)).status).toBe(200);
  return body as { ticket: string; lacks: string[] };
}
async function out(app: App, number: number) {
  await sent(app, made(number));
  const res = await now(app, number);
  expect([res.status, res.body.now]).toEqual([200, number]);
}
const current = async (app: App) => {
  const { status, body } = await request(app).get('/galaxy/now.json');
  return status === 200 ? JSON.parse(body.release.text).number : null;
};
const blobs = () => fs.readdirSync(path.join(dir, 'files'));

describe('a release', () => {
  it('is given to nobody until it is whole and an order makes it the current one', async () => {
    const app = site();
    const r = made(1);
    const { body } = await list(app, signed(r.list));
    expect([...body.lacks].sort()).toEqual([...r.blobs.keys()].sort());
    const [first, ...rest] = body.lacks as string[];
    await give(app, body.ticket, first!, r.blobs.get(first!)!);
    const early = await now(app, 1);
    expect([early.status, early.body.error.code]).toEqual([409, 'not_whole']);
    for (const s of rest) await give(app, body.ticket, s, r.blobs.get(s)!);
    expect(await current(app)).toBeNull();
    for (const from of ['/galaxy/play', '/galaxy/r/1/page.js', `/galaxy/files/${first}`]) expect((await request(app).get(from)).status, from).toBe(404);
    expect((await now(app, 1)).body).toEqual({ now: 1, kept: [1] });
    expect(await current(app)).toBe(1);
  });

  it('gives the page its files at an address of their own, small for who can unpack them', async () => {
    const app = site();
    await out(app, 1);
    const page = await request(app).get('/galaxy/play?world=3000');
    expect([page.status, page.text, page.headers['cache-control']]).toEqual([200, HTML.replaceAll('/assets/tools/galaxy/', '/galaxy/r/1/'), 'no-cache']);
    const FILE = '/galaxy/r/1/site_bg.wasm';
    const small = await request(app).get(FILE).set('Accept-Encoding', 'gzip, br');
    expect([small.status, small.headers['content-encoding'], small.headers['content-type'], small.headers['vary']]).toEqual([200, 'br', 'application/wasm', 'Accept-Encoding']);
    expect(small.headers['cache-control']).toContain('immutable');
    const whole = await request(app).get(FILE).set('Accept-Encoding', 'gzip').buffer(true).parse(bytes as never);
    expect([whole.headers['content-encoding'], String(whole.body)]).toEqual([undefined, 'the game 1']);
    expect((await request(app).get('/galaxy/r/1/page.js')).headers['content-type']).toContain('javascript');
    expect((await request(app).get('/galaxy/r/1/sounds/list.json')).body).toEqual(['a']);
    for (const wrong of ['/galaxy/r/1/Stargate%20Galaxy.exe', '/galaxy/r/2/page.js', '/galaxy/r/1/..%2f..%2fstate.json', '/galaxy/files/..%2fstate.json', '/galaxy/state.json']) expect((await request(app).get(wrong)).status, wrong).toBe(404);
  });

  it('gives the launcher what was signed as it was, and its files, from where a download was cut', async () => {
    const app = site();
    await out(app, 1);
    const { body, headers } = await request(app).get('/galaxy/now.json');
    expect([body.release, headers['cache-control'], headers['x-robots-tag']]).toEqual([signedText(body.release.text, made(1).list), 'no-cache', 'noindex, nofollow']);
    const exe = JSON.parse(body.release.text).parts.game[0];
    const all = await request(app).get(`/galaxy/files/${exe.packed.sum}`).buffer(true).parse(bytes as never);
    expect([all.headers['content-type'], sumOf(all.body), String(gunzipSync(all.body))]).toEqual(['application/octet-stream', exe.packed.sum, 'MZ 1']);
    const rest = await request(app).get(`/galaxy/files/${exe.packed.sum}`).set('Range', 'bytes=5-').buffer(true).parse(bytes as never);
    expect([rest.status, rest.body]).toEqual([206, all.body.subarray(5)]);
  });

  it('asks only for the files that are not there already', async () => {
    const app = site();
    await out(app, 1);
    const { lacks } = await sent(app, made(2));
    expect(lacks).toHaveLength(3); // (page.js, the game's two: neither the page's text nor the sounds)
  });
});

describe('what is refused', () => {
  it('whatever the key has not signed, changes nothing', async () => {
    const app = site();
    await out(app, 1);
    const other = pair().privateKey;
    const theirs = signed(made(2).list);
    for (const wrong of [signed(made(2).list, other), { ...theirs, text: theirs.text.replace('Clear ice', 'Dark ice!') }, { ...theirs, signature: '' }]) expect((await list(app, wrong)).status).toBe(403);
    expect((await now(app, 1, other)).status).toBe(403);
    // (A list is no order, an order no list.)
    expect((await request(app).put('/galaxy/in/now').send(theirs)).status).toBe(400);
    expect((await list(app, signed({ what: 'order', branch: 'live', now: 1, at: clock.getTime() }))).status).toBe(400);
    expect(await current(app)).toBe(1);
  });

  it('a file with no ticket, of another list, cut short, too long or changed: none of it is kept', async () => {
    const app = site();
    const r = made(1);
    const [name, whole] = [...r.blobs][2]!;
    expect((await give(app, 'x', name, whole)).status).toBe(403); // (nothing being sent)
    const { ticket } = (await list(app, signed(r.list))).body;
    expect((await give(app, 'x'.repeat(ticket.length), name, whole)).status).toBe(403);
    expect((await request(app).put(`/galaxy/in/files/${name}`).send('a')).status).toBe(403);
    expect((await give(app, ticket, 'b'.repeat(64), whole)).status).toBe(404);
    const changed = Buffer.from(whole);
    changed[0]! ^= 1;
    for (const wrong of [whole.subarray(1), Buffer.concat([whole, whole]), changed]) expect((await give(app, ticket, name, wrong)).body.error.code).toBe('not_it');
    expect(blobs()).toEqual([]);
    expect((await give(app, ticket, name, whole)).status).toBe(200);
    expect(blobs()).toEqual([name]);
  });

  it('a file whose sender leaves halfway: nothing of it stays, and it may be sent again', async () => {
    const app = site();
    const r = made(1);
    const { ticket } = (await list(app, signed(r.list))).body;
    const [name, whole] = [...r.blobs][2]!;
    const server = app.listen(0, '127.0.0.1');
    await new Promise((up) => server.once('listening', up));
    const put = http.request({ port: (server.address() as AddressInfo).port, host: '127.0.0.1', method: 'PUT', path: `/galaxy/in/files/${name}`, headers: { Authorization: `Bearer ${ticket}`, 'Content-Length': whole.length } });
    put.on('error', () => {});
    put.write(whole.subarray(0, 4));
    await expect.poll(() => blobs().length).toBe(1);
    put.destroy();
    await expect.poll(() => blobs().length).toBe(0);
    server.close();
    expect((await give(app, ticket, name, whole)).status).toBe(200);
  });

  it('a name that would be written elsewhere, or that Windows has not', async () => {
    for (const good of ['Stargate Galaxy.exe', 'compiler/dxil.dll', 'snippets/draw-36d5/src/apart.js']) expect(isPlain(good), good).toBe(true);
    for (const bad of ['', '/a', '../a', 'a/../b', 'a//b', 'a\\b', 'C:/a', 'a/', '.a', 'a.', 'a ', 'nul', 'a/COM1.txt', 'a:b', 'a\u0000']) expect(isPlain(bad), bad).toBe(false);
    const app = site();
    const { list: l } = made(1);
    const twice = [...l.parts.page, { ...l.parts.page[1]!, path: 'PAGE.js' }];
    const none = l.parts.page.filter((f) => f.path !== 'index.html');
    for (const page of [twice, none, [...l.parts.page, { ...l.parts.page[1]!, path: '../a' }]]) expect((await list(app, signed({ ...l, parts: { ...l.parts, page } }))).status).toBe(400);
  });

  it('a number not above the last, and one there is no room for', async () => {
    const app = site();
    await out(app, 3);
    const old = await list(app, signed(made(3).list));
    expect([old.status, old.body.error.message]).toEqual([409, 'The last release was 3']);
    room = 2 ** 30;
    expect((await list(app, signed(made(4).list))).status).toBe(507);
  });

  it('an order seen before, one ahead of time, one for a release that is not here', async () => {
    const app = site();
    await out(app, 1);
    const { body } = await request(app).get('/galaxy/now.json');
    await out(app, 2);
    expect((await request(app).put('/galaxy/in/now').send(body.order)).body.error.code).toBe('old_order');
    expect((await request(app).put('/galaxy/in/now').send(signed({ what: 'order', branch: 'live', now: 1, at: clock.getTime() + 3_600_000 }))).body.error.code).toBe('old_order');
    expect((await now(app, 7)).status).toBe(404);
    expect(await current(app)).toBe(2);
  });
});

describe('live and dev', () => {
  it('are two lines, each with its own: what is signed for one is refused by the other', async () => {
    const { app } = testApp({ config: { dataDir: dir, releasesKey: line(ours.publicKey) } }) as unknown as { app: App };
    clock = new Date('2026-12-03T12:00:00.000Z'); // (testApp's)
    const dev = made(7, { branch: 'dev', version: 'a0.8.0-dev' });
    expect((await list(app, signed(dev.list))).body.error.code).toBe('other_branch');
    const { body } = await request(app).put('/galaxy/dev/in/list').send(signed(dev.list));
    for (const s of body.lacks) expect((await request(app).put(`/galaxy/dev/in/files/${s}`).set('Authorization', `Bearer ${body.ticket}`).set('Content-Type', 'application/octet-stream').send(dev.blobs.get(s)!)).status).toBe(200);
    const turn = (branch: string) => request(app).put('/galaxy/dev/in/now').send(signed({ what: 'order', branch, now: 7, at: clock.getTime() + 1 }));
    expect((await turn('live')).body.error.code).toBe('other_branch');
    expect((await turn('dev')).body).toEqual({ now: 7, kept: [7] });
    expect(await current(app)).toBeNull();
    await out(app, 1);
    expect(await current(app)).toBe(1);
    expect(JSON.parse((await request(app).get('/galaxy/dev/now.json')).body.release.text)).toMatchObject({ number: 7, version: 'a0.8.0-dev' });
    const page = await request(app).get('/galaxy/dev/play');
    expect(page.text).toContain('/galaxy/dev/r/7/page.js');
    expect((await request(app).get('/galaxy/dev/r/7/page.js')).status).toBe(200);
    expect((await request(app).get('/galaxy/play')).text).toContain('/galaxy/r/1/');
  });
});

describe('the change of release', () => {
  it('leaves a page open during it its files, goes back by one order, and lets go of the oldest', async () => {
    const app = site();
    await out(app, 1);
    await out(app, 2);
    expect((await request(app).get('/galaxy/r/1/page.js').buffer(true)).text).toBe('page 1');
    expect((await now(app, 1)).body).toEqual({ now: 1, kept: [1, 2] });
    expect((await request(app).get('/galaxy/play')).text).toContain('/galaxy/r/1/');
    // (After going back, the next one is above all there ever were.)
    expect((await list(app, signed(made(2).list))).status).toBe(409);
    for (const n of [3, 4]) await out(app, n);
    expect(fs.readdirSync(path.join(dir, 'lists')).sort()).toEqual(['3.json', '4.json']);
    expect((await request(app).get('/galaxy/now.json')).body.kept).toEqual([4, 3]);
    expect(KEPT).toBe(2);
    expect((await request(app).get('/galaxy/r/2/page.js')).status).toBe(404);
    const named = new Set([3, 4].flatMap((n) => [...made(n).blobs.keys()]));
    expect(blobs().sort()).toEqual([...named].sort());
  });

  it('is kept when the site starts again; what a stop cut short goes, one half sent goes on', async () => {
    await out(site(), 1);
    await out(site(), 2);
    const r = made(3);
    const app = site();
    const { body } = await list(app, signed(r.list));
    await give(app, body.ticket, body.lacks[0], r.blobs.get(body.lacks[0])!);
    fs.writeFileSync(path.join(dir, 'files', `${'c'.repeat(64)}.1.part`), 'cut');
    const again = site();
    expect([await current(again), blobs().some((f) => f.endsWith('.part'))]).toEqual([2, false]);
    expect((await give(again, body.ticket, body.lacks[1], r.blobs.get(body.lacks[1])!)).status).toBe(403);
    expect((await sent(again, r)).lacks).toHaveLength(2);
    expect((await now(again, 3)).body.kept).toEqual([3, 2]);
  });

  it('gives none rather than a damaged one', async () => {
    await out(site(), 1);
    for (const f of blobs()) fs.truncateSync(path.join(dir, 'files', f), 1);
    expect(await current(site())).toBeNull();
  });
});

describe('on the site', () => {
  it('is there with its key alone, open to whoever has its address; the tools\' own address gives the same page to admins', async () => {
    const none = testApp().app;
    expect((await request(none).get('/galaxy/now.json')).body.release).toBeUndefined();
    const { app } = testApp({ config: { dataDir: dir, releasesKey: line(ours.publicKey) } });
    clock = new Date('2026-12-03T12:00:00.000Z'); // (testApp's)
    const r = made(1);
    const { body } = await list(app as App, signed(r.list));
    for (const s of body.lacks) await give(app as App, body.ticket, s, r.blobs.get(s)!);
    expect((await now(app as App, 1)).status).toBe(200);
    const page = await request(app).get('/galaxy/play');
    expect([page.status, page.headers['set-cookie']]).toEqual([200, undefined]);
    for (const at of ['/galaxy/play', '/galaxy/r/1/page.js']) {
      const { headers } = await request(app).get(at);
      expect(headers['content-security-policy']).toContain("script-src 'self' 'wasm-unsafe-eval'");
      expect([headers['cross-origin-opener-policy'], headers['cross-origin-embedder-policy']]).toEqual(['same-origin', 'require-corp']);
    }
    expect((await request(app).get('/tools/camera')).headers.location).toBe('/play');
  });

  it('knows a P-256 key and no other', () => {
    expect(loadConfig({ RELEASES_KEY: ` ${line(ours.publicKey)}\n` }).releasesKey).toBe(line(ours.publicKey));
    expect(() => publicKey(line(generateKeyPairSync('ed25519').publicKey))).toThrow(/P-256/);
    expect(() => publicKey('nothing')).toThrow();
  });
});

function signedText(text: string, is: unknown) {
  expect(JSON.parse(text)).toEqual(is);
  return expect.objectContaining({ text });
}
function bytes(res: NodeJS.ReadableStream, done: (e: Error | null, b: Buffer) => void) {
  const parts: Buffer[] = [];
  res.on('data', (d: Buffer) => parts.push(d));
  res.on('end', () => done(null, Buffer.concat(parts)));
}
