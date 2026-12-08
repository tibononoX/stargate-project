// Walking and running as recorded (lib/character/anim/motion.ts, recorded.ts; docs/CHARACTER_PLAN.md, "Recorded motion").
import type { Figure } from '@stargate/shared';
import { afterEach, describe, expect, it } from 'vitest';
import { RECORDED, driven, pointOf, walkerAt, walked, type Walker } from '../src/lib/character/anim/body.ts';
import { jointAt, momentOf, motionNow, setMotion } from '../src/lib/character/anim/motion.ts';
import { MANNERS, shortBy } from '../src/lib/character/anim/holds.ts';
import { CALM, STYLE, STYLE_DEFAULTS, TRAITS, TRAITS_DEFAULTS, styleAt } from '../src/lib/character/anim/style.ts';
import { groundOf, standAt } from '../src/lib/character/ground.ts';
import { JOGS, STILL, moved, standing, type Input, type Mover } from '../src/lib/character/moves.ts';
import { length, sub, turn, undo } from '../src/lib/character/rig/math.ts';
import { BONE, REFERENCE_JOINTS, sided } from '../src/lib/character/rig/skeleton.ts';
import { motions, people, resetMotions } from './people.ts';

const motion = motions.man;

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
  Object.assign(JOGS, { from: 2.1, above: false });
  RECORDED.on = true;
  resetMotions();
});

