// The characters' weight (lib/character/anim/balance.ts, docs/CHARACTER_PLAN.md "Muscles and balance"): only their feet move it.
import { describe, expect, it } from 'vitest';
import { BALANCE, GRAVITY, pressedAt, weightOf } from '../src/lib/character/anim/balance.ts';
import { ahead, walkerAt, walked, type Walker } from '../src/lib/character/anim/body.ts';
import { groundOf, standAt, surfaceAt } from '../src/lib/character/ground.ts';
import { RUN, STILL, moved, standing, yielded, type Input, type Mover } from '../src/lib/character/moves.ts';
import { people } from './people.ts';

const gate = { cx: 1259, top: 78, size: 650 };
const view = { width: 2518, height: 1298 };
const floor = groundOf({ gate, footing: 'floor', view });
const platform = groundOf({ gate, footing: 'ramp', view });
const go = (x: number, z: number, pace: Input['pace'] = 'run'): Input => ({ ...STILL, x, z, pace });
function film(orders: [Input, number][], x = -7, who: 'man' | 'woman' = 'man') {
  let m = standing(standAt(floor, x, 4), Math.PI / 2);
  let w = walkerAt(m, floor, people[who], who);
  const out: { m: Mover; w: Walker }[] = [];
  for (const [input, seconds] of orders)
    for (let i = 0; i < Math.round(seconds * 60); i++) {
      m = moved(yielded(m, ahead(w, m), floor, 1 / 60), input, floor, 1 / 60);
      w = walked(w, m, floor, 1 / 60);
      out.push({ m, w });
    }
  return out;
}

describe('their weight', () => {
  it('is on in the game, and in the middle of them, a little over half their height up', () => {
    expect(BALANCE.on).toBe(true);
    for (const [who, tall] of [['man', 1.8], ['woman', 1.69]] as const) {
      const m = standing(standAt(floor, 0, 4));
      const c = weightOf(walkerAt(m, floor, people[who], who).pose);
      expect(c[1] / tall).toBeGreaterThan(0.54);
      expect(c[1] / tall).toBeLessThan(0.6);
      expect(Math.hypot(c[0] - m.x, c[2] - m.z)).toBeLessThan(0.08);
    }
  });

  it('is pressed on from under their soles alone', () => {
    const on = [[0, 0], [0, 0.2], [0.3, 0], [0.3, 0.2]] as const;
    expect(pressedAt([0.1, 0.1], on)).toEqual([0.1, 0.1]);
    const out = pressedAt([1, 0.1], on);
    expect(out[0]).toBeLessThan(0.34);
    expect(pressedAt([0, 1], on.slice(0, 2))[1]).toBeLessThan(0.24);
  });

  it('is where their body is, and their feet do nearly all that moves it, walking, running, stopping', () => {
    for (const who of ['man', 'woman'] as const)
      for (const orders of [[[go(1, 0, 'walk'), 4]], [[go(1, 0), 2.6]], [[go(1, 0), 1.5], [STILL, 1.5]]] as [Input, number][][]) {
        const size = people[who].size;
        for (const { w } of film(orders, -7, who)) {
          expect(w.weight.helped).toBeLessThan(GRAVITY / 3);
          const c = weightOf(w.pose);
          expect(Math.hypot(c[0] / size - w.weight.x, c[2] / size - w.weight.z)).toBeLessThan(0.06);
        }
      }
  });

  it('falls no faster than it would: neither foot down, nothing pushes it', () => {
    const frames = film([[go(1, 0), 2.6]]).slice(80);
    let flew = 0;
    for (let i = 1; i < frames.length; i++) {
      const [a, b] = [frames[i - 1]!.w, frames[i]!.w];
      expect(b.weight.vy - a.weight.vy).toBeGreaterThan(-GRAVITY / 60 - 1e-6);
      if (b.feet[0].planted || b.feet[1].planted) continue;
      flew++;
      expect(b.weight.vy - a.weight.vy).toBeCloseTo(-GRAVITY / 60, 5);
    }
    expect(flew).toBeGreaterThan(10);
  });

  it('takes them a person\'s time to get going, stop and turn back', () => {
    const start = film([[go(1, 0), 2]]);
    const at = start.findIndex((f) => f.m.vx > RUN * 0.98) / 60;
    expect(at).toBeGreaterThan(0.55);
    expect(at).toBeLessThan(0.9);
    const back = film([[go(1, 0), 1.5], [go(-1, 0), 2]]).slice(90);
    const turned = back.findIndex((f) => f.m.vx < -RUN * 0.98) / 60;
    expect(turned).toBeGreaterThan(1);
    expect(turned).toBeLessThan(1.5);
    // Side on as they brake, not backwards.
    for (const { m } of back) if (m.vx > 1.2) expect(Math.sin(m.facing)).toBeGreaterThan(0);
  });

  it('never takes them off an edge, into a wall or anywhere by itself: they give way to it only on open ground', () => {
    const m = standing({ x: 3, y: surfaceAt(platform, 3, 1.45), z: 1.45 });
    expect(yielded(m, { x: 0, z: 0.3 }, platform, 0.1)).toBe(m);
    const low = standing({ x: 3, y: 0, z: 1.9 });
    expect(yielded(low, { x: 0, z: -0.3 }, platform, 0.1)).toBe(low);
    const open = standing({ x: 3, y: 0, z: 5 }, Math.PI / 2);
    expect(yielded(open, { x: 0.3, z: 0 }, platform, 0.1).x).toBeGreaterThan(3.05);
    expect(yielded(open, { x: 0.05, z: 0 }, platform, 0.1)).toBe(open);
    expect(yielded(open, null, platform, 0.1)).toBe(open);
  });
});
