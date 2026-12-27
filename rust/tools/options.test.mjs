// Whether each of our crates is made one way, whatever is asked for (tools/options.mjs). From rust/: node --test tools/options.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { differ, looked, made } from './options.mjs';

const LIBM = 'registry+https://github.com/rust-lang/crates.io-index#libm@0.2.16';
const unit = (pkg, features, dependencies = [], opt = '3') => ({
  pkg_id: pkg,
  features,
  mode: 'build',
  profile: { opt_level: opt },
  target: { kind: ['lib'], name: /([^/#@]+)[#@][^/]*$/.exec(pkg)[1] },
  dependencies: dependencies.map((index) => ({ index })),
});
const ours = (name, ...more) => unit(`path+file:///F:/x/rust/${name}#0.0.0`, [], ...more);

test('a crate whose library has other options is made two ways, and so is all that rests on it', () => {
  const asked = (options) => made([unit(LIBM, options), ours('base', [0]), ours('world', [1])]);
  assert.deepEqual(differ([['a', asked([])], ['b', asked([])]]), []);
  const told = differ([['a', asked([])], ['b', asked(['arch'])]]);
  assert.deepEqual(told.map((t) => [t.crate, t.ways]), [['base', 2], ['world', 2]]);
  assert.deepEqual(told[0].libraries.filter((l) => l.startsWith('libm')), ['libm 0.2.16 [], as in a', 'libm 0.2.16 [arch], as in b']);
});

test('made for a build step and for the game at once is two ways rightly', () => {
  const both = made([ours('rules'), ours('rules', [], '0')]);
  assert.deepEqual(differ([['a', both], ['b', made([ours('rules')])]]), []);
});

test('each of ours is made one way, whatever is asked for', async () => {
  assert.deepEqual(await looked(), []);
});
