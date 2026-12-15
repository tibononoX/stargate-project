// Play in 3D's controls as the player binds them (docs/jumper-plan/10-flying.md, phase 1; the owner, 2026-12-14: "Make a dedicated keybinding section in
// the options ... a "Flight" category alongside a "On foot" one. Bindings should be editable, with controller axis selectable ... editable axis curves,
// invert setting, deadzone and saturation to fine tune everything (like DCS World has). Axis controls can be mapped on keys too, which will then gradually
// send 100% input over a short period of time"). On foot, a key each (by its place, `KeyboardEvent.code`, as the walker's: controls.ts); in flight, each
// way of going or turning bound to axes (a device's, or the mouse as a stick) and to pairs of keys or buttons, each axis tuned, the keys ramped; power to
// keys or buttons. A device is known by its name (a Virpil stick, a throttle), or '' for any controller laid out as the browser's standard (an Xbox
// controller), so that two never mix. Read each beat from what is held (`Now`). Pure.
import { keyName } from '../../lib/character/useKey.ts';
import { hidPads } from './hid.ts';

export type KeySource = { kind: 'key'; code: string };
export type ButtonSource = { kind: 'button'; device: string; index: number };
export type AxisSource = { kind: 'axis'; device: string; index: number };
export type MouseSource = { kind: 'mouse'; axis: 'x' | 'y' };
/** What is pressed: a key, or a device's button (a trigger's as far as it is pulled). */
export type Press = KeySource | ButtonSource;
/**
 * An axis as it is tuned, as DCS World's are: turned the other way; a dead zone round its middle (a share of its way to its end, nothing within it); its
 * saturation, how far along it (`satX`) it reaches the most it gives (`satY`, a share of all); its curve, 0 straight, over 0 soft round the middle and
 * steep at the ends, under 0 the other way (-1 to 1).
 */
/**
 * An axis's tuning, as DCS World's. `full`, a throttle's (the owner, 2026-12-14: "Add a "Full range" option to the throttle binding, when toggle on the full
 * range of the throttle is for forward flight only, and a new binding option to toggle between backward and forward is available"): its whole way one way,
 * 0 at one end, all at the other, its dead zone at that end; which way, its `reverse` binding's (`flightOf`).
 */
export type Tuning = { invert: boolean; dead: number; satX: number; satY: number; curve: number; full?: boolean };
/** An axis action's binding: an axis, tuned; or a pair of keys or buttons, one each way, ramped (`Binds.ramp`). */
export type AxisBind = { kind: 'axis'; from: AxisSource | MouseSource; tune: Tuning } | { kind: 'keys'; minus: Press | null; plus: Press | null };

/** On foot: what each key does (lib/character/controls.ts `WalkKeys`). */
export const FOOT = ['forward', 'back', 'left', 'right', 'sprint', 'walk', 'jump', 'crouch'] as const;
export type FootAction = (typeof FOOT)[number];
/** In flight: the ways it goes (forward, to its right, up) and turns (its nose to the right, up, its right wing down), each -1 to 1. */
export const AXES = ['throttle', 'strafe', 'lift', 'yaw', 'pitch', 'roll'] as const;
export type FlightAxis = (typeof AXES)[number];
export const BUTTONS = ['power', 'mode', 'reverse', 'lights', 'ramp', 'leave', 'look'] as const;
export type FlightButton = (typeof BUTTONS)[number];

export type Binds = {
  foot: Record<FootAction, string>;
  axes: Record<FlightAxis, AxisBind[]>;
  buttons: Record<FlightButton, Press[]>;
  /** How long a key held takes to give all of its axis, and to give it back once let go, s. */
  ramp: number;
  /** The mouse as a stick: how far it goes, px, from the middle to all of its way; how soon it comes back to the middle by itself as it rests, s (0: never). */
  mouse: number;
  recenter: number;
};

export const NAMES: Record<FootAction | FlightAxis | FlightButton, string> = {
  forward: 'Forward',
  back: 'Back',
  left: 'Left',
  right: 'Right',
  sprint: 'Sprint (held)',
  walk: 'Walk or run (tapped)',
  jump: 'Jump',
  crouch: 'Crouch',
  throttle: 'Forward / back',
  strafe: 'Left / right',
  lift: 'Up / down',
  yaw: 'Yaw (nose left / right)',
  pitch: 'Pitch (nose down / up)',
  roll: 'Roll (left / right)',
  power: 'Power on / off',
  mode: 'Hover / flight mode',
  reverse: 'Throttle reverse',
  lights: 'Headlight on / off',
  ramp: 'Ramp up / down',
  leave: 'Leave the seat (held)',
  look: 'Free view, and the nav (held; tapped, on or off)',
};
/** Each pair's two ways, as they are said. */
export const WAYS: Record<FlightAxis, [string, string]> = {
  throttle: ['Back', 'Forward'],
  strafe: ['Left', 'Right'],
  lift: ['Down', 'Up'],
  yaw: ['Left', 'Right'],
  pitch: ['Down', 'Up'],
  roll: ['Left', 'Right'],
};

