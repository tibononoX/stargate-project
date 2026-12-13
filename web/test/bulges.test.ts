// The ground pushed up round the gate's legs and the DHD's feet (src/tuner/camera/bulges.ts; docs/land-up-close-plan/16, phase 1).
import { describe, expect, it } from 'vitest';
import { BULGE_RANGE, BULGE_REACH, BULGES_GLSL, CONTACT, DHD_FEET, DHD_SPOT, LEGS, bulgeAt, bulgeNumbers, bulgesFor, contactAt, offFeet } from '../src/tuner/camera/bulges.ts';
import { WORLD_NUMBERS } from '../src/tuner/camera/worldGlsl.ts';

const worlds = Array.from({ length: 40 }, (_, k) => bulgesFor(1000 + 37 * k));

describe('the bulges', () => {
  it('are each world\'s own, a few centimetres high and a decimetre or so wide, within their ranges', () => {
    for (const b of worlds) {
      for (const [v, [lo, hi]] of [[b.gate.high, BULGE_RANGE.gateHigh], [b.gate.wide, BULGE_RANGE.gateWide], [b.dhd.high, BULGE_RANGE.dhdHigh], [b.dhd.wide, BULGE_RANGE.dhdWide], [b.inside, BULGE_RANGE.inside]] as const) {
        expect(v).toBeGreaterThanOrEqual(lo);
        expect(v).toBeLessThanOrEqual(hi);
      }
      expect(b.gate.high).toBeLessThanOrEqual(0.07);
      expect(b.gate.wide).toBeLessThanOrEqual(0.13);
    }
    expect(new Set(worlds.map((b) => b.gate.high.toFixed(4))).size).toBeGreaterThan(30);
    expect(bulgesFor(1234)).toEqual(bulgesFor(1234));
  });

  it('a berm against each of the gate\'s legs, as high as its world says give or take its raggedness, gone a few widths off', () => {
    for (const b of worlds.slice(0, 8))
      for (const side of [-1, 1])
        for (const face of [-1, 1]) {
          const lean = 1 + b.lean * face;
          const against = bulgeAt((side * (LEGS.from + LEGS.to)) / 2, face * LEGS.thick, b);
          expect(against).toBeGreaterThan(b.gate.high * lean * (1 - b.ragged / 2) - 1e-9);
          expect(against).toBeLessThan(b.gate.high * lean * (1 + b.ragged / 2) + 1e-9);
          expect(bulgeAt((side * (LEGS.from + LEGS.to)) / 2, face * (LEGS.thick + 3.1 * b.gate.wide), b)).toBe(0);
        }
  });

  it('little of it inside the ring: so many times narrower there than outside it', () => {
    for (const b of worlds.slice(0, 8)) {
      const d = 1.5 * b.gate.wide;
      const outside = bulgeAt(LEGS.to + d, 0, b);
      const inside = bulgeAt(LEGS.from - d, 0, b);
      expect(inside).toBeLessThan(outside * 0.2 + 1e-6);
      expect(bulgeAt(0, 0, b)).toBe(0);
    }
  });

  it('a low mound round the DHD\'s feet, none far off', () => {
    for (const b of worlds.slice(0, 8)) {
      // (Within the line round its feet, as high as its world says.)
      expect(bulgeAt(DHD_SPOT.x, DHD_SPOT.z, b)).toBeGreaterThan(b.dhd.high * (1 - b.ragged / 2) - 1e-9);
      expect(bulgeAt(30, 30, b)).toBe(0);
      // (Nothing past its reach, on any world.)
      for (const r of BULGE_REACH) expect(bulgeAt(r.x + r.r + 0.01, r.z, b)).toBe(0);
    }
  });

  it('on the card the same formula, its world\'s numbers in the world\'s block, not in its text', () => {
    expect(BULGES_GLSL).toContain('float bulgeAt(vec2 p)');
    for (const name of Object.keys(bulgeNumbers())) {
      expect(WORLD_NUMBERS.map(([n]) => n)).toContain(name);
      expect(BULGES_GLSL).toContain(name);
    }
    for (const b of worlds.slice(0, 3)) for (const v of [b.gate.high, b.dhd.wide, b.ragged]) expect(BULGES_GLSL).not.toContain(String(+v.toFixed(6)));
  });
  it("the DHD's by the line round its feet, as it stands: its middle within it, none of its line's places farther than its reach", () => {
    expect(offFeet(DHD_SPOT.x, DHD_SPOT.z)).toBe(0);
    expect(offFeet(DHD_SPOT.x + 2, DHD_SPOT.z)).toBeGreaterThan(1);
    for (const [x, z] of DHD_FEET) expect(Math.hypot(x - DHD_SPOT.x, z - DHD_SPOT.z)).toBeLessThan(BULGE_REACH[1].r);
  });

  it("shades the ground where it meets the gate's legs and the DHD's feet, darkest against them, gone half a metre off", () => {
    const x = (LEGS.from + LEGS.to) / 2;
    expect(contactAt(x, LEGS.thick)).toBe(1);
    expect(contactAt(x, LEGS.thick + 0.1)).toBeLessThan(0.3);
    expect(contactAt(x, LEGS.thick + 0.6)).toBeLessThan(0.01);
    expect(contactAt(DHD_SPOT.x, DHD_SPOT.z)).toBeCloseTo(CONTACT.dhd, 6);
    expect(contactAt(0, 3)).toBeLessThan(0.01);
    expect(BULGES_GLSL).toContain('float contactAt(vec2 p)');
  });
});
