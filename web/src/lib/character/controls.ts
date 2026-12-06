// What the player asks of the experimental character (docs/CHARACTER_PLAN.md): WASD by the keys' places (ZQSD on a French
// keyboard), Shift to run, Space to jump, C to crouch (not Ctrl: Ctrl+W closes the tab); or a controller if one is
// connected: the left stick (its tilt the speed) or the cross, the right trigger to run, A (Cross) to jump, B (Circle) to
// crouch. Not while typing. The readings are pure (tested); `Controls` listens to the page.
import { STILL, type Input } from './moves.ts';

const WAYS: Record<string, [number, number]> = { KeyW: [0, -1], KeyS: [0, 1], KeyA: [-1, 0], KeyD: [1, 0] };
const RUN_KEYS = ['ShiftLeft', 'ShiftRight'];
const JUMP_KEY = 'Space';
const CROUCH_KEY = 'KeyC';
/** The keys he listens to (`KeyboardEvent.code`: where the key is, whatever the keyboard's letters). */
export const isHis = (code: string) => Object.hasOwn(WAYS, code) || RUN_KEYS.includes(code) || code === JUMP_KEY || code === CROUCH_KEY;

/** A stick's rest is never quite its middle: nothing below this, all of it a little before its end. */
const DEAD = 0.18;
const FULL = 0.95;
/** A standard controller's buttons: A (Cross) and B (Circle), the right trigger, the cross (up, down, left, right). */
const A = 0;
const B = 1;
const TRIGGER = 7;
const CROSS: [number, number, number][] = [[12, 0, -1], [13, 0, 1], [14, -1, 0], [15, 1, 0]];

/** The keys held down, as a way to go: 1 long whichever way. */
export function fromKeys(down: ReadonlySet<string>): Input {
  let x = 0;
  let z = 0;
  for (const code of down) {
    x += WAYS[code]?.[0] ?? 0;
    z += WAYS[code]?.[1] ?? 0;
  }
  const n = Math.hypot(x, z) || 1;
  return { x: x / n, z: z / n, run: RUN_KEYS.some((k) => down.has(k)), jump: down.has(JUMP_KEY), crouch: down.has(CROUCH_KEY) };
}

export type Pad = { connected: boolean; mapping: string; axes: readonly number[]; buttons: readonly { pressed: boolean; value: number }[] };
/**
 * Whether it is a gamepad, its sticks and buttons where the browser's standard has them. A flight stick or a throttle is
 * not: theirs are anywhere, and some rest pressed (a trigger folded away, the owner's: he was always jumping).
 */
export const isGamepad = (pad: Pad | null): pad is Pad => !!pad && pad.connected && pad.mapping === 'standard';

/** A controller's left stick (or its cross), its right trigger, A and B. */
export function fromPad(pad: Pad): Input {
  const sx = pad.axes[0] ?? 0;
  const sz = pad.axes[1] ?? 0;
  const tilt = Math.hypot(sx, sz);
  const held = { run: (pad.buttons[TRIGGER]?.value ?? 0) > 0.3, jump: !!pad.buttons[A]?.pressed, crouch: !!pad.buttons[B]?.pressed };
  if (tilt > DEAD) {
    const k = Math.min(1, (tilt - DEAD) / (FULL - DEAD)) / tilt;
    return { x: sx * k, z: sz * k, ...held };
  }
  let x = 0;
  let z = 0;
  for (const [button, dx, dz] of CROSS) {
    if (!pad.buttons[button]?.pressed) continue;
    x += dx;
    z += dz;
  }
  const n = Math.hypot(x, z) || 1;
  return { x: x / n, z: z / n, ...held };
}

/** What the keyboard and the controllers ask together: the way the strongest asks, whatever any holds down. */
export function strongest(inputs: readonly Input[]): Input {
  let best = STILL;
  for (const i of inputs) if (Math.hypot(i.x, i.z) > Math.hypot(best.x, best.z)) best = i;
  const any = (k: 'run' | 'jump' | 'crouch') => inputs.some((i) => i[k]);
  return { x: best.x, z: best.z, run: any('run'), jump: any('jump'), crouch: any('crouch') };
}

/** Whether what has the keyboard takes letters: a text field, a list. */
export function takesLetters(el: { tagName?: string; type?: string; isContentEditable?: boolean } | null): boolean {
  if (!el) return false;
  if (el.isContentEditable) return true;
  const tag = el.tagName?.toUpperCase();
  if (tag === 'TEXTAREA' || tag === 'SELECT') return true;
  return tag === 'INPUT' && !['range', 'checkbox', 'radio', 'button', 'submit', 'reset', 'color', 'file', 'image'].includes(el.type ?? 'text');
}

/** Whether what has the keyboard is worked with Space: a button, a box to tick. */
export function takesSpace(el: { tagName?: string; type?: string } | null): boolean {
  const tag = el?.tagName?.toUpperCase();
  return tag === 'BUTTON' || tag === 'SUMMARY' || (tag === 'INPUT' && ['checkbox', 'radio', 'button', 'submit', 'reset', 'color', 'file', 'image'].includes(el!.type ?? ''));
}

/** The page's keyboard and controllers, read on each beat. */
export class Controls {
  private down = new Set<string>();

  constructor() {
    window.addEventListener('keydown', this.press);
    window.addEventListener('keyup', this.release);
    window.addEventListener('blur', this.letGo);
    window.addEventListener('click', this.clicked);
  }

  /** A button clicked with the mouse keeps the keyboard: Space would press it again instead of making him jump. (In a window of the page, it keeps it.) */
  private clicked = (e: MouseEvent) => {
    const el = document.activeElement;
    if (e.detail > 0 && el instanceof HTMLElement && takesSpace(el as HTMLInputElement) && !el.closest('[role="dialog"]')) el.blur();
  };

  private press = (e: KeyboardEvent) => {
    // (Ctrl, Alt or the Windows key with it: the browser's shortcuts. Repeated: a key held since before he was here,
    // as he comes out of a gate he was walked into.)
    const target = e.target as HTMLInputElement | null;
    if (!isHis(e.code) || e.ctrlKey || e.altKey || e.metaKey || takesLetters(target)) return;
    if (e.code === JUMP_KEY) {
      if (takesSpace(target)) return;
      // (It would scroll what can be.)
      e.preventDefault();
    }
    if (!e.repeat) this.down.add(e.code);
  };

  private release = (e: KeyboardEvent) => {
    this.down.delete(e.code);
  };

  /** The page left, its keys let go unseen. */
  private letGo = () => this.down.clear();

  read(): Input {
    // (A key still held as a text field takes the keyboard: let go.)
    if (this.down.size > 0 && takesLetters(document.activeElement as HTMLElement | null)) this.letGo();
    const pads = typeof navigator.getGamepads === 'function' ? navigator.getGamepads() : [];
    return strongest([fromKeys(this.down), ...[...pads].filter((p): p is Gamepad => isGamepad(p)).map(fromPad)]);
  }

  dispose() {
    window.removeEventListener('keydown', this.press);
    window.removeEventListener('keyup', this.release);
    window.removeEventListener('blur', this.letGo);
    window.removeEventListener('click', this.clicked);
  }
}
