// The experimental character's body (docs/CHARACTER_PLAN.md): his height, his gait, his feet staying where they are put.
import { planetEnvironment, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { BODY, BONES, HEAD, JOINTS, carried, gaitOf, legBones, rocker, walkerAt, walked, type Walker } from '../src/lib/character/body.ts';
import { groundOf, standAt, surfaceAt, type Ground } from '../src/lib/character/ground.ts';
import { RUN, STILL, WALK, moved, standing, type Input, type Mover } from '../src/lib/character/moves.ts';
import { buildMount, PLATFORM } from '../src/lib/mount.ts';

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
function film(start: Frame, orders: [Input, number][], g: Ground, gravity = 1): Frame[] {
  const out: Frame[] = [];
  let { m, w } = start;
  for (const [input, seconds] of orders)
    for (let i = 0; i < Math.round(seconds * 60); i++) {
      m = moved(m, input, g, 1 / 60, gravity);
      w = walked(w, m, g, 1 / 60);
      out.push({ m, w });
    }
  return out;
}
const at = (g: Ground, x: number, z: number, facing = 0): Frame => {
  const m = standing(standAt(g, x, z), facing);
  return { m, w: walkerAt(m, g) };
};
/** The points of a sole that touch the ground: the heel's end, the ball, the toes' tip; where they are. */
function sole(w: Walker, side: 0 | 1) {
  const s = side ? -1 : 1;
  const b = legBones(side);
  const x = s * BODY.hip;
  return [carried(w.bones, b.foot, [x, 0, -BODY.heel]), carried(w.bones, b.foot, [x, 0, BODY.ball]), carried(w.bones, b.toes, [x, 0, BODY.toe])];
}
const lowest = (w: Walker, side: 0 | 1) => sole(w, side).reduce((a, b) => (b[1] < a[1] ? b : a));
const go = (x: number, z: number, run = false): Input => ({ x, z, run });

describe('his body', () => {
  it('stands 1.80 m tall, his soles on the ground, his bones joined', () => {
    const { w } = at(floor, 0, 4);
    expect(carried(w.bones, HEAD, [0, BODY.height, 0])[1]).toBeGreaterThan(1.78);
    expect(carried(w.bones, HEAD, [0, BODY.height, 0])[1]).toBeLessThanOrEqual(1.8);
    for (const side of [0, 1] as const) {
      for (const p of sole(w, side)) expect(Math.abs(p[1])).toBeLessThan(0.002);
      const b = legBones(side);
      const j = (p: readonly [number, number, number]): [number, number, number] => [side ? -p[0] : p[0], p[1], p[2]];
      for (const [a, c, p] of [[b.thigh, b.shin, JOINTS.knee], [b.shin, b.foot, JOINTS.ankle], [b.foot, b.toes, JOINTS.ball]] as const) {
        const [u, v] = [carried(w.bones, a, j(p)), carried(w.bones, c, j(p))];
        expect(Math.hypot(u[0] - v[0], u[1] - v[1], u[2] - v[2])).toBeLessThan(0.004);
      }
    }
    expect(w.bones).toHaveLength(BONES * 12);
  });

  it('steps as people do at each speed: 1.4 m/s in 114 steps a minute, both feet down part of the time; none of it running', () => {
    const walk = gaitOf(1.4);
    expect(120 / walk.period).toBeCloseTo(113.7, 0);
    expect(walk.duty).toBeGreaterThan(0.58);
    expect(walk.run).toBe(0);
    const run = gaitOf(RUN);
    expect(120 / run.period).toBeCloseTo(172, 0);
    expect(run.duty).toBeLessThan(0.3);
    expect(run.run).toBe(1);
    for (let v = 0.1; v < 6; v += 0.1) expect(gaitOf(v).stride / gaitOf(v).period).toBeCloseTo(v, 6);
  });

  it('rolls over his sole without sinking in the ground', () => {
    for (let a = -1.3; a < 0.4; a += 0.02) {
      const r = rocker(a);
      const next = rocker(a + 0.001);
      expect(Math.abs(next.up - r.up)).toBeLessThan(0.0006);
      expect(Math.abs(next.ahead - r.ahead)).toBeLessThan(0.0006);
      expect(r.up).toBeGreaterThan(0.07);
    }
    expect(rocker(0)).toEqual({ ahead: 0, up: BODY.ankle, bend: 0 });
  });

  for (const [name, run, speed] of [['walking', false, WALK], ['running', true, RUN]] as const)
    it(`keeps a foot where it was put while ${name}, and neither over nor under the ground`, () => {
      const frames = film(at(floor, run ? -7 : -5, 4, Math.PI / 2), [[go(1, 0, run), run ? 2.6 : 5]], floor).slice(60);
      let slid = 0;
      let off = 0;
      let touched = 0;
      for (let i = 1; i < frames.length; i++)
        for (const side of [0, 1] as const) {
          const [a, b] = [frames[i - 1]!.w, frames[i]!.w];
          expect(lowest(b, side)[1]).toBeGreaterThan(-0.012);
          if (!a.feet[side].planted || !b.feet[side].planted) continue;
          touched++;
          slid = Math.max(slid, Math.hypot(a.feet[side].px - b.feet[side].px, a.feet[side].pz - b.feet[side].pz));
          off = Math.max(off, Math.abs(lowest(b, side)[1]));
        }
      expect(touched).toBeGreaterThan(30);
      expect(slid).toBeLessThan(0.004);
      expect(off).toBeLessThan(0.02);
      expect(Math.hypot(frames.at(-1)!.m.vx, frames.at(-1)!.m.vz)).toBeCloseTo(speed, 2);
    });

  it('moves smoothly: no part of him jumps, whatever he is asked', () => {
    const orders: [Input, number][] = [[go(1, 0), 1.3], [go(1, 0, true), 1], [go(-1, 0, true), 1.2], [go(0, 1), 0.7], [STILL, 0.8], [go(0, -1), 0.4], [go(-0.7, 0.7, true), 0.9], [go(1, 0), 0.6], [go(0.2, 0), 1], [STILL, 1]];
    const frames = film(at(floor, -3, 4), orders, floor);
    let worst = 0;
    for (let i = 1; i < frames.length; i++) {
      const speed = Math.hypot(frames[i]!.m.vx, frames[i]!.m.vz);
      for (const side of [0, 1] as const) {
        const [p, q] = [frames[i - 1]!.w.feet[side], frames[i]!.w.feet[side]];
        const moved = Math.hypot(p.x - q.x, p.y - q.y, p.z - q.z);
        // A swinging foot goes at most some three and a half times as fast as he does.
        worst = Math.max(worst, moved - (3.6 * Math.max(speed, 1.4)) / 60);
      }
      const [h, k] = [frames[i - 1]!, frames[i]!].map((f) => carried(f.w.bones, HEAD, JOINTS.head));
      expect(Math.hypot(h![0] - k![0], h![1] - k![1], h![2] - k![2])).toBeLessThan(0.03 + (1.6 * Math.max(speed, 1)) / 60);
    }
    expect(worst).toBeLessThan(0.03);
  });

  it('puts each foot whole on a tread up and down the platform\'s steps', () => {
    for (const run of [false, true]) {
      const frames = film(at(ramp, 0, 4.6, Math.PI), [[go(0, -1, run), run ? 2.5 : 4.5], [go(0, 1, run), run ? 2.5 : 5]], ramp);
      const heights = new Set<number>();
      for (const { w } of frames)
        for (const side of [0, 1] as const) {
          const f = w.feet[side];
          if (!f.planted) continue;
          const middle = f.pz + Math.cos(f.heading) * 0.08;
          if (middle < PLATFORM.landing + 0.02 || middle > PLATFORM.landing + 5 * PLATFORM.tread - 0.02) continue;
          heights.add(Math.round(f.py * 100));
          expect(f.py).toBeCloseTo(surfaceAt(ramp, f.px, middle), 2);
          expect(lowest(w, side)[1] - f.py).toBeGreaterThan(-0.03);
          expect(lowest(w, side)[1] - f.py).toBeLessThan(0.06);
        }
      expect(heights.size).toBeGreaterThan(1);
      // His hips ride up and down with them, without a jolt.
      for (let i = 1; i < frames.length; i++) {
        const [a, b] = [frames[i - 1]!, frames[i]!].map((f) => carried(f.w.bones, 0, JOINTS.pelvis)[1]);
        expect(Math.abs(a! - b!)).toBeLessThan(run ? 0.06 : 0.035);
      }
      expect(frames.some((f) => f.m.y > PLATFORM.height - 0.001)).toBe(true);
    }
  });

  it('lays his soles along the SGC\'s ramp, standing on it and walking up and down it', () => {
    /** How far a point of his sole is over the deck. */
    const over = (p: readonly [number, number, number]) => p[1] - surfaceAt(sgc, 0, p[2]);
    for (const facing of [0, Math.PI, 2]) {
      const { w } = film(at(sgc, 0.3, 3, facing), [[STILL, 0.2]], sgc).at(-1)!;
      for (const side of [0, 1] as const) for (const p of sole(w, side)) expect(Math.abs(over(p))).toBeLessThan(0.006);
    }
    const frames = film(at(sgc, 0, 5.8, Math.PI), [[go(0, -1), 2.5], [go(0, 1), 2.4], [STILL, 1.5]], sgc);
    let flat = 0;
    frames.forEach(({ w, m }, i) => {
      expect(m.grounded).toBe(true);
      for (const side of [0, 1] as const) {
        const f = w.feet[side];
        expect(over(lowest(w, side))).toBeGreaterThan(-0.03);
        // (Turning round, a foot turns where it stands.)
        if (!f.planted || Math.abs(Math.sin(m.facing)) > 0.1 || Math.abs(f.slope) > 0.01) continue;
        flat++;
        for (const p of sole(w, side)) expect(Math.abs(over(p))).toBeLessThan(0.02);
      }
      if (i === 0) return;
      const [a, b] = [frames[i - 1]!, frames[i]!].map((f) => carried(f.w.bones, 0, JOINTS.pelvis)[1]);
      expect(Math.abs(a! - b!)).toBeLessThan(0.03);
    });
    expect(flat).toBeGreaterThan(60);
  });

  it('takes a drop in his knees', () => {
    const frames = film(at(ramp, 3, 0.8), [[go(0, 1), 1.6], [STILL, 1.5]], ramp);
    const hips = frames.map((f) => carried(f.w.bones, 0, JOINTS.pelvis)[1] - f.m.y);
    const land = frames.findIndex((f, i) => i > 0 && f.m.grounded && !frames[i - 1]!.m.grounded);
    expect(land).toBeGreaterThan(0);
    expect(Math.min(...hips.slice(land, land + 20))).toBeLessThan(0.89);
    expect(hips.at(-1)!).toBeGreaterThan(0.95);
  });

  it('breathes as he stands, unless motion is to be kept down', () => {
    const run = (still: boolean) => {
      let { m, w } = at(floor, 0, 4);
      const ys: number[] = [];
      for (let i = 0; i < 300; i++) {
        m = moved(m, STILL, floor, 1 / 60);
        w = walked(w, m, floor, 1 / 60, still);
        ys.push(carried(w.bones, HEAD, JOINTS.head)[1]);
      }
      return Math.max(...ys) - Math.min(...ys);
    };
    expect(run(false)).toBeGreaterThan(0.003);
    expect(run(true)).toBeLessThan(1e-6);
  });
});
