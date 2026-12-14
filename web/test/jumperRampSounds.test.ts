// The puddle jumper's ramp heard (src/tuner/camera/jumperRampSounds.ts; the owner, 2026-12-14: "Add the ramp's sound").
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { RAMP, rampOn } from '../src/tuner/ships/ramp.ts';
import { RAMP_SOUNDS, rampHit, rampSounds } from '../src/tuner/camera/jumperRampSounds.ts';

describe('the jumper’s ramp, heard', () => {
  it('runs as it gets under way and clunks as it comes to rest where it was going, once each', () => {
    let way = { at: 0, speed: 0 };
    const heard: string[] = [];
    for (let t = 0; t < 4; t += 1 / 60) {
      const next = rampOn(way, 1, 1 / 60);
      heard.push(...rampSounds(way, next, 1));
      way = next;
    }
    expect(heard).toEqual(['run', 'clunk']);
    // (Standing still, nothing; called back on its way, no clunk till it is at rest where it was sent.)
    expect(rampSounds({ at: 1, speed: 0 }, { at: 1, speed: 0 }, 1)).toEqual([]);
    expect(rampSounds({ at: 0.5, speed: 0.3 }, { at: 0.52, speed: 0.2 }, 0)).toEqual([]);
    expect(rampSounds({ at: 0.01, speed: -0.05 }, { at: 0, speed: 0 }, 0)).toEqual(['clunk']);
  });

  it('runs as long as it moves, swelling as the recording, its clunk a clatter and a tail under a second', () => {
    const end = (xs: readonly { at: number; attack: number; hold: number; decay: number }[]) => Math.max(...xs.map((p) => p.at + p.attack + p.hold + p.decay));
    // (Held till the ramp is at rest, gone under the clunk.)
    expect(end(RAMP_SOUNDS.run.partials)).toBeGreaterThanOrEqual(RAMP.seconds);
    expect(end(RAMP_SOUNDS.run.bursts)).toBeLessThan(RAMP.seconds + 0.15);
    expect(RAMP_SOUNDS.run.bursts.every((b) => b.attack === 0.6)).toBe(true);
    // (Noise in every third of an octave from 50 Hz to 12.5 kHz; the tones that stand out of the recording's, its 563 Hz whine and its 5 kHz one.)
    expect(RAMP_SOUNDS.run.bursts.map((b) => b.band)).toHaveLength(25);
    expect(RAMP_SOUNDS.run.partials.some((p) => Math.round(p.from) === 563)).toBe(true);
    expect(RAMP_SOUNDS.run.partials.some((p) => Math.round(p.from) === 5054)).toBe(true);
    expect(end(RAMP_SOUNDS.clunk.bursts)).toBeLessThan(1);
    // (Its ten knocks, each in six bands, over its body and its tail.)
    expect(RAMP_SOUNDS.clunk.bursts.length).toBe(25 + 25 + 10 * 6);
  });

  it('is played through the place, as loud and from where it is to the ear', () => {
    const near = rampHit('run', 1, { gain: 3, pan: -2, cutoff: 30000 });
    expect(near.voice).toBe('strike');
    expect(near.pan).toBe(-1);
    if (near.voice !== 'strike') throw new Error('not a strike');
    expect(near.cutoff).toBeLessThanOrEqual(16000);
    expect(near.level).toBe(3);
    expect(rampHit('clunk', 2).id).not.toBe(rampHit('clunk', 3).id);
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('for (const part of rampSounds(rampBefore, shipWay.ramp, shipTo.ramp))');
    expect(page).toContain('direct({ x: rx, y: ry, z: rz }, h.ear, h.ground, h.medium, h.soft, AS_AT_HAND)');
    expect(page).toContain('audio.ambiencePlay(rampHit(part, ++rampHits,');
  });
});
