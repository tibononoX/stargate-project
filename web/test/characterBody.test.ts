// The experimental character's body (docs/CHARACTER_PLAN.md): his height, his gait, his feet staying where they are put.
import { planetEnvironment, type Environment, type Figure } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { BODY, BONES, BUILDS, CHEST, HEAD, JOINTS, TAIL, armBones, carried, gaitOf, legBones, rocker, walkerAt, walked, type Walker } from '../src/lib/character/body.ts';
import { CORNER, figure } from '../src/lib/character/figure.ts';
import { groundFor, groundOf, standAt, surfaceAt, type Ground } from '../src/lib/character/ground.ts';
import { RUN, SPRINT, STILL, WALK, moved, standing, turnTo, type Input, type Mover } from '../src/lib/character/moves.ts';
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
const at = (g: Ground, x: number, z: number, facing = 0, who: Figure = 'man'): Frame => {
  const m = standing(standAt(g, x, z), facing);
  return { m, w: walkerAt(m, g, who) };
};
/** The points of a sole that touch the ground: the heel's end, the ball, the toes' tip; where they are. */
function sole(w: Walker, side: 0 | 1) {
  const s = side ? -1 : 1;
  const b = legBones(side);
  const x = s * BODY.hip;
  return [carried(w.bones, b.foot, [x, 0, -BODY.heel]), carried(w.bones, b.foot, [x, 0, BODY.ball]), carried(w.bones, b.toes, [x, 0, BODY.toe])];
}
const lowest = (w: Walker, side: 0 | 1) => sole(w, side).reduce((a, b) => (b[1] < a[1] ? b : a));
const go = (x: number, z: number, run = false): Input => ({ ...STILL, x, z, pace: run ? 'run' : 'walk' });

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
    const run = gaitOf(5);
    expect(120 / run.period).toBeCloseTo(172, 0);
    expect(run.duty).toBeLessThan(0.3);
    expect(run.run).toBe(1);
    for (let v = 0.1; v < 7; v += 0.1) expect(gaitOf(v).stride / gaitOf(v).period).toBeCloseTo(v, 6);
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

  for (const [name, run, speed] of [['walking', false, WALK], ['running', true, RUN], ['sprinting', 'sprint', SPRINT]] as const)
    it(`keeps a foot where it was put while ${name}, and neither over nor under the ground`, () => {
      const frames = film(at(floor, run ? -7 : -5, 4, Math.PI / 2), [[{ ...go(1, 0, !!run), ...(run === 'sprint' ? { pace: run } : {}) }, run ? 2.6 : 5]], floor).slice(60);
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
    const orders: [Input, number][] = [[go(1, 0), 1.3], [go(1, 0, true), 1], [{ ...go(1, 0), pace: 'sprint' }, 0.7], [{ ...go(-1, 0), pace: 'sprint' }, 1], [go(1, 0, true), 0.7], [go(-1, 0, true), 1.2], [go(0, 1), 0.7], [STILL, 0.8], [go(0, -1), 0.4], [go(-0.7, 0.7, true), 0.9], [go(1, 0), 0.6], [go(0.2, 0), 1], [STILL, 1]];
    const frames = film(at(floor, -3, 4), orders, floor);
    let worst = 0;
    for (let i = 1; i < frames.length; i++) {
      const speed = Math.hypot(frames[i]!.m.vx, frames[i]!.m.vz);
      for (const side of [0, 1] as const) {
        const [p, q] = [frames[i - 1]!.w.feet[side], frames[i]!.w.feet[side]];
        const moved = Math.hypot(p.x - q.x, p.y - q.y, p.z - q.z);
        // A swinging foot goes at most some three and a half times as fast as he does, or did 0.05 s ago (braking hard to turn back), and swings round with him, half a metre out.
        const before = frames[Math.max(0, i - 3)]!.m;
        const round = Math.abs(turnTo(frames[i - 1]!.m.facing, frames[i]!.m.facing)) * 0.5;
        worst = Math.max(worst, moved - round - (3.6 * Math.max(speed, Math.hypot(before.vx, before.vz), 1.4)) / 60);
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

  it('keeps his feet on what he stands on, at its very edge', () => {
    // On the SGC's deck against its handrail, and on the platform's landing over its face and beside its steps.
    const rail = film(at(sgc, 0.4, 3, 0), [[go(1, 0, true), 1], [STILL, 1]], sgc);
    const face = film(at(ramp, 3, 1.2, 0), [[go(0, 1), 0.2], [STILL, 1.2]], ramp);
    const end = film(at(ramp, 3.2, 0.9, 0), [[go(1, 0), 0.29], [STILL, 1.2]], ramp);
    for (const frames of [rail, face, end])
      for (const { m, w } of frames) {
        expect(m.grounded).toBe(true);
        expect(carried(w.bones, 0, JOINTS.pelvis)[1] - m.y).toBeGreaterThan(0.8);
        for (const side of [0, 1] as const) if (w.feet[side].planted) expect(w.feet[side].py).toBeGreaterThan(m.y - 0.3);
      }
    expect(Math.min(...[face, end].map((f) => Math.min(PLATFORM.landing - f.at(-1)!.m.z, PLATFORM.width / 2 - f.at(-1)!.m.x)))).toBeLessThan(0.16);
  });

  it('takes a drop in his knees', () => {
    const frames = film(at(ramp, 3, 0.8), [[go(0, 1), 1.6], [STILL, 1.5]], ramp);
    const hips = frames.map((f) => carried(f.w.bones, 0, JOINTS.pelvis)[1] - f.m.y);
    const land = frames.findIndex((f, i) => i > 0 && f.m.grounded && !frames[i - 1]!.m.grounded);
    expect(land).toBeGreaterThan(0);
    expect(Math.min(...hips.slice(land, land + 20))).toBeLessThan(0.89);
    expect(hips.at(-1)!).toBeGreaterThan(0.95);
  });

  it('crouches: his head down to his chest\'s height, his soles still on the ground; he walks like that too', () => {
    const down = film(at(floor, 0, 4), [[{ ...STILL, crouch: true }, 1]], floor).at(-1)!;
    const top = carried(down.w.bones, HEAD, [0, BODY.height, 0])[1];
    expect(top).toBeGreaterThan(1.1);
    expect(top).toBeLessThan(1.4);
    expect(down.w.atRest).toBe(true);
    for (const side of [0, 1] as const) for (const p of sole(down.w, side)) expect(Math.abs(p[1])).toBeLessThan(0.004);
    const frames = film(at(floor, -3, 4, Math.PI / 2), [[{ ...go(1, 0), crouch: true }, 4], [STILL, 1.2]], floor);
    for (const { w } of frames) for (const side of [0, 1] as const) expect(lowest(w, side)[1]).toBeGreaterThan(-0.015);
    expect(Math.max(...frames.slice(60, 230).map((f) => carried(f.w.bones, HEAD, [0, BODY.height, 0])[1]))).toBeLessThan(1.5);
    expect(carried(frames.at(-1)!.w.bones, HEAD, [0, BODY.height, 0])[1]).toBeGreaterThan(1.77);
  });

  it('leaps with his legs apart when he runs, and no part of him jumps on the way', () => {
    for (const [from, input] of [[0, STILL], [-5, go(1, 0)], [-7, go(1, 0, true)]] as const) {
      const frames = film(at(floor, from, 4, Math.PI / 2), [[input, 0.8], [{ ...input, jump: true }, 0.5], [input, 1.2]], floor);
      const air = frames.filter((f) => !f.m.grounded);
      expect(air.length).toBeGreaterThan(40);
      const gap = (f: Frame) => Math.abs(f.w.feet[0].x - f.w.feet[1].x);
      const widest = Math.max(...air.map(gap));
      if (input.x > 0 && input.pace === 'run') expect(widest).toBeGreaterThan(0.6);
      if (input === STILL) expect(widest).toBeLessThan(0.3);
      for (let i = 1; i < frames.length; i++) {
        const [a, b] = [frames[i - 1]!, frames[i]!];
        // His feet never under the ground.
        for (const side of [0, 1] as const) expect(lowest(b.w, side)[1]).toBeGreaterThan(-0.02);
        const [p, q] = [a, b].map((f) => carried(f.w.bones, HEAD, JOINTS.head));
        const v = Math.max(...[a, b].map((f) => Math.hypot(f.m.vx, f.m.vy, f.m.vz)));
        expect(Math.hypot(p![0] - q![0], p![1] - q![1], p![2] - q![2])).toBeLessThan(0.05 + (1.5 * Math.max(v, 1)) / 60);
      }
      expect(frames.at(-1)!.m.grounded).toBe(true);
    }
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
    // (Nothing else of him moves then: he is drawn now and then, not at each beat.)
    for (const g of [floor, sgc, ramp]) expect(film(at(g, 0, 4), [[go(1, 0), 0.5], [STILL, 2]], g).at(-1)!.w.atRest).toBe(true);
  });
});

describe('her body', () => {
  const her = (g: Ground, x: number, z: number, facing = 0) => at(g, x, z, facing, 'woman');
  const top = (w: Walker) => carried(w.bones, HEAD, [0, BODY.height, 0])[1];

  it('stands 1.68 m tall, her soles on the ground, her arms joined to narrower shoulders', () => {
    const { w } = her(floor, 0, 4);
    expect(top(w)).toBeGreaterThan(1.66);
    expect(top(w)).toBeLessThanOrEqual(1.68);
    const { shoulder } = BUILDS.woman.joints;
    expect(shoulder[0]).toBeLessThan(JOINTS.shoulder[0]);
    for (const side of [0, 1] as const) {
      for (const p of sole(w, side)) expect(Math.abs(p[1])).toBeLessThan(0.002);
      const s: [number, number, number] = [side ? -shoulder[0] : shoulder[0], shoulder[1], shoulder[2]];
      const [a, b] = [carried(w.bones, CHEST, s), carried(w.bones, armBones(side).arm, s)];
      expect(Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2])).toBeLessThan(0.001);
    }
  });

  it('walks, runs, climbs and goes down as he does: her soles on what is there, a foot on the ground staying where it is', () => {
    const walks: [Ground, Frame, [Input, number][]][] = [
      [floor, her(floor, -4, 4, Math.PI / 2), [[go(1, 0), 2.5], [go(1, 0, true), 1], [STILL, 1]]],
      [ramp, her(ramp, 0, 4.6, Math.PI), [[go(0, -1), 4.5], [go(0, 1), 5]]],
      [sgc, her(sgc, 0, 5.8, Math.PI), [[go(0, -1), 2.5], [go(0, 1), 2.4], [STILL, 1.5]]],
    ];
    for (const [g, start, orders] of walks) {
      const frames = film(start, orders, g);
      let still = 0;
      frames.forEach(({ m, w }, i) => {
        expect(m.grounded).toBe(true);
        const before = frames[i - 1]?.w;
        for (const side of [0, 1] as const) {
          const f = w.feet[side];
          const low = lowest(w, side);
          expect(low[1] - surfaceAt(g, low[0], low[2], m.y + 0.1)).toBeGreaterThan(-0.2);
          const was = before?.feet[side];
          if (!was || !f.planted || !was.planted || Math.abs(f.slope) > 0.01 || Math.abs(was.slope) > 0.01 || f.heading !== was.heading) continue;
          // (The ball of her foot, on the ground for two beats.)
          const [a, b] = [sole(before, side)[1]!, sole(w, side)[1]!];
          if (f.px !== was.px || f.pz !== was.pz) continue;
          still++;
          expect(Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2])).toBeLessThan(0.005);
          expect(f.py * BUILDS.woman.size).toBeLessThan(m.y + 0.5);
        }
        if (!before) return;
        const [a, b] = [before, w].map((k) => carried(k.bones, 0, JOINTS.pelvis)[1]);
        expect(Math.abs(a! - b!)).toBeLessThan(0.04);
      });
      expect(still).toBeGreaterThan(8);
    }
  });

  it('meets the same ground, in lengths of hers', () => {
    const { size } = BUILDS.woman;
    for (const g of [ramp, sgc]) {
      const hers = groundFor(g, size);
      expect(groundFor(g, size)).toBe(hers);
      expect(groundFor(g, 1)).toBe(g);
      for (const [x, z] of [[0, 0.5], [0, 2.2], [1, 3.1], [3.4, 1], [-2.9, 5]] as const) expect(surfaceAt(hers, x / size, z / size) * size).toBeCloseTo(surfaceAt(g, x, z), 6);
    }
  });

  it('has her hair swing behind her: streaming as she runs, on past her as she stops, then at rest', () => {
    /** How far behind her neck her hair's end is, and how far down from where it is tied, m. */
    const hair = ({ m, w }: Frame) => {
      const { root, end } = w.tail!;
      const d = [end[0] - root[0], end[1] - root[1], end[2] - root[2]];
      return { behind: -(d[0]! * Math.sin(m.facing) + d[2]! * Math.cos(m.facing)), down: -d[1]!, long: Math.hypot(...d) };
    };
    const stood = film(her(floor, 0, 4), [[STILL, 1]], floor).at(-1)!;
    expect(hair(stood).down).toBeGreaterThan(0.168);
    expect(stood.w.atRest).toBe(true);
    const frames = film(her(floor, -7, 4, Math.PI / 2), [[go(1, 0, true), 2], [STILL, 3]], floor);
    const running = frames.slice(70, 120).map((f) => hair(f).behind);
    expect(running.reduce((a, b) => a + b) / running.length).toBeGreaterThan(0.04);
    for (const [i, f] of frames.entries()) {
      const { long, behind } = hair(f);
      expect(long).toBeCloseTo(frames[0]!.w.tail ? hair(frames[0]!).long : 0, 6);
      // (Never through her head.)
      expect(behind).toBeGreaterThan(-0.05);
      const was = frames[i - 1]?.w.tail;
      if (was) expect(Math.hypot(...f.w.tail!.end.map((v, k) => v - was.end[k]!))).toBeLessThan(0.16);
    }
    expect(frames.at(-1)!.w.atRest).toBe(true);
    // Its bone is joined to her head; a slow screen's long beats don't throw it about; he has none.
    const tied = [carried(stood.w.bones, HEAD, JOINTS.tail), carried(stood.w.bones, TAIL, JOINTS.tail)];
    for (const k of [0, 1, 2]) expect(tied[0]![k]).toBeCloseTo(tied[1]![k]!, 5);
    let { m, w } = her(floor, -7, 4, Math.PI / 2);
    for (let i = 0; i < 20; i++) {
      m = moved(m, go(1, 0, i < 10), floor, 0.1);
      w = walked(w, m, floor, 0.1);
      expect(w.tail!.end.every(Number.isFinite)).toBe(true);
      expect(Math.hypot(...w.tail!.v)).toBeLessThan(12);
    }
    expect(at(floor, 0, 4).w.tail).toBeNull();
  });
});

