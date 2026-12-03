import { isPlanetColor } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { DEFAULT_COLORS, parseTwoStop, toHex, twoStopCss } from '../src/lib/gradient.ts';

describe('the basic colour picker', () => {
  it('reads every default colour', () => {
    expect(parseTwoStop(DEFAULT_COLORS.front)).toEqual({ bottom: '#c9a85c', top: '#ffd188', from: 0, to: 40 });
    expect(parseTwoStop(DEFAULT_COLORS.mid)).toEqual({ bottom: '#ffebc7', top: '#ffc188', from: 0, to: 50 });
    expect(parseTwoStop(DEFAULT_COLORS.sky)).toEqual({ bottom: '#d3f2ff', top: '#88c7ff', from: 0, to: 100 });
  });

  it('writes CSS the server accepts, and reads it back', () => {
    const g = { bottom: '#102030', top: '#ffffff', from: 10, to: 60 };
    const css = twoStopCss(g);
    expect(css).toBe('linear-gradient(0deg, rgb(16, 32, 48) 10%, rgb(255, 255, 255) 60%)');
    expect(isPlanetColor(css)).toBe(true);
    expect(parseTwoStop(css)).toEqual(g);
  });

  it('keeps the stops in order and in range', () => {
    expect(twoStopCss({ bottom: '#000000', top: '#ffffff', from: 80, to: 120 })).toBe(
      'linear-gradient(0deg, rgb(0, 0, 0) 80%, rgb(255, 255, 255) 100%)',
    );
    expect(twoStopCss({ bottom: '#000000', top: '#ffffff', from: 70, to: 30 })).toBe(
      'linear-gradient(0deg, rgb(0, 0, 0) 30%, rgb(255, 255, 255) 30%)',
    );
  });

  it('leaves custom CSS to the text field', () => {
    expect(parseTwoStop('rgb(1, 2, 3)')).toBeNull();
    expect(parseTwoStop('linear-gradient(90deg, #000 0%, #fff 100%)')).toBeNull();
    expect(parseTwoStop('linear-gradient(0deg, rgba(0,0,0,0.5) 0%, #fff 100%)')).toBeNull();
    expect(parseTwoStop('linear-gradient(0deg, #000 0%, #888 50%, #fff 100%)')).toBeNull();
  });

  it('converts colours for the native picker', () => {
    expect(toHex('#ABC')).toBe('#aabbcc');
    expect(toHex('rgba(255, 209, 136, 1)')).toBe('#ffd188');
    expect(toHex('rgba(255, 209, 136, 0.4)')).toBeNull();
    expect(toHex('red')).toBeNull();
  });
});
