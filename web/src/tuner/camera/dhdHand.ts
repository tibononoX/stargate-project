// The player's hand on the DHD in Play in 3D (the owner's request, 2026-12-12; its rules: dhdUse.ts), asked each beat by its page (CameraTrial.tsx): its key
// tapped beside it, the camera goes over its dial, the mouse free (the view gives it back, for the address book too) until one leaves; through his eyes,
// what is in the middle of the view is pressed instead, that middle marked within reach; held, anywhere, a mouse appears where one is (cursor.ts), the view
// following it a little. A press goes to what of the page is under it, the address book (onPage.ts), else to the part of the DHD there, as it was last drawn.
import { STILL, type Input } from '../../lib/character/moves.ts';
import type { DhdKey } from '../../lib/dhd/layout.ts';
import type { DhdPlace } from '../../lib/dhd/place.ts';
import type { DhdButton } from '../../lib/state.ts';
import { Cursor } from './cursor.ts';
import { DIAL, STICKS, UNUSED, asideOf, between, follows, opensBook, overDial, partAt, seenAt, used, wayAt, type Eye, type Part, type Size, type Use } from './dhdUse.ts';
import type { OnPage } from './onPage.ts';
import { sprung, type Ask, type Sprung, type View } from './rig.ts';

/** Its cursor moved by a stick held right over, or by an arrow, px a second. */
const PACE = 700;
/** A part pressed by a tap of its key is seen down for so long, ms. */
const TAPPED = 130;
/** What the page says of something of its own is said once the mouse has rested there so long, ms: sentences, longer than a symbol's name. */
const READ = 700;

export type DhdBeat = {
  now: number;
  dt: number;
  /** Its key: pressed since the last beat, down now; by a controller. */
  key: { pressed: boolean; down: boolean; pad: boolean };
  /** Within reach of it; or near enough to stay over its dial. */
  near: boolean;
  beside: boolean;
  /** One sees through his eyes. */
  eyes: boolean;
  /** Nothing is taken from the player now (the menu, the view being prepared). */
  held: boolean;
  /** Asked to leave it, or nothing is to be used now: going through the gate, or flying with the address book shut. */
  away: boolean;
  way: Input;
  /** `faster`: a controller's triggers (hand.ts). */
  ask: Ask & { free: boolean; faster: number };
  /** What is lit on its keys. */
  keys: readonly DhdButton[];
  /** Wholly idle: the gate shut, nothing pressed on it. */
  idle: boolean;
  /** Something is open over the view (the address book): the mouse its key brings moves alone, the view held as it is. */
  menu: boolean;
  /** The mouse there without its key: the address book opened at the DHD, to be used. */
  mouse: boolean;
  /** The address book opened. */
  open: () => void;
  press: (part: Part) => void;
  /** Something else in the middle of the view, within reach, to use with its key (the puddle jumper's ramp or door: jumperHere.ts): what it does; none, nothing. */
  other?: string | null;
  say: (text: string, until: number) => void;
  /**
   * Panes of the scene the mouse its key brings uses too, before the DHD's parts (the puddle jumper's nav: glNavPane.ts): what is under a point of the view
   * (whether it can be pressed, its name; none, nothing of them), and pressing there (whether something was).
   */
  panes?: { over: (at: { x: number; y: number }) => { hand: boolean; name: string } | null; press: (at: { x: number; y: number }) => boolean } | null;
};

export class DhdHand {
  /** The part held down. */
  down: Part | null = null;
  /** Through his eyes, within reach, what in the middle of the view its key would press now: a symbol that can be pressed, or its red button. */
  aimed: Part | null = null;
  private use: Use = UNUSED;
  private readonly cursor: Cursor;
  /** How far the camera is over its dial. */
  private dial: Sprung = [0, 0];
  private seen: { eye: Eye; focal: number; size: Size } | null = null;
  /** How far the view is turned from its own way to follow the mouse, its key held: round, and down. */
  private turned: [Sprung, Sprung] = [[0, 0], [0, 0]];
  /** Let go of the walking keys since one came to the dial: till then one stays, come to it still walking. */
  private rested = false;
  /** The way of seeing one came to the dial with: another asked for, one leaves it. */
  private sees: View | null = null;
  /** What was in the middle of the view as its key went down; what a tap of it last pressed, and until when it is seen down. */
  private meant: Part | null = null;
  private tapped: { part: Part; until: number } | null = null;
  /** Its key was last pressed on a controller. */
  private pad = false;
  /** A, or Space, was down. */
  private fired = false;
  /** The view held the mouse as one came to the dial: it takes it again after. */
  private hadMouse = false;
  /** The mouse is on the page, not on the view; the DHD is where the chart has it: not while one flies, nor far from the gate. */
  private onPage = false;
  private there = false;
  /** Something is open over the view; the mouse there without its key: as last told. */
  private menu = false;
  private mouse = false;

