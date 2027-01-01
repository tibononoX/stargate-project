// Two folders of the same list's pictures, before and after (tools/drive.mjs, `--before`): each pair told by how much of it differs and where, those that do on one sheet, before
// at the left, after at the right, in the order they are told.
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { inflateSync } from 'node:zlib';
import { png } from './today/compare.mjs';

/** A colour further apart than so, of 255, is another, than so, plainly another; so small a share of a picture that is, is nothing: specks along leaves (two copies of the same game,
    2026-12-29: 0.3 % at the most, and 0.07 % plainly). */
const OVER = [8, 16];
const ALIKE = [0.005, 0.001];
/** The sheet: each picture no wider than so, so far apart, on such a grey. */
const [WIDE, GAP, GREY] = [800, 8, 24];

/** A picture's size and its rows of red, green and blue: eight bits a colour, not interlaced, as the driven programs write them. */
export function pixels(file) {
  const [width, height, bits, colour, laced] = [file.readUInt32BE(16), file.readUInt32BE(20), file[24], file[25], file[28]];
  const n = { 2: 3, 6: 4 }[colour];
  if (bits !== 8 || !n || laced) throw new Error('not a picture of eight bits a colour');
  const parts = [];
  for (let at = 8; at < file.length; at += 12 + file.readUInt32BE(at)) if (file.toString('latin1', at + 4, at + 8) === 'IDAT') parts.push(file.subarray(at + 8, at + 8 + file.readUInt32BE(at)));
  const rows = inflateSync(Buffer.concat(parts));
  const long = n * width;
  const rgb = Buffer.alloc(3 * width * height);
  let above = Buffer.alloc(long);
  for (let y = 0; y < height; y++) {
    const how = rows[y * (long + 1)];
    const row = rows.subarray(y * (long + 1) + 1, (y + 1) * (long + 1));
    for (let x = how === 0 ? long : 0; x < long; x++) {
      const [a, b, c] = [x < n ? 0 : row[x - n], above[x], x < n ? 0 : above[x - n]];
      row[x] += [0, a, b, (a + b) >> 1, how === 4 ? nearest(a, b, c) : 0][how];
    }
    for (let x = 0; x < width; x++) for (let k = 0; k < 3; k++) rgb[3 * (y * width + x) + k] = row[n * x + k];
    above = row;
  }
  return { width, height, rgb };
}
/** Of the one before, the one above, the one above that: the one nearest to what they foretell (PNG's fourth filter). */
function nearest(a, b, c) {
  const [pa, pb, pc] = [Math.abs(b - c), Math.abs(a - c), Math.abs(a + b - 2 * c)];
  return pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
}

/** What share of two pictures differs, what share plainly, and where the most of it is, in words; another size: all of it. */
export function apart(a, b) {
  if (a.width !== b.width || a.height !== b.height) return { share: 1, plain: 1, where: `another size, ${a.width} x ${a.height} then ${b.width} x ${b.height}` };
  const ninths = new Array(9).fill(0);
  let plain = 0;
  for (let p = 0; p < a.width * a.height; p++) {
    let d = 0;
    for (let k = 0; k < 3; k++) d = Math.max(d, Math.abs(a.rgb[3 * p + k] - b.rgb[3 * p + k]));
    if (d > OVER[1]) plain++;
    if (d > OVER[0]) ninths[3 * Math.floor((3 * Math.floor(p / a.width)) / a.height) + Math.floor((3 * (p % a.width)) / a.width)]++;
  }
  const all = ninths.reduce((s, n) => s + n, 0);
  const most = ninths.indexOf(Math.max(...ninths));
  const [row, column] = [['at the top', 'in the middle', 'at the bottom'][Math.floor(most / 3)], ['left', '', 'right'][most % 3]];
  // (Spread about evenly: all over it.)
  const where = ninths[most] < 0.2 * all ? 'all over it' : `most of it ${row}${column ? `, ${column}` : ''}`;
  return { share: all / (a.width * a.height), plain: plain / (a.width * a.height), where };
}

