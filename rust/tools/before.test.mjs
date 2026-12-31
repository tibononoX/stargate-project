import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { facts, keeps, lacks, read, stretches, sum, takes } from './before.mjs';

/** Orders as the program tells them (desk/src/driven/apart.rs), from a few words each. */
const order = (line) => {
  const [word] = line.split(' ');
  const look = word === 'look';
  const place = /"(\d+ )?\d+N \d+E"/.exec(line);
  return {
    line,
    picture: /\S+\.png/.exec(line)?.[0] ?? null,
    anew: ['look', 'world', 'go', 'be'].includes(word),
    places: ['world', 'go'].includes(word) || Boolean(place),
    timed: look && / at /.test(line),
    on: word === 'world' ? line.slice(6) : (place?.[1]?.trim() ?? null),
    sets: word === 'hour' || (look && / at /.test(line)),
    lasts: word === 'weather',
    still: !['key', 'be'].includes(word),
    gathers: word === 'sheet',
  };
};
const cut = (...lines) => stretches(lines.map(order));

test('what the program says of each order is read, whatever stands round it', () => {
  const said = `understood: 2 orders\r\nbegins --world=43\r\norder ${JSON.stringify(order('world 43'))}\r\norder ${JSON.stringify(order('shot a.png'))}\r\n`;
  assert.deepEqual(facts(said).map((o) => o.line), ['world 43', 'shot a.png']);
  assert.deepEqual(facts('understood: 2 orders\n'), [], 'an older one says nothing of them');
});
test('a look at a place, at its hour, hangs on its world and the weather alone', () => {
  const all = cut('weather off', 'world 43', 'look a.png "5N 6E" at 13', 'look b.png "20 7N 8E" at 14', 'look c.png "20 7N 8E"', 'look d.png "7N 8E" at 9');
  assert.deepEqual(all.map((s) => s.all), [false, false, false, false, true, false]);
  assert.deepEqual(all[2].context, ['weather off', 'world 43']);
  assert.deepEqual(all[3].context, ['weather off'], 'its world is its own');
  assert.equal(all[4].context.length, 4, 'its hour is what those before it left');
  assert.deepEqual(all[5].context, ['weather off', 'world 20']);
});
test('after a hand has done something, all hangs on all before it; a sheet on the pictures it gathers', () => {
  assert.deepEqual(cut('look a.png "20 1N 1E" at 9', 'be "the gate"', 'key W 2', 'shot b.png', 'look c.png "20 2N 2E" at 9').map((s) => s.all), [false, true, true]);
  assert.deepEqual(cut('look a.png "20 1N 1E" at 9', 'look b.png "20 2N 2E" at 9', 'sheet all.png').map((s) => s.all), [false, true]);
});
test('what is taken again is what is lacking, with all before it where it hangs on it', () => {
  const all = cut('world 43', 'look a.png "1N 1E" at 9', 'look b.png "2N 2E" at 9', 'look c.png north', 'look d.png "3N 3E" at 9');
  assert.deepEqual(takes(all, [all[2]]), ['world 43', 'look b.png "2N 2E" at 9']);
  assert.deepEqual(takes(all, [all[1], all[4]]), ['world 43', 'look a.png "1N 1E" at 9', 'world 43', 'look d.png "3N 3E" at 9']);
  assert.deepEqual(takes(all, [all[3], all[4]]), ['world 43', 'look a.png "1N 1E" at 9', 'look b.png "2N 2E" at 9', 'look c.png north', 'world 43', 'look d.png "3N 3E" at 9']);
});
test('kept once taken: lacking again only as its orders, its program, its options or its clock change, or its picture is gone', (t) => {
  const folder = mkdtempSync(path.join(tmpdir(), 'before-'));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const exe = path.join(folder, 'old.exe');
  writeFileSync(exe, 'the old game');
  const by = { exe, sum: sum(exe), options: ['--world=3000'], now: '--now=5' };
  const picture = (f) => writeFileSync(path.join(folder, f), '');
  const [a, b, c] = cut('look a.png "20 1N 1E" at 9', 'look b.png "20 2N 2E" at 9', 'look c.png "20 3N 3E" at 9');
  const lacking = (all, how = by) => {
    const { missing, why } = lacks(folder, read(folder), all, how);
    return [missing.flatMap((s) => s.pictures).join(' '), Boolean(why)];
  };
  assert.deepEqual(lacking([a, b]), ['a.png b.png', false], 'nothing kept yet');
  picture('a.png');
  // (b could not be taken by the old game: tried once more, then never opened for it again; one that fell on its way counts for nothing.)
  keeps(folder, null, [a, b], by, { whole: false, day: '2026-12-31' });
  assert.deepEqual(lacking([a, b]), ['b.png', false]);
  keeps(folder, read(folder), [b], by, { whole: true, day: '2026-12-31' });
  assert.deepEqual(lacking([a, b]), ['b.png', false], 'once is no proof');
  keeps(folder, read(folder), [b], by, { whole: true, day: '2026-12-31' });
  assert.deepEqual(lacking([a, b]), ['', false]);
  assert.deepEqual(lacking([a, b, c]), ['c.png', false], 'a view more, alone');
  const [other] = cut('look a.png "20 1N 1E" at 15');
  assert.deepEqual(lacking([other, b]), ['a.png', false], 'the same name, another view');
  for (const how of [{ options: [] }, { now: '--now=6' }, { sum: 'another' }]) assert.deepEqual(lacking([a, b], { ...by, ...how }), ['a.png b.png', true]);
  assert.deepEqual(lacking([a, b], { ...by, sum: null }), ['', false], 'the program gone, its pictures are still its own');
  // (Taken for another list by the same name: the one it lay over is no longer there.)
  keeps(folder, read(folder), [other], by, { whole: true, day: '2026-12-31' });
  assert.deepEqual([lacking([a, b]), lacking([other, b])], [['a.png', false], ['', false]]);
  rmSync(path.join(folder, 'a.png'));
  assert.deepEqual(lacking([other]), ['a.png', false]);
  // (A list with no picture is done whole, for what it says.)
  assert.equal(lacks(folder, read(folder), cut('world 43', 'here'), by).missing.length, 1);
  mkdirSync(path.join(folder, 'x'));
  assert.ok(read(path.join(folder, 'x')) === null && !existsSync(path.join(folder, 'x', 'kept.json')));
});
