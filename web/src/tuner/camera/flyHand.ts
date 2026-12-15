// What the player holds for flying the puddle jumper (docs/jumper-plan/10-flying.md, phase 3): the keys down (by their places), the mouse as a stick (moved by
// hand.ts `stick` while one flies), the devices; read each beat as binds.ts reads them (`now`). Not while typing.
import { takesLetters } from '../../lib/character/controls.ts';
import { padsNow, type Now } from './binds.ts';

/** What is held, as one run of the page leaves it for the next (docs/ONE_SYSTEM_PLAN.md phase 3): the keys down, the mouse as a stick. */
export type HandHeld = { keys: readonly string[]; mouse: { x: number; y: number } };
/** As the last run let go of it, if it passed it on: taken once. */
let left: HandHeld | null = null;
/** What the run before held as it let go, flown over to another world in place, once; none if it was taken or not passed on. */
export function handedOn(): HandHeld | null {
  const h = left;
  left = null;
  return h;
}

export class FlyHand {
  private down = new Set<string>();
  /** The mouse as a stick: its point in its circle (each way -1 to 1), where it was left. */
  mouse = { x: 0, y: 0 };
  /** Keys the browser is kept from while one flies (Left Alt: its menu). */
  holds: readonly string[] = [];

  /** `from`: held as the run before let go of it, kept held (its keys let go of later as any are). */
  constructor(from: HandHeld | null = null) {
    if (from) {
      for (const k of from.keys) this.down.add(k);
      this.mouse = { ...from.mouse };
    }
    window.addEventListener('keydown', this.press);
    window.addEventListener('keyup', this.release);
    window.addEventListener('blur', this.letGo);
  }
  private press = (e: KeyboardEvent) => {
    if (e.metaKey || takesLetters(e.target as HTMLInputElement | null)) return;
    if (this.holds.includes(e.code)) e.preventDefault();
    if (!e.repeat) this.down.add(e.code);
  };
  private release = (e: KeyboardEvent) => {
    if (this.holds.includes(e.code)) e.preventDefault();
    this.down.delete(e.code);
  };
  private letGo = () => this.down.clear();

  /** What is held this beat. */
  now(): Now {
    return { keys: this.down, mouse: this.mouse, pads: padsNow() };
  }

  /** `passOn`: what it holds kept for the next run of the page (handedOn). */
  dispose(passOn = false) {
    left = passOn ? { keys: [...this.down], mouse: { ...this.mouse } } : null;
    window.removeEventListener('keydown', this.press);
    window.removeEventListener('keyup', this.release);
    window.removeEventListener('blur', this.letGo);
  }
}
