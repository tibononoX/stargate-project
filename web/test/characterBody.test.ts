// The characters' bodies in motion (lib/character/anim/, docs/CHARACTER_PLAN.md): their height, their gait, their feet staying
// where they are put, their hands holding what they climb, what swings on them, what they do that is heard.
import { planetEnvironment, type Environment, type Figure } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { actAhead } from '../src/lib/character/acts.ts';
import { actPose } from '../src/lib/character/anim/acts.ts';
import { CALM, driven, pointOf, walkerAt, walked, type Scene, type Walker } from '../src/lib/character/anim/body.ts';
import { BODY, gaitOf, rocker } from '../src/lib/character/anim/feet.ts';
import { GESTURES } from '../src/lib/character/anim/gestures.ts';
import { styleAt } from '../src/lib/character/anim/style.ts';
import { groundFor, groundOf, standAt, surfaceAt, type Ground } from '../src/lib/character/ground.ts';
import { RUN, SPRINT, STILL, WALK, moved, standing, turnTo, type Input, type Mover } from '../src/lib/character/moves.ts';
import { add, length, sub, turn, type V3 } from '../src/lib/character/rig/math.ts';
import { carried } from '../src/lib/character/rig/model.ts';
import { BONE, BONES, PARENTS, sided } from '../src/lib/character/rig/skeleton.ts';
import { buildMount, PLATFORM } from '../src/lib/mount.ts';
import { people } from './people.ts';

const view = { width: 2518, height: 1298 };
const gate = { cx: 1259, top: 78, size: 650 };
const floor = groundOf({ gate, footing: 'floor', view });
const sgc = groundOf({ gate, footing: 'sgc', view });
const ramp = (() => {
  const environment: Environment = { ...planetEnvironment({ seed: 1234, colors: { front: '#8a7a5a', mid: '#7a6a4a', sky: '#87ceeb' } }), mount: 'ramp' };
  return groundOf({ gate, footing: 'ramp', view, edge: buildMount({ seed: 1234, environment, gate, width: 2518, height: 1298 }).puddles.edge });
})();

type Frame = { m: Mover; w: Walker };
/** Every beat (60 a second) of an order given for `seconds`. */
function film(start: Frame, orders: [Input, number][], g: Ground, gravity = 1, scene: Scene = CALM): Frame[] {
  const out: Frame[] = [];
  let { m, w } = start;
  for (const [input, seconds] of orders)
    for (let i = 0; i < Math.round(seconds * 60); i++) {
      m = moved(driven(m, w), input, g, 1 / 60, gravity);
      w = walked(w, m, g, 1 / 60, false, scene);
      out.push({ m, w });
    }
  return out;
}
const from = (g: Ground, m: Mover, who: Figure = 'man'): Frame => ({ m, w: walkerAt(m, g, people[who], who) });
const at = (g: Ground, x: number, z: number, facing = 0, who: Figure = 'man') => from(g, standing(standAt(g, x, z), facing), who);
const go = (x: number, z: number, run = false): Input => ({ ...STILL, x, z, pace: run ? 'run' : 'walk' });
/** The points of a sole that touch the ground, as the model's joints have them: the heel's end, the ball, the toes' tip. */
function sole(w: Walker, side: 0 | 1): V3[] {
  const { model } = w;
  const node = (b: 'Foot' | 'Toes') => model.nodes.findIndex((n) => n.by === sided(b, side));
  const [x, , z] = model.nodes[node('Foot')]!.at;
  const k = model.size;
  return [carried(w.skin, node('Foot'), [x, 0, z - BODY.heel * k]), carried(w.skin, node('Foot'), [x, 0, z + BODY.ball * k]), carried(w.skin, node('Toes'), [x, 0, z + BODY.toe * k])];
}
const lowest = (w: Walker, side: 0 | 1) => sole(w, side).reduce((a, b) => (b[1] < a[1] ? b : a));
const hips = (w: Walker) => w.pose.at[0]!;
const head = (w: Walker) => w.pose.at[BONE.head]!;
const top = (w: Walker) => pointOf(w, BONE.head, [0, 1.8, 0])[1];
/** The pose's bones joined, each as long as the model's. */
function joined(w: Walker) {
  BONES.forEach((_, b) => {
    if (PARENTS[b]! < 0 || b === BONE.upperChest) return;
    const off = length(sub(add(w.pose.at[PARENTS[b]!]!, turn(w.pose.turns[PARENTS[b]!]!, w.model.offsets[b]!)), w.pose.at[b]!));
    expect(off, BONES[b]).toBeLessThan(0.004);
  });
}

