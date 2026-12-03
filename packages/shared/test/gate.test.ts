import { describe, expect, it } from 'vitest';
import { EMPTY_WORLD, TIMINGS, glyphByLetter, nextWakeAt, ringAngle, ringAngleAt, step } from '../src/index.js';
import { ABYDOS, EARTH, P4, P5, PLANETS, Sim, TOLLAN, toAbydosFromEarth, toEarthFromAbydos } from './fixtures.js';

const angleOf = (letter: string) => ringAngle(glyphByLetter(letter)!);

/** Abydos (DHD mode) dials Earth up to a lock, ready for the red button. */
function lockAbydosToEarth(sim: Sim): void {
  sim.dial(ABYDOS.id, toEarthFromAbydos);
  expect(sim.gate(ABYDOS.id).phase).toBe('locked');
}

describe('DHD mode', () => {
  it('lights a chevron 300 ms after each press, with the press and chevron sounds', () => {
    const sim = new Sim();
    expect(sim.press(ABYDOS.id, 'b').outcome).toEqual({ kind: 'done' });
    expect(sim.gate(ABYDOS.id)).toMatchObject({ phase: 'encoding', direction: 'outbound', chevrons: 0 });
    expect(sim.takeCues(ABYDOS.id)).toEqual(['dhdInput:1']);

    sim.advance(TIMINGS.dhdEncode - 1);
    expect(sim.gate(ABYDOS.id).chevrons).toBe(0);
    sim.advance(1);
    expect(sim.gate(ABYDOS.id)).toMatchObject({ phase: 'dialing', chevrons: 1 });
    expect(sim.takeCues(ABYDOS.id)).toEqual(['dhdChev:1']);
  });

  it('shows the chevrons on the destination as soon as only one planet matches', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, 'bZE');
    // "b" already matches only Earth.
    expect(sim.gate(ABYDOS.id).peer).toBe(EARTH.id);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'dialing', direction: 'inbound', peer: ABYDOS.id, chevrons: 3 });
    expect(sim.takeCues(EARTH.id)).toEqual(['dhdChev:1', 'dhdChev:2', 'dhdChev:3']);
  });

  it('locks with the point of origin, on both gates, then opens and closes them together', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, EARTH.address);
    sim.clearCues();

    sim.press(ABYDOS.id, 'n');
    expect(sim.gate(ABYDOS.id).phase).toBe('sealing');
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'locked', direction: 'inbound', chevrons: 6, peer: ABYDOS.id });
    sim.settle(ABYDOS.id);
    expect(sim.gate(ABYDOS.id)).toMatchObject({ phase: 'locked', chevrons: 6, peer: EARTH.id });
    expect(sim.takeCues(ABYDOS.id)).toEqual(['dhdInput:7', 'dhdLock']);
    expect(sim.takeCues(EARTH.id)).toEqual(['dhdLock']);

    sim.red(ABYDOS.id);
    expect(sim.gate(ABYDOS.id).phase).toBe('opening');
    expect(sim.gate(EARTH.id).phase).toBe('opening');
    sim.advance(TIMINGS.open);
    expect(sim.gate(ABYDOS.id).phase).toBe('open');
    expect(sim.gate(EARTH.id).phase).toBe('open');
    expect(sim.takeCues(ABYDOS.id)).toEqual(['dhdOpen', 'gateOpen']);
    expect(sim.takeCues(EARTH.id)).toEqual(['gateOpen']);

    sim.red(ABYDOS.id);
    expect(sim.gate(EARTH.id).phase).toBe('closing');
    sim.advance(TIMINGS.close);
    expect(sim.gate(ABYDOS.id).phase).toBe('idle');
    expect(sim.gate(EARTH.id).phase).toBe('idle');
    expect(sim.takeCues(ABYDOS.id)).toEqual(['gateClose', 'chevEnd']);
    expect(sim.takeCues(EARTH.id)).toEqual(['gateClose', 'chevEnd']);
    // Nothing left to remember: the world is empty again.
    expect(sim.world.gates).toEqual({});
    expect(nextWakeAt(sim.world)).toBeNull();
  });

  it('refuses a glyph twice, an exclusive glyph from another planet, and presses while encoding', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, 'M');
    expect(sim.press(ABYDOS.id, 'M').outcome).toEqual({ kind: 'ignored', reason: 'repeated_glyph' });
    expect(sim.press(ABYDOS.id, 'A').outcome).toEqual({ kind: 'ignored', reason: 'not_on_dhd' });
    sim.press(ABYDOS.id, 'N');
    expect(sim.press(ABYDOS.id, 'O').outcome).toEqual({ kind: 'ignored', reason: 'busy' });
    expect(sim.send({ type: 'pressGlyph', planetId: ABYDOS.id, glyph: 99 }).outcome).toEqual({
      kind: 'ignored',
      reason: 'unknown_glyph',
    });
    expect(sim.send({ type: 'pressGlyph', planetId: 999, glyph: 1 }).outcome).toEqual({
      kind: 'ignored',
      reason: 'unknown_planet',
    });
  });

  it("can't dial an unreachable planet: its address holds our point of origin", () => {
    const sim = new Sim();
    // P6 is BCDHIJ and Tollan's point of origin is B: the 7th press would repeat B.
    sim.dial(TOLLAN.id, 'BCDHIJ');
    expect(sim.press(TOLLAN.id, 'B').outcome).toEqual({ kind: 'ignored', reason: 'repeated_glyph' });
  });
});

