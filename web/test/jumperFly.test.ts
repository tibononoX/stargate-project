// The puddle jumper as a body of its own (src/tuner/camera/jumperFly.ts; docs/jumper-plan/10-flying.md, phases 2 and 3; the owner, 2026-12-14): asleep where it
// is parked, nothing of it changed; powered, still till it is asked up; lifted as gently as asked, held where it is let go, its speeds no more than its
// limits; its turns; powered off in flight, falling as it went; on the ground where it comes down; under its world's gravity; carried with the chart; the
// view from its seat turned as it is; its frame on the chart, its whole turn too.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { FLIGHT_DEFAULTS, FOLLOWS, ORBIT_BACK, orbitBack, bodyAt, carried, flightMode, followed, limitsAt, matrixOf, orbitOf, roundAndDown, tiltedEye, waysIn, type FollowHow, speedsAt, wellAt, eyeTurn, flown, heightOver, parkedOf, powered, tiltOf, tilted, tiltedSkin, waysOf, type Body, type World } from '../src/tuner/camera/jumperFly.ts';
import { HEADLAMP, STANDS, aboardAt, carriedAboard, floorAt, isSquare, turnedAboard } from '../src/tuner/camera/jumperHere.ts';
import { BeamMeter, TORCH, beamPool, torchNumbers, torchPool } from '../src/tuner/camera/torch.ts';
import { hudOf, onDiagram } from '../src/tuner/camera/jumperHud.ts';
import { AIR_SPEED, airLimit, airSpeedOf, pressureAt } from '../src/tuner/camera/airSpeed.ts';
import { intoShip, outOfShip, parkedMatrix, turnOf } from '../src/tuner/ships/glShip.ts';

const flat: World = { gravity: 9.81, ground: () => 0 };
const none = { throttle: 0, strafe: 0, lift: 0, yaw: 0, pitch: 0, roll: 0 };
const run = (b: Body, seconds: number, ask = none, world = flat) => {
  for (let t = 0; t < seconds; t += 1 / 60) b = flown(b, ask, world, 1 / 60);
  return b;
};
const parked = { at: [11, 0, 2] as const, yaw: Math.PI };

