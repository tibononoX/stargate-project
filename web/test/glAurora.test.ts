// The aurora as the graphics card draws it (lib/glAurora.ts): app.css's gradients, mask and sway.
import { describe, expect, it } from 'vitest';
import { auroraAlpha, auroraMask, auroraSway } from '../src/lib/glAurora.ts';

describe('the aurora', () => {
  it('sways as app.css does: from one side to the other in 18 s, eased, and back', () => {
    expect(auroraSway(0, false)).toEqual({ shift: expect.closeTo(-0.03), skew: expect.closeTo(-6) });
    expect(auroraSway(9, false)).toEqual({ shift: expect.closeTo(0), skew: expect.closeTo(0) });
    expect(auroraSway(18, false)).toEqual({ shift: expect.closeTo(0.03), skew: expect.closeTo(6) });
    expect(auroraSway(36, false).skew).toBeCloseTo(-6);
    // Eased: a quarter of the way in time is less than a quarter of the way.
    expect(auroraSway(4.5, false).skew).toBeLessThan(-3);
    // Less motion asked for: no transform at all.
    expect(auroraSway(4.5, true)).toEqual({ shift: 0, skew: 0 });
  });

  it('is masked to nothing at its top and bottom, whole between 35 and 60 %', () => {
    expect(auroraMask(0, 100)).toBe(0);
    expect(auroraMask(17.5, 100)).toBeCloseTo(0.5);
    expect(auroraMask(50, 100)).toBe(1);
    expect(auroraMask(80, 100)).toBeCloseTo(0.5);
    expect(auroraMask(100, 100)).toBe(0);
  });

  it('hangs its curtains over its glow, each in the colour with its own alpha', () => {
    const w = 3000;
    const h = 300;
    // Its glow alone at the top (no curtain where the band is clear), the curtains' peak at 9 % of each 22 %.
    const alphas = Array.from({ length: 300 }, (_, x) => auroraAlpha(x * 10, h * 0.45, w, h, 0.5));
    expect(Math.max(...alphas)).toBeCloseTo(0.75, 1);
    expect(Math.min(...alphas)).toBeCloseTo(0.5, 2);
    expect(auroraAlpha(1500, 0, w, h, 0.5)).toBeLessThanOrEqual(0.5);
  });
});