/** Any controller laid out as the browser's standard (an Xbox controller): its sticks and buttons are where that has them. */
export const ANY = '';
/**
 * The dead zone an axis is bound with, a share of its way: a stick or a throttle of its own next to none (the owner, 2026-12-15: "deadzone should be 1 by
 * default"); a standard controller's sticks more (they rest off their middle, and are always bound), and the mouse's.
 */
export const DEAD = { device: 0.01, standard: 0.08, mouse: 0.03 } as const;
export const deadOf = (s: AxisSource | MouseSource): number => (s.kind === 'mouse' ? DEAD.mouse : s.device === ANY ? DEAD.standard : DEAD.device);
export const tuning = (t: Partial<Tuning> = {}): Tuning => ({ invert: false, dead: DEAD.standard, satX: 1, satY: 1, curve: 0, ...t });
const key = (code: string): KeySource => ({ kind: 'key', code });
const button = (index: number, device = ANY): ButtonSource => ({ kind: 'button', device, index });
const axis = (index: number, t: Partial<Tuning> = {}, device = ANY): AxisBind => ({ kind: 'axis', from: { kind: 'axis', device, index }, tune: tuning(t) });
const keys = (minus: Press, plus: Press): AxisBind => ({ kind: 'keys', minus, plus });

/**
 * As they are until the player changes them (the owner's, 2026-12-14: "Forward/Backward: W/S, Translate Left/Right: A/D, Translate Up/Down: Space/LCTRL,
 * Roll Left/Right: A/E, Yaw and pitch should follow the mouse ... Power on/off: U"; down on C, "let the player rebind it", Ctrl with W closing the tab;
 * A and E a French keyboard's, KeyQ and KeyE): an Xbox controller's left stick to go, its right stick to turn, its bumpers to roll, its triggers down and
 * up, Y to power. The mouse up lifts the nose, as in Star Citizen; the right stick too. Left Alt held or tapped, the mouse looks round, its stick in
 * its middle (lookRound.ts; the owner: "Holding LAlt should make you move the camera freely with the mouse (preventing you from yawing/pitching the jumper while held)").
 */
export const DEFAULT_BINDS: Binds = {
  foot: { forward: 'KeyW', back: 'KeyS', left: 'KeyA', right: 'KeyD', sprint: 'ShiftLeft', walk: 'AltLeft', jump: 'Space', crouch: 'KeyC' },
  axes: {
    throttle: [keys(key('KeyS'), key('KeyW')), axis(1, { invert: true })],
    strafe: [keys(key('KeyA'), key('KeyD')), axis(0)],
    lift: [keys(key('KeyC'), key('Space')), keys(button(6), button(7))],
    yaw: [{ kind: 'axis', from: { kind: 'mouse', axis: 'x' }, tune: tuning({ dead: DEAD.mouse }) }, axis(2)],
    pitch: [{ kind: 'axis', from: { kind: 'mouse', axis: 'y' }, tune: tuning({ dead: DEAD.mouse, invert: true }) }, axis(3, { invert: true })],
    roll: [keys(key('KeyQ'), key('KeyE')), keys(button(4), button(5))],
  },
  buttons: { power: [key('KeyU'), button(3)], mode: [key('KeyX'), button(10)], reverse: [], lights: [key('KeyT'), button(12)], ramp: [key('KeyK')], leave: [key('KeyY'), button(1)], look: [key('AltLeft')] },
  ramp: 0.3,
  mouse: 250,
  recenter: 1,
};

/** What a tuned axis gives where it is (-1 to 1; with its full range, 0 to 1). */
export function tuned(v: number, t: Tuning): number {
  const turned = Math.max(-1, Math.min(1, t.invert ? -v : v));
  const x = t.full ? (turned + 1) / 2 : turned;
  const a = Math.abs(x);
  const dead = Math.min(0.95, Math.max(0, t.dead));
  if (a <= dead) return 0;
  const along = Math.min(1, (a - dead) / (1 - dead) / Math.max(0.05, t.satX));
  const c = Math.max(-1, Math.min(1, t.curve));
  const power = c >= 0 ? 1 + 2 * c : 1 / (1 - 2 * c);
  return Math.sign(x) * Math.max(0, Math.min(1, t.satY)) * along ** power;
}

