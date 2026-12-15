// The puddle jumper's drive heard (src/lib/ambience/craft.ts, craftVoice.ts, craftShots.ts, craftMade.ts, engine.ts craft; the owner, 2026-12-14: "Use
// those and Carter Addon Pack sounds to reproduce its flight sound", "The jumper's sound can ignore atmosphere density and spread, make it a static sound
// it plays all the time", "Add the power-up and pods-moving sounds", "Rework the sounds to match Carter Addon Pack much more, and add power down sound too").
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DRIVE_TRIM, HOVERING, LAYERS, MUFFLE, SPOOL, driveMix } from '../src/lib/ambience/craft.ts';
import { FLIGHT as FLOWN } from '../src/tuner/camera/jumperFly.ts';
import { CRAFT_SHOTS, SHOT_CLEAR, SHOT_TRIM, craftShots } from '../src/lib/ambience/craftShots.ts';
import { FLIGHT, HOVER } from '../src/lib/ambience/craftMade.ts';
import { PODS } from '../src/tuner/ships/pods.ts';
import { RAMP } from '../src/tuner/ships/ramp.ts';

const up = { on: true, drive: 1, pods: 0, throttle: 0, inside: false };

describe('the jumper’s drive', () => {
  it('is silent unpowered, rises from under as its power comes up', () => {
    expect(driveMix({ ...up, on: false }).level).toBe(0);
    expect(driveMix(up).level).toBeCloseTo(10 ** (DRIVE_TRIM / 20), 12);
    const half = driveMix({ ...up, drive: 0.5 });
    expect(half.pitches[0]).toBeCloseTo(SPOOL.spool + (1 - SPOOL.spool) * 0.5, 12);
    expect(half.levels[0]).toBeLessThan(driveMix(up).levels[0]!);
  });

  it('hums with its pods in, its drive coming in with them, 12 % lower as they go in', () => {
    const [shut, out] = [driveMix(up), driveMix({ ...up, pods: 1 })];
    expect(shut.levels).toEqual([1, 0]);
    expect(out.levels[0]).toBeCloseTo(SPOOL.hum, 12);
    expect(out.levels[1]).toBeCloseTo(SPOOL.drive[0], 12);
    // (The show, 2026-12-14_20-54-29: its whines from 2666 to 2355 Hz as its pods go in.)
    expect(shut.pitches[1]! / out.pitches[1]!).toBeCloseTo(2355 / 2666, 2);
    expect(shut.pitches[0]).toBe(out.pitches[0]);
  });

  it('follows its throttle in flight; its speed only its hum in hover (the owner: "apply the ship speed thingy only to the hum in hover mode")', () => {
    const rest = driveMix({ ...up, pods: 1 });
    const open = driveMix({ ...up, pods: 1, throttle: 1 });
    expect(open.levels[1]).toBeCloseTo(SPOOL.drive[1], 12);
    expect(open.pitches[1]! / rest.pitches[1]!).toBeCloseTo(1 + SPOOL.throttle, 12);
    const fast = driveMix({ ...up, pods: 1, speed: 500 });
    expect(fast.levels[1]).toBe(rest.levels[1]);
    expect(fast.pitches[1]).toBe(rest.pitches[1]);
    // (Flown in flight mode, its hum as at rest whatever its speed.)
    const flown = driveMix({ ...up, aloft: true, speed: HOVERING.most, flight: true });
    expect(flown.pitches[0]).toBeCloseTo(driveMix({ ...up, aloft: true }).pitches[0]!, 12);
    expect(flown.levels[0]).toBeCloseTo(driveMix({ ...up, aloft: true }).levels[0]!, 12);
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('aloft: !ship.touching, speed: Math.hypot(...ship.v), flight: ship.flies } : null);');
  });

  it('hums a little higher once aloft in hover, higher and louder as it moves (the owner: "pitch a bit higher and react when you move in hover mode")', () => {
    const [ground, aloft, moving] = [driveMix(up), driveMix({ ...up, aloft: true }), driveMix({ ...up, aloft: true, speed: HOVERING.most })];
    expect(aloft.pitches[0]! / ground.pitches[0]!).toBeCloseTo(1 + HOVERING.aloft, 12);
    expect(moving.pitches[0]! / aloft.pitches[0]!).toBeCloseTo(1 + HOVERING.move, 12);
    expect(moving.levels[0]! / aloft.levels[0]!).toBeCloseTo(1 + HOVERING.louder, 12);
    // (Its most in hover along the ground, jumperFly.ts.)
    expect(HOVERING.most).toBe(FLOWN.closed.forward);
  });

  it('is the pack’s two loops made again, each made to loop, its hum’s tones and its drive’s in them', () => {
    expect(LAYERS.map((l) => l.made)).toEqual([HOVER, FLIGHT]);
    for (const made of [HOVER, FLIGHT]) expect(made.loop).toBeGreaterThan(0);
    const held = (made: typeof HOVER) => made.tones.map((t) => t.f.reduce((a, b) => a + b, 0) / t.f.length);
    const near = (made: typeof HOVER, f: number) => held(made).some((g) => Math.abs(g - f) < 4);
    for (const f of [155, 387]) expect(near(HOVER, f)).toBe(true);
    // (Its pairs that beat, 1547 and 1562 Hz, one tone at this fineness, its level moving with their beat every 25 ms.)
    for (const f of [442, 663, 852, 1554, 1956, 2196]) expect(near(FLIGHT, f)).toBe(true);
  });

  it('is played the same wherever the ear is, at the soundscape’s volume, its loops made once off the page’s thread', () => {
    const engine = readFileSync(new URL('../src/lib/ambience/engine.ts', import.meta.url), 'utf8');
    expect(engine).toContain('this.craftBus?.volume.gain.setTargetAtTime(volume, this.ctx.currentTime, 0.05);');
    const voice = readFileSync(new URL('../src/lib/ambience/craftVoice.ts', import.meta.url), 'utf8');
    expect(voice).toContain("g.play(layer.key, { kind: 'made', made: layer.made, rate: ctx.sampleRate, seed: k + 1 }, at)");
    expect(voice).toContain('layer.source.playbackRate.setTargetAtTime(mix.pitches[k] ?? 1, at, glide);');
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('audio.setCraft(ship ? { on: ship.on, drive: ship.drive, pods: ship.pods.at, throttle: throttle.set, inside, aloft: !ship.touching, speed: Math.hypot(...ship.v), flight: ship.flies } : null);');
  });

  it('is muffled from inside it, mostly its lows let in; full from outside; its drive and its moments; its ramp never', () => {
    // (The owner: "make a "muffled" effect letting mostly the lows in when in cockpit view, full sounds for when you're outside".)
    expect(MUFFLE.cutoff).toBeLessThan(1000);
    expect(MUFFLE.open).toBeGreaterThanOrEqual(20000);
    const engine = readFileSync(new URL('../src/lib/ambience/engine.ts', import.meta.url), 'utf8');
    expect(engine).toContain('f.frequency.setTargetAtTime(state.inside ? MUFFLE.cutoff : MUFFLE.open, at, MUFFLE.glide)');
    expect(engine).toContain('input.connect(muffle[0]!).connect(muffle[1]!).connect(volume).connect(this.out);');
    expect(engine).toContain('this.craftVoice.out.connect(this.busForCraft().input);');
    // (Its ramp whole: "The ramp sound in the jumper shouldn't be muffled from the inside", the owner, 2026-12-15.)
    expect([...SHOT_CLEAR]).toEqual(['rampRun', 'rampClunk']);
    expect(engine).toContain('trim.connect(SHOT_CLEAR.has(shot) ? bus.volume : bus.input);');
    // (The eye in its cabin: its cockpit or its aft cabin, first person.)
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('const inside = !!ship && !!parked && cabinFor(parked, { cockpit: 0, aft: 0 }, eye).share > 0.5;');
  });
});

