// The graphics card's own time a frame, by its timer queries (`?timing`: docs/LAND_UP_CLOSE_PLAN.md phase 0, as the planet terrain's phase 8 timed
// it round the renderer's draw): the whole draw one frame, the land's draws the next, the trees' the next, and so on round its kinds (one timer runs at a
// time, never nested); medians of the last few hundred frames, and of the last few of each for the debug panel (the owner: "add an info about how the
// frametime is split between tasks in the debug panel": frameSplit.ts the processor's). Nothing timed where the card has no timer (Firefox gives none).
// And how long its programs took to be ready. Made only with ?timing or the debug panel on (glTrial.ts `timing`).
const KEPT = 240;

/** What it times, each on a frame of its own in turn: the whole draw, then its passes (glTrial.ts). */
export const KINDS = ['all', 'ready', 'shadows', 'sky', 'land', 'trees', 'things', 'grass', 'gate', 'jumper', 'hud', 'after'] as const;
export type Kind = (typeof KINDS)[number];
/** How many of its last times of each the debug panel's medians are of. */
export const RECENT = 24;

export class CardTimer {
  private readonly ext: { TIME_ELAPSED_EXT: number; GPU_DISJOINT_EXT: number } | null;
  private frame = 0;
  private open: { q: WebGLQuery; kind: Kind; frame: number } | null = null;
  private readonly pending: { q: WebGLQuery; kind: Kind; frame: number }[] = [];
  /** A frame's time, ms, by kind: the land's, the trees', what lies among them (glThings.ts), summed over their draws. */
  private readonly sums = Object.fromEntries(KINDS.map((k) => [k, new Map<number, number>()])) as Record<Kind, Map<number, number>>;
  /** When it was made, and how long after its programs were all ready (ms); null till then. */
  private readonly born = performance.now();
  readyIn: number | null = null;

  constructor(private readonly gl: WebGL2RenderingContext) {
    this.ext = gl.getExtension('EXT_disjoint_timer_query_webgl2');
  }

  /** Whether the card can be timed at all. */
  get ok(): boolean {
    return this.ext !== null;
  }
  /** Its programs all ready: once. */
  ready(): void {
    this.readyIn ??= performance.now() - this.born;
  }
  /** A new frame: what has come back read. */
  next(): void {
    const { gl, ext } = this;
    if (!ext) return;
    // (Read once a frame: reading it clears it. A disjoint, the card's clock changed or it was taken from us: every time still out is unsure, none kept.)
    if (gl.getParameter(ext.GPU_DISJOINT_EXT)) {
      for (const { q } of this.pending) gl.deleteQuery(q);
      this.pending.length = 0;
    }
    while (this.pending.length && gl.getQueryParameter(this.pending[0]!.q, gl.QUERY_RESULT_AVAILABLE)) {
      const { q, kind, frame } = this.pending.shift()!;
      const sums = this.sums[kind];
      sums.set(frame, (sums.get(frame) ?? 0) + gl.getQueryParameter(q, gl.QUERY_RESULT) / 1e6);
      for (const old of sums.keys()) if (sums.size > KEPT) sums.delete(old);
      gl.deleteQuery(q);
    }
    this.frame++;
  }
  begin(kind: Kind): void {
    const { gl, ext } = this;
    if (!ext || this.open || KINDS[this.frame % KINDS.length] !== kind || this.pending.length > 64) return;
    const q = gl.createQuery()!;
    gl.beginQuery(ext.TIME_ELAPSED_EXT, q);
    this.open = { q, kind, frame: this.frame };
  }
  end(kind: Kind): void {
    if (!this.ext || this.open?.kind !== kind) return;
    this.gl.endQuery(this.ext.TIME_ELAPSED_EXT);
    this.pending.push(this.open);
    this.open = null;
  }
  /** Every time kept so far forgotten (another program tried: glTrial.ts landTrial); those still out with them. */
  clear(): void {
    for (const kind of KINDS) this.sums[kind].clear();
    for (const { q } of this.pending) this.gl.deleteQuery(q);
    this.pending.length = 0;
  }
  /** The medians, ms, and how many frames each is of: of its last `recent` times, none of them old (a pass drawn no more: 0, not its last times for ever). */
  medians(recent = Infinity): Record<Kind, number> & { frames: number } {
    const median = (m: Map<number, number>) => {
      const since = this.frame - 2 * recent * KINDS.length;
      const v = [...m].filter(([frame]) => frame > since).map(([, ms]) => ms).slice(-recent).sort((a, b) => a - b);
      return v.length ? v[Math.floor(v.length / 2)]! : m.size ? 0 : NaN;
    };
    return { ...(Object.fromEntries(KINDS.map((k) => [k, median(this.sums[k])])) as Record<Kind, number>), frames: this.sums.all.size };
  }
}
