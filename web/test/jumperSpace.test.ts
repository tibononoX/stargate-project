// The puddle jumper under Newton's out of the air (docs/jumper-plan/12 phase 1; jumperFly.ts chartField, flownAloft, apsesOf; CameraTrial.tsx and the
// renderer read as text, they need a page): ballistic or in orbit powered off, its drive meeting the same pull powered, kept from the planet's middle high up.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { aloftOf, apsesOf, chartField, chartOf, flown, flownAloft, quatOf, spun, type Aloft, type Body } from '../src/tuner/camera/jumperFly.ts';
import { AIR_EDGE, airSpeedOf, SPACE_SHARE, spaceFrom } from '../src/tuner/camera/airSpeed.ts';
import { FLIGHT, GUARD, closingAt, limitsAt, waysIn } from '../src/tuner/camera/jumperFly.ts';
import { GM_EARTH, KEPT_OVER, SPACE_BLEND, aloftOfFar, driveTo, farOf, keptOut, levelFrame, noseOf, ownMost, pullOf, rebased, spaceShare, sunShown } from '../src/tuner/camera/jumperSpace.ts';
import { CRUISE_TOP, mostAt, type Body as SpaceBody } from '../src/tuner/camera/space.ts';
import { MATCHING_LEAST, hudOf, matchingOf } from '../src/tuner/camera/jumperHud.ts';
import { worldUrl } from '../src/tuner/camera/voyage.ts';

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
const close3 = (a: readonly number[], b: readonly number[], d: number) => [0, 1, 2].forEach((i) => expect(Math.abs(a[i]! - b[i]!)).toBeLessThan(d * Math.max(1, Math.abs(b[i]!))));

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
    expect(trial).toContain('ship = flownBody(ship, asks, { gravity, ground: groundAt, radio: radioAt, sea: planet().sea, air, top, field: chartField(gravity, RADIUS, outOf(frameAt(up), spin)) }, step);');
    expect(trial).not.toContain('orbit: orbitOf(gravityHere() * G, RADIUS), sea');
    // (From where space begins over its world, by its size and its air: airSpeed.ts spaceFrom.)
    expect(trial).toContain('const space = planet().sea + spaceFrom(airHere(), RADIUS);');
    expect(trial).toContain('if (ship.at[1] > space && !ship.touching) {');
    expect(trial).toContain('if (!shipFar && r - RADIUS < space * (1 - ALOFT_BACK)) [aloft, drivePart, shipSpace] = [null, 0, null];');
    expect(trial).toContain('const shipHigh = !free && piloted && piloted.y - groundUnder(piloted.x, piloted.z) > JUMPER_ALOFT');
    expect(trial).toContain('globe, near: 0.08 } : null,');
    expect(trial).toContain('close: !free && !shipHigh && (rig.far < 3.4 || reaches > 0) && rig.map < 0.02,');
    expect(trial).toContain('eyeNow.current = { time, at: free && craft ? craft.at : shipAt,');
    expect(trial).toContain('apses: shipFar && farPull ? apsesOf(shipFar.p, shipFar.v, farPull.gravity, farPull.radius) : apsesNow(ship, aloft, spinOf(latest.current.clock))');
    expect(source('glTrial.ts')).toContain('aloft ? (aloft.near ?? Math.max(0.5, 0.03 * aloft.high)) : 0.5');
    // (On the HUD on its dashboard, ORB in the air's place out of the air, MAX in the place of its height over the land in space mode: hudPicture.ts.)
    expect(source('hudPicture.ts')).toContain("most ? ['MAX', most] : ['RAD', high(hud.radio)], orbit ? ['ORB', orbit] : ['AIR', air]");
  });
});

