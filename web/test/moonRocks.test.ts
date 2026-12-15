// The small moons as the rocks they are (docs/real-sky-plan/11 phase 3; the owner, 2026-12-14: "keep the smallest ones as asteroids, like Mars has with phobos
// and deimos. I'm sure we can work out the newtonian physics and render for those too so the player can interact"): their shapes (rock.ts), drawn
// (glRock.ts, glTrial.ts), landed on by the jumper in their own pull (jumperFly.ts flownAloft `shape`, CameraTrial.tsx).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { GEAR_LEAST, flownAloft, type Aloft, type Body } from '../src/tuner/camera/jumperFly.ts';
import { levelFrame } from '../src/tuner/camera/jumperSpace.ts';
import { CRATER_SIZES, MESH_CRATERS_FROM, RAYS_LAST, ROCK_UNDER, craters1km, cratersOver, inChart, rockCovered, rockGround, rockMesh, rockRadius, rockReach, rockShape, rockSurface, wayInChart, youngShare } from '../src/tuner/camera/rock.ts';

type V3 = [number, number, number];
const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const NOTHING = { forward: 0, strafe: 0, lift: 0, throttle: 0, yaw: 0, pitch: 0, roll: 0 } as const;
const wayOf = (u: number, v: number): V3 => {
  const z = 2 * u - 1;
  const s = Math.sqrt(1 - z * z);
  return [s * Math.cos(2 * Math.PI * v), s * Math.sin(2 * Math.PI * v), z];
};
/** Its ground's least and most from its middle, and its mean, over a grid of ways. */
const spread = (shape: ReturnType<typeof rockShape>) => {
  let [lo, hi, sum, n] = [Infinity, 0, 0, 0];
  for (let i = 0; i < 60; i++)
    for (let j = 0; j < 60; j++) {
      const r = rockRadius(shape, wayOf((i + 0.5) / 60, (j + 0.5) / 60));
      [lo, hi, sum, n] = [Math.min(lo, r), Math.max(hi, r), sum + r, n + 1];
    }
  return { lo, hi, mean: sum / n };
};

