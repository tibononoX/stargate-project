// The two gates' page dials by the game's own rules (src/tuner/dialler.ts).
import { glyphByLetter, seededAddress, type GateState } from '@stargate/shared';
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

  it("is dialled by hand, a key at a time, among the address book's gates, by the game's rules (Play in 3D's)", async () => {
    const here = { id: 0, ...seededAddress(3000), dialMode: 'dhd', hasIris: false } as const;
    const chulak = { id: 9, address: 'IBWOkT', poo: 7, dialMode: 'dhd', hasIris: false } as const;
    const seen: GateState[] = [];
    const dialler = new Dialler('dhd', (g) => seen.push(g), here.poo, here.address);
    dialler.among(here, [chulak]);
    expect(dialler.gate).toMatchObject({ planetId: 0, phase: 'idle' });
    const press = async (letters: string) => {
      for (const l of letters) {
        expect(dialler.press(glyphByLetter(l)!.id).kind, l).toBe('done');
        await vi.advanceTimersByTimeAsync(500);
      }
    };
    expect(dialler.red()).toEqual({ kind: 'ignored', reason: 'nothing_dialed' });
    await press('IBW');
    // The same symbol twice, or a second one while the first is taken in: nothing.
    expect(dialler.press(glyphByLetter('B')!.id)).toEqual({ kind: 'ignored', reason: 'repeated_glyph' });
    expect(dialler.gate).toMatchObject({ phase: 'dialing', chevrons: 3, peer: 9 });
    await press('OkT');
    dialler.press(here.poo);
    await vi.advanceTimersByTimeAsync(1500);
    expect(dialler.gate).toMatchObject({ phase: 'locked', peer: 9 });
    expect(dialler.red().kind).toBe('done');
    await vi.advanceTimersByTimeAsync(10_000);
    expect(dialler.gate).toMatchObject({ phase: 'open', peer: 9 });
    // Its red button shuts it; pressed before it has locked, it gives the dialling up.
    dialler.red();
    await vi.advanceTimersByTimeAsync(20_000);
    expect(dialler.gate.phase).toBe('idle');
    await press('IB');
    dialler.red();
    await vi.advanceTimersByTimeAsync(5000);
    expect(dialler.gate).toMatchObject({ phase: 'idle', dialed: [] });
    // No gate there: it answers nobody.
    await press('aGOfLd');
    dialler.press(here.poo);
    expect(dialler.gate).toMatchObject({ phase: 'failed', peer: null });
    dialler.red();
    await vi.advanceTimersByTimeAsync(5000);
    // By itself, to the address it is given; a key pressed takes it from there.
    dialler.dial(`IBWOkT${'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'.split('').find((l) => glyphByLetter(l)?.id === here.poo)}`);
    await vi.advanceTimersByTimeAsync(2100);
    expect(dialler.gate).toMatchObject({ phase: 'dialing', chevrons: 2 });
    dialler.press(glyphByLetter('W')!.id);
    await vi.advanceTimersByTimeAsync(5000);
    expect(dialler.gate.dialed).toHaveLength(3);
    dialler.dispose();
  });

  it('is open from the gate one comes out of, until that gate shuts it; then dials back (Play in 3D: camera/voyage.ts)', async () => {
    const here = { id: 4, address: 'IBWOkT', poo: 7, dialMode: 'dhd', hasIris: false } as const;
    const from = { id: 9, ...seededAddress(3000), dialMode: 'earth', hasIris: true } as const;
    const seen: GateState[] = [];
    const dialler = new Dialler('dhd', (g) => seen.push(g), here.poo, here.address);
    dialler.among(here, [from]);
    dialler.openFrom(from);
    // (Nothing of its opening is seen: it was dialled a while ago. All its symbols are in.)
    expect(dialler.gate).toMatchObject({ planetId: 4, phase: 'open', direction: 'inbound', peer: 9, chevrons: 6 });
    expect(seen.at(-1)).toEqual(dialler.gate);
    await vi.advanceTimersByTimeAsync(20_000);
    expect(dialler.gate).toMatchObject({ phase: 'open', direction: 'inbound' });
    dialler.shutFrom();
    expect(dialler.gate.phase).toBe('closing');
    await vi.advanceTimersByTimeAsync(20_000);
    expect(dialler.gate.phase).toBe('idle');
    // (Nothing is shut that was not open so: not one's own wormhole.)
    dialler.dial(`${from.address}${'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'.split('').find((l) => glyphByLetter(l)?.id === here.poo)}`);
    await vi.advanceTimersByTimeAsync(30_000);
    expect(dialler.gate).toMatchObject({ phase: 'open', direction: 'outbound', peer: 9 });
    dialler.shutFrom();
    expect(dialler.gate.phase).toBe('open');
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
