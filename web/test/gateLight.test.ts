import { describe, expect, it } from 'vitest';
import { gateLightAt, gateLights } from '../src/lib/gateLight.ts';
import { DEFAULT_GLOW_COLOR } from '../src/lib/horizonGlow.ts';

const gate = { cx: 960, top: 54, size: 650 };
const cut = 54 + 650 * 0.95;

describe('gateLightAt (the gate light that a puddle reflects)', () => {
  it('is nothing when the gate is dark', () => {
    expect(gateLightAt(gate, gateLights(0, false, false), cut, 1, 960, cut)).toEqual([0, 0, 0]);
  });

  it('is the wormhole light, full, at the foot of the gate, fading with distance, gone far away', () => {
    const lights = gateLights(0, false, true);
    const at = (x: number, y: number) => gateLightAt(gate, lights, cut, 1, x, y);
    const here = at(960, cut);
    expect(here).toEqual(DEFAULT_GLOW_COLOR);
    // In the surface's own colour, when it is given (measured from it).
    expect(gateLightAt(gate, lights, cut, 1, 960, cut, [0.2, 0.5, 1.1])).toEqual([0.2, 0.5, 1.1]);
    expect(at(960 + 200, cut)[2]).toBeLessThan(here[2]);
    expect(at(960 + 200, cut)[2]).toBeGreaterThan(0);
    expect(at(960 + 2000, cut)).toEqual([0, 0, 0]);
  });

  it('is dimmer by day (the exposure), and orange from the lit chevrons near the ground', () => {
    const night = gateLightAt(gate, gateLights(0, false, true), cut, 1, 960, cut);
    const day = gateLightAt(gate, gateLights(0, false, true), cut, 0.2, 960, cut);
    expect(day[2]).toBeCloseTo(night[2] * 0.2, 5);
    const chevrons = gateLightAt(gate, gateLights(7, true, false), cut, 1, 960 - 300, cut);
    expect(chevrons[0]).toBeGreaterThan(chevrons[2]);
  });
});