describe('what they look like', () => {
  it('is whole, each on their own bones, she slimmer but for her hips', () => {
    /** How far to his left the trunk goes at a height, its clothes with it. */
    const wide = (who: Figure, y: number) => {
      const { corners } = figure(who);
      let most = 0;
      for (let i = 0; i < corners.length; i += CORNER) if (corners[i + 9]! <= CHEST && corners[i + 10]! <= CHEST && Math.abs(corners[i + 1]! - y) < 0.02) most = Math.max(most, corners[i]!);
      return most;
    };
    for (const who of ['man', 'woman'] as const) {
      const { corners, triangles } = figure(who);
      expect(figure(who)).toBe(figure(who));
      expect(corners.every(Number.isFinite)).toBe(true);
      expect(corners.length / CORNER).toBeLessThan(65536);
      expect(triangles.reduce((a, b) => Math.max(a, b), 0)).toBeLessThan(corners.length / CORNER);
      const bones = new Set<number>();
      let top = 0;
      for (let i = 0; i < corners.length; i += CORNER) {
        bones.add(corners[i + 9]!).add(corners[i + 10]!);
        top = Math.max(top, corners[i + 1]!);
        expect(Math.hypot(corners[i + 3]!, corners[i + 4]!, corners[i + 5]!)).toBeCloseTo(1, 1);
      }
      expect(top).toBeCloseTo(BODY.height, 2);
      expect(Math.max(...bones)).toBeLessThan(BONES);
      expect(bones.has(TAIL)).toBe(who === 'woman');
    }
    expect(wide('woman', 1.13)).toBeLessThan(wide('man', 1.13) * 0.9);
    expect(wide('woman', 1.35)).toBeLessThan(wide('man', 1.35) * 0.9);
    expect(wide('woman', 0.955)).toBeGreaterThan(wide('man', 0.955));
  });
});
