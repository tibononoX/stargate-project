// A small release of the game (releases.ts), as the owner's computer would make and sign it, for the tests.
import { createHash, generateKeyPairSync, sign, type KeyObject } from 'node:crypto';
import { brotliCompressSync, gzipSync } from 'node:zlib';

export const pair = () => generateKeyPairSync('ec', { namedCurve: 'prime256v1' });
export const ours = pair();
export const line = (key: KeyObject) => key.export({ format: 'der', type: 'spki' }).toString('base64');
export const sumOf = (b: Buffer) => createHash('sha256').update(b).digest('hex');
export const HTML = '<link href="/assets/tools/galaxy/page.css"><script type="module" src="/assets/tools/galaxy/page.js"></script>';

type How = 'none' | 'gzip' | 'br';
const PACKS = { none: (b: Buffer) => b, gzip: gzipSync, br: brotliCompressSync };
/** A small release: its list as an object, and its files by their sums, as the owner's computer makes them. */
export function made(number: number, over: Record<string, unknown> = {}) {
  const blobs = new Map<string, Buffer>();
  const file = (name: string, text: string, how: How) => {
    const [raw, packed] = [Buffer.from(text), PACKS[how](Buffer.from(text))];
    blobs.set(sumOf(packed), packed);
    return { path: name, size: raw.length, sum: sumOf(raw), packed: { how, size: packed.length, sum: sumOf(packed) } };
  };
  const list = {
    what: 'release',
    branch: 'live',
    number,
    version: `0.${number}.0`,
    commit: 'a'.repeat(40),
    at: 1,
    news: [{ name: 'Clear ice', says: 'Ice is clear now.' }],
    parts: {
      page: [file('index.html', HTML, 'none'), file('page.js', `page ${number}`, 'br'), file('site_bg.wasm', `the game ${number}`, 'br'), file('sounds/list.json', '["a"]', 'none')],
      game: [file('Stargate Galaxy.exe', `MZ ${number}`, 'gzip'), file('sounds/dhd/a.mp3', 'the same in each', 'none')],
    },
    ...over,
  };
  return { list, blobs };
}
export const signed = (what: unknown, key = ours.privateKey) => {
  const text = JSON.stringify(what);
  return { text, signature: sign('sha256', Buffer.from(text), { key, dsaEncoding: 'ieee-p1363' }).toString('base64') };
};
