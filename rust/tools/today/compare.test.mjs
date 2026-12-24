// node --test rust/tools/today/compare.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { deflateSync } from 'node:zlib';
import { apart, png, setsTold, share, unpng } from './compare.mjs';

test('how far two pictures are apart', () => {
  const [a, b] = [Buffer.from([0, 0, 0, 255, 10, 10, 10, 255]), Buffer.from([0, 0, 0, 0, 10, 13, 10, 255])];
  const { mean, at, most, where } = apart(a, b, 2);
  assert.deepEqual([mean, at[0], at[3], most, where], [1 / 2, 1, 1, 3, [1, 0]]);
});

test('a picture begins and ends as a PNG does', () => {
  const p = png(1, 1, Buffer.from([1, 2, 3]));
  assert.equal(p.subarray(1, 4).toString('latin1'), 'PNG');
  assert.equal(p.subarray(-8, -4).toString('latin1'), 'IEND');
});

test('a picture written is read again the same, and one of another making refused', () => {
  const rgb = Buffer.from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
  assert.deepEqual(unpng(png(2, 2, rgb)), { width: 2, height: 2, rgb });
  const [own, rows] = [png(1, 1, Buffer.from([1, 2, 3])), deflateSync(Buffer.from([1, 1, 2, 3]))];
  const long = Buffer.alloc(4);
  long.writeUInt32BE(rows.length);
  assert.throws(() => unpng(Buffer.concat([own.subarray(0, own.indexOf('IDAT') - 4), long, Buffer.from('IDAT'), rows, Buffer.alloc(4)])), /not a picture written by png/);
});

test('two sets of views told: how far apart, how still, what each took', () => {
  const [a, b] = [Buffer.from([0, 0, 0, 9, 9, 9]), Buffer.from([0, 0, 0, 9, 12, 9])];
  const by = apart(a, b, 2, 3);
  assert.deepEqual([by.mean, by.most, by.where, share(by.at), share(by.at, 3)], [0.5, 3, [1, 0], 0.5, 0]);
  const told = setsTold([{ name: 'gate', ...by, before: { still: { mean: 0.01 }, passes: { sky: 1, colour: 2 } }, after: { still: { mean: 0.02 }, passes: { sky: 1.05, colour: 2.5 } } }]);
  assert.match(told, /^gate +mean 0\.5000, worst 3 at 1,0, over 2: 50\.000 %; still 0\.0100 > 0\.0200; 3\.00 > 3\.55 ms \(colour 2\.00 > 2\.50\)$/);
  assert.match(setsTold([{ name: 'sea', ...apart(a, a, 2, 3), before: {}, after: {} }]), /worst 0, over 2: 0\.000 %; still \? > \?; \? > \? ms$/);
});
