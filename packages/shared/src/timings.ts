// Every duration of the dial sequence, in milliseconds. The values are the old app's `await timeout(ms)`
// chains (legacy/frontend/src/components/stargate/Stargate.jsx and Dhd.jsx), added up where the server
// only needs the total. The web app uses the same numbers to place animations inside a step.

export interface Timings {
  /** Ring roll time per glyph slot travelled (production's VITE_GATE_ROLL_SPEED). */
  readonly rollMsPerSlot: number;

  /** EARTH mode, one glyph: after the ring stops, the chevron engages, lights, then releases. */
  readonly earthEncode: {
    /** `earthChev` sound, played this long before the roll ends. */
    readonly soundBeforeRollEnd: number;
    /** Top chevron moves down. */
    readonly engageAfterRoll: number;
    /** Chevron lights up (and the destination may be recognised). */
    readonly litAfterRoll: number;
    /** Top chevron back up: the next glyph can be pressed. */
    readonly doneAfterRoll: number;
  };
  /** DHD mode, one glyph: press sound, then the chevron lights. */
  readonly dhdEncode: number;

  /** EARTH mode, lock accepted: `earthLock` sound, the destination locks after `destDelay`, ready after `total`. */
  readonly earthLock: { readonly destDelay: number; readonly total: number };
  /** EARTH mode, lock refused: `earthLockFail` animation before the red button answers again. */
  readonly earthLockFail: number;
  /** DHD mode, lock accepted: `dhdLock` sound on both gates and ready after this. */
  readonly dhdLock: number;

  /**
   * Red button to the `gateOpen` sound (part of `open`): 150 ms for every page to have it ready (one busy reading the message
   * would start it late, behind the picture), then the wormhole's first flecks, a little before it (the owner's timing, 2026-12-07).
   */
  readonly openSound: number;
  /**
   * Red button to the wormhole formed; then its unstable vortex bursts out and is drawn back in, for `kawoosh` (the
   * `gateOpen` sound's second boom, and the moment its highs are cut): only then is the wormhole open, for people to step
   * through (the owner's rule, 2026-12-07). What it looks like meanwhile, and when exactly: web lib/vortex.ts.
   */
  readonly open: number;
  readonly kawoosh: number;
  /** `gateClose` sound to the gate going dark. */
  readonly close: number;
  /** `dialFail` sound before the gate resets. */
  readonly fail: number;
  /** When resetting with a roll home, `chevEnd` plays this long before the roll ends. */
  readonly chevEndBeforeRollEnd: number;

  readonly irisClose: number;
  readonly irisOpen: number;

  /** Blocked by an iris: wormhole sound, then the death sound after this, then the iris hit after `irisHit`. */
  readonly travelDeath: number;
  readonly irisHit: number;

  /**
   * EARTH auto-dial: the first glyph this long after the red button, each next one this long after the
   * previous chevron locked (the live app polled at these intervals).
   */
  readonly autoDialFirst: number;
  readonly autoDialNext: number;

  /** Dialling started but no lock: reset after this long without progress. */
  readonly idleDialTimeout: number;
  /** Locked but the red button wasn't pressed. */
  readonly lockedTimeout: number;
  /** Safety net on the destination side of a lock (fires at the same moment as `lockedTimeout` in EARTH mode). */
  readonly inboundLockedTimeout: number;
  /** A wormhole closes on its own after this. */
  readonly wormholeMax: number;
}

export const TIMINGS: Timings = {
  rollMsPerSlot: 330,
  earthEncode: {
    soundBeforeRollEnd: 50,
    engageAfterRoll: -50 + 420,
    litAfterRoll: -50 + 420 + 300 + 500,
    doneAfterRoll: -50 + 420 + 300 + 500 + 250 + 300,
  },
  dhdEncode: 300,
  earthLock: { destDelay: 400, total: 400 + 600 + 200 },
  earthLockFail: 400 + 600,
  dhdLock: 800,
  openSound: 150 + 230,
  open: 150 + 230 + 1230,
  kawoosh: 2360,
  close: 2400 + 500,
  fail: 1200,
  chevEndBeforeRollEnd: 200,
  irisClose: 2600,
  irisOpen: 2800,
  travelDeath: 100,
  irisHit: 500,
  autoDialFirst: 1400,
  autoDialNext: 1000,
  idleDialTimeout: 30_000,
  lockedTimeout: 15_000,
  inboundLockedTimeout: 15_800,
  wormholeMax: 38 * 60_000,
};