describe('EARTH mode', () => {
  it('rolls the ring to each glyph, at 330 ms per slot, before the chevron locks', () => {
    const sim = new Sim();
    expect(sim.gate(EARTH.id).ring.to).toBe(0);
    sim.press(EARTH.id, 'a'); // glyph 27: 13 slots from glyph 1
    const roll = 13 * TIMINGS.rollMsPerSlot;
    const gate = sim.gate(EARTH.id);
    expect(gate.ring).toEqual({ from: 0, to: angleOf('a'), startedAt: 0, durationMs: roll });
    expect(gate.litAt).toBe(roll + TIMINGS.earthEncode.litAfterRoll);
    expect(gate.until).toBe(roll + TIMINGS.earthEncode.doneAfterRoll);
    expect(sim.cues).toEqual([{ planetId: EARTH.id, name: 'earthChev', at: roll - 50, audience: 'planet' }]);

    sim.advance(roll + TIMINGS.earthEncode.litAfterRoll);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'encoding', chevrons: 1 });
    expect(sim.press(EARTH.id, 'G').outcome).toEqual({ kind: 'ignored', reason: 'busy' });
    sim.advance(TIMINGS.earthEncode.doneAfterRoll - TIMINGS.earthEncode.litAfterRoll);
    expect(sim.gate(EARTH.id).phase).toBe('dialing');
    // Earth's own chevrons make no DHD sound.
    expect(sim.takeCues(EARTH.id)).toEqual(['earthChev']);
  });

  it('rolls to the point of origin, then locks with earthLock', () => {
    const sim = new Sim();
    sim.dial(EARTH.id, ABYDOS.address);
    sim.clearCues();
    const before = sim.gate(EARTH.id).ring.to;
    sim.press(EARTH.id, 'A');
    const roll = Math.round((before / (360 / 39)) * TIMINGS.rollMsPerSlot);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'locking', until: sim.now + roll });
    expect(sim.gate(ABYDOS.id).phase).toBe('dialing'); // not claimed before the check

    sim.advance(roll);
    expect(sim.gate(EARTH.id).phase).toBe('sealing');
    expect(sim.gate(ABYDOS.id).phase).toBe('locked');
    sim.advance(TIMINGS.earthLock.total);
    expect(sim.gate(EARTH.id).phase).toBe('locked');
    expect(sim.takeCues(EARTH.id)).toEqual(['earthLock']);
    expect(sim.cues.filter((c) => c.planetId === ABYDOS.id)).toEqual([
      { planetId: ABYDOS.id, name: 'dhdLock', at: sim.now - TIMINGS.earthLock.total + TIMINGS.earthLock.destDelay, audience: 'planet' },
    ]);
  });

  it('a wrong point of origin fails the lock; the red button then resets and rolls home', () => {
    const sim = new Sim();
    sim.dial(EARTH.id, ABYDOS.address);
    sim.clearCues();
    sim.press(EARTH.id, 'B');
    sim.settle(EARTH.id);
    expect(sim.gate(EARTH.id).phase).toBe('failed');
    expect(sim.takeCues(EARTH.id)).toEqual(['earthLockFail']);
    // The destination keeps its preview until the gate resets, as in the old app.
    expect(sim.gate(ABYDOS.id).phase).toBe('dialing');

    sim.red(EARTH.id);
    expect(sim.gate(EARTH.id).phase).toBe('failing');
    const at = sim.gate(EARTH.id).ring.to;
    sim.advance(TIMINGS.fail);
    const reset = sim.gate(EARTH.id);
    expect(reset).toMatchObject({ phase: 'resetting', chevrons: 0, dialed: [], peer: null });
    expect(reset.ring).toMatchObject({ from: at, to: 0 });
    expect(sim.gate(ABYDOS.id).phase).toBe('idle');
    sim.settle(EARTH.id);
    expect(sim.gate(EARTH.id).phase).toBe('idle');
    expect(sim.takeCues(EARTH.id)).toEqual(['dialFail', 'chevEnd']);
    expect(sim.takeCues(ABYDOS.id)).toEqual(['chevEnd']);
    expect(sim.world.gates).toEqual({});
  });

  it('the red button mid-roll fails the dial and the ring rolls home from where it stopped', () => {
    const sim = new Sim();
    sim.press(EARTH.id, 'a');
    const roll = sim.gate(EARTH.id).ring.durationMs;
    sim.advance(roll / 2);
    sim.red(EARTH.id);
    const failing = sim.gate(EARTH.id);
    expect(failing.phase).toBe('failing');
    expect(failing.ring.from).toBeCloseTo(angleOf('a') / 2, 6);
    expect(failing.ring.durationMs).toBe(0);
    expect(failing.litAt).toBeNull();
    sim.advance(TIMINGS.fail);
    expect(sim.gate(EARTH.id).ring.durationMs).toBe(Math.round(roll / 2));
    sim.settle(EARTH.id);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'idle', chevrons: 0 });
  });
});