describe('their bodies', () => {
  it('stand as tall as they are, their soles on the ground, their bones joined', () => {
    for (const [who, tall] of [['man', 1.8], ['woman', 1.69]] as const) {
      const { w } = at(floor, 0, 4, 0, who);
      expect(top(w)).toBeGreaterThan(tall - 0.035);
      expect(top(w)).toBeLessThanOrEqual(tall + 0.005);
      for (const side of [0, 1] as const) for (const p of sole(w, side)) expect(Math.abs(p[1])).toBeLessThan(0.004);
      joined(w);
      expect(w.skin).toHaveLength(w.model.nodes.length * 12);
    }
  });

  it('step as people do at each speed: 1.4 m/s in 114 steps a minute, both feet down part of the time; none of it running', () => {
    const walk = gaitOf(1.4);
    expect(120 / walk.period).toBeCloseTo(113.7, 0);
    expect(walk.duty).toBeGreaterThan(0.58);
    expect(walk.run).toBe(0);
    const run = gaitOf(5);
    expect(120 / run.period).toBeCloseTo(172, 0);
    expect(run.duty).toBeLessThan(0.3);
    expect(run.run).toBe(1);
    for (let v = 0.1; v < 7; v += 0.1) expect(gaitOf(v).stride / gaitOf(v).period).toBeCloseTo(v, 6);
  });

  it('roll over their soles without sinking in the ground', () => {
    for (let a = -1.3; a < 0.4; a += 0.02) {
      const r = rocker(a);
      const next = rocker(a + 0.001);
      expect(Math.abs(next.up - r.up)).toBeLessThan(0.0006);
      expect(Math.abs(next.ahead - r.ahead)).toBeLessThan(0.0006);
      expect(r.up).toBeGreaterThan(0.07);
    }
    expect(rocker(0)).toEqual({ ahead: 0, up: BODY.ankle, bend: 0 });
  });

  for (const [name, pace, speed] of [['walking', 'walk', WALK], ['running', 'run', RUN], ['sprinting', 'sprint', SPRINT]] as const)
    for (const who of ['man', 'woman'] as const)
      it(`keep a foot where it was put while ${name} (the ${who}), and neither over nor under the ground`, () => {
        const frames = film(at(floor, pace === 'walk' ? -5 : -7, 4, Math.PI / 2, who), [[{ ...go(1, 0), pace }, pace === 'walk' ? 5 : 2.2]], floor).slice(60);
        let [slid, off, touched] = [0, 0, 0];
        for (let i = 1; i < frames.length; i++)
          for (const side of [0, 1] as const) {
            const [a, b] = [frames[i - 1]!.w, frames[i]!.w];
            expect(lowest(b, side)[1]).toBeGreaterThan(-0.02);
            if (!a.feet[side].planted || !b.feet[side].planted) continue;
            touched++;
            slid = Math.max(slid, Math.hypot(a.feet[side].on.x - b.feet[side].on.x, a.feet[side].on.z - b.feet[side].on.z));
            off = Math.max(off, Math.abs(lowest(b, side)[1]));
          }
        expect(touched).toBeGreaterThan(18);
        expect(slid).toBeLessThan(0.004);
        expect(off).toBeLessThan(0.03);
        expect(Math.hypot(frames.at(-1)!.m.vx, frames.at(-1)!.m.vz)).toBeCloseTo(speed, 2);
      });

  it('swing each arm with the other side\'s leg, their shoulders against their hips', () => {
    const frames = film(at(floor, -5, 4, Math.PI / 2), [[go(1, 0), 4]], floor).slice(120);
    let together = 0;
    for (const { w, m } of frames) {
      const ahead = (b: number) => w.pose.at[b]![0] - m.x;
      const arms = ahead(BONE.leftHand) - ahead(BONE.rightHand);
      const legs = ahead(BONE.leftFoot) - ahead(BONE.rightFoot);
      if (Math.abs(legs) > 0.3) together += Math.sign(arms) === Math.sign(legs) ? 1 : -1;
    }
    expect(together).toBeLessThan(-50);
  });

  it('move smoothly: no part of them jumps, whatever they are asked', () => {
    const orders: [Input, number][] = [[go(1, 0), 1.3], [go(1, 0, true), 1], [{ ...go(1, 0), pace: 'sprint' }, 0.7], [{ ...go(-1, 0), pace: 'sprint' }, 1], [go(1, 0, true), 0.7], [go(-1, 0, true), 1.2], [go(0, 1), 0.7], [STILL, 0.8], [go(0, -1), 0.4], [go(-0.7, 0.7, true), 0.9], [go(1, 0), 0.6], [go(0.2, 0), 1], [STILL, 1], [STILL, 30]];
    const frames = film(at(floor, -3, 4), orders, floor);
    let worst = 0;
    // (The owner's own style, style.ts: arms that swing wider go faster.)
    const swings = Math.max(1, styleAt(1.5).swing, styleAt(3.6).swing);
    for (let i = 1; i < frames.length; i++) {
      const speed = Math.hypot(frames[i]!.m.vx, frames[i]!.m.vz);
      const before = frames[Math.max(0, i - 3)]!.m;
      const fast = Math.max(speed, Math.hypot(before.vx, before.vz));
      const round = Math.abs(turnTo(frames[i - 1]!.m.facing, frames[i]!.m.facing));
      const went = (b: number) => length(sub(frames[i - 1]!.w.pose.at[b]!, frames[i]!.w.pose.at[b]!));
      // A swinging foot goes at most some three and a half times as fast as he does (or did 0.05 s ago, braking hard to turn back), and swings round with him.
      for (const b of [BONE.leftFoot, BONE.rightFoot]) worst = Math.max(worst, went(b) - round * 0.5 - (3.6 * Math.max(fast, 1.4)) / 60);
      expect(went(BONE.head)).toBeLessThan(0.03 + (1.6 * Math.max(fast, 1)) / 60 + round * 0.12);
      for (const b of [BONE.leftHand, BONE.rightHand]) expect(went(b), `hand ${i} ${frames[i]!.w.gesture?.name} ${frames[i]!.w.gesture?.t} ${speed}`).toBeLessThan((0.045 + (3 * Math.max(fast, 1.2)) / 60 + round * 0.6) * swings);
    }
    expect(worst).toBeLessThan(0.04);
  });

  it("put each foot whole on a tread up and down the platform's steps", () => {
    for (const run of [false, true]) {
      const frames = film(at(ramp, 0, 4.6, Math.PI), [[go(0, -1, run), run ? 2.5 : 4.5], [go(0, 1, run), run ? 2.5 : 5]], ramp);
      const heights = new Set<number>();
      for (const [i, { w }] of frames.entries())
        for (const side of [0, 1] as const) {
          const f = w.feet[side];
          // (As it comes down: later it may turn on its ball.)
          if (!f.planted || frames[i - 1]?.w.feet[side].planted) continue;
          const middle = f.on.z + Math.cos(f.heading) * 0.08;
          if (middle < PLATFORM.landing + 0.02 || middle > PLATFORM.landing + 5 * PLATFORM.tread - 0.02) continue;
          heights.add(Math.round(f.on.y * 100));
          expect(f.on.y).toBeCloseTo(surfaceAt(ramp, f.on.x, middle), 2);
          expect(lowest(w, side)[1] - f.on.y).toBeGreaterThan(-0.03);
          // (Going down, his leg may stretch to it for a beat or two more; running, three.)
          expect(lowest(w, side)[1] - f.on.y).toBeLessThan(run ? 0.17 : 0.13);
        }
      expect(heights.size).toBeGreaterThan(1);
      // Their hips ride up and down with them, without a jolt.
      for (let i = 1; i < frames.length; i++) expect(Math.abs(hips(frames[i - 1]!.w)[1] - hips(frames[i]!.w)[1])).toBeLessThan(run ? 0.07 : 0.05);
      expect(frames.some((f) => f.m.y > PLATFORM.height - 0.001)).toBe(true);
    }
  });

  it("lay their soles along the SGC's ramp, and keep their feet on what they stand on, at its very edge", () => {
    for (const facing of [0, Math.PI, 2]) {
      const { w } = film(at(sgc, 0.3, 3, facing), [[STILL, 1.5]], sgc).at(-1)!;
      for (const side of [0, 1] as const) for (const p of sole(w, side)) expect(Math.abs(p[1] - surfaceAt(sgc, 0, p[2]))).toBeLessThan(0.008);
    }
    const rail = film(at(sgc, 0.4, 3, 0), [[go(1, 0, true), 1], [STILL, 1]], sgc);
    const face = film(at(ramp, 3, 1.2, 0), [[go(0, 1), 0.2], [STILL, 1.2]], ramp);
    for (const frames of [rail, face])
      for (const { m, w } of frames) {
        expect(m.grounded).toBe(true);
        expect(hips(w)[1] - m.y).toBeGreaterThan(0.8);
        for (const side of [0, 1] as const) if (w.feet[side].planted) expect(w.feet[side].on.y).toBeGreaterThan(m.y - 0.3);
      }
  });

  it('take a drop in their knees, a hard one with their back and hands too', () => {
    const drop = (high: number) => {
      const start = standing({ x: 0, y: high, z: 4 });
      const frames = film(from(floor, { ...start, grounded: false, off: 1 }), [[STILL, 3]], floor);
      const land = frames.findIndex((f, i) => i > 0 && f.m.grounded && !frames[i - 1]!.m.grounded);
      return { low: Math.min(...frames.slice(land, land + 25).map((f) => hips(f.w)[1])), end: hips(frames.at(-1)!.w)[1], hard: Math.max(...frames.map((f) => f.w.hard)) };
    };
    const [small, big] = [drop(1), drop(3.5)];
    expect(small.low).toBeLessThan(0.89);
    expect(small.end).toBeGreaterThan(0.94);
    expect(big.low).toBeLessThan(small.low - 0.05);
    expect(big.hard).toBeGreaterThan(small.hard + 0.3);
  });

  it("crouch: their head down to their chest's height, their soles still on the ground; they walk like that too", () => {
    const down = film(at(floor, 0, 4), [[{ ...STILL, crouch: true }, 1.4]], floor).at(-1)!;
    expect(top(down.w)).toBeGreaterThan(1.05);
    expect(top(down.w)).toBeLessThan(1.42);
    for (const side of [0, 1] as const) for (const p of sole(down.w, side)) expect(Math.abs(p[1])).toBeLessThan(0.006);
    const frames = film(at(floor, -3, 4, Math.PI / 2), [[{ ...go(1, 0), crouch: true }, 4], [STILL, 1.4]], floor);
    for (const { w } of frames) for (const side of [0, 1] as const) expect(lowest(w, side)[1]).toBeGreaterThan(-0.02);
    expect(Math.max(...frames.slice(60, 230).map((f) => top(f.w)))).toBeLessThan(1.5);
    expect(top(frames.at(-1)!.w)).toBeGreaterThan(1.76);
  });

  it('leap with their legs apart when they run, and no part of them jumps on the way', () => {
    for (const [x, input] of [[0, STILL], [-5, go(1, 0)], [-7, go(1, 0, true)]] as const) {
      const frames = film(at(floor, x, 4, Math.PI / 2), [[input, 0.8], [{ ...input, jump: true }, 0.5], [input, 1.2]], floor);
      const air = frames.filter((f) => !f.m.grounded);
      expect(air.length).toBeGreaterThan(40);
      const widest = Math.max(...air.map((f) => Math.abs(f.w.feet[0].x - f.w.feet[1].x)));
      if (input.x > 0 && input.pace === 'run') expect(widest).toBeGreaterThan(0.6);
      if (input === STILL) expect(widest).toBeLessThan(0.32);
      for (let i = 1; i < frames.length; i++) {
        const [a, b] = [frames[i - 1]!, frames[i]!];
        for (const side of [0, 1] as const) expect(lowest(b.w, side)[1]).toBeGreaterThan(-0.025);
        const v = Math.max(...[a, b].map((f) => Math.hypot(f.m.vx, f.m.vy, f.m.vz)));
        expect(length(sub(head(a.w), head(b.w)))).toBeLessThan(0.056 + (1.5 * Math.max(v, 1)) / 60);
      }
      expect(frames.at(-1)!.m.grounded).toBe(true);
    }
  });

  it('meet the same ground whatever their size, in lengths of their own', () => {
    const { size } = people.woman;
    expect(size).toBeCloseTo(1.69 / 1.8, 2);
    for (const g of [ramp, sgc]) {
      const hers = groundFor(g, size);
      expect(groundFor(g, size)).toBe(hers);
      expect(groundFor(g, 1)).toBe(g);
      for (const [x, z] of [[0, 0.5], [0, 2.2], [1, 3.1], [3.4, 1], [-2.9, 5]] as const) expect(surfaceAt(hers, x / size, z / size) * size).toBeCloseTo(surfaceAt(g, x, z), 6);
    }
  });
});

