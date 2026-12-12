// What the player asks of the experimental character (docs/CHARACTER_PLAN.md): WASD by the keys' places (ZQSD on a French
// keyboard), running; Left Alt tapped to walk, and again to run; Shift held to sprint, which ends the walking (the owner's
// request, 2026-12-07); Space to jump, C to crouch (not Ctrl: Ctrl+W closes the tab); or a controller if one is
// connected: the left stick (its tilt the speed) or the cross, the left bumper to walk or run, the left stick pressed to sprint until it is let go (the owner's request, 2026-12-08),
// A (Cross) to jump, B (Circle) to crouch. F, or the key picked (useKey.ts), or X (Square) uses the DHD he stands at. Not while typing. The readings are pure (tested); `Controls` listens to the page.
import { STILL, type Input } from './moves.ts';
import { USE_KEY } from './useKey.ts';

const WAYS: Record<string, [number, number]> = { KeyW: [0, -1], KeyS: [0, 1], KeyA: [-1, 0], KeyD: [1, 0] };
const SPRINT_KEYS = ['ShiftLeft', 'ShiftRight'];
const WALK_KEY = 'AltLeft';
const JUMP_KEY = 'Space';
const CROUCH_KEY = 'KeyC';
/** The keys he listens to (`KeyboardEvent.code`: where the key is, whatever the keyboard's letters). */
export const isHis = (code: string) => Object.hasOwn(WAYS, code) || SPRINT_KEYS.includes(code) || code === JUMP_KEY || code === CROUCH_KEY;

/** A stick's rest is never quite its middle: nothing below this, all of it a little before its end. */
const DEAD = 0.18;
const FULL = 0.95;
/** A standard controller's buttons: A (Cross) and B (Circle), X (Square), the left bumper, the left stick pressed, the cross (up, down, left, right). */
const A = 0;
const B = 1;
const X = 2;
const BUMPER = 4;
const STICK = 10;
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
  return { x: x / n, z: z / n, pace: SPRINT_KEYS.some((k) => down.has(k)) ? 'sprint' : 'run', jump: down.has(JUMP_KEY), crouch: down.has(CROUCH_KEY) };
}

export type Pad = { connected: boolean; mapping: string; axes: readonly number[]; buttons: readonly { pressed: boolean; value: number }[] };
/**
 * Whether it is a gamepad, its sticks and buttons where the browser's standard has them. A flight stick or a throttle is
 * not: theirs are anywhere, and some rest pressed (a trigger folded away, the owner's: he was always jumping).
 */
export const isGamepad = (pad: Pad | null): pad is Pad => !!pad && pad.connected && pad.mapping === 'standard';

/** A controller's left stick (or its cross, unless `cross` is false: something else has it), A and B; it sprints while the stick is pressed. */
export function fromPad(pad: Pad, cross = true): Input {
  const sx = pad.axes[0] ?? 0;
  const sz = pad.axes[1] ?? 0;
  const tilt = Math.hypot(sx, sz);
  const held = { pace: pad.buttons[STICK]?.pressed ? 'sprint' : 'run', jump: !!pad.buttons[A]?.pressed, crouch: !!pad.buttons[B]?.pressed } as const;
  if (tilt > DEAD) {
    const k = Math.min(1, (tilt - DEAD) / (FULL - DEAD)) / tilt;
    return { x: sx * k, z: sz * k, ...held };
  }
  if (!cross) return { x: 0, z: 0, ...held };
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
  const any = (k: 'jump' | 'crouch') => inputs.some((i) => i[k]);
  return { x: best.x, z: best.z, pace: inputs.some((i) => i.pace === 'sprint') ? 'sprint' : 'run', jump: any('jump'), crouch: any('crouch') };
}

