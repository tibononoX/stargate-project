// The two gates' page dials by the game's own rules (src/tuner/dialler.ts).
import { seededAddress, type GateState } from '@stargate/shared';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Dialler } from '../src/tuner/dialler.ts';

vi.mock('../src/lib/store.ts', () => ({ serverNow: () => Date.now(), useStore: { getState: () => ({ settings: {} }) } }));
vi.mock('../src/lib/audio.ts', () => ({ audio: { setVolume: vi.fn(), play: vi.fn(), setLoops: vi.fn(), playRoll: vi.fn(), stopRoll: vi.fn() } }));

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

describe('the dialler', () => {
  it.each(['earth', 'dhd'] as const)('dials a whole address, opens the gate and shuts it (%s)', async (mode) => {
    const seen: GateState[] = [];
    const dialler = new Dialler(mode, (g) => seen.push(g));
    dialler.dial();
    await vi.advanceTimersByTimeAsync(120_000);
    expect(dialler.gate.phase).toBe('open');
    const phases = new Set(seen.map((g) => g.phase));
    for (const p of ['encoding', 'sealing', 'opening'] as const) expect(phases).toContain(p);
    // (Only as Earth does is the ring seen to turn.)
    expect(seen.some((g) => g.phase === 'encoding' && g.ring.durationMs > 0)).toBe(mode === 'earth');
    dialler.close();
    await vi.advanceTimersByTimeAsync(60_000);
    expect(dialler.gate.phase).toBe('idle');
    dialler.dispose();
  });

  it("dials from another world, by its own point of origin (the free camera's)", async () => {
    const { poo, address } = seededAddress(3000);
    const dialler = new Dialler('dhd', () => undefined, poo, address);
    dialler.dial();
    await vi.advanceTimersByTimeAsync(60_000);
    expect(dialler.gate.phase).toBe('open');
    expect(dialler.gate.dialed.at(-1)).toBe(poo);
    dialler.dispose();
  });

  it('stops half way, and works the iris', async () => {
    const dialler = new Dialler('dhd', () => undefined);
    dialler.dial();
    await vi.advanceTimersByTimeAsync(2500);
    expect(dialler.gate.chevrons).toBeGreaterThan(0);
    dialler.close();
    dialler.iris();
    expect(dialler.gate.iris?.closed).toBe(true);
    await vi.advanceTimersByTimeAsync(60_000);
    expect(dialler.gate.phase).toBe('idle');
    dialler.dispose();
  });
});
