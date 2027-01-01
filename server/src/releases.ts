// The game's releases (docs/RELEASES.md; the owner, 2026-12-29: "Can we have both the browser version AND a way to download the standalone game, from the VPS itself?"): made on
// the owner's computer, sent here, kept beside the database, given to the page and to the launcher at the same moment. Nothing is built here.
// A release is a list, signed on the owner's computer, and its files, each under the sum of its own bytes. The site knows the key's public half alone, and takes nothing but what a
// signed list names: so there is no password to keep. A release sent is seen by nobody until a signed order makes it the current one; the same order goes back to one before.
import { createHash, createPublicKey, randomBytes, timingSafeEqual, verify, type KeyObject } from 'node:crypto';
import { createReadStream, createWriteStream, existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statfsSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pipeline } from 'node:stream/promises';
import { createBrotliDecompress, createGunzip } from 'node:zlib';
import express, { type Request, type Response } from 'express';
import { z } from 'zod';
import { bytesOf, HttpError, parseBody } from './http.js';

/** Where it is on the site. */
export const RELEASES_PATH = '/galaxy';
/** Where the page's own files say they are (rust/site/page/index.html): each release's are given at an address of its own. */
const WRITTEN = '/assets/tools/galaxy/';
const GB = 2 ** 30;
/** The current release and the one before it are kept, no more (the owner, 2026-12-30: "Make sure the website only keeps the release of before to save space"). A list's bytes; what a file and all of them may take; what is left free on the disk, which is the database's too, and whose nightly copy stops under 2 GB. */
export const KEPT = 2;
const MOST = { list: 2 << 20, file: 400 << 20, all: GB, free: 5 * GB };
/** How far ahead of this clock an order's may be, ms. */
const AHEAD = 10 * 60_000;

/** Two lines of releases (the owner, 2026-12-30: "choose which branch"): what the friends play, and the game being made. Each has its folder, its address, its current one; what is signed for one is refused by the other. */
export type Branch = 'live' | 'dev';
const ADDRESS = { live: RELEASES_PATH, dev: `${RELEASES_PATH}/dev` };

const SUM = /^[0-9a-f]{64}$/;
const sum = z.string().regex(SUM);
/** A file's name in its folder, as Windows takes it: it is written by this name on a player's computer. */
export function isPlain(name: string): boolean {
  const RESERVED = /^(con|prn|aux|nul|com\d|lpt\d)(\.|$)/i;
  return name.length <= 200 && name.split('/').every((part) => /^[A-Za-z0-9_-][A-Za-z0-9 ._-]*$/.test(part) && !/[. ]$/.test(part) && !RESERVED.test(part));
}
const file = z.strictObject({
  path: z.string().refine(isPlain),
  /** As it is once unpacked: what the launcher checks. */
  size: z.int().min(0),
  sum,
  /** As it is kept here and sent. */
  packed: z.strictObject({ how: z.enum(['none', 'gzip', 'br']), size: z.int().min(0).max(MOST.file), sum }),
});
const files = z
  .array(file)
  .min(1)
  .max(5000)
  .refine((all) => new Set(all.map((f) => f.path.toLowerCase())).size === all.length, 'a name twice');
const branch = z.enum(['live', 'dev']);
const release = z.strictObject({
  what: z.literal('release'),
  branch,
  number: z.int().min(1),
  /** Its number for people (scripts/version.mjs); `number` only counts. */
  version: z.string().regex(/^a?\d+\.\d+\.\d+(-dev)?$/).max(20),
  commit: z.string().regex(/^[0-9a-f]{40}$/),
  at: z.int().min(0),
  /** What is new in it, for who plays. */
  news: z.array(z.strictObject({ name: z.string().max(200), says: z.string().max(1000) })).max(500),
  /** The changelog: every version up to this one, the newest first. A launcher of before 2027 reads `news` alone. */
  log: z
    .array(z.strictObject({ version: z.string().max(20), at: z.int().min(0), news: z.array(z.strictObject({ kind: z.enum(['new', 'smoother', 'fixed']), name: z.string().max(200), says: z.string().max(1000) })).max(500) }))
    .max(100)
    .optional(),
  parts: z.strictObject({ page: files.refine((all) => all.some((f) => f.path === 'index.html' && f.packed.how === 'none'), 'no index.html, sent as it is'), game: files, launcher: files.optional() }),
});
const order = z.strictObject({ what: z.literal('order'), branch, now: z.int().min(1), at: z.int().min(0) });
/** What is signed, as the very text that was, so that nobody has to write it again the same. */
const signed = z.strictObject({ text: z.string(), signature: z.string().max(200) });
const state = z.strictObject({ order: signed, last: z.int(), kept: z.array(z.int()).min(1) });

