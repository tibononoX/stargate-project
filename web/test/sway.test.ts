// Plants in the wind (lib/sway.ts): their marks in the paths, how each takes the wind, where it moves what is drawn.
import { seededRandom } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { frond, lanternStalk } from '../src/lib/alien.ts';
import { capCode, planLand } from '../src/lib/glLand.ts';
import { flatten } from '../src/lib/glPath.ts';
import { broadleaf, conifer, fern, kelp, nearBroadleaf, nearConifer, palm, shrub, stone, tuft } from '../src/lib/shapes.ts';
import { bendIn, plantsIn, rooted, spring, SWAY_KINDS, SWAY_TEXELS, swayedPoint, Swaying, swayReach, sweepsAt, type SwayKind, type SwayWind } from '../src/lib/sway.ts';

const random = () => seededRandom(3, 1);
const breeze = (mean: number, across = 0.9): SwayWind => ({ seed: 5, mean, intensity: 0.3, across });
const T = 1.8e12;

describe("a plant's mark in its path", () => {
  it('says its kind, its foot and its height, and where the next begins', () => {
    for (const kind of SWAY_KINDS) {
      const d = `${rooted(kind, 100.04, 200, 33.3, 'M90,200L110,200L100,170Z')}M0,0L5,0L5,5Z${rooted('grass', -20, 50, 9, 'M-21,50L-19,50L-20,41Z')}`;
      expect(plantsIn(d).filter((p) => p.d).map((p) => p.plant && { ...p.plant, h: +p.plant.h.toFixed(1) })).toEqual([{ kind, x: 100, y: 200, h: 33.3 }, null, { kind: 'grass', x: -20, y: 50, h: 9 }]);
    }
    expect(plantsIn('M0,0L5,0L5,5Z')).toEqual([{ plant: null, d: 'M0,0L5,0L5,5Z' }]);
    expect(rooted('grass', 1, 2, 3, '')).toBe('');
  });

  it('draws nothing: the path is the same shape with it', () => {
    const d = 'M90,200L110,200L100,170Z';
    expect(flatten(rooted('tree', 100, 200, 30, d))).toEqual(flatten(d));
  });

  it('stands at the foot of every plant drawn, the stones none', () => {
    const at = (d: string) => plantsIn(d).find((p) => p.plant)!.plant!;
    expect(at(tuft(100, 200, 20, random()))).toMatchObject({ kind: 'grass', x: 100, y: 201 });
    expect(at(conifer(100, 200, 80))).toMatchObject({ kind: 'conifer', h: 80 });
    expect(at(broadleaf(100, 200, 80, random()))).toMatchObject({ kind: 'tree', x: 100, y: 200, h: 80 });
    expect(at(palm(100, 200, 60, 0.2)).kind).toBe('palm');
    expect(at(fern(100, 200, 20)).kind).toBe('fern');
    expect(at(shrub(100, 200, 20, random(), 'twiggy')).kind).toBe('shrub');
    for (const part of Object.values(kelp(100, 200, 90, random()))) expect(at(part)).toMatchObject({ kind: 'kelp', h: 90 });
    // A tree's trunk and leaves, a lantern stalk's stem and fruit: one plant.
    const tree = nearConifer(300, 900, 500, random(), 'fir');
    expect(new Set([tree.bark, tree.shade, tree.light].filter(Boolean).map((d) => JSON.stringify(at(d)))).size).toBe(1);
    const lantern = lanternStalk(50, 80, 60, random());
    expect(at(lantern.body)).toEqual(at(lantern.glow));
    expect(at(frond(50, 80, 60, random(), 0, 1, 'pen').polyps).kind).toBe('stalk');
    expect(plantsIn(stone('granite', 10, 10, 8, 5, random())).every((p) => !p.plant)).toBe(true);
    // A baobab's trunk doesn't stir.
    expect(plantsIn(nearBroadleaf(0, 900, 500, random(), 'baobab').bark).every((p) => !p.plant)).toBe(true);
  });
});

