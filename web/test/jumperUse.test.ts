// The puddle jumper's ramp and door, used by looking at them (camera/jumperHere.ts `lookedAt`, `doesTo`, `inItsWay`; ships/solid.ts `sweptBy`;
// docs/jumper-plan/09-flight.md, phase 3; the owner, 2026-12-14: "openable doors when looking at them"): what is in the middle of the view within
// reach, from outside or in, nothing through a wall or the hull; what its key does to it; never closed on him; what a moving ramp sweeps solid; in Play
// in 3D the key's tap the jumper's while it is looked at, the middle marked with a hand and what it does, the key in the view's bottom right corner.
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import { DOWN, REACH, STANDS, doesTo, inItsWay, lookedAt, through } from '../src/tuner/camera/jumperHere.ts';
import { makeJumper } from '../src/tuner/ships/jumper.ts';
import { plateAt, plateOf, solidNow, solidOf, sweptBy, type ShipSolid } from '../src/tuner/ships/solid.ts';

let s: ShipSolid;
beforeAll(() => void (s = solidOf(makeJumper(), STANDS, DOWN)), 60_000);
const parked = { at: [0, 0, 0] as const, yaw: 0 };
const unit = (v: readonly number[]) => v.map((c) => c / Math.hypot(...v)) as unknown as [number, number, number];
/** What of it is looked at through his own eyes there, along a way, the ship as given. */
const at = (look: { turn: number; door: number }, eye: readonly number[], way: readonly number[]) =>
  lookedAt(s, solidNow(s, look), parked, { x: eye[0]!, y: eye[1]!, z: eye[2]! }, unit(way), { x: eye[0]!, y: eye[1]!, z: eye[2]! });
const open = { turn: DOWN, door: 1 };
const shut = { turn: 0, door: 0 };
const eyes = () => STANDS + s.floors[0]!.top0 + 1.6;

