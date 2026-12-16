// The puddle jumper under Newton's out of the air (docs/jumper-plan/12 phase 1; jumperFly.ts chartField, flownAloft, apsesOf; CameraTrial.tsx and the
// renderer read as text, they need a page): ballistic or in orbit powered off, its drive meeting the same pull powered, kept from the planet's middle high up.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { aloftOf, apsesOf, chartField, chartOf, flown, flownAloft, quatOf, spun, type Aloft, type Body } from '../src/tuner/camera/jumperFly.ts';
import { AIR_EDGE, SPACE_TIME, airLimit, airSpeedOf, spaceFrom, type AirSpeed } from '../src/tuner/camera/airSpeed.ts';
import { FLIGHT, GUARD, MOVING_NEAR, closingAt, limitsAt, orbitOf, waysIn } from '../src/tuner/camera/jumperFly.ts';
import { GM_EARTH, KEPT_OVER, MOON_REACH_LEAST, SPACE_BLEND, aloftOfFar, carriedBy, carriedV, carryOf, climbMost, closesAt, DRIVE_IN, drivenOn, driveTo, farOf, handedOver, handsAt, keptOut, levelFrame, moonMatching, moonReach, noseOf, ownMost, pullOf, rebased, movedBy, seenCarried, spaceMost, spaceShare, SPIN_NEAR, squared, starsWay, sunShown } from '../src/tuner/camera/jumperSpace.ts';
import { CRUISE_TOP, mostAt, type Body as SpaceBody } from '../src/tuner/camera/space.ts';
import { MATCHING_LEAST, MATCHING_LOW, hudOf, matchingOf } from '../src/tuner/camera/jumperHud.ts';
import { worldUrl } from '../src/tuner/camera/voyage.ts';
import { heavensAt } from '../src/tuner/camera/heavens.ts';
import { planetBody, seededPlanet } from '@stargate/shared';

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

  it('finds where space begins by its world\'s air, its pull and its land: the top of its air, never under a least height over its highest land by its gravity and its mass', () => {
    const earth = airSpeedOf({ pressure: 1, gases: { n2: 0.78, o2: 0.21, ar: 0.01, co2: 0, ch4: 0, h2o: 0, so2: 0 }, dust: 0, haze: 0, clouds: 0.5 }, 15, 8.5);
    const orbit = orbitOf(g, R);
    expect(spaceFrom(earth, orbit, 8000) / 1000).toBeCloseTo(8.5 * Math.log(1013.25 / AIR_EDGE), 6);
    expect(spaceFrom(earth, orbit, 8000)).toBeGreaterThan(95_000);
    const venus = airSpeedOf({ pressure: 90, gases: { n2: 0.035, o2: 0, ar: 0, co2: 0.965, ch4: 0, h2o: 0, so2: 0 }, dust: 0, haze: 0, clouds: 1 }, 460, 15.9);
    expect(spaceFrom(venus, orbitOf(8.87, 6_052_000))).toBeGreaterThan(240_000);
    // (Airless, as far as its orbital speed goes in so long, over its highest land (the owner, 2026-12-15: "a minimum height above the ground, calculated based
    // on the planet's gravity/mass"): the Moon's some 25 km; as wide but heavier, higher; none of its land taken off it.)
    expect(spaceFrom(null, orbit)).toBeCloseTo(SPACE_TIME * orbit, 6);
    const moon = orbitOf(1.62, 1_737_000);
    expect(spaceFrom(null, moon, 8000) / 1000).toBeCloseTo(24.8, 1);
    expect(spaceFrom(null, orbitOf(2 * 1.62, 1_737_000))).toBeCloseTo(Math.SQRT2 * spaceFrom(null, moon), 6);
    expect(spaceFrom(null, moon, -500)).toBe(spaceFrom(null, moon));
  });

  it('flies so in the page: no cap but its air\'s and where space mode takes over, kept from the middle from ORBIT_FROM, seen from as the free camera is, its orbit in its HUD', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('ship = flownBody(ship, asks, { gravity, ground: groundAt, radio: radioAt, sea: planet().sea, air, top, fastest: climbMost(ship.at[1] - planet().sea, top, hands), field: chartField(gravity, RADIUS, outOf(frameAt(up), spin)) }, step);');
    expect(trial).not.toContain('orbit: orbitOf(gravityHere() * G, RADIUS), sea');
    // (From where space begins over its world, by its air, its pull and its highest land: airSpeed.ts spaceFrom.)
    expect(trial).toContain('const top = spaceFrom(airHere(), orbitOf(gravity, RADIUS), highestLand());\n        const space = planet().sea + top;');
    expect(trial).toContain('if (ship.at[1] > space && !ship.touching) {');
    expect(trial).toContain('if (!shipFar && r - RADIUS < space * (1 - ALOFT_BACK)) [aloft, drivePart, shipSpace] = [null, 0, null];');
    expect(trial).toContain('const shipHigh = !free && piloted && piloted.y - groundUnder(piloted.x, piloted.z) > JUMPER_ALOFT');
    expect(trial).toContain('globe, near: 0.08 } : null,');
    expect(trial).toContain('close: !free && !shipHigh && (rig.far < 3.4 || reaches > 0) && rig.map < 0.02,');
    expect(trial).toContain('eyeNow.current = { time, at: free && craft ? craft.at : shipAt,');
    // (Its orbit round a moon once that carries it half, round the body that holds it out in space, else round its planet.)
    expect(trial).toContain('apses: moonApses ? { apo: moonApses.apo + planet().sea, peri: moonApses.peri + planet().sea } : shipFar && farPull ? apsesOf(shipFar.p, shipFar.v, farPull.gravity, farPull.radius) : apsesNow(ship, aloft, spinOf(latest.current.clock))');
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

  const home: SpaceBody = { key: 'home', kind: 'home', at: [0, 0, 0], radius: R, mass: 1, sphere: 1e9 };
  it('flight mode\'s highest speed is space mode\'s lowest, one speed where space begins: what it can stop from in that height (the owner, 2026-12-15: "that\'s when the transition happen")', () => {
    const top = 98_000;
    const hands = handsAt(top);
    expect(hands).toBeCloseTo(closingAt(top, GUARD * FLIGHT.bear * 9.80665), 6);
    expect(hands / 1000).toBeCloseTo(3.04, 2);
    // (Its engines no stronger than they are: by a small moon, theirs.)
    expect(handsAt(top, 900)).toBe(900);
    // (Flight mode goes no faster; by its throttle from its least there to it, what its own speed is brought in at.)
    expect(limitsAt(FLIGHT, 0, top, 1, hands).forward).toBe(hands);
    expect(closesAt(1, top, hands)).toBe(hands);
    expect(closesAt(0, top, hands)).toBe(limitsAt(FLIGHT, 0, top, 1).least);
    expect(closesAt(0.5, top, hands)).toBeCloseTo((hands + closesAt(0, top, hands)) / 2, 6);
    // (Space mode's most: that speed where space begins, whichever way it heads; growing all the way up, no step; what the body allows from as high again.)
    const meets = () => ({ top, ground: 0, own: ownMost(top) });
    const most = (h: number, ahead: V3 = [0, -1, 0]) => spaceMost([home], [0, R + h, 0], ahead, meets).most;
    for (const ahead of [[0, -1, 0], [0, 1, 0], [1, 0, 0]] as V3[]) expect(most(top, ahead)).toBeCloseTo(hands, 6);
    let was = most(1000);
    for (let h = 1010; h < 1e7; h *= 1.01) {
      const now = most(h);
      expect(now).toBeGreaterThan(was);
      expect(now / was).toBeLessThan(1.1);
      was = now;
    }
    for (const k of [2, 5, 50]) expect(most(k * top)).toBeCloseTo(mostAt([home], [0, R + k * top, 0], [0, -1, 0]).most, 3);
    expect(spaceMost([home], [0, 1e20, 0], [0, 1, 0], meets)).toEqual({ most: CRUISE_TOP, by: null });
  });

  it('gathers speed evenly on its way up to where space begins, never standing at one, and takes on from there without a leap (the owner\'s video: "stuck" at 3 km/s from 37 km up)', () => {
    const hands = handsAt(98_000);
    expect(climbMost(98_000, 98_000, hands)).toBe(hands);
    expect(climbMost(200, 98_000, hands)).toBe(hands / 2);
    let was = 0;
    for (let h = 25_000; h <= 98_000; h += 1000) {
      const now = climbMost(h, 98_000, hands);
      expect(now).toBeGreaterThan(was);
      // (The same push all the way: v² by the height.)
      if (was) expect((now ** 2 - was ** 2) / 2000).toBeCloseTo(hands ** 2 / 196_000, 6);
      was = now;
    }
  });
  it('its drive fills up to the throttle\'s share of that from the speed it has, and hands its speed on to its own engines as it comes in: none lost', () => {
    const top = 100_000;
    expect(spaceShare(top, top)).toBe(0);
    expect(spaceShare(top + SPACE_BLEND * top, top)).toBe(1);
    expect(spaceShare(top + 1, top)).toBeLessThan(1e-6);
    expect(spaceShare(top * 1.5, top)).toBeCloseTo(0.5, 9);
    expect(driveTo(1, 1e6, 3e4, 1)).toBe(1e6 - 3e4);
    expect(driveTo(0.5, 1e6, 3e4, 1)).toBe(0.5e6 - 3e4);
    expect(driveTo(1, 2e4, 3e4, 1)).toBe(0);
    expect(driveTo(0, 1e6, 3e4, 1)).toBe(0);
    // (What it still goes backwards made up for out in space, not where flight mode takes over.)
    expect(driveTo(1, 3000, -1000, 1)).toBe(4000);
    expect(driveTo(1, 3000, -1000, 0)).toBe(3000);
    // (Coming in: where flight mode takes over, its own is what that is asked; half way, half of it at least; no more than the drive has.)
    expect(handedOver(500, 9000, 0, 1, 3000)).toBe(2500);
    expect(handedOver(500, 9000, 0.5, 1, 3000)).toBe(1000);
    expect(handedOver(-4000, 9000, 0, 1, 3000)).toBe(7000);
    expect(handedOver(500, 200, 0, 1, 3000)).toBe(200);
    // (Too fast for what it could stop from, taken over by the drive, as far as it closes on the ground; far out, along the ground or away from it, nothing.)
    expect(handedOver(20_000, 0, 0, 1, 3000)).toBe(-17_000);
    expect(handedOver(20_000, 0, 0.5, 1, 3000)).toBe(-14_000);
    expect(handedOver(5000, 0, 0, 0.5, 3000)).toBe(0);
    expect(handedOver(0, 9000, 1, 1, 3000)).toBe(0);
    expect(handedOver(0, 9000, 0.2, 0, 3000)).toBe(0);
    expect(handedOver(0, 9000, 0.2, -1, 3000)).toBe(0);
    // (Going out, grown gently from the speed it has where space begins, as the free camera's Supercruise once in space; falling sooner by a light body.)
    // (From nothing where space begins: no leap.)
    expect(drivenOn(0, 1e6, 2000, 0, home, 0.1)).toBe(0);
    expect(drivenOn(0, 1e6, 2000, DRIVE_IN, home, 0.1)).toBeCloseTo(DRIVE_IN * 3000, 9);
    expect(drivenOn(0, 1e6, 2000, 1, home, 0.1)).toBeCloseTo(3000, 9);
    expect(drivenOn(0, 50, 2000, 1, home, 0.1)).toBe(50);
    expect(drivenOn(1000, 0, 0, 1, home, 1)).toBeCloseTo(1000 / Math.E, 6);
    expect(drivenOn(1000, 0, 0, 1, { ...home, mass: 1e-6 }, 0.1)).toBeCloseTo(1000 / Math.E, 6);
  });

  it('down onto any world and up from it, its speed never falls to rise again (the owner, 2026-12-15: "Decelleration should be smooth and shouldn\'t go down then up again")', { timeout: 60_000 }, () => {
    const air = (scale: number, hpa: number): AirSpeed => ({ sea: (1.2 * hpa) / 1000, hpa, scale, sound: 340 });
    // (As the page flies it each beat: CameraTrial.tsx, the jumper's part.)
    const fly = (w: { R: number; mass: number; g: number; air: AirSpeed; highest: number }, from: number, own: number, up: boolean, throttle = 1) => {
      const top = spaceFrom(w.air, orbitOf(w.g, w.R), w.highest);
      const hands = handsAt(top);
      const world: SpaceBody = { key: 'home', kind: 'home', at: [0, 0, 0], radius: w.R, mass: w.mass, sphere: 1e12 };
      const meets = () => ({ top, ground: 0, own: ownMost(top) });
      let a: Aloft = { p: [0, w.R + from, 0], v: [0, up ? own : -own, 0], q: up ? [Math.SQRT1_2, -Math.SQRT1_2, 0, 0] : [Math.SQRT1_2, Math.SQRT1_2, 0, 0], w: [0, 0, 0] };
      let b: Body = { ...body([0, 0, 0], [0, 0, 0], true), flies: true, pods: { at: 1, speed: 0 } };
      let aloft = from > top;
      let space = aloft ? spaceMost([world], a.p, noseOf(a.q), meets) : null;
      let drive = space ? driveTo(throttle, space.most, own, 1) : 0;
      const speeds: { h: number; v: number }[] = [];
      for (let t = 0; t < 500; t += 1 / 20) {
        const drift = noseOf(a.q).map((c) => c * drive) as V3;
        const next = flownAloft(b, a, { ...NOTHING, throttle }, { gravity: w.g, radius: w.R, spin: [0, 0, 0], sea: 0, air: (h) => airLimit(w.air, h), top, fastest: space?.most ?? hands, ...(aloft ? { closes: closesAt(throttle, top, hands), drift } : {}) }, levelFrame, 1 / 20);
        b = next.body;
        const nose = noseOf(next.aloft.q);
        a = { ...next.aloft, p: next.aloft.p.map((c, i) => c + (nose[i]! * drive) / 20) as V3 };
        const h = Math.hypot(...a.p) - w.R;
        const ahead = () => a.v[0] * nose[0] + a.v[1] * nose[1] + a.v[2] * nose[2];
        if (aloft) {
          const share = spaceShare(h, top);
          const most = spaceMost([world], a.p, nose, meets);
          space = share > 0 ? most : null;
          const given = handedOver(ahead(), drive, share, -nose[1], closesAt(throttle, top, hands));
          a = { ...a, v: a.v.map((c, i) => c + nose[i]! * given) as V3 };
          drive = drivenOn(drive - given, driveTo(throttle, most.most, ahead(), share), ahead(), share, most.by, 1 / 20);
          if (h < top * 0.95) {
            // (Nothing of the drive's left to lose as it lets go.)
            expect(drive).toBeLessThan(0.02 * hands);
            [drive, aloft, space] = [0, false, null];
          }
        } else if (h > top) aloft = true;
        speeds.push({ h, v: ahead() + drive });
        if (h < 1000 || (up && h > 3 * w.R)) break;
      }
      expect(up ? speeds.at(-1)!.h : -speeds.at(-1)!.h).toBeGreaterThan(up ? 3 * w.R : -1000);
      expect(speeds.at(-1)!.h).toBeGreaterThan(0);
      let [last, back] = [speeds[0]!.v, 0];
      for (const { v } of speeds) [last, back] = up ? [Math.max(last, v), Math.max(back, last - v)] : [Math.min(last, v), Math.max(back, v - last)];
      expect(back, `${w.R / 1000} km, from ${from / 1000} km at ${own} m/s${up ? ', up' : ''}`).toBeLessThan(25);
    };
    const worlds = [
      { R: 8.41e6, mass: 1.9, g: 10.5, air: air(14_000, 1000), highest: 9000 },
      { R, mass: 1, g, air: air(8500, 1000), highest: 8000 },
      { R: 3.39e6, mass: 0.107, g: 3.7, air: air(11_000, 6), highest: 12_000 },
      { R: 1.737e6, mass: 0.0123, g: 1.62, air: null, highest: 8000 },
      { R: 4e5, mass: 1.5e-4, g: 0.4, air: null, highest: 3000 },
    ];
    for (const w of worlds) {
      fly(w, 240 * w.R, 0, false);
      fly(w, 240 * w.R, 0, false, 0.6);
      // (Turned back near it: from rest, and still going away from it, its own engines without the time to undo that.)
      fly(w, 0.4 * w.R, 0, false);
      fly(w, 0.4 * w.R, -orbitOf(w.g, w.R) * 0.6, false);
      fly(w, 2000, 0, true);
    }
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
    // (One speed where flight and space mode meet, its own brought in at it, its drive filling up to the most from the speed it has: jumperSpace.ts.)
    expect(trial).toContain('const hands = handsAt(top);');
    expect(trial).toContain('const most = spaceMost(bodies, aloft!.p, noseOf(aloft!.q), meets);\n          shipSpace = share > 0 ? most : null;');
    expect(trial).toContain('const given = ship.on && ship.flies ? handedOver(own, drivePart, share, -dotV(unitOf(over), noseOf(held.q)), closing(moonNow)!) : 0;');
    expect(trial).toContain('drivePart = ship.on ? drivenOn(drivePart - given, ship.flies ? driveTo(throttle.set, most.most, own + given, share) : 0, own + given, share, most.by, step) : 0;');
    expect(trial).toContain('air, top, fastest: shipSpace?.most ?? climbMost(Math.hypot(...aloft!.p) - RADIUS - planet().sea, top, hands), closes: closing(null), still:');
    expect(trial).toContain('if (Math.hypot(...aloft.p) > FAR_FROM * RADIUS && !shipCarry) [shipFar, farPull] = [farOf(aloft, heavens.axes, spin), { gravity, radius: RADIUS }];');
    expect(trial).toContain("if (f.of === 'home' && Math.hypot(...f.p) < FAR_TO * RADIUS && !shipCarry) [shipFar, farPull] = [null, null];");
    expect(trial).toContain('if (holds.key !== f.of) f = rebased(f, holds.key, by.at, holds.at, heavens.axes);');
    expect(trial).toContain("shipSun = sunShown(aloft!.p, sunBody, bodies.filter((b) => b.kind !== 'sun' && b.kind !== 'star'));");
    expect(trial).toContain(', out: !!aloft, sun: shipSun, mark: markNow, nav: ');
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
    expect(trial).toContain("const moved = moving('land', near.map((b) => ({ key: b.key, at: b.at, radius: b.radius })));");
    // (A small moon's ground kept from as it lies, not its ball: docs/real-sky-plan/11 phase 3, test/moonRocks.test.ts.)
    expect(trial).toContain('const out = keptOut(aloft.p, aloft.v, keptFrom(others, near.map((b) => b.key), byMoon?.key, aloft.p, rock));');
    expect(trial).toContain('const out = keptOut(f.p, f.v, keptFrom(others, near.map((b) => b.key), byMoon?.key, f.p, rock));');
    const fly = source('jumperFly.ts');
    expect(fly).toContain('for (const near of [{ way: [0, 1, 0] as V3, height: high - (b.flies ? f.high.from : 0), goes: 0, closes: world.closes }, ...(world.bodies ?? []).map((o) => ({ ...o, height: o.height - f.high.from, closes: undefined }))]) {');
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

  it('so in the page: where it is from the middle of the world that takes it, whoever sits in it or walks aboard carried with it; the next world\'s address, by its gate, keeps no trial start', () => {
    const trial = source('CameraTrial.tsx');
    const over = trial.slice(trial.indexOf('    const goOver = ('), trial.indexOf("performance.mark('world switch');"));
    expect(over).toContain('aloft = aloftOfFar(f, heavens.axes, spinOf(latest.current.clock));');
    expect(over).toContain('ship = chartOfAloft(ship, aloft, x, z, frameAt(up), RADIUS);');
    expect(over).toContain('sitting.seat = seatOf(PLACES[sitting.place]!, levelOf(parked), STANDS, model.size, shift);');
    expect(over).toContain('} else if (before) carriedIn(before, parked);');
    // (The free camera as a tool's word only, `&roam`: docs/real-sky-plan/10 phase 9.)
    expect(trial).toContain('nearing(craft.at, craft.ahead, heavens, bodies, { beat, weather }, ROAM, (to) => {');
    expect(worldUrl('http://x/tools/camera?seed=3&jumper&pilot&aloft=300&orbit=1&pitch=-90&aim=moon&near=5&still', 10)).toBe('http://x/tools/camera?seed=10&jumper=&pilot=');
  });
});

describe('the ground\'s turning matched as the jumper nears it (the owner, 2026-12-15: "The matching ground speed needs to be more efficient")', () => {
  const spin: V3 = [0, 0, 4.55e-5];
  it('is held against the stars far out, against the ground near it, less and less of the one between', () => {
    // (Far out: still among the stars is going the other way as fast as the land's frame turns there, many km/s; near, the ground.)
    const far = starsWay([0, 20 * R, 0], spin, R);
    close3(far, cross(spin, [0, 20 * R, 0]).map((c) => -c), 1e-9);
    expect(Math.hypot(...far)).toBeGreaterThan(5000);
    expect(Math.hypot(...starsWay([0, SPIN_NEAR * R, 0], spin, R))).toBe(0);
    const mid = Math.hypot(...starsWay([0, 1.5 * SPIN_NEAR * R, 0], spin, R));
    expect(mid).toBeCloseTo(0.5 * Math.hypot(...cross(spin, [0, 1.5 * SPIN_NEAR * R, 0])), 6);
  });

  it('keeps its own speed as the stars see it as its drive moves it, and its drive brings that round to its nose in about a second', () => {
    const a = { p: [0, 20 * R, 0] as V3, v: cross(spin, [0, 20 * R, 0]).map((c) => -c) as V3 };
    const b = movedBy(a, [0, -15 * R, 0], spin);
    expect(b.p).toEqual([0, 5 * R, 0]);
    close3(b.v.map((c, i) => c + cross(spin, b.p)[i]!), [0, 0, 0], 1e-6);
    // (What goes aside taken off, what goes along its nose left; held against what is given.)
    const one = squared([300, -2000, 0], [0, -1, 0], [0, 0, 0], 1);
    close3(one, [300 / Math.E, -2000, 0], 1e-9);
    close3(squared([300, -2000, 0], [0, -1, 0], [300, 0, 0], 1), [300, -2000, 0], 1e-9);
  });

  it('comes from far out to where flight mode takes over with nothing left to match, whatever the world\'s day', { timeout: 30_000 }, () => {
    for (const w of [4.55e-5, 3.5e-4]) {
      const [turns, top]: [V3, number] = [[0, 0, w], 110_000];
      const home: SpaceBody = { key: 'home', kind: 'home', at: [0, 0, 0], radius: R, mass: 1, sphere: 1e12 };
      const meets = () => ({ top, ground: 0, own: ownMost(top) });
      const from: V3 = [0, 29 * R, 0];
      let a: Aloft = { p: from, v: cross(turns, from).map((c) => -c) as V3, q: [Math.SQRT1_2, Math.SQRT1_2, 0, 0], w: [0, 0, 0] };
      let b: Body = { ...body([0, 0, 0], [0, 0, 0], true), flies: true, pods: { at: 1, speed: 0 } };
      let drive = driveTo(1, spaceMost([home], a.p, noseOf(a.q), meets).most, 0, 1);
      let aside = Infinity;
      for (let t = 0; t < 300 && Math.hypot(...a.p) - R > top; t += 1 / 20) {
        const drift = noseOf(a.q).map((c) => c * drive) as V3;
        const next = flownAloft(b, a, { ...NOTHING, throttle: 1 }, { gravity: g, radius: R, spin: turns, sea: 0, top, fastest: spaceMost([home], a.p, noseOf(a.q), meets).most, closes: closesAt(1, top, handsAt(top)), still: starsWay(a.p, turns, R), drift }, levelFrame, 1 / 20);
        b = next.body;
        const nose = noseOf(next.aloft.q);
        a = movedBy(next.aloft, nose.map((c) => (c * drive) / 20) as V3, turns);
        const share = spaceShare(Math.hypot(...a.p) - R, top);
        a = { ...a, v: squared(a.v, nose, starsWay(a.p, turns, R), 1 / 20) };
        const ahead = a.v[0] * nose[0] + a.v[1] * nose[1] + a.v[2] * nose[2];
        const most = spaceMost([home], a.p, nose, meets);
        const given = handedOver(ahead, drive, share, 1, closesAt(1, top, handsAt(top)));
        a = { ...a, v: a.v.map((c, i) => c + nose[i]! * given) as V3 };
        drive = drivenOn(drive - given, driveTo(1, most.most, ahead + given, share), ahead + given, share, most.by, 1 / 20);
        aside = Math.hypot(...a.v.map((c, i) => c - nose[i]! * (ahead + given)));
      }
      // (Held against the ground from so far, it came in still going aside at some 4 km/s, its engines at 12 g all the way.)
      expect(Math.hypot(...a.p) - R, `${w}`).toBeLessThanOrEqual(top);
      expect(aside, `${w}`).toBeLessThan(20);
    }
  });

  it('so in the page', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('closes: closing(null), still: starsWay(aloft!.p, spin, RADIUS), bodies: others,');
    expect(trial).toContain('aloft = movedBy(next.aloft, add3(noseOf(next.aloft.q), drivePart * step), byMoon ? [0, 0, 0] : spin);');
    expect(trial).toContain('if (ship.on && ship.flies && share > 0 && Math.abs(asks.strafe) < 0.02 && Math.abs(asks.lift) < 0.02) {');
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
    // (Nor braking over the land, as fast as one flies there; told as low to what still comes from space. The owner's video, 2026-12-16: told 100 m up.)
    const braking = (speed: number, high: number) => matchingOf([-toward * speed, 0, 0], [toward * bear, 0, 0], spin, r, bear, high);
    expect(braking(560, 100)).toBeNull();
    expect(braking(MATCHING_LOW.least + 100, 100)).not.toBeNull();
    expect(braking(560, MATCHING_LOW.under + 1)).not.toBeNull();
    expect(source('CameraTrial.tsx')).toContain('FLIGHT.bear * 9.80665, r - RADIUS);');
    // (Powered down: never.)
    const b = { ...body([0, 200_000, 0], [0, 0, 0]), on: false };
    expect(hudOf(b, 200_000, 0, g, { matching: { what: 'GROUND SPIN', speed: 1, seconds: 1 } }).matching).toBeNull();
    expect(hudOf({ ...b, on: true }, 200_000, 0, g, { matching: { what: 'GROUND SPIN', speed: 1, seconds: 1 } }).matching).toEqual({ what: 'GROUND SPIN', speed: 1, seconds: 1 });
  });

  it('so in the page and its HUD; the land turned by its world\'s own day, not the game\'s sixty times faster one', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain("matching: moonMatch ? { what: carryName.toUpperCase(), ...moonMatch } : spinMatch ? { what: 'GROUND SPIN', ...spinMatch } : shipFar || shipCarry ? null : matchingNow(ship, aloft, spinOf(latest.current.clock)),");
    expect(trial).toContain("return m && { what: 'GROUND SPIN', ...m };");
    expect(trial).toContain('const day = (ENV.day.locked !== undefined ? yearOf(ENV, SEED).hours * 60 : ENV.day.minutes) * 60 * EARTH_PACE;');
    expect(trial).toContain('const w = ((BODY.retrograde ? -1 : 1) * 2 * Math.PI) / day;');
    // (On the HUD on its dashboard, across its frame under its panels: hudPicture.ts notice.)
    const hud = source('hudPicture.ts');
    expect(hud).toContain('  notice(c, hud, fill);');
    expect(hud).toContain('say(c, typed(`MATCHING ${m.what} · ${left}`, fill * 2), HUD_SIZE.w / 2, 314);');
  });
});