describe('links', () => {
  it('a busy destination fails the lock, and our chevrons never show on it', () => {
    const sim = new Sim();
    lockAbydosToEarth(sim);
    sim.clearCues();
    sim.dial(TOLLAN.id, EARTH.address);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'locked', peer: ABYDOS.id });
    expect(sim.takeCues(EARTH.id)).toEqual([]);
    sim.press(TOLLAN.id, 'B');
    expect(sim.gate(TOLLAN.id)).toMatchObject({ phase: 'failed', peer: null });
    expect(sim.gate(EARTH.id).peer).toBe(ABYDOS.id);
  });

  it('waits for a single match before picking a destination, and drops it when nothing matches', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, 'MNOP');
    expect(sim.gate(ABYDOS.id).peer).toBeNull();
    sim.dial(ABYDOS.id, 'Q');
    expect(sim.gate(ABYDOS.id).peer).toBe(P4.id);
    expect(sim.gate(P4.id)).toMatchObject({ phase: 'dialing', direction: 'inbound', chevrons: 5 });
    sim.clearCues();
    sim.dial(ABYDOS.id, 'Z');
    expect(sim.gate(ABYDOS.id).peer).toBeNull();
    expect(sim.gate(P4.id).phase).toBe('idle');
    expect(sim.takeCues(P4.id)).toEqual(['chevEnd']);
  });

  it('a lock takes over a gate that was dialling out, and clears that gate\'s own preview', () => {
    const sim = new Sim();
    sim.dial(P4.id, 'MNOPX'); // P4 is dialling P5
    expect(sim.gate(P5.id)).toMatchObject({ phase: 'dialing', direction: 'inbound', peer: P4.id });
    sim.dial(ABYDOS.id, P4.address + 'n');
    expect(sim.gate(P4.id)).toMatchObject({ phase: 'locked', direction: 'inbound', peer: ABYDOS.id, dialed: [] });
    expect(sim.gate(P5.id).phase).toBe('idle');
  });

  it('dialling out from a gate that shows an incoming preview cancels the preview', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, 'bZ');
    expect(sim.gate(EARTH.id).direction).toBe('inbound');
    expect(sim.press(EARTH.id, 'a').outcome).toEqual({ kind: 'done' });
    expect(sim.gate(EARTH.id)).toMatchObject({ direction: 'outbound', dialed: [glyphByLetter('a')!.id], chevrons: 0 });
    // Abydos keeps its destination; Earth stays busy dialling, so no more preview.
    sim.dial(ABYDOS.id, 'E');
    expect(sim.gate(ABYDOS.id).peer).toBe(EARTH.id);
    expect(sim.gate(EARTH.id).direction).toBe('outbound');
  });

  it('the inbound side ignores the red button, unless the player came through', () => {
    const sim = new Sim();
    lockAbydosToEarth(sim);
    expect(sim.red(EARTH.id).outcome).toEqual({ kind: 'ignored', reason: 'inbound' });
    sim.red(ABYDOS.id);
    sim.settle(ABYDOS.id);
    expect(sim.red(EARTH.id).outcome).toEqual({ kind: 'ignored', reason: 'inbound' });
    sim.red(EARTH.id, true);
    expect(sim.gate(EARTH.id).phase).toBe('closing');
    expect(sim.gate(ABYDOS.id).phase).toBe('closing');
  });
});

