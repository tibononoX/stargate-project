import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test } from 'vitest';
import { mayStart } from './turn.mjs';
import { asksFrames, fits, lonely, until, untimed } from './turnTimed.mjs';
import { lasts } from './turnTold.mjs';

test('an ordinary turn that asks for frame figures is known by its words, or by the order it gives', () => {
  for (const said of ['Whether the game is slower, frames a second by the gate; 40 s', 'The frame rate over the sea', "The jumper's frame times, before and now", 'What the grass takes, ms a frame', 'fps by the gate']) expect(asksFrames(said, 'bash look.sh', ''), said).toBeTruthy();
  for (const order of ["O+=('frames 3' 'key F9')", 'node drive.mjs x "frames 5"', 'wait settled\nframes 5\nhere']) expect(asksFrames('The sea looked at', 'bash look.sh', order), order).toMatch(/^frames \d$/);
});

test('other jobs are left alone, though they speak of time, speed or frames', () => {
  for (const said of [undefined, 'From a planet to its moon by ship, each frame compared; 4 min', 'less work each frame: checked that it builds; 8 min', "The jumper's speed as it slows for hover", 'how long choosing the land takes now; 30 s', "The timings' own page"]) expect(asksFrames(said, 'bash look.sh', ''), said).toBe(undefined);
  for (const text of ['ffmpeg -frames:v 1 a.png', 'desk.exe --time=2 --shot=a', 'const frames = 5', '# some frames 5 by 5', 'ffmpeg -vf fps=30']) expect(asksFrames('The sea looked at', 'bash look.sh', text), text).toBe(undefined);
});

test('a timing that is next shuts the turns only to what would not be over before it can start', () => {
  const MIN = 60_000;
  const t = (id, asked, more = {}) => ({ id, who: id, asked, ...more });
  const merge = t('merge', 1, { started: 1, lasts: 16 * MIN });
  const timing = t('timing', 2, { timing: true, put: 0, lasts: 6 * MIN });
  const all = [merge, timing, t('long', 3, { lasts: 9 * MIN }), t('short', 4, { lasts: 3 * MIN }), t('silent', 5)];
  const go = (now, of = all, on) => of.filter((o) => mayStart(of, o.id, now, on)).map((o) => o.id);
  expect(go(2 * MIN)).toEqual(['long']);
  expect(go(2 * MIN, all, { most: 3 })).toEqual(['long', 'short']);
  // (The long one no longer fits: the short one behind it goes. Then neither does.)
  expect(go(8 * MIN)).toEqual(['short']);
  expect(go(14 * MIN)).toEqual([]);
  // One that told no time says nothing; and a job let in does not make room for more.
  expect(go(2 * MIN, [{ ...merge, lasts: undefined }, ...all.slice(1)])).toEqual([]);
  const beside = all.map((o) => (o.id === 'long' ? { ...o, started: 7 * MIN } : o));
  expect(go(14 * MIN, beside, { most: 3 })).toEqual([]);
  // Beside a timing nothing starts; with nothing left that runs, it does.
  expect(go(2 * MIN, [{ ...timing, started: 1 }, ...all.slice(2)])).toEqual([]);
  expect(go(2 * MIN, all.slice(1))).toEqual(['timing']);
  expect(fits({ lasts: 5 }, [{ started: 0, lasts: 100, play: true }], 1)).toBe(false);
});

test('one that runs past its time lets short tests and builds in before a timing, and those let in let in nobody', () => {
  const MIN = 60_000;
  const t = (id, asked, more = {}) => ({ id, who: id, asked, ...more });
  // (The owner's own picture of 2026-12-30: two that open the game, told 2 min 20 s and 3 min, five minutes in.)
  const [one, two] = [t('one', 1, { kind: 'pictures', started: 1, lasts: 2.3 * MIN }), t('two', 2, { kind: 'open', started: 1, lasts: 3 * MIN })];
  const waits = [t('timing', 3, { timing: true, lasts: MIN }), t('tests', 4, { kind: 'tests', lasts: 0.8 * MIN }), t('build', 5, { kind: 'build', lasts: 3 * MIN }), t('look', 6, { kind: 'open', lasts: MIN }), t('long', 7, { kind: 'tests', lasts: 4 * MIN })];
  const go = (now, of) => of.filter((o) => mayStart(of, o.id, now, { most: 3 })).map((o) => o.id);
  expect(go(5 * MIN, [one, two, ...waits])).toEqual(['tests']);
  // (Ten minutes in, the longer build too; never the game, nor what is long.)
  expect(['tests', 'build', 'look', 'long'].filter((id) => fits(waits.find((o) => o.id === id), [one, two], 10 * MIN))).toEqual(['tests', 'build']);
  // Just past its time it may well be over at once; the ones let in, late in their turn, hold the timing back no more.
  expect(fits(waits[1], [one], 1.6 * MIN)).toBe(false);
  expect(fits(waits[1], [{ ...waits[2], started: 1 }], 9 * MIN)).toBe(false);
  expect(go(12 * MIN, [{ ...waits[2], started: 5 * MIN }, waits[0], waits[1]])).toEqual([]);
});

