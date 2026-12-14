// The puddle jumper under Newton's out of the air (docs/jumper-plan/12 phase 1; jumperFly.ts chartField, flownAloft, apsesOf; CameraTrial.tsx and the
// renderer read as text, they need a page): ballistic or in orbit powered off, its drive meeting the same pull powered, kept from the planet's middle high up.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { aloftOf, apsesOf, chartField, chartOf, flown, flownAloft, quatOf, spun, type Aloft, type Body } from '../src/tuner/camera/jumperFly.ts';
import { AIR_EDGE, airSpeedOf, SPACE_SHARE, spaceFrom } from '../src/tuner/camera/airSpeed.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
type V3 = [number, number, number];
const R = 6_371_000;
const g = 9.81;
const MU = g * R * R;
const NOTHING = { forward: 0, strafe: 0, lift: 0, throttle: 0, yaw: 0, pitch: 0, roll: 0 } as const;
const body = (at: V3, v: V3, on = false): Body => ({ at, v, q: [1, 0, 0, 0], w: [0, 0, 0], on, drive: on ? 1 : 0, asleep: false, touching: false, flies: false, pods: { at: 0, speed: 0 } });
const unit = (v: readonly number[]): V3 => {
  const l = Math.hypot(v[0]!, v[1]!, v[2]!);
  return [v[0]! / l, v[1]! / l, v[2]! / l];
};
const cross = (a: readonly number[], b: readonly number[]): V3 => [a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!];
/** A frame level where it is, as globe.ts frameAt lays one: its right, up and back. */
const frameAt = (up: readonly number[]): V3[] => {
  const u = unit(up);
  const right = unit(cross(Math.abs(u[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0], u).map((c) => -c));
  return [right, u, cross(right, u)];
};
const NO_GROUND = { gravity: g, ground: () => -1e15 };

describe('the jumper under Newton\'s (docs/jumper-plan/12 phase 1)', () => {
  it('on the chart, going round fast enough keeps its height powered off; slower, it falls', () => {
    const high = 50_000;
    // (The chart's ways across in arcs at its radius: as fast there, a little less than its true speed so high.)
    const circular = Math.sqrt(MU / (R + high)) * (R / (R + high));
    let b = body([0, high, 0], [0, 0, -circular]);
    const field = chartField(g, R);
    for (let t = 0; t < 120; t += 1 / 60) b = flown(b, NOTHING, { ...NO_GROUND, field }, 1 / 60);
    expect(Math.abs(b.at[1] - high)).toBeLessThan(200);
    expect(Math.hypot(b.v[0], b.v[2])).toBeCloseTo(circular, -1);
    let slow = body([0, high, 0], [0, 0, -0.8 * circular]);
    for (let t = 0; t < 120; t += 1 / 60) slow = flown(slow, NOTHING, { ...NO_GROUND, field }, 1 / 60);
    expect(slow.at[1]).toBeLessThan(high - 10_000);
    // (Straight up, no faster: it falls back as the square of how far it is.)
    const up = flown(body([0, 0, 0], [0, 0, 0]), NOTHING, { ...NO_GROUND, field }, 1);
    expect(up.v[1]).toBeCloseTo(-g, 2);
  });

  it('powered, its drive meets the same pull: hovering it holds its height, fast or slow', () => {
    for (const v of [0, 300, 7000]) {
      let b = body([0, 2000, 0], [0, 0, -v], true);
      for (let t = 0; t < 5; t += 1 / 60) b = flown(b, { ...NOTHING, throttle: 0 }, { ...NO_GROUND, field: chartField(g, R) }, 1 / 60);
      expect(Math.abs(b.at[1] - 2000)).toBeLessThan(1);
    }
  });

  it('feels the planet turning under it: thrown outward at the equator, pushed aside as it goes', () => {
    const w = 7.29e-5;
    const out = spun([0, w, 0], [0, 0, 0], [R, 0, 0]);
    expect(out[0]).toBeCloseTo(w * w * R, 9);
    // (Coriolis's: -2 Ω × v.)
    const aside = spun([0, w, 0], [0, 0, -1000], [0, 0, 0]);
    expect(aside[0]).toBeCloseTo(2 * w * 1000, 9);
    expect(aside[2]).toBeCloseTo(0, 12);
    // (On the chart, at rest at the equator, its pull a little less by it.)
    const there = chartField(g, R, [0, 0, w])([0, 0, 0], [0, 0, 0]);
    expect(there[1]).toBeCloseTo(-g + w * w * R, 6);
  });

  it('kept from the planet\'s middle high up: goes round once and comes back where it was, its orbit as Kepler has it', () => {
    const r = R + 300_000;
    const circular = Math.sqrt(MU / r);
    let a: Aloft = { p: [0, r, 0], v: [circular, 0, 0], q: [1, 0, 0, 0], w: [0, 0, 0] };
    let b = body([0, 0, 0], [0, 0, 0]);
    const period = (2 * Math.PI * r) / circular;
    const dt = 1 / 30;
    for (let t = 0; t < period; t += dt) ({ body: b, aloft: a } = flownAloft(b, a, NOTHING, { gravity: g, radius: R, spin: [0, 0, 0] }, frameAt, dt));
    expect(Math.hypot(...a.p) - r).toBeLessThan(2000);
    expect(Math.hypot(a.p[0], a.p[1] - r, a.p[2])).toBeLessThan(30_000);
    const apses = apsesOf(a.p, a.v, g, R);
    expect(apses.apo).toBeCloseTo(300_000, -4);
    expect(apses.peri).toBeCloseTo(300_000, -4);
    // (Still, it falls: its lowest under the ground; going off for good, no highest.)
    expect(apsesOf([0, r, 0], [0, 0, 0], g, R).peri).toBeLessThan(0);
    expect(apsesOf([0, r, 0], [0, 0, 0], g, R).apo).toBeCloseTo(300_000, 3);
    expect(apsesOf([0, r, 0], [Math.SQRT2 * circular * 1.01, 0, 0], g, R).apo).toBe(Infinity);
  });

  it('crosses from the chart to the planet\'s middle and back as it was: its place, its speed, its turn', () => {
    const up = unit([0.2, 0.9, -0.3]);
    const f = frameAt(up);
    const b: Body = { ...body([10, 100_500, -20], [120, -30, 7000]), q: quatOf(unit([1, 0.2, 0]), unit([-0.2, 1, 0]), [0, 0, 1]), w: [0.01, 0.02, 0.03] };
    const a = aloftOf(b, up, f, R);
    expect(Math.hypot(...a.p)).toBeCloseTo(R + 100_500, 6);
    const back = chartOf(b, a, 10, -20, f, R);
    for (const i of [0, 1, 2]) expect(back.v[i]).toBeCloseTo(b.v[i]!, 9);
    for (const i of [0, 1, 2, 3]) expect(Math.abs(back.q[i]!)).toBeCloseTo(Math.abs(b.q[i]!), 9);
    expect(back.at[1]).toBeCloseTo(100_500, 6);
  });

  it('finds where space begins by its world\'s size and its air: the top of its air, or a share of its radius', () => {
    const earth = airSpeedOf({ pressure: 1, gases: { n2: 0.78, o2: 0.21, ar: 0.01, co2: 0, ch4: 0, h2o: 0, so2: 0 }, dust: 0, haze: 0, clouds: 0.5 }, 15, 8.5);
    expect(spaceFrom(earth, R) / 1000).toBeCloseTo((8.5 * Math.log(1013.25 / AIR_EDGE)), 6);
    expect(spaceFrom(earth, R)).toBeGreaterThan(95_000);
    const venus = airSpeedOf({ pressure: 90, gases: { n2: 0.035, o2: 0, ar: 0, co2: 0.965, ch4: 0, h2o: 0, so2: 0 }, dust: 0, haze: 0, clouds: 1 }, 460, 15.9);
    expect(spaceFrom(venus, 6_052_000)).toBeGreaterThan(240_000);
    // (Airless, by its size alone: a small moon's far lower than an Earth's.)
    expect(spaceFrom(null, R)).toBeCloseTo(SPACE_SHARE * R, 6);
    expect(spaceFrom(null, 1_000_000)).toBe(15_000);
  });

  it('flies so in the page: no cap but its air\'s, kept from the middle from ORBIT_FROM, seen from as the free camera is, its orbit in its HUD', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('ship = flownBody(ship, asks, { gravity, ground: groundAt, radio: radioAt, sea: planet().sea, air, field: chartField(gravity, RADIUS, outOf(frameAt(up), spin)) }, dt * slow);');
    expect(trial).not.toContain('orbit: orbitOf(gravityHere() * G, RADIUS), sea');
    // (From where space begins over its world, by its size and its air: airSpeed.ts spaceFrom.)
    expect(trial).toContain('const space = planet().sea + spaceFrom(airHere(), RADIUS);');
    expect(trial).toContain('if (ship.at[1] > space && !ship.touching) {');
    expect(trial).toContain('if (Math.hypot(...aloft.p) - RADIUS < space * (1 - ALOFT_BACK)) aloft = null;');
    expect(trial).toContain('const shipHigh = !free && piloted && piloted.y - groundUnder(piloted.x, piloted.z) > JUMPER_ALOFT');
    expect(trial).toContain('globe, near: 0.08 } : null,');
    expect(trial).toContain('close: !free && !shipHigh && (rig.far < 3.4 || reaches > 0) && rig.map < 0.02,');
    expect(trial).toContain('eyeNow.current = { time, at: free && craft ? craft.at : shipAt,');
    expect(trial).toContain('apses: apsesNow(ship, aloft, spinOf(latest.current.clock))');
    expect(source('glTrial.ts')).toContain('aloft ? (aloft.near ?? Math.max(0.5, 0.03 * aloft.high)) : 0.5');
    expect(source('JumperHud.tsx')).toContain("{['SPD', 'ALT', 'RAD', 'AIR', 'G', 'THR', 'ORB'].map((name, i) => (");
  });
});
