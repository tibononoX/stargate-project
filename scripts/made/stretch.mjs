// For the made sounds' fitter (fit.mts): node scripts/made/stretch.mjs <name> <from s> <to s> <new end s> <out name>.
// Draws a made sound's frames from `a` to `b` (s) out to end at `to` (s): its noise's cells and its tones' steps, each new step the nearest old one.
import { readFileSync, writeFileSync } from 'node:fs';
const [name, a, b, to, out] = [process.argv[2], Number(process.argv[3]), Number(process.argv[4]), Number(process.argv[5]), process.argv[6]];
const m = JSON.parse(readFileSync(`made-${name}.json`, 'utf8'));
const S = m.step, n = Math.round(m.length / S);
const [ia, ib, it] = [Math.round(a / S), Math.round(b / S), Math.round(to / S)];
const total = n + (it - ib);
const old = (j) => (j < ia ? j : j < it ? ia + Math.floor(((j - ia) * (ib - ia)) / (it - ia)) : ib + (j - it));
const noise = m.noise.map((row) => Array.from({ length: total }, (_, j) => row[old(j)] ?? 'A').join(''));
const tones = m.tones.map((t) => {
  const first = Array.from({ length: total }, (_, j) => j).find((j) => old(j) >= t.at) ?? total;
  const len = t.a.length;
  const js = Array.from({ length: total - first }, (_, k) => first + k).filter((j) => old(j) - t.at < len);
  return { at: first, f: t.f.length > 1 ? js.map((j) => t.f[old(j) - t.at]) : t.f, a: js.map((j) => t.a[old(j) - t.at]).join('') };
}).filter((t) => t.a.length >= 2);
writeFileSync(`made-${out}.json`, JSON.stringify({ ...m, length: total * S, noise, tones }));
console.log(out, 'from', m.length.toFixed(2), 'to', (total * S).toFixed(2), 's');
