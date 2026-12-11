// The puddle jumper (src/tuner/ships/jumper.ts): its size and shape (a round tube on a low keel, made to go through a gate), its mesh, the
// outlines its plates are drawn with.
import { describe, expect, it } from 'vitest';
import { HORIZON_RADIUS } from '../src/lib/gateShine.ts';
import { CORNERS, JUMPER, LAMPS, MAT, STRIDE, WALL, WINDSHIELD, grown, halfAt, makeJumper, path, sideLattice, stepped, trail } from '../src/tuner/ships/jumper.ts';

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
    // (Its size is over its plates, 4 cm proud: none on the roof's very middle.)
    expect(hi[1]!).toBeGreaterThan(JUMPER.tall - 0.05);
    expect(hi[1]!).toBeLessThan(JUMPER.tall + 0.15);
    expect(hi[0]! - lo[0]!).toBeGreaterThan(JUMPER.wide - 0.05);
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

  it("is a tube of the screen-used model's size and section, fitted to the card's views: widest a little under half way up, flat under", () => {
    // (The card says 3 m tall; its own pictures, all four fitted together, 2.7 m: they lead.)
    expect(JUMPER).toEqual({ long: 8.6, wide: 3.6, tall: 2.7 });
    // (Our tube lies a plate's thickness, 4 cm, inside the size.) Widest at 1.15 to 1.35 m up, nowhere wider.
    let [widest, at] = [0, 0];
    for (let y = 0; y <= JUMPER.tall; y += 0.005) if (halfAt(y) > widest) [widest, at] = [halfAt(y), y];
    expect(widest).toBeCloseTo(JUMPER.wide / 2 - 0.04, 3);
    expect(at).toBeGreaterThan(1.15);
    expect(at).toBeLessThan(1.35);
    expect(halfAt(JUMPER.tall - 0.04)).toBe(0);
    // (Its flat bottom some three fifths as wide as it is; its shoulders as round as an ellipse's, as the card's.)
    expect(halfAt(0) / widest).toBeGreaterThan(0.5);
    expect(halfAt(0) / widest).toBeLessThan(0.66);
    const ellipse = (y: number) => widest * Math.sqrt(1 - ((y - at) / (JUMPER.tall - 0.04 - at)) ** 2);
    expect(Math.abs(halfAt(2.4) - ellipse(2.4))).toBeLessThan(0.03);
    // The hull's own faces about its middle, over the bay sunk under it: each corner within a plate's or a groove's depth of its section.
    const outline: [number, number][] = [];
    for (let y = 0; y <= JUMPER.tall; y += 0.004) outline.push([halfAt(y), y]);
    let seen = 0;
    for (const c of corners(jumper.solid)) {
      if (c[13] !== MAT.hull || Math.abs(c[2]!) > 0.5 || c[1]! < 0.2 || Math.abs(c[5]!) > 0.1) continue;
      seen++;
      let least = Infinity;
      for (const [x, y] of outline) least = Math.min(least, Math.hypot(Math.abs(c[0]!) - x, c[1]! - y));
      expect(least).toBeLessThan(0.1);
    }
    expect(seen).toBeGreaterThan(500);
  });

  it('leans the same way at both ends: its lip some 0.5 m up, a chin under it, its roof reaching further back than its floor', () => {
    const ends = (low: number, high: number) => {
      let [rear, front] = [Infinity, -Infinity];
      for (const c of corners(jumper.solid)) {
        if (c[13] !== MAT.hull || c[1]! < low || c[1]! > high) continue;
        rear = Math.min(rear, c[2]!);
        front = Math.max(front, c[2]!);
      }
      return { rear, front };
    };
    // (The rim stands forward of the face's own cut; the lip's band and the ground's.)
    const [roof, lip, keel] = [ends(JUMPER.tall - 0.3, 9), ends(0.4, 0.62), ends(0, 0.04)];
    expect(roof.rear).toBeLessThan(keel.rear - 1);
    expect(roof.front).toBeLessThan(lip.front - 2.5);
    // (The lip is its foremost edge; the chin runs back from it to the ground.)
    expect(lip.front).toBeGreaterThan(JUMPER.long / 2 - 0.05);
    expect(keel.front).toBeLessThan(lip.front - 0.3);
    expect(keel.front).toBeGreaterThan(lip.front - 0.7);
    const lean = (rise: number, run: number) => (Math.atan2(rise, run) * 180) / Math.PI;
    // (The foremost corner of a band is its lowest, the rearmost its highest: so far apart in height. Some 29° at the nose, 68° at the rear.)
    const nose = lean(JUMPER.tall - 0.3 - 0.62, lip.front - roof.front);
    expect(nose).toBeGreaterThan(26);
    expect(nose).toBeLessThan(33);
    const rear = lean(JUMPER.tall - 0.04, keel.rear - roof.rear);
    expect(rear).toBeGreaterThan(65);
    expect(rear).toBeLessThan(71);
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
    expect(jumper.solid.length / STRIDE / 3).toBeLessThan(50_000);
    expect(corners(jumper.glass).every((c) => c[13] === MAT.glass)).toBe(true);
  });

  it('has its windshield high on its nose, the same on both sides, and its lamps inside it', () => {
    const o = WINDSHIELD.outline;
    for (const [x, b] of o) expect(o.some(([x2, b2]) => Math.abs(x2 + x) < 1e-9 && Math.abs(b2 - b) < 1e-9)).toBe(true);
    const glass = corners(jumper.glass);
    expect(glass.length).toBeGreaterThan(300);
    for (const c of glass) {
      // (From some 1.45 to 2.25 m up, as on the card.)
      expect(c[1]!).toBeGreaterThan(JUMPER.tall * 0.5);
      expect(c[1]!).toBeLessThan(JUMPER.tall * 0.86);
      expect(c[2]!).toBeGreaterThan(0);
    }
    for (const lamp of LAMPS) expect(Math.abs(lamp[0])).toBeLessThan(halfAt(lamp[1]) - 0.1);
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
    // (A carved line is the same, left open.)
    expect(trail(5, 5, 'l2 dl1 l1')).toEqual([[5, 5], [3, 5], [2, 4], [1, 4]]);
    expect(trail(0, 0, 'r2 u2 l2 d2')).toHaveLength(5);
  });

  it('is brought back to level, plumb and 45° steps when its corners have been moved: aslant first, then straight', () => {
    expect(stepped([[0, 0], [5, 2], [5, 6]])).toEqual([[0, 0], [2, 2], [5, 2], [5, 6]]);
    expect(stepped([[0, 0], [4, 0], [4, 0], [4, 3]])).toEqual([[0, 0], [4, 0], [4, 3]]);
    // (Closed: its last corner joined to its first the same way, no corner twice.)
    const ring = stepped([[0, 0], [6, 0], [7, 3], [0, 3]], true);
    for (let k = 0; k < ring.length; k++) {
      const [a, b] = [ring[k]!, ring[(k + 1) % ring.length]!];
      const [dx, dy] = [Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])];
      expect(dx + dy).toBeGreaterThan(0);
      expect(dx === 0 || dy === 0 || dx === dy).toBe(true);
    }
  });

  it("is laid on a lattice of cells some 9 cm a side, up each side from the bottom's corner to the roof's middle", () => {
    const l = sideLattice();
    expect(l.along * l.cell).toBeCloseTo(JUMPER.long, 6);
    expect(l.heights).toHaveLength(l.up + 1);
    expect(l.heights[0]).toBeCloseTo(0, 6);
    for (let q = 1; q <= l.up; q++) expect(l.heights[q]!).toBeGreaterThan(l.heights[q - 1]!);
    expect(l.cell).toBeGreaterThan(0.08);
    expect(l.cell).toBeLessThan(0.1);
    expect(l.heights[l.up]!).toBeCloseTo(JUMPER.tall - 0.04, 2);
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
