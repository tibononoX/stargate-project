import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { free, named, run, seconds, slug, timeWritten, videoShort } from './showRef.mjs';

let root, home;
beforeEach(() => { root = mkdtempSync(path.join(os.tmpdir(), 'showref-')); home = path.join(root, 'refs'); mkdirSync(home); });
afterEach(() => rmSync(root, { recursive: true, force: true }));

const file = (name, text) => { const f = path.join(root, name); writeFileSync(f, text); return f; };
const json = (name) => JSON.parse(readFileSync(path.join(home, name), 'utf8'));
const keep = (...args) => run(['--who=design', '--source=a replica', ...args], home, '2026-12-25');

test('a picture is kept with its tags, its source and who kept it, as the frame tiles keep theirs', () => {
  writeFileSync(path.join(home, 'tags.json'), JSON.stringify([{ by: 'owner', day: '2026-12-22', tag: 'Gate' }]));
  keep('--tags=gate, Stone', '--note=the rubbed edge', '--name=replica front', file('p03.png', 'a'));
  expect(json('index.json')).toEqual([{ by: 'design', day: '2026-12-25', file: 'pictures/replica-front_gate-stone.png', note: 'the rubbed edge', source: 'a replica', tags: ['Gate', 'Stone'] }]);
  expect(json('tags.json')).toEqual([{ by: 'owner', day: '2026-12-22', tag: 'Gate' }, { by: 'claude', day: '2026-12-25', tag: 'Stone' }]);
  expect(readFileSync(path.join(home, 'pictures/replica-front_gate-stone.png'), 'utf8')).toBe('a');
});

test('the same picture again is not kept twice: it is given the new tags; another of the same name takes a free one', () => {
  keep('--tags=Gate', file('a.png', 'one'));
  expect(keep('--tags=Stone', file('b.png', 'one'))[0]).toMatch(/^there already/);
  keep('--tags=Gate', file('a.png', 'two'));
  expect(json('index.json').map((p) => [p.file, p.tags])).toEqual([['pictures/a_gate.png', ['Gate', 'Stone']], ['pictures/a_gate-2.png', ['Gate']]]);
});

test('a picture put in the folder by hand is tagged where it lies; a clip goes in clips', () => {
  mkdirSync(path.join(home, 'mine'));
  writeFileSync(path.join(home, 'mine/x.jpg'), 'x');
  keep('--tags=Gate', path.join(home, 'mine/x.jpg'), file('c.mkv', 'c'));
  expect(json('index.json').map((p) => p.file)).toEqual(['mine/x.jpg', 'clips/c_gate.mkv']);
});

test('what is asked of the owner, and what is there, found by all its tags', () => {
  run(['--who=doc', '--ask=Chulak: its suns', '--about=both, how big'], home, '2026-12-25');
  keep('--tags=Gate, Stone', file('a.png', 'a'));
  keep('--tags=Gate', file('b.png', 'b'));
  expect(run([], home).join('\n')).toMatch(/2 kept\nasked {2}Chulak: its suns: both, how big\n {4}2 {2}Gate\n {4}1 {2}Stone/);
  expect(run(['--find=gate, stone'], home)).toHaveLength(2);
});

test('what is not enough is said, and lists that cannot be read are never written over', () => {
  const a = file('a.png', 'a');
  for (const [args, why] of [
    [['--tags=Gate', a], /--who/],
    [['--who=x', '--source=s', a], /--tags/],
    [['--who=x', '--tags=Gate', a], /--source/],
    [['--who=x', '--tags=Gate', '--source=s', path.join(root, 'none.png')], /not there/],
    [['--who=x', '--tags=Gate', '--source=s', file('a.txt', 'a')], /a picture/],
    [['--tag=Gate'], /not understood/],
  ]) expect(() => run(args, home)).toThrow(why);
  writeFileSync(path.join(home, 'index.json'), '[{');
  expect(() => keep('--tags=Gate', a)).toThrow(/nothing is written over it/);
  expect(readFileSync(path.join(home, 'index.json'), 'utf8')).toBe('[{');
  expect(readdirSync(home)).toEqual(['index.json']);
  expect(() => run([], path.join(root, 'gone'))).toThrow(/is not there/);
});

test('names and times as the frame tiles write them', () => {
  expect(slug('Gate Room, été')).toBe('gate-room-ete');
  expect([timeWritten(754, '-'), timeWritten(5008.337, ':')]).toEqual(['12-34.000', '1:23:28.337']);
  expect([seconds('12.5'), seconds('1:03.2')]).toEqual([12.5, 63.2]);
  expect(() => seconds('soon')).toThrow(/not a time/);
  expect(videoShort('M:\\The Stargate Universe\\2 - Stargate Atlantis\\Saison 1\\S01E05 - Soupçons.mkv')).toBe('sga-s01e05');
  expect(videoShort('D:\\Video Creation\\RUSH\\2026-12-25_01-01-04.mkv')).toBe('2026-12-25-01-01');
  expect(named('sga-s01e01_00-01.668', ['Flight', 'Jumper', 'Engine Pods'], 'png')).toBe('sga-s01e01_00-01.668_flight-jumper.png');
  expect(free('a.png', (n) => ['a.png', 'a-2.png'].includes(n))).toBe('a-3.png');
});
