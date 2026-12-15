// Far from the page's origin, what is near the eye drawn from the eye's own place (src/tuner/camera/farOrigin.ts; the owner, 2026-12-15: "What if when we
// leave the influence of a body, we just switch the reference to the ship itself so it becomes 0,0,0"): the pilot whole 7 AU out, the view seeing it where
// it is; and the scene, the jumper's renderer and the page giving it so (read as text).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { carried, skinOf } from '../src/lib/character/rig/model.ts';
import { FAR_FROM, fromIt, originFor, seenFrom, skinFrom } from '../src/tuner/camera/farOrigin.ts';
import { people } from './people.ts';

const read = (file: string) => readFileSync(new URL(`../src/tuner/${file}`, import.meta.url), 'utf8');
type V3 = readonly [number, number, number];
/** As the card holds a number: 32-bit. */
const f32 = (v: number) => Math.fround(v);
const gap = (a: V3, b: V3) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

/** The jumper and the eye in the gate world's frame near planet 7 (the play log of 2026-12-15), and the pilot's hips a little ahead of the eye. */
const EYE: V3 = [-373.6, 1_106_432_796_930.1, 478.5];
const HIPS: V3 = [EYE[0] + 0.3, EYE[1] - 0.6, EYE[2] + 0.4];

describe("far out, what is near the eye drawn from the eye's place (farOrigin.ts)", () => {
  it('moves the origin only past FAR_FROM, to the eye itself', () => {
    expect(originFor({ x: 900, y: 3000, z: -400 })).toBeNull();
    expect(originFor({ x: 0, y: FAR_FROM - 1, z: 0 })).toBeNull();
    expect(originFor({ x: EYE[0], y: EYE[1], z: EYE[2] })).toEqual(EYE);
    // (And high over the ground, past all that stands on it: the pilot's uniform flickered, its layers nearer than the card's steps there.)
    expect(originFor({ x: 0, y: 30_000, z: 0 }, 30_000)).toEqual([0, 30_000, 0]);
    expect(originFor({ x: 0, y: 6000, z: 0 }, 400)).toBeNull();
    expect(read('camera/glTrial.ts')).toContain('if (u.u_eyeAt) this.gl.uniform3fv(u.u_eyeAt, fromIt([v.eye.x, v.eye.y, v.eye.z], v.origin ?? null));');
  });

  it('keeps the pilot whole 7 AU out: his bones given from the origin where they are to a tenth of a millimetre, as near the gate; given as they are, kilometres off', () => {
    const man = people.man;
    const w = { model: man, skin: skinOf(man, man.made, HIPS), pose: { turns: man.made, at: [HIPS] as V3[] }, swings: null };
    const near = skinOf(man, man.made, [0.3, 1, 0.4]);
    const drawn = skinFrom(w, EYE);
    // (The card's 32-bit numbers: each joint where those bones take it.)
    const as32 = (skin: Float32Array) => Float32Array.from(skin, f32);
    const head = man.nodes.findIndex((n) => /head/i.test(n.name));
    const foot = man.nodes.findIndex((n) => /foot/i.test(n.name));
    const tall = (skin: Float32Array) => gap(carried(skin, head, man.nodes[head]!.at), carried(skin, foot, man.nodes[foot]!.at));
    expect(tall(as32(drawn))).toBeCloseTo(tall(near), 4);
    // (Every joint where it is from the eye, as near the gate it is from there.)
    const shift: V3 = [HIPS[0] - EYE[0] - 0.3, HIPS[1] - EYE[1] - 1, HIPS[2] - EYE[2] - 0.4];
    man.nodes.forEach((n, i) => {
      const at = carried(as32(drawn), i, n.at);
      const there = carried(near, i, n.at);
      expect(gap(at, [there[0] + shift[0], there[1] + shift[1], there[2] + shift[2]])).toBeLessThan(1e-4);
    });
    // (Given as they are, 7 AU out, 32-bit steps of 131 km there: he is drawn kilometres from where he is, a limb bent away from his body as far.)
    const off = Math.max(...man.nodes.map((n, i) => { const there = carried(near, i, n.at); return gap(carried(as32(w.skin), i, n.at), [there[0] + HIPS[0] - 0.3, there[1] + HIPS[1] - 1, there[2] + HIPS[2] - 0.4]); }));
    expect(off).toBeGreaterThan(1);
    // (Near the gate, nothing changes.)
    expect(skinFrom(w, null)).toBe(w.skin);
  });

  it('sees what is given from the origin where it truly is, its big numbers cancelling in 64-bit: on the card to a twentieth of a pixel, as they are off the view', () => {
    // A view's matrix (by columns): turned a little, the eye 7 AU out, a lens.
    const c = Math.cos(0.3);
    const s = Math.sin(0.3);
    const turn = [c, 0, -s, 0, 0, 1, 0, 0, s, 0, c, 0];
    const t = [0, 1, 2].map((i) => -(turn[i]! * EYE[0] + turn[4 + i]! * EYE[1] + turn[8 + i]! * EYE[2]));
    const view = [...turn, t[0]!, t[1]!, t[2]!, 1];
    const lens = [1.2, 0, 0, 0, 0, 2.1, 0, 0, 0, 0, -1, -1, 0, 0, -0.2, 0];
    const see = Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((sum, k) => sum + lens[k * 4 + (i % 4)]! * view[(i >> 2) * 4 + k]!, 0));
    const clip = (m: readonly number[], p: V3) => [0, 1, 2, 3].map((r) => m[r]! * p[0] + m[4 + r]! * p[1] + m[8 + r]! * p[2] + m[12 + r]!);
    const onScreen = (q: number[]) => [q[0]! / q[3]!, q[1]! / q[3]!];
    // A corner of the cockpit, 2 m before the eye.
    const p: V3 = [EYE[0] - 2 * Math.sin(0.3), EYE[1] + 0.4, EYE[2] - 2 * Math.cos(0.3)];
    const truth = onScreen(clip(see, p));
    const fromOrigin = seenFrom(see, EYE);
    const card = onScreen(clip(fromOrigin.map(f32), fromIt(p, EYE).map(f32) as unknown as V3));
    // (A twenty-thousandth of the view: some 0.05 px, 64-bit numbers' own limit 7 AU out.)
    expect(Math.hypot(card[0]! - truth[0]!, card[1]! - truth[1]!)).toBeLessThan(1e-4);
    const asTheyAre = onScreen(clip(see.map(f32), p.map(f32) as unknown as V3));
    expect(asTheyAre.some((v, i) => !Number.isFinite(v) || Math.abs(v - truth[i]!) > 0.1)).toBe(true);
    // (Near the gate the matrix as it is.)
    expect(seenFrom(see, null)).toBe(see);
  });

  it('gives his bones, the jumper and its eye from the origin, the views turned to it, the gate\'s light from where the jumper truly is', () => {
    const page = read('camera/CameraTrial.tsx');
    expect(page).toContain('      const drawnFrom = originFor(eye, eye.y - groundUnder(eye.x, eye.z));\n      r.draw({\n');
    expect(page).toContain('tiltedSkin({ ...shipTilt, at: fromIt(shipTilt.at, drawnFrom) }, skinFrom(w, drawnFrom), shift)');
    expect(page).toContain('        origin: drawnFrom,\n');
    const scene = read('camera/glTrial.ts');
    expect(scene).toContain('    const u = this.use(made, seenFrom(see, v.origin ?? null));\n');
    expect(scene).toContain('v.origin ? { ...parked, at: fromIt(parked.at, v.origin) } : parked');
    expect(scene).toContain('this.ship!.drawIn(seenFrom(see, o), { at: fromIt([eye.x, eye.y, eye.z], o), right: this.eyeWays[0], up: this.eyeWays[1] }, {');
    expect(scene).toContain('this.ship!.cast(seenFrom(see, v.origin ?? null))');
    const ship = read('ships/glShip.ts');
    expect(ship).toContain('vec3 lamps_(vec3 n) { return lampsOn(v_chart + u_away, v_chart - u_eyeAt, mat3(u_park) * n, 0.0); }');
    expect(ship).toContain('    if (u.u_eyeAt) gl.uniform3fv(u.u_eyeAt, eye.at);\n    if (u.u_away) gl.uniform3fv(u.u_away, away ?? [0, 0, 0]);\n');
  });
});