describe('a small moon\'s shape (rock.ts)', () => {
  it('a moon under some 300 km of radius is one: the smallest world a page is made for (shared system.ts, a dwarf of 0.05 Earths)', () => {
    expect(ROCK_UNDER).toBe(300_000);
    expect(0.05 * 6_371_000).toBeGreaterThan(ROCK_UNDER);
  });

  it('as lumpy as Phobos and Deimos when it is small, rounder as it is bigger (its own pull rounds it), its own by its seed', () => {
    const small = rockShape(11, 11_000);
    const big = rockShape(11, 290_000);
    expect(small.axes[0] * small.axes[1] * small.axes[2]).toBeCloseTo(1, 12);
    // (Phobos's axes 13.0, 11.4, 9.1 km: its longest over its shortest 1.43.)
    expect(small.axes[0] / small.axes[2]).toBeGreaterThan(1.15);
    expect(big.axes[0] / big.axes[2]).toBeLessThan(1.03);
    const s = spread(small);
    expect(s.hi / s.lo).toBeGreaterThan(1.2);
    expect(s.hi / s.lo).toBeLessThan(1.8);
    // (A big one's craters as deep for their size: only its shape the rounder.)
    expect(spread(big).hi / spread(big).lo).toBeLessThan(s.hi / s.lo);
    // (Its size its card's, on the whole.)
    expect(s.mean / 11_000).toBeGreaterThan(0.93);
    expect(s.mean / 11_000).toBeLessThan(1.07);
    expect(rockShape(11, 11_000)).toEqual(small);
    expect(rockShape(12, 11_000)).not.toEqual(small);
    // (Its reach holds all of it.)
    expect(rockReach(small)).toBeGreaterThan(s.hi);
  });

  it('its craters bowls under the ground round them, a rim about them', () => {
    const shape = rockShape(5, 20_000);
    const k = shape.craters.reduce((a, b) => (b.wide > a.wide ? b : a));
    const at = (angle: number): number => {
      // (A way so far from its middle, towards any side.)
      const side: V3 = Math.abs(k.way[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
      const d = side[0] * k.way[0] + side[1] * k.way[1] + side[2] * k.way[2];
      const t = [side[0] - d * k.way[0], side[1] - d * k.way[1], side[2] - d * k.way[2]];
      const n = Math.hypot(...t);
      return rockRadius(shape, k.way.map((c, i) => c * Math.cos(angle) + (t[i]! / n) * Math.sin(angle)));
    };
    expect(at(0)).toBeLessThan(at(1.05 * k.wide));
    expect(at(0.5 * k.wide)).toBeLessThan(at(1.05 * k.wide));
  });

  it('its mesh: each corner on its ground, so many of them, its ways out of it outward and a unit long', () => {
    const shape = rockShape(7, 30_000);
    const m = rockMesh(shape, 5);
    expect(m.at.length / 3).toBe(10_242);
    expect(m.index.length / 3).toBe(20_480);
    for (let i = 0; i < m.at.length / 3; i += 97) {
      const p: V3 = [m.at[i * 3]!, m.at[i * 3 + 1]!, m.at[i * 3 + 2]!];
      expect(Math.hypot(...p) * shape.radius).toBeCloseTo(rockRadius(shape, p), -1);
      const n: V3 = [m.normal[i * 3]!, m.normal[i * 3 + 1]!, m.normal[i * 3 + 2]!];
      expect(Math.hypot(...n)).toBeCloseTo(1, 5);
      expect(n[0] * p[0] + n[1] * p[1] + n[2] * p[2]).toBeGreaterThan(0);
    }
  });
});

describe('its craters by the rule (docs/terrain/2-geology.md 2.9; the owner, through the biomes session: "Send the fix to real planets")', () => {
  const old = { age: 4.5, rate: 1, ice: false, gravity: 0.006 };
  it('as many as its surface\'s age makes them (the Moon\'s chronology): 0.0008 over 1 km a km² for 1 Gyr, 0.005 for 3.5, 0.06 for 4', () => {
    expect(craters1km(1)).toBeCloseTo(0.0008, 4);
    expect(craters1km(3.5)).toBeCloseTo(0.005, 3);
    expect(craters1km(4)).toBeCloseTo(0.06, 2);
    // (Larger ones as D^-2, smaller as D^-3, never past the equilibrium 0.08/D².)
    expect(cratersOver(10, { age: 3.5, rate: 1 })).toBeCloseTo(craters1km(3.5) / 100, 8);
    expect(cratersOver(0.01, { age: 3.5, rate: 1 })).toBeCloseTo(0.08 / 0.0001, 6);
    expect(cratersOver(0.5, { age: 1, rate: 1 })).toBeCloseTo(craters1km(1) / 0.125, 8);
  });

  it('an old rock covered with them, a young one hardly; its system\'s rate counting, a giant\'s moons more', () => {
    const many = rockShape(9, 11_000, old).craters.length;
    const few = rockShape(9, 11_000, { ...old, age: 0.8 }).craters.length;
    expect(many).toBeGreaterThan(100);
    expect(few).toBeLessThan(10);
    for (let s = 1; s < 40; s++) {
      const r = rockSurface(s, 5, { age: 4, giant: false, ice: false, gravity: 0.01 }).rate;
      expect(r).toBeGreaterThanOrEqual(0.3);
      expect(r).toBeLessThanOrEqual(3);
      const g = rockSurface(s, 5, { age: 4, giant: true, ice: false, gravity: 0.01 }).rate / r;
      expect(g).toBeGreaterThanOrEqual(2);
      expect(g).toBeLessThanOrEqual(4);
    }
    // (Its finer ones too: their cells as full as its age makes them.)
    const fine = rockShape(9, 11_000, { ...old, age: 0.8 }).fine.fill;
    // (The smallest at the equilibrium on both: a few hundred million years are enough for them.)
    rockShape(9, 11_000, old).fine.fill.forEach((f, o) => expect(f).toBeGreaterThanOrEqual(fine[o]!));
    expect(rockShape(9, 11_000, old).fine.fill[0]).toBeGreaterThan(fine[0]!);
    expect(fine).toHaveLength(CRATER_SIZES.count);
  });

  it('on its mesh from 0.07 of its radius wide; finer, its light\'s, from 12 cells a radius: no size left between', () => {
    const shape = rockShape(9, 11_000, old);
    const smallest = Math.min(...shape.craters.map((k) => 2 * k.wide));
    expect(smallest).toBeGreaterThanOrEqual(MESH_CRATERS_FROM - 1e-9);
    // (The light's largest: 0.49 of a cell's radius, two of them across, a twelfth of its radius a cell.)
    expect((2 * 0.49) / CRATER_SIZES.first).toBeGreaterThan(MESH_CRATERS_FROM);
    expect(source('glRock.ts')).toContain('float f = 12.0 * pow(4.0, float(o));');
  });

  it('a fresh one\'s bowl a fifth of its diameter deep, its rim 0.036 of it (Pike); worn ones shallower; on ice flatter', () => {
    const shape = rockShape(9, 11_000, old);
    const ratios = shape.craters.map((k) => k.deep / (2 * k.wide));
    expect(Math.max(...ratios)).toBeCloseTo(0.2, 6);
    expect(Math.min(...ratios)).toBeLessThan(0.1);
    for (const k of shape.craters) expect(k.rim / k.deep).toBeCloseTo(0.18, 6);
    const ice = rockShape(9, 11_000, { ...old, ice: true });
    expect(Math.max(...ice.craters.map((k) => k.deep / (2 * k.wide)))).toBeCloseTo(0.14, 6);
    expect(source('glRock.ts')).toContain('float deep = 0.4 * r * worn * u_soft, rim = 0.18 * deep;');
    // (On a surface younger than rays last, none worn yet; on an old one its larger ones mostly.)
    expect(rockShape(9, 11_000, { ...old, age: 0.6 }).fine.wear.every((w) => w < 1e-6)).toBe(true);
    expect(rockShape(9, 11_000, old).fine.wear[0]).toBeGreaterThan(0.5);
    // (Few of the small ones' rays, however many are young.)
    expect(Math.max(...rockShape(9, 11_000, old).fine.young)).toBeLessThanOrEqual(0.3);
  });

  it('complex past 3 km over its pull in g (half on ice): a flat floor, a central peak, shallower for its size', () => {
    // (A 290 km ice moon, some 0.1 m/s²: complex past some 150 km.)
    const shape = rockShape(4, 290_000, { age: 4.5, rate: 3, ice: true, gravity: 0.1 });
    const complex = shape.craters.filter((k) => k.complex);
    const simple = shape.craters.filter((k) => !k.complex);
    expect(complex.length).toBeGreaterThan(0);
    for (const k of complex) expect(2 * k.wide * 290).toBeGreaterThan((1.5 * 9.80665) / 0.1);
    expect(Math.max(...complex.map((k) => k.deep / (2 * k.wide)))).toBeLessThan(Math.max(...simple.map((k) => k.deep / (2 * k.wide))));
    // (On Phobos's pull none: its largest would be some 5,000 km.)
    expect(rockShape(9, 11_000, old).craters.some((k) => k.complex)).toBe(false);
  });

  it('its young ones bright with rays for a billion years: the smaller, the more of them young; all of a surface younger than that', () => {
    expect(RAYS_LAST).toBe(1);
    expect(youngShare(0.01, old)).toBeGreaterThan(youngShare(0.1, old));
    expect(youngShare(0.1, old)).toBeGreaterThan(youngShare(1, old));
    expect(youngShare(1, { age: 0.6, rate: 1 })).toBeCloseTo(1, 6);
    const rock = source('glRock.ts');
    // (Each ray within a coarse cell of its crater's middle: never cut where the cells meet.)
    expect(rock).toContain('float far = min(3.0 + 6.0 * hr.y, 0.98 / r);');
    expect(rock).toContain('if (d * r >= 1.0) continue;');
    // (Round on its own ground, not by their angle from its middle.)
    expect(rock).toContain('slope += shows * (craters(v_body, f, u_fill[o], u_wear[o]) + young(v_body, f, u_young[o], b));');
  });
});

describe('where it is drawn and what hides it', () => {
  it('its ground under a place, in the frame it is kept in: by its body\'s ways there', () => {
    const shape = rockShape(3, 15_000);
    // (Its body turned a quarter about z: its own x the frame's y.)
    const rows: V3[] = [[0, 1, 0], [-1, 0, 0], [0, 0, 1]];
    const centre: V3 = [1e8, 0, 0];
    expect(rockGround(shape, rows, centre, [1e8, 5e4, 0])).toBeCloseTo(rockRadius(shape, [1, 0, 0]), 6);
  });

  it('placed on the chart from where both are known, by the chart\'s ways there: what is near drawn as it is', () => {
    const frame: V3[] = [[0, 0, -1], [1, 0, 0], [0, -1, 0]];
    const anchor = { land: [7e6, 0, 0] as V3, chart: [100, 600_000, -40] as V3, frame };
    const at = inChart(anchor, [7e6 + 1000, 20, -30]);
    expect(at).toEqual([100 + 30, 600_000 + 1000, -40 - 20]);
    expect(wayInChart(frame, [1, 0, 0])).toEqual([0, 1, 0]);
  });

  it('a nearer body covering some of it leaves it to the sky\'s disc; one beside it, or behind it, does not', () => {
    const rock = { at: [0, 0, 1e7] as V3, reach: 12_000 };
    expect(rockCovered([0, 0, 0], rock, [{ at: [0, 0, 5e6], radius: 3e6 }])).toBe(true);
    expect(rockCovered([0, 0, 0], rock, [{ at: [4e6, 0, 5e6], radius: 3e6 }])).toBe(false);
    expect(rockCovered([0, 0, 0], rock, [{ at: [0, 0, 2e7], radius: 3e6 }])).toBe(false);
    // (Its edge only behind the body's: covered too.)
    expect(rockCovered([0, 0, 0], rock, [{ at: [3.004e6, 0, 5e6], radius: 3e6 }])).toBe(true);
  });
});

describe('landed on in its own pull', () => {
  // (A Phobos: 11 km, as dense as it, some 0.006 m/s² at its ground.)
  const shape = rockShape(23, 11_000);
  const mu = 6.674e-11 * (4 / 3) * Math.PI * 11_000 ** 3 * 1_860;
  const ground = (way: readonly number[]) => rockRadius(shape, way);
  // (A level place of it to come down on: the levelest of some, its ground within a few metres round as high; a fresh crater's wall, some 45°, the
  // jumper would tip on, its legs alone touching.)
  const steep = (w: V3) => {
    const t1 = [w[1], -w[0], 0].map((c) => c / Math.hypot(w[1], w[0])) as V3;
    const t2: V3 = [w[1] * t1[2] - w[2] * t1[1], w[2] * t1[0] - w[0] * t1[2], w[0] * t1[1] - w[1] * t1[0]];
    const r0 = ground(w);
    return Math.max(...[t1, t2].flatMap((t) => [1, -1].map((k) => Math.abs(ground(w.map((c, i) => c * r0 + k * 6 * t[i]!) as V3) - r0) / 6)));
  };
  const u = Array.from({ length: 400 }, (_, i) => wayOf((i % 20 + 0.5) / 20, (Math.floor(i / 20) + 0.5) / 20)).reduce((a, b) => (steep(b) < steep(a) ? b : a));
  const body = (): Body => ({ at: [0, 0, 0], v: [0, 0, 0], q: [1, 0, 0, 0], w: [0, 0, 0], on: false, drive: 0, asleep: false, touching: false, flies: false, pods: { at: 0, speed: 0 } });
  const world = { gravity: mu / 11_000 ** 2, radius: 11_000, spin: [0, 0, 0] as V3, top: 0, shape: ground };

  it('its pull some six thousandths of a metre a second each second at its ground, as Phobos\'s: the jumper\'s legs never softer than on the Moon', () => {
    expect(world.gravity).toBeGreaterThan(0.004);
    expect(world.gravity).toBeLessThan(0.008);
    expect(GEAR_LEAST).toBe(1.62);
    expect(source('jumperFly.ts')).toContain('const k = (m * Math.max(g, GEAR_LEAST)) / FEET.length / SINKS;');
  });

  const upright = (): [number, number, number, number] => {
    const L = levelFrame(u);
    const k = 2 * Math.sqrt(1 + L[0]![0]! + L[1]![1]! + L[2]![2]!);
    return [k / 4, (L[1]![2]! - L[2]![1]!) / k, (L[2]![0]! - L[0]![2]!) / k, (L[0]![1]! - L[1]![0]!) / k];
  };

  it('come down on it under power, in hover, it slows over its ground and rests on it where it is: not on a ball round it, nor through it', () => {
    const g0 = ground(u);
    let a: Aloft = { p: u.map((c) => c * (g0 + 5)) as V3, v: [0, 0, 0], q: upright(), w: [0, 0, 0] };
    let b: Body = { ...body(), on: true, drive: 1 };
    // (Asked down till it touches, then nothing.)
    for (let t = 0; t < 60; t += 0.05) ({ body: b, aloft: a } = flownAloft(b, a, t < 30 && !b.touching ? { ...NOTHING, lift: -0.15 } : NOTHING, world, levelFrame, 0.05));
    const g = ground(a.p);
    expect(b.touching).toBe(true);
    // (Its body's point over its ground by its legs, give or take.)
    expect(Math.hypot(...a.p) - g).toBeGreaterThan(0.2);
    expect(Math.hypot(...a.p) - g).toBeLessThan(1.5);
    expect(Math.hypot(...a.v)).toBeLessThan(0.01);
    // (Where it is not the ball's: its ground there is not its mean radius.)
    expect(Math.abs(g - 11_000)).toBeGreaterThan(20);
  });

  it('powered off, coming down on it at a walking pace, it hops as one would there, as Philae did on its comet: never through it, never off it', () => {
    const g0 = ground(u);
    let a: Aloft = { p: u.map((c) => c * (g0 + 5)) as V3, v: u.map((c) => -c) as V3, q: upright(), w: [0, 0, 0] };
    let b = body();
    let [low, high] = [Infinity, 0];
    for (let t = 0; t < 120; t += 0.05) {
      ({ body: b, aloft: a } = flownAloft(b, a, NOTHING, world, levelFrame, 0.05));
      const h = Math.hypot(...a.p) - ground(a.p);
      [low, high] = [Math.min(low, h), Math.max(high, h)];
    }
    expect(low).toBeGreaterThan(0);
    expect(high).toBeLessThan(10);
  });

  it('powered off over it, it falls to it as slowly as its pull has it; a hard push sends it off', () => {
    const g0 = ground(u);
    let a: Aloft = { p: u.map((c) => c * (g0 + 100)) as V3, v: [0, 0, 0], q: [1, 0, 0, 0], w: [0, 0, 0] };
    let b = body();
    for (let t = 0; t < 20; t += 0.5) ({ body: b, aloft: a } = flownAloft(b, a, NOTHING, world, levelFrame, 0.5));
    // (In 20 s, some 1.2 m: half its pull's, times the square of the time.)
    expect(g0 + 100 - Math.hypot(...a.p)).toBeCloseTo(0.5 * (mu / (g0 + 100) ** 2) * 400, 0);
    // (Its escape speed there some 11 m/s: at 15 m/s outward it is gone.)
    let c: Aloft = { p: u.map((x) => x * (g0 + 100)) as V3, v: u.map((x) => x * 15) as V3, q: [1, 0, 0, 0], w: [0, 0, 0] };
    for (let t = 0; t < 3600; t += 10) ({ aloft: c } = flownAloft(body(), c, NOTHING, world, levelFrame, 10));
    expect(Math.hypot(...c.p)).toBeGreaterThan(40_000);
  });
});

describe('so in the page', () => {
  const trial = source('CameraTrial.tsx');
  const gl = source('glTrial.ts');

  it('each small moon its shape from its own seed, flown over by its ground, kept from by it, its height over it on the HUD', () => {
    expect(trial).toContain("const surface = rockSurface(SYSTEM_SEED, seed, { age: rockSystem!.star.age, giant: round === 'giant' || giant(round), ice: m.surface === 'ice' || m.surface === 'haze', gravity: (GM_EARTH * m.mass) / m.radius ** 2 });");
    expect(trial).toContain('rockShapes.set(m.id, (shape = rockShape(seed, m.radius, surface)));');
    expect(trial).toContain("const rock = rockUnder('land', heavens);");
    expect(trial).toContain('const rock = rockUnder(by.key, heavens);');
    expect(trial.match(/step, \{ fastest: shipSpace\?\.most, closes: closing\(byMoon\) \}, rock \?\? undefined\)/g)).toHaveLength(2);
    expect(trial).toContain('const out = keptOut(aloft.p, aloft.v, keptFrom(others, near.map((b) => b.key), byMoon?.key, aloft.p, rock));');
    expect(trial).toContain('const out = keptOut(f.p, f.v, keptFrom(others, near.map((b) => b.key), byMoon?.key, f.p, rock));');
    expect(trial).toContain('over: Math.hypot(...overMoon.off) - (shipRock ? shipRock(overMoon.off) : overMoon.c.radius)');
  });

  it('drawn from out of the air, placed from the jumper, as long as nothing nearer covers it; its disc then left out of the sky', () => {
    expect(trial).toContain('const rocks = eye.y > ROCKS_OVER * BODY.scaleHeight * 1000 ? rocksSeen(heavensFor(beat), eyeLand, rockAnchor) : [];');
    expect(trial).toContain('if (rockCovered(eye, { at: b.at, reach }, others)) return [];');
    expect(gl).toContain('this.sky.apart = new Set([...rocks.map((r) => r.id), ...others.map((o) => o.of.id)]);');
    expect(source('glSky360.ts')).toContain('const planets = (sky.planets ?? []).filter((p) => p.moon === undefined || !this.apart.has(p.moon)).slice(0, PLANETS);');
  });

  it('its time on the graphics card counted with the sky\'s, never within the sky\'s own timing (cardTimer.ts: one timer at a time)', () => {
    expect(gl).toMatch(/this\.timer\?\.begin\('sky'\);\n    \(this\.rockR \?\?= new RockRenderer\(this\.gl\)\)\.draw\([^\n]*\n    this\.timer\?\.end\('sky'\);/);
    // (Each place it is drawn from out of any 'sky' pair: every begin('sky') closed before the next rock.)
    const pairs = gl.split("this.timer?.begin('sky');").slice(1).map((after) => after.slice(0, after.indexOf("this.timer?.end('sky');")));
    for (const inside of pairs) expect(inside).not.toContain('this.drawRock(');
  });

  it('its relief finer than its mesh by its light alone, never by moving it', () => {
    const rock = source('glRock.ts');
    expect(rock).toContain('vec3 lit_n = normalize(n - u_turn * across);');
    expect(rock).toContain('gl_Position = u_see * vec4(a_at, 1.0);');
  });
});
