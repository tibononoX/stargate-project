// The Rust program's picture of a view against the game's, pixel by pixel (docs/WEBGPU_PLAN.md, phase 0): the mean difference, what 99.9 % of the pixels
// stay under, the most; and, side by side, the game's, ours, and where they differ, sixteen times brighter. From rust/, after `desk <view> --shot=out/<view>.rgba`:
//   node tools/today/compare.mjs 1km [out/1km.rgba] [trees.rgba: the game's picture with its trees]
// Or our own pictures against our own of before, a folder each as tools/today/light.mjs takes them (the new light's views, rust-plan/15): for each view the mean
// and the worst difference, the share of its pixels more than 2 apart, how still each was, what each took the card; <after>/apart-<view>.png where they differ,
// sixteen times brighter. It ends with 1 where a view is further apart than --worst (1 if not said), and stops where one of the sets lacks a view of the other's:
//   node tools/today/compare.mjs --sets <before> <after> [--worst=2] [view,view]
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { crc32, deflateSync, inflateSync } from 'node:zlib';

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

/** One of `png`'s own read again: its size and its rows (no other's: none of its rows may be filtered). */
export function unpng(file) {
  const [width, height, parts] = [file.readUInt32BE(16), file.readUInt32BE(20), []];
  for (let at = 8; at < file.length; at += 12 + file.readUInt32BE(at)) if (file.toString('latin1', at + 4, at + 8) === 'IDAT') parts.push(file.subarray(at + 8, at + 8 + file.readUInt32BE(at)));
  const [rows, long] = [inflateSync(Buffer.concat(parts)), 3 * width + 1];
  const rgb = Buffer.alloc(3 * width * height);
  for (let y = 0; y < height; y++) {
    if (rows[y * long] !== 0) throw new Error('not a picture written by png()');
    rows.copy(rgb, 3 * width * y, y * long + 1, (y + 1) * long);
  }
  return { width, height, rgb };
}

/** How far two pictures of `n` bytes a pixel are apart: on average, how many pixels by each figure (its greatest colour's), the most and where. */
export function apart(a, b, w, n = 4) {
  const at = new Array(256).fill(0);
  let [sum, most, where] = [0, -1, [0, 0]];
  for (let p = 0; p < a.length; p += n) {
    let d = 0;
    for (let k = 0; k < 3; k++) {
      const e = Math.abs(a[p + k] - b[p + k]);
      sum += e;
      d = Math.max(d, e);
    }
    at[d]++;
    if (d > most) [most, where] = [d, [(p / n) % w, Math.floor(p / n / w)]];
  }
  return { mean: sum / ((3 * a.length) / n), at, most, where };
}
/** The share of the pixels further apart than `over`, of `apart`'s counts. */
export const share = (at, over = 2) => at.reduce((n, c, d) => n + (d > over ? c : 0), 0) / at.reduce((n, c) => n + c, 0);

/** What two sets of views came to, a line a view: `views`, each its name, how far apart (`apart`'s), what was told of it before and after. */
export function setsTold(views) {
  const of = (v, s) => (v === undefined ? '?' : v.toFixed(s));
  const both = (a, b, s) => `${of(a, s)} > ${of(b, s)}`;
  const all = (t) => (t.passes ? Object.values(t.passes).reduce((n, ms) => n + ms, 0) : undefined);
  const line = ({ name, at, mean, most, where, before, after }) => {
    const [was, is] = [before.passes ?? {}, after.passes ?? {}];
    // (Each pass whose time moved by a tenth of a millisecond, where both were timed.)
    const passes = before.passes && after.passes ? Object.keys({ ...was, ...is }).filter((p) => Math.abs((is[p] ?? 0) - (was[p] ?? 0)) >= 0.1) : [];
    const moved = passes.length ? ` (${passes.map((p) => `${p} ${both(was[p], is[p], 2)}`).join(', ')})` : '';
    const worst = most ? `${most} at ${where}` : '0';
    return `${name.padEnd(18)} mean ${mean.toFixed(4)}, worst ${worst}, over 2: ${(100 * share(at)).toFixed(3)} %; still ${both(before.still?.mean, after.still?.mean, 4)}; ${both(all(before), all(after), 2)} ms${moved}`;
  };
  return views.map(line).join('\n');
}
/** Two sets of views compared and told; the names of those further apart than `--worst`. */
export function sets(args) {
  const [worst, [before, after, names]] = [Number(args.find((a) => a.startsWith('--worst='))?.slice(8) ?? 1), args.filter((a) => !a.startsWith('--'))];
  if (!(worst >= 0)) throw new Error('--worst: a number of 255');
  const [was, is] = [before, after].map((f) => JSON.parse(readFileSync(join(f, 'figures.json'), 'utf8')));
  // (Every view either set has a picture of.)
  const views = names?.split(',') ?? [...new Set([was, is].flatMap((s) => Object.keys(s.views).filter((n) => s.views[n].still)))];
  if (!views.length) throw new Error('no picture in either');
  const told = views.map((name) => {
    if (!was.views[name]?.still || !is.views[name]?.still) throw new Error(`${name}: not in both`);
    const [a, b] = [before, after].map((f) => unpng(readFileSync(join(f, `${name}.png`))));
    if (a.width !== b.width || a.height !== b.height) throw new Error(`${name}: ${a.width} x ${a.height} and ${b.width} x ${b.height}`);
    const by = apart(a.rgb, b.rgb, a.width, 3);
    const apartIn = join(after, `apart-${name}.png`);
    if (!by.most) rmSync(apartIn, { force: true });
    else writeFileSync(apartIn, png(a.width, a.height, a.rgb.map((v, k) => Math.min(255, 16 * Math.abs(v - b.rgb[k])))));
    return { name, ...by, before: was.views[name], after: is.views[name] };
  });
  const by = [before, after].map((_, k) => [...new Set(told.map((v) => [v.before, v.after][k].by))].join(', '));
  console.log(`${by.join(' > ')}\n${setsTold(told)}`);
  const off = told.filter((v) => v.most > worst).map((v) => v.name);
  console.log(off.length ? `over ${worst}: ${off.join(', ')}` : `all ${told.length} within ${worst} of 255`);
  return off;
}

if (process.argv[1] === import.meta.filename) {
  if (process.argv[2] === '--sets') process.exitCode = sets(process.argv.slice(3)).length ? 1 : 0;
  else compared(...process.argv.slice(2));
}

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
