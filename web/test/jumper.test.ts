// The puddle jumper (src/tuner/ships/jumper.ts): its size and shape (a round tube on a low keel, made to go through a gate), its mesh, the
// outlines its plates are drawn with.
import { describe, expect, it } from 'vitest';
import { HORIZON_RADIUS } from '../src/lib/gateShine.ts';
import { CORNERS, ENGINE, JUMPER, LAMPS, MAT, STRIDE, WALL, WINDSHIELD, grown, makeJumper, path } from '../src/tuner/ships/jumper.ts';

const jumper = makeJumper();
const corners = (data: Float32Array) => Array.from({ length: data.length / STRIDE }, (_, k) => data.subarray(k * STRIDE, (k + 1) * STRIDE));

describe('the puddle jumper', () => {
  it('is as big as it says: its keel on the ground, the same on both sides', () => {
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    for (const c of corners(jumper.solid))
      for (let k = 0; k < 3; k++) {
        lo[k] = Math.min(lo[k]!, c[k]!);
        hi[k] = Math.max(hi[k]!, c[k]!);
      }
    expect(lo[1]).toBeGreaterThanOrEqual(-1e-6);
    expect(hi[1]!).toBeGreaterThan(JUMPER.tall - 0.01);
    expect(hi[1]!).toBeLessThan(JUMPER.tall + 0.15);
    expect(hi[0]! - lo[0]!).toBeGreaterThan(JUMPER.wide - 0.01);
    expect(hi[0]! - lo[0]!).toBeLessThan(JUMPER.wide + 0.2);
    expect(hi[2]! - lo[2]!).toBeGreaterThan(JUMPER.long - 0.01);
    expect(hi[2]! - lo[2]!).toBeLessThan(JUMPER.long + 0.15);
    expect(lo[0]! + hi[0]!).toBeCloseTo(0, 5);
  });

  it('goes through a gate with room to spare, its pods in', () => {
    // (About the middle of what it shows from in front: every corner well inside the event horizon.)
    const middle = JUMPER.tall / 2 - 0.05;
    let far = 0;
    for (const c of corners(jumper.solid)) far = Math.max(far, Math.hypot(c[0]!, c[1]! - middle));
    expect(far).toBeLessThan(HORIZON_RADIUS - 0.5);
  });

  it('is a round tube: along its middle, its skin lies on a circle as wide as it is', () => {
    const [r, axis] = [JUMPER.wide / 2, JUMPER.tall - JUMPER.wide / 2];
    let seen = 0;
    for (const c of corners(jumper.solid)) {
      // (The hull's own faces, facing out, over the keel, between the pods' end and the nose.)
      if (c[13] !== MAT.hull || Math.abs(c[2]!) > 0.5 || c[1]! < 0.4) continue;
      const out = (c[0]! * c[3]! + (c[1]! - axis) * c[4]!) / Math.hypot(c[0]!, c[1]! - axis);
      if (out < 0.98) continue;
      seen++;
      // (Its plates stand a few cm proud of it.)
      expect(Math.hypot(c[0]!, c[1]! - axis)).toBeGreaterThan(r - 0.001);
      expect(Math.hypot(c[0]!, c[1]! - axis)).toBeLessThan(r + 0.13);
    }
    expect(seen).toBeGreaterThan(500);
  });

  it('leans the same way at both ends: its roof reaches further back than its keel, its keel further forward than its roof', () => {
    const ends = (low: number, high: number) => {
      let [rear, front] = [Infinity, -Infinity];
      for (const c of corners(jumper.solid)) {
        if (c[13] !== MAT.hull || c[1]! < low || c[1]! > high) continue;
        rear = Math.min(rear, c[2]!);
        front = Math.max(front, c[2]!);
      }
      return { rear, front };
    };
    const [roof, keel] = [ends(JUMPER.tall - 0.3, 9), ends(0, 0.15)];
    expect(roof.rear).toBeLessThan(keel.rear - 1);
    expect(roof.front).toBeLessThan(keel.front - 2.5);
  });

  it('is made of whole triangles, each corner with a way it faces and a material', () => {
    for (const data of [jumper.solid, jumper.glass]) {
      expect(data.length % (STRIDE * 3)).toBe(0);
      expect(data.every(Number.isFinite)).toBe(true);
      for (const c of corners(data)) expect(Math.hypot(c[3]!, c[4]!, c[5]!)).toBeCloseTo(1, 3);
    }
    const mats = new Set<number>(Object.values(MAT));
    for (const c of corners(jumper.solid)) {
      expect(mats.has(c[13]!)).toBe(true);
      // Its edges: a wall, or what glShip.ts reads: five edges' kinds, a diagonal, four corners' kinds.
      expect(c[14] === WALL || (c[14]! >= 0 && c[14]! < CORNERS * 256 && Number.isInteger(c[14]))).toBe(true);
    }
    expect(jumper.solid.length / STRIDE / 3).toBeLessThan(40_000);
    expect(corners(jumper.glass).every((c) => c[13] === MAT.glass)).toBe(true);
  });

  it('has its windshield high on its nose, the same on both sides, and its lamps and engines inside it', () => {
    const o = WINDSHIELD.outline;
    for (const [x, b] of o) expect(o.some(([x2, b2]) => Math.abs(x2 + x) < 1e-9 && Math.abs(b2 - b) < 1e-9)).toBe(true);
    const glass = corners(jumper.glass);
    expect(glass.length).toBeGreaterThan(300);
    for (const c of glass) {
      expect(c[1]!).toBeGreaterThan(JUMPER.tall * 0.45);
      expect(c[1]!).toBeLessThan(JUMPER.tall * 0.92);
      expect(c[2]!).toBeGreaterThan(0);
    }
    for (const lamp of LAMPS) expect(Math.hypot(lamp[0], lamp[1] - (JUMPER.tall - JUMPER.wide / 2))).toBeLessThan(JUMPER.wide / 2 - 0.1);
    expect(Math.hypot(ENGINE.x[1], ENGINE.y[0] - (JUMPER.tall - JUMPER.wide / 2))).toBeLessThan(JUMPER.wide / 2 - 0.1);
    expect(Math.hypot(ENGINE.x[1], ENGINE.y[1] - (JUMPER.tall - JUMPER.wide / 2))).toBeLessThan(JUMPER.wide / 2 - 0.1);
  });

  it('holds in a sphere', () => {
    for (const c of corners(jumper.solid)) expect(Math.hypot(c[0]! - jumper.centre[0], c[1]! - jumper.centre[1], c[2]! - jumper.centre[2])).toBeLessThanOrEqual(jumper.radius + 1e-6);
  });
});

