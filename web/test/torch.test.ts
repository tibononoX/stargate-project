// His flashlight in Play in 3D (src/tuner/camera/torch.ts; the owner's request, 2026-12-13): where its lamp is and its beam goes, how much it lights,
// and that every lit program of the scene reads it from the one block, the world's own numbers kept out of their sources.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { TORCH, TORCH_BINDING, TORCH_GLSL, beamOf, easedBeam, lookOf, seenIn, torchLightAt, torchNumbers } from '../src/tuner/camera/torch.ts';

type V3 = readonly [number, number, number];
const source = (file: string) => readFileSync(new URL(`../src/${file}`, import.meta.url), 'utf8');
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const deg = (r: number) => (r * 180) / Math.PI;
/** The light on a face turned to the lamp, `d` m along the way `way` from it. */
const on = (numbers: Float32Array, at: V3, way: V3, d: number): number => {
  const p: V3 = [at[0] + way[0] * d, at[1] + way[1] * d, at[2] + way[2] * d];
  return torchLightAt(numbers, p, [-way[0], -way[1], -way[2]])[1];
};
const turned = (to: V3, degrees: number): V3 => {
  // (Turned about the up way.)
  const a = (degrees * Math.PI) / 180;
  const [c, s] = [Math.cos(a), Math.sin(a)];
  return [to[0] * c - to[2] * s, to[1], to[0] * s + to[2] * c];
};

