// The numbers a whole world was drawn by (whole.mjs) against those today's game gave its card for the same view, name by name: those that differ by more than a
// share. From rust/: node tools/today/told.mjs dusk [0.001]
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { places } from './cards.mjs';

const root = resolve(import.meta.dirname, '../..');
const [view, share = '0.001'] = process.argv.slice(2);
const draws = JSON.parse(readFileSync(join(root, 'worlds', view, 'frame.json'), 'utf8')).draws;
const ours = readFileSync(join(root, 'out', `${view}-whole.rgba.frame`));
const short = (v) => `${v.slice(0, 8).map((x) => +x.toPrecision(5)).join(' ')}${v.length > 8 ? ' ..' : ''}`;
for (const p of places().all) {
  // (The land's first: on foot the sky's own are others.)
  const given = [...draws.filter((d) => d.kind !== 'sky'), ...draws].map((d) => d.uniforms[p.name]).find((u) => u);
  if (!given) continue;
  const each = given.v.length / Math.max(1, given.size) / p.columns;
  const now = given.v.map((_, k) => ours[p.whole ? 'readInt32LE' : 'readFloatLE'](p.at + 16 * Math.floor(k / each) + 4 * (k % each)));
  const big = Math.max(1e-9, ...given.v.map(Math.abs));
  const off = Math.max(...given.v.map((v, k) => Math.abs(v - now[k]))) / big;
  if (off > Number(share)) console.log(`${p.name}: ${off.toPrecision(2)}\n  today ${short(given.v)}\n  here  ${short(now)}`);
}