describe("a plate's outline", () => {
  it('goes by cells right, left, up, down and aslant, and closes by itself', () => {
    expect(path(2, 3, 'r4 ur1 u2 l5')).toEqual([[2, 3], [6, 3], [7, 4], [7, 6], [2, 6]]);
    expect(path(0, 0, 'r2 u2 l2 d2')).toEqual([[0, 0], [2, 0], [2, 2], [0, 2]]);
    expect(() => path(0, 0, 'r2 x3')).toThrow();
  });

  it('grows with every corner still on the lattice: straight edges by so many cells, slanted ones along it', () => {
    // An eight-sided one, its corners cut by two cells.
    const eight = path(2, 0, 'r4 ur2 u4 ul2 l4 dl2 d4');
    const more = grown(eight, 1, 2);
    expect(more).toHaveLength(eight.length);
    for (const [x, y] of more) expect(Number.isInteger(x) && Number.isInteger(y)).toBe(true);
    expect(Math.min(...more.map((p) => p[1]))).toBe(-1);
    expect(Math.max(...more.map((p) => p[0]))).toBe(9);
    // (Its slanted edges are still slanted, one cell across for one up.)
    for (let i = 0; i < more.length; i++) {
      const [a, b] = [more[i]!, more[(i + 1) % more.length]!];
      const [dx, dy] = [Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])];
      expect(dx === 0 || dy === 0 || dx === dy).toBe(true);
    }
  });
});