  constructor(
    private readonly view: HTMLElement,
    drawn: HTMLElement,
    /** The DHD: where it stands, its keys (gateWorld.ts). */
    private readonly dhd: { place: DhdPlace; keys: readonly DhdKey[] },
    /** What of the page is over the view. */
    private readonly page: Pick<OnPage, 'over' | 'press'>,
    /** Told as the camera goes over the dial, and as it leaves it. */
    private readonly onDial: (over: boolean) => void,
  ) {
    this.cursor = new Cursor(view, drawn);
  }

  /** The mouse is there to press with, not to turn the view. */
  get points() {
    return this.use.using !== 'no' || this.mouse;
  }

  /** What is left of the walking asked for: none over the dial. */
  step(b: DhdBeat): Input {
    const was = this.use.using;
    this.aimed = null;
    this.menu = b.menu;
    this.mouse = b.mouse && !b.held && !b.away;
    if (b.key.pressed) [this.meant, this.pad] = [this.part(this.middle), b.key.pad];
    if (b.away || (b.held && was !== 'dial')) this.use = UNUSED;
    else if (!b.held) this.use = used(this.use, b.now, b.key, b.near ? 'reach' : b.beside ? 'beside' : null, b.eyes);
    let { way } = b;
    if (this.use.using === 'dial') {
      // (One walks away from it, or asks for the map, to fly or to see otherwise.)
      const walks = way.x !== 0 || way.z !== 0;
      if (was !== 'dial') [this.rested, this.sees] = [false, b.ask.view];
      if ((walks && this.rested) || b.ask.map || b.ask.free || b.ask.view !== this.sees) this.use = UNUSED;
      else way = { ...STILL, jump: way.jump };
      this.rested ||= !walks;
    }
    const over = this.use.using === 'dial';
    if (over && was !== 'dial') {
      this.onDial(true);
      this.hadMouse = document.pointerLockElement === this.view;
    }
    const points = this.points && !b.held;
    this.cursor.show(points, over, this.pad);
    if (over && was !== 'dial' && this.hadMouse) document.exitPointerLock();
    if (!over && was === 'dial') {
      this.onDial(false);
      // (A browser may refuse: then a click on the view, as after the menu.)
      if (this.hadMouse) void Promise.resolve(this.view.requestPointerLock()).catch(() => undefined);
    }
    if (points) {
      this.hold(b, way.jump && !this.fired);
      this.fired = way.jump;
      return { ...way, jump: false };
    }
    this.fired = way.jump;
    this.onPage = this.page.over(null, b.dt, 0) !== null;
    this.look(b);
    return way;
  }

  /** The cursor moved and pressed; `fires`: by A or Space, where it is ours (a stick, an arrow or the mouse the view holds moves it). */
  private hold(b: DhdBeat, fires: boolean) {
    const { cursor } = this;
    cursor.push(-b.ask.turn * PACE * b.dt, -b.ask.way * PACE * b.dt);
    const presses = cursor.taken();
    if (fires && cursor.ours && cursor.at) presses.push(cursor.at);
    for (const at of presses) {
      this.down = this.page.press(at) || b.panes?.press(at) ? null : this.part(at);
      if (this.down !== null) this.press(this.down, b.near, b);
    }
    if (!cursor.down) this.down = null;
    const page = this.page.over(cursor.at, b.dt, b.ask.faster);
    this.onPage = page !== null;
    const pane = !page && cursor.at ? (b.panes?.over(cursor.at) ?? null) : null;
    if (page) cursor.over(page.hand, page.name, b.now, READ);
    else if (pane) cursor.over(pane.hand, pane.name, b.now);
    else this.over(this.part(cursor.at), b);
  }
  /** No mouse there. Through his eyes, the middle of the view marked within reach, and its part pressed as its key is tapped. */
  private look(b: DhdBeat) {
    const part = this.part(this.middle);
    const aims = b.eyes && b.near && !b.held && !b.away;
    // (Else something else looked at: the middle marked, a hand and what it does.)
    const other = !aims && !b.held && !b.away && b.other ? b.other : '';
    this.cursor.aim(aims || !!other);
    if (aims) this.over(part, b);
    else if (other) this.cursor.over(true, other, b.now, 0);
    this.aimed = aims && part !== null && (part === 'dome' || b.keys[part] === 'idle' || b.keys[part] === 'next') ? part : null;
    // (What was there as its key went down: one often looks on to the next symbol before it is let go.)
    const taps = this.use.taps ? (this.meant ?? part) : null;
    // (Its red button, the DHD wholly idle: the address book, the mouse there.)
    if (opensBook(this.use, taps, b.idle, b.near || this.use.there)) return void b.open();
    if (taps !== null && this.press(taps, b.near || this.use.there, b)) this.tapped = { part: taps, until: b.now + TAPPED };
    this.down = this.tapped && b.now < this.tapped.until ? this.tapped.part : null;
  }
  /** A part pressed, if it is in reach. */
  private press(part: Part, reached: boolean, { now, press, say }: DhdBeat): boolean {
    if (reached) press(part);
    else say('Too far to reach its symbols.', now + 2000);
    return reached;
  }
  /** What the mouse, or the middle of the view, is on: whether it can be pressed, its name. */
  private over(part: Part | null, { now, near, keys }: DhdBeat) {
    const state = typeof part === 'number' ? keys[part] : null;
    this.cursor.over(near && (part === 'dome' || state === 'idle' || state === 'next'), typeof part === 'number' ? this.dhd.keys[part]!.glyph.label : '', now);
  }
  private get middle() {
    const { seen } = this;
    return seen && { x: seen.size.w / 2, y: seen.size.h / 2 };
  }
  private part(at: { x: number; y: number } | null): Part | null {
    const { seen } = this;
    return at && seen && this.there ? partAt(seen.eye, seen.focal, seen.size, this.dhd.place, this.dhd.keys, at.x, at.y) : null;
  }

