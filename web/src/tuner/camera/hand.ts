// The trial's camera by hand (rig.ts). Looking round: the mouse once the view is clicked (Esc gives it back, and opens the pause menu: pause.ts), a drag, a finger, the arrows or the right stick.
// V or the View button (Select): the next way of seeing; the map open, View (Back) shuts it. M or Menu (Start): the map. The middle button or the right stick held: looking back. H, or the key
// picked (lib/character/useKey.ts), or the right bumper: the address book. T, or the key picked, or the left trigger on foot: the flashlight.
// G or Y (Triangle): flying, the wheel its speed (walking, the character's), Enter puts the character where it is. Flying (flight.ts): the triggers its
// speed too, the cross up and down (+ and −) its view narrower and wider, across (Q and E) its roll, the right stick pressed (R) back to level; J (X,
// the use button, CameraTrial.tsx) in and out of Supercruise (space.ts). Not while typing.
import { isGamepad, takesLetters, type Pad } from '../../lib/character/controls.ts';
import { BOOK_KEY, TORCH_KEY } from '../../lib/character/useKey.ts';
import { VIEWS, type Ask, type RigSettings, type View } from './rig.ts';

/** Flying: the view narrower, wider; rolling left, right; back to level. */
const NARROWER = ['Equal', 'NumpadAdd'];
const WIDER = ['Minus', 'NumpadSubtract'];
const ROLLS = ['KeyQ', 'KeyE'];
const LEVEL = 'KeyR';
/** Flying: in and out of Supercruise (Elite Dangerous's own key). */
const CRUISE = 'KeyJ';
/** A standard controller's cross (up, down, left, right) and triggers (left, right). */
const CROSS = [12, 13, 14, 15] as const;
const TRIGGERS = [6, 7] as const;
/** A standard controller's: the right stick, across and up, and its press; View, Menu, Y, the right bumper. */
const ACROSS = 2;
const UP = 3;
const PRESS = 11;
const SELECT = 8;
const START = 9;
const Y = 3;
const BUMPER = 5;

/** Which way a controller asks, 1 up (or left) to -1, by its curve; nothing within `dead` of the stick's middle: its rest is never quite there. */
export function padAsks(pad: Pad, axis = UP, curve = 1.6, dead = 0.18): number {
  const v = -(pad.axes[axis] ?? 0);
  return Math.abs(v) <= dead ? 0 : Math.sign(v) * Math.min(1, (Math.abs(v) - dead) / (0.95 - dead)) ** curve;
}

export class CameraHand {
  private down = new Set<string>();
  /** Left clicks made while the view holds the mouse, since last read: what the middle of the view is on pressed (the jumper's nav looked at, CameraTrial.tsx). */
  private clicks = 0;
  private held = new Set<number>([SELECT, START, Y, BUMPER, TRIGGERS[0]]);
  private view: View;
  /** The map open (M, Start); shut by View (Back), and from the page too (CameraTrial.tsx: Esc, its hint in the map's corner). */
  map = false;
  /**
   * Whether the player last used a controller (a button pressed, a stick moved well off its rest), or a key, a click or the wheel: the hints show its
   * buttons (MapScreen.tsx: how to shut the map).
   */
  pad = false;
  private free = false;
  private here = false;
  private back = false;
  private level = false;
  private book = false;
  private torch = false;
  private cruise = false;
  private turns = 0;
  private drag = { x: 0, y: 0 };
  private el: HTMLElement;
  /** Nothing taken from the player while it is set: the view is still being prepared (CameraTrial.tsx, the owner's request, 2026-12-11). */
  locked = false;
  /** The mouse is a cursor now (cursor.ts): nothing of it turns the view, nor takes the mouse back. */
  points = false;
  /** The key that opens the address book, and shuts it. */
  bookKey = BOOK_KEY;
  /** The key that turns the flashlight on and off. */
  torchKey = TORCH_KEY;
  /** The keys that walk, as the player bound them (binds.ts). */
  walks: readonly string[] = ['KeyW', 'KeyA', 'KeyS', 'KeyD'];
  /**
   * Flying the puddle jumper (jumperFly.ts): the mouse is its stick, each move handed to `stick` (px), the view's own turning none of it; the free camera
   * not taken up.
   */
  stick: ((dx: number, dy: number) => void) | null = null;

