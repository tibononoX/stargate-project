// The puddle jumper's weapon bays (src/tuner/ships/weapons.ts), after the owner's words, 2026-12-13: "The green area needs a cutout, like the pods, because
// it'll hold the weapon bay of the jumper (it can deploy and retract too, like the pods, independently, ...)", their choices (its front edge straight as
// drawn, out straight sideways, the drones in it), then "That's how the drones should be mounted, not encased in a box", "Make the mounts follow the
// curvature of the panel", "make the weapon pod's arm hold it only on its low part, no up part. and make its arm wide as 70% of the panel's length, and make
// it look more sturdy", "make it open a bit more so the drones can be out with a bit of margin". Shut, a panel of the fore plate as drawn, nothing of the bay
// showing; out, its drones bare along the panel's curve, clear of the hull, held by one broad arm under them; its bay clear of the cockpit. And the
// windshield's glyphs a picture now, to keep the ship under its triangles.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { FLOOR } from '../src/tuner/ships/cabin.ts';
import { FACE_KEPT, FACE_OUT, FORE_FACE, inOne, makeJumper } from '../src/tuner/ships/jumper.ts';
import { MAT, STRIDE } from '../src/tuner/ships/mesh.ts';
import { SIDE_DEEP } from '../src/tuner/ships/pods.ts';
import { SHAPE, ends, section } from '../src/tuner/ships/shape.ts';
import { STAND, flankOf, sideSurface } from '../src/tuner/ships/side.ts';
import { ARM, BRACKET, DRONES, OPENING, PANEL, RACK, WEAPONS, WEAPON_PANEL, droneAt, plateAft, seamAt, weaponAt, weaponOpenAt } from '../src/tuner/ships/weapons.ts';
import { glyphOutlines } from '../src/tuner/ships/windshield.ts';
import { corners, meet, mul, skin, type Faces, type V3 } from './shipRays.ts';

const jumper = makeJumper();
const flank = flankOf(SHAPE, section(SHAPE, 0.02));
/** (The section its weapon bays are reckoned on.) */
const coarse = sideSurface(SHAPE, flankOf(SHAPE, section(SHAPE, 0.04)));
/** (Without the dark lines along its plates' steps: paint, a hair off what it is on.) */
const bare = (data: Float32Array): Faces => skin(data).filter((f) => f.mat !== MAT.gap);
const SHUT = bare(inOne(jumper));
const OUT = bare(inOne(jumper, 0, 0, 1, 1));
/** How far under the hull's surface what is met is, coming straight at a place on its side (along from the roof's rear end, round from the floor's middle). */
const deep = (side: 1 | -1, u: number, r: number, faces: Faces) => {
  const surf = sideSurface(SHAPE, flank, side);
  const { far, back, mat } = meet(surf.at(u, r, 1), mul(surf.out(u, r), -1), faces);
  expect(back, `${u}, ${r}`).toBe(false);
  return { deep: far - 1, mat };
};
const area = (poly: readonly (readonly [number, number])[]) => Math.abs(poly.reduce((m, [a, b], i) => m + a * poly[(i + 1) % poly.length]![1] - poly[(i + 1) % poly.length]![0] * b, 0)) / 2;

