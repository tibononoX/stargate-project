// Players' runs (docs/rust-plan/17-in-the-browser/07-players-runs.md; the owner, 2026-12-30: "recover data from player's runs so we can use it for fixing and dev"): how each game
// went, sent by the launcher of who said yes, once their game is over. Kept as it came, beside the database and out of its copies, 30 days at the most.
// Nobody is known here but by the sum of a secret their launcher made by chance: with the secret they name themselves, add, and delete. Only who holds the releases' key reads.
// Whatever comes is a stranger's text: it is never read here, only measured.
import { createHash, verify, type KeyObject } from 'node:crypto';
import { closeSync, existsSync, fsyncSync, ftruncateSync, mkdirSync, openSync, readdirSync, readFileSync, renameSync, rmSync, statfsSync, statSync, writeFileSync, writeSync } from 'node:fs';
import path from 'node:path';
import { gunzipSync } from 'node:zlib';
import express, { type Request } from 'express';
import { rateLimit } from 'express-rate-limit';
import { z } from 'zod';
import { bytesOf, HttpError, parseBody } from './http.js';

const MB = 1 << 20;
const DAY = 24 * 60 * 60_000;
/** How long a run is kept, days: what the launcher's question says. */
export const DAYS = 30;
/** What is taken: a piece packed and unpacked, a run unpacked; a player's runs, and their packed bytes in a day; new players in a day; all that is kept; what is left free on the disk, which is the database's too. */
export const MOST = { piece: 256 << 10, unpacked: MB, run: 64 * MB, runs: 500, day: 20 * MB, players: 50, all: 300 * MB, free: 5 * 2 ** 30, letters: 24 };
/** How far from this clock's a reader's may be, ms. */
const AGO = 60_000;

const SECRET = /^[0-9a-f]{64}$/;
/** The branch and when it began, ms: what the launcher names it. With `wrong`, what a player told is wrong by the game's own button, sent by that press alone: kept as a run is. */
const RUN = /^(live|dev)(-wrong)?-\d{13}$/;
const LIST = 'player.json';

const whole = z.int().min(0);
/** `of`: its bytes unpacked, as the launcher told; `has`: those that came; `packed`: what they take here; `at`: when the last came. */
const run = z.strictObject({ of: whole, has: whole, packed: whole, at: whole });
const player = z.strictObject({ name: z.string(), first: whole, day: z.strictObject({ on: whole, bytes: whole }), runs: z.record(z.string().regex(RUN), run) });
type Run = z.infer<typeof run>;
type Player = z.infer<typeof player>;

const signed = z.strictObject({ text: z.string().max(200), signature: z.string().max(200) });
const asking = z.strictObject({ what: z.literal('runs'), at: whole });

const SIGNS = '0123456789ABCDEFGHJKMNPQRSTVWXYZ';
/** The short code a player is known by, here and in their launcher (rust/launcher/src/runs.rs, `code`). */
export function codeOf(print: string): string {
  const all = [...Buffer.from(print.slice(0, 12), 'hex')].map((b) => SIGNS[b % 32]).join('');
  return `${all.slice(0, 3)}-${all.slice(3)}`;
}
/** A nickname as it is kept: one line of plain letters, none that hides or turns the others round. */
const plain = (name: string) => [...name.replace(/[\p{C}\p{Zl}\p{Zp}]/gu, '').trim()].slice(0, MOST.letters).join('');

function json(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}
function unpacked(piece: Buffer): number {
  try {
    return gunzipSync(piece, { maxOutputLength: MOST.unpacked }).length;
  } catch (e) {
    if ((e as { code?: string }).code === 'ERR_BUFFER_TOO_LARGE') throw new HttpError(413, 'too_large', 'More than a piece holds');
    throw new HttpError(400, 'bad_request', 'Not packed as it should be');
  }
}

