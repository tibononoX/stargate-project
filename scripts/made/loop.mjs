// For the made sounds' fitter (fit.mts): node scripts/made/loop.mjs <name> <from s> <times> <out name>.
// A loop from a made sound's steady part: its frames from `a` (s) to its end, `tiles` times over; tones held all through it one long tone.
import { readFileSync, writeFileSync } from 'node:fs';
const [name, a, tiles, out] = [process.argv[2], Number(process.argv[3]), Number(process.argv[4]), process.argv[5]];
const m = JSON.parse(readFileSync(`made-${name}.json`, 'utf8'));
const S = m.step, n = Math.round(m.length / S), ia = Math.round(a / S), len = n - ia;
const noise = m.noise.map((row) => row.slice(ia, n).repeat(tiles));
const tones = [];
for (const t of m.tones) {
  const [from, to] = [Math.max(t.at, ia), Math.min(t.at + t.a.length, n)];
  if (to - from < 2) continue;
  const a_ = t.a.slice(from - t.at, to - t.at), f_ = t.f.length > 1 ? t.f.slice(from - t.at, to - t.at) : t.f;
  // (Held all through it, or nearly: one tone round all the tiles.)
  if (from - ia <= 1 && n - to <= 1) { tones.push({ at: 0, f: f_.length > 1 ? Array(tiles).fill(f_).flat() : f_, a: a_.padEnd(len, a_[a_.length - 1]).repeat(tiles) }); continue; }
  for (let k = 0; k < tiles; k++) tones.push({ at: from - ia + k * len, f: f_, a: a_ });
}
writeFileSync(`made-${out}.json`, JSON.stringify({ ...m, length: len * tiles * S, noise, tones, loop: 0.1 }));
console.log(out, (len * tiles * S).toFixed(2), 's,', tones.length, 'tones');
