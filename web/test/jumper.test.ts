// The puddle jumper (src/tuner/ships/jumper.ts), redone from scratch on 2026-12-11: its size and shape (one tube, flat under, its nose cut
// aslant with a brow over its face and a cheek standing forward either side, its rear leaning the other way, its pods' housings running past
// it, its sides plates on a sunk base, the channels between them open at the nose, its belly a tray hanging under them, made to go through a
// gate) and its mesh, whole all round.
import { describe, expect, it } from 'vitest';
import { HORIZON_RADIUS } from '../src/lib/gateShine.ts';
import { CORNERS, JUMPER, LAMPS, MAT, SHAPE, STRIDE, WALL, ends, halfAt, makeJumper, section } from '../src/tuner/ships/jumper.ts';

const jumper = makeJumper();
const corners = (data: Float32Array) => Array.from({ length: data.length / STRIDE }, (_, k) => data.subarray(k * STRIDE, (k + 1) * STRIDE));

type V3 = [number, number, number];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const faces = Array.from({ length: jumper.solid.length / STRIDE / 3 }, (_, k) => {
  const p = [0, 1, 2].map((c): V3 => [0, 1, 2].map((a) => jumper.solid[(k * 3 + c) * STRIDE + a]!) as V3);
  const [e1, e2] = [sub(p[1]!, p[0]!), sub(p[2]!, p[0]!)];
  return { p: p[0]!, e1, e2, n: cross(e1, e2) };
});
/** The first face a ray meets: how far along it (m), and whether its front (the side drawn) or its back. Of two in one place, the front. */
function meet(from: V3, way: V3): { far: number; back: boolean } {
  let [far, back] = [Infinity, false];
  for (const f of faces) {
    const q = cross(way, f.e2);
    const det = dot(f.e1, q);
    if (Math.abs(det) < 1e-12) continue;
    const s = sub(from, f.p);
    const u = dot(s, q) / det;
    if (u < 0 || u > 1) continue;
    const r = cross(s, f.e1);
    const v = dot(way, r) / det;
    if (v < 0 || u + v > 1) continue;
    const t = dot(f.e2, r) / det;
    if (t <= 0 || t > far + 1e-4) continue;
    const behind = dot(f.n, way) > 0;
    if (t < far - 1e-4) [far, back] = [t, behind];
    else if (!behind) back = false;
  }
  return { far, back };
}