  constructor(el: HTMLElement, view: View = 'middle') {
    this.el = el;
    this.view = view;
    el.addEventListener('pointerdown', this.hold);
    el.addEventListener('mousedown', this.pressed);
    window.addEventListener('mouseup', this.let);
    el.addEventListener('contextmenu', this.noMenu);
    el.addEventListener('pointermove', this.slide);
    el.addEventListener('wheel', this.wheel, { passive: false });
    window.addEventListener('pointerup', this.up);
    window.addEventListener('keydown', this.press);
    window.addEventListener('keyup', this.release);
    window.addEventListener('blur', this.letGo);
  }

  /** Seen so from now on (seated in the puddle jumper: through his eyes; up again, as it was). */
  see(view: View) {
    this.view = view;
  }
  /** Flying, as it opens. */
  fly() {
    this.free = true;
  }

  /** The views the view key goes through here, if not all (in the jumper's pilots' seats, from his eyes and from outside it: CameraTrial.tsx). */
  only: readonly View[] | null = null;
  private next = () => {
    const views = this.only ?? VIEWS;
    this.view = views[(views.indexOf(this.view) + 1) % views.length]!;
  };
  private press = (e: KeyboardEvent) => {
    // (A key, a click anywhere or the wheel on the view: the keyboard and the mouse are what is used, `pad`.)
    this.pad = false;
    if (this.locked) return;
    if (e.ctrlKey || e.metaKey || e.altKey || takesLetters(e.target as HTMLInputElement | null)) return;
    // (A slider keeps its arrows.)
    if (e.code.startsWith('Arrow') && !(e.target instanceof HTMLInputElement)) {
      e.preventDefault();
      this.down.add(e.code);
    }
    if (e.repeat) return;
    if (this.walks.includes(e.code) || NARROWER.includes(e.code) || WIDER.includes(e.code) || ROLLS.includes(e.code)) this.down.add(e.code);
    if (e.code === LEVEL) this.level = true;
    if (e.code === 'KeyV') this.next();
    if (e.code === 'KeyM') this.map = !this.map;
    if (e.code === 'KeyG' && !this.stick) this.free = !this.free;
    if (e.code === this.bookKey) this.book = true;
    if (e.code === this.torchKey) this.torch = true;
    if (e.code === 'Enter' && this.free) this.here = true;
    if (e.code === CRUISE && this.free) this.cruise = true;
  };
  private release = (e: KeyboardEvent) => void this.down.delete(e.code);
  /** The right button held, the view holding the mouse: zoomed in, in free view from the jumper (lookRound.ts; the owner, 2026-12-15). */
  right = false;
  private pressed = (e: MouseEvent) => {
    if (e.button === 2 && document.pointerLockElement === this.el) this.right = true;
  };
  private let = (e: MouseEvent) => {
    if (e.button === 2) this.right = false;
  };
  private noMenu = (e: Event) => e.preventDefault();
  private letGo = () => {
    this.down.clear();
    this.right = false;
    this.back = false;
  };
  private hold = (e: PointerEvent) => {
    if (this.locked || this.points) return;
    if (e.button === 1) {
      e.preventDefault();
      this.back = true;
      return;
    }
    if (e.button === 0 && document.pointerLockElement === this.el) this.clicks++;
    if (e.pointerType !== 'mouse') this.el.setPointerCapture(e.pointerId);
    // (Refused, or just given back with Esc: dragging still works.)
    else if (document.pointerLockElement !== this.el) void Promise.resolve(this.el.requestPointerLock()).catch(() => undefined);
  };
  private up = (e: PointerEvent) => {
    this.pad = false;
    if (e.button === 1) this.back = false;
  };
  private slide = (e: PointerEvent) => {
    if (this.locked || this.points) return;
    if (document.pointerLockElement !== this.el && !(e.buttons & 1)) return;
    if (this.stick) return this.stick(e.movementX, e.movementY);
    this.drag.x += e.movementX;
    this.drag.y += e.movementY;
  };
  private wheel = (e: WheelEvent) => {
    this.pad = false;
    e.preventDefault();
    // (With the mouse out to press with, still counted: for what is under it, the jumper's nav and its dimmers; CameraTrial.tsx gives it nothing else.)
    if (this.locked) return;
    this.turns += Math.sign(e.deltaY);
  };

