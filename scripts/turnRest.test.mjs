import { expect, test } from 'vitest';
import { GATHER_MS, WITH_ROOM, doorClosed, mayStart, stuck, told } from './turn.mjs';
import { NIGHT, byNight, night, rests } from './turnRest.mjs';

const t = (id, who, asked, more = {}) => ({ id, who, asked, ...more });
const go = (all, now = 10, on) => all.filter((o) => mayStart(all, o.id, now, on)).map((o) => o.id).join('');
const at = (h, m = 0) => new Date(2026, 11, 26, h, m).getTime();

test('a timing waits for the night, unless its session says what waits for its figures', () => {
  expect(NIGHT).toEqual([0, 7]);
  expect([23, 0, 6, 7, 14].map((h) => night(at(h, 59)))).toEqual([false, true, true, false, false]);
  const one = { timing: true };
  expect([at(14), at(3)].map((now) => byNight(one, now))).toEqual([true, false]);
  expect([{}, { ...one, play: true }, { ...one, because: 'the next step' }].map((o) => byNight(o, at(14)))).toEqual([false, false, false]);
  const asks = (...own) => told(['--who=load', ...own, '--', 'x']);
  expect(asks('--timing').because).toBe(undefined);
  expect(asks('--timing', '--now=which of the two ways I keep').because).toBe('which of the two ways I keep');
  for (const wrong of [['--timing', '--now'], ['--timing', '--now=yes'], ['--now=which of the two ways I keep']]) expect(() => asks(...wrong)).toThrow('--now');
});

test('one that waits for the night holds nobody back, however long, and goes by day only where nothing else runs or waits', () => {
  const timing = t('b', 'load', 1, { timing: true, rests: true });
  const jobs = [t('a', 'main', 1, { started: 1 }), timing, t('c', 'plants', 3)];
  const late = 1 + 5 * GATHER_MS;
  expect(rests(timing)).toBe(true);
  expect(doorClosed(jobs, late)).toBe(false);
  expect(go(jobs, late)).toBe('c');
  expect(go([jobs[0], timing], late)).toBe('');
  expect(go([timing, jobs[2]], late)).toBe('c');
  expect(go([timing, t('d', 'sea', 2, { ...timing, id: 'd', who: 'sea', copies: ['editor'] })], late)).toBe('b');
  // (Before one that is wanted now it does not go, nor paused, nor in Slower.)
  expect(go([timing, t('d', 'sea', 5, { timing: true })], late)).toBe('d');
  expect([go([timing], late, { stopped: true }), go([timing], late, { how: 'slow' })]).toEqual(['', '']);
  // The night come, it has waited long enough: the next to start, with nothing beside it.
  const come = [jobs[0], { ...timing, rests: undefined }, jobs[2]];
  expect(go(come, late)).toBe('');
  expect(go(come.slice(1), late)).toBe('b');
  // So has one the owner puts first.
  expect(go([jobs[0], { ...timing, put: 0 }, jobs[2]], late)).toBe('');
  expect(go([{ ...timing, put: 0 }, jobs[2]], late)).toBe('b');
});

test('its session may have a copy open meanwhile', () => {
  const mine = t('a', 'load', 1, { started: 1, kept: [7], kind: 'open' });
  const timing = t('b', 'load', 2, { timing: true, rests: true });
  expect([stuck([mine, timing], 'b'), stuck([mine, { ...timing, rests: undefined }], 'b')]).toEqual([false, true]);
});

test('a third job starts beside two that build, though it builds too', () => {
  const builds = { kind: 'tests', plan: ['build', 'test'] };
  const all = [t('a', 'main', 1, { ...builds, started: 1 }), t('b', 'plants', 2, { ...builds, started: 2 }), t('c', 'editor', 3, builds), t('d', 'land', 4, { kind: 'pictures', plan: ['game'] })];
  expect(go(all, 10, { most: WITH_ROOM })).toBe('c');
});