describe('the jumper’s ramp and door, used by looking at them', () => {
  it('finds where a ray goes into a box and out of it', () => {
    expect(through([0, 0, -5], [0, 0, 1], { lo: [-1, -1, -1], hi: [1, 1, 1] })).toEqual([4, 6]);
    expect(through([0, 3, -5], [0, 0, 1], { lo: [-1, -1, -1], hi: [1, 1, 1] })).toBeNull();
    expect(through([0, 0, 0], [1, 0, 0], { lo: [-1, -1, -1], hi: [1, 1, 1] })).toEqual([0, 1]);
  });

  it('is the ramp, looked at from behind, down or shut, or its doorway from in the aft cabin; not from too far', () => {
    expect(at(open, [0, 1.6, -6], [0, -0.5, 1])).toBe('ramp');
    expect(at(shut, [0, 1.6, -5.4], [0, 0, 1])).toBe('ramp');
    expect(at({ turn: DOWN / 2, door: 0.5 }, [0, 1.6, -6], [0, -0.3, 1])).toBe('ramp');
    expect(at(open, [0, eyes(), -1.5], [0, -0.2, -1])).toBe('ramp');
    expect(at(open, [0, 1.6, -9], [0, -0.2, 1])).toBeNull();
    expect(REACH).toBe(2);
  });

  it('is the door, from either room, and nothing through a wall or the hull', () => {
    expect(at(shut, [0, eyes(), -1.2], [0, -0.1, 1])).toBe('door');
    expect(at(shut, [0, eyes(), 1.0], [0, -0.1, -1])).toBe('door');
    expect(at(open, [0, eyes(), -1.5], [1, 0, 0])).toBeNull();
    expect(at(open, [3, 1.6, -1], [-1, 0, 0])).toBeNull();
  });

  it('says what its key does to each, by where it is asked to go', () => {
    expect(doesTo('ramp', { ramp: 1, door: 1 })).toBe('Raise the ramp');
    expect(doesTo('ramp', { ramp: 0, door: 1 })).toBe('Lower the ramp');
    expect(doesTo('door', { ramp: 1, door: 1 })).toBe('Shut the door');
    expect(doesTo('door', { ramp: 1, door: 0 })).toBe('Open the door');
  });

  it('is never closed on him: not while he is on the ramp or under its way, nor in the doorway', () => {
    expect(inItsWay('ramp', s, parked, { x: 0, z: -3.5 })).toBe(true);
    expect(inItsWay('ramp', s, parked, { x: 0.5, z: -4.8 })).toBe(true);
    expect(inItsWay('ramp', s, parked, { x: 0, z: -1.5 })).toBe(false);
    expect(inItsWay('ramp', s, parked, { x: 0, z: -6.5 })).toBe(false);
    expect(inItsWay('door', s, parked, { x: 0, z: -0.26 })).toBe(true);
    expect(inItsWay('door', s, parked, { x: 0, z: 1.2 })).toBe(false);
  });

  it('holds its ramp solid where it is on its way, its plate’s end and edges as it rests once down; its door’s leaves apart', () => {
    const half = solidNow(s, { turn: DOWN / 2, door: 0.5 });
    expect(half.parts.ramp).toEqual(plateOf(s, DOWN / 2).boxes);
    // (All of it within what it sweeps.)
    const swept = sweptBy(s);
    for (const b of plateAt(s, DOWN / 2)) expect(b.z0 >= swept.z0 - 1e-9 && b.z1 <= swept.z1 + 1e-9 && b.low >= swept.low - 1e-9 && b.top <= swept.top + 1e-9).toBe(true);
    expect(solidNow(s, open).parts.ramp[0]).toEqual(plateAt(s, DOWN)[0]);
    expect(solidNow(s, shut).parts.ramp.length).toBe(s.shut.length);
    expect(half.parts.door.length).toBe(s.leaves.reduce((n, l) => n + l.boxes.length, 0));
  });

  it('in Play in 3D: the key’s tap the jumper’s while it is looked at, its ramp and door in their own time, the middle marked, the key said in the corner', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('key: shipAimed !== null || (sitting && !navOn) ? { ...key, pressed: false, down: false } : key');
    expect(page).toContain("other: shipAimed !== null ? doesTo(shipAimed, shipTo) : null");
    expect(page).toContain('shipWay = { ramp: rampOn(shipWay.ramp, shipTo.ramp, dt), door: rampOn(shipWay.door, shipTo.door, dt, DOORS) };');
    expect(page).toContain("else if (shipAimed === 'door' && inItsWay(shipAimed, shipSolid!.solid, parked, him_)) say('Step out of the doorway first.'");
    // (Its ramp whether he stands on it or not: the owner, "remove the annoying "step off the ramp first" feature".)
    expect(page).not.toContain('Step off the ramp first.');
    // (Its key said among the others, in the view's bottom right corner (dhdUse.ts Hint, .camera-trial-hints: docs/LOOK_RULES.md, "Control hints").)
    expect(page).toContain("      const shipSays = parked ? shipHintNow : '';");
    expect(page).toContain("...(shipSays ? [{ how: 'Press' as const, key: keyName(useKey), pad: 'X', what: `to ${shipSays.charAt(0).toLowerCase()}${shipSays.slice(1)}` }] : [])");
    const css = readFileSync(new URL('../src/tuner/camera/camera.css', import.meta.url), 'utf8');
    const hints = css.slice(css.indexOf('.camera-trial-hints {'), css.indexOf('}', css.indexOf('.camera-trial-hints {')));
    expect(hints).toContain('right: 16px;');
    expect(hints).toContain('bottom: 14px;');
    expect(css).not.toContain('.camera-trial-keys');
    const hand = readFileSync(new URL('../src/tuner/camera/dhdHand.ts', import.meta.url), 'utf8');
    expect(hand).toContain('else if (other) this.cursor.over(true, other, b.now, 0);');
  });
});
