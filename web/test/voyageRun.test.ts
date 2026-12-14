// The tunnel's thread (src/tuner/camera/voyageRun.ts): what it says of a trip as it draws it, for its sound (lib/wormhole/tunnelSound.ts). Nothing drawn here.
import { describe, expect, it, vi } from 'vitest';
import { VoyageRun, type FromVoyage } from '../src/tuner/camera/voyageRun.ts';

/** The thread's beats, run by hand. */
const beats = vi.hoisted(() => new Set<(now: number) => void>());
vi.mock('../src/lib/frameClock.ts', () => ({ onBeat: (f: (now: number) => void) => (beats.add(f), () => void beats.delete(f)), setFrameLimit: () => undefined }));
vi.mock('../src/lib/wormhole/glWormhole.ts', () => ({ WormholeRenderer: class { ready = true; failed = false; white() {} setPicture() {} draw() {} } }));

type Heard = Extract<FromVoyage, { kind: 'heard' }>;

describe('a trip drawn', () => {
  it('says where it is several times a second, and at once when it knows its end', () => {
    const said: FromVoyage[] = [];
    const run = new VoyageRun((m) => said.push(m));
    let now = 1000;
    const on = (seconds: number) => {
      for (const until = now + seconds * 1000; now < until; now += 1000 / 60) for (const beat of [...beats]) beat(now);
    };
    const heard = () => said.filter((m): m is Heard => m.kind === 'heard');
    run.take({ kind: 'canvas', canvas: {} as OffscreenCanvas });
    run.take({ kind: 'go', from: 'IBWOkT', to: 'aGOfLd', expected: 8, calm: false, size: { width: 100, height: 50, dpr: 1 }, fps: 60 });
    // (All white till one's last view is there: no trip yet, nothing to hear.)
    on(0.1);
    expect(heard()).toEqual([]);
    run.take({ kind: 'picture', picture: null });
    const began = now;
    on(4);
    const first = heard();
    expect(first[0]).toMatchObject({ at: 0, when: performance.timeOrigin + began, white: null });
    expect(first.length).toBeGreaterThan(15);
    expect(first.length).toBeLessThan(40);
    // (Each moment with when it was drawn, on the computer's clock.)
    for (const m of first) {
      expect(m.when - performance.timeOrigin - began).toBeCloseTo(m.at * 1000, 3);
      expect(m.white).toBeNull();
      // (And the stars closing in, for their sound: when the first comes once it is sure, when the tube closes again after them.)
      expect([typeof m.first === 'number' || m.first === null, m.closes]).toEqual([true, null]);
    }
    run.take({ kind: 'ready' });
    on(0.02);
    const ends = heard().at(-1)!;
    expect(ends.white).toBeGreaterThan(8);
    expect(ends.at).toBeLessThan(4.1);
    // (Till it is over, as long as its way's turns make it: past the white it said, by the white held and the way out of it.)
    on(ends.white! - ends.at + 2);
    const whole = said.map((m) => m.kind).filter((k) => k !== 'heard');
    expect(whole).toEqual(['can', 'hidden', 'white', 'out', 'over']);
    // (All white when it said it would be.)
    const white = heard().find((m) => m.at >= ends.white!)!;
    expect(Math.abs(white.white! - ends.white!)).toBeLessThan(0.08);
    expect(beats.size).toBe(0);
  });
});