test('a copy whose turn has just ended opens the door to nobody; one that holds no turn does, after a while', () => {
  const MIN = 60_000;
  const alone = lonely();
  const running = [{ id: 'look', who: 'suns', asked: 1, started: 1, kind: 'open', lasts: 3 * MIN }];
  expect(alone(['suns'], running, 10)).toBe(undefined);
  expect([20, 20_010].map((now) => alone(['suns'], [], now))).toEqual([undefined, undefined]);
  expect(alone(['suns'], [], 20_020)).toBe(true);
  expect(alone([], [], 20_030)).toBe(undefined);
  expect(alone(['suns'], [], 20_040)).toBe(undefined);
  // Its ticket still names the copy as the turn comes free: neither a long job goes, nor another timing past it.
  const waits = [{ id: 'timing', who: 'sea', asked: 2, timing: true, copies: ['suns'] }, { id: 'long', who: 'land', asked: 3, lasts: 13 * MIN }, { id: 'later', who: 'hud', asked: 4, timing: true }];
  const go = (of) => of.filter((o) => mayStart(of, o.id, 9)).map((o) => o.id);
  expect(go(waits)).toEqual([]);
  expect(go([{ ...waits[0], copies: undefined }, ...waits.slice(1)])).toEqual(['timing']);
  expect(go([{ ...waits[0], loose: true }, waits[1]])).toEqual(['long']);
});

// (The owner, 2026-12-30: "They're not stuck ,I just keep pushing them back manually to prioritize other jobs".)
test('a timing that the owner laid behind others by hand holds back none of them, and goes after them', () => {
  const MIN = 60_000;
  const [one, two] = ['one', 'two'].map((id, k) => ({ id, who: id, asked: 5 + k, lasts: 30 * MIN, put: k }));
  const timing = { id: 'timing', who: 'sea', asked: 1, timing: true, put: 2 };
  const go = (of, more) => of.filter((o) => mayStart(of, o.id, 9, more)).map((o) => o.id);
  expect(go([one, two, timing])).toEqual(['one', 'two']);
  expect(go([{ ...one, started: 8 }, two, timing])).toEqual(['two']);
  // What it was not laid behind waits for it, as ever; those over, it goes.
  const late = { id: 'late', who: 'hud', asked: 7, lasts: 30 * MIN };
  expect(go([{ ...one, started: 8, lasts: MIN }, timing, late])).toEqual([]);
  expect(go([timing, late])).toEqual(['timing']);
  // Turned off, none holds anything back, wherever it was laid.
  expect(go([{ ...timing, put: 0 }, late, { ...one, put: undefined }], { off: 0 })).toEqual(['late', 'one']);
});

test('one let in before a timing makes room for no other past the time it was let in for', () => {
  const MIN = 60_000;
  const [one, timing] = [{ id: 'one', who: 'one', asked: 1, started: 1, lasts: 20 * MIN }, { id: 'timing', who: 'sea', asked: 2, timing: true }];
  const two = { id: 'two', who: 'two', asked: 3, lasts: 10 * MIN };
  const by = until(two, [one, timing, two], 5 * MIN);
  expect(by).toBe(1 + 20 * MIN);
  // Found to be longer once it runs, the first over: what would end after the time it was given stays out, what ends before goes.
  const late = { ...two, started: 5 * MIN, lasts: 40 * MIN, until: by };
  expect([10, 3].map((long) => fits({ lasts: long * MIN }, [late], 16 * MIN))).toEqual([false, true]);
  expect(fits({ lasts: 10 * MIN }, [{ ...late, until: undefined }], 16 * MIN)).toBe(true);
  // None is given where no timing waits, nor to one that did not fit.
  expect([until(two, [one, two], 5 * MIN), until(two, [one, timing, two], 15 * MIN), until(timing, [one, timing], 1)]).toEqual([undefined, undefined, undefined]);
});

test('with the timings turned off by the owner none starts, and they hold nobody back; let go, those gathered run first, and none asked for since', () => {
  const all = [{ id: 'timing', who: 'sea', asked: 1, timing: true }, { id: 'build', who: 'land', asked: 2 }, { id: 'game', who: 'owner', asked: 3, play: true, timing: true }];
  const go = (of, off) => of.filter((o) => mayStart(of, o.id, 9, { off })).map((o) => o.id);
  expect([go(all.slice(0, 2), 0), go(all.slice(0, 2)), go(all.slice(0, 1), 0), go(all, 0)]).toEqual([['build'], ['timing'], [], ['game']]);
  const since = { id: 'since', who: 'hud', asked: 5, timing: true };
  expect([go([all[0], all[1], since], 4), go([all[1], since], 4), go([since], 4), go([since], 5)]).toEqual([['timing'], ['build'], [], ['since']]);
  const at = mkdtempSync(path.join(os.tmpdir(), 'untimed-'));
  try {
    const told = (text) => (writeFileSync(path.join(at, 'untimed.json'), text), untimed(at));
    expect([untimed(at), told('{"at":7}'), told('{"at":7,"run":9}'), told('{')]).toEqual([undefined, 0, 9, 0]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('how long a job lasts is what it told, put right by how the last ones turned out', () => {
  const done = [1, 2, 3].map(() => ({ who: 'sea', code: 0, purpose: 'x; 2 min', started: 0, ended: 240_000 }));
  expect(lasts(done, { who: 'sea', purpose: 'y; 3 min' })).toBe(360_000);
  expect(lasts(done, { who: 'sea', kind: 'open', purpose: 'y; 3 min' })).toBe(180_000);
  expect([lasts(done, { who: 'land', purpose: 'y; 3 min' }), lasts(done, { who: 'sea', purpose: 'y' }), lasts([], { who: 'sea', purpose: 'y; 3 min' })]).toEqual([360_000, undefined, 180_000]);
  // One of its session's that went wrong by much weighs little, drawn towards everybody's; what failed, or the laptop did, nothing.
  const as = (who, times, more = {}) => ({ who, code: 0, purpose: 'x; 1 min', started: 0, ended: times * 60_000, ...more });
  const all = [...Array(9).fill(as('land', 1)), as('sea', 8), as('sea', 64, { code: 1 }), as('sea', 64, { away: true })];
  expect(lasts(all, { who: 'sea', purpose: 'y; 1 min' })).toBe(120_000);
});
