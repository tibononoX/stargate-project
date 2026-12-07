// The drops one by one (lib/ambience/waterDrops.ts): what rain on water and the leaves' drips are made of.
import { seededRandom } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { DROP_SECONDS, Field, bubbleDamping, bubblePitch, dropField, hailPlunge, type DropField } from '../src/lib/ambience/waterDrops.ts';

const RATE = 24000;
const field = (kind: DropField, seconds = 4, seed = 1) => dropField(kind, RATE, seededRandom(seed, 2), seconds);
const power = (x: Float32Array) => x.reduce((a, v) => a + v * v, 0) / x.length;
/** The energy in an octave round `f` (a resonator's, its gain one there). */
function octave(x: Float32Array, f: number): number {
  const w = (2 * Math.PI * f) / RATE;
  const a = Math.sin(w) / (2 * Math.SQRT2);
  let x1 = 0, x2 = 0, y1 = 0, y2 = 0, e = 0;
  for (const v of x) {
    const y = (a * v - a * x2 + 2 * Math.cos(w) * y1 - (1 - a) * y2) / (1 + a);
    [x2, x1, y2, y1] = [x1, v, y1, y];
    e += y * y;
  }
  return 10 * Math.log10(e / x.length);
}

describe('a trapped bubble', () => {
  it('rings at its size, and dies in a few cycles: a blip, never a glass pling', () => {
    expect(bubblePitch(0.001)).toBeCloseTo(3260, 0);
    for (const mm of [0.3, 0.5, 1, 2, 4]) {
      const tau = 1 / bubbleDamping(mm / 1000);
      const cycles = tau * bubblePitch(mm / 1000);
      expect(cycles, `${mm} mm`).toBeGreaterThan(4);
      expect(cycles, `${mm} mm`).toBeLessThan(16);
    }
    // A raindrop's, 1 mm: gone in about 3 ms (the old one rang for up to 20).
    expect(1 / bubbleDamping(0.001)).toBeCloseTo(0.0028, 4);
  });
});

describe('a hailstone in water', () => {
  const stone = (size: number, shallow = false, seed = 1) => {
    const field = new Field(RATE, 1, seededRandom(seed, 3));
    hailPlunge(field, 0.01, 1, 0, size, 8000, shallow);
    return field.left;
  };
  const SEEDS = Array.from({ length: 24 }, (_, i) => i + 1);
  const mean = (of: (seed: number) => number) => SEEDS.reduce((a, s) => a + of(s), 0) / SEEDS.length;
  const peak = (x: Float32Array) => x.reduce((m, v) => Math.max(m, Math.abs(v)), 0);

  it('slaps it first, and is over soon: no plop singing on', () => {
    for (const size of [0.006, 0.014, 0.025]) {
      // Its first 4 ms as strong as anything after them, or nearly.
      expect(mean((s) => peak(stone(size, false, s).subarray(0, 0.014 * RATE)) / peak(stone(size, false, s))), String(size)).toBeGreaterThan(0.8);
      expect(mean((s) => power(stone(size, false, s).subarray(0.15 * RATE)) / power(stone(size, false, s))), String(size)).toBeLessThan(0.02);
    }
  });

  it('sounds deeper the bigger it is; in a puddle it knocks on the ground at once instead of hollowing the water', () => {
    const deep = (size: number) => mean((s) => octave(stone(size, false, s), 400) - octave(stone(size, false, s), 4000));
    expect(deep(0.025)).toBeGreaterThan(deep(0.006) + 5);
    // The hollow of a big stone closes some 30 to 60 ms after the slap.
    const late = (shallow: boolean) => mean((s) => power(stone(0.022, shallow, s).subarray(0.038 * RATE, 0.08 * RATE)));
    expect(late(false)).toBeGreaterThan(5 * late(true));
  });
});

describe('the fields of drops', () => {
  it('are loops as loud as each other, each side its own, the same from the same seed', () => {
    for (const kind of Object.keys(DROP_SECONDS) as DropField[]) {
      const [l, r] = field(kind);
      expect(l.length, kind).toBe(4 * RATE);
      for (const v of [...l, ...r]) if (!Number.isFinite(v)) throw new Error(kind);
      // About -22 dB (a little less once the rarest peaks are rounded off).
      const rms = Math.sqrt((power(l) + power(r)) / 2);
      expect(rms, kind).toBeGreaterThan(0.05);
      expect(rms, kind).toBeLessThan(0.081);
      let across = 0;
      l.forEach((v, i) => (across += v * r[i]!));
      expect(across / l.length / Math.sqrt(power(l) * power(r)), kind).toBeLessThan(0.8);
    }
    expect(field('waterBig')).toEqual(field('waterBig'));
    expect(field('waterBig', 4, 2)[0]).not.toEqual(field('waterBig')[0]);
  });

  it('last long enough that no drop is known again', () => {
    for (const [kind, seconds] of Object.entries(DROP_SECONDS)) expect(seconds, kind).toBeGreaterThanOrEqual(kind.startsWith('drip') && kind !== 'dripShower' ? 12 : 7);
  });

  it('sizzle high under a drizzle, bubble lower as it pours, with no thrum on water', () => {
    const [fine] = field('waterFine');
    const [big] = field('waterBig');
    expect(octave(fine, 8000) - octave(fine, 1000)).toBeGreaterThan(6);
    expect(octave(big, 1000) - octave(big, 8000)).toBeGreaterThan(octave(fine, 1000) - octave(fine, 8000) + 5);
    for (const x of [fine, big]) expect(octave(x, 4000) - octave(x, 125)).toBeGreaterThan(15);
    // Hail is heavier than any rain there.
    for (const kind of ['hailWater', 'hailPuddle'] as const) expect(octave(field(kind)[0], 400) - octave(field(kind)[0], 4000), kind).toBeGreaterThan(octave(big, 400) - octave(big, 4000) + 6);
  });

  it("land from the leaves as soft pats: a leaf's a little brighter than the soil's, only the water's with a note", () => {
    const [leaf] = field('dripLeaves', 12);
    const [soil] = field('dripGround', 12);
    const [pool] = field('dripWater', 12);
    expect(octave(leaf, 4000) - octave(leaf, 125)).toBeGreaterThan(octave(soil, 4000) - octave(soil, 125) + 8);
    expect(octave(pool, 1500) - octave(pool, 125)).toBeGreaterThan(10);
    // Sparse: most of the time near silence between them.
    const tenths = Array.from({ length: 120 }, (_, i) => power(leaf.subarray(i * 2400, (i + 1) * 2400))).sort((a, b) => a - b);
    expect(10 * Math.log10(tenths[110]! / tenths[30]!)).toBeGreaterThan(12);
    // No click in them, and nothing trailing: over in a few hundredths of a second, most of the loop silent.
    for (const x of [leaf, soil]) {
      expect(octave(x, 1000) - octave(x, 8000)).toBeGreaterThan(8);
      const loud = Array.from({ length: 600 }, (_, i) => power(x.subarray(i * 480, (i + 1) * 480)));
      const most = Math.max(...loud);
      expect(loud.filter((e) => e > most / 1000).length).toBeLessThan(200);
    }
  });
});
