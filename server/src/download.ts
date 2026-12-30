// The game's download page and its privacy page, for whoever was given their address (docs/RELEASES.md; the owner, 2026-12-29: "so I can distribute it to my friends"; 2026-12-30: "don't
// reference it ofc"): no page of the site leads to them, no search engine keeps them, and nothing public names them.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import express, { type Response } from 'express';
import { HttpError } from './http.js';
import type { Releases } from './releases.js';
import { DAYS } from './runs.js';

// server/src or server/dist -> the pages' own files, and the game's letters.
const REPO = fileURLToPath(new URL('../../', import.meta.url));
const OWN = [path.join(REPO, 'download', 'page'), path.join(REPO, 'rust', 'ui', 'src', 'fonts')];
/** What the web server in front of the site does with the addresses it sees. */
const FRONT = 'The web server in front of it may note the requests it gets, with their address, in a log of its own.';

const part = (html: string, name: string, stays: boolean) => html.replace(new RegExp(`<!--${name}-->([\\s\\S]*?)<!--/${name}-->`), (_all, what: string) => (stays ? what : ''));

export function downloadPages({ sent, own = OWN }: { sent: Releases; own?: string[] }): express.Router {
  const files = new Map(own.filter((d) => existsSync(d)).flatMap((d) => readdirSync(d).map((f) => [f, path.join(d, f)] as const)));
  const page = (name: string) => readFileSync(files.get(name)!, 'utf8');
  const router = express.Router({ caseSensitive: true });
  const give = (res: Response, html: string) => {
    res.setHeader('X-Robots-Tag', 'noindex, nofollow, noarchive');
    res.setHeader('Referrer-Policy', 'no-referrer');
    res.setHeader('Cache-Control', 'no-cache');
    res.type('html').send(html);
  };
  router.get('/', (_req, res) => {
    const l = sent.launcher();
    const html = part(part(page('index.html'), 'ready', l !== null), 'none', l === null);
    give(res, html.replace('{version}', l?.version ?? '').replace('{size}', `${((l?.size ?? 0) / 1e6).toFixed(0)} MB`));
  });
  router.get('/privacy', (_req, res) => give(res, page('privacy.html').replaceAll('{days}', String(DAYS)).replace('{front}', FRONT)));
  router.get('/still/:file', (req, res) => {
    const file = files.get(req.params.file);
    if (!file || !/\.(css|svg|ttf|webp)$/.test(file)) throw new HttpError(404, 'not_found', 'Not found');
    res.setHeader('X-Robots-Tag', 'noindex, noimageindex');
    res.setHeader('Cache-Control', 'public, max-age=3600');
    res.sendFile(path.basename(file), { root: path.dirname(file) });
  });
  return router;
}