describe('the puddle jumper', () => {
  it('is as big as it says, its belly hanging under its floor, as wide either side', () => {
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    for (const c of corners(jumper.solid))
      for (let k = 0; k < 3; k++) {
        lo[k] = Math.min(lo[k]!, c[k]!);
        hi[k] = Math.max(hi[k]!, c[k]!);
      }
    expect(lo[1]).toBeCloseTo(-JUMPER.hang, 6);
    expect(JUMPER.tall).toBeCloseTo(SHAPE.tall + JUMPER.hang, 9);
    // (Its plates stand a few centimetres out of the hull's own size; the hood carries the roof forward, no higher.)
    expect(hi[1]!).toBeGreaterThan(SHAPE.tall - 1e-3);
    expect(hi[1]!).toBeLessThan(SHAPE.tall + 0.06);
    expect(hi[0]! - lo[0]!).toBeGreaterThan(JUMPER.wide - 1e-3);
    expect(hi[0]! - lo[0]!).toBeLessThan(JUMPER.wide + 0.1);
    // (From its cheeks' tips to its roof's rear edge, the owner's 9.11 m.)
    expect(hi[2]! - lo[2]!).toBeCloseTo(JUMPER.long, 2);
    expect(hi[2]!).toBeCloseTo(SHAPE.long / 2, 2);
    // (As wide either side; its windshield and the plates round it are not the same on both, as the set piece's are not.)
    expect(lo[0]! + hi[0]!).toBeCloseTo(0, 3);
  });

  it('goes through a gate with room to spare, its pods in', () => {
    const middle = (SHAPE.tall - JUMPER.hang) / 2;
    let far = 0;
    for (const c of corners(jumper.solid)) far = Math.max(far, Math.hypot(c[0]!, c[1]! - middle));
    expect(far).toBeLessThan(HORIZON_RADIUS - 0.5);
  });

  it('is a tube some 9.1 m long, 3.6 m wide and 3.1 m tall, widest under half way up, flat under, round over', () => {
    expect(JUMPER.long).toBeGreaterThan(8.6);
    expect(JUMPER.long).toBeLessThan(9.3);
    expect(JUMPER.wide).toBeGreaterThan(3.4);
    expect(JUMPER.wide).toBeLessThan(3.8);
    // (The card of the show's own model says 3 m.)
    expect(JUMPER.tall).toBeGreaterThan(2.9);
    expect(JUMPER.tall).toBeLessThan(3.3);
    expect(SHAPE.waist).toBeLessThan(SHAPE.tall / 2);
    expect(halfAt(SHAPE.waist)).toBeCloseTo(JUMPER.wide / 2, 6);
    expect(halfAt(0)).toBeCloseTo(SHAPE.keel, 3);
    expect(halfAt(SHAPE.tall)).toBeCloseTo(0, 6);
    // (Narrower the further from its waist, both ways.)
    for (let y = SHAPE.waist; y + 0.05 < SHAPE.tall; y += 0.05) expect(halfAt(y + 0.05)).toBeLessThan(halfAt(y));
    for (let y = SHAPE.waist; y - 0.05 > 0; y -= 0.05) expect(halfAt(y - 0.05)).toBeLessThan(halfAt(y));
  });

  it('has its section from the middle of its floor round to the middle of its roof, evenly, with a corner at each height asked for', () => {
    const half = section(SHAPE, 0.04, [SHAPE.lip, 1.7]);
    expect(half[0]!.p).toEqual([0, 0]);
    expect(half[half.length - 1]!.p).toEqual([0, SHAPE.tall]);
    for (const y of [SHAPE.lip, 1.7]) expect(half.some((c) => Math.abs(c.p[1] - y) < 1e-9)).toBe(true);
    for (let k = 1; k < half.length; k++) {
      const [a, b] = [half[k - 1]!, half[k]!];
      expect(Math.hypot(b.p[0] - a.p[0], b.p[1] - a.p[1])).toBeLessThan(0.045);
      if (b.p[1] > 1e-9) expect(Math.abs(b.p[0] - halfAt(b.p[1]))).toBeLessThan(0.01);
      expect(Math.hypot(...b.n)).toBeCloseTo(1, 6);
    }
  });

  it('leans at both ends: its face from the front edge of its floor back to the roof, its roof reaching further back than its floor', () => {
    const e = ends();
    expect(SHAPE.lip).toBe(0);
    expect(e.faceAt(0)).toBeCloseTo(JUMPER.long / 2, 9);
    expect(e.faceAt(SHAPE.tall)).toBeLessThan(e.faceAt(0) - 2.5);
    expect(e.rearAt(SHAPE.tall)).toBeCloseTo(-JUMPER.long / 2, 9);
    expect(e.rearAt(0)).toBeGreaterThan(e.rearAt(SHAPE.tall) + 1.2);
    // (The face leans back some 40 to 50° from upright: 44° from the floor on the measured model.)
    const lean = (Math.atan2(SHAPE.noseRun, SHAPE.tall - SHAPE.lip) * 180) / Math.PI;
    expect(lean).toBeGreaterThan(40);
    expect(lean).toBeLessThan(50);
  });

  it('has a cheek either side of its face and a brow over it, all as far forward of it, the cheeks from their foot up to beside the windshield', () => {
    const e = ends();
    // (How far forward of the face, set back from the nose's plane, the hull reaches at its edge so high up.)
    const reach = (y: number) => {
      let far = -Infinity;
      for (const c of corners(jumper.solid)) if (Math.abs(c[1]! - y) < 0.03 && Math.abs(c[0]!) > halfAt(y) - 0.05 && c[2]! > 0) far = Math.max(far, c[2]! - e.faceAt(c[1]!) + 0.115 / e.faceOut[2]);
      return far;
    };
    for (const y of [0.65, 1, 1.3, 2.35, 2.5, 2.6]) expect(Math.abs(reach(y) - 0.352), `at ${y} m`).toBeLessThan(0.02);
    expect(Math.abs(reach(1.95))).toBeLessThan(0.03);
    // (Under their tip they slope back to the floor at the face's foot.)
    expect(Math.abs(reach(0))).toBeLessThan(0.06);
    expect(reach(0.18)).toBeGreaterThan(0.3);
    // The windshield's lower corners are some 1.1 m up: the cheeks end well over them.
    expect(reach(1.45)).toBeGreaterThan(0.3);
  });

  it('has a brow as thick all along, its inside straight back along the hull to the face, as the cheeks’ inner sides', () => {
    const e = ends();
    const half = section(SHAPE, 0.01);
    for (const side of [1, -1])
      for (const r of [4.15, 4.3, 4.6, 4.8, 5.05, 5.3]) {
        const c = half.find((q) => q.s >= r)!;
        const n: V3 = [side * c.n[0], c.n[1], 0];
        const face = e.faceAt(c.p[1]) - 0.115 / e.faceOut[2];
        // (Its inside and its outside met square to the hull, from under it and from over it, at three places between the face, further forward
        // so far down, and its front.)
        const deep = [0.19, 0.25, 0.31].map((z) => {
          const at: V3 = [side * c.p[0], c.p[1], face + z];
          const [under, over] = [meet(sub(at, mul(n, 0.16)), n), meet([at[0] + n[0], at[1] + n[1], at[2]], mul(n, -1))];
          expect(under.back || over.back, `open at ${r}`).toBe(false);
          return { inside: 0.16 - under.far, thick: 0.16 - under.far - (over.far - 1) };
        });
        for (const d of deep) {
          expect(d.thick, `how thick at ${r}`).toBeGreaterThan(0.062);
          expect(d.thick, `how thick at ${r}`).toBeLessThan(0.1);
          expect(Math.abs(d.inside - deep[0]!.inside), `straight back at ${r}`).toBeLessThan(0.003);
        }
      }
  });

  it('is darker on its face the more of the sky its brow and its cheeks hide', () => {
    const e = ends();
    const up: V3 = [0, SHAPE.tall / Math.hypot(SHAPE.tall, SHAPE.noseRun), -SHAPE.noseRun / Math.hypot(SHAPE.tall, SHAPE.noseRun)];
    // (The face's own colour near a place on it: across, up it.)
    const shade = (x: number, v: number) => {
      let [best, near] = [0, 0.12];
      for (const c of corners(jumper.solid)) {
        const p: V3 = [c[0]!, c[1]!, c[2]! - SHAPE.long / 2];
        if (Math.abs(dot(p, e.faceOut) + 0.115) > 1e-4 || c[13] !== MAT.hull || dot([c[3]!, c[4]!, c[5]!], e.faceOut) < 0.999) continue;
        const off = Math.hypot(p[0] - x, dot(p, up) - v);
        if (off < near) [near, best] = [off, c[7]!];
      }
      return best;
    };
    const open = shade(0, 1.4);
    expect(open).toBeGreaterThan(0.2);
    for (const x of [0, 0.5, -0.5]) {
      const under = [3.8, 3.6].map((v) => shade(x, v));
      expect(under[0]!, `close under the brow at ${x}`).toBeLessThan(open * 0.55);
      expect(under[1]!, `further down at ${x}`).toBeGreaterThan(under[0]!);
    }
    for (const side of [1, -1]) expect(shade(side * 1.36, 0.8), 'beside a cheek').toBeLessThan(open * 0.8);
  });

  it('has a windshield with two pockets sunk in its face, the steps under it deep, and a deeper slot along their foot', () => {
    const e = ends();
    const up: V3 = [0, SHAPE.tall / Math.hypot(SHAPE.tall, SHAPE.noseRun), -SHAPE.noseRun / Math.hypot(SHAPE.tall, SHAPE.noseRun)];
    // (How far behind the nose's plane its skin is, square to it: so far across, so far up the plane.)
    const sunk = (x: number, v: number) => meet([x, up[1] * v + e.faceOut[1], SHAPE.long / 2 + up[2] * v + e.faceOut[2]], mul(e.faceOut, -1)).far - 1;
    const face = sunk(1.3, 1.6);
    expect(face).toBeCloseTo(0.115, 2);
    for (const [name, x, v] of [['under the windshield', 0.8, 1.28], ['over the second step', -0.6, 1.0], ['over the slot', 0.3, 0.55]] as const) expect(sunk(x, v) - face, name).toBeGreaterThan(0.06);
    for (const [name, x, v] of [['the tongue from starboard', -0.8, 1.18], ['the tongue from port', 0.9, 0.85]] as const) expect(Math.abs(sunk(x, v) - face), name).toBeLessThan(0.005);
    expect(sunk(0, 3.5) - face).toBeGreaterThan(0.04);
    expect(sunk(0, 0.44) - face).toBeGreaterThan(0.13);
  });

  it('has its sides’ channels run out open at both its ends, nothing of them standing over the plates beside them', () => {
    const e = ends();
    const half = section(SHAPE, 0.01);
    // (Forward or back along the hull from a place on its side: so far along from its rear, round from its floor's middle, off its surface.)
    const along = (side: number, u: number, r: number, h: number, way: 1 | -1) => {
      const c = half.find((q) => q.s >= r)!;
      return meet([side * (c.p[0] + c.n[0] * h), c.p[1] + c.n[1] * h, e.rear + u], [0, 0, way]).far;
    };
    const open: [string, number, number, number, 1 | -1][] = [
      ['the recess over the cheek', 7, 3.27, -0.07, 1], ['the channel under the brow’s end', 6.2, 3.99, -0.07, 1], ['the one low down by the nose', 8.4, 2, -0.07, 1],
      ['the roof by the brow', 5.9, 5.2, 0.004, 1], ['its lower plate', 5.9, 4.7, -0.016, 1], ['its shoulder', 6, 4.2, -0.041, 1], ['the fore plate', 6, 3.7, 0.004, 1],
      ['the channel over the pod’s housing', 1.2, 3.08, -0.07, -1], ['the one under the roof’s shoulder', 1.2, 4.41, -0.07, -1], ['the aft plate', 1, 3.6, -0.041, -1], ['the roof aft', 0.5, 4.7, -0.016, -1],
    ];
    for (const side of [1, -1]) for (const [name, u, r, h, way] of open) expect(along(side, u, r, h, way), `${name} (${side})`).toBe(Infinity);
  });

  it('has its sides and its roof as plates at their own levels, channels between them down to a sunk base, the same on both sides', () => {
    const e = ends();
    const half = section(SHAPE, 0.01);
    // (How deep under the hull's surface its skin is at a place on its side: so far along from its rear, so far round from its floor's middle.)
    const deep = (side: number, u: number, r: number) => {
      const c = half.find((q) => q.s >= r)!;
      const way: V3 = [-side * c.n[0], -c.n[1], 0];
      const { far, back } = meet([side * (c.p[0] + c.n[0]), c.p[1] + c.n[1], e.rear + u], way);
      expect(back).toBe(false);
      return far - 1;
    };
    for (const side of [1, -1]) {
      const plates: [string, number, number, number][] = [
        ['the six-sided plate', 4.5, 3.1, 0.02], ['the fore plate', 5.9, 2.6, 0], ['the pod’s housing', 2.2, 2.8, 0],
        ['the aft plate', 2.4, 3.75, 0.045], ['the raised band by the nose', 7.2, 2.16, -0.015], ['the roof', 3, 5.3, 0],
      ];
      for (const [name, u, r, level] of plates) expect(Math.abs(deep(side, u, r) - level), `${name} (${side})`).toBeLessThan(0.006);
      const channels: [string, number, number][] = [
        ['over the six-sided plate', 4.6, 3.515], ['behind it, over the pod’s housing', 1.9, 3.08], ['under the roof’s shoulder', 3, 4.41], ['the next one down', 3.4, 3.99],
        ['down the middle of the side', 5.14, 2.0], ['by the nose', 7.2, 2.49], ['low down by the nose', 7.6, 1.89], ['the recess aft', 1.1, 3.38], ['the recess over the cheek', 7.05, 3.27],
      ];
      for (const [name, u, r] of channels) {
        expect(deep(side, u, r), `${name} (${side})`).toBeGreaterThan(0.12);
        expect(deep(side, u, r), `${name} (${side})`).toBeLessThan(0.15);
      }
    }
  });

  it('has its pods’ housings running on past its rear low down either side, in line with it at their top', () => {
    const e = ends();
    const last = (side: number, y: number) =>
      corners(jumper.solid).reduce((m, c) => (Math.sign(c[0]!) === side && Math.abs(c[1]! - y) < 0.04 && Math.abs(c[0]!) > 1.6 ? Math.min(m, c[2]!) : m), Infinity);
    for (const side of [-1, 1]) {
      expect(last(side, 0.7)).toBeLessThan(e.rearAt(0.7) - 0.25);
      expect(last(side, 1.36)).toBeGreaterThan(e.rearAt(1.36) - 0.15);
      expect(last(side, 0.4)).toBeGreaterThan(e.rearAt(0.4) - 0.05);
    }
  });

  it('has its belly a tray under its floor, narrower than its sides, a field sunk in its bottom, a spine down its middle not so deep', () => {
    const under = corners(jumper.solid).filter((c) => c[1]! < -0.16);
    expect(under.length).toBeGreaterThan(0);
    for (const c of under) expect(Math.abs(c[0]!)).toBeLessThan(halfAt(0) - 0.25);
    // (The corners facing down, between its rear and its nose: on the tray's bottom, in the field, on the spine.)
    const down = corners(jumper.solid).filter((c) => c[4]! < -0.9 && c[1]! < -0.2 && c[2]! > -2.6 && c[2]! < 3.5);
    const where = (x0: number, x1: number) => down.filter((c) => Math.abs(c[0]!) >= x0 && Math.abs(c[0]!) <= x1).map((c) => c[1]! + JUMPER.hang);
    const [frame, field, spine] = [where(1.0, 1.3), where(0.33, 1.0), where(0, 0.32)];
    expect(Math.min(...frame)).toBeCloseTo(0, 6);
    expect(Math.max(...field)).toBeGreaterThan(0.1);
    expect(spine.some((y) => y > 0.02 && y < Math.max(...field) - 0.02)).toBe(true);
  });

  it('is whole all round: from wherever it is seen, the first face met is seen from its front', () => {
    // (Backs are not drawn: one met first is a hole on screen. Rays from all round, the same each time, into the box that holds it.)
    let seed = 11;
    const next = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    let met = 0;
    const through: string[] = [];
    for (let k = 0; k < 1500; k++) {
      const [yaw, lift] = [next() * 2 * Math.PI, ((next() * 140 - 60) * Math.PI) / 180];
      const way: V3 = [-Math.sin(yaw) * Math.cos(lift), -Math.sin(lift), -Math.cos(yaw) * Math.cos(lift)];
      const at: V3 = [(next() * 2 - 1) * 1.7, next() * 3 - JUMPER.hang, (next() * 2 - 1) * 4.4];
      const { far, back } = meet([at[0] - 20 * way[0], at[1] - 20 * way[1], at[2] - 20 * way[2]], way);
      if (far === Infinity) continue;
      met++;
      if (back) through.push(at.map((v, a) => (v + (far - 20) * way[a]!).toFixed(2)).join(' '));
    }
    expect(met).toBeGreaterThan(1000);
    expect(through).toEqual([]);
    // (Slivers those rays are too few to find, each open once: by the brow where the roof's plates step, between a cheek's top and the recess
    // beside it, along the floor's edge under the nose, where a pod's shell runs into the rear.)
    const slivers: [string, V3, V3][] = [
      ['the roof’s step', [0.447, 2.678, 1.858], [-0.9565, 0.1908, 0.2208]],
      ['the cheek’s top', [1.643, 1.441, 2.912], [-0.6133, -0.4695, 0.6351]],
      ['the floor’s edge', [1.557, 0, 4.31], [-0.438, -0.035, 0.898]],
      ['the pod’s shell', [1.676, 1.344, -3.814], [-0.2434, -0.4695, -0.8487]],
    ];
    for (const side of [1, -1])
      for (const [name, at, way] of slivers) expect(meet([side * (at[0] - 5 * way[0]), at[1] - 5 * way[1], at[2] - 5 * way[2]], [side * way[0], way[1], way[2]]).back, `${name} (${side})`).toBe(false);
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