describe('the jumper’s drive’s moments', () => {
  const at = (on: boolean, speed = 0) => ({ on, pods: { speed } });
  it('powering on or off, and its pods setting off out or in, from rest or turned back: each once', () => {
    expect(craftShots(at(false), at(true))).toEqual(['powerUp']);
    expect(craftShots(at(true), at(true))).toEqual([]);
    expect(craftShots(at(true), at(false))).toEqual(['powerDown']);
    expect(craftShots(at(true), at(true, 0.2))).toEqual(['podsOut']);
    expect(craftShots(at(true, 0.2), at(true, 0.5))).toEqual([]);
    expect(craftShots(at(true, 0.2), at(true, -0.1))).toEqual(['podsIn']);
    expect(craftShots(at(true, -0.4), at(true, 0))).toEqual([]);
  });

  it('as long as the pack’s, its pods’ drawn out to as long as they move', () => {
    // (startup.mp3 2.3 s, jumperpowerdown.wav 3.1 s.)
    expect(CRAFT_SHOTS.powerUp.length).toBeCloseTo(2.35, 1);
    expect(CRAFT_SHOTS.powerDown.length).toBeCloseTo(3.15, 1);
    for (const made of [CRAFT_SHOTS.podsOut, CRAFT_SHOTS.podsIn]) {
      expect(made.length).toBeGreaterThan(PODS.seconds);
      expect(made.length).toBeLessThan(PODS.seconds + 0.5);
      expect(made.loop).toBeUndefined();
    }
  });

  it('its ramp’s run as long as it moves, its clunk short after', () => {
    expect(CRAFT_SHOTS.rampRun.length).toBeCloseTo(RAMP.seconds, 1);
    expect(CRAFT_SHOTS.rampClunk.length).toBeLessThan(0.7);
  });

  it('is played as its drive is, at its trim, made ahead once a craft is there', () => {
    const engine = readFileSync(new URL('../src/lib/ambience/engine.ts', import.meta.url), 'utf8');
    expect(engine).toContain('const trim = g.gain(10 ** ((DRIVE_TRIM + SHOT_TRIM[shot]) / 20));');
    // (Its ramp louder: "ramp sound is much better but a bit too quiet".)
    expect(SHOT_TRIM.rampRun).toBeGreaterThanOrEqual(6);
    expect(SHOT_TRIM.rampClunk).toBe(SHOT_TRIM.rampRun);
    expect(engine).toContain("g.made(`craft:${shot}`, { kind: 'made', made, rate: this.ctx.sampleRate, seed: 1 }, at, 1,");
    expect(engine).toContain('      this.readyCraft();');
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('if (ship) for (const shot of craftShots(shipHeard, ship)) audio.craftPlay(shot);');
  });
});
