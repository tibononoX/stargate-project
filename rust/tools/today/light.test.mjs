// node --test rust/tools/today/light.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { listed, sized, table, upright } from './light.mjs';

test('the new light has its sixteen views, each named once, and one is taken again by its name', () => {
  const text = readFileSync(new URL('light.views', import.meta.url), 'utf8');
  const all = listed(text);
  assert.deepEqual([...new Set(all.map((v) => Number(v[0].slice(0, 2))))], Array.from({ length: 16 }, (_, k) => k + 1));
  assert.equal(all.length, text.split(/\r?\n/).filter((l) => /^\d/.test(l)).length);
  assert.deepEqual(listed(text, [all[6][0]]), [all[6]]);
  assert.throws(() => listed(text, ['99-nowhere']), /no view 99-nowhere/);
});

test('a picture off the card is turned upright, its fourth number left out', () => {
  assert.deepEqual([...upright(Buffer.from([1, 2, 3, 0, 4, 5, 6, 0]), [1, 2])], [4, 5, 6, 1, 2, 3]);
  assert.equal(sized(Buffer.from([1, 2, 3, 0, 1, 2, 4, 0]), 'gate', [1, 2]).length, 8);
  assert.throws(() => sized(Buffer.from([1, 2, 3, 0, 1, 2, 3, 9]), 'gate', [1, 2]), /gate: one colour all over/);
  assert.throws(() => sized(Buffer.alloc(8), 'gate', [2, 2]), /gate: 8 bytes, not a picture of 2 x 2/);
});

test('the table has a view a row, its slowest passes first', () => {
  const told = table({ views: { gate: { passes: { sky: 0.5, colour: 3, dots: 0.1 }, still: { mean: 0.0123, worst: 4 } }, sea: {} } }, new Map([['gate', 'gate   0,14  10 1.7,0,-6 on=foot']]));
  assert.deepEqual(told.split('\n').slice(2), ['| gate | `0,14 10 1.7,0,-6 on=foot` | 3.60 | colour 3.00, sky 0.50, dots 0.10 | 0.012, 4 |', '| sea |  |  |  |  |']);
});
