// Play in 3D's controls as the player binds them (src/tuner/camera/binds.ts, footControls.ts, ControlsPage.tsx; docs/jumper-plan/10-flying.md, phase 1;
// the owner, 2026-12-14): the axes tuned as DCS World's are, keys ramped, the mouse a stick, an axis or a button bound by moving or pressing it, what is
// kept read back, a key taken from another action; on foot, the keys as bound.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { ANY, DEFAULT_BINDS, NO_RAMPS, bindsFrom, deviceName, flightOf, freed, keysIn, movedAxis, pressedButton, ramped, sourceName, stickMoved, tuned, tuning, type Now, type PadNow } from '../src/tuner/camera/binds.ts';
import { fromKeys, isHis } from '../src/tuner/camera/footControls.ts';

const nothing: Now = { keys: new Set(), mouse: { x: 0, y: 0 }, pads: [] };
const pad = (axes: number[], pressed: number[] = [], standard = true, id = 'Xbox Controller (STANDARD GAMEPAD Vendor: 045e Product: 0b13)'): PadNow => ({
  id,
  standard,
  axes,
  buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), value: pressed.includes(i) ? 1 : 0 })),
});

describe('an axis tuned', () => {
  it('straight by default, nothing in its dead zone, all of it at its end', () => {
    const t = tuning({ dead: 0.1 });
    expect(tuned(0.05, t)).toBe(0);
    expect(tuned(-0.1, t)).toBe(0);
    expect(tuned(1, t)).toBeCloseTo(1, 9);
    expect(tuned(-1, t)).toBeCloseTo(-1, 9);
    expect(tuned(0.55, t)).toBeCloseTo(0.5, 9);
  });

  it('inverted, saturated (all of it before its end; never more than so much), curved', () => {
    expect(tuned(0.6, tuning({ dead: 0, invert: true }))).toBeCloseTo(-0.6, 9);
    expect(tuned(0.5, tuning({ dead: 0, satX: 0.5 }))).toBeCloseTo(1, 9);
    expect(tuned(1, tuning({ dead: 0, satY: 0.7 }))).toBeCloseTo(0.7, 9);
    // (Soft round the middle, steep at the ends; the other way under 0; its ends where they were.)
    expect(tuned(0.5, tuning({ dead: 0, curve: 1 }))).toBeCloseTo(0.125, 9);
    expect(tuned(0.5, tuning({ dead: 0, curve: -1 }))).toBeGreaterThan(0.5);
    expect(tuned(1, tuning({ dead: 0, curve: 1 }))).toBeCloseTo(1, 9);
    // (Never back the other way as it goes further.)
    for (const t of [tuning(), tuning({ curve: 0.6, satX: 0.7 }), tuning({ curve: -0.6, satY: 0.5, dead: 0.2 })])
      for (let v = -1; v < 1; v += 0.01) expect(tuned(v + 0.01, t)).toBeGreaterThanOrEqual(tuned(v, t) - 1e-12);
  });
});

describe('flight asked of the binds', () => {
  it('keys give their way gradually, all of it in the time set, back as gradually (the owner: "gradually send 100% input")', () => {
    const w: Now = { ...nothing, keys: new Set(['KeyW']) };
    let r = NO_RAMPS;
    let asks = flightOf(DEFAULT_BINDS, w, r, DEFAULT_BINDS.ramp / 2);
    expect(asks.asks.throttle).toBeCloseTo(0.5, 9);
    asks = flightOf(DEFAULT_BINDS, w, asks.ramps, DEFAULT_BINDS.ramp);
    expect(asks.asks.throttle).toBe(1);
    r = asks.ramps;
    expect(flightOf(DEFAULT_BINDS, nothing, r, DEFAULT_BINDS.ramp / 4).asks.throttle).toBeCloseTo(0.75, 9);
    expect(ramped(0, 1, 1, 0)).toBe(1);
  });

  it('the owner’s keys: W/S, A/D, Space and C, the French A and E for roll (KeyQ, KeyE); the mouse yaw and pitch, its up the nose up', () => {
    const at = (codes: string[]) => flightOf(DEFAULT_BINDS, { ...nothing, keys: new Set(codes) }, NO_RAMPS, 10).asks;
    expect(at(['KeyW'])).toMatchObject({ throttle: 1 });
    expect(at(['KeyS'])).toMatchObject({ throttle: -1 });
    expect(at(['KeyA', 'Space'])).toMatchObject({ strafe: -1, lift: 1 });
    expect(at(['KeyD', 'KeyC'])).toMatchObject({ strafe: 1, lift: -1 });
    expect(at(['KeyQ'])).toMatchObject({ roll: -1 });
    expect(at(['KeyE'])).toMatchObject({ roll: 1 });
    expect(DEFAULT_BINDS.buttons.power).toContainEqual({ kind: 'key', code: 'KeyU' });
    const mouse = flightOf(DEFAULT_BINDS, { ...nothing, mouse: { x: 0.5, y: -0.5 } }, NO_RAMPS, 0).asks;
    expect(mouse.yaw).toBeGreaterThan(0.4);
    expect(mouse.pitch).toBeGreaterThan(0.4);
  });

  it('a controller: its sticks to go and turn, its triggers up and down, as far as they are pulled; the strongest binding wins', () => {
    const p = { ...pad([0, -1, 0.5, 0]), buttons: pad([]).buttons.map((b, i) => (i === 7 ? { pressed: true, value: 0.5 } : b)) };
    const a = flightOf(DEFAULT_BINDS, { ...nothing, pads: [p] }, NO_RAMPS, 10).asks;
    expect(a.throttle).toBeCloseTo(1, 9);
    expect(a.yaw).toBeGreaterThan(0.4);
    expect(a.lift).toBeCloseTo(0.5, 9);
    // (A stick that is no standard controller is not one: bound by its own name alone.)
    expect(flightOf(DEFAULT_BINDS, { ...nothing, pads: [pad([0, -1], [], false, 'VPC Stick')] }, NO_RAMPS, 10).asks.throttle).toBe(0);
  });

  it('the mouse as a stick: it stays where it is left, inside its circle', () => {
    let at = stickMoved({ x: 0, y: 0 }, 100, 0, 200);
    expect(at).toEqual({ x: 0.5, y: 0 });
    at = stickMoved(at, 1000, 1000, 200);
    expect(Math.hypot(at.x, at.y)).toBeCloseTo(1, 9);
  });
});

