// Today's controls read (camera/binds.ts, footControls.ts): 2400 beats of keys, a mouse as a stick, a standard controller, a lever and a stick of
// their own, all by a seeded chance; `bindsRead.jsonl`: each beat what flight is asked, the throttle's setting, the buttons held, what who walks is
// asked (the keys', each controller's, the strongest, as FootControls.read puts them together).
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { BUTTONS, DEFAULT_BINDS, NO_RAMPS, THROTTLE_NONE, flightOf, heldOf, recentred, stickMoved, throttleOf, tuning, type Binds, type Now, type PadNow } from '../../../../web/src/tuner/camera/binds.ts';
import { fromKeys } from '../../../../web/src/tuner/camera/footControls.ts';
import { fromPad, stillWalks, strongest } from '../../../../web/src/lib/character/controls.ts';
import type { Input } from '../../../../web/src/lib/character/moves.ts';
import type { Out } from './out.ts';

export const KEYS = ['KeyW', 'KeyS', 'KeyA', 'KeyD', 'Space', 'KeyC', 'KeyQ', 'KeyE', 'ShiftLeft', 'ShiftRight', 'KeyU', 'KeyX', 'KeyT', 'KeyK', 'KeyY'];
export function binds(out: Out): void {
  const put = out.lines('bindsRead');
  const d = DEFAULT_BINDS;
  const b: Binds = {
    ...d,
    axes: {
      ...d.axes,
      throttle: [...d.axes.throttle, { kind: 'axis', from: { kind: 'axis', device: 'Lever', index: 2 }, tune: tuning({ dead: 0.01, full: true }) }],
      yaw: [...d.axes.yaw, { kind: 'axis', from: { kind: 'axis', device: 'Stick', index: 0 }, tune: tuning({ dead: 0.05, curve: 0.4, satX: 0.8, satY: 0.9 }) }],
      roll: [...d.axes.roll, { kind: 'axis', from: { kind: 'axis', device: 'Stick', index: 1 }, tune: tuning({ dead: 0.01, curve: -0.5, invert: true }) }],
    },
  };
  const random = seededRandom(21, 4);
  const dt = 1 / 120;
  let keys = new Set<string>();
  let mouse = { x: 0, y: 0 };
  let pad = { axes: [0, 0, 0, 0], buttons: Array.from({ length: 16 }, () => ({ pressed: false, value: 0 })) };
  let [lever, stick] = [0, [0, 0]];
  let [ramps, throttle, walking, dash] = [NO_RAMPS, THROTTLE_NONE, false, false];
  let bumperWas = true;
  for (let beat = 0; beat < 2400; beat++) {
    if (beat % 30 === 0) keys = new Set(KEYS.filter(() => random() < 0.25));
    if (beat % 20 === 0) {
      pad = {
        axes: [0, 1, 2, 3].map(() => (random() < 0.3 ? 0 : random() * 2 - 1)),
        buttons: Array.from({ length: 16 }, (_, i) => {
          const pressed = random() < 0.1;
          return { pressed, value: i === 6 || i === 7 ? (pressed ? random() : 0) : pressed ? 1 : 0 };
        }),
      };
      stick = [random() * 2 - 1, random() * 2 - 1];
    }
    if (beat % 50 === 0) lever = random() * 2 - 1;
    mouse = recentred(stickMoved(mouse, random() * 40 - 20, random() * 40 - 20, b.mouse), dt, beat < 1600 ? b.recenter : 0);
    const pads: PadNow[] = [
      ...(beat > 300 ? [{ id: 'Pad', standard: true, axes: pad.axes, buttons: pad.buttons }] : []),
      { id: 'Lever', standard: false, axes: [0, 0, lever], buttons: [] },
      ...(beat < 2000 ? [{ id: 'Stick', standard: false, axes: stick, buttons: [] }] : []),
    ];
    const now: Now = { keys, mouse, pads };
    const flight = flightOf(b, now, ramps, dt, beat > 1200);
    ramps = flight.ramps;
    throttle = throttleOf(b, now, throttle, dt);
    // (As FootControls.read puts them together.)
    const standard = pads.filter((p) => p.standard).map((p) => ({ connected: true, mapping: 'standard', axes: p.axes, buttons: p.buttons }));
    if (beat % 240 === 0) walking = true;
    const bumper = standard.some((p) => p.buttons[4]?.pressed);
    if (bumper && !bumperWas) walking = !walking;
    bumperWas = bumper;
    const sticks = standard.map((p) => fromPad(p, beat % 400 < 300));
    const led = sticks.filter((i) => i.x !== 0 || i.z !== 0);
    dash = led.length > 0 && (dash || led.some((i) => i.pace === 'sprint'));
    const asked = strongest([fromKeys(keys, b.foot), ...sticks.map((i): Input => (dash ? { ...i, pace: 'sprint' } : i))]);
    walking = stillWalks(walking, asked);
    const foot = walking ? { ...asked, pace: 'walk' } : asked;
    put({ beat, asks: [flight.asks.throttle, flight.asks.strafe, flight.asks.lift, flight.asks.yaw, flight.asks.pitch, flight.asks.roll], set: throttle.set, held: BUTTONS.map((name) => heldOf(b.buttons[name], now)), foot: [foot.x, foot.z], pace: foot.pace, jump: foot.jump, crouch: foot.crouch, mouse: [mouse.x, mouse.y] });
  }
}
