import { existsSync, mkdtempSync, readdirSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, beforeEach, expect, test } from 'vitest';
import { read } from './turn.mjs';
import { BACK_MS, backAfterCut, freesPlace, keepsPlace } from './turnCut.mjs';

const at = mkdtempSync(path.join(os.tmpdir(), 'turn-cut-'));
afterAll(() => rmSync(at, { recursive: true, force: true }));
beforeEach(() => readdirSync(at).forEach((f) => rmSync(path.join(at, f))));
const job = (asked, more = {}) => ({ id: `${asked}-1`, who: 'sea', root: 'F:/sea', kind: 'tests', timing: false, what: 'bash a.sh', asked, ...more });
const CUT = 1000;

test('after a power cut a job asked for again has the place it had, its own command first, and once', () => {
  for (const one of [job(100, { what: 'bash old.sh' }), job(200), job(300, { kind: 'build', what: 'bash b.sh' }), job(50, { who: 'sky' }), job(60, { timing: true, kind: undefined })]) keepsPlace(at, one);
  const again = (more) => {
    const me = job(2000, { id: 'new', ...more });
    return [backAfterCut(at, me, 2000, CUT), me.id, me.asked];
  };
  expect(again()).toEqual([true, '200-1', 200]);
  // (Written anew since: the oldest of its kind.)
  expect(again({ what: 'bash c.sh' })).toEqual([true, '100-1', 100]);
  expect(again()).toEqual([false, 'new', 2000]);
  expect(again({ what: 'bash b.sh', kind: 'pictures' })).toEqual([true, '300-1', 300]);
  expect(again({ timing: true, kind: undefined })).toEqual([true, '60-1', 60]);
  expect(again({ root: 'F:/other', who: 'sky' })[0]).toBe(false);
});

test('without a cut nothing is given back, and what is left behind goes', () => {
  keepsPlace(at, job(1500));
  expect(backAfterCut(at, job(2000, { id: 'new' }), 2000, CUT)).toBe(false);
  expect(readdirSync(at)).toEqual(['1500-1.asked']);
  freesPlace(at, '1500-1');
  freesPlace(at, 'none');
  expect(readdirSync(at)).toEqual([]);
  // (Too long after the cut, and one ended from outside long ago.)
  keepsPlace(at, job(100));
  keepsPlace(at, job(1500));
  writeFileSync(path.join(at, '7-1.asked'), '\0'.repeat(90));
  expect(backAfterCut(at, job(2000, { id: 'new' }), 1500 + BACK_MS, CUT)).toBe(false);
  expect(readdirSync(at)).toEqual(['7-1.asked']);
});

test('a ticket the cut left full of zeros holds nobody up, and is taken away', () => {
  const [old, young] = ['1-1', '2-1'].map((id) => path.join(at, `${id}.ticket`));
  for (const f of [old, young]) writeFileSync(f, '\0'.repeat(300));
  utimesSync(old, new Date(Date.now() - 600_000), new Date(Date.now() - 600_000));
  const from = performance.now();
  expect(read(at, Date.now(), false)).toEqual([]);
  // (One just written may be half there: it is waited for, a second. The other is not.)
  expect(performance.now() - from).toBeLessThan(1900);
  expect(existsSync(old)).toBe(true);
  read(at, Date.now());
  expect([existsSync(old), existsSync(young)]).toEqual([false, true]);
});