/** No wider than so, each pixel the mean of those it takes the place of. */
export function smaller({ width, height, rgb }, most) {
  if (width <= most) return { width, height, rgb };
  const [w, h] = [most, Math.max(1, Math.round((height * most) / width))];
  const out = Buffer.alloc(3 * w * h);
  for (let y = 0; y < h; y++) {
    const [t, b] = [Math.floor((y * height) / h), Math.max(Math.floor(((y + 1) * height) / h), Math.floor((y * height) / h) + 1)];
    for (let x = 0; x < w; x++) {
      const [l, r] = [Math.floor((x * width) / w), Math.max(Math.floor(((x + 1) * width) / w), Math.floor((x * width) / w) + 1)];
      const sum = [0, 0, 0];
      for (let j = t; j < b; j++) for (let i = l; i < r; i++) for (let k = 0; k < 3; k++) sum[k] += rgb[3 * (j * width + i) + k];
      for (let k = 0; k < 3; k++) out[3 * (y * w + x) + k] = sum[k] / ((b - t) * (r - l));
    }
  }
  return { width: w, height: h, rgb: out };
}
/** Pairs one under the other. */
export function laid(pairs) {
  const small = pairs.map((pair) => pair.map((p) => smaller(p, WIDE)));
  const width = 3 * GAP + Math.max(...small.map(([a]) => a.width)) + Math.max(...small.map(([, b]) => b.width));
  const height = GAP + small.reduce((sum, [a, b]) => sum + Math.max(a.height, b.height) + GAP, 0);
  const rgb = Buffer.alloc(3 * width * height, GREY);
  const second = 2 * GAP + Math.max(...small.map(([a]) => a.width));
  let top = GAP;
  for (const [a, b] of small) {
    for (const [p, left] of [[a, GAP], [b, second]]) {
      for (let y = 0; y < p.height; y++) p.rgb.copy(rgb, 3 * ((top + y) * width + left), 3 * y * p.width, 3 * (y + 1) * p.width);
    }
    top += Math.max(a.height, b.height) + GAP;
  }
  return { width, height, rgb };
}

/** The pictures of a folder and of those in it, by their names from there. */
export const pictures = (folder) => readdirSync(folder, { recursive: true }).map(String).filter((f) => f.endsWith('.png')).map((f) => f.replaceAll('\\', '/')).sort((a, b) => a.localeCompare(b, 'en', { numeric: true }));

/** Both folders told, a line each pair; `to`, the sheet of those that differ (none do: none); `of`: the pictures of the list, those kept there for another one left out. */
export function compared(before, after, to, of) {
  const [was, is] = [before, after].map((folder) => pictures(folder).filter((f) => !of || of.includes(f)));
  const read = (folder, f) => pixels(readFileSync(path.join(folder, f)));
  const [lines, alike, shown] = [[], [], []];
  // (A picture of one gone wrong is not one of the list's; the pictures of a sheet are on it already.)
  const own = is.filter((f) => was.includes(f) && !/^wrong(-\d+)?\.png$/.test(f) && !(f.includes('/') && is.includes(`${path.posix.dirname(f)}.png`)));
  for (const f of own) {
    const pair = [read(before, f), read(after, f)];
    const { share, plain, where } = apart(...pair);
    if (share < ALIKE[0] && plain < ALIKE[1]) alike.push(f);
    else {
      shown.push(pair);
      lines.push(`${shown.length}. ${f}: ${share < 0.01 ? (100 * share).toFixed(1) : Math.round(100 * share)} % differs, ${where}`);
    }
  }
  if (alike.length) lines.push(`alike: ${alike.join(', ')}`);
  for (const [name, some, others] of [['before', was, is], ['after', is, was]]) {
    const alone = some.filter((f) => !others.includes(f) && !/^wrong/.test(f));
    if (alone.length) lines.push(`${name} alone: ${alone.join(', ')}`);
  }
  if (shown.length) {
    const { width, height, rgb } = laid(shown);
    writeFileSync(to, png(width, height, rgb));
    lines.push(`side by side, before at the left, from the top in that order: ${to}`);
  }
  return `${lines.join('\n')}\n`;
}