/**
 * A device as read: its name, whether it is laid out as the browser's standard, its axes and buttons. `aside`: the browser's reading of one read directly
 * too (hid.ts): what was bound to it goes on, nothing new is.
 */
export type PadNow = { id: string; standard: boolean; aside?: boolean; axes: readonly number[]; buttons: readonly { pressed: boolean; value: number }[] };
/** What is held this beat: the keys down, the mouse as a stick (each way -1 to 1), the devices. */
export type Now = { keys: ReadonlySet<string>; mouse: { x: number; y: number }; pads: readonly PadNow[] };

const padsOf = (now: Pick<Now, 'pads'>, device: string) => now.pads.filter((p) => (device === ANY ? p.standard : p.id === device));
/** How far something pressed is (0 to 1): a key down, a button as far as it is pulled (on any device it may be). */
export function pressOf(p: Press | null, now: Now): number {
  if (!p) return 0;
  if (p.kind === 'key') return now.keys.has(p.code) ? 1 : 0;
  return padsOf(now, p.device).reduce((most, pad) => Math.max(most, pad.buttons[p.index]?.value ?? (pad.buttons[p.index]?.pressed ? 1 : 0)), 0);
}
/** Where an axis is (-1 to 1), as it comes: the furthest from its middle of those it may be. */
export function rawOf(s: AxisSource | MouseSource, now: Now): number {
  if (s.kind === 'mouse') return now.mouse[s.axis];
  return padsOf(now, s.device).reduce((far, pad) => {
    const v = pad.axes[s.index] ?? 0;
    return Math.abs(v) > Math.abs(far) ? v : far;
  }, 0);
}
/** Whether a button action is held: any of its keys or buttons, more than half pressed. */
export const heldOf = (presses: readonly Press[], now: Now) => presses.some((p) => pressOf(p, now) > 0.5);

/** The keys' and buttons' share of each axis, on its way to what they ask (`ramp`: how long all of it takes). */
export type Ramps = Record<FlightAxis, number>;
export const NO_RAMPS: Ramps = { throttle: 0, strafe: 0, lift: 0, yaw: 0, pitch: 0, roll: 0 };
/** `now` on its way to `to`, `dt` s on, all of the way in `time` s. */
export const ramped = (now: number, to: number, dt: number, time: number) => (time <= 0 ? to : now + Math.max(-dt / time, Math.min(dt / time, to - now)));

/**
 * What each axis of flight asks this beat (-1 to 1): the strongest of its axes, tuned, and of its keys and buttons together, ramped; their ramps, on.
 */
export function flightOf(b: Binds, now: Now, ramps: Ramps, dt: number, reversed = false): { asks: Record<FlightAxis, number>; ramps: Ramps } {
  const asks = { ...NO_RAMPS };
  const next = { ...NO_RAMPS };
  for (const a of AXES) {
    let pressed = 0;
    let strongest = 0;
    for (const bind of b.axes[a]) {
      if (bind.kind === 'keys') pressed += pressOf(bind.plus, now) - pressOf(bind.minus, now);
      else {
        // (A throttle's whole way one way: ahead, or back once reversed.)
        const v = tuned(rawOf(bind.from, now), bind.tune) * (bind.tune.full && reversed ? -1 : 1);
        if (Math.abs(v) > Math.abs(strongest)) strongest = v;
      }
    }
    next[a] = ramped(ramps[a], Math.max(-1, Math.min(1, pressed)), dt, b.ramp);
    asks[a] = Math.abs(next[a]) > Math.abs(strongest) ? next[a] : strongest;
  }
  return { asks, ramps: next };
}

/** The mouse as a stick, moved so far (px): its point inside its circle, staying where it is left (no spring). */
export function stickMoved(at: { x: number; y: number }, dx: number, dy: number, radius: number): { x: number; y: number } {
  const [x, y] = [at.x + dx / Math.max(1, radius), at.y + dy / Math.max(1, radius)];
  const far = Math.hypot(x, y);
  return far > 1 ? { x: x / far, y: y / far } : { x, y };
}

