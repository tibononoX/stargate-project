// What the gate art shows, worked out from the server's gate state and clock. The live app kept these as
// flags in its reducer (locking, lockChev, destLock, irisAnim); here they come from the phase and the time
// spent in it, with the same timings (packages/shared/src/timings.ts).
import { TIMINGS, type DialMode, type GateState, type Timings } from '@stargate/shared';

export type LockChevron = {
  /** The top chevron is pulled in (the glyph being locked, or the final lock). */
  locking: boolean;
  /** The top chevron is lit. */
  lit: boolean;
};

const LINKED = new Set(['locked', 'opening', 'open', 'closing']);

/** The top chevron at server time `now`. */
export function lockChevron(gate: GateState | null, dialMode: DialMode, now: number, t: Timings = TIMINGS): LockChevron {
  if (!gate) return { locking: false, lit: false };
  const elapsed = now - gate.since;
  const earth = dialMode === 'earth' && gate.direction === 'outbound';

  if (gate.phase === 'encoding' && earth) {
    // Roll, then the chevron engages, lights, releases (Stargate.jsx handleInput).
    const afterRoll = elapsed - gate.ring.durationMs;
    const e = t.earthEncode;
    const release = e.litAfterRoll + 250;
    return {
      locking: afterRoll >= e.engageAfterRoll && afterRoll < release,
      lit: afterRoll >= e.engageAfterRoll + 300 && afterRoll < e.doneAfterRoll,
    };
  }
  if (gate.phase === 'sealing') {
    // EARTH: pulled in for 1 s, lit after 400 ms (lockDest). DHD: lit when the lock sound plays.
    if (earth) return { locking: elapsed < t.earthLockFail, lit: elapsed >= t.earthLock.destDelay };
    return { locking: false, lit: elapsed >= t.dhdLock };
  }
  if (gate.phase === 'failed' && earth) return { locking: true, lit: false };
  return { locking: false, lit: LINKED.has(gate.phase) };
}

/** Whether the art needs redrawing soon: a timed step is running. */
export function animating(gate: GateState | null, now: number): boolean {
  if (!gate) return false;
  if (gate.until !== null && now < gate.until) return true;
  return now < gate.ring.startedAt + gate.ring.durationMs;
}

export function wormholeVisible(gate: GateState | null): boolean {
  return gate !== null && (gate.phase === 'open' || gate.phase === 'closing');
}
