import { expect, test } from 'vitest';
import { mayStart } from './turn.mjs';
import { asksFrames, fits } from './turnTimed.mjs';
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
  // Past its time it is about to end; one that told no time says nothing; and a job let in does not make room for more.
  expect(go(20 * MIN)).toEqual([]);
  expect(go(2 * MIN, [{ ...merge, lasts: undefined }, ...all.slice(1)])).toEqual([]);
  const beside = all.map((o) => (o.id === 'long' ? { ...o, started: 7 * MIN } : o));
  expect(go(14 * MIN, beside, { most: 3 })).toEqual([]);
  // Beside a timing nothing starts; with nothing left that runs, it does.
  expect(go(2 * MIN, [{ ...timing, started: 1 }, ...all.slice(2)])).toEqual([]);
  expect(go(2 * MIN, all.slice(1))).toEqual(['timing']);
  expect(fits({ lasts: 5 }, [{ started: 0, lasts: 100, play: true }], 1)).toBe(false);
});

test('how long a job lasts is what it told, put right by how the last ones turned out', () => {
  const done = [1, 2, 3].map(() => ({ who: 'sea', code: 0, purpose: 'x; 2 min', started: 0, ended: 240_000 }));
  expect(lasts(done, { who: 'sea', purpose: 'y; 3 min' })).toBe(360_000);
  expect(lasts(done, { who: 'sea', kind: 'open', purpose: 'y; 3 min' })).toBe(180_000);
  expect([lasts(done, { who: 'land', purpose: 'y; 3 min' }), lasts(done, { who: 'sea', purpose: 'y' })]).toEqual([180_000, undefined]);
});
