// The mouse of Play in 3D while the DHD is used (dhdUse.ts): the browser's own where the view doesn't hold it, else one drawn over the view, moved as the
// mouse is (held by the view, the browser shows none, and says so each time it takes it: it is kept, not given back and taken again). Also moved by a
// controller's stick, or the arrows. Where it is, whether it is pressed; over what it is, told by whoever asks (`over`): a hand, and its name beside it.
// Without it, through his eyes, a dot in the middle of the view (`aim`): what its key would press there; a ring round it for the hand.
/** How long it rests on something before that is named, ms. */
const NAMED = 350;
/** Nearer than this to the view's right side, or to its foot, what it is on is named on its other side, px. */
const ROOM = { right: 370, foot: 130 } as const;

export class Cursor {
  /** Where it is on the view, px from its top left corner; null: off it. */
  at: { x: number; y: number } | null = null;
  /** Its button is down. */
  down = false;
  private shows = false;
  private aims = false;
  /** Drawn by us: the view holds the mouse, or a stick moves it; there for a controller. */
  private own = false;
  private pad = false;
  private presses: { x: number; y: number }[] = [];
  private name: { text: string; since: number } = { text: '', since: 0 };

  constructor(
    private readonly view: HTMLElement,
    private readonly drawn: HTMLElement,
  ) {
    view.addEventListener('pointermove', this.move);
    view.addEventListener('pointerdown', this.press);
    view.addEventListener('pointerleave', this.leave);
    window.addEventListener('pointerup', this.let);
    window.addEventListener('pointercancel', this.let);
    document.addEventListener('pointerlockchange', this.freed);
  }

  /**
   * There, or no longer: in the view's middle if the view holds the mouse, unless it `gives` it back now (the browser's own then, wherever it has it); for
   * a controller (`pad`), which may have no mouse beside it, there in any case.
   */
  show(shows: boolean, gives = false, pad = false) {
    if (shows === this.shows) return;
    this.shows = shows;
    this.presses = [];
    this.down = false;
    this.own = shows && (pad || (this.held && !gives));
    this.pad = pad;
    if (this.own) this.at = { x: this.view.clientWidth / 2, y: this.view.clientHeight / 2 };
    else if (this.held) this.at = null;
    if (!shows) this.over(false, '', 0);
    this.place();
  }
  /** The middle of the view marked, or no longer; not while the mouse is there. */
  aim(aims: boolean) {
    if (aims === this.aims) return;
    this.aims = aims;
    if (!aims && !this.shows) this.over(false, '', 0);
    this.place();
  }
  /** Drawn by us, not the browser's own. */
  get ours() {
    return this.shows && this.own;
  }

  /** Put there, ours only: the view turned under it, it stays on what it was on. */
  put(x: number, y: number) {
    if (this.ours) this.to(x, y);
  }

  /** Moved so far by a stick, px. */
  push(dx: number, dy: number) {
    if (!this.shows || (!dx && !dy)) return;
    this.own = true;
    this.to((this.at?.x ?? this.view.clientWidth / 2) + dx, (this.at?.y ?? this.view.clientHeight / 2) + dy);
  }

  /** Where it was pressed since last asked. */
  taken(): { x: number; y: number }[] {
    const { presses } = this;
    this.presses = [];
    return presses;
  }

  /** What it is over: something to press (a hand), its name ('': none), said once it has rested there so long (ms). */
  over(hand: boolean, name: string, now: number, rests = NAMED) {
    this.drawn.classList.toggle('hand', hand);
    this.view.style.cursor = !this.shows ? '' : hand ? 'pointer' : 'default';
    if (name !== this.name.text) this.name = { text: name, since: now };
    const text = this.name.text && now - this.name.since >= rests ? this.name.text : '';
    const label = this.drawn.lastElementChild!;
    if (label.textContent !== text) label.textContent = text;
  }

  private get held() {
    return document.pointerLockElement === this.view;
  }
  private to(x: number, y: number) {
    this.at = { x: Math.min(this.view.clientWidth - 1, Math.max(0, x)), y: Math.min(this.view.clientHeight - 1, Math.max(0, y)) };
    this.place();
  }
  private place() {
    const aims = this.aims && !this.shows;
    this.drawn.hidden = !aims && (!this.shows || !this.at);
    this.drawn.classList.toggle('own', this.own);
    this.drawn.classList.toggle('aim', aims);
    this.drawn.classList.toggle('right', !aims && !!this.at && this.at.x > this.view.clientWidth - ROOM.right);
    this.drawn.classList.toggle('foot', !aims && !!this.at && this.at.y > this.view.clientHeight - ROOM.foot);
    // (The middle: the page's styles keep it there.)
    this.drawn.style.transform = aims || !this.at ? '' : `translate(${this.at.x}px, ${this.at.y}px)`;
  }
  private move = (e: PointerEvent) => {
    if (this.held) {
      if (this.shows && this.own) this.to((this.at?.x ?? 0) + e.movementX, (this.at?.y ?? 0) + e.movementY);
      return;
    }
    // (Known all along: it is where it is as the key goes down.)
    if (this.shows && this.own) this.own = false;
    const box = this.view.getBoundingClientRect();
    this.at = { x: e.clientX - box.left, y: e.clientY - box.top };
    if (this.shows) this.place();
  };
  private press = (e: PointerEvent) => {
    if (!this.shows || e.button !== 0) return;
    if (!this.held) this.move(e);
    this.down = true;
    if (this.at) this.presses.push({ ...this.at });
  };
  private let = () => {
    this.down = false;
  };
  private leave = () => {
    if (this.held || this.own) return;
    this.at = null;
    if (this.shows) this.place();
  };
  /** The view no longer holds the mouse, given back to write with (onPage.ts): the browser's own from now on, wherever it has it. */
  private freed = () => {
    if (this.held || !this.shows || !this.own || this.pad) return;
    this.own = false;
    this.at = null;
    this.place();
  };

  dispose() {
    this.view.style.cursor = '';
    this.view.removeEventListener('pointermove', this.move);
    this.view.removeEventListener('pointerdown', this.press);
    this.view.removeEventListener('pointerleave', this.leave);
    window.removeEventListener('pointerup', this.let);
    window.removeEventListener('pointercancel', this.let);
    document.removeEventListener('pointerlockchange', this.freed);
  }
}