describe('travel and iris', () => {
  function openAbydosToEarth(sim: Sim): void {
    lockAbydosToEarth(sim);
    sim.red(ABYDOS.id);
    sim.settle(ABYDOS.id);
    expect(sim.gate(ABYDOS.id).phase).toBe('open');
    sim.clearCues();
  }

  it('travels through an open outbound wormhole', () => {
    const sim = new Sim();
    expect(sim.send({ type: 'enterWormhole', planetId: ABYDOS.id }).outcome).toEqual({ kind: 'ignored', reason: 'no_wormhole' });
    openAbydosToEarth(sim);
    expect(sim.send({ type: 'enterWormhole', planetId: ABYDOS.id }).outcome).toEqual({
      kind: 'travel',
      from: ABYDOS.id,
      to: EARTH.id,
    });
    expect(sim.takeCues(ABYDOS.id)).toEqual(['travelWormhole']);
    expect(sim.takeCues(EARTH.id)).toEqual(['travelWormhole']);
  });

  it('stepping into an inbound wormhole kills you, as in the old app', () => {
    const sim = new Sim();
    openAbydosToEarth(sim);
    expect(sim.send({ type: 'enterWormhole', planetId: EARTH.id }).outcome).toEqual({ kind: 'wrongWay' });
    expect(sim.cues.every((c) => c.audience === 'actor')).toBe(true);
    expect(sim.takeCues(EARTH.id)).toEqual(['death', 'travelWormhole']);
  });

  it("a closed iris stops the traveller: death on their side, iris hit on both", () => {
    const sim = new Sim();
    expect(sim.send({ type: 'toggleIris', planetId: EARTH.id }).outcome).toEqual({ kind: 'done' });
    expect(sim.gate(EARTH.id).iris).toEqual({ closed: true, movingUntil: TIMINGS.irisClose });
    expect(sim.send({ type: 'toggleIris', planetId: EARTH.id }).outcome).toEqual({ kind: 'ignored', reason: 'iris_moving' });
    expect(sim.send({ type: 'toggleIris', planetId: ABYDOS.id }).outcome).toEqual({ kind: 'ignored', reason: 'no_iris' });
    openAbydosToEarth(sim);
    expect(sim.gate(EARTH.id).iris).toEqual({ closed: true, movingUntil: null });

    const result = sim.send({ type: 'enterWormhole', planetId: ABYDOS.id });
    expect(result.outcome).toEqual({ kind: 'irisHit', from: ABYDOS.id, to: EARTH.id });
    expect(result.cues.map((c) => [c.planetId, c.name, c.at - sim.now, c.audience])).toEqual([
      [ABYDOS.id, 'travelWormhole', 0, 'actor'],
      [ABYDOS.id, 'death', TIMINGS.travelDeath, 'actor'],
      [ABYDOS.id, 'irisHit', TIMINGS.irisHit, 'actor'],
      [EARTH.id, 'irisHit', TIMINGS.irisHit, 'planet'],
    ]);
  });

  it('an iris left closed keeps the gate in the world; opened again, it goes', () => {
    const sim = new Sim();
    sim.send({ type: 'toggleIris', planetId: EARTH.id });
    sim.wake();
    expect(Object.keys(sim.world.gates)).toEqual([String(EARTH.id)]);
    sim.send({ type: 'toggleIris', planetId: EARTH.id });
    expect(sim.takeCues(EARTH.id)).toEqual(['irisClose', 'irisOpen']);
    sim.advance(TIMINGS.irisOpen);
    expect(sim.world.gates).toEqual({});
  });
});

