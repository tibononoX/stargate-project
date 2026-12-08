// What happens at the gate, told to the player (lib/gateAlert.ts), and the SGC's warning light (lib/glWarning.ts).
import { restingGate, type GateState } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { gateAlert, pageAlert, warningOf } from '../src/lib/gateAlert.ts';
import { BEAM, REST, TURN } from '../src/lib/glWarning.ts';
import { loopsFor } from '../src/lib/sounds.ts';

const PLANETS = [{ id: 1, name: 'Earth' }, { id: 2, name: 'Abydos' }] as Planet[];
const gate: GateState = restingGate({ id: 1, address: 'bZEjKc', poo: 1, dialMode: 'earth', hasIris: true });
const at = (patch: Partial<GateState>) => gateAlert({ ...gate, ...patch }, PLANETS);

describe("the gate's alerts", () => {
  it('say nothing while nothing happens, nor as a gate that dialled in closes', () => {
    expect(gateAlert(null, PLANETS)).toBeNull();
    expect(at({})).toBeNull();
    for (const phase of ['closing', 'failing', 'resetting'] as const) expect(at({ direction: 'inbound', phase })).toBeNull();
    for (const phase of ['dialing', 'encoding', 'locked', 'opening'] as const) expect(at({ direction: 'outbound', phase, peer: 2 })).toBeNull();
  });

  it("count a far gate's chevrons, the seventh once it has locked, as one thing that happens", () => {
    const steps = [at({ direction: 'inbound', phase: 'dialing', chevrons: 1 }), at({ direction: 'inbound', phase: 'dialing', chevrons: 6 }), at({ direction: 'inbound', phase: 'locked', chevrons: 6 }), at({ direction: 'inbound', phase: 'opening', chevrons: 6 })];
    expect(steps.map((a) => a?.chevrons)).toEqual([1, 6, 7, 7]);
    expect(new Set(steps.map((a) => a?.key)).size).toBe(1);
    expect(steps.every((a) => a?.stays)).toBe(true);
  });

  it('say what one can do', () => {
    const open = { phase: 'open', peer: 2 } as const;
    expect(at({ ...open, direction: 'inbound' })).toMatchObject({ text: 'Incoming wormhole', note: "One way: you can't enter", stays: false });
    expect(at({ ...open, direction: 'outbound' })).toMatchObject({ text: 'Wormhole to Abydos', note: 'Click the gate to travel', stays: false });
    expect(gateAlert({ ...gate, ...open, direction: 'outbound' }, PLANETS, true)?.note).toBe('Tap the gate to travel');
    expect(at({ ...open, direction: 'outbound', iris: { closed: true, movingUntil: null } })?.note).toBe('The iris is shut');
    expect(at({ ...open, direction: 'outbound', peer: 99 })?.text).toBe('Wormhole to an unknown planet');
    expect(at({ aborting: true, direction: 'outbound', phase: 'encoding' })).toMatchObject({ text: 'Dialling aborted', tone: 'abort' });
  });
});

describe('what is told', () => {
  it('is one thing at a time: the connection, the gate, then a planet still to make, which comes up once', () => {
    const open = at({ direction: 'outbound', phase: 'open', peer: 2 });
    expect(pageAlert('offline', open, true)?.text).toBe('Connection lost');
    expect(pageAlert('online', open, true)).toBe(open);
    expect(pageAlert('online', null, true)).toMatchObject({ action: 'Create it', once: true });
    expect(pageAlert('online', null, false)).toBeNull();
  });
});

describe("the SGC's warning light", () => {
  it('is there while its alarm sounds, low once the wormhole lights the room', () => {
    for (const direction of ['inbound', 'outbound'] as const)
      for (const phase of ['idle', 'dialing', 'locked', 'opening', 'open', 'closing', 'resetting'] as const) {
        const g = { ...gate, direction, phase };
        expect(warningOf(g) > 0, `${direction} ${phase}`).toBe(loopsFor(g, true).some((l) => l.includes('offworld')));
      }
    expect(warningOf({ ...gate, direction: 'inbound', phase: 'open' })).toBeLessThan(warningOf({ ...gate, direction: 'inbound', phase: 'dialing' }));
  });

  it('is safe for photosensitive players: slow, its brightness hardly moving, never a saturated red', () => {
    // WCAG: no more than three flashes a second; a flash is a change of 10 % of the brightest there is. Two lamps, each passing once a turn.
    expect((2 * 1000) / TURN).toBeLessThan(1);
    const linear = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
    const bright = ([r, g, b]: readonly number[]) => 0.2126 * linear(r!) + 0.7152 * linear(g!) + 0.0722 * linear(b!);
    expect(Math.abs(bright(BEAM) - bright(REST))).toBeLessThan(0.1);
    expect(BEAM[0] / (BEAM[0] + BEAM[1] + BEAM[2])).toBeLessThan(0.8);
  });
});