describe('the jumper in space mode (docs/jumper-plan/12 phase 2)', () => {
  const close = (a: readonly number[], b: readonly number[], d: number) => [0, 1, 2].forEach((i) => expect(Math.abs(a[i]! - b[i]!)).toBeLessThan(d));

  it('its own speed grows no further past the top of its air: flight mode\'s limits there, its least too', () => {
    const top = 98_000;
    const lim = limitsAt(FLIGHT, 0, top, 1);
    expect(ownMost(top)).toBe(lim.forward);
    let far = body([0, 0, 0], [0, 0, 0], true);
    far = { ...far, flies: true, pods: { at: 1, speed: 0 } };
    // (Out there, far over the top, its throttle at nothing still asks no more than its least at the top.)
    const next = flown({ ...far, at: [0, 5e6, 0] }, { ...NOTHING }, { ...NO_GROUND, field: () => [0, 0, 0], top }, 5);
    expect(Math.hypot(...next.v)).toBeLessThanOrEqual(lim.least * 1.001);
    expect(lim.least).toBeLessThan(lim.forward);
  });

  it('its drive comes in from the top of its air to as high again, by its throttle, past its own most: no step', () => {
    const top = 100_000;
    expect(spaceShare(top, top)).toBe(0);
    expect(spaceShare(top + SPACE_BLEND * top, top)).toBe(1);
    expect(spaceShare(top + 1, top)).toBeLessThan(1e-6);
    expect(spaceShare(top * 1.5, top)).toBeCloseTo(0.5, 9);
    expect(driveTo(1, 0, 1e6, 3e4)).toBe(0);
    expect(driveTo(1, 1, 2e4, 3e4)).toBe(0);
    expect(driveTo(0.5, 1, 1e6, 3e4)).toBeCloseTo(0.5 * (1e6 - 3e4), 6);
    expect(driveTo(0, 1, 1e6, 3e4)).toBe(0);
  });

  it('the most the bodies allow grows as it gets away from them, as the free camera\'s Supercruise\'s', () => {
    const home: SpaceBody = { key: 'home', kind: 'home', at: [0, 0, 0], radius: R, mass: 1, sphere: 1e9 };
    const sun: SpaceBody = { key: 'sun', kind: 'sun', at: [1.5e11, 0, 0], radius: 7e8, mass: 333_000, sphere: Infinity };
    const out = (h: number) => mostAt([home, sun], [0, R + h, 0], [0, 1, 0]).most;
    expect(out(1e6)).toBeLessThan(out(1e7));
    expect(out(1e7)).toBeLessThan(out(1e8));
    expect(mostAt([home, sun], [0, R + 1e6, 0], [0, -1, 0]).most).toBeLessThan(out(1e6));
    expect(out(1e15)).toBeLessThanOrEqual(CRUISE_TOP);
  });

  it('out past 30 radii kept as the stars see it, and back as it was, the planet turning under it', () => {
    const axes = [unit([0.8, 0.6, 0]), unit([-0.6, 0.8, 0]), [0, 0, 1]] as V3[];
    const spin: V3 = [0, 7e-3, 0];
    const a: Aloft = { p: [3e7, 2e8, -1e7], v: [100, -2000, 50], q: quatOf(unit([1, 0.3, 0]), unit([-0.3, 1, 0]), [0, 0, 1]), w: [0.01, 0, 0.02] };
    const f = farOf(a, axes, spin);
    expect(f.of).toBe('home');
    expect(Math.hypot(...f.p)).toBeCloseTo(Math.hypot(...a.p), 3);
    const back = aloftOfFar(f, axes, spin);
    close(back.p, a.p, 1e-6);
    close(back.v, a.v, 1e-6);
    close(back.w, a.w, 1e-9);
    close(noseOf(back.q), noseOf(a.q), 1e-9);
    // (A place still in the land's frame is going round with it as the stars see it.)
    const still = farOf({ ...a, v: [0, 0, 0] }, axes, spin);
    expect(Math.hypot(...still.v)).toBeCloseTo(Math.hypot(...cross(spin, a.p)), 3);
    // (Kept from another body: its place from that one's middle, its speed as it was.)
    const moon: V3 = [1e8, 0, 0];
    const by = rebased(f, 'moon', [0, 0, 0], moon, axes);
    const there = aloftOfFar({ ...by, p: by.p }, axes, [0, 0, 0]);
    close(there.p, [a.p[0] - moon[0], a.p[1], a.p[2]], 1e-4);
    expect(by.v).toEqual(f.v);
    close(noseOf(a.q), waysIn(a.q).nose, 1e-12);
  });

  it('out there it goes round the body that holds it by that body\'s own pull: a moon\'s by its mass', () => {
    const moon = { kind: 'moon' as const, mass: 0.0123, radius: 1_737_000 };
    const pull = pullOf(moon, 99, 99);
    expect(pull.gravity * pull.radius * pull.radius).toBeCloseTo(GM_EARTH * 0.0123, -6);
    expect(pullOf({ kind: 'home', mass: 1, radius: R }, g, R)).toEqual({ gravity: g, radius: R });
    // (Steps of 5 s, in forty: an orbit of two hours and more, quickly.)
    const r = 2e6;
    const v = Math.sqrt((pull.gravity * pull.radius ** 2) / r);
    let a: Aloft = { p: [r, 0, 0], v: [0, 0, v], q: [1, 0, 0, 0], w: [0, 0, 0] };
    let b = body([0, 0, 0], [0, 0, 0]);
    const period = (2 * Math.PI * r) / v;
    for (let t = 0; t < period; t += 5) ({ body: b, aloft: a } = flownAloft(b, a, NOTHING, { ...pull, spin: [0, 0, 0] }, levelFrame, 5));
    expect(Math.abs(Math.hypot(...a.p) - r)).toBeLessThan(r * 0.002);
    const f = levelFrame([0.3, -0.2, 0.9]);
    for (const x of f) expect(Math.hypot(...x)).toBeCloseTo(1, 12);
    expect(f[0]![0] * f[1]![0] + f[0]![1] * f[1]![1] + f[0]![2] * f[1]![2]).toBeCloseTo(0, 12);
  });

  it('the sun lights it from anywhere it sees the sun: nothing in the way, all of it; behind a planet, none; a small moon hides its share', () => {
    const sun = { at: [1.5e11, 0, 0] as V3, radius: 7e8 };
    const planet = { at: [0, 0, 0] as V3, radius: R };
    expect(sunShown([0, 1e10, 0], sun, [planet])).toBe(1);
    expect(sunShown([-2 * R, 0, 0], sun, [planet])).toBe(0);
    expect(sunShown([-2 * R, 1.2 * R, 0], sun, [planet])).toBe(1);
    // (A body beyond the sun, or behind it from the sun, hides nothing.)
    expect(sunShown([1e7, 0, 0], sun, [planet])).toBe(1);
    // (A small far moon right in front: no more than its own share of the disc.)
    const moon = { at: [1e9, 0, 0] as V3, radius: 1e6 };
    const shown = sunShown([0, 0, 0], sun, [moon]);
    const share = (Math.asin(1e6 / 1e9) / Math.asin(7e8 / 1.5e11)) ** 2;
    expect(shown).toBeCloseTo(1 - share, 6);
    // (The penumbra between: some.)
    const edge = sunShown([-2 * R, R, 0], sun, [planet]);
    expect(edge).toBeGreaterThanOrEqual(0);
    expect(edge).toBeLessThanOrEqual(1);
  });

  it('its HUD says SPACE out there, how fast with its drive, the most there and what holds it back', () => {
    const b = { ...body([0, 300_000, 0], [0, 0, 7000], true), flies: true, pods: { at: 1, speed: 0 } };
    const hud = hudOf(b, 300_000, 0, g, { throttle: 1, space: { drive: 1e6, most: 2e6, by: 'the planet' } });
    expect(hud.mode).toBe('SPACE');
    expect(hud.speed).toBeCloseTo(1e6 + 7000, 3);
    expect(hud.space).toEqual({ most: 2e6, by: 'the planet' });
    expect(hudOf(b, 300_000, 0, g, { throttle: 1 }).mode).toBe('FLIGHT');
    expect(hudOf({ ...b, flies: false }, 300_000, 0, g, { space: { drive: 0, most: 1, by: null } }).mode).toBe('HOVER');
    // (Its speed as it truly is, given: far out, not its arcs on the chart.)
    expect(hudOf(b, 300_000, 0, g, { seen: [0, 0, 9000] }).speed).toBeCloseTo(9000, 6);
  });

  it('flies so in the page: by itself out of the air, kept in the space frames past FAR_FROM, drawn and lit out there', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('drivePart = ship.on ? cruised(drivePart, ship.flies ? driveTo(throttle.set, share, most.most, ownMost(top)) : 0, step) : 0;');
    expect(trial).toContain('if (Math.hypot(...aloft.p) > FAR_FROM * RADIUS) [shipFar, farPull] = [farOf(aloft, heavens.axes, spin), { gravity, radius: RADIUS }];');
    expect(trial).toContain("if (f.of === 'home' && Math.hypot(...f.p) < FAR_TO * RADIUS) [shipFar, farPull] = [null, null];");
    expect(trial).toContain('if (holds.key !== f.of) f = rebased(f, holds.key, by.at, holds.at, heavens.axes);');
    expect(trial).toContain("shipSun = sunShown(aloft!.p, sunBody, bodies.filter((b) => b.kind !== 'sun' && b.kind !== 'star'));");
    expect(trial).toContain(', out: !!aloft, sun: shipSun } : null,');
    const gl = source('glTrial.ts');
    expect(gl).toContain('} else if (this.shipNow && isSeen(planes, this.shipNow.x, this.shipNow.y, this.shipNow.z, this.shipNow.r)) {');
    expect(gl).toContain('const k = (eye / Math.PI) * (v.sky.sunLight ?? 1) * (v.jumper?.sun ?? 1);');
    expect(gl).toContain('const light = v.jumper?.lit ?? v.light;');
    expect(source('jumperFly.ts')).toContain('const lim = limitsAt(f, high, Math.min(altitude, world.top ?? Infinity),');
  });
});

