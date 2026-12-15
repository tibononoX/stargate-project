// What the player holds for flying the puddle jumper (docs/jumper-plan/10-flying.md, phase 3): the keys down (by their places), the mouse as a stick (moved by
// hand.ts `stick` while one flies), the devices; read each beat as binds.ts reads them (`now`). Not while typing.
import { takesLetters } from '../../lib/character/controls.ts';
import { padsNow, type Now } from './binds.ts';

export class FlyHand {
  private down = new Set<string>();
  /** The mouse as a stick: its point in its circle (each way -1 to 1), where it was left. */
  mouse = { x: 0, y: 0 };
  /** Keys the browser is kept from while one flies (Left Alt: its menu). */
  holds: readonly string[] = [];

  constructor() {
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
  private letGo = () => {
    this.down.clear();
    this.lost = true;
  };
  /** Whether the window lost the keys since last asked (Alt+Tab): what was held was not let go of by the player. */
  private lost = false;
  cut(): boolean {
    const was = this.lost;
    this.lost = false;
    return was;
  }

  /** What is held this beat. */
  now(): Now {
    return { keys: this.down, mouse: this.mouse, pads: padsNow() };
  }

  dispose() {
    window.removeEventListener('keydown', this.press);
    window.removeEventListener('keyup', this.release);
    window.removeEventListener('blur', this.letGo);
  }
}
