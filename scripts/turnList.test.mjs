import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test } from 'vitest';
import { lists, wrongLists } from './turnList.mjs';

const ending = process.platform === 'win32' ? '.exe' : '';
const built = (program) => path.join('/b', 'live', program + ending);

test('the lists of a job are found in its words, each with the program to read it by', () => {
  const of = (text) => lists(text, '/b').map(({ said, ...l }) => l);
  expect(of('node tools/drive.mjs out --build --who=Debug - Light bugs --do=/l/a.txt')).toEqual([{ list: '/l/a.txt', exe: built('desk'), built: true }]);
  expect(of('node tools/drive.mjs out --build=ascended --do="/l/my list.txt"')).toEqual([{ list: '/l/my list.txt', exe: built('ascended'), built: true }]);
  expect(of('a && node tools/drive.mjs one --open=/x.exe --do=1.txt; node tools/drive.mjs two --open=/y.exe --do=2.txt').map((l) => [l.list, l.exe, l.built])).toEqual([['1.txt', '/x.exe', false], ['2.txt', '/y.exe', false]]);
  // (No list, no program, a name only the shell knows.)
  for (const text of ['node tools/drive.mjs out --build', 'node tools/drive.mjs out "wait settled"', 'node tools/drive.mjs out --build --do=$B/a.txt', 'cargo build']) expect(of(text), text).toEqual([]);
  // (No build folder known: nothing to read it by, its pictures are looked at all the same.)
  expect(lists('node tools/drive.mjs out --build --do=a.txt', '').map((l) => [l.list, l.exe])).toEqual([['a.txt', '']]);
});

test('a list not understood is told before the line, its shared lists read in their place; what cannot be told is let by', async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'turnList-'));
  try {
    mkdirSync(path.join(at, 'live'));
    mkdirSync(path.join(at, 'tools'));
    writeFileSync(path.join(at, 'live', `desk${ending}`), '');
    writeFileSync(path.join(at, 'tools', 'drive.mjs'), "export const whole_of = (lines) => lines.flatMap((l) => { if (l === 'do \"nothing\"') throw new Error('no list \"nothing\"'); return l === 'do \"boarding\"' ? ['sit', 'stand'] : [l]; });\n");
    const list = (text) => writeFileSync(path.join(at, 'a.txt'), text);
    let read;
    const says = (_, file) => {
      read = readFileSync(file, 'utf8');
      return /wset/.test(read) ? 'not all of it is understood\nwrong  line 2: wset?\n' : 'understood: 2 orders\n';
    };
    const wrong = (text, more) => wrongLists(text, { cwd: at, target: at, says, ...more });
    const job = 'node tools/drive.mjs out --build --do=a.txt';
    expect(await wrong(job)).toBeUndefined(); // (Not written yet.)
    list('world 12\nlook a.png at 13 wset # shows "the gate"');
    expect(await wrong(job)).toMatch(/^NOT RUN.*a\.txt, not all of it is understood\nwrong {2}line 2: wset\?\n\(Read by the build of .*--unchecked/);
    expect(await wrong(job, { target: path.join(at, 'none') })).toBeUndefined();
    expect(await wrong(job, { says: () => 'the game, older, says something else' })).toBeUndefined();
    list('world 12\ndo "boarding"');
    expect(await wrong(job)).toBeUndefined();
    expect(read).toBe('world 12\nsit\nstand');
    list('do "nothing"');
    expect(await wrong(job)).toMatch(/^NOT RUN.*no list "nothing"/);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('a turn is refused for it at once, with no place taken', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'turnList-'));
  try {
    // (A list naming a shared one that is not there: wrong before any program is asked.)
    mkdirSync(path.join(at, 'tools'));
    writeFileSync(path.join(at, 'tools', 'drive.mjs'), "export const whole_of = () => { throw new Error('no list \"nothing\"'); };\nconsole.error('it ran');\n");
    writeFileSync(path.join(at, 'x.exe'), '');
    writeFileSync(path.join(at, 'a.txt'), 'do "nothing"\n');
    const env = { ...process.env, STARGATE_TURNS: path.join(at, 'turns') };
    const turn = path.join(import.meta.dirname, 'turn.mjs');
    const asked = spawnSync(process.execPath, [turn, '--who=one', '--for=a look, one minute', '--', 'node', 'tools/drive.mjs', 'out', '--open=x.exe', '--do=a.txt'], { cwd: at, env, encoding: 'utf8' });
    expect(asked.status).toBe(1);
    expect(asked.stderr).toMatch(/\[turn\] NOT RUN, and no place taken in line: a\.txt: no list "nothing"/);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});