describe('the jumper never brakes at hundreds of G, never dives into the ground nor flies into a moon (docs/jumper-plan/12, the owner: "Fix all three")', () => {
  const flying = (b: Body): Body => ({ ...b, on: true, drive: 1, flies: true, pods: { at: 1, speed: 0 } });
  // (Its nose straight down: turned a quarter about its own x.)
  const DOWN = [Math.SQRT1_2, Math.SQRT1_2, 0, 0] as const;

  it('powered up at an orbit\'s speed in hover, it slows no harder than it bears, its height held', () => {
    let b: Body = { ...body([0, 300_000, 0], [8000, 0, 0], true) };
    let hardest = 0;
    for (let t = 0; t < 20; t += 1 / 30) {
      const was = b.v[0];
      b = flown(b, NOTHING, { ...NO_GROUND, field: chartField(g, R), top: 98_000 }, 1 / 30);
      hardest = Math.max(hardest, (was - b.v[0]) * 30);
    }
    expect(hardest).toBeLessThan(FLIGHT.bear * 9.81 * 1.05);
    expect(hardest).toBeGreaterThan(FLIGHT.bear * 9.81 * 0.8);
    expect(Math.abs(b.at[1] - 300_000)).toBeLessThan(50);
  });

  it('flown straight down from far out at full throttle, it slows in time and comes no lower than flight mode\'s 7 m', () => {
    expect(closingAt(100, 2)).toBeCloseTo(20, 9);
    expect(closingAt(-5, 2)).toBe(0);
    const brake = GUARD * FLIGHT.bear * 9.80665;
    let b = flying({ ...body([0, 0, 0], [0, 0, 0]), q: DOWN });
    expect(noseOf(b.q)[1]).toBeCloseTo(-1, 9);
    let a: Aloft = { p: [0, R + 5e6, 0], v: [0, -30_000, 0], q: DOWN, w: [0, 0, 0] };
    let lowest = Infinity;
    let fastest = 0;
    for (let t = 0; t < 1500; t += 0.25) {
      ({ body: b, aloft: a } = flownAloft(b, a, { ...NOTHING, throttle: 1 }, { gravity: g, radius: R, spin: [0, 0, 0], sea: 0, top: 98_000 }, frameAt, 0.25));
      const h = Math.hypot(...a.p) - R;
      lowest = Math.min(lowest, h);
      // (Never closing faster than it could stop from, once it has caught up with that from its 30 km/s at first.)
      if (t > 200 && h > 200) fastest = Math.max(fastest, -a.v[1] / closingAt(h, brake));
    }
    expect(lowest).toBeGreaterThan(5);
    expect(fastest).toBeLessThan(1.1);
    expect(Math.hypot(...a.v)).toBeLessThan(50);
  });

  it('flown at a moon, it slows as it nears it and never goes into it; carried into one, it is put back on its surface', () => {
    const moon = { at: [0, 0, 0] as V3, radius: 1_737_000 };
    let b = flying({ ...body([0, 0, 0], [0, 0, 0]), q: [1, 0, 0, 0] });
    let a: Aloft = { p: [0, 0, -5e7], v: [0, 0, 20_000], q: [1, 0, 0, 0], w: [0, 0, 0] };
    expect(noseOf(a.q)[2]).toBeCloseTo(1, 9);
    let nearest = Infinity;
    for (let t = 0; t < 3000; t += 0.5) {
      ({ body: b, aloft: a } = flownAloft(b, a, { ...NOTHING, throttle: 1 }, { gravity: 0, radius: R, spin: [0, 0, 0], bodies: [moon] }, levelFrame, 0.5));
      nearest = Math.min(nearest, Math.hypot(...a.p) - moon.radius);
    }
    expect(nearest).toBeGreaterThan(0);
    expect(Math.hypot(...a.v)).toBeLessThan(100);
    // (Into it: back on its surface, what took it in undone, what goes along kept.)
    const out = keptOut([0, 0, -1_000_000], [300, 0, 5000], [moon]);
    expect(out.hit).toBe(true);
    expect(Math.hypot(...out.p)).toBeCloseTo(moon.radius + KEPT_OVER, 3);
    expect(out.v).toEqual([300, 0, 0]);
    expect(keptOut([0, 0, -3e6], [0, 0, 5000], [moon]).hit).toBe(false);
  });

  it('so in the page: the other bodies about it given to its flight, kept out of them', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain("const others = moving('land', bodies.filter((b) => b.kind !== 'home').map((b) => ({ key: b.key, at: b.at, radius: b.radius })));");
    expect(trial).toContain('const out = keptOut(aloft.p, aloft.v, others);');
    expect(trial).toContain('const out = keptOut(f.p, f.v, others);');
    const fly = source('jumperFly.ts');
    expect(fly).toContain('for (const near of [{ way: [0, 1, 0] as V3, height: high - (b.flies ? f.high.from : 0), goes: 0 }, ...(world.bodies ?? []).map((o) => ({ ...o, height: o.height - f.high.from }))]) {');
    expect(fly).toContain('if (rise === -Infinity && strong > f.bear * G0) asked = add([0, 0, 0], asked, (f.bear * G0) / strong);');
    expect(source('JumperFlightTuner.tsx')).toContain("row('Pushes at most', f.bear, 1, 40, 0.5, 'g',");
  });
});