describe('near a moon, carried with it (docs/jumper-plan/12, after phase 3; the owner: "the jumper didn\'t automatically match the moon\'s orbit speed relative to its parent planet. It should happen on its own just like the ground matching")', () => {
  const MOON = { radius: 1_737_000, mass: 0.0123 };

  it('a moon carries it within its sphere of influence round its planet (our Moon\'s some 66,000 km), never nearer than a few of its radii', () => {
    expect(moonReach(MOON, 384_400_000, 1) / 1000).toBeGreaterThan(64_000);
    expect(moonReach(MOON, 384_400_000, 1) / 1000).toBeLessThan(68_000);
    // (A light moon close in: its own radii at least.)
    expect(moonReach({ radius: 100_000, mass: 1e-9 }, 10_000_000, 1)).toBe(MOON_REACH_LEAST * 100_000);
  });

  it('wholly within its reach, none from twice it, smoothly between; the moon that carries it most; its pull the moon\'s', () => {
    const moon = { key: 'moon1', at: [0, 0, 0] as V3, v: [500_000, 0, 0] as V3, moved: [80_000, 0, 0] as V3, radius: MOON.radius, mass: MOON.mass, reach: 30_000_000 };
    expect(carryOf([0, 0, 29_000_000], [moon])!.share).toBe(1);
    expect(carryOf([0, 0, 61_000_000], [moon])).toBeNull();
    const half = carryOf([0, 0, 45_000_000], [moon])!;
    expect(half.share).toBeCloseTo(0.5, 9);
    expect(half.mu).toBeCloseTo(GM_EARTH * MOON.mass, 0);
    const other = { ...moon, key: 'moon2', at: [0, 0, 50_000_000] as V3 };
    expect(carryOf([0, 0, 40_000_000], [moon, other])!.key).toBe('moon2');
    // (Carried as far as it moved, by as much as it carries it; the other bodies seen from the frame so carried.)
    expect(carriedBy(half)).toEqual([40_000, 0, 0]);
    expect(carriedV(half)).toEqual([250_000, 0, 0]);
    expect(seenCarried([{ v: [500_000, 0, 0] as V3 }, { v: [0, 0, 0] as V3 }], half).map((b) => b.v)).toEqual([[250_000, 0, 0], [-250_000, 0, 0]]);
    expect(carriedBy(null)).toEqual([0, 0, 0]);
  });

  it('its HUD told while it is not yet carried wholly: what of the moon\'s speed is not taken on, how long till it is as it closes on it', () => {
    const c = carryOf([0, 0, 45_000_000], [{ key: 'moon1', at: [0, 0, 0], v: [500_000, 0, 0], radius: MOON.radius, mass: MOON.mass, reach: 30_000_000 }])!;
    // (Closing on it at 3 km/s, its own way: 15,000 km till its reach, 5,000 s.)
    const m = moonMatching(c, [0, 0, 45_000_000], [250_000, 0, -3000], MATCHING_LEAST)!;
    expect(m.speed).toBeCloseTo(250_000, 6);
    expect(m.seconds).toBeCloseTo(15_000_000 / 3000, 3);
    // (Not closing: no time.)
    expect(moonMatching(c, [0, 0, 45_000_000], [250_000, 0, 3000], MATCHING_LEAST)!.seconds).toBeNull();
    // (Wholly carried, or none: nothing told.)
    expect(moonMatching({ ...c, share: 1 }, [0, 0, 1e7], [0, 0, 0], MATCHING_LEAST)).toBeNull();
    expect(moonMatching(null, [0, 0, 1e7], [0, 0, 0], MATCHING_LEAST)).toBeNull();
  });

  it('carried, the moon\'s pull on it in its planet\'s place: powered off it falls to the moon, not to its planet', () => {
    // (Its planet far below, the moon 9,000 km over it; carried wholly, its planet\'s pull none of it.)
    const moonAt: V3 = [0, 4e8, 0];
    const mu = GM_EARTH * MOON.mass;
    let b = body([0, 0, 0], [0, 0, 0]);
    let a: Aloft = { p: [0, 4e8 + 9e6, 0], v: [0, 0, 0], q: [1, 0, 0, 0], w: [0, 0, 0] };
    for (let t = 0; t < 100; t += 1) ({ body: b, aloft: a } = flownAloft(b, a, NOTHING, { gravity: g, radius: R, spin: [0, 0, 0], own: 0, pulls: [{ at: moonAt, mu }] }, levelFrame, 1));
    // (Toward the moon, below it, as fast as its pull there gives over 100 s.)
    expect(a.v[1]).toBeLessThan(0);
    expect(-a.v[1]).toBeCloseTo((mu / 9e6 ** 2) * 100, 0);
    // (Not carried: its planet's pull, the other way of no matter here, as before.)
    let a2: Aloft = { p: [0, 4e8 + 9e6, 0], v: [0, 0, 0], q: [1, 0, 0, 0], w: [0, 0, 0] };
    let b2 = body([0, 0, 0], [0, 0, 0]);
    ({ body: b2, aloft: a2 } = flownAloft(b2, a2, NOTHING, { gravity: g, radius: R, spin: [0, 0, 0] }, levelFrame, 1));
    expect(-a2.v[1]).toBeCloseTo(MU / (4e8 + 9e6) ** 2, 6);
  });

  it('a body far off sweeping by with the game\'s sky is not braked for; one near, going its way, is', () => {
    // (Powered and still, a moon 30 of its radii off closing at 500 km/s, or the same 3,000 of its radii off.)
    const near = { at: [0, 1e9, -(MOON.radius + 30 * MOON.radius)] as V3, radius: MOON.radius, v: [0, 0, 500_000] as V3 };
    const far = { at: [0, 1e9, -(MOON.radius + 3000 * MOON.radius)] as V3, radius: MOON.radius, v: [0, 0, 500_000] as V3 };
    expect(30).toBeLessThan(MOVING_NEAR);
    expect(3000).toBeGreaterThan(MOVING_NEAR);
    const pushed = (o: typeof near) => {
      const b = { ...body([0, 0, 0], [0, 0, 0], true), drive: 1 };
      const a: Aloft = { p: [0, 1e9, 0], v: [0, 0, 0], q: [1, 0, 0, 0], w: [0, 0, 0] };
      return flownAloft(b, a, NOTHING, { gravity: 0, radius: R, spin: [0, 0, 0], bodies: [o] }, levelFrame, 0.1).aloft.v;
    };
    expect(Math.hypot(...pushed(far))).toBeLessThan(1e-6);
    expect(pushed(near)[2]).toBeGreaterThan(0.1);
  });

  it('so in the page: carried before it is flown, the moon its world once it carries it half, its bodies\' speeds over the while the sky is worked out', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('shipCarry = carryOf(aloft!.p, moonsOf(bodies, near, moved));');
    expect(trial).toContain('shipCarry = carryOf(shipFar.p, moonsOf(bodies, near, moved));');
    expect(trial).toContain("const from = spunWith({ ...aloft!, p: along(aloft!.p, carriedBy(shipCarry), 1) }, 'land', heavens, (v) => v);");
    expect(trial).toContain('const from = spunWith({ ...shipFar, p: along(shipFar.p, carriedBy(shipCarry), 1) }, by.key, heavens, (v) => outOfLand(heavens, v));');
    expect(trial).toContain('const moonWorld = (c: Carry | null): Carry | null => (c && c.share >= 0.5 ? c : null);');
    expect(trial).toContain("const next = flownAloft(b, { ...a, p: rel(a.p) }, asks, { gravity: c.mu / c.radius ** 2, radius: c.radius, spin: [0, 0, 0], top: 0, ...speeds, bodies, drift, own: c.share, pulls: [{ at: rel(planetAt), mu: planetMu * (1 - c.share) }], ...(shape ? { shape } : {}) }, levelFrame, step);");
    expect(trial).toContain('if (span > 0) v = [0, 1, 2].map((i) => v[i]! + (moved[i]! / span - v[i]!) * k) as unknown as V3;');
    expect(trial).toContain('...(overMoon ? { over: Math.hypot(...overMoon.off) - (shipRock ? shipRock(overMoon.off) : overMoon.c.radius) } : {}),');
    expect(source('jumperFly.ts')).toContain('goes: o.v && d - o.radius < MOVING_NEAR * o.radius ? dot(o.v, out) : 0 };');
  });
});

