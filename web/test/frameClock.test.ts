import { describe, expect, it } from 'vitest';
import { holdAt, nextBeat, releaseAll, type Held, type Moving } from '../src/lib/frameClock.ts';

/** The beats a clock of `fps` gives on a screen of `hz`, over `seconds`. */
function beatsOver(fps: number | null, hz: number, seconds: number): number[] {
  const period = fps === null ? 0 : 1000 / fps;
  const out: number[] = [];
  let last = -Infinity;
  for (let i = 0; i <= hz * seconds; i++) {
    const beat = nextBeat(last, (i * 1000) / hz, period);
    if (beat !== null) out.push((last = beat));
  }
  return out;
}

describe('nextBeat (the game clock)', () => {
  it('beats at most the limit a second on any screen, and keeps up with it on fast ones', () => {
    // 60 on a 144 Hz screen: 60 a second, never two beats closer than a 60th (but for a millisecond's leeway).
    const sixty = beatsOver(60, 144, 10);
    expect(sixty.length).toBeGreaterThanOrEqual(599);
    expect(sixty.length).toBeLessThanOrEqual(601);
    for (let i = 1; i < sixty.length; i++) expect(sixty[i]! - sixty[i - 1]!).toBeGreaterThanOrEqual(1000 / 60 - 1e-9);
    // On a 60 Hz screen, every frame; 30 on it, every other one.
    expect(beatsOver(60, 60, 10).length).toBe(601);
    expect(beatsOver(30, 60, 10).length).toBe(301);
    // Unlimited: every frame of the screen.
    expect(beatsOver(null, 144, 1).length).toBe(145);
    // A limit above the screen's rate: the screen's rate.
    expect(beatsOver(144, 60, 1).length).toBe(61);
  });

  it('after a stall, one beat at the latest slot (no burst of beats to catch up)', () => {
    const beat = nextBeat(0, 503, 1000 / 60)!;
    expect(beat).toBeCloseTo(500, 9);
    expect(nextBeat(beat, 507, 1000 / 60)).toBeNull();
  });
});

/** A browser animation as the clock sees it. */
function animation(startTime: number | null, end = Infinity, rate = 1) {
  const a = {
    playState: 'running',
    startTime: startTime as number | null,
    currentTime: null as number | null,
    playbackRate: rate,
    effect: { getComputedTiming: () => ({ endTime: end }) },
    calls: [] as string[],
    pause() {
      this.playState = 'paused';
      this.calls.push('pause');
    },
    play() {
      this.playState = 'running';
      this.calls.push('play');
    },
    finish() {
      this.playState = 'finished';
      this.calls.push('finish');
    },
  };
  return a;
}

describe('holdAt (every animation moved on the beat)', () => {
  it('holds a running animation and sets it where it would be at the beat', () => {
    const held = new WeakMap<Moving, Held>();
    const a = animation(1000);
    holdAt([a], 1500, held);
    expect(a.calls).toEqual(['pause']);
    expect(a.currentTime).toBe(500);
    holdAt([a], 1516.7, held);
    expect(a.currentTime).toBeCloseTo(516.7, 9);
    expect(a.calls).toEqual(['pause']);
    // At its rate.
    const fast = animation(0, Infinity, 2);
    holdAt([fast], 100, new WeakMap());
    expect(fast.currentTime).toBe(200);
  });

  it('leaves one not started yet for the next beat; finishes one that is over (its end events fire)', () => {
    const held = new WeakMap<Moving, Held>();
    const pending = animation(null);
    holdAt([pending], 100, held);
    expect(pending.calls).toEqual([]);
    const transition = animation(0, 300);
    holdAt([transition], 200, held);
    holdAt([transition], 316, held);
    expect(transition.calls).toEqual(['pause', 'finish']);
  });

  it('holds again from its new start one its owner started again; gives them all back where they would be', () => {
    const held = new WeakMap<Moving, Held>();
    const a = animation(0);
    holdAt([a], 100, held);
    a.playState = 'running';
    a.startTime = 90;
    holdAt([a], 116, held);
    expect(a.currentTime).toBe(26);
    releaseAll([a], held);
    expect(a.playState).toBe('running');
    expect(a.startTime).toBe(90);
    // Released: no longer moved by the clock (held again only once found running anew).
    expect(held.has(a)).toBe(false);
  });

  it('reads every animation before writing any (Firefox restyles the page on each read after a write)', () => {
    const log: string[] = [];
    const watched = (name: string, start: number) => {
      const a = animation(start);
      let state = a.playState;
      let current: number | null = null;
      let timings = 0;
      Object.defineProperty(a, 'playState', { get: () => (log.push(`read ${name}`), state), set: (v: string) => (state = v) });
      Object.defineProperty(a, 'currentTime', { get: () => current, set: (v: number) => (log.push(`write ${name}`), (current = v)) });
      a.effect.getComputedTiming = () => (timings++, { endTime: Infinity });
      return Object.assign(a, { timings: () => timings });
    };
    const list = [watched('a', 0), watched('b', 10), watched('c', 20)];
    const held = new WeakMap<Moving, Held>();
    for (const now of [100, 116, 133]) {
      log.length = 0;
      holdAt(list, now, held);
      expect(log).toEqual(['read a', 'read b', 'read c', 'write a', 'write b', 'write c']);
    }
    expect(list.map((a) => a.currentTime)).toEqual([133, 123, 113]);
    // Each one's end is asked once, when it is first held, not on every beat.
    expect(list.map((a) => a.timings())).toEqual([1, 1, 1]);
  });
});
