// Numbers that follow others gently (lib/glide.ts): the clouds' numbers after the weather's.
import { describe, expect, it } from 'vitest';
import { Glide, towards } from '../src/lib/glide.ts';

describe('towards', () => {
  it('moves every number its share of the way, nested or in a list; the rest as it is to be', () => {
    const from = { cover: 0, wind: [0, 10], deep: { a: 4 }, form: 'bank', iris: false };
    const to = { cover: 1, wind: [2, 20], deep: { a: 8 }, form: 'fog', iris: true };
    expect(towards(from, to, 0.5)).toEqual({ cover: 0.5, wind: [1, 15], deep: { a: 6 }, form: 'fog', iris: true });
    expect(towards(from, to, 1)).toEqual(to);
    // What it can't come from (nothing there yet, a number gone wrong, a list of another length): at once.
    expect(towards({ x: undefined as number | undefined }, { x: 3 }, 0.1)).toEqual({ x: 3 });
    expect(towards(NaN, 3, 0.1)).toBe(3);
    expect(towards([1], [5, 6], 0.1)).toEqual([5, 6]);
  });
});

describe('a glide', () => {
  it('goes at an even pace after numbers that come every two seconds, never past them, without a jump', () => {
    const glide = new Glide({ v: 0 });
    const at: number[] = [];
    for (let t = 0; t < 40; t += 0.05) at.push(glide.step({ v: Math.floor(t / 2) }, 0.05).v);
    const steps = at.slice(1).map((v, i) => v - at[i]!);
    // (The pace: half a unit a second, 0.025 a step.)
    expect(Math.max(...steps)).toBeLessThan(0.03);
    expect(Math.min(...steps.slice(160))).toBeGreaterThan(0.02);
    at.forEach((v, i) => expect(v).toBeLessThanOrEqual(Math.floor((i * 0.05) / 2) + 1e-9));
  });

  it('gets there, and goes straight there when told to', () => {
    const glide = new Glide({ v: 0 });
    expect(glide.step({ v: 1 }, 60).v).toBeCloseTo(1, 6);
    expect(glide.jump({ v: 5 })).toEqual({ v: 5 });
    expect(glide.step({ v: 5 }, 0.1).v).toBe(5);
  });
});
