import { describe, expect, it } from 'vitest';
import { IRIS, LOCK, RING_EASE, Tween, cubicBezier, linear } from '../src/lib/gateMotion.ts';

describe('cubic-bezier timing', () => {
  it('starts at 0 and ends at 1', () => {
    const f = cubicBezier(0.12, 0, 0.8, 1);
    expect(f(0)).toBe(0);
    expect(f(1)).toBe(1);
    expect(f(-1)).toBe(0);
    expect(f(2)).toBe(1);
  });

  it('is the identity for a straight curve, as cubic-bezier(0, 0, 1, 1)', () => {
    const f = cubicBezier(0, 0, 1, 1);
    for (const t of [0.1, 0.25, 0.5, 0.9]) expect(f(t)).toBeCloseTo(t, 6);
  });

  it("matches the browser's own timing at 10, 25, 50, 75 and 90 % of the time", () => {
    // Read from Chrome's animations (an opacity animated by each timing, paused at each time).
    const browser: [(t: number) => number, number[]][] = [
      [cubicBezier(0.25, 0.1, 0.25, 1), [0.0947963, 0.408511, 0.802403, 0.960459, 0.994316]],
      [RING_EASE, [0.0722264, 0.237976, 0.535623, 0.817066, 0.953732]],
      [IRIS.ease, [0.11927, 0.26461, 0.470103, 0.680846, 0.843006]],
    ];
    for (const [f, values] of browser) [0.1, 0.25, 0.5, 0.75, 0.9].forEach((t, i) => expect(f(t)).toBeCloseTo(values[i]!, 4));
  });

  it('rises all the way for the ring and the iris', () => {
    for (const f of [RING_EASE, IRIS.ease]) {
      let last = 0;
      for (let t = 0; t <= 1; t += 0.05) {
        const v = f(t);
        expect(v).toBeGreaterThanOrEqual(last - 1e-9);
        last = v;
      }
    }
  });
});

describe('a value moved as a CSS transition', () => {
  it('jumps when the transition lasts nothing', () => {
    const t = new Tween(0);
    t.set(90, 1000, 0, linear);
    expect(t.value(1000)).toBe(90);
    expect(t.moving(1000)).toBe(false);
  });

  it('goes from where it is to the target over the duration, by its timing', () => {
    const t = new Tween(0);
    t.set(100, 1000, 400, linear);
    expect(t.value(1000)).toBe(0);
    expect(t.value(1200)).toBeCloseTo(50);
    expect(t.value(1400)).toBe(100);
    expect(t.moving(1200)).toBe(true);
    expect(t.moving(1400)).toBe(false);
  });

  it('starts again from where it is when sent elsewhere on its way', () => {
    const t = new Tween(0);
    t.set(100, 0, 1000, linear);
    t.set(200, 500, 1000, linear);
    expect(t.value(500)).toBeCloseTo(50);
    expect(t.value(1000)).toBeCloseTo(125);
    expect(t.value(1500)).toBe(200);
  });

  it('turned back, takes only as long as it went (the reversing shortening factor)', () => {
    const t = new Tween(0);
    t.set(LOCK.bottom, 0, LOCK.ms, linear);
    // A quarter of the way down, sent back up: a quarter of the time.
    t.set(0, 100, LOCK.ms, linear);
    expect(t.value(100)).toBeCloseTo(LOCK.bottom / 4);
    expect(t.value(150)).toBeCloseTo(LOCK.bottom / 8);
    expect(t.value(200)).toBe(0);
    expect(t.moving(200)).toBe(false);
  });

  it('turned back twice, scales by the shortened one', () => {
    const t = new Tween(0);
    t.set(100, 0, 1000, linear);
    t.set(0, 500, 1000, linear); // back over 500 ms
    t.set(100, 750, 1000, linear); // half of that back: factor 0.5 * 0.5 + 0.5 = 0.75
    expect(t.value(750)).toBeCloseTo(25);
    expect(t.value(750 + 750)).toBe(100);
    expect(t.value(750 + 375)).toBeCloseTo(62.5);
  });

  it('the lock chevron moves by its share of the 800 view box', () => {
    expect(LOCK.top).toBeCloseTo(-3.2);
    expect(LOCK.bottom).toBeCloseTo(12);
  });
});
