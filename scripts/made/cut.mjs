// For the made sounds' fitter (fit.mts): a made sound's frames from `a` to `b` (s) alone, faded out over its last `fade` steps (0: as it is):
//   node scripts/made/cut.mjs <name> <from s> <to s> <fade steps> <out name>
import { readFileSync, writeFileSync } from 'node:fs';
const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
const [name, a, b, fade, out] = [process.argv[2], Number(process.argv[3]), Number(process.argv[4]), Number(process.argv[5]), process.argv[6]];
const m = JSON.parse(readFileSync(`made-${name}.json`, 'utf8'));
const S = m.step, n = Math.round(m.length / S), [ia, ib] = [Math.round(a / S), Math.min(n, Math.round(b / S))];
// (Each of its last `fade` steps so many dB quieter, down to some 30 dB.)
const faded = (s, from) => [...s].map((c, i) => { const j = from + i - (ib - ia - fade); if (fade <= 0 || j < 0 || c === 'A') return c; return ALPHABET[Math.min(ALPHABET.length - 1, ALPHABET.indexOf(c) + Math.round(((j + 1) * 24) / fade / 1.25))]; }).join('');
const noise = m.noise.map((row) => faded(row.slice(ia, ib), 0));
const tones = m.tones.flatMap((t) => {
  const [from, to] = [Math.max(t.at, ia), Math.min(t.at + t.a.length, ib)];
  if (to - from < 2) return [];
  return [{ at: from - ia, f: t.f.length > 1 ? t.f.slice(from - t.at, to - t.at) : t.f, a: faded(t.a.slice(from - t.at, to - t.at), from - ia) }];
});
writeFileSync(`made-${out}.json`, JSON.stringify({ ...m, length: (ib - ia) * S, noise, tones }));
console.log(out, ((ib - ia) * S).toFixed(2), 's,', tones.length, 'tones');
