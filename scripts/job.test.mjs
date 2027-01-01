import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test } from 'vitest';
import { described, script } from './job.mjs';
import { lists } from './turnList.mjs';
import { builds, textOf } from './turnCheck.mjs';
import { holds } from './laptop.mjs';
import { wanted } from './turnTests.mjs';
import { swallowed } from './turnReady.mjs';

const SURF = 'for: the surf on a beach, four minutes\ntests: desk:sea world\nworld: 3000\noptions: --size=1920x1080\nshow:\n# one look\nlook surf.png "a beach" at 13 # shows "the sea" "sand"\n';

test('a job is read, and all that is wrong with it is told at once', () => {
  const { job, wrong } = described(SURF);
  expect(wrong).toEqual([]);
  expect(job).toMatchObject({ build: 'desk', world: '3000', tests: 'desk:sea world' });
  expect(described('for: the quick tests, four minutes\ntests: quick').job.build).toBe('none');
  const all = described('what: a\nbuild: game\nworld: Chulak\noptions: --open=x.exe; rm\nshow:\nlook a.png "a beach"').wrong.join('\n');
  for (const said of [/line 1, "what: a"/, /for: what it is for/, /build: game\?/, /world: Chulak\?/, /not --open/, /no shell/, /what must it show/, /at what hour/]) expect(all).toMatch(said);
  expect(described('for: a try, one minute').wrong.join()).toMatch(/nothing to do/);
  expect(described('for: a try, one minute\nbuild: none\nshow:\nhere').wrong.join()).toMatch(/always built by the job itself/);
});

test('its script stops at the first step that fails, and is read by the turns as the sessions\' own', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'job-'));
  try {
    const rust = path.join(import.meta.dirname, '..', 'rust').replaceAll('\\', '/');
    const text = script(described(SURF).job, { rust, into: 'F:/b/surf', who: 'water' });
    expect(text.split('\n').map((l) => l.split(' ')[0])).toEqual(['set', 'cd', 'node', 'node', '']);
    expect(text).toMatch(/rustTests\.mjs" desk:sea world\n.*drive\.mjs "F:\/b\/surf" --build --world=3000 --who="water" --size=1920x1080 --do="F:\/b\/surf\/list\.txt"/);
    expect(swallowed(text)).toBeUndefined();
    const file = path.join(at, 'run.sh');
    writeFileSync(file, text);
    expect(lists(textOf(['bash', file]), 'F:/t').map((l) => [l.list, l.built])).toEqual([['F:/b/surf/list.txt', true]]);
    // (It may go to the laptop as any other.)
    expect(holds(wanted(textOf(['bash', file])))).toBeUndefined();
    // (The main folder has no Rust game.)
    if (existsSync(path.join(rust, 'Cargo.toml'))) expect(builds(textOf(['bash', file]), 'F:/none')).toBe(rust.replace(/\/rust$/, '').replace(/\/scripts\/\.\.$/, ''));
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('typed, it makes the script and the list beside the file; a wrong one makes nothing', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'job-'));
  try {
    const run = (text) => {
      writeFileSync(path.join(at, 'surf.job'), text);
      return spawnSync(process.execPath, [path.join(import.meta.dirname, 'job.mjs'), path.join(at, 'surf.job'), '--who=water', '--made'], { cwd: import.meta.dirname, encoding: 'utf8' });
    };
    const bad = run('for: the surf');
    expect([bad.status, bad.stderr]).toEqual([1, expect.stringMatching(/\[job\] NOT RUN, and no place taken/)]);
    const good = run(SURF);
    expect([good.status, good.stderr]).toEqual([0, '']);
    expect(good.stdout).toMatch(/1 pictures, in .*\/surf/);
    expect(readFileSync(path.join(at, 'surf', 'list.txt'), 'utf8')).toMatch(/look surf\.png/);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});
