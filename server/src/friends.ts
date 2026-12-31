// The friends' page: what came into the game, for whoever has its address (docs/FRIENDS_PAGE.md; the owner, 2026-12-26: "as and URL of our current hub, not a separate app";
// "No need to be highly secured, just make is so people with the link can access it"). It keeps a list and its pictures, sent by the owner's computer (scripts/progress.mjs).
// Whatever else is asked for is not there, and it doesn't say why. Of whoever looks at it, nothing is kept nor asked.
import { createHash, timingSafeEqual } from 'node:crypto';
import { createReadStream, existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import type { IncomingMessage, OutgoingHttpHeaders, ServerResponse } from 'node:http';
import path from 'node:path';
import { pipeline } from 'node:stream';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';

/** Where it is on the site. */
export const FRIENDS_PATH = '/progress';
/** The codes the page had after its address on its first day: they lead to it still. */
const CODE = /^[A-Za-z0-9_-]{22,64}$/;
export const PICTURE = /^[a-z0-9]{1,40}(-[a-z0-9]{1,8}){0,3}\.webp$/;
const MB = 1 << 20;
/** The largest picture and list taken, and all the pictures together: they lie beside the site's database. */
export const MOST = { picture: 2 * MB, list: 4 * MB, all: 200 * MB };

const HEADERS = {
  'Content-Security-Policy':
    "default-src 'none'; img-src 'self'; style-src 'self'; script-src 'self'; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
  // (No search engine keeps it, and no page it leads to is told its address.)
  'X-Robots-Tag': 'noindex, nofollow, noarchive, noimageindex',
  'Referrer-Policy': 'no-referrer',
  'X-Content-Type-Options': 'nosniff',
  'Strict-Transport-Security': 'max-age=31536000',
  'Cross-Origin-Resource-Policy': 'same-origin',
};
const TYPES: Record<string, string> = {
  html: 'text/html; charset=utf-8',
  css: 'text/css; charset=utf-8',
  js: 'text/javascript; charset=utf-8',
  ttf: 'font/ttf',
  svg: 'image/svg+xml',
};
// server/src or server/dist -> the page's own files, and the game's letters.
const REPO = fileURLToPath(new URL('../../', import.meta.url));
const OWN = [path.join(REPO, 'progress', 'page'), path.join(REPO, 'rust', 'ui', 'src', 'fonts')];

const sha = (what: string | Buffer) => createHash('sha256').update(what).digest();

class No extends Error {
  constructor(
    readonly code: number,
    words: string,
  ) {
    super(words);
  }
}
const nowhere = () => new No(404, 'not found');

async function body(req: IncomingMessage, most: number): Promise<Buffer> {
  const parts: Buffer[] = [];
  let size = 0;
  // (Read to its end and not kept, where it is too large: a line cut short tells the sender nothing.)
  for await (const p of req as AsyncIterable<Buffer>) {
    size += p.length;
    if (size <= most) parts.push(p);
  }
  if (size > most) throw new No(413, 'too large');
  return Buffer.concat(parts);
}
/** Written beside, then put in its place: whoever reads it finds it whole. */
function put(file: string, what: string | Buffer) {
  writeFileSync(`${file}.part`, what);
  renameSync(`${file}.part`, file);
}

type Picture = { small: string; large: string; size: [number, number] };
type List = {
  /** `all`: the releases the friends have had, the newest first. (A list kept from before they were numbered has none, nor its cards.) */
  live: { at: number; next: boolean; all?: { version: string; at: number }[] } | null;
  areas: string[];
  cards: { id: string; at: number; area: string; names: string[]; says: string; live: boolean; version?: string; pictures: Picture[] }[];
};
type Loose = Record<string, unknown>;

/** What a list may be: cards of words and pictures, those kept. Anything else is refused, whole. */
export function checked(told: unknown, has: (name: string) => boolean): told is List {
  const of = (v: unknown): Loose => (v && typeof v === 'object' ? (v as Loose) : {});
  const word = (v: unknown, most: number): v is string => typeof v === 'string' && v.length <= most;
  const name = (v: unknown) => typeof v === 'string' && PICTURE.test(v) && has(v);
  const all = (v: unknown, is: (one: unknown) => boolean) => Array.isArray(v) && v.every(is);
  const picture = (v: unknown) => {
    const { small, large, size } = of(v);
    return name(small) && name(large) && Array.isArray(size) && size.length === 2 && size.every((n) => Number.isInteger(n) && n > 0);
  };
  const card = (v: unknown) => {
    const c = of(v);
    return (
      word(c.id, 40) && Number.isInteger(c.at) && word(c.area, 60) && word(c.says, 1000) && typeof c.live === 'boolean' && (c.version === undefined || word(c.version, 20)) && all(c.names, (n) => word(n, 200)) && all(c.pictures, picture)
    );
  };
  const list = of(told);
  const out = (v: unknown) => word(of(v).version, 20) && Number.isInteger(of(v).at);
  const { at, next, all: each } = of(list.live);
  const live = list.live === null || (Number.isInteger(at) && typeof next === 'boolean' && (each === undefined || all(each, out)));
  return live && all(list.areas, (a) => word(a, 60)) && all(list.cards, card);
}

type Packed = { type: string; what: Buffer; small: Buffer; tag: string };
const packed = (type: string, what: Buffer): Packed => ({ type, what, small: gzipSync(what), tag: `"${sha(what).toString('hex').slice(0, 20)}"` });

/** Where no key is set: there is no such page. */
export const noFriends = (_req: IncomingMessage, res: ServerResponse) => void res.writeHead(404, { ...HEADERS, 'Content-Type': 'text/plain', 'Cache-Control': 'no-store' }).end('not found');

/** Answers what is asked at its own address and below it. `dir`: where the list and its pictures are kept; `key`: the sender's, by its SHA-256 alone. */
export function friendsPage({ dir, key, own = OWN }: { dir: string; key: string; own?: string[] }) {
  const pictures = path.join(dir, 'pictures');
  mkdirSync(pictures, { recursive: true });
  const keyed = Buffer.from(key, 'hex');
  const file = (name: string) => path.join(dir, name);
  const kept: { list: Packed | null } = { list: null };
  const read = () => {
    kept.list = existsSync(file('list.json')) ? packed('application/json; charset=utf-8', readFileSync(file('list.json'))) : null;
  };
  read();
  const still = new Map<string, Packed>();
  for (const from of own.filter((d) => existsSync(d))) {
    for (const name of readdirSync(from)) {
      const type = TYPES[name.split('.').pop() ?? ''];
      if (type) still.set(name === 'index.html' ? '' : name, packed(type, readFileSync(path.join(from, name))));
    }
  }
  const has = (name: string) => existsSync(path.join(pictures, name));

  async function taken(req: IncomingMessage, what: string): Promise<object> {
    const told = /^Bearer (.+)$/.exec(req.headers.authorization ?? '')?.[1] ?? '';
    // (Said to be nowhere, as anything else is: that there is a door here is nobody's business.)
    if (!told || !timingSafeEqual(sha(told), keyed)) throw nowhere();
    if (what === 'have' && req.method === 'GET') return { pictures: readdirSync(pictures).filter((n) => PICTURE.test(n)) };
    if (req.method !== 'PUT') throw new No(405, 'not so');
    if (what.startsWith('pictures/')) {
      const name = what.slice(9);
      if (!PICTURE.test(name)) throw new No(400, 'no such name');
      const bytes = await body(req, MOST.picture);
      if (bytes.toString('latin1', 0, 4) !== 'RIFF' || bytes.toString('latin1', 8, 12) !== 'WEBP') throw new No(400, 'no WebP');
      const all = readdirSync(pictures).reduce((sum, n) => sum + statSync(path.join(pictures, n)).size, 0);
      if (all + bytes.length > MOST.all) throw new No(507, 'full');
      put(path.join(pictures, name), bytes);
      return { kept: name };
    }
    if (what !== 'list') throw nowhere();
    const text = (await body(req, MOST.list)).toString('utf8');
    let list: { list?: unknown } | null;
    try {
      list = JSON.parse(text);
    } catch {
      throw new No(400, 'no JSON');
    }
    if (!list || !checked(list.list, has)) throw new No(400, 'not a list, or a picture of it is not here');
    const news = list.list;
    put(file('list.json'), JSON.stringify(news));
    rmSync(file('link.txt'), { force: true });
    read();
    // (What no card shows any more is gone, a hidden one's pictures first of all.)
    const shown = new Set(news.cards.flatMap((c) => c.pictures.flatMap((p) => [p.small, p.large])));
    const gone = readdirSync(pictures).filter((n) => !shown.has(n));
    for (const n of gone) rmSync(path.join(pictures, n), { force: true });
    return { cards: news.cards.length, gone: gone.length };
  }

  function given(req: IncomingMessage, res: ServerResponse, name: string) {
    if (req.method !== 'GET' && req.method !== 'HEAD') throw new No(405, 'not so');
    const send = (code: number, headers: OutgoingHttpHeaders, what?: Buffer) => {
      res.writeHead(code, { ...HEADERS, ...headers });
      res.end(req.method === 'HEAD' ? undefined : what);
    };
    if (name.startsWith('p/')) {
      const picture = name.slice(2);
      if (!PICTURE.test(picture) || !has(picture)) throw nowhere();
      const from = path.join(pictures, picture);
      // (Its name is of what it shows: it never changes. In the browser's own keep, not in one shared by many.)
      const headers = { 'Content-Type': 'image/webp', 'Content-Length': statSync(from).size, 'Cache-Control': 'private, max-age=31536000, immutable' };
      if (req.method === 'HEAD') return send(200, headers);
      res.writeHead(200, { ...HEADERS, ...headers });
      // (`pipeline`, not `pipe`: whoever leaves halfway leaves no file open.)
      pipeline(createReadStream(from), res, () => {});
      return;
    }
    const one = name === 'list.json' ? kept.list : still.get(name);
    if (!one) throw nowhere();
    const headers = { 'Content-Type': one.type, ETag: one.tag, 'Cache-Control': 'private, no-cache', Vary: 'Accept-Encoding' };
    if (req.headers['if-none-match']?.includes(one.tag)) return send(304, headers);
    if (/\bgzip\b/.test(String(req.headers['accept-encoding'] ?? ''))) return send(200, { ...headers, 'Content-Encoding': 'gzip', 'Content-Length': one.small.length }, one.small);
    send(200, { ...headers, 'Content-Length': one.what.length }, one.what);
  }

  // (`baseUrl`: where Express has it, left out of `url`.)
  return async (req: IncomingMessage & { baseUrl?: string }, res: ServerResponse): Promise<void> => {
    try {
      const at = (req.url ?? '/').split('?')[0]!.slice(1);
      if (at.startsWith('in/')) {
        // (Before a word is said: it may be refused.)
        const told = JSON.stringify(await taken(req, at.slice(3)));
        res.writeHead(200, { ...HEADERS, 'Content-Type': 'application/json', 'Cache-Control': 'no-store' }).end(told);
        return;
      }
      const [first = '', ...rest] = at.split('/');
      if (!CODE.test(first)) return given(req, res, at);
      // (A page still open under its code asks for its list and pictures there.)
      if (rest.join('/')) return given(req, res, rest.join('/'));
      res.writeHead(302, { ...HEADERS, Location: req.baseUrl || '/', 'Cache-Control': 'no-store' }).end();
    } catch (e) {
      if (!(e instanceof No)) console.error('[friends]', e);
      if (res.headersSent) return void res.destroy();
      req.resume();
      const [code, words] = e instanceof No ? [e.code, e.message] : [500, 'something went wrong'];
      res.writeHead(code, { ...HEADERS, 'Content-Type': 'text/plain', 'Cache-Control': 'no-store' }).end(words);
    }
  };
}