describe('binding', () => {
  it('an axis moved well off where it was, the one moved most; a button pressed since', () => {
    const before = [pad([0, 0, 0, 0]), pad([0, 0, 0], [], false, 'VPC Throttle')];
    expect(movedAxis(before, [pad([0.3, 0, 0, 0]), before[1]!])).toBeNull();
    expect(movedAxis(before, [pad([0.6, 0, 0, -0.9]), before[1]!])).toEqual({ kind: 'axis', device: ANY, index: 3 });
    expect(movedAxis(before, [before[0]!, pad([0, 0, 1], [], false, 'VPC Throttle')])).toEqual({ kind: 'axis', device: 'VPC Throttle', index: 2 });
    expect(pressedButton(before, [pad([0, 0, 0, 0], [5]), before[1]!])).toEqual({ kind: 'button', device: ANY, index: 5 });
    expect(pressedButton([pad([0, 0, 0, 0], [5])], [pad([0, 0, 0, 0], [5])])).toBeNull();
  });

  it('named as they are called: keys, the mouse, a controller’s, a device’s', () => {
    expect(sourceName({ kind: 'button', device: ANY, index: 3 })).toBe('Y');
    expect(sourceName({ kind: 'axis', device: ANY, index: 1 })).toBe('Left stick up and down');
    expect(sourceName({ kind: 'mouse', axis: 'x' })).toBe('Mouse across');
    expect(deviceName('VPC Stick MT-50CM2 (Vendor: 3344 Product: 0194)')).toBe('VPC Stick MT-50CM2');
    expect(sourceName({ kind: 'axis', device: 'VPC Stick MT-50CM2 (Vendor: 3344 Product: 0194)', index: 2 })).toBe('VPC Stick MT-50CM2: axis 3');
  });

  it('a key taken from another flight action as it is given to one', () => {
    expect(keysIn(DEFAULT_BINDS, 'flight').get('KeyU')).toBe('power');
    const b = freed(DEFAULT_BINDS, 'flight', 'KeyW', 'lift');
    expect(keysIn(b, 'flight').has('KeyW')).toBe(false);
    // (Its pair kept with its other key.)
    expect(b.axes.throttle.some((x) => x.kind === 'keys' && x.plus === null && x.minus?.kind === 'key' && x.minus.code === 'KeyS')).toBe(true);
  });

  it('kept and read back as they were; what cannot be read, as by default', () => {
    expect(bindsFrom(JSON.parse(JSON.stringify(DEFAULT_BINDS)))).toEqual(DEFAULT_BINDS);
    expect(bindsFrom(null)).toEqual(DEFAULT_BINDS);
    const odd = bindsFrom({ foot: { jump: 5 }, axes: { yaw: [{ kind: 'axis', from: { kind: 'axis', device: 'VPC Stick', index: 2 }, tune: { dead: 9, curve: 'x' } }, { kind: 'nope' }] }, ramp: -1 });
    expect(odd.foot.jump).toBe('Space');
    expect(odd.axes.yaw).toEqual([{ kind: 'axis', from: { kind: 'axis', device: 'VPC Stick', index: 2 }, tune: { ...tuning(), dead: 0.95 } }]);
    expect(odd.axes.pitch).toEqual(DEFAULT_BINDS.axes.pitch);
    expect(odd.ramp).toBe(0);
  });
});

describe('on foot, the keys as bound', () => {
  it('goes by them, as the 2D game’s go by its own', () => {
    const k = { ...DEFAULT_BINDS.foot, forward: 'KeyI', left: 'KeyJ', jump: 'KeyB', sprint: 'KeyK' };
    expect(fromKeys(new Set(['KeyI']), k)).toMatchObject({ x: 0, z: -1 });
    expect(fromKeys(new Set(['KeyW']), k)).toMatchObject({ x: 0, z: 0 });
    expect(fromKeys(new Set(['KeyJ', 'KeyB', 'KeyK']), k)).toMatchObject({ x: -1, jump: true, pace: 'sprint' });
    expect(isHis('KeyB', k)).toBe(true);
    expect(isHis('Space', k)).toBe(false);
    // (Either Shift sprints while it is a Shift.)
    expect(fromKeys(new Set(['ShiftRight']), DEFAULT_BINDS.foot).pace).toBe('sprint');
  });

  it('the 2D game’s own controls left as they were', () => {
    const shared = readFileSync(new URL('../src/lib/character/controls.ts', import.meta.url), 'utf8');
    expect(shared).toContain("const WAYS: Record<string, [number, number]> = { KeyW: [0, -1], KeyS: [0, 1], KeyA: [-1, 0], KeyD: [1, 0] };");
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('const controls = new FootControls();');
    expect(page).toContain('controls.keys = binds.foot;');
  });
});