describe('the wind on it', () => {
  it('lays grass nearly flat in a hurricane, leans a tree a little; a light air hardly touches either', () => {
    for (const kind of SWAY_KINDS) for (let v = 1; v < 50; v++) expect(bendIn(kind, v)).toBeGreaterThanOrEqual(bendIn(kind, v - 1));
    expect(bendIn('grass', 35)).toBeGreaterThan(1.2);
    expect(bendIn('tree', 35)).toBeLessThan(0.2);
    expect(bendIn('grass', 1)).toBeLessThan(0.02);
    expect(bendIn('palm', 20)).toBeGreaterThan(1.8 * bendIn('tree', 20));
  });

  it('comes in sweeps that strike at once and die away slowly, most weak, a few strong (the owner’s: more attack)', () => {
    const step = 0.004;
    let sum = 0;
    let rise = 0;
    let fall = 0;
    let most = 0;
    let last = sweepsAt(0, 2.2);
    const n = 100_000;
    for (let i = 1; i <= n; i++) {
      const now = sweepsAt(i * step, 2.2);
      expect(now).toBeGreaterThanOrEqual(0);
      rise = Math.max(rise, now - last);
      fall = Math.max(fall, last - now);
      most = Math.max(most, now);
      sum += now;
      last = now;
    }
    expect(sum / n).toBeGreaterThan(0.2);
    expect(sum / n).toBeLessThan(0.32);
    expect(most).toBeLessThan(1.8);
    expect(rise).toBeGreaterThan(5 * fall);
  });

  it('is a damped spring, exact however long the step', () => {
    expect(spring(1, 0, 0.3, 10, 0.2, 60)[0]).toBeCloseTo(0.3, 9);
    // In one step or in a hundred: the same.
    let [a, v] = [0, 0];
    for (let i = 0; i < 100; i++) [a, v] = spring(a, v, 1, 8, 0.2, 0.01);
    const [b, u] = spring(0, 0, 1, 8, 0.2, 1);
    expect(a).toBeCloseTo(b, 9);
    expect(v).toBeCloseTo(u, 9);
  });

  const run = (kind: SwayKind, wind: SwayWind, seconds = 90) => {
    const s = new Swaying(seededRandom(4, 1));
    const p = s.add({ kind, x: 700, y: 800, h: 100 });
    const out: { angle: number; speed: number }[] = [];
    for (let t = 0; t < seconds * 1000; t += 16.7) {
      s.step(t + 1, T + t, wind);
      out.push({ angle: p.angle, speed: p.speed });
    }
    return out;
  };

  it('throws it over faster than it lets it up, its own way across the view, never right over', () => {
    for (const kind of ['grass', 'shrub', 'tree', 'conifer'] as const) {
      const list = run(kind, breeze(10));
      const fast = (way: number) => list.map((s) => way * s.speed).sort((a, b) => b - a)[Math.floor(list.length * 0.01)]!;
      expect(fast(1), kind).toBeGreaterThan(1.15 * fast(-1));
      const mean = (l: typeof list) => l.reduce((sum, s) => sum + s.angle, 0) / l.length;
      expect(mean(list), kind).toBeGreaterThan(0);
      expect(mean(run(kind, breeze(10, -0.9))), kind).toBeLessThan(0);
      expect(mean(run(kind, breeze(25))), kind).toBeGreaterThan(1.3 * mean(run(kind, breeze(6))));
      for (const s of run(kind, breeze(45), 30)) expect(Math.abs(s.angle)).toBeLessThan(2.4);
    }
  });

  it('leaves it still in still air; what swung comes to rest', () => {
    const s = new Swaying(seededRandom(4, 1));
    const p = s.add({ kind: 'tree', x: 10, y: 10, h: 300 });
    for (let t = 0; t < 5000; t += 20) s.step(t + 1, T + t, breeze(15));
    expect(s.pace([p])).toBeGreaterThan(5);
    for (let t = 5000; t < 60_000; t += 20) s.step(t + 1, T + t, null);
    expect(Math.abs(p.angle)).toBeLessThan(1e-4);
    expect(s.pace([p])).toBeLessThan(0.05);
    // (Seen first in the wind, it is bent already: no jump as a scene appears.)
    const q = s.add({ kind: 'grass', x: 10, y: 10, h: 20 });
    s.step(60_001, T, breeze(20));
    expect(q.angle).toBeGreaterThan(0.4);
  });

  it('keeps each plant once, however many of its shapes are drawn, until it is gone', () => {
    const s = new Swaying(seededRandom(4, 1));
    const p = { kind: 'tree', x: 1, y: 2, h: 3 } as const;
    const a = s.add(p);
    expect(s.add({ ...p })).toBe(a);
    s.keep(new Set());
    expect(s.add({ ...p })).not.toBe(a);
  });

  it('rocks what grows under the sea to and fro, slowly', () => {
    const list = run('kelp', { seed: 5, mean: 0.8, intensity: 0, across: 0.8, sea: true });
    expect(Math.min(...list.map((s) => s.angle))).toBeLessThan(-0.05);
    expect(Math.max(...list.map((s) => s.angle))).toBeGreaterThan(0.1);
    expect(Math.max(...list.map((s) => Math.abs(s.speed)))).toBeLessThan(0.5);
  });
});

