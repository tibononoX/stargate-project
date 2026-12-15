// In development, Play in 3D's log (src/tuner/camera/debugLog.ts; the owner, 2026-12-15: "In debug mode, the game should write logs and errors to a file you
// can check afterwards when there's issue"): what a page sends while its debug panel is on, written to logs/play3d/<page>.log at the repository's root, one
// line a thing noted. Only from a page of this very server, only into that folder; its files over a week old swept as a new one begins. Never in a build:
// the site has no such address.
import { appendFileSync, existsSync, mkdirSync, readdirSync, statSync, unlinkSync } from 'node:fs';
import type { IncomingMessage } from 'node:http';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Plugin } from 'vite';
import { isOurs } from './saveDefaults.ts';

/** A page's name for its file (debugLog.ts pageName): when it began, and four letters of its own. */
export const PAGE_NAME = /^\d{4}-\d\d-\d\dT\d\d-\d\d-\d\d-[a-z0-9]{4}$/;
/** A sending's most, characters; a file's most, bytes (past it, nothing more is written to it). */
const MOST = 64 * 1024;
export const FILE_MOST = 50 * 1024 * 1024;
/** How long its files are kept, ms. */
export const KEPT_FOR = 7 * 24 * 3600 * 1000;
/** The folder of its files. */
export const LOGS = fileURLToPath(new URL('../logs/play3d/', import.meta.url));

/** The lines a sending makes: each thing noted, as it came, if it is a list of them. */
export function linesOf(text: string): string[] | null {
  const value: unknown = JSON.parse(text);
  if (!Array.isArray(value) || !value.every((e) => !!e && typeof e === 'object' && !Array.isArray(e) && typeof (e as { kind?: unknown }).kind === 'string')) return null;
  return value.map((e) => JSON.stringify(e));
}

/** The files of the folder over `keptFor` old, by their names only: none but its own. */
export function staleIn(names: readonly string[], ageOf: (name: string) => number, keptFor = KEPT_FOR): string[] {
  return names.filter((n) => n.endsWith('.log') && PAGE_NAME.test(n.slice(0, -4)) && ageOf(n) > keptFor);
}

const bodyOf = (req: IncomingMessage) =>
  new Promise<string>((ok, no) => {
    let text = '';
    req.setEncoding('utf8');
    req.on('data', (part: string) => {
      text += part;
      if (text.length > MOST) no(new Error('too long'));
    });
    req.on('end', () => ok(text));
    req.on('error', no);
  });

export function playLog(): Plugin {
  return {
    name: 'play-log',
    apply: 'serve',
    configureServer(server) {
      server.middlewares.use('/__log', (req, res) => {
        const answer = (code: number, said: string) => {
          res.statusCode = code;
          res.end(said);
        };
        const name = (req.url ?? '').replace(/^\//, '');
        if (req.method !== 'POST' || !PAGE_NAME.test(name) || req.headers['content-type'] !== 'application/json' || !isOurs(req.headers.origin, req.headers.host)) return answer(403, 'no');
        bodyOf(req)
          .then((text) => {
            const lines = linesOf(text);
            if (!lines) return answer(400, 'not a list of things noted');
            const file = join(LOGS, `${name}.log`);
            if (!existsSync(file)) {
              mkdirSync(LOGS, { recursive: true });
              const now = Date.now();
              for (const old of staleIn(readdirSync(LOGS), (n) => now - statSync(join(LOGS, n)).mtimeMs)) unlinkSync(join(LOGS, old));
            } else if (statSync(file).size > FILE_MOST) return answer(413, 'full');
            appendFileSync(file, `${lines.join('\n')}\n`);
            answer(200, 'written');
          })
          .catch((e: unknown) => answer(400, String(e)));
      });
    },
  };
}
