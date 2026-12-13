// The puddle jumper's inside drawn only from where it shows (the owner, 2026-12-13: "optimize it as much as you can, without sacrificing any details up
// close"; docs/jumper-plan/08-optimised.md): made apart from its hull in two (cabin.ts `Rooms`), what of it shows through the windshield and the rest;
// from where it is not drawn, nothing of it is ever the first thing met, nor does it add to the ship's shadow on the grass while its ramp is shut.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { ALL, NONE, inOne, makeJumper, seen } from '../src/tuner/ships/jumper.ts';
import { MAT, STRIDE } from '../src/tuner/ships/mesh.ts';
import type { V3 } from './shipRays.ts';

const jumper = makeJumper();
const mats = (data: Float32Array) => new Set(Array.from({ length: data.length / STRIDE }, (_, k) => Math.round(data[k * STRIDE + 13]!)));
/** The ship as one, its inside marked: 1 what is fore, 2 what is aft, 0 the rest; its ramp shut, its door shut, its pods and weapon bays so far out. */
function marked(out: number) {
  const solid = new Float32Array(jumper.solid);
  const [o, f] = [jumper.outside.length, jumper.outside.length + jumper.fore.length];
  for (let i = o; i < solid.length; i += STRIDE) solid[i + 13] = i < f ? 1001 : 1002;
  const data = inOne({ ...jumper, solid }, 0, out, 0, out);
  return Array.from({ length: data.length / STRIDE / 3 }, (_, k) => {
    const p = (c: number): V3 => [data[(k * 3 + c) * STRIDE]!, data[(k * 3 + c) * STRIDE + 1]!, data[(k * 3 + c) * STRIDE + 2]!];
    const [a, b, c] = [p(0), p(1), p(2)];
    const [e1, e2]: [V3, V3] = [[b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]];
    const room = data[k * 3 * STRIDE + 13]! > 1000 ? data[k * 3 * STRIDE + 13]! - 1000 : 0;
    return { a, e1, e2, n: [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]] as V3, room };
  });
}
/** Which room the first face drawn (its front) along a ray is in. */
function first(faces: ReturnType<typeof marked>, from: V3, way: V3): number {
  let [far, room] = [Infinity, -1];
  for (const { a, e1, e2, n, room: r } of faces) {
    if (n[0] * way[0] + n[1] * way[1] + n[2] * way[2] >= 0) continue;
    const q: V3 = [way[1] * e2[2] - way[2] * e2[1], way[2] * e2[0] - way[0] * e2[2], way[0] * e2[1] - way[1] * e2[0]];
    const det = e1[0] * q[0] + e1[1] * q[1] + e1[2] * q[2];
    if (Math.abs(det) < 1e-14) continue;
    const s: V3 = [from[0] - a[0], from[1] - a[1], from[2] - a[2]];
    const u = (s[0] * q[0] + s[1] * q[1] + s[2] * q[2]) / det;
    if (u < 0 || u > 1) continue;
    const r3: V3 = [s[1] * e1[2] - s[2] * e1[1], s[2] * e1[0] - s[0] * e1[2], s[0] * e1[1] - s[1] * e1[0]];
    const v = (way[0] * r3[0] + way[1] * r3[1] + way[2] * r3[2]) / det;
    if (v < 0 || u + v > 1) continue;
    const t = (e2[0] * r3[0] + e2[1] * r3[1] + e2[2] * r3[2]) / det;
    if (t > 1e-6 && t < far) [far, room] = [t, r];
  }
  return room;
}

