// Walking and running as recorded (lib/character/anim/motion.ts, recorded.ts; docs/CHARACTER_PLAN.md, "Recorded motion").
import type { Figure } from '@stargate/shared';
import { afterEach, describe, expect, it } from 'vitest';
import { RECORDED, driven, pointOf, walkerAt, walked, type Walker } from '../src/lib/character/anim/body.ts';
import { jointAt, momentOf, motionNow, setMotion } from '../src/lib/character/anim/motion.ts';
import { groundOf, standAt } from '../src/lib/character/ground.ts';
import { STILL, moved, standing, type Input, type Mover } from '../src/lib/character/moves.ts';
import { length, sub, turn, undo } from '../src/lib/character/rig/math.ts';
import { BONE, REFERENCE_JOINTS, sided } from '../src/lib/character/rig/skeleton.ts';
import { motion, people } from './people.ts';

const floor = groundOf({ gate: { cx: 1259, top: 78, size: 650 }, footing: 'floor', view: { width: 2518, height: 1298 } });
const go = (x: number, z: number, pace: Input['pace'] = 'run'): Input => ({ ...STILL, x, z, pace });
function film(orders: [Input, number][], who: Figure = 'man', x = -6) {
  let m: Mover = standing(standAt(floor, x, 4), Math.PI / 2);
  let w: Walker = walkerAt(m, floor, people[who], who);
  const out: { m: Mover; w: Walker }[] = [];
  for (const [input, seconds] of orders)
    for (let i = 0; i < Math.round(seconds * 60); i++) {
      m = moved(driven(m, w), input, floor, 1 / 60);
      w = walked(w, m, floor, 1 / 60);
      out.push({ m, w });
    }
  return out;
}
afterEach(() => {
  RECORDED.on = true;
  setMotion(motion);
});

describe('the recordings', () => {
  it('come with their mirror images: the other foot down, the other way round', () => {
    const half = motion.count / 2;
    expect(half).toBeGreaterThan(3000);
    for (let i = 0; i < half; i += 97) {
      const [a, b] = [momentOf(motion, i), momentOf(motion, i + half)];
      expect(b.down).toEqual([a.down[1], a.down[0]]);
      const [left, right] = [jointAt(a.turns, a.hips, BONE.leftFoot), jointAt(b.turns, b.hips, BONE.rightFoot)];
      expect(length(sub([-left[0], left[1], left[2]], right))).toBeLessThan(0.002);
    }
  });

  it("put our man's soles on the ground", () => {
    const high: number[] = [];
    for (let i = 0; i < motion.count; i++) {
      const m = momentOf(motion, i);
      for (const side of [0, 1] as const) if (m.down[side]) high.push(jointAt(m.turns, m.hips, side ? BONE.rightToes : BONE.leftToes)[1] - REFERENCE_JOINTS[BONE.leftToes]![1]);
    }
    high.sort((a, b) => a - b);
    expect(Math.abs(high[high.length >> 1]!)).toBeLessThan(0.01);
  });
});

