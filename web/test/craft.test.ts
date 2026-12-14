// The puddle jumper's drive heard (src/lib/ambience/craft.ts, craftVoice.ts, engine.ts craft; the owner, 2026-12-14: "Use those and Carter Addon Pack
// sounds to reproduce its flight sound", then "The jumper's sound can ignore atmosphere density and spread, make it a static sound it plays all the time").
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DRIVE, DRIVE_TRIM, HOVER, LAYERS, SPOOL, driveMix } from '../src/lib/ambience/craft.ts';

const up = { on: true, drive: 1, pods: 0, throttle: 0 };

describe('the jumper’s drive', () => {
  it('is silent unpowered, rises from under as its power comes up', () => {
    expect(driveMix({ ...up, on: false }).level).toBe(0);
    expect(driveMix(up).level).toBeCloseTo(10 ** (DRIVE_TRIM / 20), 12);
    const half = driveMix({ ...up, drive: 0.5 });
    expect(half.pitches[0]).toBeCloseTo(SPOOL.spool + (1 - SPOOL.spool) * 0.5, 12);
    expect(half.levels[0]).toBeLessThan(driveMix(up).levels[0]!);
  });

  it('hums with its pods in, its drive coming in with them, 12 % lower as they go in, higher as its throttle opens', () => {
    const [shut, out, open] = [driveMix(up), driveMix({ ...up, pods: 1 }), driveMix({ ...up, pods: 1, throttle: 1 })];
    expect(shut.levels).toEqual([1, 0]);
    expect(out.levels[0]).toBeCloseTo(SPOOL.hum, 12);
    expect(out.levels[1]).toBeCloseTo(SPOOL.drive[0], 12);
    expect(open.levels[1]).toBeCloseTo(1, 12);
    // (The show, 2026-12-14_20-54-29: its whines from 2666 to 2355 Hz as its pods go in.)
    expect(shut.pitches[1]! / out.pitches[1]!).toBeCloseTo(2355 / 2666, 2);
    expect(open.pitches[1]!).toBeCloseTo(1 + SPOOL.throttle, 12);
    // (Its hum's pitch its own: the show's low tones stay as its pods go in.)
    expect(shut.pitches[0]).toBe(out.pitches[0]);
  });

  it('is made of the pack’s two loops, its hover’s hum and its pods’ drive with its beating pairs', () => {
    expect(LAYERS).toEqual([HOVER, DRIVE]);
    const near = (layer: typeof HOVER, f: number) => layer.tones.some(([t]) => Math.abs(t - f) < 2);
    for (const f of [155, 387]) expect(near(HOVER, f)).toBe(true);
    for (const f of [372, 662, 853]) expect(near(DRIVE, f)).toBe(true);
    // (Close pairs over 1.5 kHz, 10 to 25 Hz apart, that beat: as in the show's own as a jumper flies by.)
    const high = DRIVE.tones.map(([f]) => f).filter((f) => f > 1500).sort((a, b) => a - b);
    const pairs = high.filter((f, i) => i > 0 && f - high[i - 1]! > 10 && f - high[i - 1]! < 25);
    expect(pairs.length).toBeGreaterThanOrEqual(3);
    // (Noise in thirds of an octave under them.)
    for (const layer of LAYERS) expect(layer.noise.length).toBeGreaterThan(15);
  });

  it('is played the same wherever the ear is, at the soundscape’s volume, as the ship runs', () => {
    const engine = readFileSync(new URL('../src/lib/ambience/engine.ts', import.meta.url), 'utf8');
    expect(engine).toContain('volume.connect(this.out);');
    expect(engine).toContain('this.craftVoice?.volume.gain.setTargetAtTime(volume, this.ctx.currentTime, 0.05);');
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('audio.setCraft(ship ? { on: ship.on, drive: ship.drive, pods: ship.pods.at, throttle: throttle.set } : null);');
  });
});
