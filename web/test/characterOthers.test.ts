// The other players' characters (lib/character/others.ts): what a page tells of its own, and how another's goes on from there.
import { clientEvents, type CharacterState } from '@stargate/shared';
import { describe, expect, it, vi } from 'vitest';
import { people } from './people.ts';
import { boundless, groundOf, onScreen, standAt, surfaceAt, type Ground } from '../src/lib/character/ground.ts';
import { STILL, moved, standing, type Input, type Mover } from '../src/lib/character/moves.ts';
import { catchOthers, forgetOthers, onOthers, otherAt, otherIds, otherMoved, otherNews, otherTold, stateOf, takeCharacters, worthSaying, type Other } from '../src/lib/character/others.ts';

const big = groundOf({ gate: { cx: 1259, top: 78, size: 650 }, footing: 'sgc', view: { width: 2518, height: 1298 } });
const small = groundOf({ gate: { cx: 683, top: 39, size: 650 }, footing: 'sgc', view: { width: 1366, height: 800 } });
const go = (x: number, z: number, run = false): Input => ({ ...STILL, x, z, pace: run ? 'run' : 'walk' });
const jump = (i: Input): Input => ({ ...i, jump: true });

/** One player's page, and another's that hears of him `late` s after: each beat, where he is and where he is shown. */
function play(orders: [Input, number][], g: Ground, theirs: Ground, start: Mover, late = 0.15) {
  const free = boundless(theirs);
  const post: { at: number; state: CharacterState }[] = [];
  const frames: { t: number; mine: Mover; shown: Mover | null }[] = [];
  let m = start;
  let o: Other | null = null;
  let last: { state: CharacterState; at: number } | null = null;
  let told = 0;
  let t = 0;
  for (const [input, seconds] of orders)
    for (let i = 0; i < Math.round(seconds * 60); i++, t += 1 / 60) {
      m = moved(m, input, g, 1 / 60);
      const state = stateOf(m, input, g);
      if (worthSaying(last?.state ?? null, state, last ? (t - last.at) * 1000 : 0)) {
        expect(clientEvents['character:move'].safeParse({ planetId: 1, state }).success).toBe(true);
        last = { state, at: t };
        post.push({ at: t + late, state });
      }
      let shown: Mover | null = null;
      for (; told < post.length && post[told]!.at <= t; told++) o = o ? otherTold(o, post[told]!.state, free) : otherAt(post[told]!.state, free, people.man);
      if (o) ({ shown, ...o } = otherMoved(o, free, theirs, 1 / 60, 1, false, false));
      frames.push({ t, mine: m, shown });
    }
  return { frames, messages: post.length, seconds: t };
}