describe('every body where it is each beat, out in space (the owner: "the planets/moons orbits aren\'t smooth, they constantly jump to their next position")', () => {
  it('a moon\'s and a planet\'s place worked out at each beat\'s moment move on by as much each beat, no hop', () => {
    const env = seededPlanet(3000);
    const R3000 = planetBody(env, 3000).radiusKm * 1000;
    const at = (t: number) => heavensAt(env, 3000, t, env.day.latitude, 0);
    const T = 1.765e12;
    for (const of of [(h: ReturnType<typeof at>) => h.moons[0]!.at, (h: ReturnType<typeof at>) => h.planets[0]!.way.map((c) => c * h.planets[0]!.far) as unknown as V3] as const) {
      const steps: number[] = [];
      for (let i = 0; i < 20; i++) {
        const [a, b] = [of(at(T + i * 16)), of(at(T + (i + 1) * 16))];
        steps.push(Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]));
      }
      // (Each beat's step as the one before, within a hundredth: it goes on along its way, not still and then on by many beats' worth.)
      const mean = steps.reduce((x, y) => x + y, 0) / steps.length;
      expect(mean).toBeGreaterThan(0);
      expect(steps.map((d) => Math.abs(d - mean) / mean).reduce((x, y) => Math.max(x, y), 0)).toBeLessThan(0.01);
    }
    expect(R3000).toBeGreaterThan(0);
  });

  it('so in the page: its flight, the free camera and the sky high up by the beat\'s moment, the moons and the giant drawn where they are then', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('const beat = momentOf(clock, serverNow());');
    expect(trial).toContain('sky = { ...sky, ...skyFrom(heavensFor(beat), up.map((c) => c * (RADIUS + y)) as unknown as V3,');
    expect(trial.match(/const heavens = heavensFor\(beat\);/g)?.length).toBe(3);
    // (And everything else in the sky with them: skySmooth.test.ts.)
    expect(trial).toContain('const globe = placedAt(skies.globe, beat);');
    const world = source('world.ts');
    expect(world).toContain('return { ...g, ...bodiesRound(h, auroraSkyAt(time, h)), drift: driftAt(time) };');
  });
});
