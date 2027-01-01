import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { apartNamed, errors, asked, begun, behind, cleared, done, driven, held, sent, timing, whole, whole_of } from './drive.mjs';

/** A folder, with a program that takes its orders and answers `says` to each file of them. */
function copy(t, says) {
  const folder = mkdtempSync(path.join(tmpdir(), 'drive-'));
  writeFileSync(path.join(folder, 'ready'), `pid: ${process.pid}\nprogram: desk\nwho: a test\n`);
  const taken = [];
  const looks = setInterval(() => {
    for (const f of readdirSync(folder).filter((n) => n.endsWith('.orders'))) {
      const at = path.join(folder, f.slice(0, -'.orders'.length));
      renameSync(`${at}.orders`, `${at}.taken`);
      taken.push(readFileSync(`${at}.taken`, 'utf8'));
      if (says) writeFileSync(`${at}.answer`, says);
    }
  }, 5);
  t.after(() => {
    clearInterval(looks);
    rmSync(folder, { recursive: true, force: true });
  });
  return { folder, taken };
}

test('what is asked: orders, or a program opened with its own options', () => {
  const a = asked(['out', 'key W 2', 'screen', '--most=30']);
  assert.deepEqual([a.orders, a.most, a.open, path.isAbsolute(a.folder)], [['key W 2', 'screen'], 30, undefined, true]);
  const o = asked(['out', '--open=desk.exe', '--world=3000', '--who=me']);
  assert.deepEqual([o.open, o.options, o.orders], ['desk.exe', ['--world=3000', '--who=me'], []]);
  assert.throws(() => asked(['--open=desk.exe']));
  const l = asked(['out', '--open=desk.exe', '--do=a.orders', '--world=3000']);
  assert.deepEqual([l.list, l.options, l.most, o.list, o.most], ['a.orders', ['--world=3000'], 900, undefined, 110]);
  assert.throws(() => asked(['out', '--do=a.orders']), /--open/);
});
test('the program built in the place of one named, and the one of before', () => {
  const a = asked(['out', '--build', '--do=a.txt', '--before=before', '--world=3000']);
  assert.deepEqual([a.build, a.before, a.list, a.options, a.orders], ['desk', 'before', 'a.txt', ['--world=3000'], []]);
  assert.deepEqual([asked(['out', '--build=ascended', '--keep=before']).build, asked(['out', '--build', '--keep=before']).keep], ['ascended', 'before']);
  for (const wrong of [['--build', '--open=a.exe'], ['--build=web'], ['--before=a.exe', '--build'], ['--keep=before', '--open=a.exe'], ['--build', '--keep=../up']]) assert.throws(() => asked(['out', ...wrong]), wrong.join(' '));
  assert.equal(apartNamed('look a.png north\nshot F:/pics/b.png view'), 'F:/pics/b.png');
  assert.equal(apartNamed('look a.png "the gate" from 5 m\nshot b.png'), undefined);
});
test('a copy opened for a list begins at its first place, unless its caller chose', () => {
  const list = ['wait settled', 'world 43', 'shot a.png'];
  const said = 'understood: 3 orders\nbegins --world=43\nbegins --from=0,12,60,0,5\nbegins done\n';
  assert.deepEqual(begun(said, ['--world=3000', '--who=me'], list), { options: ['--who=me', '--world=43', '--from=0,12,60,0,5'], list: ['wait settled', 'wait settled', 'shot a.png'] });
  const spot = begun('understood: 1 orders\nbegins --spot=20 5N 6E t0\n', ['--world=3000'], ['spot "20 5N 6E t0"']);
  assert.deepEqual(spot, { options: ['--spot=20 5N 6E t0'], list: ['spot "20 5N 6E t0"'] });
  for (const mine of ['--at=5,6', '--spot=20 5N 6E t0', '--resume']) assert.deepEqual(begun(said, [mine], list), { options: [mine], list });
  assert.deepEqual(begun('understood: 3 orders\n', ['--world=3000'], list), { options: ['--world=3000'], list });
});
test('of a build that failed its errors alone', () => {
  const said = 'warning: unused\n --> a.rs:1\n\nerror[E0425]: no `x`\n --> b.rs:2\n  |\n\n   Compiling desk\nerror: could not compile `desk`\n';
  assert.equal(errors(said), 'error[E0425]: no `x`\n --> b.rs:2\n  |\n\nerror: could not compile `desk`\n');
});
test('what was left for the copy before is no order of the next one', (t) => {
  const folder = mkdtempSync(path.join(tmpdir(), 'drive-'));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  for (const f of ['1766500000000-000000-12.orders', '1766500000000-000001-12.taken', '1766500000000-000001-12.answer', 'orders.txt', 'a.png']) writeFileSync(path.join(folder, f), 'close\n');
  cleared(folder);
  assert.deepEqual(readdirSync(folder).sort(), ['a.png', 'orders.txt']);
});
test('another session timing is known, one\'s own is not in the way', () => {
  const t = { who: 'a', timing: true, started: 1, root: 'F:/other' };
  assert.equal(timing([{ who: 'b', timing: false, started: 1 }, t], 'F:/here'), 'a');
  assert.equal(timing([{ ...t, started: undefined }], 'F:/here'), undefined);
  assert.equal(timing([t], 'F:/other'), undefined);
});
test('a timing that waits for the open copies is known, one that waits for its turn is not one', () => {
  const t = { who: 'a', timing: true, copies: ['b'], root: 'F:/other' };
  assert.equal(held([t], 'F:/here'), 'a');
  assert.deepEqual([{ ...t, copies: [] }, { ...t, copies: undefined }, { ...t, started: 1 }, { ...t, timing: false }].map((x) => held([x], 'F:/here')), Array(4).fill(undefined));
  assert.equal(held([t], 'F:/other'), undefined);
});
test('a copy that holds a turn says how many wait behind it, of this checkout alone', () => {
  const all = [{ who: 'a', started: 1, kept: [7], root: 'F:/here' }, { who: 'b' }, { who: 'c', timing: true }];
  assert.deepEqual([behind(all, 'F:/here'), behind(all, 'F:/other'), behind(all.slice(1), 'F:/here')], [2, 0, 0]);
});
test('its orders are given whole, its answer read, nothing left behind', async (t) => {
  const { folder, taken } = copy(t, 'done 2 of 2\nok      0.10 s  key W\n');
  const { code, answer } = await sent(folder, ['key W', 'screen'], { runs: () => true });
  assert.deepEqual([code, taken, answer.startsWith('done 2')], [0, ['key W\nscreen\n'], true]);
  assert.deepEqual(readdirSync(folder), ['ready']);
});
test('the whole answer in the place of the short one, once asked for', async (t) => {
  const { folder } = copy(t, 'done 1 of 1\n');
  writeFileSync(path.join(folder, 'answer.txt'), 'done 1 of 1\nok      0.10 s  key W\n');
  assert.deepEqual([asked(['out', 'key W', '--whole']).whole, asked(['out', 'key W', '--whole']).orders, asked(['out']).whole], [true, ['key W'], false]);
  assert.equal((await sent(folder, ['key W'], { runs: () => true })).answer, 'done 1 of 1\n');
  const later = Date.now() / 1000 + 60;
  utimesSync(path.join(folder, 'answer.txt'), later, later);
  assert.match((await sent(folder, ['key W'], { runs: () => true, whole: true })).answer, /0\.10 s {2}key W/);
});
test('an order that could not be done, one too long, no program there: told apart', async (t) => {
  assert.equal((await sent(copy(t, '0 of 2 done; the 1st not: click "No such"\n').folder, ['click "No such"', 'screen'], { runs: () => true })).code, 1);
  assert.equal((await sent(copy(t, '').folder, ['wait 100'], { most: 0.1, runs: () => true })).code, 3);
  const { folder } = copy(t, 'done');
  assert.equal(driven(folder, () => false), null);
  // (Its number is a running program's, but none holds the folder: Windows gives a number again.)
  if (process.platform === 'win32') assert.equal(driven(folder), null);
  assert.equal((await sent(folder, ['screen'], { runs: () => false })).code, 2);
  assert.equal((await sent(path.join(folder, 'nowhere'), ['screen'])).code, 2);
});
test('a list done in a copy opened for it ends with its close, once, whatever becomes of it', async (t) => {
  assert.deepEqual(whole(['key W', 'close', '']), ['wait settled', 'key W', '', 'close']);
  // Done, and closed by its last order.
  const a = copy(t, 'done 3 of 3\n');
  assert.deepEqual([await done(a.folder, ['key W'], { runs: () => a.taken.length === 0 }), a.taken.length], [{ code: 0, answer: 'done 3 of 3\n' }, 1]);
  // Still at it: a `close` alone, then ended if it stands there still.
  const b = copy(t, '');
  const ended = [];
  const { code, answer } = await done(b.folder, ['wait 50'], { most: 0.1, closes: 0.1, runs: () => true, ends: (pid) => ended.push(pid) });
  assert.deepEqual([code, ended, b.taken.at(-1)], [3, [process.pid], 'close\n']);
  assert.match(answer, /still at it[^]*it did not close: ended/);
});
test('one that closed by itself is told so', async (t) => {
  const { folder } = copy(t, '');
  writeFileSync(path.join(folder, 'log.txt'), 'a card\nclosed by itself: no order for 180 s\n');
  assert.match((await sent(folder, ['screen'], { runs: () => false })).answer, /closed by itself: no order for 180 s; 'stay 10'/);
});
test('a shared list put in the place of its name', (t) => {
  const from = mkdtempSync(path.join(tmpdir(), 'looks-'));
  t.after(() => rmSync(from, { recursive: true, force: true }));
  writeFileSync(path.join(from, 'aboard.txt'), 'sit "a seat"\nexpect "you" sat\n');
  writeFileSync(path.join(from, 'aloft.txt'), 'do "aboard"\nengine on');
  writeFileSync(path.join(from, 'round.txt'), 'do round');
  assert.deepEqual(whole_of(['do "aloft"', 'close'], from), ['sit "a seat"', 'expect "you" sat', '', 'engine on', 'close']);
  assert.throws(() => whole_of(['do "round"'], from), /it does itself/);
  assert.throws(() => whole_of(['do "boat"'], from), /no list "boat" in rust\/looks: "aboard", "aloft", "round"/);
});
test('the lists kept for all: each is there, and says what it checks', () => {
  const at = path.join(import.meta.dirname, '..', 'looks');
  const all = readdirSync(at);
  assert.ok(all.length >= 6);
  for (const f of all) {
    const text = readFileSync(path.join(at, f), 'utf8');
    assert.ok(text.startsWith('# ') && /^expect /m.test(text), f);
  }
});