  /**
   * The eye and its focal length (px), from the camera's `own`: turned a little after the mouse while its key is held; over the dial, or on its way there
   * and back; `reaches`, how far it is there (0 to 1); `dial`, where it is wholly there. `eyes`, through his own: let go, it stays turned as it was, the
   * camera's own from then on (`stays`: how far round, and down); behind him, it comes back on him. `there`: the DHD is, near enough to the gate; `flies`:
   * the free camera, which nothing turns but its hand.
   */
  see(own: Eye, focal: number, size: Size, dt: number, { eyes, there: near, flies }: { eyes: boolean; there: boolean; flies: boolean }): { eye: Eye; focal: number; reaches: number; dial: Eye | null; stays: readonly [number, number] | null } {
    this.there = near && !flies;
    this.dial = this.there ? sprung(this.dial, this.use.using === 'dial' ? 1 : 0, DIAL.takes, dt) : [0, 0];
    const reaches = this.dial[0] < 0.002 ? 0 : this.dial[0];
    const { turned, stays, way } = this.follow(own, dt, flies, eyes);
    const there = reaches ? overDial(this.dhd.place, size) : null;
    const eye = there ? between(turned, there.eye, reaches) : turned;
    const px = there ? focal * (there.focal / focal) ** reaches : focal;
    this.seen = { eye, focal: px, size };
    // (The mouse stuck to what it is on, as the view turns under it.)
    if (way) this.cursor.put(...seenAt(eye, px, size, [eye.x + way[0], eye.y + way[1], eye.z + way[2]]));
    return { eye, focal: px, reaches, dial: there?.eye ?? null, stays };
  }

  /** The eye turned after the mouse, its key held; `way`: what the mouse is on, its way from the eye (none on the page: the view comes back to its own way). */
  private follow(own: Eye, dt: number, flies: boolean, eyes: boolean) {
    const { seen, cursor } = this;
    const at = follows(this.use, this.menu) && !flies && seen ? cursor.at : null;
    const way = at && seen && !this.onPage ? wayAt(seen.eye, seen.focal, seen.size, at.x, at.y) : null;
    const [round, down] = this.turned.map((t) => t[0]) as [number, number];
    if (flies || (!at && eyes && (round !== 0 || down !== 0))) {
      this.turned = [[0, 0], [0, 0]];
      return flies ? { turned: own, stays: null, way: null } : { turned: { ...own, yaw: own.yaw + round, pitch: own.pitch + down }, stays: [round, down] as const, way: null };
    }
    if (!way && Math.abs(round) + Math.abs(down) < 1e-4) return { turned: own, stays: null, way: null };
    const goal = way ? asideOf(own, way).map((a) => a * STICKS.share) : [0, 0];
    this.turned = this.turned.map((t, i) => sprung(t, goal[i]!, STICKS.takes, dt)) as typeof this.turned;
    return { turned: { ...own, yaw: own.yaw + this.turned[0][0], pitch: own.pitch + this.turned[1][0] }, stays: null, way };
  }

  dispose() {
    this.cursor.dispose();
  }
}