describe('what they do standing', () => {
  it('shift their weight and find something to do with their hands, then come back to rest; nothing with reduced motion', () => {
    const frames = film(at(floor, 0, 4), [[STILL, 90]], floor);
    expect(new Set(frames.map((f) => f.w.gesture?.name)).size).toBeGreaterThan(2);
    expect(frames.some((f) => f.w.follows.on.v > 0.9) && frames.some((f) => f.w.follows.on.v < -0.9)).toBe(true);
    // (At rest most of the time: drawn now and then, not at each beat.)
    expect(frames.filter((f) => f.w.atRest).length).toBeGreaterThan(frames.length * 0.2);
    for (const { w } of frames) for (const side of [0, 1] as const) expect(lowest(w, side)[1]).toBeGreaterThan(-0.02);
    let { m, w } = at(floor, 0, 4);
    const still = new Set<string>();
    for (let i = 0; i < 900; i++) {
      m = moved(m, STILL, floor, 1 / 60);
      w = walked(w, m, floor, 1 / 60, true);
      still.add(head(w).map((v) => v.toFixed(4)).join());
    }
    // (His legs straighten at first, by tenths of a millimetre.)
    expect(still.size).toBeLessThan(10);
  });

  it('touch what each gesture is about, on him and on her', () => {
    for (const who of ['man', 'woman'] as const)
      for (const [name, g] of Object.entries(GESTURES)) {
        const start = at(floor, 0, 4, 0, who);
        const w = { ...start.w, gesture: { name: name as keyof typeof GESTURES, t: 0 }, shift: 99 };
        const end = film({ ...start, w }, [[STILL, g.into + 0.25]], floor).at(-1)!.w;
        g.hands.forEach((h, side) => {
          if (!h) return;
          const hand = end.pose.at[sided('Fingers', side as 0 | 1)]!;
          expect(length(sub(hand, pointOf(end, BONE[h.on], h.at))), `${who} ${name} ${side}`).toBeLessThan(0.05);
        });
        joined(end);
      }
  });

  it('raise an arm against blown sand and the gate\'s burst, hug themselves in the cold, look at what there is to see', () => {
    const storm = film(at(floor, 0, 4), [[STILL, 2]], floor, 1, { ...CALM, wind: { x: 0, z: -24 }, beaten: 1 }).at(-1)!.w;
    expect(storm.follows.shield.v).toBeGreaterThan(0.9);
    expect(film(at(floor, 0, 4, Math.PI), [[STILL, 2]], floor, 1, { ...CALM, wind: { x: 0, z: -24 }, beaten: 1 }).at(-1)!.w.follows.shield.v).toBeLessThan(0.05);
    expect(film(at(floor, 0, 4), [[STILL, 0.5]], floor, 1, { ...CALM, burst: 0.3 }).at(-1)!.w.follows.shield.v).toBeGreaterThan(0.8);
    expect(film(at(floor, 0, 4), [[STILL, 4]], floor, 1, { ...CALM, celsius: -30 }).at(-1)!.w.follows.chill.v).toBeGreaterThan(0.8);
    const left = film(at(floor, 0, 4), [[STILL, 1.5]], floor, 1, { ...CALM, look: [3, 1.6, 6] }).at(-1)!.w;
    expect(left.follows.left.v).toBeGreaterThan(0.5);
  });

  it('breathe harder the more they ran', () => {
    const ran = film(at(floor, -14, 4, Math.PI / 2), [[{ ...go(1, 0), pace: 'sprint' }, 4], [{ ...go(-1, 0), pace: 'sprint' }, 4]], floor);
    expect(ran.at(-1)!.w.tired).toBeGreaterThan(0.35);
    expect(film(ran.at(-1)!, [[STILL, 12]], floor).at(-1)!.w.tired).toBeLessThan(0.1);
  });
});

