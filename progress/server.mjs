// The friends' page: what came into the game, for whoever has the link (docs/FRIENDS_PAGE.md; the owner, 2026-12-26: "only people with the link should be able
// to open it"). A small server of its own, apart from the game's site, with nothing but Node: it keeps a list and its pictures, sent by the owner's computer (scripts/progress.mjs),
// and gives them under the link alone. Whatever else is asked for is not there, and it doesn't say why.
//   DATA_DIR  where they are kept          KEY_SHA256  the sender's key, by its SHA-256 alone          PORT          FONTS  the letters' folder
import { createHash, timingSafeEqual } from 'node:crypto';
import { createReadStream, existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import path from 'node:path';
import { pipeline } from 'node:stream';
import { pathToFileURL } from 'node:url';
import { gzipSync } from 'node:zlib';

export const LINK = /^[A-Za-z0-9_-]{22,64}$/;
export const PICTURE = /^[a-z0-9]{1,40}(-[a-z0-9]{1,8}){0,3}\.webp$/;
const MB = 1 << 20;
/** The largest picture and list taken, and all the pictures together. */
export const MOST = { picture: 2 * MB, list: 4 * MB, all: 600 * MB };

const HEADERS = {
  'Content-Security-Policy': "default-src 'none'; img-src 'self'; style-src 'self'; script-src 'self'; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
  // (No search engine keeps it, and no page it leads to is told its address.)
  'X-Robots-Tag': 'noindex, nofollow, noarchive, noimageindex',
  'Referrer-Policy': 'no-referrer',
  'X-Content-Type-Options': 'nosniff',
  'Strict-Transport-Security': 'max-age=31536000',
  'Cross-Origin-Resource-Policy': 'same-origin',
};
const sha = (what) => createHash('sha256').update(what).digest();
/** Compared in a time that says nothing of how much of it is right. */
const same = (a, b) => timingSafeEqual(sha(a), sha(b));

class No extends Error {
  constructor(code, words) {
    super(words);
    this.code = code;
  }
}
async function body(req, most) {
  const parts = [];
  let size = 0;
  // (Read to its end and not kept, where it is too large: a line cut short tells the sender nothing.)
  for await (const p of req) {
    size += p.length;
    if (size <= most) parts.push(p);
  }
  if (size > most) throw new No(413, 'too large');
  return Buffer.concat(parts);
}
/** Written beside, then put in its place: whoever reads it finds it whole. */
function put(file, what) {
  writeFileSync(`${file}.part`, what);
  renameSync(`${file}.part`, file);
}

/** What a list may be: cards of words and pictures, those kept. Anything else is refused, whole. */
export function checked(list, has) {
  const word = (v, most) => typeof v === 'string' && v.length <= most;
  const picture = (p) => PICTURE.test(p?.small) && PICTURE.test(p?.large) && [p.size?.[0], p.size?.[1]].every((n) => Number.isInteger(n) && n > 0) && has(p.small) && has(p.large);
  const card = (c) => word(c?.id, 40) && Number.isInteger(c.at) && word(c.area, 60) && word(c.says, 1000) && typeof c.live === 'boolean' && Array.isArray(c.names) && c.names.every((n) => word(n, 200)) && Array.isArray(c.pictures) && c.pictures.every(picture);
  const live = list?.live === null || (Number.isInteger(list?.live?.at) && typeof list.live.next === 'boolean');
  return live && Array.isArray(list?.areas) && list.areas.every((a) => word(a, 60)) && Array.isArray(list.cards) && list.cards.every(card);
}

export function site({ dir, key, fonts, page = path.join(import.meta.dirname, 'page') }) {
  if (!/^[0-9a-f]{64}$/.test(key ?? '')) throw new Error('KEY_SHA256: the SHA-256 of the sender\'s key, 64 letters and figures');
  const pictures = path.join(dir, 'pictures');
  mkdirSync(pictures, { recursive: true });
  const own = Buffer.from(key, 'hex');
  const kept = { link: '', list: null };
  const file = (name) => path.join(dir, name);
  const packed = (type, what) => ({ type, what, small: gzipSync(what), tag: `"${sha(what).toString('hex').slice(0, 20)}"` });
  const read = () => {
    kept.link = existsSync(file('link.txt')) ? readFileSync(file('link.txt'), 'utf8').trim() : '';
    kept.list = existsSync(file('list.json')) ? packed('application/json; charset=utf-8', readFileSync(file('list.json'))) : null;
  };
  read();
  const TYPES = { html: 'text/html; charset=utf-8', css: 'text/css; charset=utf-8', js: 'text/javascript; charset=utf-8', ttf: 'font/ttf', svg: 'image/svg+xml' };
  const still = new Map();
  for (const from of [page, fonts].filter(Boolean)) {
    for (const name of readdirSync(from)) {
      const type = TYPES[name.split('.').pop()];
      if (type) still.set(name === 'index.html' ? '' : name, packed(type, readFileSync(path.join(from, name))));
    }
  }
  const has = (name) => existsSync(path.join(pictures, name));

  async function taken(req, what) {
    const told = /^Bearer (.+)$/.exec(req.headers.authorization ?? '')?.[1] ?? '';
    // (Said to be nowhere, as anything else is: that there is a door here is nobody's business.)
    if (!told || !timingSafeEqual(sha(told), own)) throw new No(404, 'not found');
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
    if (what === 'list') {
      let told;
      try {
        told = JSON.parse(await body(req, MOST.list));
      } catch (e) {
        throw e instanceof No ? e : new No(400, 'no JSON');
      }
      if (!LINK.test(told?.link) || !checked(told.list, has)) throw new No(400, 'not a list, or a picture of it is not here');
      put(file('list.json'), JSON.stringify(told.list));
      put(file('link.txt'), told.link);
      read();
      // (What no card shows any more is gone, a hidden one's pictures first of all.)
      const shown = new Set(told.list.cards.flatMap((c) => c.pictures.flatMap((p) => [p.small, p.large])));
      const gone = readdirSync(pictures).filter((n) => !shown.has(n));
      for (const n of gone) rmSync(path.join(pictures, n), { force: true });
      return { cards: told.list.cards.length, gone: gone.length };
    }
    throw new No(404, 'not found');
  }

  function given(req, res, name) {
    if (!['GET', 'HEAD'].includes(req.method)) throw new No(405, 'not so');
    const send = (code, headers, what) => {
      res.writeHead(code, { ...HEADERS, ...headers });
      res.end(req.method === 'HEAD' ? undefined : what);
    };
    const picture = name.startsWith('p/') ? name.slice(2) : '';
    if (picture) {
      if (!PICTURE.test(picture) || !has(picture)) throw new No(404, 'not found');
      const from = path.join(pictures, picture);
      // (Its name is of what it shows: it never changes. In the browser's own keep, not in one shared by many.)
      res.writeHead(200, { ...HEADERS, 'Content-Type': 'image/webp', 'Content-Length': statSync(from).size, 'Cache-Control': 'private, max-age=31536000, immutable' });
      if (req.method === 'HEAD') return res.end();
      // (`pipeline`, not `pipe`: whoever leaves halfway leaves no file open.)
      return pipeline(createReadStream(from), res, () => {});
    }
    const one = name === 'list.json' ? kept.list : still.get(name);
    if (!one) throw new No(404, 'not found');
    const headers = { 'Content-Type': one.type, ETag: one.tag, 'Cache-Control': 'private, no-cache', Vary: 'Accept-Encoding' };
    if (req.headers['if-none-match']?.includes(one.tag)) return send(304, headers);
    if (/\bgzip\b/.test(req.headers['accept-encoding'] ?? '')) return send(200, { ...headers, 'Content-Encoding': 'gzip', 'Content-Length': one.small.length }, one.small);
    return send(200, { ...headers, 'Content-Length': one.what.length }, one.what);
  }

  const server = createServer(async (req, res) => {
    try {
      const at = (req.url ?? '/').split('?')[0].slice(1);
      if (at === 'health') return res.writeHead(200, { ...HEADERS, 'Content-Type': 'text/plain' }).end('ok');
      if (at.startsWith('in/')) {
        // (Before a word is said: it may be refused.)
        const told = JSON.stringify(await taken(req, at.slice(3)));
        return res.writeHead(200, { ...HEADERS, 'Content-Type': 'application/json', 'Cache-Control': 'no-store' }).end(told);
      }
      const [link, ...rest] = at.split('/');
      if (!kept.link || !same(link, kept.link)) throw new No(404, 'not found');
      // (The page's own files are asked for beside it.)
      if (!rest.length) return res.writeHead(308, { ...HEADERS, Location: `/${kept.link}/` }).end();
      given(req, res, rest.join('/'));
    } catch (e) {
      if (!(e instanceof No)) console.error(e);
      if (res.headersSent) return res.destroy();
      req.resume();
      res.writeHead(e instanceof No ? e.code : 500, { ...HEADERS, 'Content-Type': 'text/plain', 'Cache-Control': 'no-store' }).end(e instanceof No ? e.message : 'something went wrong');
    }
  });
  server.requestTimeout = 90_000;
  return server;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { DATA_DIR = './data', KEY_SHA256, PORT = '8000', FONTS = path.join(import.meta.dirname, '..', 'rust', 'ui', 'src', 'fonts') } = process.env;
  const server = site({ dir: DATA_DIR, key: KEY_SHA256, fonts: FONTS });
  server.listen(Number(PORT), () => console.log(`the friends' page, port ${PORT}`));
  for (const s of ['SIGTERM', 'SIGINT']) process.on(s, () => server.close(() => process.exit(0)));
}
