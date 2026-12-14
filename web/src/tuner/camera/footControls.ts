// What the player asks of the character on foot in Play in 3D: its own copy of the 2D game's (lib/character/controls.ts), changed here alone (CLAUDE.md:
// "The 2D game is a separate game"; the owner, 2026-12-14: "separate anything from the 2D game into the 3D's own separate version"). What differs: its
// keys are the player's, bound on the Controls page (binds.ts `Binds.foot`, Sprint either Shift while it is a Shift); a controller as in the 2D game.
import { fromPad, isGamepad, stillWalks, strongest, takesLetters, takesSpace } from '../../lib/character/controls.ts';
import { type Input } from '../../lib/character/moves.ts';
import { USE_KEY } from '../../lib/character/useKey.ts';
import { DEFAULT_BINDS, type Binds } from './binds.ts';

type WalkKeys = Binds['foot'];
/** A standard controller's X (Square) and left bumper. */
const X = 2;
const BUMPER = 4;
const waysOf = (k: WalkKeys): Record<string, [number, number]> => ({ [k.forward]: [0, -1], [k.back]: [0, 1], [k.left]: [-1, 0], [k.right]: [1, 0] });
const sprintsOf = (k: WalkKeys) => (k.sprint === 'ShiftLeft' || k.sprint === 'ShiftRight' ? ['ShiftLeft', 'ShiftRight'] : [k.sprint]);
/** The keys he listens to. */
export const isHis = (code: string, k: WalkKeys) => Object.hasOwn(waysOf(k), code) || sprintsOf(k).includes(code) || code === k.jump || code === k.crouch;

/** The keys held down, as a way to go: 1 long whichever way. */
export function fromKeys(down: ReadonlySet<string>, k: WalkKeys): Input {
  const ways = waysOf(k);
  let x = 0;
  let z = 0;
  for (const code of down) {
    x += ways[code]?.[0] ?? 0;
    z += ways[code]?.[1] ?? 0;
  }
  const n = Math.hypot(x, z) || 1;
  return { x: x / n, z: z / n, pace: sprintsOf(k).some((s) => down.has(s)) ? 'sprint' : 'run', jump: down.has(k.jump), crouch: down.has(k.crouch) };
}

/** Told to walk, not run: kept from world to world, until the page is left. */
let walking = false;

/** The page's keyboard and controllers, read on each beat. */
export class FootControls {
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

  /** `useKey`: the key that uses what he stands at (the DHD); `keys`: his own, as the player bound them. */
  constructor(
    public useKey: string = USE_KEY,
    public keys: WalkKeys = DEFAULT_BINDS.foot,
  ) {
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
    if (e.code === this.keys.walk) {
      // (It would go to the browser's menu, and take the keyboard from him.)
      e.preventDefault();
      if (!e.repeat) this.alt = 'tap';
      return;
    }
    if (e.code === this.useKey && !e.repeat && !e.altKey) [this.use, this.useDown] = [true, true];
    if (!isHis(e.code, this.keys)) {
      if (this.alt) this.alt = 'held';
      return;
    }
    if (e.altKey && !this.alt) return;
    if (e.code === this.keys.jump && takesSpace(target)) return;
    // (Space would scroll what can be; D pressed before Alt is let go would go to the address bar.)
    if (e.code === this.keys.jump || this.alt) e.preventDefault();
    if (!e.repeat) this.down.add(e.code);
  };

  private release = (e: KeyboardEvent) => {
    this.down.delete(e.code);
    if (e.code === this.useKey) this.useDown = false;
    if (e.code !== this.keys.walk || !this.alt) return;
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
    const asked = strongest([fromKeys(this.down, this.keys), ...sticks.map((i): Input => (this.dash ? { ...i, pace: 'sprint' } : i))]);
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
