// The audio manager's buses (lib/audio.ts): the gate's sounds at their own, lower level; the page's own at theirs.
import { describe, expect, it } from 'vitest';
import { GATE_LEVEL, busOf } from '../src/lib/audio.ts';
import { CHAT_NOTIFICATION } from '../src/lib/sounds.ts';

describe('the buses', () => {
  it("plays the gate's sounds at a fifth of their recorded level (the owner's: halved, then halved again), the chat's bell at its own", () => {
    expect(GATE_LEVEL).toBeCloseTo(0.2, 9);
    for (const key of ['stargate/gateOpen', 'stargate/chev_usual_1', 'dhd/dhd_usual_1', 'alarms/offworld']) expect(busOf(key), key).toBe('gate');
    expect(busOf(CHAT_NOTIFICATION)).toBe('ui');
  });
});
