import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test } from 'vitest';
import { asked, brief, ended, long, timeTold, turnedOut, what } from './turnTold.mjs';

const d = (purpose, seconds, more = {}) => ({ who: 'sea', purpose, started: 1000, ended: 1000 + seconds * 1000, code: 0, ...more });

// (The same words as rust/overview/tests/guess.rs: the owner's overview and this one read them alike.)
test('the time a session tells is read from its words', () => {
  for (const [words, seconds] of [
    ['The sea measured: two minutes', 120],
    ['ten views before and after, some four minutes', 240],
    ['its tests; under a minute', 60],
    ['half a minute', 30],
    ['one start each, a minute and a half', 90],
    ['two and a half minutes', 150],
    ['Two minutes and a half.', 150],
    ['two or three minutes', 150],
    ['two to three minutes', 150],
    ['up to four minutes, closed by itself', 240],
    ['a hidden window, ten seconds', 10],
    ['some 3 min', 180],
    ['a view of ten seconds, 1.5 minutes in all', 90],
    ['an hour and a quarter', 4500],
    ['its tests, 45 s', 45],
    ['built, 1 min 55 s', 115],
    ['the long tests; last, 1 h 5 min', 3900],
    ['all of it, 2 h', 7200],
  ]) expect(timeTold(words), words).toBe(1000 * seconds);
  for (const words of [undefined, '', 'A first and a second look', 'Pictures at the hour of the shot', 'some minutes', 'The levels hour by hour', '0 minutes', 'the key h alone', 'the sea\'s, one\'s own']) expect(timeTold(words), words).toBeUndefined();
});

test("what a turn is for is said without its time, in the title of the game's window", () => {
  expect(what('Steep scree looked at on two slopes, merged: a minute and a half')).toBe('Steep scree looked at on two slopes, merged');
  expect(what('Walking on slopes; under a minute')).toBe('Walking on slopes');
  expect(what('The sea, then its foam')).toBe('The sea, then its foam');
  expect(what('Pictures in two minutes')).toBe('Pictures in two minutes');
  expect(what(undefined)).toBe('');
});

test('a session whose times are off is told by how much, one near enough or new is told nothing', () => {
  const slow = [d('one minute', 90), d('two minutes', 300), d('two minutes', 200), d('two minutes', 240)];
  const me = { who: 'sea', purpose: 'The waves: a minute and a half' };
  expect(turnedOut(slow, me)).toEqual({ times: 2, of: 4 });
  expect(asked(slow, me)).toContain('your last 4 turns took 2.0 times as long as you told: this one, told 1 min 30 s, takes some 3 min by that');
  expect(asked(slow.slice(0, 2), me)).toBeUndefined();
  expect(asked([d('one minute', 70), d('one minute', 50), d('one minute', 60)], me)).toBeUndefined();
  expect(asked([d('one minute', 20), d('one minute', 30), d('one minute', 25)], me)).toContain('0.4 times');
  expect(asked(slow, { who: 'sea', purpose: 'The waves' })).toBeUndefined();
  // Its last eight alone, and those of the same sort: none that failed or stayed open, no timing beside other jobs, nobody else's.
  const other = [d('one minute', 600, { code: 1 }), d('one minute', 600, { kept: true }), d('one minute', 600, { timing: true }), d('one minute', 600, { who: 'land' })];
  expect(turnedOut([...Array(9).fill(d('one minute', 600)), ...Array(8).fill(d('one minute', 60)), ...other], me)).toEqual({ times: 1, of: 8 });
  expect(asked([...slow, ...other], { ...me, who: 'land' })).toBeUndefined();
});

test('a turn that ends says how long it took beside what was told', () => {
  expect([4000, 58_000, 60_000, 131_000].map(long)).toEqual(['5 s', '1 min', '1 min', '2 min 10 s']);
  expect(ended({ purpose: 'two minutes', started: 0 }, 250_000)).toBe('[turn] it took 4 min 10 s, you had told 2 min');
  expect(ended({ purpose: 'The waves', started: 0 }, 61_000)).toContain('it took 1 min: tell that, last in --for');
});

test('for real: a turn says both, as it is asked for and as it ends', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'told-'));
  try {
    writeFileSync(path.join(at, 'done.jsonl'), Array(3).fill(`${JSON.stringify(d('one minute', 180))}\n`).join(''));
    const out = execFileSync(process.execPath, [path.join(import.meta.dirname, 'turn.mjs'), '--who=sea', '--for=The waves, a minute', '--', process.execPath, '-e', ''], { env: { ...process.env, STARGATE_TURNS: at }, encoding: 'utf8' });
    expect(out).toContain('your last 3 turns took 3.0 times as long as you told');
    expect(out).toMatch(/it took \d+ s, you had told 1 min\n/);
  } finally {
    rmSync(at, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
}, 30_000);

test('a job is short by what it tells, put right by how its session\'s last ones turned out', () => {
  const me = (purpose, more = {}) => ({ who: 'sea', kind: 'tests', purpose, ...more });
  const past = (times) => [1, 2, 3].map(() => ({ who: 'sea', kind: 'tests', code: 0, purpose: 'x, one minute', started: 0, ended: times * 60_000 }));
  expect(brief([], me('The tests, 40 seconds'))).toBe(true);
  expect(brief([], me('The tests, a minute'))).toBe(true);
  expect([brief([], me('The tests, two minutes')), brief([], me('The tests')), brief([], me('x, 20 seconds', { timing: true }))]).toEqual([undefined, undefined, undefined]);
  expect(brief(past(4), me('The tests, a minute'))).toBe(undefined);
  expect(brief(past(0.3), me('The tests, two minutes'))).toBe(undefined);
});
