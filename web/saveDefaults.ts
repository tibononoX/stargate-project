// In development, the editors' "Save as new defaults" (src/features/SaveDefaults.tsx): what they send is written to a file of src/defaults, part of the game's code from then
// on (src/lib/saved.ts). Only from a page of this very server, only those files, only plain values. Never in a build: the site has no such address.
import { writeFileSync } from 'node:fs';
import type { IncomingMessage } from 'node:http';
import { fileURLToPath } from 'node:url';
import type { Plugin } from 'vite';

export const EDITORS = ['camera', 'style', 'moves', 'horizon', 'sun', 'gateLight', 'textures', 'mix', 'wormhole', 'wormholeSound', 'jumperFlight'] as const;
export type Editor = (typeof EDITORS)[number];
const MOST = 64 * 1024;
const fileOf = (name: Editor) => fileURLToPath(new URL(`./src/defaults/${name}.ts`, import.meta.url));

/** Numbers, words, yes or no, and lists and groups of them. */
export const isPlain = (v: unknown, deep = 0): boolean =>
  typeof v === 'number' ? Number.isFinite(v) : typeof v === 'string' ? v.length < 100 : typeof v === 'boolean' || (deep < 5 && !!v && typeof v === 'object' && Object.values(v).every((of) => isPlain(of, deep + 1)));
export const fileText = (value: object) => `// Written by an editor's "Save as new defaults" (web/saveDefaults.ts): the owner's choices, over the code's own numbers (src/lib/saved.ts).\nexport default ${JSON.stringify(value, null, 2)} as Record<string, unknown>;\n`;
/** Whether a write comes from a page of this server, on this computer. */
export const isOurs = (origin: string | undefined, host: string | undefined) => !!host && /^(localhost|127\.0\.0\.1|\[::1\])(:\d+)?$/.test(host) && origin === `http://${host}`;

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

export function saveDefaults(): Plugin {
  return {
    name: 'save-defaults',
    apply: 'serve',
    configureServer(server) {
      server.middlewares.use('/__defaults', (req, res) => {
        const answer = (code: number, said: string) => {
          res.statusCode = code;
          res.end(said);
        };
        const name = EDITORS.find((e) => req.url === `/${e}`);
        if (req.method !== 'POST' || !name || req.headers['content-type'] !== 'application/json' || !isOurs(req.headers.origin, req.headers.host)) return answer(403, 'no');
        bodyOf(req).then(
          (text) => {
            const value: unknown = JSON.parse(text);
            if (!value || typeof value !== 'object' || Array.isArray(value) || !isPlain(value)) return answer(400, 'not plain values');
            writeFileSync(fileOf(name), fileText(value));
            answer(200, 'saved');
          },
        ).catch((e: unknown) => answer(400, String(e)));
      });
    },
    // (The page that saved them has them already: it isn't made again under the owner's hands. Any page loaded from then on starts from them.)
    hotUpdate({ file }) {
      if (/[\\/]src[\\/]defaults[\\/]\w+\.ts$/.test(file)) return [];
    },
  };
}
