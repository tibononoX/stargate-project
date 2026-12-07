// The 3D model viewer's eye (src/tuner/models/orbit.ts), and what it adds to our own gate (gateBack.ts).
import { describe, expect, it } from 'vitest';
import { BAND, RISE } from '../src/lib/gate3d/layout.ts';
import { CORNER, LINE, PART } from '../src/lib/gate3d/mesh.ts';
import { backMesh, sideMesh } from '../src/tuner/models/gateBack.ts';
import { before, eyeOf, focalOf, lightFrom, nearer, skinBefore, slid, turned, type Orbit } from '../src/tuner/models/orbit.ts';

const stage = { width: 1200, height: 800 };
const home: Orbit = { round: 0.6, lift: 0.2, far: 5, at: [0.3, 1, -0.2] };
type V3 = readonly [number, number, number];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** Where a place of the model shows, px, as lib/gl3d.ts puts it. */
function shown(o: Orbit, [x, y, z]: V3): [number, number, number] {
  const { eye, place: m } = before(o, stage);
  const at = [0, 1, 2].map((r) => m[r]! * x + m[3 + r]! * y + m[6 + r]! * z + m[9 + r]!) as [number, number, number];
  const far = eye.distance - at[2];
  return [eye.cx + (at[0] * eye.focal) / far, eye.horizon - ((at[1] - eye.eye) * eye.focal) / far, far];
}

describe('the eye going round a model', () => {
  it('has its ways square to one another, what it looks at straight ahead, so far off', () => {
    for (const o of [home, turned(home, 900, 0), turned(home, -250, 120), turned(home, 10, -4000), turned(home, 10, 4000)]) {
      const { eye, right, up, back } = eyeOf(o);
      for (const a of [right, up, back]) expect(dot(a, a)).toBeCloseTo(1, 9);
      for (const [a, b] of [[right, up], [up, back], [back, right]] as const) expect(dot(a, b)).toBeCloseTo(0, 9);
      expect(up[1]).toBeGreaterThan(0);
      expect(Math.hypot(eye[0] - o.at[0], eye[1] - o.at[1], eye[2] - o.at[2])).toBeCloseTo(o.far, 9);
      const [x, y, far] = shown(o, o.at);
      expect([x, y, far].map((v) => +v.toFixed(6))).toEqual([600, 400, o.far]);
    }
  });

  it('turns the model as a hand would, slides it along under the hand, and keeps within reach', () => {
    const front: Orbit = { round: 0, lift: 0, far: 5, at: [0, 0, 0] };
    expect(shown(turned(front, 40, 0), [0, 0, 1])[0]).toBeGreaterThan(600);
    expect(shown(turned(front, 0, 40), [0, 0, 1])[1]).toBeGreaterThan(400);
    const [x, y] = shown(slid(home, 70, -30, stage), home.at);
    expect([x - 600, y - 400].map((v) => +v.toFixed(6))).toEqual([70, -30]);
    expect(turned(home, 0, -4000, 0).lift).toBe(0);
    expect(nearer(home, 0.01, [0.4, 16]).far).toBe(0.4);
    expect(nearer(home, 100, [0.4, 16]).far).toBe(16);
    expect(focalOf(stage)).toBeGreaterThan(focalOf({ width: 400, height: 800 }));
  });

  it("moves a person's joints as it does the model", () => {
    const { place } = before(home, stage);
    // (One joint, where it was bound: as the model itself.)
    const skin = skinBefore(new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0]), place);
    const at = (x: number, y: number, z: number) => [0, 1, 2].map((r) => skin[r * 4]! * x + skin[r * 4 + 1]! * y + skin[r * 4 + 2]! * z + skin[r * 4 + 3]!);
    const want = [0, 1, 2].map((r) => place[r]! * 0.4 + place[3 + r]! * 1.7 + place[6 + r]! * 0.1 + place[9 + r]!);
    at(0.4, 1.7, 0.1).forEach((v, i) => expect(v).toBeCloseTo(want[i]!, 5));
  });

  it('has a light that stays put, or goes along with it', () => {
    expect(lightFrom(0, 0, null).map((v) => +v.toFixed(6))).toEqual([0, 0, 1]);
    const { right } = eyeOf(home);
    expect(dot(lightFrom(-35, 48, home), right)).toBeCloseTo(dot(lightFrom(-35, 48, { ...home, round: 0 }), [1, 0, 0]), 9);
  });
});

describe("our own gate's side and back, for the viewer", () => {
  const [side, back] = [sideMesh(), backMesh()];

  it('are whole, and keep to their places', () => {
    for (const [mesh, least, most] of [[side, BAND.outer, 1.035], [back, BAND.opening - 0.0005, 1.035]] as const) {
      const many = mesh.corners.length / CORNER;
      expect(many).toBeLessThan(65_536);
      expect(Math.max(...mesh.triangles)).toBeLessThan(many);
      expect(mesh.lines.length).toBe(mesh.count * LINE);
      for (let i = 0; i < many; i++) {
        const [x, y, z, ...out] = mesh.corners.subarray(i * CORNER, i * CORNER + 6) as unknown as number[];
        const r = Math.hypot(x!, y!);
        expect(r).toBeGreaterThan(least);
        expect(r).toBeLessThan(most);
        expect(Math.abs(z!)).toBeLessThan(RISE.wedge);
        expect(Math.hypot(...out.slice(0, 3))).toBeCloseTo(1, 3);
      }
    }
  });

  it("have lamps on the front half of the edge alone: the back chevrons are dark (the owner's pictures)", () => {
    const lamps = (mesh: typeof side) => Array.from({ length: mesh.corners.length / CORNER }, (_, i) => mesh.corners.subarray(i * CORNER, (i + 1) * CORNER)).filter((c) => [PART.lamp, PART.slat].includes((c[9]! % 10) as 5 | 6));
    expect(lamps(back)).toHaveLength(0);
    expect(lamps(side).length).toBeGreaterThan(0);
    for (const c of lamps(side)) expect(c[2]).toBeGreaterThanOrEqual(0);
  });
});