describe("the man's own way", () => {
  it('puts his feet down near one another as he walks; longer steps are fewer, at the same speed (style.ts)', () => {
    const walk = () => film([[go(1.5 / 3.8, 0), 4]]).slice(90);
    const all = walk();
    for (const { w } of all) if (w.footings[0]!.down && w.footings[1]!.down) expect(w.pose.at[sided('Foot', 1)]![2] - w.pose.at[sided('Foot', 0)]![2]).toBeLessThan(0.2);
    STYLE.walk.stride = 1.3;
    const long = walk();
    STYLE.walk.stride = STYLE_DEFAULTS.walk.stride;
    expect(long.at(-1)!.w.recorded!.rate).toBeLessThan(0.9 * all.at(-1)!.w.recorded!.rate);
    expect(long.at(-1)!.m.x).toBeCloseTo(all.at(-1)!.m.x, 0);
  });
  it('stays on one stride that goes round as he goes on, walking or jogging, straight or turning gently', () => {
    for (const speed of [1.5, 3.2, 3.8]) {
      const all = film([[go(speed / 3.8, 0), 1.2], ...Array.from({ length: 60 }, (_, i) => [go((Math.cos(i / 60) * speed) / 3.8, (Math.sin(i / 60) * speed) / 3.8), 1 / 60] as [Input, number])]).slice(60);
      const on = new Set(all.map(({ w }) => motion.loop[Math.floor(w.recorded!.at)]));
      expect([...on], String(speed)).toHaveLength(1);
      expect([...on][0]).toBeGreaterThan(0);
    }
  });
  it('sprints otherwise than he jogs: knees higher, hands further up', () => {
    const most = (orders: [Input, number][], b: number) => Math.max(...film(orders).slice(70).map(({ w }) => w.pose.at[b]![1]));
    const [jog, sprint] = [[[go(1, 0), 2]], [[go(1, 0, 'sprint'), 1.8]]] as [Input, number][][];
    expect(most(sprint!, BONE.leftLowerLeg)).toBeGreaterThan(most(jog!, BONE.leftLowerLeg) + 0.05);
    expect(most(sprint!, BONE.leftHand)).toBeGreaterThan(most(jog!, BONE.leftHand) + 0.05);
  });
  it('takes the hand-set balance, sway, elbows and hands (style.ts)', () => {
    const mean = (v: number[]) => v.reduce((a, b) => a + b, 0) / v.length;
    const on = (set: Partial<typeof STYLE.walk>) => {
      Object.assign(STYLE.walk, { balance: 0, sway: 0, tipping: 1, elbowsOut: 0, handsOut: 0 }, set);
      const all = film([[go(0.4, 0), 4]]).slice(90).map(({ w }) => w.pose.at);
      Object.assign(STYLE.walk, STYLE_DEFAULTS.walk);
      // (He goes along x: his left is towards -z.)
      const left = (b: number) => mean(all.map((at) => at[BONE.leftUpperArm]![2] - at[b]![2]));
      const sides = all.map((at) => at[0]![2]);
      return { feet: mean(all.map((at) => (at[BONE.leftFoot]![0] + at[BONE.rightFoot]![0]) / 2 - at[0]![0])), sway: Math.max(...sides) - Math.min(...sides), elbow: left(BONE.leftLowerArm), hand: left(BONE.leftHand) };
    };
    const own = on({});
    expect(on({ balance: 8 }).feet).toBeLessThan(own.feet - 0.04);
    expect(on({ sway: 4 }).sway).toBeGreaterThan(own.sway + 0.03);
    const [elbows, hands] = [on({ elbowsOut: 40 }), on({ handsOut: 40 })];
    expect(elbows.elbow).toBeGreaterThan(own.elbow + 0.01);
    expect(elbows.hand).toBeCloseTo(own.hand, 2);
    expect(hands.hand).toBeGreaterThan(own.hand + 0.02);
    expect(hands.elbow).toBeCloseTo(own.elbow, 2);
  });
  it('swings his forearms at the elbow as much as set, never past straight (style.ts)', () => {
    const swing = (forearm: number) => {
      Object.assign(STYLE.walk, { forearm, elbow: 0, elbowAhead: 0, elbowBehind: 0 });
      const reach = film([[go(0.4, 0), 4]]).slice(90).map(({ w }) => Math.hypot(...([0, 1, 2] as const).map((k) => w.pose.at[BONE.leftHand]![k]! - w.pose.at[BONE.leftUpperArm]![k]!)));
      Object.assign(STYLE.walk, STYLE_DEFAULTS.walk);
      return Math.max(...reach) - Math.min(...reach);
    };
    const [none, own, twice] = [swing(0), swing(1), swing(2)];
    expect(none).toBeLessThan(own / 2);
    expect(twice).toBeGreaterThan(own * 1.5);
  });
  it('goes by the settings saved, steady on flat ground, along one line from a walk to a sprint (style.ts)', () => {
    Object.assign(TRAITS, { energy: 1, stride: 1, lean: 0, width: 1, arms: 0, weight: 0, senses: 1 });
    for (const [gait, speed] of [['walk', 1.5], ['sprint', 6]] as const) for (const [k, v] of Object.entries(STYLE[gait])) expect(styleAt(speed)[k as 'lean'], k).toBeCloseTo(v, 6);
    for (let v = 0; v < 8; v += 0.02) expect(Math.abs(styleAt(v + 0.02).bob - styleAt(v).bob)).toBeLessThan(0.05);
    for (const order of [go(1.5 / 3.8, 0), go(1, 0), go(1, 0, 'sprint')])
      for (const { w } of film([[order, 2.4]], 'man', -9).slice(100)) {
        const { push, veer, climb } = w.recorded!.felt;
        expect(Math.abs(push)).toBeLessThan(1.5);
        expect(Math.abs(veer)).toBeLessThan(1.5);
        expect(climb).toBe(0);
      }
    Object.assign(TRAITS, TRAITS_DEFAULTS);
  });
  it('answers by himself to what he feels, and what he is like changes all that goes with it (style.ts)', () => {
    Object.assign(TRAITS, { energy: 1, stride: 1, lean: 0, width: 1, arms: 0, weight: 0, senses: 1 });
    const flat = styleAt(3.5);
    const [uphill, braking, left] = [styleAt(3.5, { ...CALM, climb: 0.3 }), styleAt(3.5, { ...CALM, push: -8 }), styleAt(3.5, { ...CALM, veer: 8 })];
    expect(uphill.lean).toBeGreaterThan(flat.lean + 4);
    expect(uphill.stride).toBeLessThan(flat.stride);
    expect(braking.balance).toBeLessThan(flat.balance - 4);
    expect(left.bank).toBeGreaterThan(3);
    const tired = { ...CALM, tired: 1 };
    expect(styleAt(1.5, tired).head).toBeLessThan(styleAt(1.5).head - 3);
    expect(styleAt(6, tired)).toEqual(styleAt(6));
    TRAITS.senses = 0;
    expect(styleAt(3.5, { push: 5, veer: 5, climb: 0.4, tired: 1 }).lean).toBeCloseTo(flat.lean, 6);
    TRAITS.stride = 1.15;
    const long = styleAt(3.5);
    expect(long.swing).toBeGreaterThan(flat.swing);
    expect(long.bob).toBeGreaterThan(flat.bob);
    Object.assign(TRAITS, TRAITS_DEFAULTS);
    // (Turning to his left, his head goes over to that side of his hips.)
    const round = (way: 1 | -1) => film([[go(1, 0), 1], ...Array.from({ length: 70 }, (_, i) => [go(Math.cos(i / 30), -way * Math.sin(i / 30)), 1 / 60] as [Input, number])], 'man', -3).slice(90).map(({ w }) => {
      const [head, hips] = [w.pose.at[BONE.head]!, w.pose.at[0]!];
      return turn([0, -Math.sin(w.recorded!.heading / 2), 0, Math.cos(w.recorded!.heading / 2)], sub(head, hips))[0];
    });
    const mean = (v: number[]) => v.reduce((a, b) => a + b, 0) / v.length;
    expect(mean(round(1))).toBeGreaterThan(mean(round(-1)) + 0.04);
  });
  it('lands his feet as he stops, and stands with them under him', () => {
    for (const who of ['man', 'woman'] as const) {
      const { w } = film([[go(1, 0), 1.3], [STILL, 3.5]], who).at(-1)!;
      for (const s of [0, 1] as const) expect(w.pose.at[sided('Foot', s)]![1] / w.model.size).toBeLessThan(0.108);
    }
  });
  it("tips his hips less at each step than the woman's do", () => {
    const walk = (who: Figure) => film([[go(0.4, 0), 4]], who).slice(90).map(({ w }) => w);
    const spread = (v: number[]) => Math.max(...v) - Math.min(...v);
    const hips = (w: Walker) => turn(w.pose.turns[0]!, [1, 0, 0])[1];
    expect(spread(walk('man').map(hips))).toBeLessThan(0.75 * spread(walk('woman').map(hips)));
  });
  it('stands on straight legs, his knees as bent as they are set to be, after a walk too', () => {
    const own = MANNERS.man!.bent;
    for (const [knees, most] of [[2, 6], [20, 24]] as const) {
      MANNERS.man!.bent = shortBy(knees);
      const { pose } = film([[go(0.4, 0), 2], [STILL, 5]]).at(-1)!.w;
      for (const s of [0, 1] as const) {
        const [hip, knee, ankle] = (['UpperLeg', 'LowerLeg', 'Foot'] as const).map((b) => pose.at[sided(b, s)]!);
        const [a, b, c] = [length(sub(knee!, hip!)), length(sub(ankle!, knee!)), length(sub(ankle!, hip!))];
        const bent = 180 - (Math.acos(Math.max(-1, (a * a + b * b - c * c) / (2 * a * b))) * 180) / Math.PI;
        expect(bent).toBeGreaterThan(knees - 1.5);
        expect(bent).toBeLessThan(most);
      }
    }
    MANNERS.man!.bent = own;
    for (const { w } of film([[STILL, 5]]).slice(60)) for (const s of [0, 1] as const) expect(length(sub(w.pose.at[sided('UpperLeg', s)]!, w.pose.at[sided('Foot', s)]!))).toBeGreaterThan(0.853 * w.model.size - MANNERS.man!.bent);
  });
});
describe('the recordings', () => {
  it('take the camera trial from a walk to a jog without a launch into a sprint', () => {
    Object.assign(JOGS, { from: 2.2, above: true });
    const speeds = Array.from({ length: 60 }, (_, i) => 1.5 + (2.3 * Math.min(i, 50)) / 50);
    const all = film([[go(1.5 / 3.8, 0), 1.5], ...speeds.map((v) => [go(v / 3.8, 0), 1 / 60] as [Input, number]), [go(1, 0), 1]]);
    for (const { m, w } of all.slice(90)) {
      const r = w.recorded!;
      expect(motion.launches[Math.floor(r.at)]).toBe(0);
      expect(Math.hypot(r.goes.x, r.goes.z) * w.model.size).toBeLessThan(Math.hypot(m.vx, m.vz) + 0.7);
    }
  });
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
        expect(ahead[1]).toBeLessThan(Math.sin((36 * Math.PI) / 180));
        expect(ahead[1]).toBeGreaterThan(-Math.sin((72 * Math.PI) / 180));
      }
  });

  it('lays his soles along a slope, up, down and across it, and never slides there', () => {
    for (const [x, z] of [[1, 0], [-1, 0], [0, -1]] as const)
      for (const pace of [1.5 / 3.8, 0.75]) {
        const hill = { ...floor, solids: [], earth: (px: number) => px * 0.3 };
        let m: Mover = standing({ x: -4 * x, y: -1.2 * x, z: z ? 7 : 4 }, Math.atan2(x, z));
        let w = walkerAt(m, hill, people.man, 'man');
        const along: number[] = [];
        let slid = 0;
        for (let i = 0; i < 150; i++) {
          const before = w;
          m = moved(driven(m, w), go(x * pace, z * pace), hill, 1 / 60);
          w = walked(w, m, hill, 1 / 60);
          if (i < 50 || !w.recorded) continue;
          for (const side of [0, 1] as const) {
            const [a, b] = [before.footings[side], w.footings[side]];
            if (a?.down && b?.down && a.part === b.part) slid += Math.hypot(b.x - a.x, b.z - a.z);
            const up = turn(w.pose.turns[sided('Foot', side)]!, [0, 1, 0]);
            if (b?.down) along.push((up[0] * -0.3 + up[1]) / Math.hypot(1, 0.3));
          }
        }
        expect(slid).toBeLessThan(0.001);
        // (A foot is flat on the hill, within some 8°, over a good part of its time on it: up it, his heel leaves early.)
        expect(along.filter((v) => v > 0.99).length / along.length, `${x} ${z} ${pace}`).toBeGreaterThan(x > 0 ? 0.2 : 0.4);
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
        expect(Math.hypot(...[0, 1, 2].map((k) => d[k]! - 2 * c[k]! + a[k]!)), `${b} ${i}`).toBeLessThan(0.052);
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
    setMotion(null, 'man');
    expect(motionNow('man')).toBeNull();
    for (const { w } of film([[go(1, 0), 1]])) expect(w.recorded).toBeNull();
  });
});