describe('moving as recorded', () => {
  it('walks with walking moments alone, runs with running ones', () => {
    for (const [pace, runs] of [['walk', 0], ['run', 1]] as const) {
      const frames = film([[go(1, 0, pace), 2.4]]).slice(80);
      // (A run's recording may end with him slowing down.)
      const running = frames.filter(({ w }) => motion.runs[Math.floor(w.recorded!.at)]).length / frames.length;
      if (runs) expect(running).toBeGreaterThan(0.9);
      else expect(running).toBe(0);
    }
  });

  it('keeps near where the rules have him, whatever he is asked', () => {
    for (const who of ['man', 'woman'] as const)
      for (const { m, w } of film([[go(1, 0), 1.4], [go(-1, 0), 1.3], [go(0, 1, 'walk'), 0.8], [go(1, 0, 'sprint'), 1.2], [STILL, 1.2]], who)) {
        const hips = w.pose.at[0]!;
        expect(Math.hypot(hips[0] - m.x, hips[2] - m.z)).toBeLessThan(0.5);
      }
  });

  it('never slides on a foot: the part of a sole on the ground stays there, whatever he is asked', () => {
    for (const who of ['man', 'woman'] as const) {
      const frames = film([[go(1, 0, 'walk'), 2], [go(1, 0), 1.3], [go(-1, 0), 1.2], [go(0, 1), 0.6], [STILL, 0.8], [go(1, 0, 'sprint'), 1], [STILL, 1]], who);
      let [slid, went] = [0, 0];
      for (let i = 1; i < frames.length; i++) {
        const [a, b] = [frames[i - 1]!, frames[i]!];
        went += Math.hypot(b.m.x - a.m.x, b.m.z - a.m.z);
        for (const side of [0, 1] as const) {
          const [f, t] = [a.w.footings[side], b.w.footings[side]];
          if (f?.down && t?.down && f.part === t.part) slid += Math.hypot(t.x - f.x, t.z - f.z);
        }
      }
      expect(went).toBeGreaterThan(12);
      expect(slid).toBeLessThan(0.001);
    }
  });

  it('stands on flat soles, his ankles as far as boots let them', () => {
    for (const { w } of film([[go(1, 0, 'walk'), 3], [go(1, 0), 1.5]]).slice(40))
      for (const side of [0, 1] as const) {
        if (!w.recorded) continue;
        const [shin, foot] = [w.pose.turns[sided('LowerLeg', side)]!, w.pose.turns[sided('Foot', side)]!];
        // (Level from side to side while it is down, until his heel is well up.)
        if (w.footings[side]!.down && turn(foot, [0, 1, 0])[1] > 0.82) expect(Math.abs(turn(foot, [1, 0, 0])[1])).toBeLessThan(0.15);
        const ahead = turn(undo(shin), turn(foot, [0, 0, 1]));
        expect(ahead[1]).toBeLessThan(Math.sin((34 * Math.PI) / 180));
        expect(ahead[1]).toBeGreaterThan(-Math.sin((72 * Math.PI) / 180));
      }
  });

  it('is moved by his feet: both off the ground in a stride, he hardly speeds up or slows down', () => {
    const start = film([[go(1, 0), 1.5]]).at(-1)!;
    for (const push of [true, false]) {
      const m = moved({ ...driven(start.m, start.w), legs: { x: start.m.vx, z: 0, push } }, STILL, floor, 1 / 20);
      if (push) expect(start.m.vx - m.vx).toBeGreaterThan(0.6);
      else expect(start.m.vx - m.vx).toBeLessThan(0.3);
    }
  });

  it('goes from one recording to another without a jump: his head and hips keep their speed', () => {
    const frames = film([[go(1, 0), 1.4], [go(0, -1), 0.5], [go(-1, 0), 1], [go(0, 1, 'walk'), 1], [STILL, 1]]);
    for (let i = 2; i < frames.length; i++)
      for (const b of [BONE.hips, BONE.head]) {
        const [a, c, d] = [frames[i - 2]!.w.pose.at[b]!, frames[i - 1]!.w.pose.at[b]!, frames[i]!.w.pose.at[b]!];
        // (A change of speed of 1 m/s in a beat is 1.7 cm.)
        expect(Math.hypot(...[0, 1, 2].map((k) => d[k]! - 2 * c[k]! + a[k]!)), `${b} ${i}`).toBeLessThan(0.05);
      }
  });

  it('stands by himself again once he has stopped, his feet under him, his head up', () => {
    const { w, m } = film([[go(1, 0), 1.5], [STILL, 1.4]]).at(-1)!;
    expect(w.recorded).toBeNull();
    for (const f of w.feet) expect(f.planted && Math.hypot(f.x - m.x, f.z - m.z) < 0.3).toBe(true);
    expect(pointOf(w, BONE.head, [0, 1.8, 0])[1]).toBeGreaterThan(1.75);
  });

  it('is left to the gait worked out until the recordings have come, crouched, in the air, or with the tool\'s box off', () => {
    const all = film([[go(1, 0), 1], [{ ...go(1, 0), jump: true }, 0.4], [go(1, 0), 0.8], [{ ...go(1, 0), crouch: true }, 1]]);
    expect(all[40]!.w.recorded).not.toBeNull();
    for (const { m, w } of all) if (!m.grounded || m.crouched) expect(w.recorded).toBeNull();
    RECORDED.on = false;
    for (const { w } of film([[go(1, 0), 1]])) expect(w.recorded).toBeNull();
    RECORDED.on = true;
    setMotion(null);
    expect(motionNow()).toBeNull();
    for (const { w } of film([[go(1, 0), 1]])) expect(w.recorded).toBeNull();
  });
});