describe('the puddle jumper’s weapon bays', () => {
  it('are, shut, a panel of the fore plate as the owner drew it, the part of the face aft of its front edge on it, nothing of the bay showing', () => {
    // (Its top level with the pod's panel's fore corner, its foot where drawn, its aft edge down the plate's own, its front edge straight through where drawn.)
    expect(PANEL.top).toBe(2.42);
    expect(PANEL.foot).toBe(1.65);
    for (const [u, r] of WEAPON_PANEL.filter((_, k) => k === 0 || k === 3)) expect(u).toBe(plateAft(r));
    for (const [u, r] of WEAPON_PANEL.filter((_, k) => k === 1 || k === 2)) expect(u).toBe(seamAt(r));
    expect(seamAt(1.65)).toBeCloseTo(6.34, 6);
    expect(seamAt(2.43)).toBeCloseTo(5.947, 6);
    // (The face cut along that edge: its two parts make it whole, each on its own side.)
    expect(area(FACE_KEPT) + area(FACE_OUT)).toBeCloseTo(area(FORE_FACE), 6);
    for (const [u, r] of FACE_OUT) expect(u).toBeLessThanOrEqual(seamAt(r) + 1e-9);
    for (const [u, r] of FACE_KEPT) expect(u).toBeGreaterThanOrEqual(seamAt(r) - 1e-9);
    expect(area(FACE_OUT)).toBeGreaterThan(0.07);
    for (const side of [1, -1] as const) {
      // (On the panel, as high as the plate round it, and on the face's part on it; just fore of its front edge the plate and the face that stays.)
      for (const [u, r] of [[5.4, 1.75], [5.9, 1.8], [5.35, 2.35], [5.8, 2.03], [6.2, 1.7]] as const) expect(Math.abs(deep(side, u, r, SHUT).deep), `on the panel at ${u}, ${r} (${side})`).toBeLessThan(0.003);
      for (const [u, r] of [[5.6, 2.18], [5.9, 2.2]] as const) expect(Math.abs(deep(side, u, r, SHUT).deep + STAND), `on the face's part on it, ${u}, ${r} (${side})`).toBeLessThan(0.004);
      for (const [u, r] of [[6.45, 1.75], [6.6, 1.985]] as const) expect(Math.abs(deep(side, u, r, SHUT).deep + (r > 1.97 ? STAND : 0)), `fore of it, ${u}, ${r} (${side})`).toBeLessThan(0.004);
      // (Its foot and its head just past it: the plate.)
      for (const [u, r] of [[5.7, 1.6], [5.6, 2.47]] as const) expect(Math.abs(deep(side, u, r, SHUT).deep), `round it, ${u}, ${r} (${side})`).toBeLessThan(0.003);
    }
  });

  it('come straight out of its sides on their own, just far enough for the drones to clear the hull with five centimetres to spare', () => {
    const surf = sideSurface(SHAPE, flank);
    // (The hull's side so high, across.)
    const hullAt = (y: number) => {
      for (let k = 1; k < flank.length; k++) {
        const [a, b] = [flank[k - 1]!.p, flank[k]!.p];
        if ((a[1] - y) * (b[1] - y) <= 0 && a[1] !== b[1]) return a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]);
      }
      return 0;
    };
    const spare = Math.min(...DRONES.at.flatMap((place) => {
      const { at: [x, y] } = droneAt(coarse, place);
      return Array.from({ length: 32 }, (_, k) => x + WEAPONS.out + DRONES.r * Math.cos((k * Math.PI) / 16) - hullAt(y + DRONES.r * Math.sin((k * Math.PI) / 16)));
    }));
    expect(spare).toBeGreaterThan(0.045);
    expect(spare).toBeLessThan(0.06);
    for (const side of [1, -1] as const) {
      expect(weaponAt('outer', side, 0).map((v) => v + 0)).toEqual([0, 0, 0]);
      expect(weaponAt('outer', side, 1)).toEqual([side * WEAPONS.out, 0, 0]);
      expect(weaponAt('middle', side, 1)).toEqual([(side * WEAPONS.out) / 2, 0, 0]);
      expect(weaponAt('outer', side, 0.5)[0]).toBeCloseTo((side * WEAPONS.out) / 2, 9);
      // (Out, the panel is met as much further out, straight out of the side.)
      const on = sideSurface(SHAPE, flank, side);
      for (const [u, r] of [[5.4, 1.75], [5.9, 1.8], [5.35, 2.35]] as const) {
        const p = on.at(u, r, 0);
        const from: V3 = [p[0] + side * 2, p[1], p[2]];
        expect(meet(from, [-side, 0, 0], SHUT).far - meet(from, [-side, 0, 0], OUT).far, `${u}, ${r} (${side})`).toBeCloseTo(WEAPONS.out, 3);
      }
      // (Behind where it was, the hull itself has its bay, deep.)
      expect(deep(side, 5.7, 2.1, bare(jumper.solid)).deep, `the bay behind it (${side})`).toBeGreaterThan(0.25);
    }
    // (They go out without the pods, and the pods without them.)
    expect(bare(inOne(jumper, 0, 1, 1, 0)).length).toBe(bare(inOne(jumper, 0, 1, 1, 1)).length);
    const viewer = readFileSync(new URL('../src/tuner/models/ModelViewer.tsx', import.meta.url), 'utf8');
    expect(viewer).toContain("box_('Its weapon bays out'");
    expect(viewer).toContain("weapons: part('weapons')");
    expect(viewer).toContain('weaponsOn(was.weapons, weapons, later)');
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(shader).toContain('at: weaponAt(part, side, look.weapons)');
  });

  it('carry seven drones bare along the panel’s curve, their noses forward, each on a bracket square to the panel, seen from ahead once out', () => {
    const surf = coarse;
    expect(DRONES.at.length).toBe(7);
    const places = DRONES.at.map((place) => droneAt(surf, place));
    for (const [k, { at: [x, y] }] of places.entries()) {
      // (Each as far in from the panel's inner face as it says, square to it: on the curve.)
      const [round, inward] = DRONES.at[k]!;
      const face = surf.at(0, round, -0.13);
      const n = surf.out(0, round);
      expect(Math.hypot(face[0] - x, face[1] - y)).toBeCloseTo(inward, 6);
      expect((face[0] - x) * n[1] - (face[1] - y) * n[0]).toBeCloseTo(0, 6);
      // (Within what holds them, clear of one another.)
      expect(y - DRONES.r).toBeGreaterThan(RACK.low - 1e-9);
      expect(y + DRONES.r).toBeLessThan(RACK.high + 1e-9);
      for (const [j, other] of places.entries()) if (j !== k) expect(Math.hypot(other.at[0] - x, other.at[1] - y), `${k} and ${j}`).toBeGreaterThan(2 * DRONES.r + 0.02);
      for (const side of [1, -1] as const) {
        // (From ahead, once out: its nose, gold, where it is; from behind its tail.)
        const across = side * (x + WEAPONS.out);
        const nose = meet([across, y, RACK.fore + 2], [0, 0, -1], OUT);
        expect(nose.back, `${k} (${side})`).toBe(false);
        expect(RACK.fore + 2 - nose.far, `its nose (${k}, ${side})`).toBeCloseTo((RACK.aft + RACK.fore) / 2 + DRONES.long / 2, 2);
        // (Its bracket, from it to the panel along the way out of the panel, is met there.)
        const mid: V3 = [side * (x + n[0] * (DRONES.r + inward) / 2 + WEAPONS.out), y + (n[1] * (DRONES.r + inward)) / 2, (RACK.aft + RACK.fore) / 2 + BRACKET.wide];
        expect(meet(mid, [0, 0, -1], OUT).far, `its bracket (${k}, ${side})`).toBeCloseTo(BRACKET.wide / 2, 3);
      }
    }
    // (Shut, they are deep in the hull: from ahead the hull is met long before.)
    for (const side of [1, -1] as const) expect(meet([side * places[0]!.at[0], places[0]!.at[1], RACK.fore + 6], [0, 0, -1], SHUT).far).toBeLessThan(5.5);
  });

  it('fit their bays shut, clear of their walls, of the cockpit’s wall and floor, the bay behind each never seen from inside it', () => {
    const surf = sideSurface(SHAPE, flank);
    const [floor, head] = [surf.at(0, OPENING.low, -SIDE_DEEP), surf.at(0, OPENING.high, -SIDE_DEEP)];
    // (The bay's floor and head where the hull's section has corners, over the cockpit's floor.)
    expect(floor[1]).toBeGreaterThan(FLOOR + 0.03);
    expect(weaponOpenAt(OPENING.low, OPENING.high)).not.toBeNull();
    expect(weaponOpenAt(OPENING.low - 0.05, OPENING.low)).toBeNull();
    // (What it holds clear of the arm under it and the head over it, of its aft wall and its fore one, which slants, by a centimetre and more.)
    expect(RACK.low - (floor[1] + ARM.thick.reduce((m, t) => m + t, 0) + ARM.rib.high)).toBeGreaterThan(0);
    expect(head[1] - RACK.high).toBeGreaterThan(0.01);
    const rear = ends().rear;
    for (const r of [OPENING.low, (OPENING.low + OPENING.high) / 2, OPENING.high]) expect(RACK.aft - (rear + weaponOpenAt(r - 1e-4, r)!.aft[1]), `aft at ${r}`).toBeGreaterThan(0.01);
    const y = (r: number) => surf.at(0, r, -SIDE_DEEP)[1];
    const rTop = flank.map((c) => c.s).filter((s) => s > OPENING.low && s < OPENING.high).find((s) => y(s) >= RACK.high) ?? OPENING.high;
    expect(rear + seamAt(rTop) - OPENING.fore - RACK.fore, 'the fore wall at its top').toBeGreaterThan(0.01);
    // (Its back just outside the cockpit's wall; nothing of the cabin there.)
    expect(RACK.back).toBeGreaterThan(OPENING.back);
    const inside = new Set<number>([MAT.cabin, MAT.seat, MAT.lamp, MAT.floor, MAT.grille]);
    const cabin = corners(jumper.solid).filter((c) => inside.has(c[13]!) && c[2]! > RACK.aft - 0.05 && c[2]! < RACK.fore + 0.35 && c[1]! > floor[1] && c[1]! < head[1]);
    expect(cabin.length).toBeGreaterThan(100);
    expect(Math.max(...cabin.map((c) => Math.abs(c[0]!)))).toBeLessThan(OPENING.back - 0.015);
    // (From where one sits in the cockpit, looking at the bay's back, the cabin is met first.)
    for (const eye of [[0.45, 0.95, 1.2], [-0.45, 0.95, 1.2], [0, 1.3, 0.4], [0.5, 0.7, 2.0]] as V3[])
      for (const side of [1, -1] as const)
        for (const to of [[side * OPENING.back, 0.4, 1.0], [side * OPENING.back, 0.65, 1.3], [side * OPENING.back, 0.3, 0.75]] as V3[]) {
          const way: V3 = [to[0] - eye[0], to[1] - eye[1], to[2] - eye[2]];
          const l = Math.hypot(...way);
          expect(meet(eye, mul(way, 1 / l), bare(jumper.solid)).far, `${eye} to ${to}`).toBeLessThan(l - 0.01);
        }
  });

  it('hold them on one broad arm along the bay’s floor, none over them, its stages still in one another by some centimetres all the way out', () => {
    // (As wide along the ship as seven tenths of the panel's length where it meets it, each stage narrower than the one under it.)
    expect(ARM.wide[0]).toBeCloseTo(0.7 * (seamAt(OPENING.low) - plateAft(OPENING.low)), 9);
    expect(ARM.wide[1]).toBeLessThan(ARM.wide[0]);
    expect(ARM.wide[2]).toBeLessThan(ARM.wide[1]);
    for (const t of ARM.thick) expect(t).toBeGreaterThanOrEqual(0.025);
    const surf = sideSurface(SHAPE, flank);
    const floor = surf.at(0, OPENING.low, -SIDE_DEEP)[1];
    // (Nothing of it over the drones: the arm and its foot low down only.)
    for (const { side, data } of jumper.weapons) expect(corners(data).filter((c) => c[13] === MAT.belly && c[1]! > RACK.high + 0.002).length, `over them (${side})`).toBe(0);
    for (const { side, data, part } of jumper.weapons) {
      const cs = corners(data);
      if (part === 'middle') {
        const xs = cs.map((c) => side * c[0]!);
        const [lo, hi] = [Math.min(...xs), Math.max(...xs)];
        // (The middle stage, half way out, still in the fixed one, which reaches as far as it does shut; the last, all the way out, still in the middle one.)
        expect(hi - (lo + WEAPONS.out / 2), `the fixed and the middle (${side})`).toBeGreaterThan(0.1);
        expect(hi + WEAPONS.out / 2 - (RACK.back + WEAPONS.out), `the middle and the last (${side})`).toBeGreaterThan(0.1);
        expect(Math.max(...cs.map((c) => c[1]!))).toBeLessThan(floor + 0.06);
      }
    }
    expect(jumper.weapons.every(({ data }) => data.length % (STRIDE * 3) === 0)).toBe(true);
  });

  it('keep the windshield’s glyphs as a picture whose depth the way one looks tells, not triangles of their own', () => {
    expect(glyphOutlines().length).toBeGreaterThan(80);
    expect(corners(jumper.solid).filter((c) => c[13] === MAT.tile).length).toBe(0);
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(shader).toContain('uniform sampler2D u_glyphs;');
    expect(shader).toContain('vec2 shift = vec2(v.x, dot(v, up)) / max(dot(v, face), 0.25) * ${f(GLYPH_UP)};');
    expect(shader).toContain('gl.uniform1i(u.u_glyphs!, 1);');
    // (The frame's face says where each place of it is on the face's plane, within the picture; the shader takes its walls for the walls they are.)
    const face = corners(jumper.solid).filter((c) => c[13] === MAT.bezel && c[14] === 0);
    expect(face.length).toBeGreaterThan(100);
    for (const c of face) {
      expect(Math.abs(c[9]!)).toBeLessThan(1.26);
      expect(c[10]!).toBeGreaterThan(1.6);
      expect(c[10]!).toBeLessThan(3.76);
    }
    expect(corners(jumper.solid).filter((c) => c[13] === MAT.bezel && c[14] !== 0).length).toBeGreaterThan(50);
    expect(shader).toContain('mat == ${MAT.bezel} && v_local.x < 400.0 && abs(v_how.y) < 0.5');
  });
});