type Signed = z.infer<typeof signed>;
type FileOf = z.infer<typeof file>;
type Release = z.infer<typeof release>;
type Kept = { told: Signed; is: Release; page: Map<string, FileOf>; html: string };

const filesOf = (r: Release): FileOf[] => [...r.parts.page, ...r.parts.game, ...(r.parts.launcher ?? [])];
/** Those of a release as they are kept: one a sum. */
const packedOf = (r: Release) => new Map(filesOf(r).map((f) => [f.packed.sum, f.packed.size]));

/** The key's public half, as a line of text: a P-256 key, which Windows checks by itself (the launcher). */
export function publicKey(text: string): KeyObject {
  const key = createPublicKey({ key: Buffer.from(text.trim(), 'base64'), format: 'der', type: 'spki' });
  if (key.asymmetricKeyDetails?.namedCurve !== 'prime256v1') throw new Error('the releases\' key: a P-256 one is needed');
  return key;
}

async function readBody(req: Request, most: number): Promise<unknown> {
  const told = await bytesOf(req, most);
  try {
    return JSON.parse(told.toString('utf8'));
  } catch {
    throw new HttpError(400, 'bad_request', 'Not JSON');
  }
}

export type Releases = {
  router: express.Router;
  /** The game's page, of the current release; undefined while there is none. */
  page: () => string | undefined;
  /** The launcher given to who has none yet: the current release's, its bytes; null while there is none. */
  launcher: () => { version: string; size: number } | null;
};

