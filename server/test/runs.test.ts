import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { gunzipSync, gzipSync } from 'node:zlib';
import express from 'express';
import request from 'supertest';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { errorHandler } from '../src/http.js';
import { publicKey } from '../src/releases.js';
import { codeOf, DAYS, MOST, runs } from '../src/runs.js';
import { line, ours, pair, signed } from './releaseMade.js';

const DAY = 24 * 60 * 60_000;
let dir: string;
let room: number;
let clock: number;
/** The site opened (again) on what is kept in `dir`. */
const site = (asks = 100_000) => {
  const app = express();
  app.use('/galaxy/runs', runs({ dir, key: publicKey(line(ours.publicKey)), now: () => new Date(clock), room: () => room, asks }));
  app.use(errorHandler);
  return app;
};
type App = ReturnType<typeof site>;
beforeEach(() => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'runs-'));
  room = 100 * 2 ** 30;
  clock = Date.parse('2026-12-30T12:00:00Z');
});
afterEach(() => fs.rmSync(dir, { recursive: true, force: true }));

const who = (n: number) => createHash('sha256').update(`player ${n}`).digest('hex');
const named = (n: number) => `live-${1_800_000_000_000 + n}`;
const raw = (app: App, player: string, run: string, from: number, of: number, body: Buffer) =>
  request(app).put(`/galaxy/runs/${run}?from=${from}&of=${of}`).set('X-Player', player).set('Content-Type', 'application/gzip').send(body);
const give = (app: App, player: string, run: string, text: string, from = 0, of = from + text.length) => raw(app, player, run, from, of, gzipSync(text));
const name = (app: App, player: string, told: string) => request(app).put('/galaxy/runs/name').set('X-Player', player).set('Content-Type', 'application/json').send(JSON.stringify({ name: told }));
const asks = (app: App, at = '', said: unknown = { what: 'runs', at: clock }, key = ours.privateKey) =>
  request(app).get(`/galaxy/runs${at}`).set('X-Signed', Buffer.from(JSON.stringify(signed(said, key))).toString('base64'));
type Told = { player: string; code: string; name: string; runs: { run: string; of: number; has: number; at: number }[] };
const all = async (app: App) => (await asks(app)).body.players as Told[];
const read = async (app: App, player: string, run: string) => {
  const res = await asks(app, `/${player}/${run}`).buffer(true).parse(((r: NodeJS.ReadableStream, done: (e: null, b: Buffer) => void) => {
    const parts: Buffer[] = [];
    r.on('data', (b: Buffer) => parts.push(b)).on('end', () => done(null, Buffer.concat(parts)));
  }) as never);
  return res.status === 200 ? gunzipSync(res.body as Buffer).toString() : res.status;
};
const files = () => fs.readdirSync(dir, { recursive: true }).map(String).filter((f) => f.endsWith('.gz')).length;

