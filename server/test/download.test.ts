import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import request from 'supertest';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { DAYS } from '../src/runs.js';
import { testApp } from './helpers.js';
import { line, made, ours, signed, sumOf } from './releaseMade.js';

const REPO = fileURLToPath(new URL('../../', import.meta.url));
let dir: string;
beforeEach(() => (dir = fs.mkdtempSync(path.join(os.tmpdir(), 'download-'))));
afterEach(() => fs.rmSync(dir, { recursive: true, force: true }));
const site = () => testApp({ config: { dataDir: dir, releasesKey: line(ours.publicKey) } }).app;
type App = ReturnType<typeof site>;

const PROGRAM = Buffer.from('MZ the launcher'.repeat(200_000));
/** A release with its launcher, the current one. */
async function out(app: App) {
  const packed = gzipSync(PROGRAM);
  const r = made(1);
  const launcher = [{ path: 'Stargate Galaxy Launcher.exe', size: PROGRAM.length, sum: sumOf(PROGRAM), packed: { how: 'gzip', size: packed.length, sum: sumOf(packed) } }];
  r.blobs.set(sumOf(packed), packed);
  const { body } = await request(app).put('/galaxy/in/list').send(signed({ ...r.list, parts: { ...r.list.parts, launcher } }));
  for (const s of body.lacks) await request(app).put(`/galaxy/in/files/${s}`).set('Authorization', `Bearer ${body.ticket}`).set('Content-Type', 'application/octet-stream').send(r.blobs.get(s)!);
  expect((await request(app).put('/galaxy/in/now').send(signed({ what: 'order', branch: 'live', now: 1, at: Date.parse('2026-12-03T12:00:00Z') }))).status).toBe(200);
}

it('gives the launcher of the current release, its name and its bytes, once there is one', async () => {
  const app = site();
  const before = await request(app).get('/galaxy');
  expect(before.text).toContain('Nothing to download yet');
  expect(before.text).not.toContain('/galaxy/launcher');
  expect((await request(app).get('/galaxy/launcher')).status).toBe(404);
  await out(app);
  const page = await request(app).get('/galaxy');
  expect(page.text).toContain('Version a0.1.0, 3 MB.');
  expect(page.text).not.toMatch(/Nothing to download|<!--|\{\w+\}/);
  const got = await request(app).get('/galaxy/launcher').buffer(true).parse(((res: NodeJS.ReadableStream, done: (e: null, b: Buffer) => void) => {
    const parts: Buffer[] = [];
    res.on('data', (b: Buffer) => parts.push(b)).on('end', () => done(null, Buffer.concat(parts)));
  }) as never);
  expect([got.headers['content-disposition'], got.headers['content-length']]).toEqual(['attachment; filename="Stargate Galaxy Launcher.exe"', String(PROGRAM.length)]);
  expect(PROGRAM.equals(got.body as Buffer)).toBe(true);
});

it('says in its privacy page what is kept, for as long as it is', async () => {
  const { text, status } = await request(site()).get('/galaxy/privacy');
  expect(status).toBe(200);
  expect(text).toContain(`${DAYS} days, then it is deleted`);
  expect(text).not.toMatch(/\{\w+\}/);
});

it('is found by nobody who was not given its address', async () => {
  const app = site();
  for (const at of ['/galaxy', '/galaxy/privacy']) {
    const { headers, text } = await request(app).get(at);
    expect(headers['x-robots-tag'], at).toContain('noindex');
    expect(headers['referrer-policy'], at).toBe('no-referrer');
    // (All they load is there.)
    for (const [, file] of text.matchAll(/"(\/galaxy\/still\/[^"]+)"/g)) expect((await request(app).get(file!)).status, file).toBe(200);
  }
  for (const wrong of ['index.html', '..%2fpage%2findex.html', 'OFL-Michroma.txt']) expect((await request(app).get(`/galaxy/still/${wrong}`)).status, wrong).toBe(404);
  // Nothing of the site's own pages says where they are.
  const sources = (d: string): string[] => fs.readdirSync(d, { withFileTypes: true }).flatMap((f) => (f.isDirectory() ? sources(path.join(d, f.name)) : /\.(tsx?|html|css|txt)$/.test(f.name) ? [path.join(d, f.name)] : []));
  const said = sources(path.join(REPO, 'web', 'src')).filter((f) => /['"`(]\/galaxy(\/|['"`)?#])/.test(fs.readFileSync(f, 'utf8')));
  expect(said).toEqual([]);
});
