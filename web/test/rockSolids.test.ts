// What whoever walks meets of the rocks in Play in 3D (src/tuner/camera/rockSolids.ts; docs/land-up-close-plan/14-the-rocks.md): each rock's sides as they are
// where it lies, not a square post as wide as its ball; a low one stepped onto, a tall one stopping him; stumps and trunks round. The walker's own rules
// (lib/character/moves.ts) with outlines of their own (lib/character/ground.ts Solid `poly`).
import { describe, expect, it } from 'vitest';
import { RADIUS, STEP, TALL, edgeOf, inWayAt, type Ground, type Solid } from '../src/lib/character/ground.ts';
import { STILL, moved, standing, type Input, type Mover } from '../src/lib/character/moves.ts';
import { onRockAt, rockSolids, rocksTopAt, rockTopAt, roundSolid, type RockHere } from '../src/tuner/camera/rockSolids.ts';
import { ROCK_TINT, type Kind } from '../src/tuner/camera/things.ts';
import { laidOf, thingVs } from '../src/tuner/camera/thingsGlsl.ts';
import { CORNER, rocksOf, SHAPE_SIDE, type Form } from '../src/tuner/rocks/make.ts';

const quarried = rocksOf('granite', 3000, ROCK_TINT).full;
const rockAt = (form: Form, x: number, z: number, size: number, turn: number, up: [number, number, number] = [0, 1, 0]): RockHere => ({ x, y: 0, z, size, to: laidOf(form as Kind, turn, up), shape: quarried[form].shape! });
/** Open ground as Play in 3D has him walk on it (CameraTrial.tsx): level, these round him, the rocks a ground too. */
function groundWith(rocks: RockHere[], more: Solid[] = []): Ground {
  return { eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false, solids: [], blocks: [...rockSolids(rocks, { x: 0, z: 0 }), ...more], cover: null, earth: (x, z) => Math.max(0, rocksTopAt(rocks, x, z)), back: () => 1, line: 0, drawn: () => -4, round: false };
}
/** Him every beat, going one way (x, z: as the walker's input has it) for so long, from a place. */
function walk(g: Ground, from: { x: number; z: number }, way: { x: number; z: number }, seconds: number, more: Partial<Input> = {}): Mover[] {
  let m = standing({ x: from.x, y: g.earth(from.x, from.z), z: from.z });
  const out: Mover[] = [];
  for (let i = 0; i < Math.round(seconds * 60); i++) out.push((m = moved(m, { ...STILL, x: way.x, z: way.z, pace: 'walk', ...more }, g, 1 / 60)));
  return out;
}
/** How far his middle is from the nearest of these outlines (0: within one). */
const offFrom = (solids: readonly Solid[], x: number, z: number) => Math.min(...solids.map((s) => ((e) => (e.within ? 0 : Math.hypot(x - e.x, z - e.z)))(edgeOf(s, x, z))));
/** The way of the walker's input that takes him towards a place. */
const towards = (from: { x: number; z: number }, to: { x: number; z: number }) => ((dx, dz, l) => ({ x: dx / l, z: dz / l }))(to.x - from.x, to.z - from.z, Math.hypot(to.x - from.x, to.z - from.z));

