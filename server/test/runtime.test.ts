import { TIMINGS, glyphByLetter, type PlanetInfo } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { GateRuntime, type Clock } from '../src/realtime/gateRuntime.js';
import { TokenBucket } from '../src/realtime/rateLimit.js';

/** A clock whose timers only run when the test moves time. */
function fakeClock() {
  let now = 0;
  let timers: { at: number; fn: () => void; id: number }[] = [];
  let ids = 0;
  const clock: Clock = {
    now: () => now,
    setTimeout: (fn, ms) => {
      const id = ++ids;
      timers.push({ at: now + ms, fn, id });
      return id;
    },
    clearTimeout: (id) => {
      timers = timers.filter((t) => t.id !== id);
    },
  };
  return {
    clock,
    pending: () => timers.map((t) => t.at),
    advance(ms: number) {
      const end = now + ms;
      for (;;) {
        const next = timers.filter((t) => t.at <= end).sort((a, b) => a.at - b.at)[0];
        if (!next) break;
        timers = timers.filter((t) => t !== next);
        now = next.at;
        next.fn();
      }
      now = end;
    },
  };
}

const ABYDOS: PlanetInfo = { id: 2, address: 'aGOfLd', poo: 40, dialMode: 'dhd', hasIris: false };
const OTHER: PlanetInfo = { id: 4, address: 'MNOPQR', poo: 19, dialMode: 'dhd', hasIris: false };
const planets = new Map([ABYDOS, OTHER].map((p) => [p.id, p]));

describe('GateRuntime', () => {
  it('keeps one timer, at the next deadline, and runs the engine when it fires', () => {
    const time = fakeClock();
    const steps: string[] = [];
    const runtime = new GateRuntime(planets, (result) => steps.push(result.changed.join(',')), { clock: time.clock });
    runtime.apply({ type: 'pressGlyph', planetId: ABYDOS.id, glyph: glyphByLetter('M')!.id });
    expect(time.pending()).toEqual([TIMINGS.dhdEncode]);
    time.advance(TIMINGS.dhdEncode);
    expect(runtime.gate(ABYDOS.id)).toMatchObject({ phase: 'dialing', chevrons: 1 });
    // Next deadline: the 30 s idle timeout. Only one timer is ever pending.
    expect(time.pending()).toEqual([TIMINGS.idleDialTimeout]);
    time.advance(TIMINGS.idleDialTimeout - TIMINGS.dhdEncode);
    expect(runtime.gate(ABYDOS.id)?.phase).toBe('failing');
    time.advance(TIMINGS.fail);
    expect(runtime.gate(ABYDOS.id)?.phase).toBe('idle');
    expect(time.pending()).toEqual([]);
    expect(steps.length).toBeGreaterThanOrEqual(3);
  });

  it('stops scheduling once stopped', () => {
    const time = fakeClock();
    const runtime = new GateRuntime(planets, () => {}, { clock: time.clock });
    runtime.apply({ type: 'pressGlyph', planetId: ABYDOS.id, glyph: glyphByLetter('M')!.id });
    runtime.stop();
    expect(time.pending()).toEqual([]);
  });

  it('dials planets added after it started', () => {
    const time = fakeClock();
    const runtime = new GateRuntime(new Map([[ABYDOS.id, ABYDOS]]), () => {}, { clock: time.clock });
    expect(runtime.gate(OTHER.id)).toBeUndefined();
    runtime.setPlanets(planets);
    expect(runtime.gate(OTHER.id)?.phase).toBe('idle');
  });
});

describe('TokenBucket', () => {
  it('allows a burst, then refills over time', () => {
    let now = 0;
    const bucket = new TokenBucket(3, 1, () => now);
    expect([bucket.take(), bucket.take(), bucket.take(), bucket.take()]).toEqual([true, true, true, false]);
    now = 1000;
    expect([bucket.take(), bucket.take()]).toEqual([true, false]);
    now = 60_000;
    expect([bucket.take(), bucket.take(), bucket.take(), bucket.take()]).toEqual([true, true, true, false]);
  });
});
