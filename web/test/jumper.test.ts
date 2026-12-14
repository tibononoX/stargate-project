// The puddle jumper (src/tuner/ships/jumper.ts), redone from scratch on 2026-12-11: its size and shape (one tube, flat under, its nose cut
// aslant with a brow over its face and a cheek standing forward either side, its rear leaning the other way, its roof and the plates beside it
// running on past that as a hood, its pods lower down (jumperPods.test.ts), its sides plates on a sunk base, the channels between them open at both ends,
// its belly a tray hanging under them, made to go through a gate), its ramp (ramp.ts), which turns down to the ground, its inside (cabin.ts: its two
// rooms, the wall that leans between them, what stands in each), and its mesh, whole all round, its ramp up or down.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { HORIZON_RADIUS } from '../src/lib/gateShine.ts';
import { LEAF, OUT, PASSAGE, aftFace, foreFace } from '../src/tuner/ships/bulkhead.ts';
import { BULKHEAD, FLOOR, LAMPS } from '../src/tuner/ships/cabin.ts';
import { SEATS } from '../src/tuner/ships/cockpit.ts';
import { DASH } from '../src/tuner/ships/dash.ts';
import { AFT_FLAG, AFT_RECESS, AFT_SLANT, FORE_FACE, HEADLIGHT, inOne, leafAt, makeJumper, NOSE_CHANNEL, NOSE_SLOT_END, NOSE_STEP } from '../src/tuner/ships/jumper.ts';
import { CORNERS, MAT, Mesh, STRIDE, WALL, WORN, indexed } from '../src/tuner/ships/mesh.ts';
import { Inside, RECESS, WALL as CABIN_WALL } from '../src/tuner/ships/room.ts';
import { EVEN, area2, joined } from '../src/tuner/ships/relief.ts';
import { METAL, PAINT, SUN_SHADOW, steadyWay } from '../src/tuner/ships/glShip.ts';
import { DOOR, RAMP, REAR_SUNK, SLOT_UNDER, doorway, rampAt, rampDown, rampOn, rearSurface, type RampWay } from '../src/tuner/ships/ramp.ts';
import { JUMPER, MEET, SHAPE, ends, halfAt, section } from '../src/tuner/ships/shape.ts';
import { FRAME, GLASS, GLYPHS } from '../src/tuner/ships/windshield.ts';
import { STAND } from '../src/tuner/ships/side.ts';
import type { P2, Surface } from '../src/tuner/ships/relief.ts';
import { corners, dot, facesOf, holesIn as holesOf, meet as meetOf, mul, skin, sub, type Box, type V3 } from './shipRays.ts';

const jumper = makeJumper();
/** All of it with its ramp up; with its ramp down, as it stands on the grass in the viewer, its belly 3 cm off it. */
const STANDS = JUMPER.hang + 0.03;
const shut = inOne(jumper);
const down = inOne(jumper, rampDown(STANDS));

const SHUT = skin(shut);
const DOWN = skin(down);
/** The first face a ray meets, its ramp up if not said. */
const meet = (from: V3, way: V3, faces = SHUT) => meetOf(from, way, faces);
const holesIn = (boxes: readonly Box[], faces = SHUT) => holesOf(boxes, faces);
/** A place by its side: so far round it from its floor's middle (m), so far off its surface, so far along (z); and the way out of it there. */
const FINE = section(SHAPE, 0.01);
function onSide(side: number, r: number, h: number, z: number): { at: V3; out: V3 } {
  const c = FINE.find((q) => q.s >= r)!;
  return { at: [side * (c.p[0] + c.n[0] * h), c.p[1] + c.n[1] * h, z], out: [side * c.n[0], c.n[1], 0] };
}
/** How deep under the hull's surface the deepest of its corners there lies (m): what runs on past its face or its ramp is a shell, nothing hangs under it. */
function deepest(there: (c: Float32Array) => boolean): number {
  const under = corners(jumper.solid).filter(there);
  expect(under.length).toBeGreaterThan(20);
  return Math.max(...under.map((c) => Math.min(...FINE.map((q) => Math.hypot(q.p[0] - Math.abs(c[0]!), q.p[1] - c[1]!)))));
}