describe('a player\'s run', () => {
  it('comes in pieces and is given whole, to who holds the key', async () => {
    const app = site();
    expect((await give(app, who(1), named(1), 'one\n', 0, 8)).body).toEqual({ has: 4 });
    expect((await give(app, who(1), named(1), 'two\n', 4, 8)).body).toEqual({ has: 8 });
    const [p] = await all(app);
    expect(p).toEqual({ player: expect.stringMatching(/^[0-9a-f]{64}$/), code: codeOf(p!.player), name: '', runs: [{ run: named(1), of: 8, has: 8, at: clock }] });
    expect(await read(app, p!.player, named(1))).toBe('one\ntwo\n');
    // (Opened again, all is there still.)
    expect(await read(site(), p!.player, named(1))).toBe('one\ntwo\n');
  });
  it('has no piece twice, nor one that skips what never came', async () => {
    const app = site();
    await give(app, who(1), named(1), 'one\n', 0, 8);
    for (const from of [0, 6]) {
      const res = await give(app, who(1), named(1), 'on', from, 8);
      expect([res.status, res.body]).toEqual([409, { has: 4 }]);
    }
    const first = await give(app, who(1), named(2), 'on', 6, 8);
    expect([first.status, first.body]).toEqual([409, { has: 0 }]);
  });
  it('has beside it what the player told is wrong, which goes with the rest', async () => {
    const app = site();
    const told = 'live-wrong-1800000000000';
    expect((await give(app, who(1), told, '{"wrong":"a stone in the air"}\n')).status).toBe(200);
    const [p] = await all(app);
    expect(p!.runs.map((r) => r.run)).toEqual([told]);
    expect(await read(app, p!.player, told)).toBe('{"wrong":"a stone in the air"}\n');
    expect((await request(app).delete('/galaxy/runs').set('X-Player', who(1))).status).toBe(204);
    expect([await all(app), files()]).toEqual([[], 0]);
  });
  it('is not spoilt by a stop between the file and the list', async () => {
    await give(site(), who(1), named(1), 'one\n', 0, 8);
    const [folder] = fs.readdirSync(dir);
    fs.appendFileSync(path.join(dir, folder!, `${named(1)}.jsonl.gz`), 'half a pie');
    const app = site();
    expect(await read(app, folder!, named(1))).toBe('one\n');
    await give(app, who(1), named(1), 'two\n', 4, 8);
    expect(await read(app, folder!, named(1))).toBe('one\ntwo\n');
  });
  it('is refused where it is too large, not packed, or no run', async () => {
    const app = site();
    const status = async (r: ReturnType<typeof raw>) => (await r).status;
    expect(await status(raw(app, who(1), named(1), 0, 10, Buffer.alloc(MOST.piece + 1)))).toBe(413);
    expect(await status(raw(app, who(1), named(1), 0, 2 * MOST.unpacked, gzipSync(Buffer.alloc(MOST.unpacked + 1))))).toBe(413);
    expect(await status(give(app, who(1), named(1), 'one', 0, MOST.run + 1))).toBe(413);
    expect(await status(raw(app, who(1), named(1), 0, 10, Buffer.from('not packed')))).toBe(400);
    expect(await status(give(app, who(1), named(1), 'longer than told', 0, 3))).toBe(400);
    for (const wrong of ['player.json', 'live-12', 'live-wrong-12', 'wrong-1800000000000', '..%2f..%2fapp', 'other-1800000000000']) expect(await status(give(app, who(1), wrong, 'one')), wrong).toBe(400);
    for (const secret of ['', 'short', who(1).toUpperCase()]) expect(await status(give(app, secret, named(1), 'one'))).toBe(403);
    expect([await all(app), fs.readdirSync(dir)]).toEqual([[], []]);
  });
});

describe('a player', () => {
  it('is known by the sum of their secret and by the code their launcher shows', () => {
    expect(codeOf(createHash('sha256').update('0'.repeat(64)).digest('hex'))).toBe('00V-HHN');
  });
  it('names themselves, or no more, and never keeps a secret on the disk', async () => {
    const app = site();
    expect((await name(app, who(1), 'Nobody yet')).status).toBe(200);
    await give(app, who(1), named(1), 'one\n');
    expect((await all(app))[0]!.name).toBe('');
    await name(app, who(1), '  Shol\u202e\n\u0000va and a name far longer than it may be');
    expect((await all(app))[0]!.name).toBe('Sholva and a name far lo');
    const kept = fs.readdirSync(dir, { recursive: true }).map(String);
    expect(kept.some((f) => f.includes(who(1)))).toBe(false);
    for (const f of kept.filter((k) => k.endsWith('.json'))) expect(fs.readFileSync(path.join(dir, f), 'utf8')).not.toContain(who(1));
    await name(app, who(1), '');
    expect((await all(app))[0]!.name).toBe('');
    expect((await request(app).put('/galaxy/runs/name').set('X-Player', who(1)).send('{')).status).toBe(400);
  });
  it('has all of theirs deleted, and nothing of anybody else\'s', async () => {
    const app = site();
    for (const n of [1, 2]) await give(app, who(n), named(n), `of ${n}\n`);
    const gone = () => request(app).delete('/galaxy/runs').set('X-Player', who(1));
    expect((await gone()).status).toBe(204);
    expect((await gone()).status).toBe(404);
    expect((await all(app)).map((p) => p.runs[0]!.run)).toEqual([named(2)]);
    expect([files(), fs.readdirSync(dir).length]).toEqual([1, 1]);
  });
});

