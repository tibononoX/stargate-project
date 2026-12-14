// The puddle jumper's drive heard (src/lib/ambience/craft.ts, craftVoice.ts, engine.ts craft; the owner, 2026-12-14: "Use those and Carter Addon Pack
// sounds to reproduce its flight sound", then "The jumper's sound can ignore atmosphere density and spread, make it a static sound it plays all the time").
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DRIVE, DRIVE_TRIM, HOVER, LAYERS, SPOOL, driveMix } from '../src/lib/ambience/craft.ts';
import { CRAFT_SHOTS, craftShots } from '../src/lib/ambience/craftShots.ts';
import { PODS } from '../src/tuner/ships/pods.ts';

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

describe('the jumper’s drive’s moments', () => {
  const at = (on: boolean, speed = 0) => ({ on, pods: { speed } });
  it('powering on, and its pods setting off out or in, from rest or turned back: each once', () => {
    expect(craftShots(at(false), at(true))).toEqual(['powerUp']);
    expect(craftShots(at(true), at(true))).toEqual([]);
    expect(craftShots(at(true), at(false))).toEqual([]);
    expect(craftShots(at(true), at(true, 0.2))).toEqual(['podsOut']);
    expect(craftShots(at(true, 0.2), at(true, 0.5))).toEqual([]);
    expect(craftShots(at(true, 0.2), at(true, -0.1))).toEqual(['podsIn']);
    expect(craftShots(at(true, -0.4), at(true, 0))).toEqual([]);
  });

  it('its power coming up as the pack’s, its pods’ as long as they move, as loud against its drive as the pack’s are', () => {
    const end = (s: (typeof CRAFT_SHOTS)['powerUp']) => Math.max(...[...s.partials, ...s.bursts].map((p) => p.at + p.attack + p.hold + p.decay));
    // (startup.mp3, 2.3 s: its beep at 2.5 kHz and its overtones at 0.27 s, its whooshes rising.)
    expect(end(CRAFT_SHOTS.powerUp)).toBeGreaterThan(2.2);
    expect(end(CRAFT_SHOTS.powerUp)).toBeLessThan(2.6);
    expect(CRAFT_SHOTS.powerUp.partials.some((p) => p.from === 4992 && Math.abs(p.at - 0.265) < 0.01)).toBe(true);
    expect(CRAFT_SHOTS.powerUp.bursts.filter((b) => b.to > b.band * 3).length).toBeGreaterThanOrEqual(3);
    // (Held as long as they move, PODS.seconds, then dying.)
    for (const s of [CRAFT_SHOTS.podsOut, CRAFT_SHOTS.podsIn]) {
      expect(end(s)).toBeGreaterThan(PODS.seconds);
      expect(end(s)).toBeLessThan(PODS.seconds + 0.5);
      expect(s.partials.some((p) => Math.abs(p.from - 372) < 2)).toBe(true);
    }
    // (Going out they swell in; going in, at once.)
    expect(CRAFT_SHOTS.podsOut.bursts[0]!.attack).toBeGreaterThan(CRAFT_SHOTS.podsIn.bursts[0]!.attack * 5);
    for (const s of Object.values(CRAFT_SHOTS)) expect(s.trim).toBe(DRIVE_TRIM);
  });

  it('is played as its drive is, as each moment comes', () => {
    const engine = readFileSync(new URL('../src/lib/ambience/engine.ts', import.meta.url), 'utf8');
    expect(engine).toContain("strikeHit(g, { dry: volume, echo: g.gain(0) }, at, { id: `craft:${shot}`, at: 0, voice: 'strike', pan: 0, level: 1, strike: CRAFT_SHOTS[shot], cutoff: 16000, echo: 0 });");
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('if (ship) for (const shot of craftShots(shipHeard, ship)) audio.craftPlay(shot);');
  });
});
