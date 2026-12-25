import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, symlinkSync, utimesSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test } from 'vitest';
import { OLD_MS, clear, clears, targets } from './turnClear.mjs';

test('where a job builds is what its script says, else what the session has set, else the checkout\'s own', () => {
  const env = { CARGO_TARGET_DIR: 'F:/devWeb/x' };
  expect(targets('export CARGO_TARGET_DIR=F:/Builds/sea; cargo build', 'F:/r', env)).toEqual(['f:/builds/sea']);
  expect(targets('CARGO_TARGET_DIR="/f/Builds/a b" cargo b\ncargo t --target-dir F:\\Builds\\land', 'F:/r', env)).toEqual(['f:/builds/a b', 'f:/builds/land']);
  expect(targets('export CARGO_TARGET_DIR=$HERE/x; cargo build', 'F:/r', env)).toEqual([]);
  expect([targets('cargo build', 'F:/r', env), targets('cargo build', 'F:/r', {})]).toEqual([['f:/devweb/x'], ['f:/r/rust/target']]);
});

test('only what nothing was written in for eight hours goes, of cargo\'s own folders, and nothing beside', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'clear-'));
  const now = Date.now();
  const [old, fresh] = [new Date(now - OLD_MS - 60_000), new Date(now - OLD_MS + 60_000)];
  const target = path.join(at, 'sea');
  const kept = path.join(target, 'live', 'incremental');
  const make = (dir, name, inside) => {
    const [crate, session] = [path.join(dir, name), path.join(dir, name, 's-one')];
    mkdirSync(session, { recursive: true });
    writeFileSync(path.join(session, 'a.o'), '');
    utimesSync(path.join(session, 'a.o'), inside, inside);
    utimesSync(session, old, old);
    utimesSync(crate, old, old);
  };
  const all = () => {
    make(kept, 'world-0aiqdwy1e4l0a', old);
    make(kept, 'world-1biqdwy1e4l0a', fresh);
    make(kept, 'mine', old);
    make(path.join(target, 'live', 'deps'), 'world-0aiqdwy1e4l0a', old);
  };
  try {
    all();
    const away = path.join(at, 'away');
    make(at, 'away', old);
    symlinkSync(away, path.join(kept, 'link-0aiqdwy1e4l0a'), 'junction');
    expect(clear(target, now)).toBe(0);
    writeFileSync(path.join(target, 'CACHEDIR.TAG'), '');
    const me = { id: 'a', targets: [target] };
    const beside = { id: 'b', started: 1, targets: [target] };
    expect([clears({ ...me, timing: true }, [], now), clears({ ...me, play: true }, [], now), clears(me, [beside], now), clears({ id: 'a' }, [], now)]).toEqual([0, 0, 0, 0]);
    expect(clears(me, [{ ...me, started: 2 }, { ...beside, started: undefined }], now)).toBe(1);
    expect(readdirSync(kept)).toEqual(['link-0aiqdwy1e4l0a', 'mine', 'world-1biqdwy1e4l0a']);
    expect([existsSync(path.join(away, 's-one', 'a.o')), existsSync(path.join(target, 'live', 'deps', 'world-0aiqdwy1e4l0a'))]).toEqual([true, true]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});