describe('who reads them', () => {
  it('holds the releases\' key, and signed it just now', async () => {
    const app = site();
    await give(app, who(1), named(1), 'one\n');
    const { player } = (await all(app))[0]!;
    const refused = async (r: ReturnType<typeof asks>) => (await r).body.error.code;
    for (const at of ['', `/${player}/${named(1)}`]) {
      expect((await request(app).get(`/galaxy/runs${at}`)).status).toBe(403);
      expect((await request(app).get(`/galaxy/runs${at}`).set('X-Player', who(1))).status, 'nor the player').toBe(403);
      expect(await refused(asks(app, at, undefined, pair().privateKey))).toBe('not_signed');
      for (const far of [-61_000, 61_000]) expect(await refused(asks(app, at, { what: 'runs', at: clock + far }))).toBe('old');
      expect((await asks(app, at, { what: 'order', branch: 'live', now: 1, at: clock })).status).toBe(400);
    }
    for (const wrong of [`/${player}/player.json`, `/${player}/..%2fplayer.json`, `/..%2f..%2f/${named(1)}`, `/${'0'.repeat(64)}/${named(1)}`]) expect((await asks(app, wrong)).status, wrong).toBe(404);
  });
});

describe('what is kept', () => {
  it('goes after its days, and who has nothing left is forgotten', async () => {
    const app = site();
    await give(app, who(1), named(1), 'one\n');
    await name(app, who(1), 'Teal\'c');
    clock += (DAYS - 1) * DAY;
    await give(app, who(2), named(2), 'two\n');
    expect(await all(app)).toHaveLength(2);
    clock += DAY;
    expect((await all(site())).map((p) => p.runs[0]!.run)).toEqual([named(2)]);
    expect(fs.readdirSync(dir)).toHaveLength(1);
  });
  it('never takes the database\'s room, nor more than a day\'s from one player', async () => {
    const app = site();
    room = MOST.free;
    expect((await give(app, who(1), named(1), 'one\n')).status).toBe(507);
    room *= 2;
    const [folder] = [createHash('sha256').update(who(1)).digest('hex')];
    await give(app, who(1), named(1), 'one\n');
    const file = path.join(dir, folder, 'player.json');
    const p = JSON.parse(fs.readFileSync(file, 'utf8'));
    fs.writeFileSync(file, JSON.stringify({ ...p, day: { ...p.day, bytes: MOST.day } }));
    const again = site();
    expect((await give(again, who(1), named(2), 'two\n')).status).toBe(429);
    clock += DAY;
    expect((await give(again, who(1), named(2), 'two\n')).status).toBe(200);
  });
  it('is no more than so much in all, the oldest going first', async () => {
    const app = site();
    for (const n of [1, 2, 3]) {
      await give(app, who(n), named(n), `${n}\n`);
      clock += 1000;
    }
    // (As if the two first were large: what is told of their files, and the files.)
    for (const n of [1, 2]) {
      const folder = path.join(dir, createHash('sha256').update(who(n)).digest('hex'));
      const p = JSON.parse(fs.readFileSync(path.join(folder, 'player.json'), 'utf8'));
      p.runs[named(n)].packed = MOST.all / 2;
      fs.writeFileSync(path.join(folder, 'player.json'), JSON.stringify(p));
      fs.truncateSync(path.join(folder, `${named(n)}.jsonl.gz`), MOST.all / 2);
    }
    expect((await all(site())).map((p) => p.runs[0]!.run).sort()).toEqual([named(2), named(3)]);
  });
  it('takes so many new players a day, those gone since counted, and so many requests', async () => {
    const app = site();
    for (let n = 0; n < MOST.players; n++) expect((await give(app, who(n), named(n), 'one\n')).status).toBe(200);
    await request(app).delete('/galaxy/runs').set('X-Player', who(0));
    expect((await give(app, who(100), named(1), 'one\n')).status).toBe(429);
    expect((await give(app, who(1), named(2), 'one\n')).status, 'one known already').toBe(200);
    clock += DAY + 1;
    expect((await give(app, who(100), named(1), 'one\n')).status).toBe(200);
    const few = site(2);
    expect([(await asks(few)).status, (await asks(few)).status, (await asks(few)).status]).toEqual([200, 200, 429]);
  });
  it('lets go of what it can no longer read', async () => {
    await give(site(), who(1), named(1), 'one\n');
    fs.writeFileSync(path.join(dir, fs.readdirSync(dir)[0]!, 'player.json'), '{');
    expect(await all(site())).toEqual([]);
    expect(fs.readdirSync(dir)).toEqual([]);
  });
});
