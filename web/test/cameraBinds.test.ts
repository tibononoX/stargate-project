// Play in 3D's controls as the player binds them (src/tuner/camera/binds.ts, footControls.ts, ControlsPage.tsx; docs/jumper-plan/10-flying.md, phase 1;
// the owner, 2026-12-14): the axes tuned as DCS World's are, keys ramped, the mouse a stick, an axis or a button bound by moving or pressing it, what is
// kept read back, a key taken from another action; on foot, the keys as bound.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { ANY, rawOf, pressOf, DEFAULT_BINDS, LEAVE_HOLD, LEVER_MOVES, deadOf, joined, NO_RAMPS, THROTTLE_NONE, THROTTLE_SLIDES, throttleOf, bindsFrom, recentred, deviceName, numbersOf, flightOf, freed, keysIn, movedAxis, pressedButton, ramped, sourceName, stickMoved, tuned, tuning, type Now, type PadNow } from '../src/tuner/camera/binds.ts';
import { fromKeys, isHis } from '../src/tuner/camera/footControls.ts';
import { bitsOf, hidId, layoutOf, readDirectly, readReport } from '../src/tuner/camera/hid.ts';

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

  it('the mouse as a stick back to the middle by itself as it rests, in flight (the owner: "make the mouse auto-recenter in flight"); or not at all', () => {
    expect(DEFAULT_BINDS.recenter).toBe(1);
    const back = recentred({ x: 0.8, y: -0.4 }, DEFAULT_BINDS.recenter, DEFAULT_BINDS.recenter);
    expect(Math.hypot(back.x, back.y)).toBeLessThan(0.06);
    expect(recentred({ x: 0.8, y: -0.4 }, 1, 0)).toEqual({ x: 0.8, y: -0.4 });
  });

  it('in flight mode the throttle is a setting: its keys move it while held and it stays; a throttle\'s own lever sets it where it stands (the owner: "holding W will make the slider go up until released ... Joysticks should follow their axis")', () => {
    const none = { keys: new Set<string>(), mouse: { x: 0, y: 0 }, pads: [] };
    const w = { ...none, keys: new Set(['KeyW']) };
    let t = THROTTLE_NONE;
    for (let i = 0; i < 60; i++) t = throttleOf(DEFAULT_BINDS, w, t, 1 / 60);
    expect(t.set).toBeCloseTo(1 / THROTTLE_SLIDES, 6);
    for (let i = 0; i < 60; i++) t = throttleOf(DEFAULT_BINDS, none, t, 1 / 60);
    expect(t.set).toBeCloseTo(1 / THROTTLE_SLIDES, 6);
    for (let i = 0; i < 600; i++) t = throttleOf(DEFAULT_BINDS, { ...none, keys: new Set(['KeyS']) }, t, 1 / 60);
    expect(t.set).toBe(0);
    // (A lever of its own device: where it stands as soon as it moves, the keys between.)
    const lever = { id: 'Throttle (HID 3344:0194)', standard: false, axes: [0.5], buttons: [] };
    const binds = { ...DEFAULT_BINDS, axes: { ...DEFAULT_BINDS.axes, throttle: [...DEFAULT_BINDS.axes.throttle, { kind: 'axis' as const, from: { kind: 'axis' as const, device: lever.id, index: 0 }, tune: tuning({ dead: 0 }) }] } };
    t = throttleOf(binds, { ...none, pads: [lever] }, THROTTLE_NONE, 1 / 60);
    expect(t.set).toBeCloseTo(0.75, 6);
    t = throttleOf(binds, { ...none, keys: new Set(['KeyS']), pads: [lever] }, t, 1);
    expect(t.set).toBeCloseTo(0.75 - 1 / THROTTLE_SLIDES, 6);
    t = throttleOf(binds, { ...none, pads: [{ ...lever, axes: [-1] }] }, t, 1 / 60);
    expect(t.set).toBeCloseTo(0, 6);
    // (Moved slowly, each beat less than its rest trembles, it sets it all the same: the owner, 2026-12-15, "sometimes it doesn't register my virpil inputs".)
    for (let v = -1; v < 1; v += LEVER_MOVES / 2) t = throttleOf(binds, { ...none, pads: [{ ...lever, axes: [v] }] }, t, 1 / 60);
    expect(t.set).toBeGreaterThan(0.99);
    // (Trembling where it stands, it leaves what the keys made of it.)
    t = { ...t, set: 0.4 };
    for (let i = 0; i < 60; i++) t = throttleOf(binds, { ...none, pads: [{ ...lever, axes: [0.999 + (i % 2) * LEVER_MOVES * 0.4] }] }, t, 1 / 60);
    expect(t.set).toBeCloseTo(0.4, 6);
  });

  it('bound with next to no dead zone for a device of its own (the owner: "deadzone should be 1 by default"), more for a standard controller, whose sticks rest off their middle', () => {
    expect(deadOf({ kind: 'axis', device: 'VPC Stick', index: 0 })).toBe(0.01);
    expect(deadOf({ kind: 'axis', device: ANY, index: 0 })).toBe(0.08);
    expect(deadOf({ kind: 'mouse', axis: 'x' })).toBe(0.03);
    expect(readFileSync(new URL('../src/tuner/camera/ControlsPage.tsx', import.meta.url), 'utf8')).toContain('tune: tuning({ dead: deadOf(p) })');
  });

  it('a throttle\'s full range: its whole way ahead, its dead zone at its bottom; its reverse, none by default, turns it back in hover; in flight mode it sets the throttle where it stands (the owner: "Add a "Full range" option to the throttle binding")', () => {
    const full = tuning({ full: true, dead: 0.1 });
    expect(tuned(-1, full)).toBe(0);
    expect(tuned(-0.85, full)).toBe(0);
    expect(tuned(1, full)).toBe(1);
    expect(tuned(0, full)).toBeCloseTo((0.5 - 0.1) / 0.9, 9);
    expect(tuned(1, { ...full, invert: true })).toBe(0);
    expect(DEFAULT_BINDS.buttons.reverse).toEqual([]);
    expect(bindsFrom(JSON.parse(JSON.stringify({ axes: { throttle: [{ kind: 'axis', from: { kind: 'axis', device: ANY, index: 5 }, tune: full }] } }))).axes.throttle[0]).toEqual({ kind: 'axis', from: { kind: 'axis', device: ANY, index: 5 }, tune: full });
    const lever = { id: 'Xbox controller', standard: true, axes: [0, 0, 0, 0, 0, 0.5], buttons: [] };
    const binds = { ...DEFAULT_BINDS, axes: { ...DEFAULT_BINDS.axes, throttle: [{ kind: 'axis' as const, from: { kind: 'axis' as const, device: ANY, index: 5 }, tune: full }] } };
    const now = { keys: new Set<string>(), mouse: { x: 0, y: 0 }, pads: [lever] };
    const ahead = flightOf(binds, now, NO_RAMPS, 1 / 60).asks.throttle;
    expect(ahead).toBeCloseTo((0.75 - 0.1) / 0.9, 9);
    expect(flightOf(binds, now, NO_RAMPS, 1 / 60, true).asks.throttle).toBeCloseTo(-ahead, 9);
    expect(throttleOf(binds, now, THROTTLE_NONE, 1 / 60).set).toBeCloseTo(ahead, 9);
  });

  it('its headlight on T, as his flashlight on foot; power on U; its ramp on K; leaving a seat, Y held; looking round on Left Alt', () => {
    expect(DEFAULT_BINDS.buttons.lights).toContainEqual({ kind: 'key', code: 'KeyT' });
    // (The ramp from the cockpit: the owner, "Add a keybind to close the ramp (defaults K)".)
    expect(DEFAULT_BINDS.buttons.ramp).toEqual([{ kind: 'key', code: 'KeyK' }]);
    // (Hover and flight mode on X: the owner, "Default keybinds to Toggle between flight mode and hover mode should be X".)
    expect(DEFAULT_BINDS.buttons.mode).toContainEqual({ kind: 'key', code: 'KeyX' });
    // (Up from a seat, held: the owner, "to leave a seat, you have to press hold Y"; B on a controller.)
    expect(DEFAULT_BINDS.buttons.leave).toEqual([{ kind: 'key', code: 'KeyY' }, { kind: 'button', device: ANY, index: 1 }]);
    expect(LEAVE_HOLD).toBeGreaterThan(0.2);
    expect(DEFAULT_BINDS.buttons.look).toEqual([{ kind: 'key', code: 'AltLeft' }]);
    expect(bindsFrom({ buttons: { power: [] } }).buttons.lights).toEqual(DEFAULT_BINDS.buttons.lights);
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
    // (A device's first report tells its levers' places: none of them is taken as moved; once it is known, the one moved is.)
    const first = pad([0, -1, 1], [2], false, 'VPC Throttle (HID 3344:8194)');
    expect(movedAxis([before[0]!], [before[0]!, first])).toBeNull();
    const known = joined([before[0]!], [before[0]!, first]);
    expect(pressedButton(known, [before[0]!, first])).toBeNull();
    expect(movedAxis(known, [before[0]!, { ...first, axes: [0.7, -1, 1] }])).toEqual({ kind: 'axis', device: first.id, index: 0 });
    expect([first.id, 'VPC Stick MT-50CM2 (Vendor: 3344 Product: 0194)'].map(readDirectly)).toEqual([true, false]);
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

describe('a device read straight from what it sends (hid.ts; the owner: "support more than the standard 32 buttons")', () => {
  // (A throttle as it describes itself: two axes of 16 bits, 64 buttons, a hat of 4 bits and 4 bits of padding.)
  const collections = [
    {
      inputReports: [
        {
          reportId: 1,
          items: [
            { usages: [0x10030, 0x10031], reportSize: 16, reportCount: 2, logicalMinimum: 0, logicalMaximum: 65535 },
            { isRange: true, usageMinimum: 0x90001, usageMaximum: 0x90040, reportSize: 1, reportCount: 64, logicalMinimum: 0, logicalMaximum: 1 },
            { usages: [0x10039], reportSize: 4, reportCount: 1, logicalMinimum: 0, logicalMaximum: 7 },
            { isConstant: true, reportSize: 4, reportCount: 1 },
          ],
        },
      ],
    },
  ];

  it('all of its buttons by their own numbers, its axes over their range, its hat as four buttons after them', () => {
    const layout = layoutOf(collections);
    expect(layout).toMatchObject({ buttons: 64, axes: 2, hats: 1 });
    const bytes = new Uint8Array(4 + 8 + 1);
    new DataView(bytes.buffer).setUint16(0, 65535, true);
    new DataView(bytes.buffer).setUint16(2, 32768, true);
    // (Buttons 1, 33 and 64 held; the hat to the right, its third way of eight: 2.)
    bytes[4] = 1;
    bytes[8] = 1;
    bytes[11] = 0x80;
    bytes[12] = 2;
    const state = { axes: [0, 0], buttons: Array.from({ length: 68 }, () => ({ pressed: false, value: 0 })) };
    readReport(layout, state, 1, new DataView(bytes.buffer));
    expect(state.axes[0]).toBeCloseTo(1, 9);
    expect(state.axes[1]).toBeCloseTo(0, 4);
    expect(state.buttons.flatMap((b, i) => (b.pressed ? [i + 1] : []))).toEqual([1, 33, 64, 66]);
    // (At rest, out of its range: none of its four.)
    bytes[12] = 8;
    readReport(layout, state, 1, new DataView(bytes.buffer));
    expect(state.buttons.slice(64).every((b) => !b.pressed)).toBe(true);
    expect(bitsOf(new DataView(new Uint8Array([0xff]).buffer), 0, 4, true)).toBe(-1);
  });

  it('named apart from the browser’s own reading of it, which is set aside while it is read so', () => {
    expect(hidId({ productName: 'VPC Throttle CM3', vendorId: 0x3344, productId: 0x8194 })).toBe('VPC Throttle CM3 (HID 3344:8194)');
    expect(deviceName('VPC Throttle CM3 (HID 3344:8194)')).toBe('VPC Throttle CM3 (read directly)');
    expect(numbersOf('VPC Throttle CM3 (Vendor: 3344 Product: 8194)')).toBe('3344:8194');
    expect(numbersOf('3344-8194-VPC Throttle CM3')).toBe('3344:8194');
  });

  it('what was bound to the browser’s reading of it goes on once it is read directly; nothing new is bound to that', () => {
    const id = 'VPC Throttle CM3 (Vendor: 3344 Product: 8194)';
    const aside = (axes: number[], held: number[] = []) => ({ ...pad(axes, held, false, id), aside: true });
    const now = { keys: new Set<string>(), mouse: { x: 0, y: 0 }, pads: [aside([0.5], [4])] };
    expect(rawOf({ kind: 'axis', device: id, index: 0 }, now)).toBe(0.5);
    expect(pressOf({ kind: 'button', device: id, index: 4 }, now)).toBe(1);
    expect(movedAxis([aside([0])], [aside([1])])).toBeNull();
    expect(pressedButton([aside([0])], [aside([0], [4])])).toBeNull();
  });

  it('in the desktop app too, which shows the list of devices itself and keeps what was picked (the owner: "on the dev build .exe at least, the virpil\'s base buttons aren\'t recognized")', () => {
    const desktop = (f: string) => readFileSync(new URL(`../../desktop/${f}`, import.meta.url), 'utf8');
    expect(desktop('hid.js')).toContain("session.on('select-hid-device'");
    expect(desktop('hid.js')).toContain('session.setDevicePermissionHandler(');
    for (const f of ['dev.js', 'site.js']) expect(desktop(f)).toContain('devicesFor(');
    expect(JSON.parse(desktop('package.json')).build.files).toContain('hid.js');
  });
});
