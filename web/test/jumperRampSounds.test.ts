// The puddle jumper's ramp heard (src/tuner/camera/jumperRampSounds.ts; the owner, 2026-12-14: "Add the ramp's sound").
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { rampOn } from '../src/tuner/ships/ramp.ts';
import { rampSounds } from '../src/tuner/camera/jumperRampSounds.ts';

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

  it('is played as its drive is, its run and its clunk made after the pack’s rear door (lib/ambience/craftShots.ts)', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain("for (const part of rampSounds(rampBefore, shipWay.ramp, shipTo.ramp)) audio.craftPlay(part === 'run' ? 'rampRun' : 'rampClunk');");
  });
});
