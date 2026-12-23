// The Rust program's picture of a view against the game's, pixel by pixel (docs/WEBGPU_PLAN.md, phase 0): the mean difference, what 99.9 % of the pixels
// stay under, the most; and, side by side, the game's, ours, and where they differ, sixteen times brighter. From rust/, after `desk <view> --shot=out/<view>.rgba`:
//   node tools/today/compare.mjs 1km [out/1km.rgba] [trees.rgba: the game's picture with its trees]
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { crc32, deflateSync } from 'node:zlib';

/** A PNG of rows of red, green and blue. */
export function png(width, height, rgb) {
  const chunk = (name, data) => {
    const out = Buffer.alloc(12 + data.length);
    out.writeUInt32BE(data.length, 0);
    out.write(name, 4, 'latin1');
    data.copy(out, 8);
    out.writeUInt32BE(crc32(out.subarray(4, 8 + data.length)), 8 + data.length);
    return out;
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head.set([8, 2, 0, 0, 0], 8);
  const rows = Buffer.alloc((3 * width + 1) * height);
  for (let y = 0; y < height; y++) rgb.copy(rows, y * (3 * width + 1) + 1, y * 3 * width, (y + 1) * 3 * width);
  return Buffer.concat([Buffer.from('\x89PNG\r\n\x1a\n', 'latin1'), chunk('IHDR', head), chunk('IDAT', deflateSync(rows, { level: 4 })), chunk('IEND', Buffer.alloc(0))]);
}

/** How far two pictures of four bytes a pixel are apart: on average, how many pixels by each figure (its greatest colour's), the most and where. */
export function apart(a, b, w) {
  const at = new Array(256).fill(0);
  let [sum, most, where] = [0, -1, [0, 0]];
  for (let p = 0; p < a.length; p += 4) {
    let d = 0;
    for (let k = 0; k < 3; k++) {
      const e = Math.abs(a[p + k] - b[p + k]);
      sum += e;
      d = Math.max(d, e);
    }
    at[d]++;
    if (d > most) [most, where] = [d, [(p / 4) % w, Math.floor(p / 4 / w)]];
  }
  return { mean: sum / ((3 * a.length) / 4), at, most, where };
}

if (process.argv[1] === import.meta.filename) compared(...process.argv.slice(2));

/** `theirs`: which of the game's pictures of the view: its bare one, or `trees.rgba`, `all.rgba` (shots.mjs). */
function compared(view, ours, theirs = 'picture.rgba') {
  const root = resolve(import.meta.dirname, '../..');
  ours ??= join(root, 'out', `${view}.rgba`);
  const [w, h] = JSON.parse(readFileSync(join(root, 'worlds', view, 'frame.json'), 'utf8')).size;
  const a = readFileSync(join(root, 'worlds', view, theirs));
  const b = readFileSync(ours);
  if (a.length !== b.length) throw new Error(`${a.length} bytes and ${b.length}`);
  const [A, B, D] = [0, 1, 2].map(() => Buffer.alloc(3 * w * h));
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++)
      for (let k = 0; k < 3; k++) {
        const [from, to] = [4 * ((h - 1 - y) * w + x) + k, 3 * (y * w + x) + k];
        [A[to], B[to], D[to]] = [a[from], b[from], Math.min(255, 16 * Math.abs(a[from] - b[from]))];
      }
  const { mean, at: counts, most, where } = apart(a, b, w);
  const under = (share) => {
    let n = 0;
    for (let d = 0; d < 256; d++) if ((n += counts[d]) >= share * w * h) return d;
  };
  const off = counts.reduce((n, c, d) => n + (d > 3 ? c : 0), 0);
  console.log(`${view}: mean ${mean.toFixed(4)} of 255, 99 % at most ${under(0.99)}, 99.9 % at most ${under(0.999)}, most ${most} at ${where[0]}, ${h - 1 - where[1]}; ${off} pixels over 3 (${((100 * off) / (w * h)).toFixed(3)} %)`);
  const out = join(root, 'out');
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, `${view}-game.png`), png(w, h, A));
  writeFileSync(join(out, `${view}-rust.png`), png(w, h, B));
  writeFileSync(join(out, `${view}-apart.png`), png(w, h, D));
  // (The game's on the left, ours on the right, each at half its size.)
  const [hw, hh] = [w >> 1, h >> 1];
  const side = Buffer.alloc(3 * 2 * hw * hh);
  [A, B].forEach((from, s) => {
    for (let y = 0; y < hh; y++) for (let x = 0; x < hw; x++) for (let k = 0; k < 3; k++) side[3 * (y * 2 * hw + s * hw + x) + k] = [0, 1].reduce((n, j) => n + from[3 * ((2 * y + j) * w + 2 * x) + k] + from[3 * ((2 * y + j) * w + 2 * x + 1) + k], 0) / 4;
  });
  writeFileSync(join(out, `${view}-side.png`), png(2 * hw, hh, side));
}
