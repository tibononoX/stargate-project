import { EMPTY_WORLD, deriveEnvironment, TIMINGS, gateOf, glyphByLetter, restingGate, step, type CueName } from '@stargate/shared';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { LOOPS, cueSound, loopsFor, ringRoll } from '../src/lib/sounds.ts';
import { planetInfo } from '../src/lib/state.ts';

const EARTH: Planet = {
  id: 1,
  name: 'Earth',
  seed: 1,
  colors: { front: 'red', mid: 'green', sky: 'blue' },
  address: 'bZEjKc',
  poo: glyphByLetter('A')!.id,
  dialMode: 'earth',
  hasIris: true,
  privateIris: false,
  alarm: true,
  environment: deriveEnvironment(1, { front: 'red', mid: 'green', sky: 'blue' }),
  environmentChosen: false,
  lore: null,
  hidden: false,
  gone: false,
  about: null,
  goneWhy: null,
};
const ABYDOS: Planet = { ...EARTH, id: 2, name: 'Abydos', address: 'aGOfLd', poo: glyphByLetter('n')!.id, dialMode: 'dhd', hasIris: false, alarm: false };
const INFOS = new Map([EARTH, ABYDOS].map((p) => [p.id, planetInfo(p)]));
const idle = restingGate(planetInfo(EARTH));

const SOUNDS_DIR = join(import.meta.dirname, '../src/assets/sounds');
const files = new Set(
  readdirSync(SOUNDS_DIR, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile())
    .map((e) => `${join(e.parentPath, e.name).slice(SOUNDS_DIR.length + 1).replaceAll('\\', '/').replace(/\.mp3$/, '')}`),
);

const CUES: CueName[] = [
  'earthChev', 'earthLock', 'earthLockFail', 'dhdInput', 'dhdChev', 'dhdLock', 'dhdOpen', 'gateOpen', 'gateClose',
  'dialFail', 'chevEnd', 'irisOpen', 'irisClose', 'irisHit', 'travelWormhole', 'death', 'startAutoDial',
];

describe('sounds', () => {
  it('has a file for every cue, chevron number, teleport and loop', () => {
    for (const name of CUES) {
      for (let n = 1; n <= 7; n++) {
        expect(files, `${name} ${n}`).toContain(cueSound(name, n, () => (n - 1) / 7));
      }
    }
    for (const key of Object.values(LOOPS)) expect(files).toContain(key);
    expect(files).toContain('stargate/ringRoll');
    expect(files).toContain('stargate/ringRollFail');
    expect(files).toContain('ui/notif');
  });

  it('plays the live app files', () => {
    expect(cueSound('dhdInput', 3)).toBe('dhd/dhd_usual_3');
    expect(cueSound('dhdChev', 6)).toBe('stargate/chev_usual_6');
    expect(cueSound('dhdLock')).toBe('stargate/chev_usual_7');
    expect(cueSound('earthChev')).toBe('stargate/chev_lock1');
    expect(cueSound('travelWormhole', undefined, () => 0)).toBe('stargate/teleport_1');
    expect(cueSound('travelWormhole', undefined, () => 0.9999)).toBe('stargate/teleport_7');
    // (The one the server picked, for everyone.)
    expect(cueSound('travelWormhole', 4, () => 0)).toBe('stargate/teleport_4');
  });

  it('loops the wormhole while it shows, and the SGC alarms on alarm planets only', () => {
    expect(loopsFor(null, true)).toEqual([]);
    expect(loopsFor(idle, true)).toEqual([]);
    const dialing = { ...idle, phase: 'dialing' as const, direction: 'outbound' as const, dialed: [1] };
    expect(loopsFor(dialing, true)).toEqual([LOOPS.sgcAlarm]);
    expect(loopsFor(dialing, false)).toEqual([]);
    // A queue alone (address picked, red button not pressed) is silent, as in the live app.
    expect(loopsFor({ ...idle, queued: [1, 2] }, true)).toEqual([]);
    expect(loopsFor({ ...idle, phase: 'dialing', direction: 'outbound', auto: true }, true)).toEqual([LOOPS.sgcAlarm]);
    const outOpen = { ...dialing, phase: 'open' as const };
    expect(loopsFor(outOpen, true)).toEqual([LOOPS.wormhole, LOOPS.sgcAlarm]);
    expect(loopsFor(outOpen, false)).toEqual([LOOPS.wormhole]);
    expect(loopsFor({ ...idle, phase: 'opening', direction: 'outbound', dialed: [1] }, false)).toEqual([]);
    const incoming = { ...idle, phase: 'dialing' as const, direction: 'inbound' as const };
    expect(loopsFor(incoming, true)).toEqual([LOOPS.offworldAlarm]);
    expect(loopsFor({ ...incoming, phase: 'open' }, true)).toEqual([LOOPS.wormhole, LOOPS.offworldAlarm]);
    expect(loopsFor({ ...incoming, phase: 'open' }, false)).toEqual([LOOPS.wormhole]);
  });

  it('rolls for what is left of the ring motion, with the reset sound on the way back', () => {
    // Earth's auto-dial: the first glyph starts rolling 1.4 s after the red button.
    let world = EMPTY_WORLD;
    const events = [...[...'aGOfLdA'].map((l) => ({ type: 'pressGlyph' as const, planetId: 1, glyph: glyphByLetter(l)!.id })), { type: 'pressActivate' as const, planetId: 1 }];
    for (const e of events) world = step(world, e, { now: 0, planets: INFOS }).world;
    world = step(world, { type: 'tick' }, { now: TIMINGS.autoDialFirst, planets: INFOS }).world;
    const gate = gateOf(world, 1, INFOS)!;
    const { startedAt, durationMs } = gate.ring;
    expect(durationMs).toBeGreaterThan(0);
    expect(ringRoll(gate, startedAt)).toEqual({ key: 'stargate/ringRoll', durationMs, id: `1:${startedAt}:${gate.ring.to}` });
    expect(ringRoll(gate, startedAt + 500)?.durationMs).toBe(durationMs - 500);
    expect(ringRoll(gate, startedAt + durationMs)).toBeNull();
    expect(ringRoll({ ...gate, phase: 'resetting' }, startedAt)?.key).toBe('stargate/ringRollFail');
    expect(ringRoll(idle, 0)).toBeNull();
  });
});
