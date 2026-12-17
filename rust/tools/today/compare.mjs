// The Rust program's picture of a view against the game's, pixel by pixel (docs/WEBGPU_PLAN.md, phase 0): the mean difference, what 99.9 % of the pixels
// stay under, the most; and, side by side, the game's, ours, and where they differ, sixteen times brighter. From rust/, after `desk <view> --shot=out/<view>.rgba`:
//   node tools/today/compare.mjs 1km [out/1km.rgba]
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

if (process.argv[1] === import.meta.filename) compared(...process.argv.slice(2));

function compared(view, ours) {
  const root = resolve(import.meta.dirname, '../..');
  ours ??= join(root, 'out', `${view}.rgba`);
  const [w, h] = JSON.parse(readFileSync(join(root, 'worlds', view, 'frame.json'), 'utf8')).size;
  const a = readFileSync(join(root, 'worlds', view, 'picture.rgba'));
  const b = readFileSync(ours);
  if (a.length !== b.length) throw new Error(`${a.length} bytes and ${b.length}`);
  const [A, B, D] = [0, 1, 2].map(() => Buffer.alloc(3 * w * h));
  const counts = new Array(256).fill(0);
  let sum = 0;
  let most = [0, 0, 0];
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const from = 4 * ((h - 1 - y) * w + x);
      const to = 3 * (y * w + x);
      let d = 0;
      for (let k = 0; k < 3; k++) {
        A[to + k] = a[from + k];
        B[to + k] = b[from + k];
        const e = Math.abs(a[from + k] - b[from + k]);
        sum += e;
        d = Math.max(d, e);
        D[to + k] = Math.min(255, 16 * e);
      }
      counts[d]++;
      if (d > most[0]) most = [d, x, y];
    }
  const under = (share) => {
    let n = 0;
    for (let d = 0; d < 256; d++) if ((n += counts[d]) >= share * w * h) return d;
  };
  const off = counts.reduce((n, c, d) => n + (d > 3 ? c : 0), 0);
  console.log(`${view}: mean ${(sum / (3 * w * h)).toFixed(4)} of 255, 99 % at most ${under(0.99)}, 99.9 % at most ${under(0.999)}, most ${most[0]} at ${most[1]}, ${most[2]}; ${off} pixels over 3 (${((100 * off) / (w * h)).toFixed(3)} %)`);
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
