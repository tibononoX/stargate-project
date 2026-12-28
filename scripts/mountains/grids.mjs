// The planets' heights as grids to measure (measures.mjs): the game's worlds, from what rust/world/examples/heights/main.rs wrote of them, and the real
// Earth, from what scripts/earth/fetch.mjs brought.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { netcdfVariable } from '../earth/read.mjs';
import { latLon, RAD } from './measures.mjs';

const floats = (path) => {
  const b = readFileSync(path);
  return new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));
};
/** `a=1 b=2` as its names and their values. */
const named = (line, cut) => Object.fromEntries(line.trim().split(cut).map((p) => p.split('=')));

/** What `maps` told of each world, by its seed. */
export function facts(folder) {
  const lines = readFileSync(join(folder, 'maps.txt'), 'utf8').trim().split('\n');
  return new Map(lines.map((l) => [Number(l.split('\t')[0]), named(l.slice(l.indexOf('\t') + 1), '\t')]));
}

/** Which face of the cube a way from the planet's middle goes through, and where on it, 0 to 1 (world::map::ways `way_face`). */
export function wayFace([x, y, z]) {
  const [ax, ay, az] = [x, y, z].map(Math.abs);
  const [face, s, t, m] = ax >= ay && ax >= az ? (x > 0 ? [0, -z, -y, ax] : [1, z, -y, ax])
    : ay >= az ? (y > 0 ? [2, x, z, ay] : [3, x, -z, ay])
      : z > 0 ? [4, x, -y, az] : [5, -x, -y, az];
  return [face, (s / m + 1) / 2, (t / m + 1) / 2];
}
/** Six faces of `size` by `size` heights as a grid by latitude and longitude, its cells `cellKm` wide, each the mean of k by k places in it. */
export function unrolled({ size, h }, radiusKm, cellKm, k) {
  const W = Math.round((2 * Math.PI * radiusKm) / cellKm / 4) * 4;
  const H = W / 2;
  const out = new Float32Array(W * H);
  const at = (v) => Math.min(size - 1, Math.floor(v * size));
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) {
    let sum = 0;
    for (let b = 0; b < k; b++) for (let a = 0; a < k; a++) {
      const [la, lo] = [(90 - ((j + (b + 0.5) / k) * 180) / H) * RAD, (((i + (a + 0.5) / k) * 360) / W - 180) * RAD];
      const [f, s, t] = wayFace([Math.cos(la) * Math.sin(lo), Math.sin(la), Math.cos(la) * Math.cos(lo)]);
      sum += h[(f * size + at(t)) * size + at(s)];
    }
    out[j * W + i] = sum / (k * k);
  }
  return latLon(W, H, out);
}
/** A world's own map: four numbers a cell, its height the first. */
export function mapOf(folder, seed) {
  const all = floats(join(folder, `map_${seed}.cells.f32`));
  return { size: Math.round(Math.sqrt(all.length / 24)), h: all.filter((_, k) => k % 4 === 0) };
}
/** A level of its tiles, each 64 by 64 cells inside a border of one. */
export function tilesOf(folder, seed, level) {
  const [side, whole] = [64, 66];
  const size = 96 * 4 ** level;
  const across = size / side;
  const all = floats(join(folder, `tiles_${seed}_${level}.f32`));
  const h = new Float32Array(6 * size * size);
  for (let k = 0; k < 6 * across * across; k++) {
    const [face, tj, ti] = [Math.floor(k / across / across), Math.floor(k / across) % across, k % across];
    for (let b = 0; b < side; b++) for (let a = 0; a < side; a++) {
      h[(face * size + tj * side + b) * size + ti * side + a] = all[k * whole * whole + (b + 1) * whole + a + 1];
    }
  }
  return { size, h };
}
/** A window of ground: its heights, n by n, and what was told of it. */
export function windowOf(folder, name) {
  return { h: floats(join(folder, `ground_${name}.f32`)), ...named(readFileSync(join(folder, `ground_${name}.txt`), 'utf8'), ' ') };
}

/** The Earth every quarter degree (ETOPO1, its ice's surface; cells of 27.8 km), `by` of its cells together a side. */
export function earth(folder, by = 1) {
  const { shape: [rows, columns], values } = netcdfVariable(join(folder, 'etopo1_quarter.nc'), 'altitude');
  const [W, H] = [columns - 1, rows - 1];
  // (Its rows come from the south pole up; each cell the mean of its four corners.)
  const corner = (j, i) => values[(rows - 1 - j) * columns + i];
  const fine = Float32Array.from({ length: W * H }, (_, c) => {
    const [j, i] = [Math.floor(c / W), c % W];
    return (corner(j, i) + corner(j, i + 1) + corner(j + 1, i) + corner(j + 1, i + 1)) / 4;
  });
  if (by === 1) return latLon(W, H, fine);
  const wide = W / by;
  const h = new Float32Array(wide * (H / by));
  fine.forEach((v, c) => { h[Math.floor(c / W / by) * wide + Math.floor((c % W) / by)] += v / (by * by); });
  return latLon(wide, H / by, h);
}