describe('the jumper flown to another planet and back (docs/jumper-plan/12 phase 3)', () => {
  const sys = (axes: readonly V3[], v: readonly number[]): V3 => [0, 1, 2].map((i) => axes[0]![i]! * v[0]! + axes[1]![i]! * v[1]! + axes[2]![i]! * v[2]!) as V3;

  it('handed from one page to the next as the stars see it: where it is from that planet, how fast, which way it faces', () => {
    // (The page left: its land's frame, the planet ahead where it is in it; the page arrived at: another land's frame, its own planet in its middle.)
    const left = [unit([0.8, 0.6, 0]), unit([-0.6, 0.8, 0]), [0, 0, 1]] as V3[];
    const there = [[0, 0, 1], [0.6, 0.8, 0], [-0.8, 0.6, 0]] as V3[];
    const ahead: V3 = [4e11, -2e11, 1e11];
    const a: Aloft = { p: [3.9e11, -1.95e11, 1.01e11], v: [1000, 2000, -500], q: quatOf(unit([1, 0.3, 0]), unit([-0.3, 1, 0]), [0, 0, 1]), w: [0, 0, 0.01] };
    const handed = rebased(farOf(a, left, [0, 0, 0]), 'planet6', [0, 0, 0], ahead, left);
    const arrived = aloftOfFar(handed, there, [0, 0, 0]);
    close3(sys(there, arrived.p), sys(left, a.p.map((c, i) => c - ahead[i]!)), 1e-3);
    close3(sys(there, arrived.v), sys(left, a.v), 1e-6);
    close3(sys(there, noseOf(arrived.q)), sys(left, noseOf(a.q)), 1e-9);
  });

  it('so in the pages: handed with its ship, taken as it was, seated as one was, none by the gate there; the next world\'s address keeps no trial start', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('const SHIP_CAME = BY_SHIP ? (KEPT?.jumper ?? null) : null;');
    expect(trial).toContain('const LANDED = BY_SHIP && !SHIP_CAME ? (KEPT?.space ?? null) : null;');
    expect(trial).toContain('let ship: Body | null = SHIP_CAME ? { ...bodyAt(parkedOn(groundAt)), asleep: false, touching: false } : !jumped && (GATED ||');
    expect(trial).toContain('const handedNow = SHIP_CAME && !shipOut ? ((ARRIVAL!.follow?.()?.jumper as JumperHanded | undefined) ?? SHIP_CAME) : null;');
    expect(trial).toContain("nearing(held.p, ways.nose, ways.up, viewWas, heavens, bodies, (to) => ({ flies: 0, pace: paceNow.current, cruise: null, wide: flyingNow.current, jumper: jumper(to) }), (to) => ({ jumper: jumper(to) }));");
    expect(trial).toContain('sitting = { t: 1, from: { at: { x: m.x, y: m.y, z: m.z, facing: m.facing }, hold: w.hold, feet: w.feet }, seat: seatOf(PLACES[SHIP_CAME.seat]!, levelOf(parked), STANDS, model.size, shift), place: SHIP_CAME.seat, view: SHIP_CAME.view };');
    expect(trial).toContain('} else nearing(craft.at, craft.ahead, craft.up, ask.view, heavens, bodies,');
    expect(worldUrl('http://x/tools/camera?seed=3&jumper&pilot&aloft=300&orbit=1&pitch=-90&aim=moon&near=5&still', 10)).toBe('http://x/tools/camera?seed=10&jumper=&pilot=');
    expect(source('voyage.ts')).toContain('near: number; jumper?: Handed };');
  });
});