describe('what swings on them', () => {
  it('her hair streams as she runs and comes to rest, never thrown about by a slow screen; their packs stay on their backs', () => {
    const hair = (w: Walker) => {
      const i = [...w.model.nodes.keys()].filter((n) => w.model.nodes[n]!.extra && 'spring' in w.model.nodes[n]!.extra!).findIndex((n) => w.model.nodes[n]!.name === 'hair1' || n < 0);
      return w.swings!.ends[i]!;
    };
    const start = at(floor, -7, 4, Math.PI / 2, 'woman');
    const frames = film(start, [[go(1, 0, true), 2], [STILL, 4]], floor);
    const behind = (f: Frame) => head(f.w)[0] - hair(f.w).at[0];
    expect(frames.slice(70, 110).reduce((s, f) => s + behind(f), 0) / 40).toBeGreaterThan(behind(start) + 0.005);
    let { m, w } = start;
    for (let i = 0; i < 20; i++) {
      m = moved(m, go(1, 0, i < 10), floor, 0.1);
      w = walked(w, m, floor, 0.1);
      for (const e of w.swings!.ends) {
        expect([...e.at, ...e.v].every(Number.isFinite)).toBe(true);
        expect(length(sub(e.at, hips(w)))).toBeLessThan(1.4);
      }
    }
  });
});