describe("another player's character", () => {
  const start = standing(standAt(big, -2.6, 6));

  it('walks, runs, turns and stops there as on his own page, a moment later, for a few messages', () => {
    const orders: [Input, number][] = [[STILL, 0.5], [go(1, 0), 1.5], [go(1, 0, true), 0.8], [go(-1, 0, true), 1], [go(0, 1), 0.6], [STILL, 1.5]];
    const { frames, messages, seconds } = play(orders, big, big, start);
    for (const [i, f] of frames.entries()) {
      if (!f.shown || i < 40) continue;
      // Where he was a moment ago, near enough.
      const then = frames[Math.max(0, i - 9)]!.mine;
      expect(Math.hypot(f.shown.x - then.x, f.shown.z - then.z)).toBeLessThan(0.75);
      const was = frames[i - 1]!.shown!;
      expect(Math.hypot(f.shown.x - was.x, f.shown.z - was.z)).toBeLessThan(0.2);
    }
    const end = frames.at(-1)!;
    expect(end.shown!.x).toBeCloseTo(end.mine.x, 2);
    expect(end.shown!.z).toBeCloseTo(end.mine.z, 2);
    expect(Math.abs(end.shown!.facing - end.mine.facing)).toBeLessThan(0.05);
    expect(messages / seconds).toBeLessThan(5);
  });

  it('jumps as high there, and lands once', () => {
    for (const held of [0.05, 0.6]) {
      const { frames } = play([[go(1, 0), 1], [jump(go(1, 0)), held], [go(1, 0), 1], [STILL, 1]], big, big, standing(standAt(big, -4, 7.6)));
      const height = (of: (f: (typeof frames)[number]) => Mover | null) => Math.max(...frames.map((f) => of(f)?.y ?? 0));
      expect(Math.abs(height((f) => f.shown) - height((f) => f.mine))).toBeLessThan(0.2);
      const jumps = frames.filter((f, i) => i > 0 && f.shown && frames[i - 1]!.shown?.grounded && !f.shown.grounded).length;
      expect(jumps).toBe(1);
      expect(frames.at(-1)!.shown!.y).toBe(0);
    }
  });

  it('stays quiet while he stands', () => {
    expect(play([[STILL, 10]], big, big, start).messages).toBe(1);
    const state = stateOf(start, STILL, big);
    expect(worthSaying(null, state, 0)).toBe(true);
    expect(worthSaying(state, { ...state, crouch: true }, 30)).toBe(false);
    expect(worthSaying(state, { ...state, crouch: true }, 80)).toBe(true);
  });

  it('is shown at the bottom of a screen that shows less of the ground, on it, and off its sides', () => {
    const { frames } = play([[go(0, 1), 3], [STILL, 1]], big, small, start);
    const { mine, shown } = frames.at(-1)!;
    expect(mine.z).toBeGreaterThan(8.5);
    expect(shown!.z).toBeLessThan(mine.z - 0.5);
    expect(onScreen(small, shown!)).toBe(true);
    expect(shown!.y).toBe(surfaceAt(small, shown!.x, shown!.z));
    // (He has stopped there: he doesn't walk on the spot.)
    const held = frames.find((f) => f.shown && f.shown.z < f.mine.z - 0.4)!;
    expect(held.shown!.vz).toBe(0);
    const wide = play([[go(1, 0, true), 3], [STILL, 1]], big, small, standing(standAt(big, 0, 8))).frames.at(-1)!;
    expect(wide.shown!.x).toBeCloseTo(wide.mine.x, 1);
  });

  it("stops on every screen at the edge of his player's own, smaller one", () => {
    for (const way of [go(1, 0, true), go(-1, 0), go(0, 1), go(1, 1, true)]) {
      const { frames, messages } = play([[way, 5], [STILL, 0.5]], small, big, standing(standAt(small, way.x < 0 ? -2.2 : 2.2, 6)));
      const still = frames.slice(230, 300);
      for (const { mine, shown } of still) expect(Math.hypot(shown!.x - mine.x, shown!.z - mine.z), `${way.x} ${way.z}`).toBeLessThan(0.12);
      expect(messages).toBeLessThan(25);
    }
  });

  it('stops where he is when no more is heard of him on his way, still crouched if he was', () => {
    const free = boundless(big);
    const running = { ...stateOf(start, STILL, big), goX: -1, vx: -5, pace: 'sprint' as const };
    for (const crouch of [false, true]) {
      let o = otherAt({ ...running, crouch }, free, people.man);
      const xs: number[] = [];
      for (let i = 0; i < 180; i++) {
        o = otherMoved(o, free, big, 1 / 60, 1, false, false);
        xs.push(o.m.x);
      }
      expect(xs[40]! - xs[50]!).toBeGreaterThan(0.1);
      expect(xs[120]).toBe(xs[179]);
      expect(o.m.crouched).toBe(crouch);
      expect(otherTold(o, running, free).quiet).toBe(0);
    }
  });

  it('is put where he is when that is too far to walk, as when another comes in his place', () => {
    const free = boundless(big);
    let o = otherAt(stateOf(start, STILL, big), free, people.man);
    const there = { ...stateOf(start, STILL, big), x: 3 };
    o = otherTold(o, there, free);
    expect(otherMoved(o, free, big, 1 / 60, 1, false, false).shown.x).toBe(3);
    o = otherTold(o, { ...there, x: 3.3 }, free);
    const near = otherMoved(o, free, big, 1 / 60, 1, false, false).shown.x;
    expect(near).toBeGreaterThan(3);
    expect(near).toBeLessThan(3.1);
  });

  it('is the one their player picked, at once when they pick the other', () => {
    const free = boundless(big);
    const [man, woman] = (['man', 'woman'] as const).map((f) => stateOf(start, STILL, big, f)) as [CharacterState, CharacterState];
    expect(clientEvents['character:move'].safeParse({ planetId: 1, state: woman }).success).toBe(true);
    expect(worthSaying(man, woman, 80)).toBe(true);
    const o = otherAt(man, free, people.man);
    expect(o.w.model).toBe(people.man);
    expect(otherTold(o, woman, free, people.woman).w.model).toBe(people.woman);
  });

  it('climbs there as on his own page: up the side of the ramp, waiting on it, along it and over', () => {
    const at = standing({ x: -1.95, y: 0, z: 3 }, Math.PI / 2);
    const up = { ...go(1, 0), jump: true };
    const { frames, messages } = play([[STILL, 0.3], [up, 0.3], [STILL, 2], [go(0, 1), 1], [STILL, 0.5], [go(1, 0), 1.6], [STILL, 1]], big, big, at);
    const kinds = new Set(frames.map((f) => f.shown?.act?.kind));
    expect(kinds.has('over')).toBe(true);
    expect(frames.some((f) => f.shown?.act?.clings)).toBe(true);
    const last = frames.at(-1)!;
    expect(last.mine.act).toBeNull();
    expect(last.mine.x).toBeGreaterThan(-1.1);
    expect(last.shown!.y).toBeCloseTo(last.mine.y, 1);
    expect(Math.hypot(last.shown!.x - last.mine.x, last.shown!.z - last.mine.z)).toBeLessThan(0.15);
    expect(messages).toBeLessThan(30);
  });
});

