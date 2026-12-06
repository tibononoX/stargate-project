// The SGC's ramp in front of Earth's gate and the clamps that hold it (lib/sgcRamp.ts): the perspective of the owner's
// picture, and a mesh that can be drawn.
import { describe, expect, it } from 'vitest';
import { eyeOf, scaleAt, seen } from '../src/lib/character/ground.ts';
import { rampBox } from '../src/lib/glRamp.ts';
import { GROUND_LINE } from '../src/lib/mount.ts';
import { FACE_CORNER, KIND } from '../src/lib/sgcMesh.ts';
import { RAMP, SLOPE, deckAt, rampMesh } from '../src/lib/sgcRamp.ts';

const gate = { cx: 960, top: 57, size: 650 };
const eye = eyeOf(gate, 'sgc');
const ring = (756 / 800) * gate.size;

describe('the SGC\'s ramp', () => {
  it('has the perspective of the owner\'s picture, the gate the ruler', () => {
    const far = seen(eye, { x: RAMP.half, y: RAMP.top, z: 0 });
    const near = seen(eye, { x: RAMP.half, y: deckAt(RAMP.length), z: RAMP.length });
    expect(far.y).toBeCloseTo(gate.top + GROUND_LINE * gate.size, 6);
    expect((near.x - gate.cx) / (far.x - gate.cx)).toBeCloseTo(2.14, 1);
    expect((near.y - far.y) / ring).toBeCloseTo(0.23, 2);
    // As wide there as the event horizon shows: the ring's inner edge is 271 of the art's units from its middle.
    const chord = Math.sqrt(271 ** 2 - (GROUND_LINE * 800 - 398) ** 2) * (gate.size / 800);
    expect((far.x - gate.cx) / chord).toBeGreaterThan(0.94);
    expect((far.x - gate.cx) / chord).toBeLessThan(1.04);
  });

  it('goes down evenly to three risers, the ring resting on the floor', () => {
    expect(deckAt(0)).toBe(RAMP.top);
    expect(deckAt(RAMP.length)).toBeCloseTo(3 * RAMP.rise, 9);
    expect(SLOPE).toBeLessThan(0);
    expect(seen(eye, { x: 0, y: 0, z: 0 }).y).toBeCloseTo(gate.top + (398 / 800) * gate.size + ring / 2, 0);
  });

  it('is made of faces that look at the viewer, the floor\'s last', () => {
    const { corners, triangles, solid } = rampMesh();
    const count = corners.length / FACE_CORNER;
    expect(count).toBeLessThan(65536);
    expect(corners.every(Number.isFinite)).toBe(true);
    expect(Math.max(...triangles)).toBe(count - 1);
    const at = (i: number) => corners.subarray(i * FACE_CORNER, (i + 1) * FACE_CORNER);
    triangles.forEach((i, n) => expect(at(i)[9] === KIND.floor).toBe(n >= solid));
    for (const i of triangles) {
      const c = at(i);
      expect(Math.hypot(c[3]!, c[4]!, c[5]!)).toBeCloseTo(1, 4);
      if (c[9] === KIND.round) continue;
      const toEye = [0 - c[0]!, RAMP.eye - c[1]!, 12 - c[2]!];
      expect(toEye[0]! * c[3]! + toEye[1]! * c[4]! + toEye[2]! * c[5]!).toBeGreaterThan(-0.01);
    }
  });

  it('is the same on both sides', () => {
    const { corners, triangles, solid } = rampMesh();
    let sum = 0;
    for (const i of triangles.subarray(0, solid)) sum += corners[i * FACE_CORNER]!;
    expect(Math.abs(sum) / solid).toBeLessThan(0.02);
  });

  it('holds the ring between its lit chevrons, leaving them clear', () => {
    const { corners, triangles, solid } = rampMesh();
    const red = new Set<number>();
    for (const i of triangles.subarray(0, solid)) {
      const c = corners.subarray(i * FACE_CORNER, (i + 1) * FACE_CORNER);
      if (!(c[6]! > 0.4 && c[7]! < 0.3 && c[2]! > 0.2)) continue;
      const [x, y] = [c[0]!, c[1]! - 3.35];
      // On the ring's edge: hardly over it, none on its glyphs.
      expect(Math.hypot(x, y) / 3.35).toBeGreaterThan(0.95);
      red.add(Math.round((Math.atan2(Math.abs(x), y) * 180) / Math.PI));
    }
    expect(red.size).toBeGreaterThan(10);
    for (const degrees of red) for (const chevron of [0, 40, 80, 120]) expect(Math.abs(degrees - chevron)).toBeGreaterThan(8);
  });

  it('is drawn no bigger than what of it is in the window', () => {
    for (const view of [{ width: 1920, height: 950 }, { width: 1366, height: 650 }, { width: 390, height: 780 }]) {
      const g = { cx: view.width / 2, top: 39, size: Math.min(650, view.width) };
      const box = rampBox(eyeOf(g, 'sgc'), view, 1);
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.y).toBe(0);
      expect(box.x + box.w).toBeLessThanOrEqual(view.width + 1);
      expect(box.y + box.h).toBeLessThanOrEqual(view.height + 1);
    }
    expect(scaleAt(eye, 6)).toBeCloseTo(2 * scaleAt(eye, 0), 6);
  });
});
