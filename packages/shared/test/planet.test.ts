import { describe, expect, it } from 'vitest';
import { isGuestLikeName, isPlanetColor } from '../src/index.js';

describe('isPlanetColor', () => {
  it('accepts the kinds of colours production holds', () => {
    for (const value of [
      'linear-gradient(0deg, rgba(211,242,255,1) 0%, rgba(136,199,255,1) 100%)',
      'linear-gradient(0deg, rgb(255, 235, 199) 0%, rgb(255, 193, 136) 50%)',
      'radial-gradient(circle, #ffd27a 0%, #e8a33c 100%)',
      'rgba(20, 60, 20, 1)',
      '#1a3a1a',
      'hsl(120deg 50% 40%)',
    ]) {
      expect(isPlanetColor(value), value).toBe(true);
    }
  });

  it('refuses anything that could load or inject something', () => {
    for (const value of [
      '',
      'url(https://example.test/x.png)',
      'linear-gradient(red, blue); background: url(x)',
      'red;color:blue',
      'var(--x)',
      'expression(alert(1))',
      'rgba(1,2,3,1',
      'rgba(1,2,3,1))(',
      '"red"',
      String.raw`red\9`, // a CSS escape
      'x'.repeat(256),
    ]) {
      expect(isPlanetColor(value), value).toBe(false);
    }
  });
});

describe('isGuestLikeName', () => {
  it('matches the names guests get', () => {
    expect(isGuestLikeName('Guest1234')).toBe(true);
    expect(isGuestLikeName(' guest ')).toBe(true);
    expect(isGuestLikeName('Guestimate')).toBe(false);
    expect(isGuestLikeName('Hammond')).toBe(false);
  });
});
