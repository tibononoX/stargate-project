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

/**
 * Moves the page's animations to the beat at `now`: each one found running is held (paused, its start kept in
 * `held`), then set to where it would be at that moment; one that is over is finished (its end events fire).
 * One started again by its owner (a style change) is held again from its new start.
 */
export function holdAt(animations: Iterable<Moving>, now: number, held: WeakMap<Moving, number>): void {
  for (const a of animations) {
    let start = held.get(a);
    if (start === undefined || a.playState === 'running') {
      // Pending (not started yet): next beat.
      if (a.playState !== 'running' || a.startTime === null) continue;
      start = Number(a.startTime);
      held.set(a, start);
      a.pause();
    }
    const time = (now - start) * a.playbackRate;
    const end = Number(a.effect?.getComputedTiming().endTime ?? Infinity);
    if (time >= end) {
      held.delete(a);
      a.finish();
      continue;
    }
    a.currentTime = time;
  }
}

/** Gives the held animations back to the browser, where they would have been. */
export function releaseAll(animations: Iterable<Moving>, held: WeakMap<Moving, number>): void {
  for (const a of animations) {
    const start = held.get(a);
    if (start === undefined) continue;
    held.delete(a);
    a.play();
    a.startTime = start;
  }
}

// ----------------------------------------------------------------------------- the loop

type Beat = (now: number) => void;
const beats = new Set<Beat>();
let limit: number | null = DEFAULT_FPS;
let locking = false;
let frame = 0;
let last = -Infinity;
const held = new WeakMap<Moving, number>();

const period = () => (limit === null ? 0 : 1000 / limit);
const animations = () => (typeof document.getAnimations === 'function' ? (document.getAnimations() as unknown as Moving[]) : []);

function loop(now: number) {
  frame = 0;
  if (!locking && beats.size === 0) return;
  frame = requestAnimationFrame(loop);
  const beat = nextBeat(last, now, period());
  if (beat === null) return;
  last = beat;
  if (locking && limit !== null) holdAt(animations(), beat, held);
  for (const b of beats) b(beat);
}

function wake() {
  if (frame === 0 && (locking || beats.size > 0)) frame = requestAnimationFrame(loop);
}

/** Runs `beat` on every beat of the clock (its time, ms, as requestAnimationFrame's); returns the unsubscribe. */
export function onBeat(beat: Beat): () => void {
  beats.add(beat);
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