describe('his flashlight', () => {
  const eye = { x: 3, y: 1.7, z: 10, yaw: 0.4, pitch: 0.2 };
  const lamp: V3 = [3.1, 1.4, 9.9];

  it('goes, through his own eyes, to the middle of the view; from behind him, where he faces, a little under where the view looks', () => {
    const look = lookOf(eye.yaw, eye.pitch);
    expect(look[1]).toBeLessThan(0);
    const to = beamOf(lamp, eye, 2, true);
    const k = (TORCH.aim * look[0] + eye.x - lamp[0]) / to[0];
    expect(lamp.map((c, i) => c + to[i]! * k)).toEqual([eye.x, eye.y, eye.z].map((c, i) => expect.closeTo(c + look[i]! * TORCH.aim, 6)));
    const behind = beamOf(lamp, eye, 2, false);
    expect(Math.atan2(behind[0], behind[2])).toBeCloseTo(2, 6);
    expect(-Math.asin(behind[1])).toBeCloseTo(eye.pitch + (TORCH.lower * Math.PI) / 180, 6);
    expect(Math.hypot(...behind)).toBeCloseTo(1, 6);
  });

  it('follows where it is to go softly, never past it', () => {
    const from: V3 = [1, 0, 0];
    const to: V3 = [0, 0, 1];
    const a = easedBeam(from, to, 1 / 60);
    const b = easedBeam(a, to, 1 / 60);
    expect(dot(a, to)).toBeGreaterThan(0);
    expect(dot(b, to)).toBeGreaterThan(dot(a, to));
    expect(dot(easedBeam(from, to, 1), to)).toBeCloseTo(1, 4);
    expect(easedBeam(null, to, 0.01)).toEqual(to);
  });

  it('is a bright middle in a broad soft ring, nothing past it, nor behind the lamp', () => {
    const to: V3 = [0, 0, -1];
    const numbers = torchNumbers({ at: lamp, to, seen: 1 }, [0, 0, 0]);
    const at = (angle: number) => on(numbers, lamp, turned(to, angle), 15);
    expect(at(0)).toBeGreaterThan(0);
    // Its middle a few times brighter than its ring, and its edge soft: no step from one degree to the next.
    expect(at(0) / at(TORCH.spill[1] - 1)).toBeGreaterThan(2.5);
    expect(at(TORCH.spill[1] - 1)).toBeGreaterThan(0);
    for (let a = 0; a < TORCH.spill[0] + 2; a++) expect(Math.abs(at(a) - at(a + 1))).toBeLessThan(0.25 * at(0));
    expect(at(TORCH.spill[0] + 1)).toBe(0);
    expect(at(120)).toBe(0);
  });

  it('fades as the square of the distance far off, more gently near, where it is never blown out; it ends before its reach without a step', () => {
    const to: V3 = [0, -0.2, -1].map((c) => c / Math.hypot(0, -0.2, -1)) as unknown as V3;
    const numbers = torchNumbers({ at: lamp, to, seen: 1 }, [0, 0, 0]);
    const ratio = on(numbers, lamp, to, 10) / on(numbers, lamp, to, 20);
    expect(ratio).toBeGreaterThan(3);
    expect(ratio).toBeLessThan(4.2);
    expect(on(numbers, lamp, to, 3) / on(numbers, lamp, to, 6)).toBeLessThan(2.5);
    for (const d of [0.5, 1, 2]) expect(on(numbers, lamp, to, d)).toBeLessThan(TORCH.peak);
    // (Fading out from half its reach, softly to nothing.)
    expect(on(numbers, lamp, to, TORCH.reach * 0.75)).toBeLessThan(on(numbers, lamp, to, TORCH.reach / 2) / 2.25);
    expect(on(numbers, lamp, to, TORCH.reach * 0.98)).toBeLessThan(0.01 * on(numbers, lamp, to, TORCH.reach / 2));
    expect(on(numbers, lamp, to, TORCH.reach)).toBeLessThan(1e-12);
    // Nothing on his own chest and arms, a hand from the lens.
    expect(on(numbers, lamp, to, 0.1)).toBe(0);
    // A face turned away has none; a blade or a leaf turned aside has a little, through it.
    const p: V3 = [lamp[0] + to[0] * 3, lamp[1] + to[1] * 3, lamp[2] + to[2] * 3];
    const aside: V3 = [0.98, 0.2 * to[1], 0.2 * to[2]];
    expect(torchLightAt(numbers, p, to, 0.6)[0]).toBe(0);
    expect(torchLightAt(numbers, p, aside)[0]).toBe(0);
    expect(torchLightAt(numbers, p, aside, 0.6)[0]).toBeGreaterThan(0);
  });

  it('lights a face 3 m off in its middle, by night, about as a dim day does; by day hardly at all, but in a dark cave', () => {
    const to: V3 = [0, 0, -1];
    const moonlit: V3 = [0.12, 0.13, 0.17];
    expect(seenIn(moonlit, 1)).toBe(1);
    expect(seenIn(moonlit, 0.5)).toBeGreaterThan(0.5);
    expect(seenIn([0.9, 0.9, 0.85], 0)).toBeLessThan(0.05);
    expect(seenIn([0.004, 0.005, 0.008], 0)).toBe(1);
    const lit = on(torchNumbers({ at: lamp, to, seen: 1 }, [0, 0, 0]), lamp, to, 3);
    expect(lit).toBeGreaterThan(0.3);
    expect(lit).toBeLessThan(0.9);
    // Not blown out right before it; a faint pool still 20 m off.
    expect(on(torchNumbers({ at: lamp, to, seen: 1 }, [0, 0, 0]), lamp, to, 1)).toBeLessThan(4);
    expect(on(torchNumbers({ at: lamp, to, seen: 1 }, [0, 0, 0]), lamp, to, 20)).toBeGreaterThan(0.01);
    // Its light a white LED's, a little warm; none at all off.
    const [r, g, b] = torchLightAt(torchNumbers({ at: lamp, to, seen: 1 }, [0, 0, 0]), [lamp[0], lamp[1], lamp[2] - 3], [0, 0, 1]);
    expect(r).toBeGreaterThan(g);
    expect(g).toBeGreaterThan(b);
    expect(b / r).toBeGreaterThan(0.85);
    expect([...torchNumbers(null, [1, 2, 3])].every((v) => v === 0)).toBe(true);
    expect([...torchNumbers({ at: lamp, to, seen: 0 }, [1, 2, 3])].every((v) => v === 0)).toBe(true);
  });

  it('is told from the eye, so that it is as fine far from the gate as near it', () => {
    const far: V3 = [80_000.1, 1.4, -50_000.2];
    const numbers = torchNumbers({ at: far, to: [0, 0, -1], seen: 1 }, [80_000, 1.7, -50_000]);
    expect([...numbers.subarray(0, 3)].map((v) => Math.round(v * 100) / 100)).toEqual([0.1, -0.3, -0.2]);
  });

  it('reaches every lit program of the scene through its one block, bound where the programs are read, with no world of its own in it', () => {
    expect(source('lib/glProgram.ts')).toContain(`['Torch_', ${TORCH_BINDING}]`);
    expect(TORCH_GLSL).toMatch(/uniform Torch_/);
    // (No number of a world's: the light's own are in the block, the shader's only its own fixed shapes.)
    expect(TORCH_GLSL).not.toContain('${');
    for (const file of ['tuner/camera/glTrial.ts', 'tuner/camera/forest.ts', 'tuner/camera/gateWorld.ts']) {
      const text = source(file);
      expect(text, file).toContain('TORCH_GLSL');
      expect(text, file).toContain('torchOn(');
    }
    // The land's, the gate's stone, its engraved lines and the DHD's; the trees' and the plants' near and their impostors'.
    expect(source('tuner/camera/gateWorld.ts').match(/torchOn\(/g)).toHaveLength(3);
    expect(source('tuner/camera/forest.ts').match(/torchOn\(/g)).toHaveLength(2);
  });

  it('is a tactical light: its middle some 5°, its ring some 25°, on his right shoulder strap', () => {
    expect(TORCH.hot[1]).toBeLessThan(TORCH.hot[0]);
    expect(TORCH.spill[1]).toBeLessThan(TORCH.spill[0]);
    expect(TORCH.hot[0]).toBeLessThan(TORCH.spill[1]);
    expect(TORCH.onBody[0]).toBeLessThan(0);
    expect(TORCH.onBody[1]).toBeGreaterThan(1.3);
    expect(deg(Math.acos(torchNumbers({ at: lamp, to: [0, 0, 1], seen: 1 }, [0, 0, 0])[12]!))).toBeCloseTo(TORCH.spill[0], 3);
  });
});
