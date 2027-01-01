import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { deflateSync } from 'node:zlib';

import { expect, test, vi } from 'vitest';

import { geotiff } from './earth/read.mjs';
import { foot } from './mountains/foot.mjs';
import { wayFace } from './mountains/grids.mjs';
import { among, ROWS } from './mountains/measure.mjs';
import { belts, fromSea, ground, hollows, latLon, oneWay, peaks, planet, RAD, relief } from './mountains/measures.mjs';
import { near, RANGES, squaresOf } from './mountains/near.mjs';
import { figures, squareOf } from './mountains/ranges.mjs';

// (A second or two alone; past vitest's five while the processor builds.)
vi.setConfig({ testTimeout: 60_000 });

const R = 6371;
/** A planet's heights every so many degrees, told by latitude and longitude. */
const globe = (degrees, of) => {
  const [W, H] = [360 / degrees, 180 / degrees];
  const g = latLon(W, H, new Float32Array(W * H));
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) g.h[j * W + i] = of(g.lat(j), g.lon(i));
  return g;
};
const square = (n, of) => Float32Array.from({ length: n * n }, (_, c) => of(c % n, Math.floor(c / n)));

test('a belt is as long and as wide as it is, round the date line too', () => {
  const g = globe(1, (lat, lon) => (Math.abs(lat) < 5 && Math.abs(lon) > 160 ? 1 : 0));
  const { count, length, width, long } = belts(g.h, g, R);
  expect(count).toBe(1);
  expect(length / (40 * RAD * R)).toBeCloseTo(1, 1);
  expect(width / (10 * RAD * R)).toBeCloseTo(1, 1);
  expect(long).toBe(1);
});

test('a plain is told by how far off its range is', () => {
  // (A rough range down the middle of a wide land, its plain falling a metre a km from it on both sides.)
  const g = globe(0.25, (lat, lon) => {
    const off = (Math.abs(lon) - 2) * RAD * R;
    return Math.abs(lat) > 20 || Math.abs(lon) > 20 ? -4000 : off < 0 ? (Math.round(lon * 4) % 2 ? 3000 : 1500) : 1000 - off;
  });
  const [near, , middle, , , far] = foot(g, R).slice(1).map(([h]) => h);
  expect(near).toBeGreaterThan(middle);
  expect(middle - far).toBeGreaterThan(150);
  expect(middle - far).toBeLessThan(300);
});

test('the sea is as far as it is, and none is counted as land', () => {
  const g = globe(1, (lat, lon) => (Math.abs(lat) < 20 && Math.abs(lon) < 20 ? 100 : -4000));
  const far = fromSea(g, R);
  expect(far[g.W * 90 + 180] / (20 * RAD * R)).toBeCloseTo(1, 1);
  expect(far[0]).toBe(0);
  // (Off a flat coast at 100 m, the sea's floor is no relief: a cliff of 100 m, not of 4,100.)
  expect(Math.max(...relief(g, 1))).toBe(100);
});

test('slopes face one way on a ramp, every way on a cone', () => {
  const all = () => true;
  expect(oneWay(square(35, (x) => 10 * x), 35, 35, 32, all)[0]).toBeCloseTo(1, 6);
  expect(oneWay(square(36, (x, y) => -Math.hypot(x - 17, y - 17)), 36, 36, 33, all)[0]).toBeLessThan(0.02);
});

test('a peak stands over the highest pass to higher ground', () => {
  // Two tops, 900 and 600 m, a pass of 200 m between them: the lower stands 400 m over it.
  const h = Float32Array.from([0, 0, 0, 0, 0, 0, 900, 200, 600, 0, 0, 0, 0, 0, 0]);
  expect(peaks(h, 5, 3, 100)).toEqual([{ at: 8, height: 600, over: 400 }]);
  expect(peaks(h, 5, 3, 401)).toEqual([]);
});

test('a hollow with no way out is found, an open valley is none', () => {
  const pit = square(9, (x, y) => (x === 4 && y === 4 ? 40 : 100));
  expect(hollows(pit, 9, 9)).toEqual({ share: 1 / 81, deep: 60 });
  expect(hollows(square(9, (x, y) => (y === 4 ? 40 + x : 100)), 9, 9).share).toBe(0);
});

test('a planet and a window are told whole', () => {
  // A continent 60 degrees wide at 200 m, a wall of 3,000 m down its middle, 4 degrees across.
  const g = globe(1, (lat, lon) => (Math.abs(lat) < 40 && Math.abs(lon) < 30 ? (Math.abs(lon) < 2 ? 3000 : 200) : -4000));
  const p = planet(g, R);
  expect(p.over).toEqual([p.high, p.high, p.high, p.high, 0]);
  expect(p.high).toBeCloseTo(4 / 60, 2);
  expect(p.belts.count).toBe(1);
  expect(p.belts.length).toBeGreaterThan(3 * p.belts.width);
  expect(p.plain).toBeGreaterThan(0.8);
  // (One wall is too few windows of rugged land to say which way its slopes face.)
  expect(p.windows).toBeLessThan(7);
  expect(p.oneWay).toBeNaN();
  expect(ROWS.every(([, of, tell]) => typeof tell(of(p)) === 'string')).toBe(true);
  const w = ground(square(251, (x, y) => 500 + 300 * Math.cos(x / 5) * Math.cos(y / 5)), 251, 200);
  expect(w.hollows).toBeGreaterThan(0.2);
  expect(w.peaks).toBeGreaterThan(5);
});

test('the middle world, the least and the most; a way goes through one face', () => {
  expect(among([3, NaN, 1, 2], (v) => `${v}`)).toBe('2 (1 to 3)');
  expect(among([NaN], String)).toBe('-');
  expect(wayFace([0, 1, 0])).toEqual([2, 0.5, 0.5]);
  expect(wayFace([0, 0, -1])[0]).toBe(5);
});