/** Whether he still walks, once told to: until he is asked to sprint somewhere (not crouched: he couldn't). */
export const stillWalks = (walking: boolean, asked: Input) => walking && !(asked.pace === 'sprint' && !asked.crouch && (asked.x !== 0 || asked.z !== 0));
/** Told to walk, not run: kept from world to world, until the page is left. */
let walking = false;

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
  /** Left Alt held: 'tap' until something else is pressed with it (a shortcut of the browser's). */
  private alt: 'tap' | 'held' | null = null;
  /** A left bumper held last time. (As he comes: let go first.) */
  private bumper = true;
  /** The left stick was pressed: he sprints until it is let go. */
  private dash = false;
  /** Its key pressed since he was last asked, down now; X held last time. */
  private use = false;
  private useDown = false;
  private x = true;

  /** `useKey`: the key that uses what he stands at (the DHD). */
  constructor(public useKey: string = USE_KEY) {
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
    // (Ctrl, the Windows key or another Alt with it: the browser's shortcuts. Repeated: a key held since before he was
    // here, as he comes out of a gate he was walked into.)
    const target = e.target as HTMLInputElement | null;
    // (Its key held since before a field was clicked, for the address book's search: not written in it.)
    if (e.code === this.useKey && e.repeat && this.useDown && takesLetters(target)) e.preventDefault();
    if (e.ctrlKey || e.metaKey || takesLetters(target)) return;
    if (e.code === WALK_KEY) {
      // (It would go to the browser's menu, and take the keyboard from him.)
      e.preventDefault();
      if (!e.repeat) this.alt = 'tap';
      return;
    }
    if (e.code === this.useKey && !e.repeat && !e.altKey) [this.use, this.useDown] = [true, true];
    if (!isHis(e.code)) {
      if (this.alt) this.alt = 'held';
      return;
    }
    if (e.altKey && !this.alt) return;
    if (e.code === JUMP_KEY && takesSpace(target)) return;
    // (Space would scroll what can be; D pressed before Alt is let go would go to the address bar.)
    if (e.code === JUMP_KEY || this.alt) e.preventDefault();
    if (!e.repeat) this.down.add(e.code);
  };

  private release = (e: KeyboardEvent) => {
    this.down.delete(e.code);
    if (e.code === this.useKey) this.useDown = false;
    if (e.code !== WALK_KEY || !this.alt) return;
    // (Let go, not pressed: Alt+Tab leaves the page first, and changes nothing.)
    e.preventDefault();
    if (this.alt === 'tap') walking = !walking;
    this.alt = null;
  };

  /** The page left, its keys let go unseen. */
  private letGo = () => {
    this.down.clear();
    this.alt = null;
    this.useDown = false;
  };

  /** Whether the player asked to use what he stands at, since last asked. */
  used(): boolean {
    return this.using().pressed;
  }

  /** The same, whether its key (or X) is down now, and whether it is X that is: a controller's. */
  using(): { pressed: boolean; down: boolean; pad: boolean } {
    const x = (typeof navigator.getGamepads === 'function' ? [...navigator.getGamepads()] : []).some((p) => isGamepad(p) && !!p.buttons[X]?.pressed);
    const pressed = this.use || (x && !this.x);
    this.x = x;
    this.use = false;
    return { pressed, down: this.useDown || x, pad: x };
  }

  /** `cross`: whether the controllers' cross moves him (the free camera takes it for its view: src/tuner/camera/hand.ts). */
  read(cross = true): Input {
    // (A key he goes by still held as a text field takes the keyboard: let go.)
    if ((this.down.size > 0 || this.alt) && takesLetters(document.activeElement as HTMLElement | null)) {
      this.down.clear();
      this.alt = null;
    }
    const pads = (typeof navigator.getGamepads === 'function' ? [...navigator.getGamepads()] : []).filter((p): p is Gamepad => isGamepad(p));
    const bumper = pads.some((p) => p.buttons[BUMPER]?.pressed);
    if (bumper && !this.bumper) walking = !walking;
    this.bumper = bumper;
    const sticks = pads.map((p) => fromPad(p, cross));
    const led = sticks.filter((i) => i.x !== 0 || i.z !== 0);
    this.dash = led.length > 0 && (this.dash || led.some((i) => i.pace === 'sprint'));
    const asked = strongest([fromKeys(this.down), ...sticks.map((i): Input => (this.dash ? { ...i, pace: 'sprint' } : i))]);
    walking = stillWalks(walking, asked);
    return walking ? { ...asked, pace: 'walk' } : asked;
  }

  dispose() {
    window.removeEventListener('keydown', this.press);
    window.removeEventListener('keyup', this.release);
    window.removeEventListener('blur', this.letGo);
    window.removeEventListener('click', this.clicked);
  }
}