describe('the HUD says when it matches the ground\'s turning (docs/jumper-plan/12; the owner: "Make sure the HUD notifies you when that happens")', () => {
  const spin: V3 = [0, 0, 3.5e-3];
  const r = R + 200_000;
  const bear = 12 * 9.80665;

  it('told while the ground goes fast against it and its drive pushes it the ground\'s way: how fast still, how long', () => {
    // (The ground there goes its x's other way, as fast as its turning times how far it is from the middle.)
    const ground = -spin[2] * r;
    expect(Math.abs(ground)).toBeGreaterThan(20_000);
    // (Come from space nearly still among the stars: as the land sees it, going as fast the other way; its drive at its most the ground's way.)
    const m = matchingOf([-ground * 0.9, -50, 0], [ground > 0 ? bear : -bear, 9.8, 0], spin, r, bear)!;
    expect(m.speed).toBeCloseTo(Math.abs(ground) * 0.9, 3);
    expect(m.seconds).toBeCloseTo((Math.abs(ground) * 0.9) / bear, 3);
  });

  it('not told where the ground turns slowly, once it is matched, nor when one flies against it oneself', () => {
    const ground = -spin[2] * r;
    const toward = ground > 0 ? 1 : -1;
    expect(matchingOf([-ground, 0, 0], [toward * bear, 0, 0], [0, 0, 1e-5], R, bear)).toBeNull();
    expect(matchingOf([-toward * (MATCHING_LEAST - 1), 0, 0], [toward * bear, 0, 0], spin, r, bear)).toBeNull();
    expect(matchingOf([-ground, 0, 0], [0, 9.8, 0], spin, r, bear)).toBeNull();
    // (Powered down: never.)
    const b = { ...body([0, 200_000, 0], [0, 0, 0]), on: false };
    expect(hudOf(b, 200_000, 0, g, { matching: { speed: 1, seconds: 1 } }).matching).toBeNull();
    expect(hudOf({ ...b, on: true }, 200_000, 0, g, { matching: { speed: 1, seconds: 1 } }).matching).toEqual({ speed: 1, seconds: 1 });
  });

  it('so in the page and its HUD; the land turned by its world\'s own day, not the game\'s sixty times faster one', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('matching: shipFar ? null : matchingNow(ship, aloft, spinOf(latest.current.clock)), top:');
    expect(trial).toContain('const day = (ENV.day.locked !== undefined ? yearOf(ENV, SEED).hours * 60 : ENV.day.minutes) * 60 * EARTH_PACE;');
    expect(trial).toContain('const w = ((BODY.retrograde ? -1 : 1) * 2 * Math.PI) / day;');
    // (On the HUD on its dashboard, across its frame under its panels: hudPicture.ts notice.)
    const hud = source('hudPicture.ts');
    expect(hud).toContain('  notice(c, hud, fill);');
    expect(hud).toContain('say(c, typed(`MATCHING GROUND SPIN · ${left}`, fill * 2), HUD_SIZE.w / 2, 314);');
  });
});
