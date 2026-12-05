import { describe, expect, it } from 'vitest';
import {
  GLYPHS,
  checkAddress,
  seededAddress,
  dialSequence,
  glyphById,
  glyphByLetter,
  isOnDhd,
  matchDestinations,
  ringAngle,
  routeKind,
} from '../src/index.js';
import { ABYDOS, EARTH, P4, P5, P6, P7, PLANETS, TOLLAN } from './fixtures.js';

describe('glyph catalog', () => {
  it('has the 40 glyphs of the old app, letters A-Z then a-n', () => {
    expect(GLYPHS).toHaveLength(40);
    expect(GLYPHS.map((g) => g.letter).join('')).toBe('ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmn');
    expect(GLYPHS.map((g) => g.id)).toEqual(Array.from({ length: 40 }, (_, i) => i + 1));
    expect(glyphById(1)?.label).toBe('Earth');
    expect(glyphById(40)?.label).toBe('Abydos');
    expect(glyphByLetter('d')?.label).toBe('Orion');
  });

  it('keeps the ring angles of gateSymbols.js', () => {
    // Values copied from legacy/frontend/src/services/gateSymbols.js.
    const legacy: Record<number, number> = { 1: 0, 2: 350.7692307692308, 14: 240, 27: 120.00000000000003, 39: 9.230769230769287, 40: 0 };
    for (const [id, angle] of Object.entries(legacy)) {
      expect(ringAngle(glyphById(Number(id))!)).toBeCloseTo(angle, 9);
    }
  });

  it('only shows the exclusive glyphs on their own planet', () => {
    expect(GLYPHS.filter((g) => g.exclusive).map((g) => g.id)).toEqual([1, 40]);
    expect(isOnDhd(glyphById(1)!, EARTH.poo)).toBe(true);
    expect(isOnDhd(glyphById(1)!, ABYDOS.poo)).toBe(false);
    expect(isOnDhd(glyphById(40)!, ABYDOS.poo)).toBe(true);
    expect(isOnDhd(glyphById(40)!, TOLLAN.poo)).toBe(false);
    expect(isOnDhd(glyphById(2)!, TOLLAN.poo)).toBe(true);
  });
});

describe('checkAddress', () => {
  const B = glyphByLetter('B')!.id;

  it('accepts six distinct ordinary glyphs and a point of origin outside them', () => {
    expect(checkAddress('MNOPQR', B)).toEqual([]);
    expect(checkAddress(TOLLAN.address, TOLLAN.poo)).toEqual([]);
  });

  it('names every problem', () => {
    expect(checkAddress('MNOPQ', B)).toEqual(['length']);
    expect(checkAddress('MNOPQRS', B)).toEqual(['length']);
    expect(checkAddress('MNOPQ?', B)).toEqual(['unknown_glyph']);
    expect(checkAddress('MNOPQM', B)).toEqual(['repeated_glyph']);
    expect(checkAddress('MNOPQA', B)).toEqual(['exclusive_glyph']);
    expect(checkAddress('MNOPQn', B)).toEqual(['exclusive_glyph']);
    expect(checkAddress('MNOPQR', 99)).toEqual(['unknown_poo']);
    expect(checkAddress('MNOPQB', B)).toEqual(['poo_in_address']);
  });

  it('refuses an exclusive point of origin unless asked to (built-in planets)', () => {
    expect(checkAddress(EARTH.address, EARTH.poo)).toEqual(['exclusive_poo']);
    expect(checkAddress(EARTH.address, EARTH.poo, { allowExclusivePoo: true })).toEqual([]);
    expect(checkAddress(ABYDOS.address, ABYDOS.poo, { allowExclusivePoo: true })).toEqual([]);
  });
});

describe('routes', () => {
  it('classifies destinations like the address book', () => {
    expect(routeKind(EARTH, EARTH)).toBe('self');
    expect(routeKind(EARTH, ABYDOS)).toBe('twoWay');
    // P6's address contains B, Tollan's point of origin: Tollan can't dial it.
    expect(routeKind(TOLLAN, P6)).toBe('unreachable');
    // Earth's address contains E, P7's point of origin: Earth can go there, and from P7 Earth is unreachable.
    expect(routeKind(EARTH, P7)).toBe('oneWay');
    expect(routeKind(P7, EARTH)).toBe('unreachable');
  });

  it('gives the sequence to press, ending with our point of origin', () => {
    expect(dialSequence(EARTH, ABYDOS)).toBe('aGOfLdA');
    expect(dialSequence(ABYDOS, EARTH)).toBe('bZEjKcn');
    expect(dialSequence(EARTH, P7)).toBe('UVWXYZA');
    expect(dialSequence(TOLLAN, P6)).toBeNull();
    expect(dialSequence(EARTH, EARTH)).toBeNull();
  });

  it('matches the glyphs dialled so far anywhere in an address, never the dialling planet', () => {
    const ids = (letters: string) => [...letters].map((l) => glyphByLetter(l)!.id);
    const names = (letters: string, from: number) => matchDestinations(ids(letters), PLANETS.values(), from).map((p) => p.id);
    expect(names('', 2)).toEqual([]);
    expect(names('MNOP', 2)).toEqual([P4.id, P5.id]);
    expect(names('MNOPQ', 2)).toEqual([P4.id]);
    expect(names('OPX', 2)).toEqual([P5.id]); // a substring, not only a prefix
    expect(names('MNOP', P4.id)).toEqual([P5.id]);
    expect(names('bZ', 2)).toEqual([EARTH.id]);
    expect(names('bZ', EARTH.id)).toEqual([]);
  });
});

describe('seeded gate addresses', () => {
  it('draws a valid address and point of origin from the seed, the same each time', () => {
    for (const seed of [1, 42, 145908, 999_999_937]) {
      const { address, poo } = seededAddress(seed);
      expect(checkAddress(address, poo)).toEqual([]);
      expect(seededAddress(seed)).toEqual({ address, poo });
    }
    // Different seeds, different addresses (almost always).
    const all = new Set(Array.from({ length: 2000 }, (_, i) => seededAddress(i * 7919 + 1).address));
    expect(all.size).toBeGreaterThan(1990);
  });

  it('draws again while another planet has the address, the same way for everyone', () => {
    const first = seededAddress(42);
    const next = seededAddress(42, (a) => a === first.address);
    expect(next.address).not.toBe(first.address);
    expect(checkAddress(next.address, next.poo)).toEqual([]);
    expect(seededAddress(42, (a) => a === first.address)).toEqual(next);
  });
});
