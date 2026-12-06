import { describe, expect, it } from 'vitest';
import { blendFill, tintFill } from '../src/lib/tint.ts';

const half = { k: [0.5, 0.25, 1] as [number, number, number], o: [0, 0.1, 0] as [number, number, number] };

describe('blendFill (a season turning: the land on its way from one look to the next)', () => {
  const a = 'linear-gradient(0deg, rgb(200, 100, 50) 0%, #000 40%)';
  const b = 'linear-gradient(0deg, rgb(100, 200, 50) 0%, rgba(40, 80, 120, 0.5) 40%)';

  it('takes each colour on its way, from the one fill to the other', () => {
    expect(blendFill(a, b, 0)).toBe(a);
    expect(blendFill(a, b, 0.25)).toBe('linear-gradient(0deg, rgba(175, 125, 50, 1) 0%, rgba(10, 20, 30, 0.875) 40%)');
    expect(blendFill(a, b, 1)).toBe(b);
    expect(blendFill(a, a, 0.5)).toBe(a);
  });

  it('shows the one, then the other past halfway, when they are not made alike', () => {
    const other = 'linear-gradient(90deg, rgb(1, 2, 3) 0%, rgb(4, 5, 6) 100%)';
    expect(blendFill(a, other, 0.49)).toBe(a);
    expect(blendFill(a, other, 0.5)).toBe(other);
  });
});

describe('tintFill (the land lit by its colours, not by a filter)', () => {
  it('tints every colour of a gradient, as the filter would its pixels', () => {
    expect(tintFill('linear-gradient(0deg, rgb(200, 100, 50) 0%, rgb(100, 40, 255) 40%)', half)).toBe(
      'linear-gradient(0deg, rgba(100, 51, 50, 1) 0%, rgba(50, 36, 255, 1) 40%)',
    );
  });

  it('reads hex and rgba, keeps the alpha, clamps to 0-255', () => {
    expect(tintFill('#ff8000', { k: [2, 1, 1], o: [0, 0, 0] })).toBe('rgba(255, 128, 0, 1)');
    expect(tintFill('linear-gradient(0deg, RGBA(211,242,255,0.5) 0%, #abc 100%)', { k: [1, 1, 1], o: [0, 0, 0] })).toBe(
      'linear-gradient(0deg, rgba(211, 242, 255, 0.5) 0%, rgba(170, 187, 204, 1) 100%)',
    );
  });

  it('gives back null (the caller keeps the filter) for colours it cannot read', () => {
    expect(tintFill('linear-gradient(0deg, red 0%, rgb(1, 2, 3) 40%)', half)).toBeNull();
    expect(tintFill('linear-gradient(0deg, hsl(10 50% 50%) 0%, rgb(1, 2, 3) 40%)', half)).toBeNull();
  });

  it('tinting the stops then blending equals blending then tinting (the reason it matches the filter)', () => {
    const a = [200, 100, 50];
    const b = [100, 40, 250];
    const tint = (c: number[]) => c.map((v, i) => v * half.k[i]! + half.o[i]! * 255);
    for (const t of [0, 0.3, 0.7, 1]) {
      const blendThenTint = tint(a.map((v, i) => v + (b[i]! - v) * t));
      const tintThenBlend = tint(a).map((v, i) => v + (tint(b)[i]! - v) * t);
      blendThenTint.forEach((v, i) => expect(v).toBeCloseTo(tintThenBlend[i]!, 9));
    }
  });
});
