// What of the page is over Play in 3D's view, under the mouse drawn there (cursor.ts): the address book, opened anywhere by its key and used with the
// interaction key held (the owner's request, 2026-12-12), and the corner's button. The view keeps the real mouse, so the browser tells them nothing of the drawn
// one: what is under it is found here, marked for its styles (`data-pointed`, their `:hover`), clicked, its list scrolled, as the browser would have. One
// writes with the browser's own mouse: given back as a field takes the keyboard, the view takes it again once that field is left.
import { takesLetters } from '../../lib/character/controls.ts';

/** What can be pressed. */
const THINGS = 'button, a, input, summary';
/** How long the list takes to go where it is asked, s; how fast a controller's trigger held right down moves it, px a second; a line, where a wheel counts in them, px. */
const GLIDES = 0.07;
const TRIGGER = 1100;
const LINE = 34;

type Point = { x: number; y: number };

export class OnPage {
  private pointed: HTMLElement | null = null;
  /** The list under the mouse, and while it moves where it is and where it goes, px. */
  private list: Element | null = null;
  private goes: { at: number; to: number } | null = null;
  /** The mouse was given back to write with; a button of it is down. */
  private writes = false;
  private pressing = false;

  constructor(
    private readonly view: HTMLElement,
    /** The view, with what is drawn over it: the rest is the page's. */
    private readonly stage: HTMLElement,
    /** Takes the mouse again for the view. */
    private readonly takes: () => void,
  ) {
    view.addEventListener('wheel', this.wheel, { passive: true });
    window.addEventListener('focusin', this.comes);
    window.addEventListener('focusout', this.leaves);
    window.addEventListener('pointerdown', this.down, true);
    window.addEventListener('pointerup', this.up, true);
    window.addEventListener('pointercancel', this.up, true);
  }

  /** What of it is at a point of the view, px from its top left corner. */
  private at({ x, y }: Point): Element | null {
    const box = this.view.getBoundingClientRect();
    const el = document.elementFromPoint(box.left + x, box.top + y);
    return el && !this.stage.contains(el) ? el : null;
  }

  /** The mouse there (null: nowhere), each beat; `trigger`, a controller's: its list down (1) or up (-1). Null: it is on the view; else whether that can be pressed, and its words. */
  over(at: Point | null, dt: number, trigger: number): { hand: boolean; name: string } | null {
    const el = at && this.at(at);
    const thing = el?.closest<HTMLElement>(THINGS) ?? null;
    if (thing !== this.pointed) {
      this.pointed?.removeAttribute('data-pointed');
      thing?.setAttribute('data-pointed', '');
      this.pointed = thing;
    }
    // (Anywhere on the book, the wheel moves its list.)
    const list = el?.closest('.addressBook')?.querySelector('.planetList') ?? null;
    if (list !== this.list) [this.list, this.goes] = [list, null];
    if (trigger) this.scroll(trigger * TRIGGER * dt);
    if (this.list && this.goes) {
      const { at: was, to } = this.goes;
      const now = was + (to - was) * (1 - Math.exp(-dt / GLIDES));
      this.goes = Math.abs(to - now) < 0.5 ? null : { at: now, to };
      this.list.scrollTop = this.goes ? now : to;
    }
    return el && { hand: thing !== null, name: thing?.title ?? '' };
  }

  /** Pressed there, as the browser would have clicked it; whether it was on the page, not on the view. */
  press(at: Point): boolean {
    const el = this.at(at);
    const thing = el?.closest<HTMLElement>(THINGS);
    if (thing && takesLetters(thing as HTMLInputElement)) thing.focus();
    else thing?.click();
    return el !== null;
  }

  private scroll(px: number) {
    if (!this.list) return;
    const { scrollTop, scrollHeight, clientHeight } = this.list;
    const { at, to } = this.goes ?? { at: scrollTop, to: scrollTop };
    this.goes = { at, to: Math.min(scrollHeight - clientHeight, Math.max(0, to + px)) };
  }
  private wheel = (e: WheelEvent) => this.scroll(e.deltaY * (e.deltaMode === 1 ? LINE : e.deltaMode === 2 ? (this.list?.clientHeight ?? 0) : 1));

  private comes = (e: FocusEvent) => {
    if (document.pointerLockElement !== this.view || !takesLetters(e.target as HTMLInputElement | null)) return;
    this.writes = true;
    document.exitPointerLock();
  };
  private leaves = (e: FocusEvent) => {
    // (Still written in: the browser's window was left, or it is another field.)
    if (!this.writes || !document.hasFocus() || takesLetters(e.relatedTarget as HTMLInputElement | null)) return;
    this.writes = false;
    // (Left by a click: once that is over, or the browser would give the rest of it to the view.)
    if (this.pressing) window.addEventListener('pointerup', () => setTimeout(this.takes), { once: true });
    else this.takes();
  };
  private down = () => void (this.pressing = true);
  private up = () => void (this.pressing = false);

  dispose() {
    this.pointed?.removeAttribute('data-pointed');
    this.view.removeEventListener('wheel', this.wheel);
    window.removeEventListener('focusin', this.comes);
    window.removeEventListener('focusout', this.leaves);
    window.removeEventListener('pointerdown', this.down, true);
    window.removeEventListener('pointerup', this.up, true);
    window.removeEventListener('pointercancel', this.up, true);
  }
}
