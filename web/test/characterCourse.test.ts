// The character's test planet (src/tuner/character/course.ts, docs/CHARACTER_PLAN.md): everything in it can be done, and no part of
// him or her jumps whatever keys are mashed, there and on the game's own grounds.
import { planetEnvironment, type Environment, type Figure } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CALM, driven, walkerAt, walked } from '../src/lib/character/anim/body.ts';
import { DUCK, RADIUS, TALL, ceilingAt, groundOf, inWay, onScreen, sidesAt, standAt, surfaceAt, type Ground } from '../src/lib/character/ground.ts';
import { STILL, moved, standing, type Input, type Mover } from '../src/lib/character/moves.ts';
import { length, sub } from '../src/lib/character/rig/math.ts';
import { BONE } from '../src/lib/character/rig/skeleton.ts';
import { buildMount } from '../src/lib/mount.ts';
import { COURSE, DECK, ROOF, courseProps, farGate } from '../src/tuner/character/course.ts';
import { people } from './people.ts';

const view = { width: 2518, height: 1298 };
const gate = { cx: 1259, top: 78, size: 650 };
const environment: Environment = { ...planetEnvironment({ seed: 1234, colors: { front: '#8a7a5a', mid: '#7a6a4a', sky: '#87ceeb' } }), mount: 'ramp' };
const edgeOf = (at: typeof gate) => buildMount({ seed: 1234, environment, gate: at, width: 2518, height: 1298 }).puddles.edge;
const far = farGate(2518, 1298);
const land: [number, number][] = [[0, 420], [2518, 420]];
const course = groundOf({ gate: far, footing: 'ramp', view, edge: edgeOf(far), land, props: courseProps });
const ramp = groundOf({ gate, footing: 'ramp', view, edge: edgeOf(gate) });
const sgc = groundOf({ gate, footing: 'sgc', view });

const go = (x: number, z: number, more: Partial<Input> = {}): Input => ({ ...STILL, x, z, pace: 'walk', ...more });
/** Every beat of some orders, from a place. */
function play(g: Ground, from: { x: number; z: number; facing?: number }, orders: [Input, number][]): Mover[] {
  let m = standing({ x: from.x, y: surfaceAt(g, from.x, from.z), z: from.z }, from.facing ?? 0);
  const out: Mover[] = [];
  for (const [input, seconds] of orders) for (let i = 0; i < Math.round(seconds * 60); i++) out.push((m = moved(m, input, g, 1 / 60)));
  return out;
}
const acts = (ms: Mover[]) => [...new Set(ms.flatMap((m) => (m.act ? [m.act.kind] : [])))];

describe('the test planet', () => {
  it("shows all its obstacles in its page's view, with room to stand in front of each and beside it", () => {
    const small = groundOf({ gate: farGate(1580, 950), footing: 'ramp', view: { width: 1580, height: 950 }, props: courseProps });
    for (const o of COURSE) {
      const [left, right] = sidesAt(small, o.z1 + RADIUS);
      expect(Math.min(o.x0 - left, right - o.x1), JSON.stringify(o)).toBeGreaterThan(RADIUS + 0.02);
    }
    for (const o of COURSE) expect(onScreen(small, { x: o.x0, y: surfaceAt(small, o.x0, o.z1 + 0.4, 0.3), z: o.z1 + 0.4 })).toBe(true);
  });

  it('is climbed at every height: 0.6, 1.15, 1.75 and 2.3 m, from the front', () => {
    for (const [x, top] of [[5.2, 0.6], [6.35, 1.15], [7.45, 1.75], [8.55, 2.3]] as const) {
      // (A slope leads up to the first.)
      const ms = play(course, { x, z: x < 5.5 ? 4.2 : 2.5, facing: Math.PI }, [[go(0, -1, { jump: x > 5.5 }), 2.8]]);
      expect(acts(ms)).toEqual(x < 5.5 ? [] : ['mantle']);
      expect(Math.max(...ms.filter((m) => m.grounded).map((m) => m.y))).toBeCloseTo(top, 2);
    }
  });

  it('has a low roof and a bar he only passes crouched, and stays crouched under', () => {
    const z = 6;
    for (const [from, past] of [[ROOF.x0 - 0.8, ROOF.x1 + 0.3], [-2.75, -1.7]] as const) {
      const upright = play(course, { x: from, z, facing: Math.PI / 2 }, [[go(1, 0), 4]]);
      expect(upright.at(-1)!.x).toBeLessThan(past - 0.5);
      const under = play(course, { x: from, z, facing: Math.PI / 2 }, [[go(1, 0, { crouch: true }), 5]]);
      expect(under.at(-1)!.x).toBeGreaterThan(past);
    }
    // Let go of the key under the roof, he stays down, can't jump, and gets up once out.
    const ms = play(course, { x: ROOF.x0 - 0.8, z, facing: Math.PI / 2 }, [[go(1, 0, { crouch: true }), 2], [STILL, 0.5], [{ ...STILL, jump: true }, 0.5], [go(-1, 0), 4]]);
    const still = ms[149]!;
    expect(ceilingAt(course, still.x, still.z, still.y)).toBeCloseTo(ROOF.low, 6);
    expect(ms.slice(119, 180).every((m) => m.crouched && m.grounded)).toBe(true);
    expect(ms.at(-1)!.crouched).toBe(false);
    expect([DUCK < ROOF.low, ROOF.low < TALL]).toEqual([true, true]);
  });

  it('has a low hurdle he jumps and a higher one he vaults', () => {
    const over = (x: number) => play(course, { x: x - 0.6, z: 6, facing: Math.PI / 2 }, [[go(1, 0, { jump: true, pace: 'run' }), 0.3], [go(1, 0), 0.6]]);
    const [low, high] = [over(0.9), over(1.8)];
    expect([acts(low), acts(high)]).toEqual([[], ['vault']]);
    expect(low.at(-1)!.x).toBeGreaterThan(1 + RADIUS);
    expect(high.at(-1)!.x).toBeGreaterThan(1.9);
  });

  it('has kerbs, a slope and steps he walks up, and a beam he walks along', () => {
    const steps = play(course, { x: 2.1, z: 6, facing: Math.PI / 2 }, [[go(1, 0), 2]]);
    expect(steps.every((m) => m.grounded)).toBe(true);
    expect(Math.max(...steps.map((m) => m.y))).toBeCloseTo(DECK.top, 6);
    const beam = play(course, { x: -8.3, z: 3.05, facing: Math.PI / 2 }, [[go(1, 0), 1.6]]);
    expect(beam.filter((m) => !m.grounded || Math.abs(m.y - 0.5) > 1e-6).slice(0, 2)).toEqual([]);
  });

  it('turns him to what he climbs first', () => {
    const ms = play(course, { x: 6.35, z: 2.45, facing: 0 }, [[go(0, -1, { jump: true }), 1]]);
    const first = ms.findIndex((m) => m.act);
    expect(first).toBeGreaterThan(2);
    expect(Math.abs(Math.abs(ms[first]!.facing) - Math.PI)).toBeLessThan(1.2);
  });
});

