// node --test rust/tools/today/compare.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { apart, png } from './compare.mjs';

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