describe('the puddle jumper’s inside', () => {
  it('is made apart from its hull, in two: what shows through its windshield, and its aft cabin', () => {
    expect(jumper.solid.length).toBe(jumper.outside.length + jumper.fore.length + jumper.aft.length);
    expect(Array.from(jumper.fore.subarray(0, 64))).toEqual(Array.from(jumper.solid.subarray(jumper.outside.length, jumper.outside.length + 64)));
    for (const m of [MAT.seat, MAT.floor, MAT.lamp]) expect(mats(jumper.fore).has(m), `${m} fore`).toBe(true);
    expect(mats(jumper.aft).has(MAT.rubber)).toBe(true);
    for (const m of [MAT.seat, MAT.floor, MAT.rubber, MAT.lamp]) expect(mats(jumper.outside).has(m), `${m} outside`).toBe(false);
    // (Some two fifths of it all.)
    expect(jumper.fore.length + jumper.aft.length).toBeGreaterThan(jumper.solid.length * 0.35);
  });

  it('is drawn all from in it or through its ramp down, from outside through its windshield what is fore, and aft too with its door open', () => {
    const shut = { turn: 0, door: 0 };
    expect(seen(jumper, [0, 1, 0], shut)).toEqual(ALL);
    expect(seen(jumper, [0.5, 1.2, 2], shut)).toEqual(ALL);
    expect(seen(jumper, [0, 1.5, -20], shut)).toEqual(NONE);
    expect(seen(jumper, [12, 0.5, 0], shut)).toEqual(NONE);
    expect(seen(jumper, [0, -6, 3], shut)).toEqual(NONE);
    expect(seen(jumper, [0, 1.5, 20], shut)).toEqual({ fore: true, aft: false });
    expect(seen(jumper, [0, 1.5, 20], { turn: 0, door: 0.3 })).toEqual(ALL);
    expect(seen(jumper, [0, 1.5, -20], { turn: 0.2, door: 0 })).toEqual(ALL);
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(shader).toContain('whole(0, ship, seen(ship, [eye.eye[0], eye.eye[1] - look.lift, eye.eye[2]], look));');
    expect(shader).toContain('if (rooms.fore) pass(n, this.part(fore));');
    expect(shader).toContain('if (rooms.aft) pass(n, this.part(aft));');
  });

  it('is never what is met first from where it is not drawn, its pods and weapon bays in or out', () => {
    let seed = 11;
    const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    for (const out of [0, 1]) {
      const faces = marked(out);
      const inside = faces.filter((f) => f.room > 0);
      let [behind, before] = [0, 0];
      for (let e = 0; e < 36; e++) {
        const [a, b, far] = [rnd() * 2 * Math.PI, Math.asin(rnd() * 1.8 - 0.8), 6 + rnd() * 6];
        const eye: V3 = [Math.sin(a) * Math.cos(b) * far, 1 + Math.sin(b) * far, Math.cos(a) * Math.cos(b) * far];
        const shows = seen(jumper, eye, { turn: 0, door: 0 });
        expect(shows.aft).toBe(false);
        for (let k = 0; k < 30; k++) {
          const f = inside[Math.floor(rnd() * inside.length)]!;
          if (shows.fore && f.room === 1) continue;
          const [u, v] = [rnd(), rnd()];
          const [s, t] = u + v > 1 ? [1 - u, 1 - v] : [u, v];
          const p: V3 = [f.a[0] + f.e1[0] * s + f.e2[0] * t, f.a[1] + f.e1[1] * s + f.e2[1] * t, f.a[2] + f.e1[2] * s + f.e2[2] * t];
          const d: V3 = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
          const l = Math.hypot(...d);
          const room = first(faces, eye, [d[0] / l, d[1] / l, d[2] / l]);
          if (shows.fore) before += room === 2 ? 1 : 0;
          else behind += room > 0 ? 1 : 0;
        }
      }
      expect({ out, behind, before }).toEqual({ out, behind: 0, before: 0 });
    }
  }, 300000);

  it('adds nothing to its shadow on the grass while its ramp is shut, and is left out of it', () => {
    /** Cells of the ground (2 cm) its shadow covers, the sun along `sun`. */
    const shadow = (data: Float32Array, sun: V3) => {
      const cells = new Set<number>();
      for (let i = 0; i < data.length; i += STRIDE * 3) {
        const p = [0, 1, 2].map((c): [number, number] => {
          const k = i + c * STRIDE;
          const y = data[k + 1]! + 0.4;
          return [(data[k]! - (sun[0] / sun[1]) * y) / 0.02, (data[k + 2]! - (sun[2] / sun[1]) * y) / 0.02];
        });
        const side = (a: [number, number], b: [number, number], x: number, y: number) => (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
        const area = side(p[0]!, p[1]!, p[2]![0], p[2]![1]);
        if (Math.abs(area) < 1e-12) continue;
        const [xs, ys] = [p.map((q) => q[0]), p.map((q) => q[1])];
        for (let x = Math.floor(Math.min(...xs)); x <= Math.ceil(Math.max(...xs)); x++)
          for (let y = Math.floor(Math.min(...ys)); y <= Math.ceil(Math.max(...ys)); y++)
            if ([side(p[0]!, p[1]!, x + 0.5, y + 0.5), side(p[1]!, p[2]!, x + 0.5, y + 0.5), side(p[2]!, p[0]!, x + 0.5, y + 0.5)].every((v) => v * Math.sign(area) >= 0)) cells.add(x * 100000 + y);
      }
      return cells;
    };
    for (const out of [0, 1])
      for (const sun of [[0.3, 0.9, 0.3], [0.9, 0.2, 0.1], [0.1, 0.3, -0.95]] as V3[]) {
        const [all, bare] = [shadow(inOne(jumper, 0, out, 0, out), sun), shadow(inOne({ ...jumper, solid: jumper.outside }, 0, out, 0, out), sun)];
        expect([...all].filter((c) => !bare.has(c)).length, `${out} ${sun}`).toBe(0);
      }
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(shader).toContain('whole(1, ship, look.turn > 0 ? ALL : NONE);');
  }, 300000);

  it('and the sun’s picture of the ship is drawn again only when the sun, the ship or where its parts are changes', () => {
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(shader).toContain("const sunKey = ship && way[1] > -0.05 ? [this.made(ship), ...light, look.turn, look.pods, look.door, look.weapons].join() : '';");
    expect(shader).toContain('if (sunKey && sunKey !== this.sunKey) {');
    expect(shader).toContain('this.sunKey = sunKey;');
  });
});
