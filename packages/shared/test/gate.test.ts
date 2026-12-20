import { describe, expect, it } from 'vitest';
import { EMPTY_WORLD, TIMINGS, glyphByLetter, nextWakeAt, ringAngleAt, ringAngleOf, step } from '../src/index.js';
import { ABYDOS, EARTH, P4, P5, PLANETS, Sim, TOLLAN, toAbydosFromEarth, toEarthFromAbydos } from './fixtures.js';

const angleOf = (letter: string, gate = EARTH) => ringAngleOf(gate, glyphByLetter(letter)!.id);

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
    // (The gates' own sound comes a moment after their first flecks.)
    expect(sim.cues.filter((c) => c.name === 'gateOpen').map((c) => c.at - sim.gate(c.planetId).since)).toEqual([TIMINGS.openSound, TIMINGS.openSound]);
    sim.advance(TIMINGS.open + TIMINGS.kawoosh - 1);
    expect(sim.gate(ABYDOS.id).phase).toBe('opening');
    sim.advance(1);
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

describe('EARTH mode: the auto-dial', () => {
  it('queues the glyphs pressed, without dialling; refuses repeats and an eighth; the red button clears a short queue', () => {
    const sim = new Sim();
    expect(sim.press(EARTH.id, 'a').outcome).toEqual({ kind: 'done' });
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'idle', direction: null, dialed: [], queued: [glyphByLetter('a')!.id] });
    expect(sim.cues).toEqual([]);
    expect(sim.press(EARTH.id, 'a').outcome).toEqual({ kind: 'ignored', reason: 'repeated_glyph' });
    expect(sim.press(EARTH.id, 'n').outcome).toEqual({ kind: 'ignored', reason: 'not_on_dhd' });
    for (const l of 'GOfLdA') sim.press(EARTH.id, l);
    expect(sim.press(EARTH.id, 'M').outcome).toEqual({ kind: 'ignored', reason: 'queue_full' });

    const short = new Sim();
    short.press(EARTH.id, 'a');
    short.press(EARTH.id, 'G');
    short.red(EARTH.id);
    expect(short.gate(EARTH.id).queued).toEqual([]);
    expect(short.world.gates).toEqual({});
  });

  it('takes a whole sequence from the address book, on EARTH-mode planets only', () => {
    const sim = new Sim();
    const ids = [...toAbydosFromEarth].map((l) => glyphByLetter(l)!.id);
    expect(sim.send({ type: 'queueGlyphs', planetId: EARTH.id, glyphs: ids }).outcome).toEqual({ kind: 'done' });
    expect(sim.gate(EARTH.id).queued).toEqual(ids);
    expect(sim.send({ type: 'queueGlyphs', planetId: EARTH.id, glyphs: [] }).outcome).toEqual({ kind: 'done' });
    expect(sim.gate(EARTH.id).queued).toEqual([]);
    expect(sim.send({ type: 'queueGlyphs', planetId: ABYDOS.id, glyphs: ids }).outcome).toEqual({ kind: 'ignored', reason: 'not_earth' });
    expect(sim.send({ type: 'queueGlyphs', planetId: EARTH.id, glyphs: [ids[0]!, ids[0]!] }).outcome).toEqual({
      kind: 'ignored',
      reason: 'repeated_glyph',
    });
  });

  it('dials the queue one glyph at a time: 1.4 s after the red button, then 1 s after each chevron', () => {
    const sim = new Sim();
    for (const l of toAbydosFromEarth) sim.press(EARTH.id, l);
    sim.red(EARTH.id);
    expect(sim.takeCues(EARTH.id)).toEqual(['startAutoDial']);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'dialing', direction: 'outbound', auto: true, autoAt: TIMINGS.autoDialFirst });
    expect(sim.press(EARTH.id, 'M').outcome).toEqual({ kind: 'ignored', reason: 'busy' });

    sim.advance(TIMINGS.autoDialFirst);
    const first = sim.gate(EARTH.id);
    const roll = 13 * TIMINGS.rollMsPerSlot; // glyph 27 is 13 slots from glyph 1
    expect(first).toMatchObject({ phase: 'encoding', dialed: [glyphByLetter('a')!.id] });
    expect(first.ring).toEqual({ from: 0, to: angleOf('a'), startedAt: TIMINGS.autoDialFirst, durationMs: roll });
    expect(sim.takeCues(EARTH.id)).toEqual(['earthChev']);

    sim.advance(roll + TIMINGS.earthEncode.doneAfterRoll);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'dialing', chevrons: 1, autoAt: sim.now + TIMINGS.autoDialNext });
    sim.advance(TIMINGS.autoDialNext);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'encoding', dialed: [glyphByLetter('a')!.id, glyphByLetter('G')!.id] });
  });

  it('rolls to the point of origin, locks with earthLock, and opens by itself', () => {
    const sim = new Sim();
    sim.autoDial(EARTH.id, toAbydosFromEarth);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'opening', direction: 'outbound', peer: ABYDOS.id, auto: false });
    expect(sim.gate(ABYDOS.id)).toMatchObject({ phase: 'opening', direction: 'inbound', peer: EARTH.id });
    const cues = sim.takeCues(EARTH.id);
    expect(cues.filter((c) => c === 'earthChev')).toHaveLength(6);
    expect(cues.slice(-3)).toEqual(['earthLock', 'dhdOpen', 'gateOpen']);
    sim.advance(TIMINGS.open + TIMINGS.kawoosh);
    expect(sim.gate(EARTH.id).phase).toBe('open');
  });

  it('a wrong point of origin: NO LOCK until the red button resets the gate and clears the queue', () => {
    const sim = new Sim();
    sim.autoDial(EARTH.id, ABYDOS.address + 'B');
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'failed', auto: false });
    expect(sim.takeCues(EARTH.id)).toContain('earthLockFail');
    expect(sim.gate(ABYDOS.id).phase).toBe('dialing'); // the preview stays until the reset, as before
    sim.advance(TIMINGS.earthLockFail);
    sim.red(EARTH.id);
    expect(sim.gate(EARTH.id).phase).toBe('failing');
    sim.settle(EARTH.id);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'idle', queued: [], dialed: [], chevrons: 0 });
    expect(sim.gate(ABYDOS.id).phase).toBe('idle');
    expect(sim.world.gates).toEqual({});
  });

  it('the red button aborts: the glyph in progress finishes, then the dial fails and the ring rolls home', () => {
    const sim = new Sim();
    for (const l of toAbydosFromEarth) sim.press(EARTH.id, l);
    sim.red(EARTH.id);
    sim.advance(TIMINGS.autoDialFirst + 1000); // mid-roll of the first glyph
    sim.red(EARTH.id);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'encoding', aborting: true, auto: false });
    sim.settle(EARTH.id);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'idle', aborting: false, queued: [], chevrons: 0 });
    expect(sim.takeCues(EARTH.id)).toEqual(['startAutoDial', 'earthChev', 'dialFail', 'chevEnd']);
  });

  it('aborting between two glyphs fails at once', () => {
    const sim = new Sim();
    for (const l of toAbydosFromEarth) sim.press(EARTH.id, l);
    sim.red(EARTH.id);
    sim.red(EARTH.id); // before the first glyph
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'failing', aborting: true });
  });

  it('an incoming lock takes over an auto-dialling gate and clears its queue', () => {
    const sim = new Sim();
    for (const l of toAbydosFromEarth) sim.press(EARTH.id, l);
    sim.red(EARTH.id);
    sim.dial(ABYDOS.id, toEarthFromAbydos);
    expect(sim.gate(EARTH.id)).toMatchObject({ phase: 'locked', direction: 'inbound', auto: false, queued: [], autoAt: null });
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
    sim.dial(ABYDOS.id, 'Fg'); // Tollan (DHD mode) sees Abydos's chevrons
    expect(sim.gate(TOLLAN.id).direction).toBe('inbound');
    expect(sim.press(TOLLAN.id, 'M').outcome).toEqual({ kind: 'done' });
    expect(sim.gate(TOLLAN.id)).toMatchObject({ direction: 'outbound', dialed: [glyphByLetter('M')!.id], chevrons: 0 });
    // Abydos keeps its destination; Tollan stays busy dialling, so no more preview.
    sim.dial(ABYDOS.id, 'a');
    expect(sim.gate(ABYDOS.id).peer).toBe(TOLLAN.id);
    expect(sim.gate(TOLLAN.id).direction).toBe('outbound');
  });

  it('an EARTH gate under an incoming preview can still queue and start its own auto-dial', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, 'bZ');
    for (const l of toAbydosFromEarth) expect(sim.press(EARTH.id, l).outcome).toEqual({ kind: 'done' });
    expect(sim.gate(EARTH.id).direction).toBe('inbound');
    sim.red(EARTH.id);
    expect(sim.gate(EARTH.id)).toMatchObject({ direction: 'outbound', auto: true, chevrons: 0, peer: null });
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
    // (Everyone there hears them go in; the rest is theirs alone.)
    expect(sim.cues.map((c) => [c.name, c.audience])).toEqual([['death', 'actor'], ['travelWormhole', 'planet']]);
    expect(sim.takeCues(EARTH.id)).toEqual(['death', 'travelWormhole']);
  });

  it('walking into the back of an open gate kills you, whichever way the wormhole goes, iris or not', () => {
    const sim = new Sim();
    expect(sim.send({ type: 'enterWormhole', planetId: ABYDOS.id, behind: true }).outcome).toEqual({ kind: 'ignored', reason: 'no_wormhole' });
    sim.send({ type: 'toggleIris', planetId: EARTH.id });
    openAbydosToEarth(sim);
    sim.takeCues(ABYDOS.id);
    for (const planetId of [ABYDOS.id, EARTH.id]) {
      const result = sim.send({ type: 'enterWormhole', planetId, behind: true });
      expect(result.outcome).toEqual({ kind: 'wrongWay' });
      expect(result.cues.map((c) => [c.planetId, c.name, c.audience])).toEqual([[planetId, 'death', 'actor'], [planetId, 'travelWormhole', 'planet']]);
    }
  });

  it('nobody steps through while the wormhole forms and its vortex is out; it kills whoever it catches, on both worlds, but for a shut iris', () => {
    const sim = new Sim();
    lockAbydosToEarth(sim);
    expect(sim.send({ type: 'enterWormhole', planetId: ABYDOS.id, vortex: true }).outcome).toEqual({ kind: 'ignored', reason: 'no_wormhole' });
    sim.red(ABYDOS.id);
    sim.clearCues();
    for (const ms of [0, TIMINGS.open, TIMINGS.kawoosh - 1]) {
      sim.advance(ms);
      expect(sim.send({ type: 'enterWormhole', planetId: ABYDOS.id }).outcome).toEqual({ kind: 'ignored', reason: 'no_wormhole' });
      for (const planetId of [ABYDOS.id, EARTH.id]) {
        const result = sim.send({ type: 'enterWormhole', planetId, vortex: true });
        expect(result.outcome).toEqual({ kind: 'wrongWay' });
        expect(result.cues.map((c) => [c.planetId, c.name, c.audience])).toEqual([[planetId, 'death', 'actor']]);
      }
    }
    sim.send({ type: 'toggleIris', planetId: EARTH.id });
    expect(sim.send({ type: 'enterWormhole', planetId: EARTH.id, vortex: true }).outcome).toEqual({ kind: 'ignored', reason: 'no_wormhole' });
    // Drawn back in: the wormhole is open, and the vortex gone.
    sim.advance(1);
    expect(sim.send({ type: 'enterWormhole', planetId: ABYDOS.id, vortex: true }).outcome).toEqual({ kind: 'ignored', reason: 'no_wormhole' });
    expect(sim.send({ type: 'enterWormhole', planetId: ABYDOS.id }).outcome.kind).toBe('irisHit');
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
      [ABYDOS.id, 'travelWormhole', 0, 'planet'],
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

  it('the inbound safety timeout: a DHD lock nobody opens resets the destination too', () => {
    const sim = new Sim();
    sim.dial(ABYDOS.id, toEarthFromAbydos);
    const claimedAt = sim.now - TIMINGS.dhdLock;
    expect(sim.gate(EARTH.id).timeoutAt).toBe(claimedAt + TIMINGS.dhdLock + TIMINGS.inboundLockedTimeout);
    expect(sim.gate(ABYDOS.id).timeoutAt).toBe(sim.now + TIMINGS.lockedTimeout);
  });

  it('a wormhole closes itself after 38 minutes', () => {
    const sim = new Sim();
    lockAbydosToEarth(sim);
    sim.red(ABYDOS.id);
    sim.advance(TIMINGS.open + TIMINGS.kawoosh);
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
      for (const l of toAbydosFromEarth) sim.press(EARTH.id, l);
      sim.red(EARTH.id);
    }
    for (let i = 0; i < 2400; i++) fine.advance(25);
    coarse.advance(60_000);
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