/** A player who mashes the keys: the same for the same seed. */
function mashed(seed: number) {
  const roll = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296);
  let input: Input = STILL;
  let left = 0;
  return () => {
    if (--left <= 0) {
      const way = Math.floor(roll() * 8) * (Math.PI / 4);
      const still = roll() < 0.15;
      input = { ...STILL, x: still ? 0 : Math.sin(way), z: still ? 0 : Math.cos(way), pace: (['walk', 'run', 'run', 'sprint'] as const)[Math.floor(roll() * 4)]!, jump: roll() < 0.3, crouch: roll() < 0.12 };
      left = 3 + Math.floor(roll() * roll() * 80);
    }
    return input;
  };
}

describe('whatever keys are mashed', () => {
  for (const [name, g] of [['the test planet', course], ["a planet's platform", ramp], ["Earth's ramp", sgc]] as const)
    for (const who of ['man', 'woman'] as Figure[])
      it(`no part of the ${who} jumps, and nobody goes through anything, on ${name}`, () => {
        const next = mashed(who === 'man' ? 11 : 12);
        let m = standing(standAt(g, 1, 4.5));
        let w = walkerAt(m, g, people[who], who);
        const worst = { him: 0, hips: 0, head: 0, hands: 0, feet: 0 };
        let wrong: string | undefined;
        for (let i = 0; i < 60 * 60; i++) {
          const [was, before] = [m, w];
          m = moved(driven(m, w), next(), g, 1 / 60);
          w = walked(w, m, g, 1 / 60, false, CALM);
          // (Each beat's checks as plain tests, the first to fail kept and shown: an expect each beat was most of the time.)
          if (!w.skin.every(Number.isFinite)) wrong ??= `${i}: a number of the skin not finite`;
          // (A metre a second is 1.7 cm a beat.)
          worst.him = Math.max(worst.him, Math.hypot(m.x - was.x, m.z - was.z));
          const went = (b: number) => length(sub(w.pose.at[b]!, before.pose.at[b]!));
          worst.hips = Math.max(worst.hips, went(BONE.hips));
          worst.head = Math.max(worst.head, went(BONE.head));
          worst.hands = Math.max(worst.hands, went(BONE.leftHand), went(BONE.rightHand));
          worst.feet = Math.max(worst.feet, went(BONE.leftFoot), went(BONE.rightFoot));
          if (!m.act && m.grounded && was.grounded) for (const s of g.blocks) if (m.x > s.x0 + 0.05 && m.x < s.x1 - 0.05 && m.z > s.z0 + 0.05 && m.z < s.z1 - 0.05 && inWay(s, m.z, m.y, m.crouched ? DUCK : TALL)) wrong ??= `${i}: in ${JSON.stringify(s)}`;
          // (Along the screen's very edge, the ground is not quite level: a millimetre.)
          if (m.grounded && !onScreen(g, { ...m, y: m.y + 0.001 })) wrong ??= `${i}: off the screen`;
        }
        expect(wrong).toBeUndefined();
        // (Pushed clear of something as he sprints, or pulled up onto it: his place, not his body, which the rest is about.)
        expect(worst.him).toBeLessThan(0.15);
        expect(worst.hips).toBeLessThan(0.19);
        expect(worst.head).toBeLessThan(0.21);
        expect(worst.hands).toBeLessThan(0.36);
        expect(worst.feet).toBeLessThan(0.5);
      }, 60_000);
});