/**
 * In flight mode, the throttle a setting (0 to 1: its least speed to its most) kept where it is left (the owner, 2026-12-14: "when in flight mode,
 * Forward/Backward speed control becomes a slider for M+K (holding W will make the slider go up until released etc) Joysticks should follow their axis"):
 * its keys and buttons, and sticks that spring back (a standard controller's, the mouse), move it while held, all of its way in `THROTTLE_SLIDES` s; a
 * device's own axis (a throttle's lever) sets it where the lever stands, as soon as it moves (`levers`: where each
 * stood as it last set it, so that one moved slowly, less a beat than LEVER_MOVES, sets it too).
 */
export const THROTTLE_SLIDES = 3;
/** A lever sets the throttle once so far from where it last did: its rest trembles. */
export const LEVER_MOVES = 0.004;
export type Throttle = { set: number; levers: Readonly<Record<string, number>> };
export const THROTTLE_NONE: Throttle = { set: 0, levers: {} };
export function throttleOf(b: Binds, now: Now, t: Throttle, dt: number): Throttle {
  let pushed = 0;
  let set = t.set;
  const levers: Record<string, number> = {};
  for (const bind of b.axes.throttle) {
    if (bind.kind === 'keys') {
      pushed += pressOf(bind.plus, now) - pressOf(bind.minus, now);
      continue;
    }
    const v = tuned(rawOf(bind.from, now), bind.tune);
    const from = bind.from;
    // (Its whole way one way, or a device's own lever: where it stands sets it.)
    if (from.kind === 'axis' && padsOf(now, from.device).length > 0 && (bind.tune.full || (from.device !== ANY && padsOf(now, from.device).some((p) => !p.standard)))) {
      const id = `${from.device}#${from.index}`;
      const was = t.levers[id];
      const moves = was === undefined || Math.abs(v - was) > LEVER_MOVES;
      levers[id] = moves ? v : was;
      // (Where it stands, as soon as it moves: the keys may change the setting meanwhile.)
      if (moves) set = bind.tune.full ? v : (v + 1) / 2;
    } else if (Math.abs(v) > Math.abs(pushed)) pushed = v;
  }
  set += (Math.max(-1, Math.min(1, pushed)) * dt) / THROTTLE_SLIDES;
  return { set: Math.min(1, Math.max(0, set)), levers };
}

/** How long the key or button to leave a seat is held before one stands up, s (the owner, 2026-12-14: "to leave a seat, you have to press hold Y"). */
export const LEAVE_HOLD = 0.5;

/** The mouse as a stick come back towards the middle by itself, `dt` s on (`time`: as soon as it comes most of the way, s; 0: it stays). */
export function recentred(at: { x: number; y: number }, dt: number, time: number): { x: number; y: number } {
  if (time <= 0) return at;
  const k = Math.exp((-dt * 3) / time);
  return { x: at.x * k, y: at.y * k };
}

/** An axis moved well off where it was (by half its way at least), the one moved most: a device's, as it is bound; none of a device not seen before (`joined`). */
export function movedAxis(before: readonly PadNow[], now: readonly PadNow[]): AxisSource | null {
  let best: { source: AxisSource; by: number } | null = null;
  now.forEach((pad) => {
    if (pad.aside) return;
    const was = before.find((p) => p.id === pad.id) ;
    if (!was) return;
    pad.axes.forEach((v, i) => {
      const by = Math.abs(v - (was.axes[i] ?? 0));
      if (by >= 0.5 && (!best || by > best.by)) best = { source: { kind: 'axis', device: pad.standard ? ANY : pad.id, index: i }, by };
    });
  });
  return (best as { source: AxisSource } | null)?.source ?? null;
}
/**
 * The devices not seen before, as they come, with those that were: a lever's place or a switch left on, told by its device's first report, is no move of the
 * player's, and was bound in place of the one moved.
 */
export const joined = (before: readonly PadNow[], now: readonly PadNow[]): PadNow[] => [...before, ...now.filter((p) => !before.some((b) => b.id === p.id))];
/** A button pressed since: a device's, as it is bound. */
export function pressedButton(before: readonly PadNow[], now: readonly PadNow[]): ButtonSource | null {
  for (const pad of now) {
    if (pad.aside) continue;
    const was = before.find((p) => p.id === pad.id);
    const i = pad.buttons.findIndex((b, k) => (b.pressed || b.value > 0.5) && !(was?.buttons[k]?.pressed || (was?.buttons[k]?.value ?? 0) > 0.5));
    if (i >= 0) return { kind: 'button', device: pad.standard ? ANY : pad.id, index: i };
  }
  return null;
}

