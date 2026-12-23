import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { asked, done, kind, numbers, read } from './issue.mjs';

let dir;
beforeEach(() => { dir = mkdtempSync(path.join(os.tmpdir(), 'issues-')); });
afterEach(() => rmSync(dir, { recursive: true, force: true }));
const as = (who, ...args) => done(path.join(dir, 'issues'), asked([`--who=${who}`, ...args]), 1000);
const now = (n) => read(path.join(dir, 'issues'), n);

test('a ticket is opened, taken in hand, given to review, opened again, closed', () => {
  expect(as('land', 'open', '--title=Holes in the shore', '--text=By the third lake', '--about=Light and looks')).toBe(1);
  expect(now(1)).toMatchObject({ n: 1, title: 'Holes in the shore', text: 'By the third lake', about: 'Light and looks', by: 'land', state: 'open' });
  as('sea', 'hand', '1');
  expect(now(1)).toMatchObject({ state: 'hand', hand: 'sea' });
  as('sea', 'review', '1', '--text=Filled: walk along the shore');
  expect(now(1).state).toBe('review');
  as('land', 'reopen', '1', '--text=One is left');
  expect(now(1).state).toBe('open');
  as('sea', 'fixed', '1', '--text=None left, walked round');
  expect(now(1)).toMatchObject({ state: 'fixed', said: [{ who: 'sea', to: 'hand' }, { to: 'review' }, { who: 'land', text: 'One is left' }, { to: 'fixed' }] });
});

test('its files are copied beside it, two of one name both kept', () => {
  for (const d of ['a', 'b']) {
    mkdirSync(path.join(dir, d));
    writeFileSync(path.join(dir, d, 'shot.png'), d);
  }
  as('land', 'open', '--title=x', `--file=${path.join(dir, 'a', 'shot.png')}`, `--file=${path.join(dir, 'b', 'shot.png')}`, '--review');
  expect(now(1)).toMatchObject({ files: ['shot.png', 'shot-2.png'], state: 'review' });
  expect(readFileSync(path.join(dir, 'issues', '1', 'shot-2.png'), 'utf8')).toBe('b');
  expect(['x.PNG', 'x.mp4', 'fault-1.txt', 'x.zip'].map(kind)).toEqual(['picture', 'video', 'log', 'file']);
});

test('numbers go up, and one whose folder was made is never given again', () => {
  as('land', 'open', '--title=a');
  mkdirSync(path.join(dir, 'issues', '2'));
  expect(as('land', 'open', '--title=b')).toBe(3);
  expect(numbers(path.join(dir, 'issues'))).toEqual([1, 3]);
});

test('what is not understood is said, and nothing is written', () => {
  for (const [args, why] of [
    [['open'], /--title/],
    [['say', '1'], /--text or --file/],
    [['review', '1'], /--text/],
    [['hand'], /by its number/],
    [['close', '1'], /one of/],
    [['open', '--title=x', '--severity=2'], /not understood/],
  ]) expect(() => asked(['--who=land', ...args])).toThrow(why);
  // (The owner speaks in the overview alone: a session never in their name.)
  expect(() => asked(['--who=owner', 'open', '--title=x'])).toThrow(/short name/);
  expect(() => as('land', 'hand', '7')).toThrow(/no ticket 7/);
  expect(() => as('land', 'open', '--title=x', '--file=nowhere.png')).toThrow(/no such file/);
  expect(numbers(path.join(dir, 'issues'))).toEqual([]);
});

test('a line half written is left for the next look', () => {
  as('land', 'open', '--title=a');
  writeFileSync(path.join(dir, 'issues', '1', 'ticket.jsonl'), '{"at":2,"who":"sea","do":"st', { flag: 'a' });
  expect(now(1).state).toBe('open');
});
