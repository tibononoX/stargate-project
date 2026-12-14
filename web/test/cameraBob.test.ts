// The view moving with his head in Play in 3D, through his eyes (src/tuner/camera/bob.ts; the owner's request, 2026-12-12).
import type { Figure } from '@stargate/shared';
import { afterAll, describe, expect, it } from 'vitest';
import { driven, pointOf, walked, walkerAt, type Walker } from '../src/lib/character/anim/body.ts';
import type { Ground } from '../src/lib/character/ground.ts';
import { JOGS, MOVES, MOVES_DEFAULTS, STILL, moved, standing, type Input, type Mover } from '../src/lib/character/moves.ts';
import { BONE } from '../src/lib/character/rig/skeleton.ts';
import { EYES, bobEye, bobbed, headFrom, type Bob } from '../src/tuner/camera/bob.ts';
import { people } from './people.ts';

// (As Play in 3D has him walk: flat ground everywhere.)
const ground: Ground = { eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false, solids: [], blocks: [], cover: null, earth: () => 0, back: () => 1, line: 0, drawn: () => -4, round: false };
Object.assign(JOGS, { from: 2.2, above: true });
MOVES.sprint = 6.7;
afterAll(() => {
  Object.assign(JOGS, { from: 2.1, above: false });
  MOVES.sprint = MOVES_DEFAULTS.sprint;
});
const at = (speed: number): Input => ({ ...STILL, z: -(speed > MOVES.run ? 1 : speed / MOVES.run), pace: speed > MOVES.run ? 'sprint' : 'run' });

/** His eye's moves about where it would be, each beat: to his right, up, along; how far the view is turned, degrees. */
function seen(orders: readonly (readonly [Input, number])[], { who = 'man' as Figure, much = 1 } = {}) {
  let m: Mover = standing({ x: 0, y: 0, z: 4000 }, Math.PI);
  let w: Walker = walkerAt(m, ground, people[who], who);
  let bob: Bob | null = null;
  return orders.flatMap(([input, seconds]) =>
    Array.from({ length: Math.round(seconds * 60) }, () => {
      m = moved(driven(m, w), input, ground, 1 / 60, 1, 'empty');
      w = walked(w, m, ground, 1 / 60);
      bob = bobbed(bob, headFrom(pointOf(w, BONE.head, EYES), m), Math.hypot(m.vx, m.vz) > 0.4 || !m.grounded, 1 / 60);
      // (He goes away from the viewer, and looks where he goes.)
      const still = { x: m.x, y: m.y + 1.66, z: m.z, pitch: 0.1, yaw: 0 };
      const e = bobEye(still, bob, m.facing, much);
      return { right: e.x - still.x, up: e.y - still.y, along: still.z - e.z, yaw: (e.yaw * 180) / Math.PI, pitch: ((e.pitch - 0.1) * 180) / Math.PI, roll: ((e.roll ?? 0) * 180) / Math.PI };
    }),
  );
}
const span = (all: readonly number[]) => Math.max(...all) - Math.min(...all);

describe('the head bob', () => {
  it('goes up and down twice a stride and to each side once, more as he jogs than as he walks, and smoothly', () => {
    const [walk, jog] = [1.5, 3.8].map((v) => seen([[at(v), 5]]).slice(120));
    for (const [all, steps] of [[walk!, 1.8], [jog!, 2.8]] as const) {
      const ups = all.map((s) => s.up);
      let tops = 0;
      for (let i = 1; i + 1 < ups.length; i++) if (ups[i]! > 0.002 && ups[i]! > ups[i - 1]! && ups[i]! >= ups[i + 1]!) tops++;
      expect(tops / (all.length / 60)).toBeGreaterThan(steps * 0.7);
      expect(tops / (all.length / 60)).toBeLessThan(steps * 1.4);
      // (From side to side half as often: it crosses the middle as often as it tops.)
      const sides = all.filter((s, i) => i > 0 && s.right > 0 !== all[i - 1]!.right > 0).length;
      expect(sides / tops).toBeGreaterThan(0.5);
      expect(sides / tops).toBeLessThan(1.6);
      const jumps = ups.slice(1).map((v, i) => Math.abs(v - ups[i]!));
      expect(Math.max(...jumps)).toBeLessThan(0.3 * span(ups));
    }
    expect(span(walk!.map((s) => s.up))).toBeGreaterThan(0.015);
    expect(span(jog!.map((s) => s.up))).toBeGreaterThan(2 * span(walk!.map((s) => s.up)));
    expect(span(jog!.map((s) => s.up))).toBeLessThan(0.12);
  });
  it('keeps the eyes on the same place some metres ahead: the view turns the other way, half a degree or so', () => {
    for (const who of ['man', 'woman'] as const)
      for (const v of [1.5, 3.8, 6.7]) {
        const all = seen([[at(v), 4]], { who }).slice(90);
        for (const s of all) {
          // To his right, the view turns left (its yaw grows); up, it looks down more.
          if (Math.abs(s.right) > 0.005) expect(Math.sign(s.yaw)).toBe(Math.sign(s.right));
          if (Math.abs(s.up) > 0.005) expect(Math.sign(s.pitch)).toBe(Math.sign(s.up));
          expect(Math.abs(s.yaw) + Math.abs(s.pitch) + Math.abs(s.roll), `${who} ${v}`).toBeLessThan(2.2);
        }
      }
  });
  it('is none as he stands, whatever he does standing, and goes as he stops', () => {
    const still = seen([[STILL, 6]]);
    expect(Math.max(...still.map((s) => Math.abs(s.up) + Math.abs(s.right)))).toBe(0);
    const stops = seen([[at(3.8), 2], [STILL, 3]]).slice(-30);
    expect(Math.max(...stops.map((s) => Math.abs(s.up) + Math.abs(s.right)))).toBeLessThan(0.002);
  });
  it('takes a landing in the knees', () => {
    const all = seen([[STILL, 0.5], [{ ...STILL, jump: true }, 0.2], [STILL, 1.5]]);
    expect(Math.min(...all.map((s) => s.up))).toBeLessThan(-0.04);
  });
  it('is as much as the player asks: none at 0, twice as much at twice', () => {
    const order = [[at(3.8), 3]] as const;
    expect(span(seen(order, { much: 0 }).map((s) => s.up))).toBe(0);
    expect(span(seen(order, { much: 2 }).map((s) => s.up))).toBeCloseTo(2 * span(seen(order).map((s) => s.up)), 6);
  });
});