describe('what they climb', () => {
  const up = (who: Figure, g: Ground, x: number, z: number, way: number, seconds = 3.5) => {
    const start = from(g, standing({ x, y: surfaceAt(g, x, z), z }, way), who);
    const to = go(Math.sin(way), Math.cos(way));
    return film(start, [[{ ...to, jump: true }, seconds]], g);
  };
  it('hold on where they climb: each hand on the edge or the bar, each foot never in the ground, nothing torn apart', () => {
    for (const who of ['man', 'woman'] as const)
      for (const [g, x, z, way, kind] of [[ramp, 3, 2.1, Math.PI, 'mantle'], [sgc, -1.95, 3, Math.PI / 2, 'over'], [sgc, -1.95, 1, Math.PI / 2, 'over'], [sgc, -1.95, 5.6, Math.PI / 2, 'over'], [sgc, 0.9, 3, Math.PI / 2, 'vault']] as const) {
        const frames = up(who, g, x, z, way);
        const acting = frames.filter((f) => f.m.act);
        expect(acting[0]!.m.act!.kind).toBe(kind);
        let held = 0;
        for (const { m, w } of acting) {
          joined(w);
          const p = actPose(m.act!, w.model.size);
          p.hold.grips.forEach((grip, side) => {
            if (!grip || grip.share < 0.99 || w.before) return;
            held++;
            expect(length(sub(w.pose.at[sided('Fingers', side as 0 | 1)]!, grip.at)), `${who} ${kind} ${side} ${(m.act!.t / m.act!.long).toFixed(2)}`).toBeLessThan(0.035);
          });
          for (const side of [0, 1] as const) expect(lowest(w, side)[1]).toBeGreaterThan(m.act!.kind === 'vault' ? -0.1 : -0.05);
        }
        // (One hand, and not for long, over what he vaults.)
        expect(held).toBeGreaterThan(kind === 'vault' ? 4 : 30);
        // From beat to beat, no jump.
        for (let i = 1; i < frames.length; i++) for (const b of [BONE.hips, BONE.head]) expect(length(sub(frames[i - 1]!.w.pose.at[b]!, frames[i]!.w.pose.at[b]!)), `${who} ${kind} ${i}`).toBeLessThan(0.14);
      }
  });

  it('say what is heard: hands taking hold once each, boots, an effort', () => {
    const did = up('man', sgc, -1.95, 3, Math.PI / 2).flatMap((f) => f.w.did.map((d) => d.kind));
    expect(did.filter((d) => d === 'grab').length).toBeGreaterThanOrEqual(2);
    expect(did.filter((d) => d === 'grab').length).toBeLessThanOrEqual(4);
    expect(did.filter((d) => d === 'effort')).toHaveLength(1);
    expect(did).toContain('step');
    const walk = film(at(floor, -5, 4, Math.PI / 2), [[go(1, 0), 4]], floor).flatMap((f) => f.w.did);
    const steps = walk.filter((d) => d.kind === 'step' && d.part === 'heel');
    // Each heel followed by its sole.
    const soles = walk.filter((d) => d.kind === 'step' && d.part === 'ball');
    expect(Math.abs(soles.length - steps.length)).toBeLessThanOrEqual(1);
    expect(soles.slice(0, 5).every((d, i) => d.side === steps[i]!.side)).toBe(true);
    // Told of before his first step, once; a landing alone, its gear and clothes heard with it.
    expect(walk[0]).toMatchObject({ kind: 'cloth', force: 0.15 });
    expect(walk.filter((d) => d.kind === 'cloth' && d.force === 0.15)).toHaveLength(1);
    const jump = film(at(floor, 0, 4, 0), [[{ ...STILL, jump: true }, 0.3], [STILL, 1.2]], floor);
    const landing = jump.find((f) => f.w.did.some((d) => d.kind === 'land'))!;
    expect(landing.w.did.some((d) => d.kind === 'gear' || d.kind === 'cloth')).toBe(false);
    expect(steps.length).toBeGreaterThanOrEqual(6);
    expect(steps.every((d, i) => i === 0 || d.side !== steps[i - 1]!.side)).toBe(true);
    const run = film(at(floor, -7, 4, Math.PI / 2), [[go(1, 0, true), 2]], floor).flatMap((f) => f.w.did).filter((d) => d.kind === 'step');
    // A run's strike (no heel before it) is never as soft as a walk's sole, even as he sets off.
    const strikes = run.filter((d, i) => d.part === 'ball' && !(run[i - 1]?.part === 'heel' && run[i - 1]!.side === d.side));
    expect(strikes.length).toBeGreaterThan(2);
    expect(strikes.every((d) => d.force >= 0.45)).toBe(true);
    expect(run.at(-1)!.force).toBeGreaterThan(steps.at(-1)!.force + 0.2);
    expect([steps.at(-1)!.part, run.at(-1)!.part]).toEqual(['heel', 'ball']);
  });

  it('find the edge whichever way they come', () => {
    expect(actAhead(sgc, { x: -1.95, y: 0, z: 3 }, { x: 1, z: 0 })?.kind).toBe('over');
    expect(actAhead(sgc, { x: -1.95, y: 0, z: 3 }, { x: -1, z: 0 })).toBeNull();
  });
});
