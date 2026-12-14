// Play in 3D's log (the owner, 2026-12-15: "In debug mode, the game should write logs and errors to a file you can check afterwards when there's issue").
// While the debug panel is on, and only then: the page's errors (the window's, its promises', React's, console.error and console.warn) and what the game
// notes of itself (CameraTrial.tsx: each second where the eye and the jumper are and how fast, which world's page; at once a hand-over, Supercruise, a
// number gone wrong) sent to the dev server, which writes them to a file of logs/play3d/, one a page (web/debugLog.ts). In development only: from the site
// nothing is sent and nothing is kept.

/** One thing noted: when (ms since the page began), what, and its figures. */
export type Entry = { t: number; kind: string; data: unknown };
/** Held unsent at most; past it the oldest go, and how many is said. */
export const LOG_MOST = 4000;
/** How often what is held is sent, ms (from the beat). */
export const SEND_EVERY = 2000;
/** A sending's most, characters (a page going sends with keepalive, whose body is 64 KiB at most). */
export const SEND_MOST = 48_000;

export type LogHooks = {
  /** Where its errors come from (the window). */
  target: Pick<EventTarget, 'addEventListener' | 'removeEventListener'>;
  /** Whose error and warn it hears (the console). */
  console: Pick<Console, 'error' | 'warn'>;
  /** Sends a batch, as the page goes or not. */
  send: (body: string, leaving: boolean) => void;
  /** Ms since the page began. */
  clock: () => number;
};

/** A value as it can be written: errors with their stack, numbers that are none said so (JSON would make them null), nothing too deep or too long. */
export function plain(v: unknown, deep = 0): unknown {
  if (typeof v === 'number') return Number.isFinite(v) ? Math.round(v * 1e4) / 1e4 : String(v);
  if (v === null || typeof v === 'string' || typeof v === 'boolean') return typeof v === 'string' && v.length > 2000 ? `${v.slice(0, 2000)}…` : v;
  if (v === undefined) return null;
  if (v instanceof Error) return { name: v.name, message: v.message, stack: v.stack ?? null };
  if (typeof v !== 'object') return String(v);
  if (deep >= 4) return '…';
  if (Array.isArray(v) || ArrayBuffer.isView(v)) return Array.from(v as ArrayLike<unknown>).slice(0, 32).map((x) => plain(x, deep + 1));
  return Object.fromEntries(Object.entries(v as Record<string, unknown>).slice(0, 40).map(([k, x]) => [k, plain(x, deep + 1)]));
}

export class DebugLog {
  private on = false;
  private held: Entry[] = [];
  private dropped = 0;
  private sentAt = -Infinity;
  /** Errors already noted: React's comes first, with where in the page, then the window's or the console's. */
  private readonly seen = new WeakSet<object>();
  private kept: Pick<Console, 'error' | 'warn'> | null = null;

  constructor(private readonly hooks: LogHooks) {}

  get isOn(): boolean {
    return this.on;
  }

  /** On while the debug panel is: its listeners there only then, the console as it was once off. */
  set(on: boolean): void {
    if (on === this.on) return;
    this.on = on;
    const { target, console: c } = this.hooks;
    if (on) {
      target.addEventListener('error', this.onError);
      target.addEventListener('unhandledrejection', this.onRejection);
      this.kept = { error: c.error, warn: c.warn };
      const kept = this.kept;
      c.error = (...args: unknown[]) => {
        kept.error.apply(c, args);
        this.heard('console.error', args);
      };
      c.warn = (...args: unknown[]) => {
        kept.warn.apply(c, args);
        this.heard('console.warn', args);
      };
      this.note('log', { on: true });
    } else {
      target.removeEventListener('error', this.onError);
      target.removeEventListener('unhandledrejection', this.onRejection);
      if (this.kept) Object.assign(c, this.kept);
      this.kept = null;
      this.held.push({ t: this.hooks.clock(), kind: 'log', data: { on: false } });
      this.flush(false);
    }
  }

  /** Something the game notes of itself. */
  note(kind: string, data: unknown): void {
    if (!this.on) return;
    this.held.push({ t: Math.round(this.hooks.clock()), kind, data: plain(data) });
    if (this.held.length > LOG_MOST) {
      this.dropped += this.held.length - LOG_MOST;
      this.held.splice(0, this.held.length - LOG_MOST);
    }
  }

  /** An error, once however many ways it comes; sent at once, in case the page goes no further. */
  error(kind: string, e: unknown, where?: unknown): void {
    if (!this.on) return;
    if (e && typeof e === 'object') {
      if (this.seen.has(e)) return;
      this.seen.add(e);
    }
    this.note(kind, where === undefined ? { error: e } : { error: e, where });
    this.flush(false);
  }

  /** From the beat: what is held sent every SEND_EVERY ms. */
  beat(now: number): void {
    if (this.on && this.held.length && now - this.sentAt >= SEND_EVERY) this.flush(false);
  }

  /** All that is held sent now, in batches of SEND_MOST characters at most; `leaving`, as the page goes. */
  flush(leaving: boolean): void {
    if (!this.held.length) return;
    this.sentAt = this.hooks.clock();
    if (this.dropped) this.held.unshift({ t: Math.round(this.sentAt), kind: 'log', data: { dropped: this.dropped } });
    this.dropped = 0;
    let batch: string[] = [];
    let size = 0;
    for (const entry of this.held) {
      const line = JSON.stringify(entry);
      if (batch.length && size + line.length > SEND_MOST) {
        this.hooks.send(`[${batch.join(',')}]`, leaving);
        [batch, size] = [[], 0];
      }
      batch.push(line.length > SEND_MOST ? JSON.stringify({ ...entry, data: 'too long' }) : line);
      size += line.length + 1;
    }
    this.hooks.send(`[${batch.join(',')}]`, leaving);
    this.held = [];
  }

  private heard(kind: string, args: unknown[]): void {
    const e = args.find((a) => a instanceof Error);
    if (e) this.error(kind, e, args.filter((a) => a !== e));
    else this.note(kind, args);
  }
  private onError = (e: Event) => {
    const event = e as ErrorEvent;
    this.error('error', event.error ?? event.message, { file: event.filename, line: event.lineno, column: event.colno });
  };
  private onRejection = (e: Event) => this.error('unhandled rejection', (e as PromiseRejectionEvent).reason);
}

/** The page's own name for its file: when it began, and four letters of its own. */
export const pageName = (at: Date, letters: string) => `${at.toISOString().slice(0, 19).replace(/:/g, '-')}-${letters}`;

/** The page's log, in the browser; sent only in development (the dev server writes it: web/debugLog.ts). None elsewhere. */
export const playLog: DebugLog | null =
  typeof window === 'undefined' || !import.meta.env.DEV
    ? null
    : ((name) => {
        const url = `/__log/${name}`;
        const log = new DebugLog({
          target: window,
          console,
          clock: () => performance.now(),
          send: (body, leaving) => {
            if (leaving && navigator.sendBeacon(url, new Blob([body], { type: 'application/json' }))) return;
            void fetch(url, { method: 'POST', headers: { 'content-type': 'application/json' }, body, keepalive: leaving }).catch(() => undefined);
          },
        });
        window.addEventListener('pagehide', () => {
          log.note('page', { leaves: true });
          log.flush(true);
        });
        return log;
      })(pageName(new Date(), Math.random().toString(36).slice(2, 6).padEnd(4, '0')));
