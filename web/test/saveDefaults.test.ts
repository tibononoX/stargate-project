import { readdirSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { EDITORS, fileText, isOurs, isPlain } from '../saveDefaults.ts';
import { PLAIN_MIX, forAll } from '../src/lib/ambience/mix.ts';
import { saved, tidy } from '../src/lib/saved.ts';
import { SHUTS_DEFAULTS, WHEN_DEFAULTS, inStep } from '../src/lib/vortex.ts';

describe("the editors' saved defaults", () => {
  it('go over the code’s numbers, of the same names and kinds only', () => {
    const code = { far: 6, follows: true, blue: [0.1, 0.2, 0.3], walk: { apart: 1, lift: 1 } };
    expect(saved(code, {})).toEqual(code);
    expect(saved(code, { far: 8, follows: false, blue: [1, 1, 1], walk: { lift: 0.5 } })).toEqual({ far: 8, follows: false, blue: [1, 1, 1], walk: { apart: 1, lift: 0.5 } });
    expect(saved(code, { far: '8', follows: 1, blue: [1], walk: 3, gone: 2 })).toEqual(code);
    for (const none of [undefined, null, 4, [1]]) expect(saved(code, none)).toEqual(code);
    expect(tidy({ a: 0.1 + 0.2, b: [1 / 3], c: true })).toEqual({ a: 0.3, b: [0.333333], c: true });
  });

  it('have a file each', () => {
    expect(readdirSync(new URL('../src/defaults', import.meta.url)).sort()).toEqual(EDITORS.map((e) => `${e}.ts`).sort());
    expect(fileText({ far: 8 })).toContain('"far": 8');
  });

  it('are written only for a page of this computer, and only plain values', () => {
    expect(isOurs('http://localhost:5182', 'localhost:5182')).toBe(true);
    for (const [origin, host] of [['http://elsewhere.com', 'localhost:5182'], ['http://elsewhere.com', 'elsewhere.com'], ['http://localhost:3000', 'localhost:5182'], [undefined, 'localhost:5182'], [undefined, undefined]]) expect(isOurs(origin, host)).toBe(false);
    expect(isPlain({ a: 1, b: [0.5], c: { d: true, e: 'middle' } })).toBe(true);
    for (const bad of [{ a: null }, { a: NaN }, { a: 'x'.repeat(200) }, { a: { a: { a: { a: { a: { a: 1 } } } } } }]) expect(isPlain(bad)).toBe(false);
  });

  it("keep the wormhole in step with the gate's sound", () => {
    const late = Object.fromEntries(Object.entries(WHEN_DEFAULTS).map(([k, ms]) => [k, ms + 700])) as typeof WHEN_DEFAULTS;
    expect(inStep(late, { ...SHUTS_DEFAULTS, gone: 99999 })).toEqual({ opens: WHEN_DEFAULTS, shuts: { ...SHUTS_DEFAULTS, gone: inStep(late, { ...SHUTS_DEFAULTS, gone: 99999 }).shuts.gone } });
    expect(inStep(late, { ...SHUTS_DEFAULTS, gone: 99999 }).shuts.gone).toBeLessThan(10000);
    expect(inStep({ ...WHEN_DEFAULTS, flecks: -5000 }, SHUTS_DEFAULTS).opens.flecks).toBe(0);
  });

  it("hold the mix of every world, not one world's own birds", () => {
    expect(forAll({})).toEqual(PLAIN_MIX);
    expect(forAll({ families: { rain: -4, wind: 0, nothing: 3 }, far: 2, dip: 0, gateDip: 'x', trims: { hail: 1, bird0: 5, frogs2: -2 } })).toEqual({ families: { rain: -4 }, far: 2, dip: 0, gateDip: 1, trims: { hail: 1, frogs2: -2 } });
  });
});
