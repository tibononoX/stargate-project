import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test } from 'vitest';
import { mayGo, wait } from './planTurn.mjs';

test('a session that waits for the plan goes once the overview says so, or once the week starts again, never by an old word', async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'workflow-hook-'));
  const turns = path.join(at, 'turns');
  const [now, H] = [Date.now(), 36e5];
  mkdirSync(turns);
  mkdirSync(path.join(at, 'overview'));
  const told = (resets) => writeFileSync(path.join(at, 'overview', 'told.jsonl'), `${JSON.stringify({ at: now, plan: 40, resets, of: '' })}\n`);
  const pace = (waits, more = {}) => writeFileSync(path.join(turns, 'pace.json'), JSON.stringify({ level: 'tight', at: now, waits, ...more }));
  const may = (when = now) => mayGo(turns, 'a', now - H, when);
  try {
    told(now + 20 * H);
    expect(may()).toBe(false);
    pace(['a', 'b']);
    expect(may()).toBe(false);
    pace(['b']);
    expect(may()).toBe(true);
    pace(null, { level: 'usual' });
    expect(may()).toBe(true);
    pace(null, { level: 'land' });
    expect(may()).toBe(false);
    pace(['b'], { at: now - 4 * H });
    expect(may()).toBe(false);
    expect(may(now + 21 * H)).toBe(true);
    // The whole of it: a mark while it waits, gone after.
    pace(['a']);
    const waits = wait(turns, 'a', 30);
    expect(existsSync(path.join(turns, 'awaits', 'a'))).toBe(true);
    pace([]);
    await waits;
    expect(existsSync(path.join(turns, 'awaits', 'a'))).toBe(false);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});