/** A device as it is called: its name without the browser's numbers; any standard controller, "Controller". */
export const deviceName = (id: string) => (id === ANY ? 'Controller' : id.replace(/\s*\((STANDARD GAMEPAD\s*)?Vendor:.*$/i, '').replace(/^[0-9a-f]{4}-[0-9a-f]{4}-/i, '').replace(/\s*\(HID [0-9a-f]{4}:[0-9a-f]{4}\)$/i, ' (read directly)').trim() || id);
const STANDARD_BUTTONS = ['A', 'B', 'X', 'Y', 'LB', 'RB', 'LT', 'RT', 'View', 'Menu', 'Left stick pressed', 'Right stick pressed', 'Cross up', 'Cross down', 'Cross left', 'Cross right'];
const STANDARD_AXES = ['Left stick across', 'Left stick up and down', 'Right stick across', 'Right stick up and down'];
/** What a key is called: the browser's name for what is written on it, those with none by their place. */
const SAID: Record<string, string> = { ShiftLeft: 'Left Shift', ShiftRight: 'Right Shift', ControlLeft: 'Left Ctrl', ControlRight: 'Right Ctrl', AltLeft: 'Left Alt', AltRight: 'Right Alt', Space: 'Space', Tab: 'Tab', CapsLock: 'Caps Lock', Enter: 'Enter', Backspace: 'Backspace' };
export const codeName = (code: string) => SAID[code] ?? (/^(Arrow|Numpad|F\d)/.test(code) ? code.replace(/^Arrow/, 'Arrow ').replace(/^Numpad/, 'Pad ') : keyName(code));
/** What a source is called. */
export function sourceName(s: KeySource | ButtonSource | AxisSource | MouseSource | null): string {
  if (!s) return '—';
  if (s.kind === 'key') return codeName(s.code);
  if (s.kind === 'mouse') return s.axis === 'x' ? 'Mouse across' : 'Mouse up and down';
  if (s.device === ANY) return s.kind === 'button' ? (STANDARD_BUTTONS[s.index] ?? `Button ${s.index + 1}`) : (STANDARD_AXES[s.index] ?? `Axis ${s.index + 1}`);
  return `${deviceName(s.device)}: ${s.kind === 'button' ? 'button' : 'axis'} ${s.index + 1}`;
}
export const bindName = (b: AxisBind) => (b.kind === 'axis' ? sourceName(b.from) : `${sourceName(b.minus)} / ${sourceName(b.plus)}`);

/** The keys of a part in use, but by the action given (none: all of them): where a key picked is already. */
export function keysIn(b: Binds, part: 'foot' | 'flight', but?: string): Map<string, string> {
  const out = new Map<string, string>();
  if (part === 'foot') {
    for (const a of FOOT) if (a !== but) out.set(b.foot[a], a);
    return out;
  }
  for (const a of AXES) if (a !== but) for (const bind of b.axes[a]) if (bind.kind === 'keys') for (const p of [bind.minus, bind.plus]) if (p?.kind === 'key') out.set(p.code, a);
  for (const a of BUTTONS) if (a !== but) for (const p of b.buttons[a]) if (p.kind === 'key') out.set(p.code, a);
  return out;
}
/** The binds with a key taken from every other action of its part that had it. */
export function freed(b: Binds, part: 'foot' | 'flight', code: string, but: string): Binds {
  if (part === 'foot') return b;
  const keep = (p: Press | null) => (p?.kind === 'key' && p.code === code ? null : p);
  const axes = Object.fromEntries(AXES.map((a) => [a, a === but ? b.axes[a] : b.axes[a].map((bind) => (bind.kind === 'keys' ? { ...bind, minus: keep(bind.minus), plus: keep(bind.plus) } : bind)).filter((bind) => bind.kind === 'axis' || bind.minus || bind.plus)])) as Binds['axes'];
  const buttons = Object.fromEntries(BUTTONS.map((a) => [a, a === but ? b.buttons[a] : b.buttons[a].filter((p) => !(p.kind === 'key' && p.code === code))])) as Binds['buttons'];
  return { ...b, axes, buttons };
}

const isRecord = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v);
const num = (v: unknown, lo: number, hi: number, or: number) => (typeof v === 'number' && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : or);
const pressFrom = (v: unknown): Press | null => {
  if (!isRecord(v)) return null;
  if (v.kind === 'key' && typeof v.code === 'string' && v.code.length < 40) return key(v.code);
  if (v.kind === 'button' && typeof v.device === 'string' && Number.isInteger(v.index) && (v.index as number) >= 0 && (v.index as number) < 256) return button(v.index as number, v.device.slice(0, 200));
  return null;
};
const tuningFrom = (v: unknown): Tuning => {
  const t = isRecord(v) ? v : {};
  const d = tuning();
  return { invert: t.invert === true, dead: num(t.dead, 0, 0.95, d.dead), satX: num(t.satX, 0.05, 1, d.satX), satY: num(t.satY, 0, 1, d.satY), curve: num(t.curve, -1, 1, d.curve), ...(t.full === true ? { full: true } : {}) };
};
const bindFrom = (v: unknown): AxisBind | null => {
  if (!isRecord(v)) return null;
  if (v.kind === 'keys') {
    const [minus, plus] = [pressFrom(v.minus), pressFrom(v.plus)];
    return minus || plus ? { kind: 'keys', minus, plus } : null;
  }
  if (v.kind !== 'axis' || !isRecord(v.from)) return null;
  const f = v.from;
  if (f.kind === 'mouse' && (f.axis === 'x' || f.axis === 'y')) return { kind: 'axis', from: { kind: 'mouse', axis: f.axis }, tune: tuningFrom(v.tune) };
  if (f.kind === 'axis' && typeof f.device === 'string' && Number.isInteger(f.index) && (f.index as number) >= 0 && (f.index as number) < 64) return { kind: 'axis', from: { kind: 'axis', device: f.device.slice(0, 200), index: f.index as number }, tune: tuningFrom(v.tune) };
  return null;
};
/** The binds as they were kept (anything that can't be read: as they are by default, part by part). */
export function bindsFrom(kept: unknown): Binds {
  const d = DEFAULT_BINDS;
  if (!isRecord(kept)) return d;
  const foot = isRecord(kept.foot) ? kept.foot : {};
  const axes = isRecord(kept.axes) ? kept.axes : {};
  const buttons = isRecord(kept.buttons) ? kept.buttons : {};
  return {
    foot: Object.fromEntries(FOOT.map((a) => [a, typeof foot[a] === 'string' && (foot[a] as string).length < 40 ? foot[a] : d.foot[a]])) as Binds['foot'],
    axes: Object.fromEntries(AXES.map((a) => [a, Array.isArray(axes[a]) ? (axes[a] as unknown[]).map(bindFrom).filter((b): b is AxisBind => !!b).slice(0, 8) : d.axes[a]])) as Binds['axes'],
    buttons: Object.fromEntries(BUTTONS.map((a) => [a, Array.isArray(buttons[a]) ? (buttons[a] as unknown[]).map(pressFrom).filter((p): p is Press => !!p).slice(0, 8) : d.buttons[a]])) as Binds['buttons'],
    ramp: num(kept.ramp, 0, 2, d.ramp),
    mouse: num(kept.mouse, 50, 1000, d.mouse),
    recenter: num(kept.recenter, 0, 5, d.recenter),
  };
}

