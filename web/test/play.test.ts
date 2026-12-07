// The scene viewer's time played on from a moment (viewer/play.ts).
import { describe, expect, it } from 'vitest';
import { dayAt, paceOf, playTime, SPEEDS } from '../src/features/world/play.ts';

const DAY = 36 * 60_000;

describe('the time played', () => {
  it('goes on from the moment picked, as many times the real pace', () => {
    for (const speed of [1, ...SPEEDS]) expect(playTime({ from: 5000, start: 100, speed, asked: speed }, 1100)).toBe(5000 + 1000 * speed);
  });

  it('never swings light and dark faster than a day in four seconds, however short the days; never slower than life', () => {
    expect(SPEEDS.map((s) => paceOf(s, DAY))).toEqual([10, 60, 300]);
    expect((60_000 / paceOf(300, 60_000)) >= 4000).toBe(true);
    expect(paceOf(10, 1000)).toBe(1);
  });

  it('says how long a day lasts then', () => {
    expect(SPEEDS.map((s) => dayAt(s, DAY))).toEqual(['3 min 36 s', '36 s', '7 s']);
    expect(dayAt(10, 40 * 60_000)).toBe('4 min');
  });
});
