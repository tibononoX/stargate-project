// Finding settings and long lists' choices by the words typed (lib/find.ts).
import { describe, expect, it } from 'vitest';
import { asked, finds } from '../src/lib/find.ts';

describe('finding by words', () => {
  it('finds what has every word typed, each starting one of its own, in any order', () => {
    expect(finds('fog', 'Fog in the valleys | Among the mountains')).toBe(true);
    expect(finds('val fo', 'Fog in the valleys')).toBe(true);
    expect(finds('ice', 'Device')).toBe(false);
    expect(finds('fog snow', 'Fog in the valleys')).toBe(false);
  });

  it("takes no notice of case, accents, small figures or marks", () => {
    expect(finds('CO2', 'Carbon dioxide CO₂')).toBe(true);
    expect(finds('eclat', 'Éclat')).toBe(true);
    expect(finds("hak'tyl", "Hak'tyl (II)")).toBe(true);
    expect(finds('p3x-888', 'P3X-888')).toBe(true);
  });

  it('leaves everything when nothing is asked', () => {
    expect(asked('  - ')).toBe(false);
    expect(asked('a')).toBe(true);
    expect(finds('', 'Anything')).toBe(true);
  });
});
