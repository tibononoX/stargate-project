// The clouds as the time is moved by hand (lib/rush.ts; the owner, 2026-12-06: "If I move the time slider too fast, the
// clouds stops moving").
import { describe, expect, it } from 'vitest';
import { Carried, RUSH_PX, Rush, rushMost } from '../src/lib/rush.ts';

const DT = 1 / 60;
let clock = 0;
/** Moved by `each` s at every beat for `seconds` (0: left alone), the clouds crossing the sky at `speed` px/s by themselves: what each beat took. */
const moved = (rush: Rush, each: number, seconds: number, speed = 1) => Array.from({ length: Math.round(seconds / DT) }, () => ((clock += 1000 * DT), each && rush.move(each, clock), rush.step(DT, rushMost(speed))));
const sum = (a: number[]) => a.reduce((x, y) => x + y, 0);

describe('the time moved by hand', () => {
  it('takes the clouds along: played ten times as fast, they go ten times as fast', () => {
    const rush = new Rush();
    expect(sum(moved(rush, 10 * DT, 5))).toBeCloseTo(50, -0.5);
    expect(sum(moved(rush, 10 * DT, 5))).toBeCloseTo(50, 1);
  });

  it('never stops them however fast it is moved: they go as fast as the eye follows, forth or back', () => {
    for (const each of [5, 60, 3600, -5, -60, -3600]) {
      for (const speed of [0.5, 1, 12]) {
        const rush = new Rush();
        const name = `${each} s a beat, ${speed} px/s`;
        // (Under way: they get going over a few beats.)
        for (const pay of moved(rush, Math.sign(each), 0.5, speed)) expect(pay * each, name).toBeGreaterThan(0);
        const full = Math.min(rushMost(speed), Math.abs(each) / DT);
        for (const pay of moved(rush, each, 2, speed).slice(60)) expect(Math.abs((pay * Math.sign(each)) / DT / full - 1), name).toBeLessThan(0.01);
        expect(Math.abs(moved(rush, each, DT, speed)[0]! / DT) * speed, name).toBeLessThanOrEqual(RUSH_PX + 1e-6);
      }
    }
    // (A dead calm: not for ever faster.)
    expect(rushMost(0)).toBeLessThanOrEqual(600);
  });

  it('lets them slow down within a second once let go, after hours of it too', () => {
    const rush = new Rush();
    moved(rush, 1, 0.5);
    expect(moved(rush, 3600, 1).at(-1)! / DT).toBeCloseTo(rushMost(1), 6);
    const after = moved(rush, 0, 3);
    expect(Math.abs(sum(after.slice(0, 30)))).toBeLessThan(0.3 * rushMost(1));
    for (const pay of after.slice(66)) expect(pay).toBe(0);
  });

  it('leaves them where they are when another moment is picked at once: a click far along the slider, another day', () => {
    const rush = new Rush();
    for (const far of [86_400, -7200]) {
      clock += 1000;
      rush.move(far, clock);
      expect(sum(moved(rush, 0, 1))).toBe(0);
    }
    // A slow drag's first step is no such pick.
    clock += 1000;
    rush.move(8, clock);
    expect(sum(moved(rush, 0, 2))).toBeCloseTo(8, 6);
  });

  it('does nothing while the time is left alone', () => {
    const rush = new Rush();
    expect(moved(rush, 0, 1).every((v) => v === 0)).toBe(true);
    expect(rush.gone).toBe(0);
    moved(rush, 1, 1);
    expect(rush.gone).toBeGreaterThan(0);
  });
});

describe('the wind on the clouds', () => {
  it('carries them as far as it blows, whatever was drawn ahead and thrown away (they raced as the slider was moved slowly)', () => {
    const wind = [[0.007, -0.003]] as const;
    const carried = new Carried(1);
    carried.to(0, wind);
    // At every other beat something is picked (a picture for now), at the next a picture a second ahead.
    let now = 0;
    for (let i = 0; i < 600; i++) {
      now += 16;
      carried.to(i % 2 === 0 ? now : now + 1000, wind);
    }
    carried.to(now, wind);
    expect(carried.by[0]![0]).toBeCloseTo((0.007 * now) / 1000, 6);
    expect(carried.by[0]![1]).toBeCloseTo((-0.003 * now) / 1000, 6);
  });

  it('takes them through the time moved by hand too, and no farther after a long pause (a page left in the background)', () => {
    const carried = new Carried(2);
    carried.to(1000, [[0.01, 0], [0.02, 0]]);
    carried.to(2000, [[0.01, 0], [0.02, 0]], 30);
    expect(carried.by.map((b) => b[0])).toEqual([expect.closeTo(0.31, 6), expect.closeTo(0.62, 6)]);
    carried.to(9_000_000, [[0.01, 0], [0.02, 0]]);
    expect(carried.by[0]![0]).toBeCloseTo(0.36, 6);
  });
});