  /**
   * What is asked since last time; `keys`: whether one walks with the keyboard; `book`: the address book opened, or shut; `torch`: the flashlight turned on,
   * or off (on foot, the left trigger: flying, it is the speed's). Flying: `zoom` the view
   * narrower (1) or wider (−1), `roll` to its right (1) or left, `level` back to level, `faster` (1) or slower (−1): the triggers.
   */
  read(s: RigSettings): Ask & { free: boolean; here: boolean; wheel: number; back: boolean; keys: boolean; book: boolean; torch: boolean; zoom: number; roll: number; level: boolean; faster: number; cruise: boolean; clicked: boolean } {
    // (Locked: nothing asked, nothing kept for later; the controllers' buttons left as they were, none taken as pressed when it is let go.)
    if (this.locked) {
      [this.turns, this.here, this.level, this.book, this.torch, this.cruise, this.drag, this.clicks] = [0, false, false, false, false, false, { x: 0, y: 0 }, 0];
      return { keys: false, free: this.free, here: false, wheel: 0, clicked: false, back: false, view: this.view, map: this.map, drag: { x: 0, y: 0 }, way: 0, turn: 0, book: false, torch: false, zoom: 0, roll: 0, level: false, faster: 0, cruise: false };
    }
    const pads = (typeof navigator.getGamepads === 'function' ? [...navigator.getGamepads()] : []).filter((p): p is Gamepad => isGamepad(p));
    const on = (button: number) => pads.some((p) => !!p.buttons[button]?.pressed);
    const pressed = (button: number) => {
      const [was, is] = [this.held.has(button), on(button)];
      if (is) this.held.add(button);
      else this.held.delete(button);
      return is && !was;
    };
    if (pads.some((p) => p.buttons.some((b) => b.pressed) || p.axes.some((a) => Math.abs(a) > 0.5))) this.pad = true;
    // (View, the controller's Back: the map open, shut; else the next way of seeing.)
    if (pressed(SELECT)) {
      if (this.map) this.map = false;
      else this.next();
    }
    if (pressed(START)) this.map = !this.map;
    if (pressed(Y) && !this.stick) this.free = !this.free;
    const book = pressed(BUMPER) || this.book;
    this.book = false;
    // (The trigger read flying too, so that it is not taken as pressed on landing with it held.)
    const trigger0 = pressed(TRIGGERS[0]);
    const torch = (trigger0 && !this.free) || this.torch;
    this.torch = false;
    const level = this.level || (this.free && pressed(PRESS));
    this.level = false;
    const cruise = this.cruise;
    this.cruise = false;
    const crossed = (button: number) => (on(button) ? 1 : 0);
    const trigger = (button: number) => pads.reduce((most, p) => Math.max(most, p.buttons[button]?.value ?? 0), 0);
    const { turns, here, drag } = this;
    const clicked = this.clicks > 0;
    this.clicks = 0;
    this.turns = 0;
    this.here = false;
    this.drag = { x: 0, y: 0 };
    if (here) this.free = false;
    const key = (code: string) => (this.down.has(code) ? 1 : 0);
    const stick = (axis: number, curve: number) => pads.map((p) => padAsks(p, axis, curve, s.dead / 100)).reduce((a, b) => (Math.abs(b) > Math.abs(a) ? b : a), 0);
    const any = (codes: readonly string[]) => (codes.some((c) => this.down.has(c)) ? 1 : 0);
    return {
      keys: this.walks.some((k) => this.down.has(k)),
      book,
      torch,
      free: this.free,
      here,
      wheel: turns,
      clicked,
      back: this.back || (!this.free && on(PRESS)),
      view: this.view,
      map: this.map,
      drag,
      way: key('ArrowUp') - key('ArrowDown') || stick(UP, s.curveY),
      turn: key('ArrowLeft') - key('ArrowRight') || stick(ACROSS, s.curveX),
      zoom: any(NARROWER) - any(WIDER) || crossed(CROSS[0]) - crossed(CROSS[1]),
      roll: key(ROLLS[1]!) - key(ROLLS[0]!) || crossed(CROSS[3]) - crossed(CROSS[2]),
      level,
      faster: trigger(TRIGGERS[1]) - trigger(TRIGGERS[0]),
      cruise,
    };
  }

  dispose() {
    if (document.pointerLockElement === this.el) document.exitPointerLock();
    this.el.removeEventListener('pointerdown', this.hold);
    this.el.removeEventListener('mousedown', this.pressed);
    window.removeEventListener('mouseup', this.let);
    this.el.removeEventListener('contextmenu', this.noMenu);
    this.el.removeEventListener('pointermove', this.slide);
    this.el.removeEventListener('wheel', this.wheel);
    window.removeEventListener('pointerup', this.up);
    window.removeEventListener('keydown', this.press);
    window.removeEventListener('keyup', this.release);
    window.removeEventListener('blur', this.letGo);
  }
}
