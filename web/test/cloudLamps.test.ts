// The moons' light through the clouds before them (lib/cloudLamps.ts).
import { describe, expect, it } from 'vitest';
import { CLOUD_LAMPS, cloudLamps, throughCloud } from '../src/lib/cloudLamps.ts';

const white = { r: 222, g: 220, b: 214 };
const moon = (patch = {}) => ({ x: 400, y: 200, r: 11, lit: 1, color: white, ...patch });
const strength = (night: number, m = moon()) => cloudLamps(night, 670, [m], null, [])[0]?.strength ?? 0;

describe('the night’s lights behind the clouds', () => {
  it('go through a thin cloud, hardly through a thick one, less and less away from them', () => {
    expect(throughCloud(0, 1)).toBeGreaterThan(8 * throughCloud(0, 0));
    let last = Infinity;
    for (const off of [0, 0.02, 0.05, 0.1, 0.3]) {
      expect(throughCloud(off, 1)).toBeLessThan(last);
      last = throughCloud(off, 1);
    }
    expect(throughCloud(0.6, 1)).toBeLessThan(0.01);
  });

  it('are the moons as they are lit, at night, over the horizon; none by day', () => {
    expect(strength(1)).toBeGreaterThan(0.5);
    expect(strength(0)).toBe(0);
    expect(strength(1, moon({ lit: 0.1 }))).toBeLessThan(0.3 * strength(1));
    expect(strength(1, moon({ lit: 0 }))).toBe(0);
    expect(strength(1, moon({ y: 690 }))).toBe(0);
    expect(strength(1, moon({ r: 4 }))).toBeLessThan(strength(1));
  });

  it('are the giant and a far companion too, the strongest kept', () => {
    const all = cloudLamps(1, 670, Array.from({ length: 6 }, (_, i) => moon({ lit: 0.2 + 0.1 * i })), { x: 900, y: 300, r: 250, lit: 1, color: white }, [{ x: 100, y: 100, r: 3, color: white, strength: 1 }]);
    expect(all).toHaveLength(CLOUD_LAMPS);
    expect(all.map((l) => l.strength)).toEqual(all.map((l) => l.strength).sort((a, b) => b - a));
    expect(cloudLamps(1, 670, [], { x: 900, y: 300, r: 250, lit: 1, color: white }, [])).toHaveLength(1);
  });
});
