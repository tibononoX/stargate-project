// node --test rust/tools/today/tries.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { changed } from './tries.mjs';

test('a version has its changes, its line ends as they were, and none that is not there once', () => {
  assert.equal(changed('a = 1;\r\nb = 2;\r\n', [['a = 1;\nb', 'a = 3;\nb'], ['b = 2', 'b = $&']]), 'a = 3;\r\nb = $&;\r\n');
  assert.throws(() => changed('x x', [['x', 'y']], 'f'), /f: there 2 times: x/);
  assert.throws(() => changed('x', [['z', 'y']]), /there 0 times/);
});