/** `room`: the bytes free where they are kept; `asks`: how many times an address may ask in an hour (tests say their own). */
export function runs({ dir, key, now, room, asks = 600 }: { dir: string; key: KeyObject; now: () => Date; room?: () => number; asks?: number }): express.Router {
  mkdirSync(dir, { recursive: true });
  const at = (...names: string[]) => path.join(dir, ...names);
  const file = (print: string, name: string) => at(print, `${name}.jsonl.gz`);
  const onDisk = () => {
    const { bavail, bsize } = statfsSync(dir);
    return bavail * bsize;
  };
  const free = room ?? onDisk;
  const time = () => now().getTime();

  const players = new Map<string, Player>();
  /** When the new ones of the last day came, those gone since too. */
  let came: number[] = [];

  const put = (print: string, p: Player) => {
    writeFileSync(at(print, `${LIST}.part`), JSON.stringify(p), { flush: true });
    renameSync(at(print, `${LIST}.part`), at(print, LIST));
  };
  const forget = (print: string) => {
    rmSync(at(print), { recursive: true, force: true });
    players.delete(print);
  };
  /** Runs let go of: a player with none left is forgotten, name and all. */
  function drop(print: string, names: string[]) {
    const p = players.get(print)!;
    for (const n of names) {
      rmSync(file(print, n), { force: true });
      delete p.runs[n];
    }
    if (Object.keys(p.runs).length) put(print, p);
    else forget(print);
  }
  const every = () => [...players].flatMap(([print, p]) => Object.entries(p.runs).map(([name, r]) => ({ print, name, r })));
  /** The oldest go: those past their days, then as many as make room. */
  function tidy() {
    const late = time() - DAYS * DAY;
    const all = every().sort((a, b) => a.r.at - b.r.at);
    let size = all.reduce((sum, a) => sum + a.r.packed, 0);
    const go = new Map<string, string[]>();
    for (const { print, name, r } of all) {
      if (r.at > late && size <= MOST.all) break;
      size -= r.packed;
      go.set(print, [...(go.get(print) ?? []), name]);
    }
    for (const [print, names] of go) drop(print, names);
    came = came.filter((t) => t > time() - DAY);
  }

  for (const print of readdirSync(dir)) {
    try {
      const p = player.parse(JSON.parse(readFileSync(at(print, LIST), 'utf8')));
      for (const [name, r] of Object.entries(p.runs)) if ((statSync(file(print, name), { throwIfNoEntry: false })?.size ?? -1) < r.packed) delete p.runs[name];
      const named = new Set([LIST, ...Object.keys(p.runs).map((n) => path.basename(file(print, n)))]);
      for (const f of readdirSync(at(print))) if (!named.has(f)) rmSync(at(print, f), { force: true });
      players.set(print, p);
      came.push(p.first);
      drop(print, []);
    } catch (e) {
      // (What can't be told whose it is, nor since when, could be neither deleted when asked nor after its days.)
      console.error(`[runs] ${print.slice(0, 12)} can't be read, and goes:`, e);
      forget(print);
    }
  }
  tidy();
  setInterval(tidy, 60 * 60_000).unref();

  const whose = (req: Request): string => {
    const secret = req.get('X-Player') ?? '';
    if (!SECRET.test(secret)) throw new HttpError(403, 'nobody', 'Whose is it?');
    return createHash('sha256').update(secret).digest('hex');
  };
  function reads(req: Request) {
    const no = () => new HttpError(403, 'not_signed', 'Not signed by the key this site knows');
    const { data: s } = signed.safeParse(json(Buffer.from(req.get('X-Signed') ?? '', 'base64').toString('utf8')));
    if (!s || !verify('sha256', Buffer.from(s.text, 'utf8'), { key, dsaEncoding: 'ieee-p1363' }, Buffer.from(s.signature, 'base64'))) throw no();
    // (What the key signs besides, a release or an order, is another thing.)
    if (Math.abs(parseBody(asking, json(s.text)).at - time()) > AGO) throw new HttpError(403, 'old', `Signed at another time than this clock's, ${now().toISOString()}`);
  }

  const router = express.Router({ caseSensitive: true });
  router.use(
    rateLimit({ windowMs: 60 * 60_000, limit: asks, standardHeaders: false, legacyHeaders: false, handler: (_req, _res, next) => next(new HttpError(429, 'rate_limited', 'Too many requests, try again later')) }),
    (_req, res, next) => {
      res.setHeader('X-Robots-Tag', 'noindex, nofollow');
      res.setHeader('Cache-Control', 'no-store');
      next();
    },
  );

  router.put('/name', async (req, res) => {
    const print = whose(req);
    const told = (await bytesOf(req, 1024)).toString('utf8');
    const { name } = parseBody(z.strictObject({ name: z.string().max(200) }), json(told));
    // (Of somebody with nothing here, a name alone is not kept: their launcher says it again with their next run.)
    const p = players.get(print);
    if (p) {
      p.name = plain(name);
      put(print, p);
    }
    res.json({});
  });

  // A piece of a run, a gzip of its own: those of a run one after the other are one gzip too.
  router.put('/:run', async (req, res) => {
    const print = whose(req);
    const name = req.params.run;
    const [from, of] = [req.query.from, req.query.of].map((n) => (typeof n === 'string' && /^\d{1,9}$/.test(n) ? Number(n) : NaN)) as [number, number];
    const piece = await bytesOf(req, MOST.piece);
    if (!RUN.test(name) || !(from < of)) throw new HttpError(400, 'bad_request', 'Not a run');
    if (of > MOST.run) throw new HttpError(413, 'too_large', 'Longer than a run may be');
    // (From here on nothing is waited for: no other piece comes in between.)
    const known = players.get(print);
    const r: Run = known?.runs[name] ?? { of, has: 0, packed: 0, at: 0 };
    if (from !== r.has) return void res.status(409).json({ has: r.has });
    const today = Math.floor(time() / DAY);
    const bytes = (known?.day.on === today ? known.day.bytes : 0) + piece.length;
    came = came.filter((t) => t > time() - DAY);
    if (bytes > MOST.day || (!known && came.length >= MOST.players)) throw new HttpError(429, 'enough', 'Enough for today');
    if (free() - piece.length < MOST.free) throw new HttpError(507, 'no_room', 'No room for it here');
    const more = unpacked(piece);
    if (more === 0 || from + more > of) throw new HttpError(400, 'bad_request', 'Not as long as it says');

    const p: Player = known ?? { name: '', first: time(), day: { on: today, bytes: 0 }, runs: {} };
    if (!known) mkdirSync(at(print), { recursive: true });
    // (Written after what is known to be there: a stop between the file and the list leaves a tail, which the next piece takes the place of.)
    const to = openSync(file(print, name), existsSync(file(print, name)) ? 'r+' : 'w');
    try {
      ftruncateSync(to, r.packed);
      for (let done = 0; done < piece.length; ) done += writeSync(to, piece, done, piece.length - done, r.packed + done);
      fsyncSync(to);
    } finally {
      closeSync(to);
    }
    p.day = { on: today, bytes };
    p.runs[name] = { of, has: from + more, packed: r.packed + piece.length, at: time() };
    if (!known) {
      players.set(print, p);
      came.push(p.first);
    }
    const old = Object.entries(p.runs).sort((a, b) => b[1].at - a[1].at).slice(MOST.runs).map(([n]) => n);
    drop(print, old);
    tidy();
    res.json({ has: from + more });
  });

  router.delete('/', (req, res) => {
    const print = whose(req);
    if (!players.has(print)) throw new HttpError(404, 'not_found', 'Nothing of theirs here');
    forget(print);
    res.status(204).end();
  });

  // For who makes the game (scripts/players.mjs): all there is, each time, so that what is deleted here is there too.
  router.get('/', (req, res) => {
    reads(req);
    const of = ([print, p]: [string, Player]) => ({ player: print, code: codeOf(print), name: p.name, runs: Object.entries(p.runs).map(([name, { of, has, at }]) => ({ run: name, of, has, at })) });
    res.json({ players: [...players].map(of) });
  });
  router.get('/:player/:run', (req, res) => {
    reads(req);
    const { player: print, run: name } = req.params;
    const r = players.get(print)?.runs[name];
    if (!r || !RUN.test(name)) throw new HttpError(404, 'not_found', 'Not found');
    // (As much as the list says: never the tail of a piece cut short.)
    res.type('application/gzip').send(readFileSync(file(print, name)).subarray(0, r.packed));
  });
  return router;
}
