import { createPrivateKey } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { gzipSync } from 'node:zlib';
import express from 'express';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { errorHandler } from '../server/src/http.ts';
import { publicKey } from '../server/src/releases.ts';
import { runs } from '../server/src/runs.ts';
import { bring, said, words } from './players.mjs';
import { setUp } from './release.mjs';

let at;
let key;
let server;
let url;
let to;
beforeEach(async () => {
  at = mkdtempSync(path.join(os.tmpdir(), 'players-test-'));
  const pub = path.join(at, 'releases.pub');
  setUp(path.join(at, 'mine'), 'http://127.0.0.1:1', pub);
  key = createPrivateKey(readFileSync(path.join(at, 'mine', 'key.pem')));
  const site = express();
  site.use('/galaxy/runs', runs({ dir: path.join(at, 'theirs'), key: publicKey(readFileSync(pub, 'utf8')), now: () => new Date(), room: () => 2 ** 40 }));
  site.use('/old', (_req, res) => void res.type('html').send('<p>the site'));
  site.use(errorHandler);
  await new Promise((r) => (server = site.listen(0, '127.0.0.1', r)));
  url = `http://127.0.0.1:${server.address().port}`;
  to = path.join(at, 'here');
});
afterEach(async () => {
  server.closeAllConnections();
  await new Promise((r) => server.close(r));
  rmSync(at, { recursive: true, force: true });
});
const asks = (verb, where, secret, body) => fetch(`${url}/galaxy/runs${where}`, { method: verb, headers: { 'X-Player': secret }, body });
const give = (secret, run, text, from, of) => asks('PUT', `/${run}?from=${from}&of=${of}`, secret, gzipSync(text));
const [ONE, TWO] = ['1'.repeat(64), '2'.repeat(64)];
const here = () => readdirSync(to, { recursive: true }).map(String).filter((f) => f.endsWith('.jsonl')).length;

test('what the site has comes, once, and what is longer since comes again', async () => {
  await give(ONE, 'live-1800000000000', '{"t":1}\n', 0, 16);
  await asks('PUT', '/name', ONE, JSON.stringify({ name: 'Teal\'c' }));
  await give(TWO, 'dev-1800000000001', '{"t":3}\n', 0, 8);
  const first = await bring({ url, key, to });
  expect([first.players, first.runs, first.came.length, first.went]).toEqual([2, 2, 2, 0]);
  const { players } = JSON.parse(readFileSync(path.join(to, 'list.json'), 'utf8'));
  const one = players.find((p) => p.name === 'Teal\'c');
  expect(one.runs).toMatchObject([{ run: 'live-1800000000000', whole: false }]);
  expect((await bring({ url, key, to })).came).toEqual([]);
  await give(ONE, 'live-1800000000000', '{"t":2}\n', 8, 16);
  expect((await bring({ url, key, to })).came).toEqual([path.join(to, one.code, 'live-1800000000000.jsonl')]);
  expect(readFileSync(path.join(to, one.code, 'live-1800000000000.jsonl'), 'utf8')).toBe('{"t":1}\n{"t":2}\n');
});

test('what a player had deleted there goes here too, and nothing else does', async () => {
  for (const secret of [ONE, TWO]) await give(secret, 'live-1800000000000', '{"t":1}\n', 0, 8);
  await bring({ url, key, to });
  writeFileSync(path.join(to, 'notes.txt'), 'mine');
  await asks('DELETE', '', ONE);
  expect([(await bring({ url, key, to })).went, here(), existsSync(path.join(to, 'notes.txt'))]).toEqual([1, 1, true]);
  await asks('DELETE', '', TWO);
  await bring({ url, key, to });
  expect(readdirSync(to).sort()).toEqual(['list.json', 'notes.txt']);
});

test('a site that gives none says so, and nothing here is touched', async () => {
  await give(ONE, 'live-1800000000000', '{"t":1}\n', 0, 8);
  await bring({ url, key, to });
  await expect(bring({ url: `${url}/old`, key, to })).rejects.toThrow('gives no runs');
  expect(here()).toBe(1);
});

test('a run is told in a few words, whatever is in it', () => {
  expect(said('{"version":"0.1.0","t":1}\n{"end":true,"how":"its window shut","t":72.8}\n{"closed":0}\n')).toBe('a0.1.0, 1 min 13 s, its window shut');
  expect(said('{"t":61}\nhalf a li\n{"closed":3221225477}\n')).toBe('no version, 1 min 1 s, cut short, Windows says 3221225477');
  expect(said('null\n[]\n')).toBe('no version, 0 min 0 s, cut short');
  expect(words('a\u001b[31mred\u202e\n', 5)).toBe('a[31m');
});
