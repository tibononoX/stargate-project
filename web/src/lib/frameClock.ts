// The game's clock: the frame rate locked (the owner's request), at 60 a second unless the player chose otherwise
// in the settings (lib/settings.ts, `fpsLimit`). One loop on the browser's frames beats at most that often, and on
// each beat moves everything that moves: every animation of the page (CSS animations and transitions, held so
// they no longer run on their own), the event horizon, the lightning, the fps counter. The page then changes, and
// the browser draws, at most that many times a second whatever the screen's rate (a 144 Hz screen drew up to 144,
// each animation on its own beat). Unlimited (null): beats on every frame of the screen, and the animations are
// left to the browser, which runs them at the screen's rate. The beat and the holding are pure (tested); the loop
// is the browser's.

export const DEFAULT_FPS = 60;

/**
 * The beat for a frame at `now` (ms), after the last beat at `last` (-Infinity: none yet), `period` ms apart (0:
 * every frame), or null when it is too soon. Beats keep to whole periods (on a 144 Hz screen, a 60 beat falls
 * on every second or third frame, 60 times a second, never more); after a stall, one beat at the latest slot
 * (no burst to catch up). A millisecond early still counts: frames come a little early or late.
 */
export function nextBeat(last: number, now: number, period: number): number | null {
  if (period <= 0 || last === -Infinity) return now;
  const since = now - last;
  if (since < period - 1) return null;
  return last + period * Math.max(1, Math.floor((since + 1) / period));
}

/** What the clock needs of a running animation (the browser's Animation). */
export type Moving = {
  readonly playState: string;
  startTime: number | null | CSSNumberish;
  currentTime: number | null | CSSNumberish;
  readonly playbackRate: number;
  readonly effect: { getComputedTiming(): { endTime?: number | CSSNumberish } } | null;
  pause(): void;
  play(): void;
  finish(): void;
};

/** An animation held by the clock: where it started (its timeline's time) and where it ends (Infinity: never). */
export type Held = { start: number; end: number };

/**
 * Moves the page's animations to the beat at `now`: each one found running is held (paused, its start and end kept
 * in `held`), then set to where it would be at that moment; one that is over is finished (its end events fire).
 * One started again by its owner (a style change) is held again from its new start.
 * Everything is read first, then everything written: Firefox brings the page's style up to date when an
 * animation's state is read, so reading each one after writing the last restyled the page once per animation, every
 * beat (the session log of 2026-12-04: some 1,860 restyles a second on a planet with 46 animations).
 */
export function holdAt(animations: Iterable<Moving>, now: number, held: WeakMap<Moving, Held>): void {
  // Reads.
  const moves: { a: Moving; hold: Held; fresh: boolean }[] = [];
  for (const a of animations) {
    const state = a.playState;
    const kept = held.get(a);
    if (kept !== undefined && state !== 'running') {
      moves.push({ a, hold: kept, fresh: false });
      continue;
    }
    // Pending (not started yet): next beat.
    if (state !== 'running' || a.startTime === null) continue;
    const end = Number(a.effect?.getComputedTiming().endTime ?? Infinity);
    moves.push({ a, hold: { start: Number(a.startTime), end }, fresh: true });
  }
  // Writes.
  for (const { a, hold, fresh } of moves) {
    if (fresh) {
      held.set(a, hold);
      a.pause();
    }
    const time = (now - hold.start) * a.playbackRate;
    if (time >= hold.end) {
      held.delete(a);
      a.finish();
      continue;
    }
    a.currentTime = time;
  }
}

/** Gives the held animations back to the browser, where they would have been. */
export function releaseAll(animations: Iterable<Moving>, held: WeakMap<Moving, Held>): void {
  for (const a of animations) {
    const hold = held.get(a);
    if (hold === undefined) continue;
    held.delete(a);
    a.play();
    a.startTime = hold.start;
  }
}

// ----------------------------------------------------------------------------- the loop

type Beat = (now: number) => void;
/** Each beat's work, by its name (for the session log). */
const beats = new Map<Beat, string>();
let limit: number | null = DEFAULT_FPS;
let locking = false;
let frame = 0;
let last = -Infinity;
const held = new WeakMap<Moving, Held>();

const period = () => (limit === null ? 0 : 1000 / limit);
const animations = () => (typeof document.getAnimations === 'function' ? (document.getAnimations() as unknown as Moving[]) : []);

// What the beats cost, for the session log (lib/sessionLog.ts): beats, ms moving the animations, ms in the beats'
// own work (in all, and by name), animations held at the last beat.
const work = { beats: 0, hold: 0, beat: 0, animations: 0, by: new Map<string, number>() };

/** The clock's work since the last call, then counted again from zero. */
export function takeClockWork(): { beats: number; hold: number; beat: number; animations: number; by: Record<string, number> } {
  const tenth = (v: number) => Math.round(v * 10) / 10;
  const by: Record<string, number> = {};
  for (const [name, ms] of work.by) by[name] = tenth(ms);
  const out = { beats: work.beats, hold: tenth(work.hold), beat: tenth(work.beat), animations: work.animations, by };
  work.beats = 0;
  work.hold = 0;
  work.beat = 0;
  work.by.clear();
  return out;
}

/** The clock as it is: its limit, whether it holds the page's animations, what runs on its beat. */
export function clockState(): { limit: number | null; locking: boolean; subscribers: string[] } {
  return { limit, locking, subscribers: [...beats.values()] };
}

function loop(now: number) {
  frame = 0;
  if (!locking && beats.size === 0) return;
  frame = requestAnimationFrame(loop);
  const beat = nextBeat(last, now, period());
  if (beat === null) return;
  last = beat;
  const t0 = performance.now();
  if (locking && limit !== null) {
    const list = animations();
    holdAt(list, beat, held);
    work.animations = list.length;
  }
  const t1 = performance.now();
  let t = t1;
  for (const [b, name] of beats) {
    b(beat);
    const after = performance.now();
    work.by.set(name, (work.by.get(name) ?? 0) + after - t);
    t = after;
  }
  work.beats++;
  work.hold += t1 - t0;
  work.beat += t - t1;
}

function wake() {
  if (frame === 0 && (locking || beats.size > 0)) frame = requestAnimationFrame(loop);
}

/**
 * Runs `beat` on every beat of the clock (its time, ms, as requestAnimationFrame's); returns the unsubscribe. `name`
 * says what it is in the session log.
 */
export function onBeat(beat: Beat, name = 'beat'): () => void {
  beats.set(beat, name);
  wake();
  return () => {
    beats.delete(beat);
  };
}

/** The frame rate limit (null: none, the screen's rate). With none, held animations go back to the browser. */
export function setFrameLimit(fps: number | null): void {
  limit = fps;
  last = -Infinity;
  if (fps === null) releaseAll(animations(), held);
}

/** Moves every animation of the page on the clock's beat (the game's pages); returns the stop. */
export function lockAnimations(): () => void {
  locking = true;
  wake();
  return () => {
    locking = false;
    releaseAll(animations(), held);
  };
}