describe('the jumper, a body of its own', () => {
  it('asleep where it is parked, as it is drawn and met parked; powered, still till asked up (the owner: "it doesn’t start moving straight away")', () => {
    const b = bodyAt(parked);
    const p = parkedOf(b);
    for (let i = 0; i < 3; i++) expect(p.at[i]).toBeCloseTo(parked.at[i]!, 9);
    expect(Math.cos(p.yaw)).toBeCloseTo(-1, 9);
    expect(isSquare(p)).toBe(true);
    expect(run(b, 2)).toBe(b);
    const on = run(powered(b, true), 3, { ...none, throttle: 1, yaw: 1 });
    expect(on.at).toEqual(b.at);
    expect(on.drive).toBe(1);
  });

  it('lifts as gently as asked, its pods in no faster than their limit; let go, it holds where it is', () => {
    let b = run(powered(bodyAt(parked), true), 2);
    b = run(b, 3, { ...none, lift: 1 });
    expect(b.v[1]).toBeCloseTo(FLIGHT_DEFAULTS.closed.up, 1);
    const half = run(run(powered(bodyAt(parked), true), 2), 3, { ...none, lift: 0.5 });
    expect(half.v[1]).toBeCloseTo(FLIGHT_DEFAULTS.closed.up / 2, 1);
    b = run(b, 3);
    expect(Math.hypot(...b.v)).toBeLessThan(0.05);
    const high = b.at[1];
    b = run(b, 3);
    expect(b.at[1]).toBeCloseTo(high, 1);
    // (Forward no faster than its limit, along its nose: here the chart's -z.)
    b = run(b, 4, { ...none, throttle: 1 });
    const there = heightOver(b, flat.ground);
    expect(b.v[2]).toBeCloseTo(-limitsAt(FLIGHT_DEFAULTS, there, there, 0).forward, 1);
    expect(limitsAt(FLIGHT_DEFAULTS, there, there, 0).forward).toBeGreaterThan(FLIGHT_DEFAULTS.closed.forward);
    expect(heightOver(b, flat.ground)).toBeGreaterThan(5);
  });

  it('flight mode, its pods out: from 7 m up only, on ahead at its least speed by itself, its throttle a setting, never under 7 m, no faster than its orbital speed per way; hover again, its pods in (the owner: "Opening the pod activates Flight mode ... like supercruise", "only orbit speeds should be achievable for now")', () => {
    expect(FLIGHT_DEFAULTS.high.from).toBe(7);
    const orbit = orbitOf(9.81, 6.371e6);
    expect(orbit).toBeCloseTo(7906, -1);
    let ground = (_x: number, _z: number) => 0;
    const world = () => ({ gravity: 9.81, ground, orbit });
    const go = (b: Body, s: number, ask = none) => run(b, s, ask, world());
    let b = go(powered(bodyAt(parked), true), 2);
    b = go(b, 1.5, { ...none, lift: 1 });
    expect(heightOver(b, ground)).toBeLessThan(7);
    expect(flightMode(b, true, ground).flies).toBe(false);
    b = go(b, 4, { ...none, lift: 1 });
    b = flightMode(b, true, ground);
    expect(b.flies).toBe(true);
    // (Its pods out as it goes, on ahead by itself at its least speed.)
    b = go(b, 6);
    expect(b.pods.at).toBeCloseTo(1, 6);
    const ahead = (x: Body) => { const r = matrixOf(x.q); return r[6]! * x.v[0] + r[7]! * x.v[1] + r[8]! * x.v[2]; };
    const k = wellAt(heightOver(b, ground));
    expect(ahead(b)).toBeCloseTo(FLIGHT_DEFAULTS.open.least * k, -1);
    // (Its setting at its most: its most ahead there.)
    b = go(b, FLIGHT_DEFAULTS.open.reach + 4, { ...none, throttle: 1, lift: -1 });
    expect(heightOver(b, ground)).toBeGreaterThan(6.8);
    expect(ahead(b)).toBeCloseTo(FLIGHT_DEFAULTS.open.forward * wellAt(heightOver(b, ground)), -1);
    // (Over land rising ahead, a third of its way, it rises before it.)
    const z0 = b.at[2] - 300;
    ground = (_x, z) => Math.max(0, (z0 - z) * 0.3);
    let lowest = Infinity;
    for (let t = 0; t < 6; t += 1 / 60) {
      b = flown(b, { ...none, throttle: 1, lift: -1 }, world(), 1 / 60);
      lowest = Math.min(lowest, heightOver(b, ground));
    }
    expect(lowest).toBeGreaterThan(6.5);
    // (1000 m/s near the sea; twice as fast so much higher, alike on every world; high up, no way faster than its orbital speed.)
    expect(limitsAt(FLIGHT_DEFAULTS, 7, 0, 1, orbit).forward).toBe(1000);
    expect(limitsAt(FLIGHT_DEFAULTS, 7, FLIGHT_DEFAULTS.high.from + FLIGHT_DEFAULTS.well.per, 1, orbit).forward).toBeCloseTo(2000, 6);
    // (Slowly near the sea, faster and faster higher: the owner, "Make the altitude vs speed ratio non linear".)
    const at = (alt: number) => limitsAt(FLIGHT_DEFAULTS, 7, FLIGHT_DEFAULTS.high.from + alt, 1, orbit).forward;
    const per = FLIGHT_DEFAULTS.well.per;
    expect(at(per / 2) - at(0)).toBeLessThan((at(per) - at(0)) / 2);
    expect(at(2 * per) - at(per)).toBeGreaterThan(at(per) - at(0));
    expect(at(per / 20)).toBeLessThan(1010);
    const high = limitsAt(FLIGHT_DEFAULTS, 7, 1e9, 1, orbit);
    for (const way of [high.forward, high.up, high.down, high.side, high.least]) expect(way).toBeLessThanOrEqual(orbit);
    expect(high.forward).toBe(orbit);
    ground = () => 0;
    // (Hover again: its pods in, slowed to its hover's limits, no harder than it bears (`bear`, docs/jumper-plan/12): from its 1000 m/s, some 9 s.)
    b = flightMode(b, false, ground);
    let hardest = 0;
    for (let t = 0; t < 12; t += 1 / 60) {
      const was = b.v;
      b = flown(b, none, world(), 1 / 60);
      const way = Math.hypot(...was) > 1 ? was.map((c) => c / Math.hypot(...was)) : [0, 0, 0];
      hardest = Math.max(hardest, -((b.v[0] - was[0]) * way[0]! + (b.v[1] - was[1]) * way[1]! + (b.v[2] - was[2]) * way[2]!) * 60);
    }
    expect(hardest).toBeLessThan(FLIGHT_DEFAULTS.bear * 9.81 * 1.05);
    expect(b.flies).toBe(false);
    expect(b.pods.at).toBeCloseTo(0, 6);
    expect(Math.hypot(...b.v)).toBeLessThan(1);
    // (Powered down, no longer in flight mode.)
    expect(powered(flightMode(go(go(powered(bodyAt(parked), true), 1), 5, { ...none, lift: 1 }), true, ground), false).flies).toBe(false);
  });

  it('the air holds it back: some 2.2 times the speed of sound in an air like Earth\'s at sea level, faster as it thins and higher up, no limit without air; its pressure in hPa (the owner: "Take the atmosphere density into account now, so that sea level flight makes the jumper go roughly 2.x the speed of sound", "Atmosphereless planets won\'t have that limit", "Show the atmosphere density in hPA in the hud")', () => {
    const gases = { n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0.0000018, h2o: 0.01, so2: 0 };
    const earth = airSpeedOf({ pressure: 1, gases, dust: 0.03, haze: 0, clouds: 0.4 }, 15, 8.5)!;
    expect(earth.sound).toBeCloseTo(340, -1);
    expect(earth.sea).toBeCloseTo(1.225, 1);
    expect(airLimit(earth, 0) / earth.sound).toBeCloseTo(AIR_SPEED.mach, 1);
    expect(airLimit(earth, 10_000)).toBeGreaterThan(airLimit(earth, 0) * 1.5);
    expect(pressureAt(earth, 0)).toBeCloseTo(1013.25, 6);
    expect(pressureAt(earth, 8500)).toBeCloseTo(1013.25 / Math.E, 6);
    // (A thinner air lets it go faster, a thicker one slower; none, no limit.)
    const thin = airSpeedOf({ pressure: 0.3, gases, dust: 0, haze: 0, clouds: 0 }, 15, 8.5)!;
    const thick = airSpeedOf({ pressure: 3, gases, dust: 0, haze: 0, clouds: 0 }, 15, 8.5)!;
    expect(airLimit(thin, 0)).toBeGreaterThan(airLimit(earth, 0));
    expect(airLimit(thick, 0)).toBeLessThan(airLimit(earth, 0));
    expect(airSpeedOf({ pressure: 0, gases, dust: 0, haze: 0, clouds: 0 }, -150, 0)).toBeNull();
    expect(airLimit(null, 0)).toBe(Infinity);
    expect(pressureAt(null, 0)).toBe(0);
    // (Flown at the sea in Earth's air: no faster than that; without air, its drive's own 1000 m/s.)
    const orbit = orbitOf(9.81, 6.371e6);
    expect(limitsAt(FLIGHT_DEFAULTS, 7, 0, 1, orbit, airLimit(earth, 0)).forward).toBeCloseTo(airLimit(earth, 0), 6);
    expect(limitsAt(FLIGHT_DEFAULTS, 7, 0, 1, orbit, airLimit(null, 0)).forward).toBe(FLIGHT_DEFAULTS.open.forward);
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('const air = (altitude: number) => airLimit(airHere(), altitude);');
    expect(page).toContain('ship = flownBody(ship, asks, { gravity, ground: groundAt, radio: radioAt, sea: planet().sea, air, top, fastest: climbMost(ship.at[1] - planet().sea, top, hands), field:');
  });

  it('it gathers way gently, then at its full rate (the owner: "make ist accelleration curve less linear, ease it in a little bit")', () => {
    const ahead = (x: Body) => {
      const r = matrixOf(x.q);
      return r[6]! * x.v[0] + r[7]! * x.v[1] + r[8]! * x.v[2];
    };
    // (Hovering: its first tenth of a second far under a straight start, its full speed soon after.)
    let b = run(run(run(powered(bodyAt(parked), true), 2), 3, { ...none, lift: 1 }), 1);
    const full = FLIGHT_DEFAULTS.closed.forward / FLIGHT_DEFAULTS.reach;
    b = run(b, 0.1, { ...none, throttle: 1 });
    expect(ahead(b)).toBeLessThan((full * 0.1) / 3);
    b = run(b, 2.4, { ...none, throttle: 1 });
    expect(ahead(b)).toBeGreaterThan(FLIGHT_DEFAULTS.closed.forward * 0.95);
    // (In flight mode, from its least speed: half a second in, far less than at its full rate; then at it.)
    let f = run(flightMode(run(b, 4, { ...none, lift: 1 }), true, flat.ground), 4);
    const from = ahead(f);
    f = run(f, 0.5, { ...none, throttle: 1 });
    const rate = FLIGHT_DEFAULTS.open.forward / FLIGHT_DEFAULTS.open.reach;
    expect(ahead(f) - from).toBeLessThan(rate * 0.5 * 0.3);
    const then = ahead(f);
    f = run(f, 3, { ...none, throttle: 1 });
    expect((ahead(f) - then) / 3).toBeGreaterThan(rate * 0.6);
  });

  it('turning, its way follows its nose: it barely drifts (the owner: "the jumper drifts way too much when turning, it should compensate very easily")', () => {
    const world = { ...flat, fastest: orbitOf(9.81, 6.371e6) };
    const slip = (x: Body) => {
      const r = matrixOf(x.q);
      return (Math.acos(Math.min(1, (r[6]! * x.v[0] + r[7]! * x.v[1] + r[8]! * x.v[2]) / Math.hypot(...x.v))) * 180) / Math.PI;
    };
    for (const flies of [false, true]) {
      let b = run(run(powered(bodyAt(parked), true), 2), 8, { ...none, lift: 1 }, world);
      if (flies) b = flightMode(b, true, flat.ground);
      b = run(b, 6, { ...none, throttle: flies ? 0.3 : 1 }, world);
      let worst = 0;
      for (let t = 0; t < 3; t += 1 / 60) {
        b = flown(b, { ...none, throttle: flies ? 0.3 : 1, yaw: 1 }, world, 1 / 60);
        worst = Math.max(worst, slip(b));
      }
      expect(Math.hypot(...b.v)).toBeGreaterThan(10);
      expect(worst).toBeLessThan(1);
    }
  });

  it('the views from it follow it, eased in and out: from outside a little behind its turns, never more than its most, pushed back as it speeds up; from the cockpit very faintly; rigid at 0 % (the owner: "add much more dampening and limit a bit more the range the camera can lag behind", "For the internal camera, make it ease-in&out")', () => {
    const lifted = run(powered(bodyAt(parked), true), 4, { ...none, lift: 1 });
    const behind = (a: readonly number[], b: readonly number[]) => (Math.acos(Math.min(1, a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!)) * 180) / Math.PI;
    const turn = (how: FollowHow, comfort: number, fps = 60) => {
      let [c, b] = [followed(null, lifted, [1, 0, 0, 0], 9.81, 1 / fps, how, comfort), lifted];
      const seen: number[] = [];
      for (let i = 1; i <= fps * 2.5; i++) {
        b = flown(b, { ...none, yaw: 1 }, flat, 1 / fps);
        c = followed(c, b, [1, 0, 0, 0], 9.81, 1 / fps, how, comfort);
        seen.push(behind(waysIn(c.q).nose, waysIn(b.q).nose));
      }
      return seen;
    };
    const chase = turn(FOLLOWS.chase, 1);
    // (Eased in: hardly anything at first, then more, to some degrees behind, never past its most.)
    expect(chase[5]!).toBeLessThan(0.1);
    expect(chase.at(-1)!).toBeGreaterThan(3);
    expect(Math.max(...chase)).toBeLessThan(FOLLOWS.chase.most[1]);
    expect(turn(FOLLOWS.chase, 1, 144).at(-1)!).toBeCloseTo(chase.at(-1)!, 1);
    const cockpit = turn(FOLLOWS.cockpit, 1);
    expect(Math.max(...cockpit)).toBeLessThan(FOLLOWS.cockpit.most[1]);
    expect(cockpit.at(-1)!).toBeGreaterThan(0.3);
    expect(Math.max(...turn(FOLLOWS.chase, 0))).toBeLessThan(1e-3);
    // (Speeding ahead, pushed back; rigid at 0 %.)
    for (const comfort of [1, 0]) {
      let [c, b] = [followed(null, lifted, [1, 0, 0, 0], 9.81, 1 / 60, FOLLOWS.chase, comfort), lifted];
      for (let t = 0; t < 1; t += 1 / 60) {
        b = flown(b, { ...none, throttle: 1 }, flat, 1 / 60);
        c = followed(c, b, [1, 0, 0, 0], 9.81, 1 / 60, FOLLOWS.chase, comfort);
      }
      const n = waysIn(b.q).nose;
      const back = c.shove[0] * n[0] + c.shove[1] * n[1] + c.shove[2] * n[2];
      if (comfort) expect(back).toBeLessThan(-0.1);
      else expect(back).toBe(0);
    }
    // (Its roll followed further behind than its yaw, its sideways push further than the rest: the owner, "Make the camera roll lag a bit more behind the
    // jumper, and the left/right translation too".)
    expect(FOLLOWS.chase.behind[2]).toBeGreaterThan(FOLLOWS.chase.behind[1]);
    expect(FOLLOWS.chase.most[2]).toBeGreaterThan(FOLLOWS.chase.most[1]);
    expect(FOLLOWS.chase.reach[0]).toBeGreaterThan(FOLLOWS.chase.reach[2]);
    let [rc, rb] = [followed(null, lifted, [1, 0, 0, 0], 9.81, 1 / 60, FOLLOWS.chase, 1), lifted];
    let rolled = 0;
    for (let t = 0; t < 1.5; t += 1 / 60) {
      rb = flown(rb, { ...none, roll: 1 }, flat, 1 / 60);
      rc = followed(rc, rb, [1, 0, 0, 0], 9.81, 1 / 60, FOLLOWS.chase, 1);
      rolled = Math.max(rolled, behind(waysIn(rc.q).up, waysIn(rb.q).up));
    }
    expect(rolled).toBeGreaterThan(Math.max(...chase));
    expect(rolled).toBeLessThan(FOLLOWS.chase.most[2]);
    // (Round it and down so far: where the far view looks from behind.)
    expect(Math.asin(-waysIn(roundAndDown(0, 0.3)).nose[1])).toBeCloseTo(0.3, 9);
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain("const PILOT_VIEWS: readonly View[] = ['eyes', 'far'];");
    expect(page).toContain('height.only = pilotSeat ? PILOT_VIEWS : null;');
    expect(page).toContain('chase = followed(chase, ship, roundAndDown(orbit.yaw, orbit.pitch), gravityHere() * G, dt, FOLLOWS.chase, inertia);');
    expect(page).toContain('cockpit = followed(cockpit, ship, [1, 0, 0, 0], gravityHere() * G, dt, FOLLOWS.cockpit, inertia);');
    expect(page).toContain('const orbit: { yaw: number; pitch: number; far: number } = { yaw: 0, pitch: ORBIT_BACK.pitch, far: 22 };');
    expect(ORBIT_BACK.pitch).toBe(0.06);
    // (Back behind it by itself as it goes ahead, once not moved round for a moment; not while it stands, nor just after being moved: the owner, "Make the
    // external camera auto-recenter when the jumper moves forward".)
    const moved = { yaw: 2, pitch: 0.8 };
    expect(orbitBack(moved, 0, 5, 1 / 60)).toBe(moved);
    expect(orbitBack(moved, 30, 0.2, 1 / 60)).toBe(moved);
    let o = moved;
    for (let t = 0; t < 3; t += 1 / 60) o = orbitBack(o, 30, 5, 1 / 60);
    expect(Math.abs(o.yaw)).toBeLessThan(0.01);
    expect(o.pitch).toBeCloseTo(ORBIT_BACK.pitch, 2);
    // (The short way round, and slower when slow.)
    expect(orbitBack({ yaw: 6, pitch: 0.06 }, 30, 5, 1 / 60).yaw).toBeLessThan(0);
    expect(Math.abs(orbitBack(moved, 2, 5, 1 / 60).yaw - 2)).toBeLessThan(Math.abs(orbitBack(moved, 30, 5, 1 / 60).yaw - 2));
  });

  it('its HUD: speed, height over the sea and the land, the G felt; its diagram in its own frame (the owner: "a very minimal HUD ... a 3D diagram showing forces and intertia")', () => {
    // (At rest, one feels 1 g up: the ground's push.)
    let b = run(powered(bodyAt(parked), true), 2);
    let hud = hudOf(b, heightOver(b, flat.ground), -300, 9.81);
    expect(hud.speed).toBeLessThan(0.01);
    expect(hud.g).toBeCloseTo(1, 1);
    expect(hud.altitude).toBeCloseTo(b.at[1] + 300, 6);
    expect(hud.radio).toBeGreaterThanOrEqual(0);
    expect(hud.pushed[1]).toBeGreaterThan(0.3);
    expect(Math.abs(hud.pushed[0])).toBeLessThan(0.01);
    // (Hovering, its drive holds it: 1 g still; flying ahead, where it goes is ahead: up the diagram and to its right as seen from behind and aside.)
    b = run(run(b, 3, { ...none, lift: 1 }), 4, { ...none, throttle: 1 });
    hud = hudOf(b, heightOver(b, flat.ground), 0, 9.81);
    expect(hud.speed).toBeGreaterThan(5);
    expect(hud.g).toBeCloseTo(1, 1);
    const ahead = onDiagram([0, 0, 1]);
    const n = Math.hypot(...hud.going);
    expect(n).toBeGreaterThan(0.1);
    expect(hud.going[0] / n).toBeCloseTo(ahead[0] / Math.hypot(...ahead), 2);
    expect(hud.going[1] / n).toBeCloseTo(ahead[1] / Math.hypot(...ahead), 2);
    expect(Math.hypot(...hud.going)).toBeLessThanOrEqual(1.0001);
    // (Its artificial horizon: level, nothing; its nose up, its right side down, as many degrees. Its mode and throttle, as asked.)
    expect(Math.abs(hud.pitch)).toBeLessThan(1);
    expect(Math.abs(hud.roll)).toBeLessThan(1);
    expect(hud.mode).toBe('HOVER');
    expect(hudOf(b, 10, 0, 9.81, { throttle: -0.4 }).throttle).toBeCloseTo(-0.4, 9);
    // (On a world with no sea, its altitude from the height its land lies at, not from its deepest ground.)
    expect(hudOf(b, 10, -27_000, 9.81, { datum: 0 }).altitude).toBeCloseTo(b.at[1], 9);
    const tilted_ = run(b, 1, { ...none, pitch: 1, roll: 0.5 });
    const seen = hudOf(tilted_, 10, 0, 9.81);
    expect(seen.pitch).toBeGreaterThan(5);
    expect(seen.roll).toBeGreaterThan(5);
    // (Falling unpowered: nothing pushes it, 0 g.)
    b = run(powered(b, false), 0.5);
    hud = hudOf(b, heightOver(b, flat.ground), 0, 9.81);
    expect(hud.g).toBeLessThan(0.05);
  });

  it('its speeds grow with its height over the land, as its radio altimeter has it, and fall again near the ground (the owner: "above 6/7 meters it needs to start scaling up progressively")', () => {
    expect(speedsAt(0)).toBe(1);
    expect(speedsAt(FLIGHT_DEFAULTS.high.from)).toBe(1);
    expect(speedsAt(FLIGHT_DEFAULTS.high.from + FLIGHT_DEFAULTS.high.per)).toBeCloseTo(2, 9);
    expect(speedsAt(10_000)).toBe(FLIGHT_DEFAULTS.high.most);
    let b = run(run(powered(bodyAt(parked), true), 2), 30, { ...none, lift: 1 });
    expect(b.v[1]).toBeCloseTo(FLIGHT_DEFAULTS.closed.up * FLIGHT_DEFAULTS.high.most, 0);
    // (Down from high: slower as the ground comes, touching it no faster than its speed near it.)
    let touched = 0;
    for (let t = 0; t < 200 && !b.touching; t += 1 / 60) {
      b = flown(b, { ...none, lift: -1 }, flat, 1 / 60);
      if (b.touching) touched = -b.v[1];
    }
    expect(b.touching).toBe(true);
    expect(touched).toBeLessThan(FLIGHT_DEFAULTS.closed.down + 0.3);
  });

  it('turns about its own axes as asked: its nose right, up; its right wing down', () => {
    const up = run(run(powered(bodyAt(parked), true), 2), 2, { ...none, lift: 1 });
    const yawed = waysOf(run(up, 1, { ...none, yaw: 1 }));
    // (Its nose along -z, its right +x... turned right: its nose towards +x.)
    expect(yawed.ahead[0]).toBeGreaterThan(0.2);
    expect(waysOf(run(up, 1, { ...none, pitch: 1 })).ahead[1]).toBeGreaterThan(0.1);
    expect(waysOf(run(up, 1, { ...none, roll: 1 })).right[1]).toBeLessThan(-0.1);
  });

  it('powered off in flight, it falls as it went (the owner: "drop like a rock, maintaining whatever inertia he had"), and rests where it comes down', () => {
    let b = run(run(run(powered(bodyAt(parked), true), 2), 4, { ...none, lift: 1 }), 2, { ...none, throttle: 1 });
    const going = b.v[2];
    b = powered(b, false);
    const after = run(b, 0.3);
    expect(after.v[2]).toBeCloseTo(going, 1);
    expect(after.v[1]).toBeLessThan(-2);
    b = run(after, 6);
    expect(b.asleep).toBe(true);
    expect(heightOver(b, flat.ground)).toBeGreaterThan(-0.03);
    expect(heightOver(b, flat.ground)).toBeLessThan(0.05);
  });

  it('falls by its world’s own gravity', () => {
    const fall = (gravity: number) => run(powered(run(run(powered(bodyAt(parked), true), 2), 4, { ...none, lift: 1 }), false), 0.5, none, { gravity, ground: () => 0 }).v[1];
    expect(fall(9.81 * 0.4)).toBeGreaterThan(fall(9.81) + 1);
  });

  it('settles on the land under it as it comes down, wherever that is', () => {
    const slope: World = { gravity: 9.81, ground: (x) => 0.1 * x };
    const b = run(powered(run(run(powered(bodyAt({ at: [0, 3, 0], yaw: 0 }), true), 2), 3, { ...none, lift: 1 }), false), 6, none, slope);
    expect(heightOver(b, slope.ground)).toBeGreaterThan(-0.03);
    expect(heightOver(b, slope.ground)).toBeLessThan(0.05);
  });

  it('carried with the chart as it moves: its place and its heading turned as the chart turns there', () => {
    const b = { ...bodyAt(parked), v: [1, 0, 0] as const };
    const c = carried(b, 5, 6, Math.PI / 2);
    expect(c.at).toEqual([5, b.at[1], 6]);
    expect(parkedOf(c).yaw).toBeCloseTo(Math.PI / 2, 9);
    expect(c.v[2]).toBeCloseTo(1, 9);
  });

  it('its frame on the chart with its whole turn: into it and out of it again, as it is drawn', () => {
    const b = run(run(powered(bodyAt(parked), true), 2), 2, { ...none, lift: 1, pitch: 0.5, roll: 0.5 });
    const p = parkedOf(b);
    const q = [3, 2, -1] as const;
    const back = outOfShip(p, intoShip(p, q));
    for (let i = 0; i < 3; i++) expect(back[i]).toBeCloseTo(q[i]!, 9);
    const m = parkedMatrix(p);
    const out = outOfShip(p, [1, 2, 3]);
    for (let i = 0; i < 3; i++) expect(m[i]! * 1 + m[4 + i]! * 2 + m[8 + i]! * 3 + m[12 + i]!).toBeCloseTo(out[i]!, 9);
  });

  it('the view from its seat turned as it is: its nose ahead, its roll', () => {
    const level = eyeTurn([0, 0, -1], [1, 0, 0]);
    for (const k of ['yaw', 'pitch', 'roll'] as const) expect(level[k]).toBeCloseTo(0, 9);
    // (Its right wing down: rolled to its right.)
    expect(eyeTurn([0, 0, -1], [Math.cos(0.3), -Math.sin(0.3), 0]).roll).toBeCloseTo(0.3, 9);
    // (Its nose down: looking down, the eye's pitch over 0.)
    expect(eyeTurn([0, -Math.sin(0.4), -Math.cos(0.4)], [1, 0, 0]).pitch).toBeCloseTo(0.4, 9);
  });

  it('inside it its frame is one’s own: what is posed in it level, turned with it as it is tilted, his bones too (the owner: "inertial reference")', () => {
    let b = powered(bodyAt({ at: [11, 0, 2], yaw: 2.2 }), true);
    b = run(b, 3, { ...none, lift: 1, pitch: 0.6, roll: -0.5 });
    const p = parkedOf(b);
    const q = [0.4, 1.1, 2.3] as const;
    const shift = { x: 3, z: 4000 };
    const posed = outOfShip({ at: p.at, yaw: p.yaw }, q);
    const t = tiltOf(p);
    const got = tilted(t, [posed[0] + shift.x, posed[1], posed[2] + shift.z], shift);
    const want = outOfShip(p, q);
    expect(got[0] - shift.x).toBeCloseTo(want[0], 9);
    expect(got[1]).toBeCloseTo(want[1], 9);
    expect(got[2] - shift.z).toBeCloseTo(want[2], 9);
    const bone = new Float32Array([1, 0, 0, posed[0] + shift.x, 0, 1, 0, posed[1], 0, 0, 1, posed[2] + shift.z]);
    const s = tiltedSkin(t, bone, shift);
    for (const [i, k] of [[0, 3], [1, 7], [2, 11]] as const) expect(s[k]!).toBeCloseTo(got[i], 2);
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    // (Far out his bones given from the drawing's origin, the tilt's pivot so too: farOrigin.ts.)
    expect(page).toContain('skin: (sitting || aboard) && w && shipTilt ? tiltedSkin({ ...shipTilt, at: fromIt(shipTilt.at, drawnFrom) }, skinFrom(w, drawnFrom), shift) : ((k) => (k ? skinFrom(k, drawnFrom) : null))(belt?.w ?? w),');
  });

  it('aboard on foot, its frame is his world (the owner: "when entering a ship, it should become the new reference for the player, making the world around him move instead of him moving in the world"): over its floors he is aboard, in its frame as it is or level; moved, it carries him; his eye turned with its tilt', () => {
    let b = powered(bodyAt({ at: [0, 0, 0], yaw: 0.6 }), true);
    b = run(run(run(b, 4, { ...none, lift: 1 }), 0.5, { ...none, roll: 1 }), 1);
    const p = parkedOf(b);
    const level = { at: p.at, yaw: p.yaw };
    const floors = [{ x0: -1, x1: 1, z0: -3, z1: 2, top0: 0.2, top1: 0.2 }];
    const onFloor = (frame: typeof p, u: number, w: number) => {
      const q = outOfShip(frame, [u, 0.2, w]);
      return { x: q[0], y: q[1] + STANDS, z: q[2] };
    };
    expect(aboardAt(floors, level, onFloor(level, 0.5, -1))).toBe(true);
    expect(aboardAt(floors, p, onFloor(p, 0.5, -1))).toBe(true);
    expect(aboardAt(floors, level, onFloor(level, 2.5, -1))).toBe(false);
    expect(aboardAt(floors, level, { ...onFloor(level, 0.5, -1), y: onFloor(level, 0.5, -1).y + 3 })).toBe(false);
    // (Come aboard, set in its level frame where he stood in it.)
    const q = onFloor(p, 0.5, -1);
    const c = carriedAboard([q.x, q.y, q.z], p, level);
    expect(aboardAt(floors, level, { x: c[0], y: c[1], z: c[2] })).toBe(true);
    // (It moves and turns: he keeps his place and his way in it.)
    const [from, to] = [{ at: [1, 2, 3] as const, yaw: 0.3 }, { at: [40, 9, -7] as const, yaw: 1.9 }];
    const moved = carriedAboard([2, 3.5, 1], from, to);
    intoShip(to, moved).forEach((v, i) => expect(v).toBeCloseTo(intoShip(from, [2, 3.5, 1])[i]!, 9));
    const way = turnedAboard([0, 0, 1], from, to);
    expect(Math.hypot(...way)).toBeCloseTo(1, 9);
    expect(way[0]).toBeCloseTo(outOfShip({ ...to, at: [0, 0, 0] }, intoShip({ ...from, at: [0, 0, 0] }, [0, 0, 1]))[0], 9);
    // (Looking along its nose as it is rolled, his view rolled as much, its pitch and way kept.)
    const r = turnOf(p);
    const roll = Math.atan2(r[1]!, r[4]!);
    expect(Math.abs(roll)).toBeGreaterThan(0.1);
    const nose = outOfShip({ at: [0, 0, 0], yaw: p.yaw }, [0, 0, 1]);
    const yaw = Math.atan2(-nose[0], -nose[2]);
    const e = tiltedEye(tiltOf(p), { x: p.at[0], y: p.at[1] + 1.6, z: p.at[2], yaw, pitch: 0, level: 0.5 });
    expect(e.roll).toBeCloseTo(roll, 6);
    expect(e.pitch).toBeCloseTo(0, 4);
    expect(e.yaw).toBeCloseTo(yaw, 6);
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('aboardLow !== null');
    expect(page).toContain('const [x, y, z] = carriedAboard([m.x - shift.x, m.y, m.z - shift.z], from, to);');
    expect(page).toContain('(aboard && !sitting && shipTilt ? tiltedEye(shipTilt, walking) : walking)');
  });

  it('turned otherwise than square, its floors are ground one stands on', () => {
    const p = { at: [0, 0, 0] as const, yaw: 0.5 };
    const floors = [{ x0: -1, x1: 1, z0: -2, z1: 2, top0: 0.17, top1: 0.17 }];
    const [x, , z] = outOfShip(p, [0.5, 0, 1]);
    expect(floorAt(floors, p, x, z)).toBeCloseTo(0.4 + 0.17, 9);
    const [fx, , fz] = outOfShip(p, [1.5, 0, 1]);
    expect(floorAt(floors, p, fx, fz)).toBe(-Infinity);
    expect(floorAt(floors, { at: [0, 0, 0], yaw: Math.PI }, 0, 0)).toBe(-Infinity);
  });

  it('its headlight lights the world as his flashlight does, its own beam (the owner: "add a keybind for headlights in flight, Make it T by default")', () => {
    const lit = { at: [0, 2, 0] as const, to: [0, -0.2, -1] as const, seen: 1 };
    const torch = torchNumbers(lit, [0, 0, 0], 1);
    const head = torchNumbers({ ...lit, lamp: HEADLAMP }, [0, 0, 0], 1);
    expect(head[8]! / torch[8]!).toBeCloseTo(HEADLAMP.candela / TORCH.candela, 4);
    expect(head[7]).toBe(HEADLAMP.reach);
    // (As the eye's meter takes it: where its beam meets the land, on its share of the view; high up, hardly anything: the owner, "The headlights makes the
    // whole surroundings dark when turned on".)
    const way = [0, -0.22, 1].map((c) => c / Math.hypot(0, 0.22, 1)) as unknown as [number, number, number];
    const high = beamPool(HEADLAMP, [0, 140, 0], way, () => 0)[1] * 127_000;
    const low = beamPool(HEADLAMP, [0, 2, 0], way, () => 0)[1] * 127_000;
    expect(high).toBeLessThan(0.1);
    expect(low).toBeGreaterThan(50);
    expect(high).toBeLessThan((torchPool(true, HEADLAMP, 40)[1] * 127_000) / 100);
    // (Never all at once as it turns: its whole beam read, not two rays of it, the land met by one and the night darkened by 40 %; the owner's video, 2026-12-16.)
    const at = (down: number, h = 50) => beamPool(HEADLAMP, [0, h, 0], [0, -Math.sin(down), Math.cos(down)], () => 0)[1] * 127_000;
    for (let down = -0.2; down < 0.35; down += 0.01) expect(at(down + 0.01)).toBeLessThan(at(down) * 1.2 + 0.02);
    // (A few rays a frame, eased: there in half a second as it comes on, then slow; none as it goes off.)
    const meter = new BeamMeter();
    const run = (to: readonly [number, number, number], seconds: number) => {
      let lux = 0;
      for (let t = 0; t < seconds; t += 1 / 60) lux = meter.pool(true, HEADLAMP, [0, 50, 0], to, () => 0, 1 / 60)[1] * 127_000;
      return lux;
    };
    const [shallow, steep] = [0.05, 0.25].map((d) => [0, -Math.sin(d), Math.cos(d)] as const) as [readonly [number, number, number], readonly [number, number, number]];
    expect(run(shallow, 0.5)).toBeGreaterThan(0.6 * at(0.05));
    const before = run(shallow, 8);
    expect(before).toBeCloseTo(at(0.05), 2);
    expect(run(steep, 0.25)).toBeLessThan(before + 0.3 * (at(0.25) - before));
    expect(run(steep, 12)).toBeCloseTo(at(0.25), 2);
    // (Taking off, from a metre to 12 over the ground: the night not held black by what lit it there.)
    const rising = new BeamMeter();
    for (let t = 0; t < 4; t += 1 / 60) rising.pool(true, HEADLAMP, [0, 1.5, 0], steep, () => 0, 1 / 60);
    let after = 0;
    for (let t = 0; t < 3; t += 1 / 60) after = rising.pool(true, HEADLAMP, [0, 12, 0], steep, () => 0, 1 / 60)[1] * 127_000;
    expect(after).toBeLessThan(1.5 * at(0.25, 12));
    expect(meter.pool(false, HEADLAMP, [0, 50, 0], steep, () => 0, 1 / 60)).toEqual([0, 0, 0]);
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('if (ship?.on && lightsDown && !lightsWas) headOn = !headOn;');
    expect(page).toContain('torch: headLit && parked ? {');
  });

  it('in Play in 3D: flown from either pilot’s seat, by the player’s binds; the view from the seat, or round it in the far view; up only once landed', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('const pilots = !!sitting && sitting.t >= 1 && PILOTS.includes(sitting.place) && !held && !mapHolds;');
    // (Under Newton's, its orbital cap gone: docs/jumper-plan/12 phase 1, test/jumperSpace.test.ts.)
    expect(page).toContain('ship = flownBody(ship, asks, { gravity, ground: groundAt, radio: radioAt, sea: planet().sea, air, top, fastest: climbMost(ship.at[1] - planet().sea, top, hands), field: chartField(gravity, RADIUS, outOf(frameAt(up), spin)) }, step);');
    expect(page).toContain("if (sitting && sitting.t >= 1 && parked && ship && ask.view === 'far') {");
    expect(page).toContain("if (sitting && leaveNow && !landed_) say('Land first.', now + 2000);");
    expect(page).toContain('ship = carried(ship, c.x, c.z, c.turn);');
  });
});