test('a window of the real Earth lies as ours do: its middle where told, its first row the northern one, a km as long each way', () => {
  const [lats, lons] = [[50, 0.1, 101], [0, 0.1, 301]].map(([from, by, n]) => Float64Array.from({ length: n }, (_, k) => from + by * k));
  const grid = (of) => ({ lats, lons, h: Float32Array.from({ length: lats.length * lons.length }, (_, c) => of(lats[Math.floor(c / lons.length)], lons[c % lons.length])) });
  const north = squareOf(grid((lat) => 1000 * lat), 55, 15, 100, 2000);
  expect(north.length).toBe(100 * 100);
  expect((north[0] - north[99 * 100]) / 1000).toBeCloseTo(198 / 111.195, 2);
  const cone = squareOf(grid((lat, lon) => 5000 - 10 * 111.195 * Math.hypot(lat - 55, (lon - 15) * Math.cos((lat * Math.PI) / 180))), 55, 15, 100, 2000);
  expect(Math.abs(cone[50 * 100 + 95] - cone[95 * 100 + 50])).toBeLessThan(15);
  const f = figures(north, 100, 2000);
  expect([f.oneWay, f.all].every((v) => v > 0.99)).toBe(true);
  expect(f.hollows).toBe(0);
});

test('a range up close: a ramp is as steep as it is, lit alike all over; a ridge has a lit and a dark side', () => {
  const ramp = near(square(101, (x) => 100 + 200 * Math.tan(20 * RAD) * x), 101, 200);
  expect(ramp.mean).toBeCloseTo(20, 3);
  expect(ramp.over30).toBe(0);
  expect(ramp.relief).toBeCloseTo(49 * 200 * Math.tan(20 * RAD), 0);
  expect(ramp.between).toBeCloseTo(0.5, 2);
  expect(ramp.light).toBeCloseTo(0, 5);
  const ridges = near(square(101, (x) => 100 + 200 * Math.tan(35 * RAD) * Math.abs((x % 20) - 10)), 101, 200);
  expect(ridges.over30).toBeGreaterThan(0.85);
  expect(ridges.light).toBeGreaterThan(0.5);
});

test('the real ranges lie in few square degrees, told by their south-west corners', () => {
  expect(squaresOf(-9.5, -77.5)).toEqual([[-10, -78]]);
  expect(squaresOf(46.45, 7.9)).toEqual([[46, 7], [46, 8]]);
  expect(RANGES.flatMap(([, lat, lon]) => squaresOf(lat, lon)).length).toBe(11);
});

test('a GeoTIFF of 32-bit numbers in tiles, packed with the floats\' predictor, is read as it was written', () => {
  const [wide, high, side] = [20, 18, 16];
  const at = (x, y) => 1000.25 + 7 * x - 3.5 * y;
  const tiles = [[0, 0], [1, 0], [0, 1], [1, 1]].map(([a, b]) => {
    const raw = Buffer.alloc(side * side * 4);
    for (let y = 0; y < side; y++) {
      const row = raw.subarray(4 * y * side, 4 * (y + 1) * side);
      for (let x = 0; x < side; x++) {
        const four = Buffer.alloc(4);
        four.writeFloatBE(at(a * side + x, b * side + y));
        for (let k = 0; k < 4; k++) row[k * side + x] = four[k];
      }
      for (let k = 4 * side - 1; k > 0; k--) row[k] = (row[k] - row[k - 1]) & 255;
    }
    return deflateSync(raw);
  });
  // (Each tag: its number, its type - 3 two bytes, 4 four, 12 eight, a double -, its numbers.)
  const starts = tiles.map((_, k) => 2000 + tiles.slice(0, k).reduce((n, p) => n + p.length, 0));
  const tags = [[256, 3, [wide]], [257, 3, [high]], [258, 3, [32]], [259, 3, [8]], [317, 3, [3]], [322, 3, [side]], [323, 3, [side]], [324, 4, starts], [325, 4, tiles.map((p) => p.length)],
    [339, 3, [3]], [33550, 12, [0.5, 0.25, 0]], [33922, 12, [0, 0, 0, 7, 47, 0]]];
  const head = Buffer.alloc(2000);
  head.write('II');
  head.writeUInt16LE(42, 2);
  head.writeUInt32LE(8, 4);
  head.writeUInt16LE(tags.length, 8);
  let free = 1000;
  tags.forEach(([tag, type, values], k) => {
    const e = 10 + 12 * k;
    const size = { 3: 2, 4: 4, 12: 8 }[type];
    head.writeUInt16LE(tag, e);
    head.writeUInt16LE(type, e + 2);
    head.writeUInt32LE(values.length, e + 4);
    const to = values.length * size <= 4 ? e + 8 : free;
    if (to === free) {
      head.writeUInt32LE(free, e + 8);
      free += values.length * size;
    }
    values.forEach((v, i) => (type === 12 ? head.writeDoubleLE(v, to + 8 * i) : head.writeUIntLE(v, to + size * i, size)));
  });
  const folder = mkdtempSync(join(tmpdir(), 'tiff-'));
  try {
    writeFileSync(join(folder, 'a.tif'), Buffer.concat([head, ...tiles]));
    const g = geotiff(join(folder, 'a.tif'));
    expect([g.wide, g.high, g.west, g.north, g.step, g.stepDown]).toEqual([wide, high, 7, 47, 0.5, 0.25]);
    expect(Array.from(g.values)).toEqual(Array.from({ length: wide * high }, (_, c) => at(c % wide, Math.floor(c / wide))));
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
