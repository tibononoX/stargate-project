// The puddle jumper (src/tuner/ships/jumper.ts), redone from scratch on 2026-12-11: its size and shape (one tube, flat under, its nose cut
// aslant by its face with a chin under it, its rear leaning the other way, made to go through a gate) and its mesh.
import { describe, expect, it } from 'vitest';
import { HORIZON_RADIUS } from '../src/lib/gateShine.ts';
import { CORNERS, JUMPER, LAMPS, MAT, SHAPE, STRIDE, WALL, ends, halfAt, makeJumper, section } from '../src/tuner/ships/jumper.ts';

const jumper = makeJumper();
const corners = (data: Float32Array) => Array.from({ length: data.length / STRIDE }, (_, k) => data.subarray(k * STRIDE, (k + 1) * STRIDE));

describe('the puddle jumper', () => {
  it('is as big as it says: its floor on the ground, as wide either side', () => {
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    for (const c of corners(jumper.solid))
      for (let k = 0; k < 3; k++) {
        lo[k] = Math.min(lo[k]!, c[k]!);
        hi[k] = Math.max(hi[k]!, c[k]!);
      }
    expect(lo[1]).toBeCloseTo(0, 6);
    // (Its plates stand a few centimetres out of the hull's own size; the hood carries the roof forward, no higher.)
    expect(hi[1]!).toBeGreaterThan(JUMPER.tall - 1e-3);
    expect(hi[1]!).toBeLessThan(JUMPER.tall + 0.06);
    expect(hi[0]! - lo[0]!).toBeGreaterThan(JUMPER.wide - 1e-3);
    expect(hi[0]! - lo[0]!).toBeLessThan(JUMPER.wide + 0.1);
    expect(hi[2]! - lo[2]!).toBeGreaterThan(JUMPER.long - 1e-3);
    expect(hi[2]! - lo[2]!).toBeLessThan(JUMPER.long + 0.3);
    // (As wide either side; its face is not the same on both, as the set piece's is not: fins down one edge, blocks on the other.)
    expect(lo[0]! + hi[0]!).toBeCloseTo(0, 3);
  });

  it('goes through a gate with room to spare, its pods in', () => {
    const middle = JUMPER.tall / 2;
    let far = 0;
    for (const c of corners(jumper.solid)) far = Math.max(far, Math.hypot(c[0]!, c[1]! - middle));
    expect(far).toBeLessThan(HORIZON_RADIUS - 0.5);
  });

  it('is a tube some 8.7 m long, 3.6 m wide and 2.7 m tall, widest under half way up, flat under, round over', () => {
    expect(JUMPER.long).toBeGreaterThan(8.3);
    expect(JUMPER.long).toBeLessThan(9.1);
    expect(JUMPER.wide).toBeGreaterThan(3.4);
    expect(JUMPER.wide).toBeLessThan(3.8);
    expect(JUMPER.tall).toBeGreaterThan(2.6);
    expect(JUMPER.tall).toBeLessThan(3.0);
    expect(SHAPE.waist).toBeLessThan(JUMPER.tall / 2);
    expect(halfAt(SHAPE.waist)).toBeCloseTo(JUMPER.wide / 2, 6);
    expect(halfAt(0)).toBeCloseTo(SHAPE.keel, 3);
    expect(halfAt(JUMPER.tall)).toBeCloseTo(0, 6);
    // (Narrower the further from its waist, both ways.)
    for (let y = SHAPE.waist; y + 0.05 < JUMPER.tall; y += 0.05) expect(halfAt(y + 0.05)).toBeLessThan(halfAt(y));
    for (let y = SHAPE.waist; y - 0.05 > 0; y -= 0.05) expect(halfAt(y - 0.05)).toBeLessThan(halfAt(y));
  });

  it('has its section from the middle of its floor round to the middle of its roof, evenly, with a corner at each height asked for', () => {
    const half = section(SHAPE, 0.04, [SHAPE.lip, 1.7]);
    expect(half[0]!.p).toEqual([0, 0]);
    expect(half[half.length - 1]!.p).toEqual([0, JUMPER.tall]);
    for (const y of [SHAPE.lip, 1.7]) expect(half.some((c) => Math.abs(c.p[1] - y) < 1e-9)).toBe(true);
    for (let k = 1; k < half.length; k++) {
      const [a, b] = [half[k - 1]!, half[k]!];
      expect(Math.hypot(b.p[0] - a.p[0], b.p[1] - a.p[1])).toBeLessThan(0.045);
      if (b.p[1] > 1e-9) expect(Math.abs(b.p[0] - halfAt(b.p[1]))).toBeLessThan(0.01);
      expect(Math.hypot(...b.n)).toBeCloseTo(1, 6);
    }
  });

  it('leans at both ends: its lip some 0.6 m up, a chin under it, its roof reaching further back than its floor', () => {
    const e = ends();
    expect(SHAPE.lip).toBeGreaterThan(0.4);
    expect(SHAPE.lip).toBeLessThan(0.8);
    expect(e.faceAt(SHAPE.lip)).toBeCloseTo(JUMPER.long / 2, 9);
    expect(e.chinAt(0)).toBeLessThan(e.chinAt(SHAPE.lip));
    expect(e.faceAt(JUMPER.tall)).toBeLessThan(e.faceAt(SHAPE.lip) - 3);
    expect(e.rearAt(JUMPER.tall)).toBeCloseTo(-JUMPER.long / 2, 9);
    expect(e.rearAt(0)).toBeGreaterThan(e.rearAt(JUMPER.tall) + 0.8);
    // (The face leans back some 50 to 65° from upright.)
    const lean = (Math.atan2(SHAPE.noseRun, JUMPER.tall - SHAPE.lip) * 180) / Math.PI;
    expect(lean).toBeGreaterThan(50);
    expect(lean).toBeLessThan(65);
  });

  it('is made of whole triangles, each corner with a way it faces and a material', () => {
    expect(jumper.solid.length % (STRIDE * 3)).toBe(0);
    expect(jumper.glass.length % (STRIDE * 3)).toBe(0);
    const mats = new Set<number>(Object.values(MAT));
    for (const c of corners(jumper.solid)) {
      expect(Math.hypot(c[3]!, c[4]!, c[5]!)).toBeCloseTo(1, 4);
      expect(mats.has(c[13]!)).toBe(true);
      expect(c[14] === WALL || (c[14]! >= 0 && c[14]! < CORNERS * 256 && Number.isInteger(c[14]))).toBe(true);
    }
    expect(jumper.solid.length / STRIDE / 3).toBeLessThan(80_000);
    for (const lamp of LAMPS) expect(Math.abs(lamp[0])).toBeLessThan(halfAt(lamp[1]) - 0.1);
  });

  it('holds in a sphere', () => {
    for (const c of corners(jumper.solid)) expect(Math.hypot(c[0]! - jumper.centre[0], c[1]! - jumper.centre[1], c[2]! - jumper.centre[2])).toBeLessThanOrEqual(jumper.radius + 1e-6);
  });
});