describe('the puddle jumper', { timeout: 60_000 }, () => {
  it('is as big as it says, its belly hanging under its floor, as wide either side', () => {
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    for (const c of corners(shut))
      for (let k = 0; k < 3; k++) {
        lo[k] = Math.min(lo[k]!, c[k]!);
        hi[k] = Math.max(hi[k]!, c[k]!);
      }
    // (A plate's rubbed edge is painted 2 mm off it.)
    expect(lo[1]).toBeCloseTo(-JUMPER.hang, 2);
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
    for (const c of corners(shut)) far = Math.max(far, Math.hypot(c[0]!, c[1]! - middle));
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

  it('leans at both ends: its face 37° from the floor, from its front edge back to the roof, its ramp 61° the other way, the roof half a metre past it', () => {
    const e = ends();
    const slope = (up: number, along: number) => (Math.atan2(up, along) * 180) / Math.PI;
    expect(SHAPE.lip).toBe(0);
    expect(e.faceAt(0)).toBeCloseTo(JUMPER.long / 2, 9);
    expect(Math.abs(slope(SHAPE.tall, e.faceAt(0) - e.faceAt(SHAPE.tall)) - 37.4)).toBeLessThan(0.5);
    // (The show's own ramp, solved from two frames of its clip: 60.5°.)
    expect(Math.abs(slope(SHAPE.tall, e.rearAt(0) - e.rearAt(SHAPE.tall)) - 60.5)).toBeLessThan(1);
    expect(e.rear).toBeCloseTo(-JUMPER.long / 2, 9);
    expect(e.rearAt(SHAPE.tall) - e.rear).toBeGreaterThan(0.35);
    expect(e.rearAt(SHAPE.tall) - e.rear).toBeLessThan(0.6);
  });

  it('has a cheek either side of its face and a brow over it, all as far forward of it, the cheeks from their foot up to beside the windshield', () => {
    const e = ends();
    // (How far forward of the face, set back from the nose's plane, the hull reaches at its edge so high up.)
    const reach = (y: number) => {
      let far = -Infinity;
      for (const c of corners(jumper.solid)) if (Math.abs(c[1]! - y) < 0.03 && Math.abs(c[0]!) > halfAt(y) - 0.05 && c[2]! > 0) far = Math.max(far, c[2]! - e.faceAt(c[1]!) + 0.115 / e.faceOut[2]);
      return far;
    };
    for (const y of [0.65, 1, 1.3, 2.35, 2.5, 2.6]) expect(Math.abs(reach(y) - 0.425), `at ${y} m`).toBeLessThan(0.02);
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
        const deep = [0.26, 0.32, 0.38].map((z) => {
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
    // (Forward of the windshield's frame and of the plates over it.)
    expect(deepest((c) => c[1]! > 2.35 && c[2]! > e.faceAt(c[1]!) - 0.115 / e.faceOut[2] + 0.12)).toBeLessThan(0.12);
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
    const open = shade(0, 1.6);
    expect(open).toBeGreaterThan(0.2);
    for (const x of [0, 0.5, -0.5]) {
      const under = [4.35, 4.1].map((v) => shade(x, v));
      expect(under[0]!, `close under the brow at ${x}`).toBeLessThan(open * 0.55);
      expect(under[1]!, `further down at ${x}`).toBeGreaterThan(under[0]!);
    }
    for (const side of [1, -1]) expect(shade(side * 1.38, 0.93), 'beside a cheek').toBeLessThan(open * 0.8);
  });

  it('has a windshield with two pockets sunk in its face, the steps under it deep, and a deeper slot along their foot', () => {
    const e = ends();
    const up: V3 = [0, SHAPE.tall / Math.hypot(SHAPE.tall, SHAPE.noseRun), -SHAPE.noseRun / Math.hypot(SHAPE.tall, SHAPE.noseRun)];
    // (How far behind the nose's plane its skin is, square to it: so far across, so far up the plane.)
    const sunk = (x: number, v: number) => meet([x, up[1] * v + e.faceOut[1], SHAPE.long / 2 + up[2] * v + e.faceOut[2]], mul(e.faceOut, -1)).far - 1;
    const face = sunk(1.3, 1.845);
    expect(face).toBeCloseTo(0.115, 2);
    for (const [name, x, v] of [['under the windshield', 0.8, 1.48], ['over the second step', -0.6, 1.16], ['over the slot', 0.3, 0.8]] as const) expect(sunk(x, v) - face, name).toBeGreaterThan(0.06);
    for (const [name, x, v] of [['the tongue from starboard', -0.8, 1.365], ['the tongue from port', 0.9, 0.985]] as const) expect(Math.abs(sunk(x, v) - face), name).toBeLessThan(0.005);
    expect(sunk(0, 4.02) - face).toBeGreaterThan(0.04);
    expect(sunk(0, 0.72) - face).toBeGreaterThan(0.12);
    // (Its face ends at the cheeks' tip; under it, between them, a chin set back a few centimetres, down to the sides' foot.)
    const ahead = (x: number, y: number) => SHAPE.long / 2 + 1 - meet([x, y, SHAPE.long / 2 + 1], [0, 0, -1]).far;
    const foot = e.faceAt(0.19) - 0.115 / e.faceOut[2];
    expect(Math.abs(ahead(0, 0.19) - foot)).toBeLessThan(0.01);
    for (const x of [0, 0.5, -0.9]) for (const y of [0.15, 0, -0.1]) expect(foot - ahead(x, y), `the chin at ${x}, ${y}`).toBeGreaterThan(0.02);
    for (const side of [1, -1]) expect(ahead(side * 1.45, 0.15), 'a cheek over it').toBeGreaterThan(foot + 0.2);
  });

  it('has a headlight on the back wall of the slot along its face’s foot, facing forward, seen from ahead, that lights the ground before it when it is on', () => {
    const e = ends();
    const lit = corners(jumper.solid).filter((c) => c[13] === MAT.head);
    expect(lit.length).toBeGreaterThanOrEqual(6);
    for (const c of lit) {
      expect(Math.abs(c[0]!)).toBeLessThan(0.8);
      // (Facing forward, on the slot's back wall: the owner's word, 2026-12-13.)
      expect(c[5]!).toBeGreaterThan(0.7);
      // (Deep in the slot, behind the face's foot.)
      expect(c[2]!).toBeLessThan(e.faceAt(c[1]!) - 0.1);
    }
    // (From ahead and a little below or above, its light is what is met there.)
    for (const eye of [[0, 0.3, 9], [1.2, 0.9, 8], [-0.8, 0.2, 7]] as V3[])
      for (const x of [-0.5, 0, 0.5]) {
        const to: V3 = [x, HEADLIGHT.at[1], HEADLIGHT.at[2]];
        expect(meet(eye, mul(sub(to, eye), 1 / Math.hypot(...sub(to, eye)))).mat, `${x} from ${eye}`).toBe(MAT.head);
      }
    expect(HEADLIGHT.way[2]).toBeGreaterThan(0.95);
    expect(HEADLIGHT.way[1]).toBeLessThan(0);
    // (Its glow, the pool it throws on the ground, its own switch: the renderer's.)
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(shader).toContain('float pool(vec3 g)');
    expect(shader).toContain('pool(v_at)');
    expect(shader).toContain('gl.uniform1f(u.u_head!, look.head)');
  });

  it('has cheeks whose tips are narrow, a third of a metre, no wider further up, a notch cut further out over that', () => {
    const e = ends();
    // (How far out from the middle what is met coming straight at the nose, so high up, begins to be a cheek's front: well forward of the face.)
    const from = (side: number, y: number) => {
      const cheek = (x: number) => SHAPE.long / 2 + 1 - meet([side * x, y, SHAPE.long / 2 + 1], [0, 0, -1]).far > e.faceAt(y) - 0.115 / e.faceOut[2] + 0.3;
      // (Behind what its sides' channels take of its outer edge where they run out at it.)
      let [face, front] = [0.7, halfAt(y) - 0.17];
      expect([cheek(face), cheek(front)]).toEqual([false, true]);
      for (let k = 0; k < 10; k++) {
        const x = (face + front) / 2;
        if (cheek(x)) front = x;
        else face = x;
      }
      return front;
    };
    for (const side of [1, -1]) {
      const wide = [0.2, 0.3, 0.4, 0.5, 0.57, 0.7, 0.95].map((y) => halfAt(y) - from(side, y));
      for (const w of wide.slice(0, 5)) expect(Math.abs(w - 0.335)).toBeLessThan(0.025);
      for (const w of wide.slice(5)) expect(Math.abs(w - 0.245)).toBeLessThan(0.02);
    }
  });

  it('works out the day’s light on its flat faces at the same places, a cell’s pieces one shape where the light lets it, its paint kept clean', () => {
    // (A cell cut down its middle by the triangles of what is laid on it: where the light is even, one square through its corners, two triangles.)
    const halves: P2[][] = [[[0, 0], [0.5, 0], [0.5, 1], [0, 1]], [[0.5, 0], [1, 0], [1, 1], [0.5, 1]]];
    const even = joined(halves, 1, () => 0.8)!;
    expect(even.length).toBe(2);
    expect(even.reduce((m, t) => m + Math.abs(area2(t)) / 2, 0)).toBeCloseTo(1, 12);
    expect(joined(halves, 1, ([x, y]) => 0.5 + 0.2 * x - 0.1 * y)!.length).toBe(2);
    // (Where the light at those corners is not what either side gives, they stay: the pieces as they were.)
    expect(joined(halves, 1, ([x]) => x * x)).toBeNull();
    expect(EVEN).toBeLessThan(0.5 / 255);
    // (On a bent surface its cells follow the bend: all of them kept; flat, the light the same all over, the face whole; in the cabin, where each corner
    // picks up its lamps' light where it is, all of them kept too.)
    const tube: Surface = { at: (a, b, h) => [Math.sin(a) * (1 + h), b, Math.cos(a) * (1 + h)], out: (a) => [Math.sin(a), 0, Math.cos(a)], bends: [] };
    const plane: Surface = { at: (a, b, h) => [a, b, h], out: () => [0, 0, 1], bends: [] };
    const square: P2[] = [[0, 0], [0.5, 0], [0.5, 0.5], [0, 0.5]];
    const made = (to: Mesh, on: Mesh, surf: Surface) => (on.shaded(surf, square, 0, [1, 1, 1], MAT.cabin, () => 1, 0.125), to.out.length / STRIDE / 3);
    const [bent, flat, room] = [new Mesh(), new Mesh(), new Mesh()];
    expect(made(bent, bent, tube)).toBe(32);
    expect(made(flat, flat, plane)).toBe(2);
    expect(made(room, new Inside(room, [], []), plane)).toBe(32);
    // (The ship's faces lit so, some three times fewer than its cells cut them in.)
    const lit = Array.from({ length: jumper.solid.length / STRIDE / 3 }, (_, k) => jumper.solid[k * 3 * STRIDE + 13]).filter((x) => x === MAT.hull || x === MAT.rough).length;
    expect(lit).toBeLessThan(25000);
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    for (const k of Object.keys(PAINT)) expect(shader, k).toContain(`PAINT.${k}`);
    for (const k of Object.keys(METAL)) expect(shader, k).toContain(`METAL.${k}`);
    for (const v of [...Object.values(PAINT), ...Object.values(METAL)]) expect(v).toBeLessThan(1);
    expect(shader).toContain('if (mat == ${MAT.cabin} && col.r > col.b) { col = patina(col); n = hammered(n, 3.0, ${f(METAL.rough)}); }');
  });

  it('is drawn with each corner once and the very triangles it is made of, but those with no area', () => {
    let [made, sent] = [0, 0];
    for (const data of [jumper.solid, jumper.ramp, ...jumper.pods.map((p) => p.data)]) {
      const { corners: c, triangles: t } = indexed(data);
      [made, sent] = [made + data.length / STRIDE, sent + c.length / STRIDE];
      // (In order: each drawn triangle is the next made one that has an area, corner for corner, float for float.)
      let k = 0;
      for (let i = 0; i < data.length; i += STRIDE * 3) {
        const at = (n: number, q: number) => data[i + n * STRIDE + q]!;
        const [u, v] = [[0, 1, 2].map((q) => at(1, q) - at(0, q)), [0, 1, 2].map((q) => at(2, q) - at(0, q))];
        const area = Math.hypot(u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!);
        if (area < 1e-12) continue;
        for (let n = 0; n < 3; n++) expect(Array.from(c.subarray(t[k + n]! * STRIDE, (t[k + n]! + 1) * STRIDE))).toEqual(Array.from(data.subarray(i + n * STRIDE, i + (n + 1) * STRIDE)));
        k += 3;
      }
      expect(k).toBe(t.length);
    }
    // (Some three times fewer corners for the graphics card to work out, all told.)
    expect(sent).toBeLessThan(made / 2.5);
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(shader).toContain('const { corners, triangles } = indexed(data);');
    expect(shader).toContain('gl.drawElements(gl.TRIANGLES, part.count, gl.UNSIGNED_INT, 0);');
    expect(shader).not.toContain('drawArrays');
  });

  it('has glyphs all round its windshield, each on the frame, clear of both its edges and of the others', () => {
    const within = (poly: readonly (readonly number[])[], [x, y]: readonly number[]) =>
      poly.reduce((odd, a, i) => { const b = poly[(i + 1) % poly.length]!; return a[1]! > y! !== b[1]! > y! && x! < ((b[0]! - a[0]!) * (y! - a[1]!)) / (b[1]! - a[1]!) + a[0]! ? !odd : odd; }, false);
    const off = (poly: readonly (readonly number[])[], [x, y]: readonly number[]) =>
      Math.min(...poly.map((a, i) => {
        const b = poly[(i + 1) % poly.length]!;
        const [dx, dy] = [b[0]! - a[0]!, b[1]! - a[1]!];
        const t = Math.max(0, Math.min(1, ((x! - a[0]!) * dx + (y! - a[1]!) * dy) / (dx * dx + dy * dy)));
        return Math.hypot(a[0]! + dx * t - x!, a[1]! + dy * t - y!);
      }));
    expect(GLYPHS.length).toBeGreaterThan(50);
    for (const [k, glyph] of GLYPHS.entries())
      for (const p of glyph) {
        const at = `glyph ${k} at ${p.join(', ')}`;
        expect(within(FRAME, p) && !within(GLASS, p), at).toBe(true);
        expect(Math.min(off(FRAME, p), off(GLASS, p)), at).toBeGreaterThan(0.004);
        for (const [j, other] of GLYPHS.entries()) if (j !== k) expect(within(other, p), `${at}, in glyph ${j}`).toBe(false);
      }
    // (All round it: on each of twelve stretches.)
    const round = new Set(GLYPHS.map((g) => Math.floor(((Math.atan2(g[0]![1] - 2.65, g[0]![0]) + Math.PI) / (2 * Math.PI)) * 12)));
    expect(round.size).toBe(12);
  });

  it('has its plates’ edges rubbed: strips as wide as that goes, just off the plates they lie on', () => {
    // (Not those under a square millimetre, at a plate's corners.)
    const rims = facesOf(shut).filter((f) => f.mat === MAT.rim && Math.hypot(...f.n) > 2e-6);
    expect(rims.length).toBeGreaterThan(2000);
    // (Each a hair over a front of the hull's, the windshield's frame's or the belly's: what it is the edge of.)
    for (const f of rims.filter((_, k) => k % 29 === 0)) {
      const n = mul(f.n, 1 / Math.hypot(...f.n));
      const at: V3 = [0, 1, 2].map((a) => f.p[a]! + (f.e1[a]! + f.e2[a]!) / 3 + n[a]! * 0.001) as V3;
      const under = meet(at, mul(n, -1));
      expect(under.back, at.map((c) => c.toFixed(3)).join(' ')).toBe(false);
      expect(under.far, at.map((c) => c.toFixed(3)).join(' ')).toBeLessThan(0.012);
    }
    for (const c of corners(shut)) if (c[13] === MAT.rim) expect(c[9]).toBeLessThan(WORN * 1.01);
  });

  it('has its sides’ channels run out open at both its ends, nothing of them standing over the plates beside them', () => {
    const e = ends();
    // (Forward or back along the hull from a place on its side: so far along from its rear, round from its floor's middle, off its surface.)
    const along = (side: number, u: number, r: number, h: number, way: 1 | -1) => meet(onSide(side, r, h, e.rear + u).at, [0, 0, way]).far;
    const open: [string, number, number, number, 1 | -1][] = [
      ['the recess over the cheek', 6.5, 3.27, -0.07, 1], ['the channel under the brow’s end', 5.7, 3.99, -0.07, 1], ['the one low down by the nose', 8.2, 2, -0.07, 1],
      ['the roof by the brow', 5.4, 5.2, 0.004, 1], ['its lower plate', 5.5, 4.7, -0.016, 1], ['its shoulder', 5.8, 4.2, -0.041, 1], ['the fore plate', 6, 3.7, 0.004, 1],
      ['the channel over the pod', 1.4, 3.08, -0.07, -1], ['the one under the roof’s shoulder', 1.2, 4.41, -0.07, -1], ['the aft plate', 1, 3.6, -0.041, -1], ['the roof aft', 0.5, 4.7, -0.016, -1],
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
        ['the six-sided plate', 4.5, 3.1, 0.02], ['the fore plate', 5.9, 2.6, 0], ['the pod’s panel', 2.2, 2.9, 0], ['the corner it leaves', 2, 1.9, 0.012],
        ['the aft plate', 2.4, 3.75, 0.045], ['the roof', 3, 5.3, 0], ['a block in its recess', 3.69, 5.06, 0.06], ['the one beside it', 3.83, 5, 0.06],
        // (Faces that stand out of their plates flat, as high all round: under their top, and at their foot; the one like a flag on its own, its foot straight
        // along the hull, as the face on the pod's panel under it, just over and under it at both its ends.)
        ['the face by the nose', 6.2, 2.32, -STAND], ['its foot', 6.6, 1.985, -STAND], ['the plate where it was trimmed', 5.8, 2.03, 0], ['the strip put back along its top', 5.6, 2.18, -STAND], ['the flag aft, at its foot', 1, 3.67, 0.045 - STAND], ['at its head', 1.1, 3.98, 0.045 - STAND],
        ['the flag just over its foot aft', 0.8, 3.665, 0.045 - STAND], ['and fore', 1.7, 3.665, 0.045 - STAND], ['just under it aft', 0.8, 3.643, 0.045], ['and fore', 1.7, 3.643, 0.045],
      ];
      for (const [name, u, r, level] of plates) expect(Math.abs(deep(side, u, r) - level), `${name} (${side})`).toBeLessThan(0.006);
      const channels: [string, number, number][] = [
        ['over the six-sided plate', 4.6, 3.515], ['behind it, over the pod', 1.9, 3.08], ['under the roof’s shoulder', 3, 4.41], ['the next one down', 3.4, 3.99],
        ['down the middle of the side', 5.14, 2.0], ['by the nose', 7.2, 2.49], ['low down by the nose', 7.6, 1.89], ['the recess over the cheek', 6.5, 3.27], ['under the corner the pod leaves', 2.2, 1.62],
      ];
      for (const [name, u, r] of channels) {
        expect(deep(side, u, r), `${name} (${side})`).toBeGreaterThan(0.12);
        expect(deep(side, u, r), `${name} (${side})`).toBeLessThan(0.15);
      }
      expect(deep(side, 1.6, 3.38), `the recess in the aft plate (${side})`).toBeCloseTo(0.1, 2);
      // (The channels round the six-sided plate's slanting edges as wide at two heights: each edge parallel to the one across from it (the owner, 2026-12-13).
      // How wide one is along the hull, so far round, between two places along it.)
      const across = (r: number, from: number, to: number) => {
        const deepIn = Array.from({ length: Math.round((to - from) / 0.002) + 1 }, (_, k) => from + k * 0.002).filter((u) => deep(side, u, r) > 0.08);
        return deepIn.at(-1)! - deepIn[0]!;
      };
      for (const [name, [r0, r1], from, to] of [['aft, over', [3.2, 3.4], 3.6, 4.1], ['aft, under', [2.86, 2.97], 3.55, 4.05], ['fore, over', [3.17, 3.4], 5.05, 5.6], ['fore, under', [2.88, 3.06], 5.05, 5.6]] as const)
        expect(Math.abs(across(r0, from, to) - across(r1, from, to)), `${name} (${side})`).toBeLessThan(0.006);
    }
    // (On the aft plate the flag's head and the edge across its notch run straight along the hull, as its foot does and as the plate's own head, its edge up
    // the notch upright, its long slant parallel to the plate's fore of it; the recess's long edges straight along it too: the owner, 2026-12-13.)
    const slope = ([a, b]: readonly [P2, P2]) => (b[1] - a[1]) / (b[0] - a[0]);
    const flag = AFT_FLAG.map((a, k): [P2, P2] => [a, AFT_FLAG[(k + 1) % AFT_FLAG.length]!]);
    for (const k of [0, 2, 4]) expect(flag[k]![1][1], `the flag's edge ${k}`).toBe(flag[k]![0][1]);
    expect(Math.abs(slope(flag.at(-1)!) - slope(AFT_SLANT))).toBeLessThan(0.005);
    // (Its aft end a point: its head and the slant under it meeting there under 45°, no edge upright.)
    expect(Math.atan(Math.abs(slope(flag[1]!))) / (Math.PI / 180)).toBeLessThan(45);
    for (const [a, b] of flag) expect(b[0], `${a} to ${b}`).not.toBe(a[0]);
    // (The face on the fore plate by the nose, after the owner's words, 2026-12-13: along the hull level; its ends, trimmed aft, parallel, and the end of the
    // slot under it and the step where the upper plate comes down to the nose with them, that slot's end in line with its aft end; its step up parallel to the
    // channel's slant over it; along its top aft a strip put back, its end as steep as its step down. Its edges in order: its fore end, its top fore, its step
    // up, its top, its step down, the strip's top, its end, its foot, its aft end, its foot.)
    const fore = FORE_FACE.map((a, k): [P2, P2] => [a, FORE_FACE[(k + 1) % FORE_FACE.length]!]);
    for (const e of fore) if (Math.abs(slope(e)) < 0.3) expect(e[1][1], `${e[0]} to ${e[1]}`).toBe(e[0][1]);
    const lean = slope(fore[0]!);
    for (const [name, e] of [['its aft end', fore[8]!], ['the slot’s end', NOSE_SLOT_END], ['the step', NOSE_STEP]] as const) expect(Math.abs(slope(e) - lean), name).toBeLessThan(0.002);
    const [u0, r0] = fore[5]![0];
    for (const [u, r] of NOSE_SLOT_END) expect(u - (u0 + (r - r0) / lean)).toBeCloseTo(0, 4);
    expect(Math.abs(slope(fore[2]!) - slope(NOSE_CHANNEL))).toBeLessThan(0.002);
    // (Trimmed, but for the strip along its top: that strip 13 cm high, from the foot of its step down to 0.6 m aft of it, short of the channel down the side.)
    expect(fore.length).toBe(10);
    expect(fore[5]![0]).toEqual(fore[4]![1]);
    expect(fore[5]![0][1] - fore[7]![0][1]).toBeCloseTo(0.13, 3);
    expect(Math.abs(slope(fore[6]!) - slope(fore[4]!))).toBeLessThan(0.002);
    const [aftmost] = [...FORE_FACE].sort((a, b) => a[0] - b[0]);
    expect(fore[4]![1][0] - aftmost![0]).toBeGreaterThan(0.6);
    expect(aftmost![0]).toBeGreaterThan(5.3);
    for (const k of [1, 5]) expect(AFT_RECESS[(k + 1) % AFT_RECESS.length]![1], `the recess's edge ${k}`).toBe(AFT_RECESS[k]![1]);
  });

  it('has its roof and the plates beside it run on past its ramp as a hood, cut upright over the top and 40° aslant down to the pods, the sky showing between them', () => {
    const e = ends();
    // (Square to the hull at a place on it, from under it and from over it: where its inside and its outside are.)
    const through = (side: number, r: number, z: number) => {
      const [under, over] = [onSide(side, r, -0.3, z), onSide(side, r, 1, z)];
      const [inside, outside] = [meet(under.at, under.out), meet(over.at, mul(over.out, -1))];
      expect(inside.back || outside.back, `open at ${r}`).toBe(false);
      return { inside: 0.3 - inside.far, thick: 1.3 - inside.far - outside.far };
    };
    // (Where the plates beside the roof end, at their own level: so high up, from the roof's own end at their top.)
    const wing = (y: number) => e.rear + (2.462 - y) / Math.tan((40 * Math.PI) / 180);
    for (const side of [1, -1]) {
      for (const [r, zs] of [[4.6, [0.04, 0.2, 0.33]], [4.9, [0.04, 0.2, 0.33]], [5.3, [0.04, 0.2, 0.28]], [4.3, [0.2, 0.35]], [4, [0.4, 0.5]], [3.6, [0.73, 0.8]]] as const) {
        const deep = zs.map((z) => through(side, r, e.rear + z));
        for (const d of deep) {
          expect(d.thick, `how thick at ${r}`).toBeGreaterThan(0.06);
          expect(d.thick, `how thick at ${r}`).toBeLessThan(0.1);
          expect(Math.abs(d.inside - deep[0]!.inside), `straight back at ${r}`).toBeLessThan(0.003);
        }
      }
      for (const r of [4.6, 5, 5.35]) expect(through(side, r, e.rear - 0.02).thick, `past the roof’s end at ${r}`).toBe(-Infinity);
      for (const r of [4.3, 4, 3.7, 3.4]) {
        const end = wing(onSide(side, r, -0.045, 0).at[1]);
        expect(through(side, r, end + 0.01).thick, `the plate beside it at ${r}`).toBeGreaterThan(0);
        expect(through(side, r, end - 0.01).thick, `past its end at ${r}`).toBe(-Infinity);
      }
      // (Where the plates beside it come down to the pods they end at the ramp's plane; the channel between them and the roof is open.)
      expect(Math.abs(wing(1.545) - e.rearAt(1.545))).toBeLessThan(0.02);
      for (const z of [0.06, 0.2, 0.35]) expect(through(side, 4.415, e.rear + z).thick, 'the gap').toBe(-Infinity);
    }
    // (Past the plates standing on the ramp.)
    expect(deepest((c) => c[1]! > 1.6 && c[2]! < e.rearAt(c[1]!) - 0.21)).toBeLessThan(0.12);
  });

  it('has shapes cut in its rear beside the door, not the same on both sides, one along the rim on each, nothing on their floors', () => {
    const rear = rearSurface();
    const deep = (x: number, v: number) => meet(rear.at(x, v, 1), mul(rear.out(0, 0), -1)).far - 1;
    // (No block with a dark slot on the floors of those along the rim, as the print model has: the show has none.)
    for (const [x, v] of [[1.455, 1.32], [-1.41, 0.64]] as const) expect(meet(rear.at(x, v, 1), mul(rear.out(0, 0), -1)).mat, `${x}, ${v}`).toBe(MAT.rough);
    const flat = deep(1.05, 1);
    expect(flat).toBeCloseTo(REAR_SUNK, 3);
    for (const [name, x, v] of [['the wedge', 1.32, 1.9], ['along the port rim', 1.52, 1], ['the tall one', -1.21, 1.6], ['along the starboard rim', -1.52, 1.2], ['its wide foot', -1.31, 0.7]] as const) expect(deep(x, v) - flat, name).toBeCloseTo(0.05, 3);
    for (const [x, v] of [[-1.32, 1.9], [1.21, 1.6], [1.31, 0.7]] as const) expect(deep(x, v) - flat, `the other side at ${x}, ${v}`).toBeCloseTo(0, 3);
  });

  it('is darker on its ramp the more of the sky its hood hides', () => {
    const e = ends();
    // (The rim's own colour near a place on it, so high up.)
    const shade = (x: number, y: number) => {
      let [best, near] = [0, 0.12];
      for (const c of corners(jumper.solid)) {
        if (Math.abs(c[2]! - e.rearAt(c[1]!)) > 1e-4 || c[13] !== MAT.hull || dot([c[3]!, c[4]!, c[5]!], e.rearOut) < 0.999) continue;
        const off = Math.hypot(c[0]! - x, c[1]! - y);
        if (off < near) [near, best] = [off, c[7]!];
      }
      return best;
    };
    for (const side of [1, -1]) {
      const low = shade(side * 1.6, 0.4);
      expect(low).toBeGreaterThan(0.25);
      for (const [name, x, y] of [['close under the roof', 0.2, 2.6], ['inside the plates beside it', 1.5, 1.75]] as const) {
        expect(shade(side * x, y), name).toBeGreaterThan(0.1);
        expect(shade(side * x, y), name).toBeLessThan(low * 0.75);
      }
    }
  });

  it('has its belly a tray under its floor, narrower than its sides, a field sunk in its bottom, a spine down its middle, panels, fins and cylinders either side of it', () => {
    const under = corners(jumper.solid).filter((c) => c[1]! < -0.16);
    expect(under.length).toBeGreaterThan(0);
    for (const c of under) expect(Math.abs(c[0]!)).toBeLessThan(halfAt(0) - 0.25);
    // (How high over the tray's bottom its skin is, met from below: so far across, so far forward of where its two plates meet.)
    const up = (x: number, v: number) => meet([x, -2, ends().rearAt(0) + MEET + v], [0, 1, 0]).far - 2 + JUMPER.hang;
    for (const side of [1, -1]) {
      expect(up(side * 1.08, 0.5), 'its frame').toBeCloseTo(0, 3);
      expect(up(side * 0.85, 2.25), 'the field').toBeCloseTo(0.13, 3);
      expect(up(side * 0.28, -2), 'its spine').toBeCloseTo(0.04, 3);
      // (The panels of the hull's own paint fore; a fin reaching out from the spine, none between it and the next; a cylinder aft.)
      for (const [x, v] of [[0.6, 2.8], [0.8, 1.5], [0.9, -1.2]] as const) expect(up(side * x, v), `a panel at ${v}`).toBeLessThan(0.05);
      expect(up(side * 0.4, 0.74), 'a fin').toBeLessThan(0.07);
      expect(up(side * 0.4, 0.84), 'between two').toBeCloseTo(0.13, 3);
      expect(up(side * 0.47, -0.6), 'a cylinder').toBeLessThan(0.02);
    }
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
  });

  it('is whole close up too, where its plates, its ends and its shells meet', () => {
    const e = ends();
    const face = (y: number) => e.faceAt(y) - 0.115 / e.faceOut[2];
    // (Each open once, by a sliver or more: the places rays from afar are too few to find.)
    const corners: [string, number, number, number, number, number, number][] = [
      ['the brow, where the roof’s plates step', 0.3, 0.6, 2.5, 2.85, face(2.7), face(2.7) + 0.55], ['a cheek’s top', 1.45, 1.8, 1.3, 1.6, face(1.45) - 0.1, face(1.45) + 0.45],
      ['the floor’s edge under the nose', 1.4, 1.7, -0.15, 0.15, face(0) - 0.25, face(0) + 0.2], ['a pod’s panel, where it runs past the rear', 1.5, 1.85, 1.2, 1.5, e.rearAt(1.35) - 0.25, e.rearAt(1.35) + 0.15],
      ['the sides’ foot at the rear', 1.25, 1.6, -0.2, 0.1, e.rearAt(0) - 0.15, e.rearAt(0) + 0.2], ['the hood, either side of its gap', 0.7, 1.1, 2.3, 2.65, e.rear - 0.05, e.rear + 0.45],
      ['the recess in the roof, over the ramp', 0.3, 0.65, 2.45, 2.75, e.rear + 0.3, e.rear + 0.75], ['the foot of the hood’s side', 1.5, 1.8, 1.4, 1.75, e.rearAt(1.55) - 0.2, e.rearAt(1.55) + 0.15],
    ];
    const boxes = [1, -1].flatMap((side) => corners.map(([name, x0, x1, ...rest]) => ({ name: `${name} (${side})`, box: [Math.min(side * x0, side * x1), Math.max(side * x0, side * x1), ...rest] as const })));
    const found = holesIn(boxes.map((b) => b.box));
    for (const [k, { name }] of boxes.entries()) expect(found[k]!.length, `${name}: ${found[k]![0]}`).toBe(0);
  });

  it('is made of whole triangles, each corner with a way it faces and a material', () => {
    expect(jumper.solid.length % (STRIDE * 3)).toBe(0);
    expect(jumper.ramp.length % (STRIDE * 3)).toBe(0);
    expect(jumper.glass.length % (STRIDE * 3)).toBe(0);
    const mats = new Set<number>(Object.values(MAT));
    for (const { data } of jumper.pods) expect(data.length % (STRIDE * 3)).toBe(0);
    for (const c of [...corners(shut), ...corners(down.subarray(jumper.solid.length))]) {
      if (Math.abs(Math.hypot(c[3]!, c[4]!, c[5]!) - 1) > 5e-5) expect(Math.hypot(c[3]!, c[4]!, c[5]!)).toBeCloseTo(1, 4);
      if (!mats.has(c[13]!) || !(c[14] === WALL || (c[14]! >= 0 && c[14]! < CORNERS * 256 && Number.isInteger(c[14])))) expect(`${c[13]} ${c[14]}`).toBe('a material and its edges');
    }
    expect(shut.length / STRIDE / 3).toBeLessThan(95_000);
    for (const lamp of LAMPS) expect(Math.abs(lamp[0])).toBeLessThan(halfAt(lamp[1]) - 0.1);
  });

  it('holds in a sphere, its ramp up or down', () => {
    const [x, y, z] = jumper.centre;
    for (const all of [shut, down]) expect(corners(all).reduce((far, c) => Math.max(far, Math.hypot(c[0]! - x, c[1]! - y, c[2]! - z)), 0)).toBeLessThanOrEqual(jumper.radius + 1e-5);
  });
});

describe('its lamps near the walls', () => {
  it('keeps the aft cabin\'s grooves with its lamps overhead, apart from its side lamps (the owner: "Under daylight they\'re too dim")', () => {
    const tube = { a: [0, 0, 0] as [number, number, number], b: [0, 0, 1] as [number, number, number], power: 0.05, soft: 0.02 };
    const inside = new Inside(new Mesh(), [], [{ ...tube, roof: true }]);
    const [warm, kept] = inside.near([0.3, 0, 0.5], [-1, 0, 0]);
    expect(warm).toBe(0);
    expect(kept).toBeGreaterThan(0);
    const cabin = readFileSync(new URL('../src/tuner/ships/cabin.ts', import.meta.url), 'utf8');
    expect(cabin).toContain('const roofed = (t: Tube): Tube => (t.up ? { ...t, roof: true } : t);');
  });
});

describe('the wall between its rooms', () => {
  it('closes the black recess along the walls at its heads, both faces (the owner: "there\'s a gap in the model")', () => {
    const back = CABIN_WALL[CABIN_WALL.length - 1]![0] + RECESS.deep;
    expect(OUT).toBeGreaterThan(back);
    // (Not so far as to come out behind it: its edge 1 cm past the recess's back showed in the pod bay, its pods out, jumperPods.test.ts.)
    expect(OUT - back).toBeLessThan(0.006);
  });
});

describe('its ramp', { timeout: 60_000 }, () => {
  const rear = rearSurface();
  const [foot, along] = [rear.at(0, 0, 0), rear.at(0, 1, 0)];
  /** A place in the rear's own numbers: across, up it, out of it. */
  const onRear = (p: V3): V3 => [p[0], dot(sub(p, foot), sub(along, foot)), dot(sub(p, foot), rear.out(0, 0))];
  const ramp = corners(jumper.ramp).map((c): V3 => [c[0]!, c[1]!, c[2]!]);
  const turn = rampDown(STANDS);
  /** A place on its inner side once it is down: so far across, down it from the hinge, off it. */
  const onRamp = (x: number, d: number, h: number): V3 => rampAt(rear.at(x, DOOR[0]![1] + d, -REAR_SUNK - h), turn);

  it('turns about a line along its doorway’s foot, level with the cabin’s floor, until its end rests on the ground, as steep as the set piece’s', () => {
    const [up, far] = RAMP.hinge;
    expect(FLOOR).toBe(up);
    for (const k of [0, 0.3, 1]) expect(rampAt([0.5, up, far], turn * k)).toEqual([0.5, up, far]);
    // (Its end: the outer plate's far edge, its outer face.)
    const end = (by: number) => rampAt(rear.at(0.4, RAMP.long + DOOR[0]![1], RAMP.thick - REAR_SUNK), rampDown(by))[1];
    for (const by of [0.3, STANDS, 0.6]) expect(end(by)).toBeCloseTo(-by, 6);
    // (7.6° on the show's clip of it open in the forest.)
    const [a, b] = [onRamp(0, 0, 0), onRamp(0, 2, 0)];
    const slope = (Math.asin((a[1] - b[1]) / 2) * 180) / Math.PI;
    expect(slope).toBeGreaterThan(6);
    expect(slope).toBeLessThan(11);
    expect(b[2]).toBeLessThan(a[2] - 1.9);
    // (The plates on its outer side sink into the grass a little, no more.)
    for (const p of ramp) expect(rampAt(p, turn)[1]).toBeGreaterThan(-STANDS - 0.04);
  });

  it('goes its way gently, down and up, in its own time, and slows down before it turns round when called back', () => {
    for (const fps of [20, 60, 144]) {
      const run = (from: RampWay, to: number, s: number) => {
        const ways = [from];
        for (let k = 0; k < s * fps; k++) ways.push(rampOn(ways.at(-1)!, to, 1 / fps));
        return ways;
      };
      // (Never faster by more than a quarter of its whole way a second, each second, for a ramp that goes in 5 s; as much more as it is quicker, its time
      // squared (3 s since the owner's "The ramp animation is too slow"): no jerk, whichever way it was going.)
      const [quicker] = [5 / RAMP.seconds];
      const gentle = (ways: readonly RampWay[]) => {
        for (const [k, w] of ways.entries()) {
          if (k === 0) continue;
          const [a, b] = [ways[k - 1]!, w];
          expect(Math.abs(b.speed - a.speed) * fps).toBeLessThan((0.25 + (b.at === 0 || b.at === 1 ? 0.3 : 0)) * quicker * quicker);
          expect(Math.abs(b.at - a.at) * fps).toBeLessThan(0.28 * quicker);
        }
      };
      for (const [from, to] of [[0, 1], [1, 0]] as const) {
        const ways = run({ at: from, speed: 0 }, to, RAMP.seconds + 1);
        gentle(ways);
        expect(Math.abs(ways.findIndex((w) => w.at === to) / fps - RAMP.seconds)).toBeLessThan(0.15);
        expect(ways.at(-1)).toEqual({ at: to, speed: 0 });
        for (let k = 1; k < ways.length; k++) expect((ways[k]!.at - ways[k - 1]!.at) * (to - from)).toBeGreaterThanOrEqual(0);
      }
      const there = run({ at: 0, speed: 0 }, 1, RAMP.seconds / 2);
      const back = run(there.at(-1)!, 0, RAMP.seconds);
      gentle([...there, ...back.slice(1)]);
      expect(Math.max(...back.map((w) => w.at))).toBeGreaterThan(there.at(-1)!.at + 0.05);
      expect(back.at(-1)).toEqual({ at: 0, speed: 0 });
      // (Called back just before it is shut, its frame stops it.)
      for (const w of run({ at: 0.02, speed: -0.2 }, 1, 2)) expect(w.at).toBeGreaterThanOrEqual(0);
    }
    expect(rampOn({ at: 0.5, speed: 0 }, 0.5, 0.02)).toEqual({ at: 0.5, speed: 0 });
    // (Shut, the whole is the hull and the ramp as made, then the pods, then the weapon bays, then the door's leaves.)
    expect(shut.length).toBe(jumper.solid.length + jumper.ramp.length + jumper.pods.reduce((m, p) => m + p.data.length, 0) + jumper.weapons.reduce((m, w) => m + w.data.length, 0) + jumper.leaves.reduce((m, l) => m + l.data.length, 0));
    expect(shut.subarray(jumper.solid.length, jumper.solid.length + jumper.ramp.length)).toEqual(jumper.ramp);
  });

  it('shuts its doorway whole: from behind nothing of the cabin shows; its door 2.42 m long, 11 cm longer than the set piece’s ramp and the show’s own model (the owner: "Make the ramp a bit longer")', () => {
    // (Its door's outer face, then over its top edge the rear, set back; the print model's door went on 31 cm further up, which the owner found too tall.)
    // (Over that a band round its head, then over the band in the middle a hexagon, both standing 2 cm out of it, as on the set piece: the owner, "add the
    // losange panel above it", 2026-12-14.)
    const out = (v: number, x = 0.4) => 1 - meet(rear.at(x, v, 1), mul(rear.out(0, 0), -1)).far;
    expect(out(DOOR[0]![1] + 2.4)).toBeCloseTo(RAMP.thick - REAR_SUNK, 3);
    expect(out(DOOR[0]![1] + 2.48)).toBeCloseTo(-REAR_SUNK + 0.02, 3);
    expect(out(DOOR[0]![1] + 2.57)).toBeCloseTo(-REAR_SUNK, 3);
    expect(out(DOOR[0]![1] + 2.65, 0)).toBeCloseTo(-REAR_SUNK + 0.02, 3);
    expect(out(DOOR[0]![1] + 2.65, 0.3)).toBeCloseTo(-REAR_SUNK, 3);
    expect(out(DOOR[0]![1] + 2.76, 0)).toBeCloseTo(-REAR_SUNK, 3);
    const way = doorway();
    const [half, side, head] = [way[1]![0], way[2]!, way[3]!];
    for (let x = -half; x <= half; x += half / 6)
      for (let v = 0.17; v <= head[1]; v += 0.15) {
        // (Not past its cut corners.)
        if (v > side[1] && Math.abs(x) > side[0] + ((head[0] - side[0]) * (v - side[1])) / (head[1] - side[1])) continue;
        const { far, back, mat } = meet(rear.at(x, v, 1), mul(rear.out(0, 0), -1));
        expect(back, `${x.toFixed(2)}, ${v.toFixed(2)}`).toBe(false);
        expect([MAT.hull, MAT.gap] as number[], `${x.toFixed(2)}, ${v.toFixed(2)}`).toContain(mat);
        expect(far).toBeLessThan(1.001);
      }
  });

  it('runs through nothing on its way: it keeps out of the rear, but for its rails and its root in the doorway and the slot under it', () => {
    const half = doorway()[1]![0];
    for (let k = 0; k <= 1; k += 0.05)
      for (const p of ramp) {
        const q = rampAt(p, turn * k);
        const [x, v, h] = onRear(q);
        const [inside, root] = [Math.abs(x) < half && q[1] > FLOOR - 1e-3, Math.abs(x) < SLOT_UNDER.half && v > SLOT_UNDER.from];
        if (inside) continue;
        expect(h, `at ${q.map((c) => c.toFixed(3)).join(' ')}, ${(k * 100).toFixed(0)} % down`).toBeGreaterThan(-REAR_SUNK - 1e-3);
        // (In the slot it is inside the rim; anywhere else it keeps off it.)
        if (!root) expect(h, `by the rim at ${q.map((c) => c.toFixed(3)).join(' ')}, ${(k * 100).toFixed(0)} % down`).toBeGreaterThan(v > 0.2 && Math.abs(x) < 1 ? -REAR_SUNK - 1e-3 : -1e-3);
      }
  });

  it('lets one walk in once it is down: up it, through the doorway, down the aisle to the cockpit', () => {
    for (const x of [-0.3, 0, 0.3])
      for (const h of [0.15, 0.9, 1.5, 1.85]) {
        const { far, back } = meet([x, FLOOR + h, RAMP.hinge[1] - 2.5], [0, 0, 1], DOWN);
        expect(back).toBe(false);
        expect(far, `${x} across, ${h} m up`).toBeGreaterThan(2.5 + 3);
      }
    // (Shut, none of that.)
    expect(meet([0, FLOOR + 0.9, RAMP.hinge[1] - 2.5], [0, 0, 1]).far).toBeLessThan(2.5);
    // (Its inner side carries on from the floor, and the ground is one step from its end.)
    const over = (p: V3) => meet([p[0], p[1] + 1, p[2]], [0, -1, 0], DOWN);
    expect(Math.abs(over([0.6, FLOOR, RAMP.hinge[1] + 0.1]).far - 1)).toBeLessThan(0.02);
    expect(Math.abs(over(onRamp(0.6, 0.6, 0)).far - 1)).toBeLessThan(0.02);
    expect(onRamp(0, RAMP.long - 0.03, 0)[1]).toBeLessThan(-STANDS + 0.2);
  });

  it('has a mat full of holes down its middle, whole tiles, and a low rail either side with two handles on it', () => {
    // (What is met coming straight down on it: how high off its inner side, and of what.)
    const at = (x: number, d: number) => {
      const [from, to] = [onRamp(x, d, 0.5), onRamp(x, d, 0)];
      const { far, back, mat } = meet(from, mul(sub(to, from), 2), DOWN);
      expect(back).toBe(false);
      return { h: 0.5 - far, mat };
    };
    // (Whole tiles only, down its middle: none of its wide part by the hinge, the owner's "Get rid of the outlined floor mat squares", 2026-12-14.)
    for (const [x, d] of [[0, 0.2], [0, 1.5], [0.4, 2.1]] as const) expect(at(x, d), `${x}, ${d}`).toEqual({ h: expect.closeTo(0.012, 3), mat: MAT.rubber });
    for (const [x, d] of [[0.6, 0.6], [-0.6, 1.5], [0, 2.31], [-0.65, 0.2], [0, 0.08]] as const) expect(at(x, d), `${x}, ${d}`).toEqual({ h: expect.closeTo(0, 3), mat: MAT.deck });
    for (const side of [1, -1])
      for (const [d, h] of [[0.2, 0.175], [0.5, 0.12], [0.76, 0.025], [1.15, 0.12], [1.7, 0.025]] as const) expect(at(side * 0.75, d).h, `the rail at ${d}`).toBeCloseTo(h, 2);
    // (One can see through both handles.)
    for (const d of [0.3, 1.15]) {
      const way = meet(onRamp(0.9, d, 0.035), [-1, 0, 0], DOWN);
      expect(way.far, `the handle at ${d}`).toBeGreaterThan(0.2);
    }
  });

  it('opens on an inside that keeps within its skin', () => {
    const fine = section(SHAPE, 0.01);
    const e = ends();
    const inside = new Set<number>([MAT.cabin, MAT.seat, MAT.lamp, MAT.floor, MAT.grille]);
    for (const c of corners(jumper.solid)) {
      if (!inside.has(c[13]!)) continue;
      const [x, y, z] = [Math.abs(c[0]!), c[1]!, c[2]!];
      const at = `${x.toFixed(3)} ${y.toFixed(3)} ${z.toFixed(3)}`;
      expect(x, at).toBeLessThan(halfAt(y) - 0.12);
      // (The hull's sides are cut 14 cm deep by their channels.)
      if (y > FLOOR) expect(Math.min(...fine.map((q) => Math.hypot(q.p[0] - x, q.p[1] - y))), at).toBeGreaterThan(0.141);
      expect(z - e.rearAt(y), at).toBeGreaterThan(0.05);
      expect(e.faceAt(y) - z, at).toBeGreaterThan(0.2);
    }
  });

  /** What is met going straight down inside it, from so high over its floor: how high that is, and of what. */
  const under = (x: number, z: number, from = 1.3) => {
    const { far, back, mat } = meet([x, FLOOR + from, z], [0, -1, 0]);
    expect(back, `${x} across, ${z} along`).toBe(false);
    return { h: from - far, mat };
  };

  it('is parted by a wall that leans as the films of the set have it, its head further aft, its doorway as wide all the way up', () => {
    // (Where it is so far out and so high, as met from the aft cabin and from the cockpit.)
    const at = (x: number, h: number, way: 1 | -1) => {
      const from = BULKHEAD - way * (way > 0 ? 1.2 : 0.85);
      const { far, back, mat } = meet([x, FLOOR + h, from], [0, 0, way]);
      expect({ back, mat }, `${x} across, ${h} up`).toEqual({ back: false, mat: MAT.cabin });
      return from + way * far;
    };
    for (const side of [1, -1])
      for (const way of [1, -1] as const) {
        // (17 to 19.5° from upright, through four cameras.)
        const [low, high] = [at(side * 0.39, 0.6, way), at(side * 0.39, 1.7, way)];
        const lean = (Math.atan2(low - high, 1.1) * 180) / Math.PI;
        expect(lean).toBeGreaterThan(17);
        expect(lean).toBeLessThan(19.5);
        // (The stepped shape beside its doorway is sunk in it, not raised.)
        const cut = (way * (at(side * 0.56, 1.3, way) - at(side * 0.39, 1.3, way))) / Math.cos((lean * Math.PI) / 180);
        expect(cut).toBeGreaterThan(0.005);
        expect(cut).toBeLessThan(0.03);
      }
    expect(at(0.39, 1, -1) - at(0.39, 1, 1)).toBeCloseTo(0.105, 2);
    for (const h of [0.1, 1, PASSAGE.high - 0.02])
      for (const x of [-PASSAGE.half + 0.01, 0, PASSAGE.half - 0.01]) expect(meet([x, FLOOR + h, BULKHEAD - 1.2], [0, 0, 1]).far, `${x} across, ${h} up`).toBeGreaterThan(2);
    expect(meet([0, FLOOR + PASSAGE.high + 0.02, BULKHEAD - 0.6], [0, 0, 1]).far).toBeLessThan(0.7);
    // (Lined with metal, grooves in that for the doors.)
    const lining = [0.1, 0.3, 0.5, 0.65, 0.8].map((t) => meet([0, FLOOR + 1, aftFace(BULKHEAD, 1) + 0.105 * t], [1, 0, 0]).far);
    expect(lining.map((far) => far > PASSAGE.half + 0.01)).toEqual([false, true, false, true, false]);
  });

  it('has a door of two leaves in that doorway, as the show’s film of the cockpit has it shut, which slide apart into the wall, hidden there once open', () => {
    const [closed, ajar] = [skin(inOne(jumper, 0, 0, 0)), skin(inOne(jumper, 0, 0, 0.5))];
    // (Shut, it closes the doorway all over, met from its front from either room, within the wall; each leaf in a groove of its own, the port one fore.)
    for (const h of [0.05, 0.5, 1, 1.5, PASSAGE.high - 0.02])
      for (const x of [-PASSAGE.half + 0.004, -0.2, -0.004, 0.004, 0.2, PASSAGE.half - 0.004])
        for (const way of [1, -1] as const) {
          // (From the cockpit only 0.3 m off it: the seats behind come within 0.43 m of it, moved back for leg room, 2026-12-14.)
          const from = way > 0 ? aftFace(BULKHEAD, h) - 0.5 : foreFace(BULKHEAD, h) + 0.3;
          const { far, back, mat } = meet([x, FLOOR + h, from], [0, 0, way], closed);
          const at = from + way * far;
          expect({ back, mat: mat === MAT.gap ? MAT.cabin : mat }, `${x} across, ${h} up, from ${way > 0 ? 'aft' : 'fore'}`).toEqual({ back: false, mat: MAT.cabin });
          expect(at).toBeGreaterThan(aftFace(BULKHEAD, h) + 0.02);
          expect(at).toBeLessThan(foreFace(BULKHEAD, h) - 0.02);
        }
    const plane = (x: number, way: 1 | -1) => aftFace(BULKHEAD, 1) - 0.5 + meet([x, FLOOR + 1, aftFace(BULKHEAD, 1) - 0.5], [0, 0, 1], closed).far;
    expect(plane(0.1, 1) - plane(-0.1, 1)).toBeGreaterThan(0.02);
    // (The shapes sunk in each, from both rooms: the long one high up, the narrow one low down, the other leaf's the same the other way round.)
    for (const side of [1, -1])
      for (const way of [1, -1] as const) {
        const depth = (x: number, h: number) => {
          const from = way > 0 ? aftFace(BULKHEAD, h) - 0.5 : foreFace(BULKHEAD, h) + 0.5;
          return meet([side * x, FLOOR + h, from], [0, 0, way], closed).far;
        };
        // (So deep square to the leaf, a little more along the ship, which it leans across.)
        for (const [x, h] of [[0.19, 1.45], [0.2, 0.4]] as const) {
          const sunk = depth(x, h) - depth(0.06, h);
          expect(sunk, `${side * x}, ${h}, ${way}`).toBeGreaterThan(LEAF.deep * 0.9);
          expect(sunk).toBeLessThan(LEAF.deep * 1.2);
        }
      }
    // (Half open, its middle clear as far as they have gone; at the side a leaf still.)
    expect(meet([0, FLOOR + 1, aftFace(BULKHEAD, 1) - 0.5], [0, 0, 1], ajar).far).toBeGreaterThan(1);
    expect(meet([0.3, FLOOR + 1, aftFace(BULKHEAD, 1) - 0.5], [0, 0, 1], ajar).far).toBeLessThan(0.6);
    // (However far open, each keeps within the wall, in its groove's plane, never meeting the other; open, it is out of the doorway.)
    for (const open of [0, 0.3, 0.7, 1])
      for (const { side, data } of jumper.leaves) {
        for (const c of corners(data)) {
          const [x, y, z] = [c[0]! + leafAt(side, open)[0], c[1]!, c[2]!];
          const h = y - FLOOR;
          expect(z, `${side}, ${open} open`).toBeGreaterThan(aftFace(BULKHEAD, h) + 0.02);
          expect(z).toBeLessThan(foreFace(BULKHEAD, h) - 0.02);
          expect(h).toBeGreaterThan(0.008);
          expect(h).toBeLessThan(PASSAGE.high + 0.02);
          expect(side * x).toBeGreaterThan(-LEAF.seam - 1e-6);
          expect(side * x).toBeLessThan(0.95);
          if (open === 1) expect(side * x).toBeGreaterThan(PASSAGE.half);
        }
      }
    // (Open, nothing of them shows from either room: the wall's faces are met first.)
    for (const eye of [[0, 1.6, BULKHEAD + 1.4], [0.5, 1.2, BULKHEAD + 0.9], [0, 1.6, BULKHEAD - 1.2], [-0.6, 1, BULKHEAD - 0.6]] as V3[])
      for (const { side, data } of jumper.leaves)
        for (const c of corners(data).filter((_, k) => k % 17 === 0)) {
          const p: V3 = [c[0]! + leafAt(side, 1)[0], c[1]!, c[2]!];
          const span = Math.hypot(...sub(p, eye));
          expect(meet(eye, mul(sub(p, eye), 1 / span)).far, `${p.map((v) => v.toFixed(2)).join(' ')} from ${eye.map((v) => v.toFixed(2)).join(' ')}`).toBeLessThan(span - 0.005);
        }
  });

  it('keeps each room’s light in it, its lamps switched apart: the lamps of the one, and the day by its windshield or its doorway, reach the other only through the door between them, as far as it is open', () => {
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    const body = (name: string) => shader.slice(shader.indexOf(`float ${name}(`), shader.indexOf('\n}', shader.indexOf(`float ${name}(`)));
    expect(body('lamps')).toContain('across(v_hull, n, lamp)');
    expect(body('beams')).toContain('across(v_hull, n, SPOT[k])');
    expect(body('across')).toContain('u_door');
    const day = shader.slice(shader.indexOf('float day ='), shader.indexOf('float sun ='));
    expect(day.match(/across\(v_hull, n, /g)?.length).toBe(2);
    expect(shader).toContain('gl.uniform1f(u.u_door!, look.door)');
    // (The cockpit's lamps and the aft cabin's each on their own switch (the owner's word, 2026-12-13: "Can I control the lights of the aft and the cockpit
    // individually"): each lamp overhead and each hung one by its room's, and what each corner keeps of the lamps by it, and a lamp's own face, by the room
    // it is in.)
    expect(shader).toContain('uniform vec2 u_power;');
    expect(body('lamps')).toContain('(k == 0 ? u_power.x : u_power.y)');
    expect(body('beams')).toContain('(k > 1 ? u_power.y * seen(SPOT[k]) : u_power.x)');
    expect(body('mine')).toContain('side(p, n) >= 0.0 ? u_power.x : u_power.y');
    // (What the lamps near the walls give, by their own groups since: its side lamps, its dashboard, the aft cabin's grooves with its lamps overhead, panels().)
    expect(shader).toContain('paleOf(v_hull, n) * near.y * panels(v_hull, n).y');
    // (A lamp's own face by its group, where it is: glowing(), its side lamps' a little warm, glowTint().)
    expect(shader).toContain('col * (0.22 + 0.95 * glowing(v_hull, n) * glowTint(v_hull, n))');
    expect(shader.match(/u_power[^.xy;!]/g) ?? []).toEqual([]);
    expect(LAMPS[0]![2]).toBeGreaterThan(BULKHEAD);
    expect(LAMPS[1]![2]).toBeLessThan(BULKHEAD - 0.3);
  });

  it('has an aft cabin with benches down either side on to that wall, parted before it, mats between them, handles overhead', () => {
    for (const side of [1, -1]) {
      for (const z of [-1.9, -1.35, -1, BULKHEAD - 0.3, BULKHEAD + 0.15]) expect(under(side * 0.7, z, 0.9), `the bench at ${z}`).toEqual({ h: expect.closeTo(0.49, 1), mat: MAT.seat });
      // (What it stands on, either side of where it is parted; its back, three rows of blocks one over another.)
      for (const z of [-1, BULKHEAD - 0.3, BULKHEAD + 0.1]) expect(meet([side * 0.3, FLOOR + 0.25, z], [side, 0, 0]), `its base at ${z}`).toEqual({ far: expect.closeTo(0.25, 2), back: false, mat: MAT.cabin });
      for (const h of [0.57, 0.72, 0.88]) expect(meet([side * 0.5, FLOOR + h, BULKHEAD - 0.25], [side, 0, 0]), `its back, ${h} up`).toEqual({ far: expect.closeTo(0.38, 1), back: false, mat: MAT.seat });
      expect(under(side * 0.55, BULKHEAD - 0.5, 0.9).h).toBeLessThan(0.42);
      for (const z of [-1.43, -2.14, BULKHEAD - 0.978]) expect(meet([side * 0.31, FLOOR + 1.7, z], [0, 1, 0]).far, `a handle at ${z}`).toBeCloseTo(0.32, 1);
    }
    for (const z of [-2.3, -1, BULKHEAD + 0.4]) expect(under(0, z), `the floor at ${z}`).toEqual({ h: expect.closeTo(0.012, 3), mat: MAT.rubber });
  });

  it('has a cockpit of four seats, two before lit desks with the dialling board between them, two behind, a desk by each', () => {
    expect(SEATS.length).toBe(4);
    for (const { x, d } of SEATS) {
      const z = BULKHEAD + d;
      const cushion = under(x, z + 0.3);
      expect(cushion.mat).toBe(MAT.seat);
      expect(Math.abs(cushion.h - 0.49)).toBeLessThan(0.05);
      // (Its back 40 cm higher than that, shut behind too: as seen coming up from the ramp.)
      for (const dx of [-0.12, 0, 0.12])
        for (const h of [0.6, 0.75, 0.9]) {
          expect(meet([x + dx, FLOOR + h, z + 0.34], [0, 0, -1]), `before a seat's back, ${dx} across, ${h} up`).toEqual({ far: expect.any(Number), back: false, mat: MAT.seat });
          expect(meet([x + dx, FLOOR + h, z - 0.3], [0, 0, 1]), `behind a seat, ${dx} across, ${h} up`).toEqual({ far: expect.any(Number), back: false, mat: MAT.seat });
        }
      expect(under(x, z - 0.1).h).toBeGreaterThan(0.85);
    }
    // (The board's keys; the console's cream top, higher the further fore; the lit desks; a desk by each seat aft, its top lit too.)
    const board = Array.from({ length: 49 }, (_, k) => under(-0.09 + (k % 7) * 0.03, BULKHEAD + DASH.board + 0.05 + Math.floor(k / 7) * 0.035));
    expect(board.filter((b) => b.mat === MAT.lamp && Math.abs(b.h - DASH.keys - 0.016) < 0.003).length).toBeGreaterThan(30);
    expect(under(0.17, BULKHEAD + DASH.crest - 0.03).h).toBeGreaterThan(under(0.17, BULKHEAD + DASH.cream + 0.03).h + 0.04);
    for (const side of [1, -1]) {
      expect(under(side * 0.6, BULKHEAD + 2.4).h).toBeGreaterThan(0.85);
      expect(Math.abs(under(side * 0.9, BULKHEAD + 0.78).h - 0.77)).toBeLessThan(0.03);
    }
    expect(under(0, BULKHEAD + 1)).toEqual({ h: expect.closeTo(0, 3), mat: MAT.floor });
  });

  it('has lit panels cut like a sheet on either wall by the seats in front, and a rim round its window standing out of the wall', () => {
    for (const side of [1, -1]) {
      // (Its light in shapes, the sheet round them dark; what is met there is the panel, whole.)
      const near = corners(jumper.solid).filter((c) => c[13] === MAT.lamp && c[0]! * side > 0.95 && c[1]! > FLOOR + 1.2 && c[1]! < FLOOR + 1.45 && c[2]! > BULKHEAD + 1.25 && c[2]! < BULKHEAD + 1.6);
      expect(near.filter((c) => c[6]! > 0.8).length).toBeGreaterThan(60);
      expect(near.filter((c) => c[6]! < 0.4).length).toBeGreaterThan(5);
      for (const z of [1.33, 1.38, 1.43]) for (const h of [1.28, 1.34, 1.4]) expect(meet([side * 0.5, FLOOR + h, BULKHEAD + z], [side, 0, 0]), `${z} along, ${h} up`).toEqual({ far: expect.closeTo(0.497, 2), back: false, mat: MAT.lamp });
    }
    // (Over its head, just outside its glass and further out: how far behind the nose's plane what is met there is.)
    const e = ends();
    const up = Math.sqrt(1 - e.faceOut[1] ** 2);
    const deep = (w: number) => {
      const y = SHAPE.lip + up * w + e.faceOut[1] * -0.25;
      const from: V3 = [0.05, y, e.faceAt(y) - 0.9];
      const { far, back, mat } = meet(from, [0, 0, 1]);
      expect({ back, mat }).toEqual({ back: false, mat: MAT.cabin });
      return (0.9 - far) * e.faceOut[2];
    };
    const head = Math.max(...GLASS.map((p) => p[1]));
    expect(deep(head + 0.06)).toBeGreaterThan(0.235);
    expect(deep(head + 0.15)).toBeLessThan(0.21);
  });

  it('leaves it whole, down: from outside, and from inside its cabin', () => {
    let seed = 5;
    const next = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    const through: string[] = [];
    const cast = (from: V3, way: V3, faces: typeof SHUT) => {
      const { far, back } = meet(from, way, faces);
      if (back) through.push(`${from.map((v, a) => (v + far * way[a]!).toFixed(2)).join(' ')} from ${from.map((v) => v.toFixed(2)).join(' ')}`);
      return far < Infinity;
    };
    let met = 0;
    for (let k = 0; k < 700; k++) {
      // (From behind and either side, into the box that holds its rear and its ramp.)
      const [yaw, lift] = [Math.PI + (next() - 0.5) * 3.4, ((next() * 110 - 30) * Math.PI) / 180];
      const way: V3 = [-Math.sin(yaw) * Math.cos(lift), -Math.sin(lift), -Math.cos(yaw) * Math.cos(lift)];
      const at: V3 = [(next() * 2 - 1) * 1.2, next() * 2.8 - JUMPER.hang, -5.3 + next() * 3.5];
      if (cast([at[0] - 12 * way[0], at[1] - 12 * way[1], at[2] - 12 * way[2]], way, DOWN)) met++;
    }
    for (let k = 0; k < 900; k++) {
      // (From where one can stand or sit in it, any way, its ramp up or down.)
      const aft = next() < 0.6;
      const from: V3 = [(next() * 2 - 1) * (aft ? 0.35 : 0.24), FLOOR + 0.1 + next() * 1.7, aft ? RAMP.hinge[1] + 0.25 + next() * 2.7 : 0.6 + next() * 0.8];
      const [y, a] = [next() * 2 - 1, next() * 2 * Math.PI];
      const r = Math.sqrt(1 - y * y);
      if (cast(from, [r * Math.cos(a), y, r * Math.sin(a)], k % 2 ? SHUT : DOWN)) met++;
    }
    expect(met).toBeGreaterThan(1100);
    expect(through).toEqual([]);
  });

  it('leaves it whole close up too, where its doorway, its hinge and its benches are', () => {
    const places: [string, number, number, number, number, number, number][] = [
      ['the doorway’s foot', 0.6, 1, -0.05, 0.4, RAMP.hinge[1] - 0.25, RAMP.hinge[1] + 0.15], ['its head', 0.15, 0.9, 2.1, 2.65, -4.1, -3.6],
      ['the end of a bench', 0.4, 1.1, FLOOR - 0.02, 0.75, RAMP.hinge[1] + 0.4, RAMP.hinge[1] + 0.8], ['the ramp’s end', 0.5, 0.9, -0.4, -0.1, -5.4, -5],
      ['a bench where it is parted', 0.45, 1.05, FLOOR - 0.02, 1.2, BULKHEAD - 0.65, BULKHEAD - 0.4], ['its end at the leaning wall, through the doorway', 0.3, 0.75, FLOOR - 0.02, 0.8, BULKHEAD, BULKHEAD + 0.65],
      ['the doorway’s head, its grooves', 0.2, 0.5, FLOOR + 1.7, FLOOR + 2.0, BULKHEAD - 0.2, BULKHEAD + 0.12],
    ];
    const boxes = [1, -1].flatMap((side) => places.map(([name, x0, x1, ...rest]) => ({ name: `${name} (${side})`, box: [Math.min(side * x0, side * x1), Math.max(side * x0, side * x1), ...rest] as const })));
    const found = holesIn(boxes.map((b) => b.box), DOWN);
    for (const [k, { name }] of boxes.entries()) expect(found[k]!.length, `${name}: ${found[k]![0]}`).toBe(0);
  });
});

describe('its picture from the sun', () => {
  it('stays the same as the chart moves under it in flight, and is read off a grazed face the more (the owner: "lights flickering", flying to a moon)', () => {
    const way = [0.3, 0.8, -0.52] as const;
    const l = Math.hypot(...way);
    const unit = [way[0] / l, way[1] / l, way[2] / l] as [number, number, number];
    // (A beat's last digits: the same way, the same picture.)
    expect(steadyWay(unit)).toEqual(steadyWay([unit[0] + 1e-6, unit[1] - 2e-6, unit[2] + 1e-6]));
    expect(Math.hypot(...steadyWay(unit))).toBeCloseTo(1, 12);
    expect(steadyWay(unit).every((v, i) => Math.abs(v - unit[i]!) < SUN_SHADOW.step)).toBe(true);
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    // (Its key by that way, from any side: in flight or in space it may light it from under its floor.)
    expect(shader).toContain('const sunKey = [this.made(ship), ...steady, look.turn, look.pods, look.door, look.weapons].join();');
    expect(shader).toContain('const light = sunView(steady, ship, look.turn);');
    // (Off the surface the more as the sun grazes it.)
    expect(shader).toContain('vec3 q = (u_light * vec4(p + n * (0.004 + ${f(SUN_SLOPE)} * graze), 1.0)).xyz * 0.5 + 0.5;');
    expect(SUN_SHADOW.slope).toBeGreaterThan(0.004);
  });
});
