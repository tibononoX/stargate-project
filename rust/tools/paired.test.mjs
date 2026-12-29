import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { deflateSync } from 'node:zlib';
import { apart, compared, pixels, smaller } from './paired.mjs';
import { png } from './today/compare.mjs';

const [W, H] = [30, 18];
/** A picture whose every pixel is told by its place. */
function drawn(of, [w, h] = [W, H]) {
  const rgb = Buffer.alloc(3 * w * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) rgb.set(of(x, y), 3 * (y * w + x));
  return { width: w, height: h, rgb };
}
const land = (x, y) => [(7 * x) % 256, (11 * y) % 256, (x * y) % 256];

test('a picture is read whatever its rows are filtered by', () => {
  const was = drawn(land);
  const whole = png(W, H, was.rgb);
  assert.deepEqual(pixels(whole), was);
  // Its rows by each of the five filters in turn, as an encoder that picks the best writes them.
  const rows = [];
  for (let y = 0; y < H; y++) {
    const how = y % 5;
    const at = (x, up) => (x < 0 || y - up < 0 ? 0 : was.rgb[3 * W * (y - up) + x]);
    const row = Buffer.alloc(3 * W);
    for (let x = 0; x < 3 * W; x++) {
      const [a, b, c] = [at(x - 3, 0), at(x, 1), at(x - 3, 1)];
      const [pa, pb, pc] = [Math.abs(b - c), Math.abs(a - c), Math.abs(a + b - 2 * c)];
      const by = [0, a, b, (a + b) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? b : c][how];
      row[x] = (at(x, 0) - by) & 255;
    }
    rows.push(Buffer.from([how]), row);
  }
  const data = deflateSync(Buffer.concat(rows));
  const begins = whole.indexOf('IDAT') - 4;
  const chunk = Buffer.concat([Buffer.alloc(4), Buffer.from('IDAT'), data, Buffer.alloc(4)]);
  chunk.writeUInt32BE(data.length, 0);
  assert.deepEqual(pixels(Buffer.concat([whole.subarray(0, begins), chunk, whole.subarray(whole.indexOf('IEND') - 4)])), was);
});
test('how much of a pair differs, and where the most of it is', () => {
  const was = drawn(land);
  assert.equal(apart(was, drawn(land)).share, 0);
  assert.equal(apart(was, drawn((x, y) => land(x, y).map((v) => Math.min(255, v + 8)))).share, 0, 'less than one sees');
  const corner = apart(was, drawn((x, y) => (x >= 20 && y < 6 ? [255 - land(x, y)[0], 255, 255] : land(x, y))));
  assert.ok(Math.abs(corner.share - 1 / 9) < 0.01 && corner.plain === corner.share && corner.where === 'most of it at the top, right', JSON.stringify(corner));
  const faint = apart(was, drawn((x, y) => land(x, y).map((v) => (v < 128 ? v + 12 : v - 12))));
  assert.deepEqual([faint.share, faint.plain], [1, 0], 'seen, not plainly');
  assert.equal(apart(was, drawn(() => [255, 0, 255])).where, 'all over it');
  assert.match(apart(was, drawn(land, [10, 6])).where, /another size, 30 x 18 then 10 x 6/);
  assert.deepEqual([smaller(was, 10).width, smaller(was, 10).height], [10, 6]);
});
test('two folders told in a line each pair, those that differ alone on a sheet', (t) => {
  const folder = mkdtempSync(path.join(tmpdir(), 'paired-'));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const put = (name, { width, height, rgb }) => {
    mkdirSync(path.dirname(path.join(folder, name)), { recursive: true });
    writeFileSync(path.join(folder, name), png(width, height, rgb));
  };
  for (const of of ['before', 'after']) {
    put(`${of}/same.png`, drawn(land));
    put(`${of}/hours/1 6 h.png`, drawn(land));
    put(`${of}/hours.png`, drawn(land));
  }
  put('before/a.png', drawn(land));
  put('after/a.png', drawn((x, y) => (y < 9 ? land(x, y) : [255, 255, 255])));
  put('after/new.png', drawn(land));
  put('after/wrong.png', drawn(land));
  const to = path.join(folder, 'compared.png');
  const said = compared(path.join(folder, 'before'), path.join(folder, 'after'), to);
  assert.match(said, /^1\. a\.png: \d+ % differs, most of it at the bottom/);
  assert.match(said, /^alike: hours\.png, same\.png$/m);
  assert.match(said, /^after alone: new\.png$/m);
  const sheet = pixels(readFileSync(to));
  assert.deepEqual([sheet.width, sheet.height], [2 * W + 24, H + 16], 'one pair');
});