describe('who is here', () => {
  it('follows the server: all of them, those who change, those gone; nothing of another planet', () => {
    const state = stateOf(standing(standAt(big, 1, 5)), STILL, big);
    let changes = 0;
    const stop = onOthers(() => changes++);
    takeCharacters({ planetId: 1, all: true, characters: [{ id: 'a', state }, { id: 'b', state }] }, 1);
    expect(otherIds()).toEqual(['a', 'b']);
    const before = otherNews('a')!.news;
    takeCharacters({ planetId: 1, all: false, characters: [{ id: 'a', state: { ...state, x: 2 } }] }, 1);
    expect(otherNews('a')!.state.x).toBe(2);
    expect(otherNews('a')!.news).toBeGreaterThan(before);
    // (The list itself is the same: nothing to render again.)
    expect(changes).toBe(1);
    takeCharacters({ planetId: 2, all: true, characters: [] }, 1);
    expect(otherIds()).toEqual(['a', 'b']);
    takeCharacters({ planetId: 1, all: false, characters: [{ id: 'a', state: null }, { id: 'c', state }] }, 1);
    expect(otherIds()).toEqual(['b', 'c']);
    forgetOthers();
    expect(otherIds()).toEqual([]);
    stop();
  });

  it('keeps one the vortex has a moment more, standing still, whatever the server says meanwhile', () => {
    vi.useFakeTimers();
    const state = { ...stateOf(standing(standAt(big, 1, 5)), STILL, big), vx: 3, goX: 1 };
    const tell = (it: typeof state | null) => takeCharacters({ planetId: 1, all: false, characters: [{ id: 'a', state: it }] }, 1);
    tell(state);
    catchOthers(['a', 'nobody'], 50);
    tell(null);
    expect(otherIds()).toEqual(['a']);
    expect(otherNews('a')).toMatchObject({ caught: 50, state: { x: state.x, vx: 0, goX: 0 } });
    vi.advanceTimersByTime(1000);
    expect(otherIds()).toEqual([]);
    tell(state);
    expect(otherNews('a')!.caught).toBeUndefined();
    forgetOthers();
    vi.useRealTimers();
  });
});
