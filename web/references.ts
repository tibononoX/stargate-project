// In development, the owner's reference pictures for the camera match (src/tuner/match/), listed and served from a folder of theirs
// outside the repo, named by STARGATE_REFERENCES in web/.env.local (which git ignores: the repo is public, the pictures and the path are
// theirs). The list is the folder's match.json if it has one (names, in order, subfolders allowed), else its pictures. Only pictures, only
// inside that folder, only to a page of this computer. Never in a build: the site has no such address.
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { extname, isAbsolute, relative, resolve } from 'node:path';
import { loadEnv, type Plugin } from 'vite';

const TYPES: Record<string, string> = { '.png': 'image/png', '.webp': 'image/webp', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg' };

/** The file a name stands for in the folder, if it is a picture inside it; else null. */
export function pictureIn(dir: string, name: string): string | null {
  if (!TYPES[extname(name).toLowerCase()] || name.includes('\0')) return null;
  const file = resolve(dir, name);
  const way = relative(resolve(dir), file);
  if (!way || way.startsWith('..') || isAbsolute(way)) return null;
  return file;
}

/** The pictures the folder offers: its match.json's names that are pictures in it, else its own pictures, by name. */
export function listOf(dir: string): string[] {
  const manifest = resolve(dir, 'match.json');
  if (existsSync(manifest)) {
    const names: unknown = JSON.parse(readFileSync(manifest, 'utf8'));
    return Array.isArray(names) ? names.filter((n): n is string => typeof n === 'string' && !!pictureIn(dir, n) && existsSync(pictureIn(dir, n)!)) : [];
  }
  return readdirSync(dir)
    .filter((n) => !!pictureIn(dir, n) && statSync(resolve(dir, n)).isFile())
    .sort((a, b) => a.localeCompare(b, 'en', { numeric: true }));
}

/** Whether a request comes from this computer. */
const local = (host: string | undefined) => !!host && /^(localhost|127\.0\.0\.1|\[::1\])(:\d+)?$/.test(host);

export function references(): Plugin {
  return {
    name: 'stargate-references',
    apply: 'serve',
    configureServer(server) {
      const dir = loadEnv(server.config.mode, server.config.envDir ?? server.config.root, '').STARGATE_REFERENCES;
      server.middlewares.use('/__references', (req, res) => {
        const answer = (code: number, said: string) => {
          res.statusCode = code;
          res.end(said);
        };
        if (req.method !== 'GET' || !local(req.headers.host)) return answer(403, 'no');
        if (!dir || !existsSync(dir)) return answer(404, 'no references');
        const name = decodeURIComponent((req.url ?? '/').split('?')[0]!.replace(/^\/+/, ''));
        if (name === '') {
          res.setHeader('Content-Type', 'application/json');
          return answer(200, JSON.stringify(listOf(dir)));
        }
        const file = pictureIn(dir, name);
        if (!file || !existsSync(file)) return answer(404, 'no such picture');
        res.setHeader('Content-Type', TYPES[extname(file).toLowerCase()]!);
        res.setHeader('Cache-Control', 'no-store');
        res.end(readFileSync(file));
      });
    },
  };
}