/** `room`: the bytes free where they are kept (tests say their own). */
export function releases({ dir, key, now, room, branch: line = 'live' }: { dir: string; key: KeyObject; now: () => Date; room?: () => number; branch?: Branch }): Releases {
  const at = (...names: string[]) => path.join(dir, ...names);
  const onDisk = () => {
    const { bavail, bsize } = statfsSync(dir);
    return bavail * bsize;
  };
  const free = room ?? onDisk;
  for (const d of ['files', 'lists']) mkdirSync(at(d), { recursive: true });
  // (What a stop cut short.)
  for (const f of readdirSync(at('files'))) if (f.endsWith('.part')) rmSync(at('files', f), { force: true });

  const has = (s: string, size: number) => statSync(at('files', s), { throwIfNoEntry: false })?.size === size;
  const lacks = (r: Release) => [...packedOf(r)].filter(([s, size]) => !has(s, size)).map(([s]) => s);
  /** Written beside, then put in its place, on the disk before it is named so: whoever reads it finds it whole, a power cut or not. */
  const put = (to: string, what: unknown) => {
    writeFileSync(`${to}.part`, JSON.stringify(what), { flush: true });
    renameSync(`${to}.part`, to);
  };

  function read<S extends typeof release | typeof order>(told: unknown, is: S): { told: Signed; is: z.infer<S> } {
    const s = parseBody(signed, told);
    if (!verify('sha256', Buffer.from(s.text, 'utf8'), { key, dsaEncoding: 'ieee-p1363' }, Buffer.from(s.signature, 'base64'))) throw new HttpError(403, 'not_signed', 'Not signed by the key this site knows');
    const said = parseBody(is, JSON.parse(s.text));
    if ((said as { branch: Branch }).branch !== line) throw new HttpError(409, 'other_branch', `Not signed for ${line}`);
    return { told: s, is: said as z.infer<S> };
  }
  function whole(r: { told: Signed; is: Release }): Kept {
    const page = new Map(r.is.parts.page.map((f) => [f.path, f]));
    const html = readFileSync(at('files', page.get('index.html')!.packed.sum), 'utf8');
    return { ...r, page, html: html.replaceAll(WRITTEN, `${ADDRESS[line]}/r/${r.is.number}/`) };
  }

  /** The releases kept, the current one first; the greatest number that ever was current; the order that made it so. */
  const kept: { all: Kept[]; last: number; order: Signed | null } = { all: [], last: 0, order: null };
  /** The one being sent: whoever sent its list was given the ticket its files come with. */
  let coming: { told: Signed; is: Release; ticket: Buffer; lacks: Map<string, number> } | null = null;

  if (existsSync(at('state.json'))) {
    try {
      const s = state.parse(JSON.parse(readFileSync(at('state.json'), 'utf8')));
      kept.last = s.last;
      kept.order = read(s.order, order).told;
      for (const [k, n] of s.kept.entries()) {
        try {
          const r = read(JSON.parse(readFileSync(at('lists', `${n}.json`), 'utf8')), release);
          if (lacks(r.is).length) throw new Error('some of its files are not there');
          kept.all.push(whole(r));
        } catch (e) {
          console.error(`[releases] ${n} is not whole:`, e);
          if (k === 0) throw e;
        }
      }
    } catch (e) {
      // (None is given rather than another than the one asked for: the site has the page it was built with, or says there is none.)
      console.error('[releases] none is given:', e);
      kept.all = [];
    }
  }

  /** What no release kept or coming names is gone. */
  function tidy() {
    const of = [...kept.all, ...(coming ? [coming] : [])];
    const named = new Set(of.flatMap((r) => [...packedOf(r.is).keys()]));
    for (const f of readdirSync(at('files'))) if (SUM.test(f) && !named.has(f)) rmSync(at('files', f), { force: true });
    const lists = new Set(kept.all.map((r) => `${r.is.number}.json`));
    for (const f of readdirSync(at('lists'))) if (!lists.has(f)) rmSync(at('lists', f), { force: true });
  }

  const router = express.Router({ caseSensitive: true });
  router.use((_req, res, next) => {
    // (Told to whoever is given its address; no search engine keeps it.)
    res.setHeader('X-Robots-Tag', 'noindex, nofollow');
    next();
  });

  // A release's list: what it lacks here, and the ticket to send it with. Sent again, it goes on where it was.
  router.put('/in/list', async (req, res) => {
    const r = read(await readBody(req, MOST.list), release);
    if (r.is.number <= kept.last) throw new HttpError(409, 'old_number', `The last release was ${kept.last}`);
    const missing = lacks(r.is);
    const packed = packedOf(r.is);
    const more = missing.reduce((all, s) => all + packed.get(s)!, 0);
    const all = [...new Map([...packed, ...kept.all.flatMap((k) => [...packedOf(k.is)])]).values()].reduce((a, b) => a + b, 0);
    if (all > MOST.all || free() - more < MOST.free) throw new HttpError(507, 'no_room', 'No room for it here');
    const ticket = randomBytes(24).toString('base64url');
    coming = { ...r, ticket: Buffer.from(ticket), lacks: new Map(missing.map((s) => [s, packed.get(s)!])) };
    tidy();
    res.json({ ticket, lacks: missing });
  });

  // One of its files, kept only if it is the very one the list names.
  router.put('/in/files/:sum', async (req, res) => {
    const to = coming;
    const told = Buffer.from(/^Bearer (.+)$/.exec(req.get('Authorization') ?? '')?.[1] ?? '');
    if (!to || told.length !== to.ticket.length || !timingSafeEqual(told, to.ticket)) throw new HttpError(403, 'no_ticket', 'Not the ticket of the release being sent');
    const name = req.params.sum;
    const size = to.lacks.get(name);
    if (size === undefined) throw new HttpError(404, 'not_found', 'The release being sent lacks no such file');
    const part = at('files', `${name}.${randomBytes(6).toString('hex')}.part`);
    const hash = createHash('sha256');
    let got = 0;
    try {
      const taken = async function* (from: AsyncIterable<Buffer>) {
        for await (const b of from) {
          if ((got += b.length) > size) continue; // (read to its end, none of it kept: see readBody)
          hash.update(b);
          yield b;
        }
      };
      await pipeline(req, taken, createWriteStream(part, { flush: true }));
      if (got !== size || hash.digest('hex') !== name) throw new HttpError(400, 'not_it', 'Not the file the list names');
      renameSync(part, at('files', name));
    } catch (e) {
      rmSync(part, { force: true });
      // (Cut on the way: nobody is there to be told.)
      if (!(e instanceof HttpError) && req.destroyed && !req.complete) return void res.destroy();
      throw e;
    }
    to.lacks.delete(name);
    res.json({ lacks: to.lacks.size });
  });

  // The order that makes one the current: the one sent, once whole, or one kept.
  router.put('/in/now', async (req, res) => {
    const o = read(await readBody(req, MOST.list), order);
    // (An order seen before, sent again by somebody else, does nothing.)
    const before = kept.order ? order.parse(JSON.parse(kept.order.text)).at : 0;
    if (o.is.at <= before || o.is.at > now().getTime() + AHEAD) throw new HttpError(409, 'old_order', 'An order older than the last one, or ahead of time');
    let to = kept.all.find((k) => k.is.number === o.is.now);
    if (!to) {
      if (coming?.is.number !== o.is.now) throw new HttpError(404, 'not_found', `No release ${o.is.now} here: ${kept.all.map((k) => k.is.number).join(', ') || 'none'}`);
      const missing = lacks(coming.is);
      if (missing.length) throw new HttpError(409, 'not_whole', `${missing.length} of its files are not here`);
      to = whole(coming);
      put(at('lists', `${o.is.now}.json`), to.told);
    }
    const all = [to, ...kept.all.filter((k) => k !== to)].slice(0, KEPT);
    const last = Math.max(kept.last, o.is.now);
    put(at('state.json'), { order: o.told, last, kept: all.map((k) => k.is.number) });
    Object.assign(kept, { all, last, order: o.told });
    if (coming && coming.is.number <= last) coming = null;
    tidy();
    res.json({ now: o.is.now, kept: all.map((k) => k.is.number) });
  });

  // For the launcher, and for who sends: the current one's list and the order, as they were signed.
  router.get('/now.json', (_req, res) => {
    if (!kept.all[0]) throw new HttpError(404, 'no_release', 'No release yet');
    res.setHeader('Cache-Control', 'no-cache');
    res.json({ order: kept.order, release: kept.all[0].told, kept: kept.all.map((k) => k.is.number) });
  });

  // (Whoever leaves halfway leaves no file open, and is no fault.)
  const unpackedTo = async (res: Response, f: FileOf) => {
    const from = createReadStream(at('files', f.packed.sum));
    await (f.packed.how === 'none' ? pipeline(from, res) : pipeline(from, f.packed.how === 'br' ? createBrotliDecompress() : createGunzip(), res)).catch(() => res.destroy());
  };
  const FOR_GOOD = 'public, max-age=31536000, immutable';
  // A file as it is kept, by its sum: for the launcher, which unpacks and checks it, and goes on where it was cut (Range).
  router.get('/files/:sum', (req, res) => {
    const name = req.params.sum;
    if (!SUM.test(name) || !kept.all.some((k) => packedOf(k.is).has(name))) throw new HttpError(404, 'not_found', 'Not found');
    res.setHeader('Cache-Control', FOR_GOOD);
    res.type('application/octet-stream');
    res.sendFile(name, { root: at('files') });
  });

  // A release's page, its files at an address of their own: a page open while the release changes finds its own still.
  router.get('/r/:number/*path', async (req, res) => {
    const named = (req.params as unknown as { path: string[] }).path.join('/');
    const f = kept.all.find((k) => String(k.is.number) === req.params.number)?.page.get(named);
    if (!f) throw new HttpError(404, 'not_found', 'Not found');
    res.setHeader('Cache-Control', FOR_GOOD);
    res.type(path.extname(named) || 'application/octet-stream');
    if (f.packed.how !== 'none') res.vary('Accept-Encoding');
    if (f.packed.how === 'none' || req.acceptsEncodings(f.packed.how)) {
      if (f.packed.how !== 'none') res.setHeader('Content-Encoding', f.packed.how);
      res.sendFile(f.packed.sum, { root: at('files') });
      return;
    }
    res.setHeader('Content-Length', f.size);
    if (req.method === 'HEAD') return void res.end();
    await unpackedTo(res, f);
  });

  const program = () => kept.all[0]?.is.parts.launcher?.find((f) => f.path.endsWith('.exe'));
  const launcher = () => {
    const f = program();
    return f ? { version: kept.all[0]!.is.version, size: f.size } : null;
  };
  // The launcher as a player takes it from the download's page (download.ts): the program itself, under its name.
  router.get('/launcher', async (req, res) => {
    const f = program();
    if (!f) throw new HttpError(404, 'no_release', 'No release yet');
    res.attachment(path.posix.basename(f.path)).type('application/octet-stream');
    res.setHeader('Content-Length', f.size);
    res.setHeader('Cache-Control', 'no-cache');
    if (req.method === 'HEAD') return void res.end();
    await unpackedTo(res, f);
  });

  const page = () => kept.all[0]?.html;
  router.get('/play', (_req, res, next) => {
    const html = page();
    if (html === undefined) return next();
    givePage(res, html);
  });
  return { router, page, launcher };
}

/** The game's page, asked for again each time: it leads to the files of the release it is of. */
export function givePage(res: Response, html: string) {
  res.setHeader('Cache-Control', 'no-cache');
  res.type('html').send(html);
}