describe('where it moves what is drawn', () => {
  const texels = (wind: SwayWind | null, kind: SwayKind = 'grass', h = 100) => {
    const s = new Swaying(seededRandom(4, 1));
    const p = s.add({ kind, x: 50, y: 500, h });
    if (wind) for (let t = 0; t < 3000; t += 20) s.step(t + 1, T + t, wind);
    const out = new Float32Array(SWAY_TEXELS);
    s.write([p], out);
    return { p, out };
  };

  it('not at all in still air, never its foot; its stem bent as an arc, as long as it was', () => {
    for (const [x, y] of [[50, 500], [60, 420], [30, 400]] as const) {
      const [a, b] = swayedPoint(x, y, texels(null).out);
      expect(a).toBeCloseTo(x, 4);
      expect(b).toBeCloseTo(y, 4);
    }
    const { p, out } = texels(breeze(30));
    const [fx, fy] = swayedPoint(50, 500, out);
    expect(fx).toBeCloseTo(50, 4);
    expect(fy).toBeCloseTo(500, 4);
    // (Its leaves' flutter apart.)
    out[5] = out[6] = 0;
    let long = 0;
    let last: [number, number] = [50, 500];
    for (let i = 1; i <= 100; i++) {
      const at = swayedPoint(50, 500 - i, out);
      long += Math.hypot(at[0] - last[0], at[1] - last[1]);
      last = at;
    }
    expect(long).toBeCloseTo(100, 0);
    expect(last[0]).toBeGreaterThan(80);
    expect(last[1]).toBeGreaterThan(415);
    expect(Math.hypot(last[0] - 50, last[1] - 400)).toBeLessThan(swayReach(p.plant) * 1.4);
  });

  it('carries its branches with it, its crown swept downwind', () => {
    const { out } = texels(breeze(30), 'tree', 400);
    out[5] = out[6] = 0;
    const moved = (x: number) => swayedPoint(x, 150, out)[0] - x;
    expect(moved(50)).toBeGreaterThan(10);
    // Its upwind side pressed in, its downwind side streaming out.
    expect(moved(-50)).toBeGreaterThan(moved(50) + 5);
    expect(moved(150)).toBeGreaterThan(moved(50) + 5);
  });

  it('by its plant: each vertex says whose it is, the snow piled on it too; a far speck of a tree stands still', () => {
    const grass = tuft(100, 200, 20, random()) + tuft(160, 200, 20, random());
    const plan = planLand([{ shapes: [{ d: grass, fill: 'f0' }, { d: grass, fill: 'f1' }, { d: conifer(400, 300, 3), fill: 'm0' }, { d: 'M0,0L9,0L9,9Z', fill: 'stone' }] }], 1920, 1080, 1);
    // (Drawn twice, kept once.)
    expect(plan.plants.map((p) => p.kind)).toEqual(['grass', 'grass']);
    const marks = new Set(Array.from({ length: plan.opaque.length / 4 }, (_, k) => plan.opaque[4 * k + 3]));
    expect([...marks].sort()).toEqual([0, 1, 2]);
    const bush = planLand([{ shapes: [{ d: shrub(100, 200, 40, random(), 'cushion'), fill: 'f0', cap: 10 }] }], 400, 400, 1);
    const caps = Array.from({ length: bush.translucent.length / 4 }, (_, k) => bush.translucent[4 * k + 3]!);
    expect(caps.length).toBeGreaterThan(0);
    for (const c of caps) expect(Math.floor(-c / 256)).toBe(1);
    expect(capCode(0, -3)).toBe(-3);
    expect(capCode(2, -3)).toBe(-515);
  });

  it('within the box drawn: room for how far it leans', () => {
    const box = (d: string) => planLand([{ shapes: [{ d, fill: 'f0' }] }], 1920, 1080, 1).box!;
    const tree = conifer(900, 900, 600);
    const bare = plantsIn(tree).map((p) => p.d).join('');
    expect(box(tree).w).toBeGreaterThan(box(bare).w + 2 * 0.9 * swayReach({ kind: 'conifer', x: 0, y: 0, h: 600 }));
  });
});