/** A gamepad's maker's and product's numbers, as the browser writes them in its name (Chrome's "Vendor: 3344 Product: 0194", Firefox's "3344-0194-"). */
export const numbersOf = (id: string) => {
  const m = /Vendor:\s*([0-9a-f]{4})\s*Product:\s*([0-9a-f]{4})/i.exec(id) ?? /^([0-9a-f]{4})-([0-9a-f]{4})-/i.exec(id);
  return m ? `${m[1]!.toLowerCase()}:${m[2]!.toLowerCase()}` : '';
};
/**
 * The devices connected now, as read: the browser's gamepads (a controller, a stick, a throttle), and those read straight from what they send (hid.ts:
 * all of their buttons), the browser's own reading of these set aside (PadNow `aside`).
 */
export function padsNow(): PadNow[] {
  const all = typeof navigator !== 'undefined' && typeof navigator.getGamepads === 'function' ? [...navigator.getGamepads()] : [];
  const direct = hidPads();
  const pads: PadNow[] = all.filter((p): p is Gamepad => !!p && p.connected).map((p) => ({ id: p.id, standard: p.mapping === 'standard', axes: [...p.axes], buttons: p.buttons.map((b) => ({ pressed: b.pressed, value: b.value })) }));
  return [...pads.map((p) => (!p.standard && direct.numbers.includes(numbersOf(p.id)) ? { ...p, aside: true } : p)), ...direct.pads];
}