describe('the rocks as whoever walks meets them', () => {
  it('tells where a place is against an outline: within it, its nearest edge, the way out', () => {
    const square: Solid = { x0: 0, x1: 2, z0: 0, z1: 2, top0: 1, top1: 1, poly: [0, 0, 2, 0, 2, 2, 0, 2] };
    const reversed: Solid = { ...square, poly: [0, 0, 0, 2, 2, 2, 2, 0] };
    for (const s of [square, reversed]) {
      expect(edgeOf(s, 1, 1).within).toBe(true);
      const near = edgeOf(s, 1.9, 1);
      expect([near.within, near.x, near.z, near.nx, near.nz + 0]).toEqual([true, 2, 1, 1, 0]);
      const out = edgeOf(s, 3, 3);
      expect(out.within).toBe(false);
      expect([out.x, out.z]).toEqual([2, 2]);
      expect(out.nx).toBeCloseTo(Math.SQRT1_2, 9);
      const left = edgeOf(s, -0.5, 1);
      expect([left.within, left.x, left.z, left.nx, left.nz + 0]).toEqual([false, 0, 1, -1, 0]);
    }
  });

  it('stops him at its sides as they are, from every way, a boulder as tumbled blocks as a slab aslant: never in what stands in his way, against it at his width', { timeout: 60_000 }, () => {
    for (const [form, size, turn] of [['rock', 1.6, 2.1], ['rock7', 2, 4], ['rock6', 2.2, 0.7]] as const) {
      const rock = rockAt(form, 0, 12, size, turn);
      const g = groundWith([rock]);
      const tall = g.blocks.filter((s) => s.top0 > STEP);
      expect(tall.length, form).toBeGreaterThan(0);
      for (let k = 0; k < 8; k++) {
        const a = (k / 8) * 2 * Math.PI;
        const from = { x: 6 * Math.cos(a), z: 12 + 6 * Math.sin(a) };
        const path = walk(g, from, towards(from, { x: 0, z: 12 }), 5);
        for (const m of path)
          for (const s of g.blocks) {
            if (!inWayAt(s, m.x, m.z, m.y, TALL)) continue;
            const e = edgeOf(s, m.x, m.z);
            expect(e.within, `${form} from ${k}: in it`).toBe(false);
            expect(Math.hypot(m.x - e.x, m.z - e.z), `${form} from ${k}: no nearer than his width`).toBeGreaterThan(RADIUS - 0.03);
          }
        // (Against its side at his own width; or up on it, a slab's end low enough to step onto.)
        expect(path.some((m) => offFrom(tall, m.x, m.z) < RADIUS + 0.08 || m.y > 0.1), `${form} from ${k}: came to it`).toBe(true);
        if (form !== 'rock6') expect(Math.max(...path.map((m) => m.y)), `${form} from ${k}: not up on it`).toBeLessThan(0.05);
      }
    }
  });

  it('lets him step onto a low slab and over it, his feet on its top', () => {
    // (A slab lying flat, so small its top is under a step.)
    const rock = rockAt('rock6', 0, 12, 0.6, 0.3);
    const g = groundWith([rock]);
    expect(Math.max(...g.blocks.map((s) => s.top0))).toBeLessThan(STEP);
    const path = walk(g, { x: 0, z: 16 }, { x: 0, z: -1 }, 6);
    expect(path[path.length - 1]!.z).toBeLessThan(8);
    expect(Math.max(...path.map((m) => m.y))).toBeGreaterThan(0.05);
  });

  it('lets him jump up onto a boulder from against it and stand on its top; at a run, he may clear a small one', () => {
    const rock = rockAt('rock', 0, 12, 1.7, 0.4);
    const g = groundWith([rock]);
    const peak = Math.max(...g.blocks.map((s) => s.top0));
    expect(peak).toBeGreaterThan(STEP + 0.3);
    let m = standing({ x: 0, y: 0, z: 18 });
    let most = 0;
    for (let i = 0; i < 5 * 60; i++) {
      m = moved(m, { ...STILL, z: -1, pace: 'walk', jump: i >= 4 * 60 && i < 4 * 60 + 20 }, g, 1 / 60);
      if (i === 4 * 60 - 1) expect(offFrom(g.blocks, m.x, m.z), 'against it before the jump').toBeLessThan(RADIUS + 0.05);
      if (m.grounded && i > 4 * 60) most = Math.max(most, m.y);
    }
    expect(most, 'stood on it, m').toBeGreaterThan(0.4);
  });

  it('lets him walk up a rock no steeper than some 48 degrees, a steeper face stops him, even from its low foot', () => {
    // (A rock of no form: a low ledge, 10 cm, then its top rising as steep as asked, up to 1 m.)
    const ramp = (steep: number): RockHere => {
      const heights = new Float32Array(SHAPE_SIDE * SHAPE_SIDE);
      for (let j = 0; j < SHAPE_SIDE; j++)
        for (let i = 0; i < SHAPE_SIDE; i++) {
          const x = -1 + (2 * (i + 0.5)) / SHAPE_SIDE;
          heights[j * SHAPE_SIDE + i] = Math.min(1, 0.1 + Math.max(0, x + 0.5) * steep);
        }
      const outline = Float32Array.from([-1, 0, -1, 1, 0, -1, 1, 0, 1, -1, 0, 1]);
      return { x: 0, y: 0, z: 0, size: 1, to: [1, 0, 0, 0, 1, 0, 0, 0, 1], shape: { pieces: [{ outline, peak: Float32Array.from([1, 1, 0]) }], heights, half: 1 } };
    };
    const up = (steep: number) => {
      const g = groundWith([ramp(steep)]);
      return walk(g, { x: -3, z: 0 }, { x: 1, z: 0 }, 5);
    };
    const gentle = up(Math.tan((30 * Math.PI) / 180));
    expect(Math.max(...gentle.map((m) => m.y)), 'up a slope of 30 degrees to its top, 0.95 m').toBeGreaterThan(0.9);
    const face = up(Math.tan((65 * Math.PI) / 180));
    expect(Math.max(...face.map((m) => m.y)), 'onto its ledge').toBeGreaterThan(0.08);
    expect(Math.max(...face.map((m) => m.y)), 'not up its face of 65 degrees').toBeLessThan(0.1 + STEP + 0.1);
    expect(Math.max(...face.map((m) => m.x))).toBeLessThan(-0.2);
  });

  it('tells a step on a rock from one on the land beside it', () => {
    const rock = rockAt('rock', 0, 12, 1.5, 0.4);
    expect(onRockAt([rock], 0, 12, 0)).toBe(true);
    expect(onRockAt([rock], 4, 12, 0)).toBe(false);
    // (Where the land rises over it, buried on a slope: on the land.)
    expect(onRockAt([rock], 0, 12, 3)).toBe(false);
  });

  it('meets a rock on a slope as it lies there: its top where it is drawn', () => {
    const up: [number, number, number] = [0.25, 1, -0.3];
    const rock = rockAt('rock', 0, 12, 1.5, 1.1, up);
    const m = quarried.rock;
    let checked = 0;
    for (let i = 0; i < m.corners.length; i += CORNER) {
      // (Where its top faces the sky, in its own frame.)
      if (m.corners[i + 4]! < 0.85 || m.corners[i + 1]! < 0.1) continue;
      const [x, y, z] = [m.corners[i]!, m.corners[i + 1]!, m.corners[i + 2]!];
      const t = rock.to;
      const w = { x: rock.x + rock.size * (t[0]! * x + t[3]! * y + t[6]! * z), y: rock.y + rock.size * (t[1]! * x + t[4]! * y + t[7]! * z), z: rock.z + rock.size * (t[2]! * x + t[5]! * y + t[8]! * z) };
      expect(Math.abs(rockTopAt(rock, w.x, w.z) - w.y), 'm').toBeLessThan(0.06 * rock.size);
      checked++;
    }
    expect(checked).toBeGreaterThan(10);
    expect(rockTopAt(rock, 5, 12)).toBe(-Infinity);
  });

  it('lays each rock as the shaders draw it (thingsGlsl.ts laid): its lean, the bedrock half its slope and hardly turned', () => {
    const glsl = thingVs('', false);
    for (const said of ['g = normalize(g + vec3(0.0, 1.0, 0.0));', 'turn *= 0.05;', 'g = normalize(g + 0.16 * vec3(sin(7.0 * turn), 0.0, cos(7.0 * turn)));', 'mat3 spin = mat3(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);', 'vec3 x = normalize(vec3(g.y, -g.x, 0.0));', 'return mat3(x, g, cross(x, g)) * spin;', 'vec3 at = to * a_at * a_place.w + a_place.xyz;'])
      expect(glsl, said).toContain(said);
    const unit = (v: number[]) => v.map((c) => c / Math.hypot(...v));
    const close = (a: readonly number[], b: readonly number[]) => a.forEach((v, i) => expect(v).toBeCloseTo(b[i]!, 9));
    const slope = unit([0.3, 1, -0.2]);
    // (A rock's way up: its ground's, leant its own way.)
    const t = 0.9;
    close(laidOf('rock' as Kind, t, [0.3, 1, -0.2]).slice(3, 6), unit([slope[0]! + 0.16 * Math.sin(7 * t), slope[1]!, slope[2]! + 0.16 * Math.cos(7 * t)]));
    // (The bedrock: half way between its ground's and straight up; turned a twentieth of its turn.)
    const bed = laidOf('rock8' as Kind, t, [0.3, 1, -0.2]);
    close(bed.slice(3, 6), unit([slope[0]!, slope[1]! + 1, slope[2]!]));
    const flat = laidOf('rock8' as Kind, t, [0, 1, 0]);
    close([flat[0]!, flat[2]!], [Math.cos(0.05 * t), Math.sin(0.05 * t)]);
    // (Turned and laid, it stays a turn: its columns at right angles, a metre each.)
    for (const m of [bed, laidOf('rock5' as Kind, 2.3, [-0.4, 1, 0.1])]) {
      const col = (j: number) => m.slice(3 * j, 3 * j + 3);
      for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) expect(col(i).reduce((sum, v, k) => sum + v * col(j)[k]!, 0)).toBeCloseTo(i === j ? 1 : 0, 9);
    }
  });

  it('meets a stump or a trunk round, not square', () => {
    const post = roundSolid(0, 12, 0.5, { x: 0, z: 0 });
    const g = groundWith([], [post]);
    for (let k = 0; k < 8; k++) {
      const a = (k / 8) * 2 * Math.PI + 0.3;
      const from = { x: 4 * Math.cos(a), z: 12 + 4 * Math.sin(a) };
      const path = walk(g, from, towards(from, { x: 0, z: 12 }), 3);
      const near = Math.min(...path.map((m) => Math.hypot(m.x, m.z - 12)));
      expect(near).toBeGreaterThan(0.5 * Math.cos(Math.PI / 8) + RADIUS - 0.03);
      expect(near).toBeLessThan(0.5 + RADIUS + 0.06);
    }
  });
});