describe('timeouts', () => {
  it('30 s without a lock: dialFail, then reset (and the preview goes dark)', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, 'bZE');
    sim.clearCues();
    sim.advance(TIMINGS.idleDialTimeout - TIMINGS.dhdEncode - 1);
    expect(sim.gate(ABYDOS.id).phase).toBe('dialing');
    sim.advance(1);
    expect(sim.gate(ABYDOS.id).phase).toBe('failing');
    sim.advance(TIMINGS.fail);
    expect(sim.gate(ABYDOS.id).phase).toBe('idle');
    expect(sim.gate(EARTH.id).phase).toBe('idle');
    expect(sim.takeCues(ABYDOS.id)).toEqual(['dialFail', 'chevEnd']);
    expect(sim.takeCues(EARTH.id)).toEqual(['chevEnd']);
  });

  it('a failed lock also times out', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, EARTH.address);
    sim.press(ABYDOS.id, 'B');
    expect(sim.gate(ABYDOS.id).phase).toBe('failed');
    sim.advance(TIMINGS.idleDialTimeout);
    expect(sim.gate(ABYDOS.id).phase).toBe('failing');
  });

  it('locked for 15 s without the red button: both gates fail and reset', () => {
    const sim = new Sim();
    lockAbydosToEarth(sim);
    sim.clearCues();
    sim.advance(TIMINGS.lockedTimeout - 1);
    expect(sim.gate(ABYDOS.id).phase).toBe('locked');
    sim.advance(1);
    expect(sim.gate(ABYDOS.id).phase).toBe('failing');
    expect(sim.gate(EARTH.id).phase).toBe('failing');
    sim.advance(TIMINGS.fail);
    expect(sim.gate(ABYDOS.id).phase).toBe('idle');
    expect(sim.gate(EARTH.id).phase).toBe('idle');
    expect(sim.takeCues(EARTH.id)).toEqual(['dialFail', 'chevEnd']);
  });

  it('the inbound safety timeout lands with the outbound one in EARTH mode (both at lock + 16.2 s)', () => {
    const sim = new Sim();
    sim.dial(EARTH.id, toAbydosFromEarth);
    const lockedAt = sim.gate(EARTH.id).since; // end of sealing
    const checkAt = lockedAt - TIMINGS.earthLock.total;
    expect(sim.gate(EARTH.id).timeoutAt).toBe(checkAt + 1200 + 15_000);
    expect(sim.gate(ABYDOS.id).timeoutAt).toBe(checkAt + 400 + 15_800);
  });

  it('a wormhole closes itself after 38 minutes', () => {
    const sim = new Sim();
    lockAbydosToEarth(sim);
    sim.red(ABYDOS.id);
    sim.advance(TIMINGS.open);
    sim.advance(TIMINGS.wormholeMax - 1);
    expect(sim.gate(EARTH.id).phase).toBe('open');
    sim.advance(1);
    expect(sim.gate(EARTH.id).phase).toBe('closing');
    expect(sim.gate(ABYDOS.id).phase).toBe('closing');
  });
});

describe('the clock', () => {
  it('gives the same result for one late tick as for many small ones', () => {
    const fine = new Sim();
    const coarse = new Sim();
    for (const sim of [fine, coarse]) {
      sim.press(EARTH.id, 'a');
    }
    for (let i = 0; i < 400; i++) fine.advance(25);
    coarse.advance(10_000);
    expect(coarse.world).toEqual(fine.world);
    expect(coarse.cues).toEqual(fine.cues);
  });

  it('reports the next deadline and nothing once idle', () => {
    expect(nextWakeAt(EMPTY_WORLD)).toBeNull();
    const { world } = step(EMPTY_WORLD, { type: 'pressGlyph', planetId: ABYDOS.id, glyph: glyphByLetter('M')!.id }, { now: 1000, planets: PLANETS });
    expect(nextWakeAt(world)).toBe(1000 + TIMINGS.dhdEncode);
  });

  it('interpolates the ring linearly', () => {
    const ring = { from: 0, to: 120, startedAt: 1000, durationMs: 4000 };
    expect(ringAngleAt(ring, 0)).toBe(0);
    expect(ringAngleAt(ring, 3000)).toBe(60);
    expect(ringAngleAt(ring, 9000)).toBe(120);
  });
});
