// The page served from a folder on this computer alone (tools/web.ps1): node serve.mjs <folder> <port>. Node's own modules only.
// Cross-origin isolation is sent already, as threads will need it (SharedArrayBuffer): it costs nothing while there are none.
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join, normalize, resolve } from 'node:path';

const [dir, port = '8090'] = process.argv.slice(2);
const root = resolve(dir);
const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json', '.mp3': 'audio/mpeg', '.ttf': 'font/ttf', '.txt': 'text/plain; charset=utf-8' };

createServer(async (req, res) => {
  // (Its files by the address they have on the site too.)
  const path = decodeURIComponent(new URL(req.url, 'http://here').pathname).replace(/^\/assets\/tools\/galaxy(?=\/)/, '');
  const file = normalize(join(root, path.endsWith('/') ? `${path}index.html` : path));
  if (!file.startsWith(root)) return res.writeHead(403).end();
  try {
    const body = await readFile(file);
    res.writeHead(200, {
      'Content-Type': types[extname(file)] ?? 'application/octet-stream',
      'Cross-Origin-Opener-Policy': 'same-origin',
      'Cross-Origin-Embedder-Policy': 'require-corp',
      'Cache-Control': 'no-cache',
    });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
}).listen(Number(port), '127.0.0.1', () => console.log(`Stargate Galaxy: http://localhost:${port}/`));
