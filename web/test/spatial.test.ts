// The spatial sound engine's rules (lib/spatial/): the ways a sound takes to the ear, the land that answers, the air by height.
import { ATMOSPHERE_PRESETS, deriveEnvironment, type Biome } from '@stargate/shared';
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest';
import { BREEZE, aloft, airAt, breezeAt } from '../src/lib/spatial/air.ts';
import { SURF_REACH, worldNear } from '../src/lib/spatial/near.ts';
import type { Renderer } from '../src/lib/ambience/renderer.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';
import { SpatialScene, type Hearing } from '../src/lib/spatial/scene.ts';
import { RINGS, closedOf, echoesOf, enclosureOf, landHeard, lateOf, reverberant, surroundings } from '../src/lib/spatial/land.ts';
import { REFERENCE, blocking, direct, groundOf, screened, towards, type Ear, type Heights } from '../src/lib/spatial/paths.ts';

const EARTH = ATMOSPHERE_PRESETS.earth.atmosphere;
const AIR = { absorb: 1, speed: 343 };
const FLAT: Heights = () => 0;
/** A valley along z: walls rising either side from 60 m out, 80 m high by 300 m. */
const VALLEY: Heights = (x) => Math.max(0, Math.min(80, (Math.abs(x) - 60) * 0.5));
/** A hill 40 m high between z = -60 and z = -40. */
const HILL: Heights = (_x, z) => (z > -60 && z < -40 ? 40 : 0);
const ear = (x: number, y: number, z: number, yaw = 0): Ear => ({ x, y, z, yaw });

describe('the ways a sound takes', () => {
  it('places it round the ear as the ear turns', () => {
    // Looking along -z: the gate straight ahead; turned a quarter left (+yaw), it is on the right.
    expect(towards(ear(0, 0, 10), { x: 0, y: 0, z: 0 })).toEqual([0, 0, 10]);
    const [right, , ahead] = towards(ear(0, 0, 10, Math.PI / 2), { x: 0, y: 0, z: 0 });
    expect(right).toBeCloseTo(10, 9);
    expect(ahead).toBeCloseTo(0, 9);
    const [r2, , a2] = towards(ear(0, 0, 10, Math.PI), { x: 0, y: 0, z: 0 });
    expect([r2, a2].map((v) => Math.round(v * 1e9) / 1e9)).toEqual([0, -10]);
  });

  it('is as loud as recorded at the reference distance, falling as 1/r, late by the speed of sound, its highs taken by the air', () => {
    const at = (d: number) => direct({ x: 0, y: 2, z: 0 }, ear(0, 2, d), FLAT, AIR);
    expect(at(REFERENCE).gain).toBeCloseTo(1, 9);
    expect(20 * Math.log10(at(2 * REFERENCE).gain)).toBeCloseTo(-6.02, 1);
    expect(at(343).delay).toBeCloseTo(1, 9);
    expect(at(2000).cutoff).toBeLessThan(at(200).cutoff);
    // A thinner air takes them sooner; a thicker one carries the sound faster.
    expect(direct({ x: 0, y: 2, z: 0 }, ear(0, 2, 2000), FLAT, { absorb: 5, speed: 343 }).cutoff).toBeLessThan(at(2000).cutoff);
    // Never louder than its nearest.
    expect(at(0.1).gain).toBe(at(1).gain);
  });

  it('is muffled behind a hill, by how far the hill stands over the line', () => {
    expect(blocking({ x: 0, y: 2, z: 0 }, ear(0, 2, -100), FLAT)).toBeLessThan(0);
    expect(blocking({ x: 0, y: 2, z: 0 }, ear(0, 2, -100), HILL)).toBeCloseTo(38, 0);
    const [open, behind] = [direct({ x: 0, y: 2, z: 0 }, ear(0, 2, -100), FLAT, AIR), direct({ x: 0, y: 2, z: 0 }, ear(0, 2, -100), HILL, AIR)];
    expect(20 * Math.log10(open.gain / behind.gain)).toBeGreaterThan(15);
    expect(behind.cutoff).toBeLessThan(500);
    expect(screened(0).loss).toBe(0);
    expect(screened(0.1).loss).toBeGreaterThan(4);
    expect(screened(1000).loss).toBe(20);
  });

  it('loses its middle octaves over soft ground the longer it runs close over it, never over rock, nor high over it', () => {
    const from = { x: 0, y: 3.3, z: 0 };
    // Rock, salt, ice, water give it all back: nothing taken.
    expect(groundOf(from, ear(0, 1.7, 300), FLAT, 0)).toBe(0);
    // Grass: next to nothing by the gate, more and more along the ground, some 9 dB a kilometre on.
    const grass = (d: number) => groundOf(from, ear(0, 1.7, d), FLAT, 1);
    expect(grass(11)).toBeLessThan(0.5);
    expect(grass(100)).toBeGreaterThan(grass(11));
    expect(grass(300)).toBeGreaterThan(grass(100));
    expect(grass(1000)).toBeGreaterThan(7);
    expect(grass(1e5)).toBeLessThanOrEqual(10);
    // High over it: nothing.
    expect(groundOf(from, ear(0, 300, 100), FLAT, 1)).toBe(0);
    // The straight way carries it.
    expect(direct(from, ear(0, 1.7, 300), FLAT, AIR, 1).ground).toBe(grass(300));
  });
});

describe('the land that answers', () => {
  it('finds the slopes that face the ear, none on open ground', () => {
    expect(surroundings({ x: 0, y: 1.7, z: 0 }, FLAT)).toEqual([]);
    // (From too high for any to answer, flown out of the air: only the ground under it read, not a thousand places round, ten times a second.)
    let read = 0;
    const counted: Heights = (x, z) => (read++, VALLEY(x, z));
    expect(surroundings({ x: 0, y: 2e9, z: 0 }, counted)).toEqual([]);
    expect(read).toBe(1);
    surroundings({ x: 0, y: 1.7, z: 0 }, counted);
    expect(read).toBeGreaterThan(500);
    const walls = surroundings({ x: 0, y: 1.7, z: 0 }, VALLEY);
    expect(walls.length).toBeGreaterThan(6);
    // Across the valley, not along it.
    for (const a of walls) expect(Math.abs(Math.sin(a.bearing))).toBeGreaterThan(0.45);
    for (const a of walls) expect(a.distance).toBeGreaterThan(55);
    expect(enclosureOf(walls)).toBeGreaterThan(enclosureOf([]));
    expect(landHeard(walls).echoes.length).toBe(walls.length);
  });

  it('sends a sound back late, from its own side, weaker the farther', () => {
    const walls = surroundings({ x: 0, y: 1.7, z: 0 }, VALLEY);
    const echoes = echoesOf({ x: 0, y: 2, z: -10 }, ear(0, 1.7, 0), walls, AIR, 5);
    expect(echoes.length).toBe(5);
    const straight = direct({ x: 0, y: 2, z: -10 }, ear(0, 1.7, 0), VALLEY, AIR);
    for (const e of echoes) {
      expect(e.delay).toBeGreaterThan(straight.delay + 0.25);
      expect(e.gain).toBeLessThan(straight.gain);
      expect(Math.abs(e.towards[0])).toBeGreaterThan(20);
    }
    for (let i = 1; i < echoes.length; i++) expect(echoes[i]!.gain).toBeLessThanOrEqual(echoes[i - 1]!.gain);
  });

  it('leaves an echo off a slope in plain view as it is: its own face is not in its way', () => {
    const walls = surroundings({ x: 0, y: 1.7, z: 0 }, VALLEY);
    const [seen, open] = [echoesOf({ x: 0, y: 2, z: -10 }, ear(0, 1.7, 0), walls, AIR, 24, VALLEY), echoesOf({ x: 0, y: 2, z: -10 }, ear(0, 1.7, 0), walls, AIR, 24, FLAT)];
    expect(seen.length).toBe(open.length);
    seen.forEach((e, i) => {
      expect(e.gain).toBeCloseTo(open[i]!.gain, 9);
      expect(e.cutoff).toBe(open[i]!.cutoff);
    });
  });

  it('muffles an echo whose way a ridge crosses, as the straight way is', () => {
    // A wall facing the ear 200 m behind it, the source beyond a ridge 40 m high between them.
    const land: Heights = (_x, z) => (z > 190 ? Math.min(60, (z - 190) * 2) : z > -60 && z < -40 ? 40 : 0);
    const wall = surroundings({ x: 0, y: 1.7, z: 0 }, land).filter((a) => Math.abs(Math.cos(a.bearing)) > 0.9 && a.distance > 150);
    expect(wall.length).toBeGreaterThan(0);
    const [open, behind] = [echoesOf({ x: 0, y: 2, z: -100 }, ear(0, 1.7, 0), wall, AIR, 1, FLAT)[0]!, echoesOf({ x: 0, y: 2, z: -100 }, ear(0, 1.7, 0), wall, AIR, 1, land)[0]!];
    expect(20 * Math.log10(open.gain / behind.gain)).toBeGreaterThan(15);
    expect(behind.cutoff).toBeLessThan(open.cutoff);
  });

  it('has no late echo in the open, nor by a lone cliff; rings on where land faces land; the farther a sound, the more of its echo, gently', () => {
    const answers = surroundings({ x: 0, y: 1.7, z: 0 }, VALLEY);
    const [open, valley] = [lateOf([]), lateOf(answers)];
    expect(open.send).toBe(0);
    expect(closedOf(answers)).toBeGreaterThan(RINGS);
    expect(valley.send).toBeGreaterThan(0);
    expect(valley.decay).toBeGreaterThan(0.8);
    // (It starts once the nearest slope has answered: its way there and back.)
    const near = Math.min(...answers.map((a) => a.distance));
    expect(valley.predelay).toBeCloseTo((2 * near) / 343, 9);
    // One side of the valley alone: its echoes, and no ringing.
    const cliff = surroundings({ x: 0, y: 1.7, z: 0 }, (x) => (x > 0 ? VALLEY(x, 0) : 0));
    expect(cliff.length).toBeGreaterThan(3);
    expect(closedOf(cliff)).toBe(0);
    expect(lateOf(cliff).send).toBe(0);
    expect(reverberant(400)).toBeGreaterThan(reverberant(20));
    expect(reverberant(1e6)).toBe(2.5);
  });
});

describe('the air by height', () => {
  it('thins out by the scale height: quieter and duller, nothing in space', () => {
    const ground = airAt(EARTH, 0, 8500);
    const peak = airAt(EARTH, 5000, 8500);
    expect(peak.pressure).toBeCloseTo(EARTH.pressure * Math.exp(-5000 / 8500), 9);
    expect(peak.level).toBeLessThan(ground.level);
    expect(peak.cutoff).toBeLessThan(ground.cutoff);
    expect(peak.absorb).toBeGreaterThan(ground.absorb);
    expect(airAt(EARTH, 200_000, 8500).level).toBe(0);
  });

  it('blows a steady breeze: its own at 10 m over open ground, weaker near rough ground, stronger as one climbs, on a crest, not in a hollow', () => {
    expect(breezeAt(BREEZE.at, 0.03)).toBeCloseTo(BREEZE.speed, 9);
    const grass = breezeAt(1.7, 0.03);
    expect(grass).toBeLessThan(BREEZE.speed);
    expect(grass).toBeGreaterThan(0.6 * BREEZE.speed);
    // In a wood, sheltered; on ice, hardly slowed.
    expect(breezeAt(1.7, 1)).toBeLessThan(0.6 * grass);
    expect(breezeAt(1.7, 0.001)).toBeGreaterThan(grass);
    expect(breezeAt(300, 0.03)).toBeGreaterThan(breezeAt(30, 0.03));
    expect(breezeAt(1e6, 0.03)).toBe(2.5 * BREEZE.speed);
    expect(breezeAt(1.7, 0.03, 60)).toBeGreaterThan(grass);
    expect(breezeAt(1.7, 0.03, -60)).toBeLessThan(grass);
    // (High over it, the land's shape no longer matters.)
    expect(breezeAt(200, 0.03, 60)).toBeCloseTo(breezeAt(200, 0.03, -60), 9);
  });

  it('keeps what is on the ground standing on it, little of it high over it', () => {
    expect(aloft(0)).toBe(1);
    expect(aloft(30)).toBeCloseTo(0.5, 9);
    expect(aloft(500)).toBeLessThan(0.05);
  });
});

describe('the planet heard from the land round the ear', () => {
  const at = (biome: Biome, variant?: string) => soundWorld({ ...deriveEnvironment(4242), atmosphere: EARTH, biome, ...(variant ? { variant } : {}) } as never, 4242);
  const ids = (w: ReturnType<typeof at>) => w.features.map((f) => (f.kind === 'texture' ? f.texture.id : f.kind));

  it("takes the land's life, plants and ground, the planet's air and what the whole planet does, no water of a 2D scene's", () => {
    const planet = at('saltflat', 'mirror');
    const meadow = at('plains');
    const near = worldNear(planet, meadow, null, 9);
    expect(ids(planet)).toContain('lapping');
    expect(ids(near)).not.toContain('lapping');
    expect(near.life).toBe(meadow.life);
    expect(near.cover).toBe(meadow.cover);
    expect(near.ground).toBe(meadow.ground);
    expect(near.air).toBe(planet.air);
    expect(near.seed).toBe(planet.seed);
    for (const kind of ['aurora', 'tremors'] as const) expect(ids(near).includes(kind)).toBe(ids(planet).includes(kind));
    // A swamp's own pools and a beach's surf are its 2D scene's: none on the land round the ear.
    expect(ids(worldNear(planet, at('swamp', 'mangrove'), null, 9))).not.toContain('lapping');
    expect(ids(worldNear(planet, at('beach'), null, 9))).not.toContain('surf');
  });

  it('hears the sea where its shore is near, as far as it is, from its side; none farther', () => {
    const near = worldNear(at('saltflat'), at('plains'), { far: 120, side: -0.7 }, 9);
    expect(near.features.find((f) => f.kind === 'surf')).toMatchObject({ far: 120, side: -0.7, period: 9 });
    expect(ids(worldNear(at('saltflat'), at('plains'), { far: SURF_REACH + 1, side: 0 }, 9))).not.toContain('surf');
  });

  it('leaves the sea, the caves and the gate room as they are', () => {
    const sea = at('undersea', 'coral');
    expect(worldNear(sea, at('plains'), null, 9)).toBe(sea);
  });
});

describe("the land looked at for its sounds, flying low and fast (the owner's video, 2026-12-15: 7 frames a second over a moon)", () => {
  /** An audio graph that does nothing: every node's every parameter takes anything. */
  const param = () => new Proxy({}, { get: () => () => undefined, set: () => true });
  const node = class {
    constructor() {
      return new Proxy(this, { get: (_, k) => (k === 'connect' ? (to: unknown) => to : k === 'disconnect' ? () => undefined : param()), set: () => true });
    }
  };
  beforeAll(() => ['GainNode', 'DelayNode', 'BiquadFilterNode', 'ConvolverNode', 'PannerNode'].forEach((name) => vi.stubGlobal(name, node)));
  afterAll(() => void vi.unstubAllGlobals());
  const heard = (more: Partial<Hearing>, beats: number, move = 40) => {
    let asks = 0;
    // (A valley, slopes answering on both sides.)
    const ground = (x: number) => (asks++, Math.max(0, Math.abs(x) - 200) * 0.8);
    const scene = new SpatialScene({ sampleRate: 48000, currentTime: 0 } as unknown as BaseAudioContext, new node() as unknown as AudioNode, { run: () => undefined } as unknown as Renderer);
    const [near, far] = [scene.emitter(), scene.emitter()];
    near.at = { x: 10, y: 2, z: 0 };
    far.at = { x: 1e7, y: 0, z: 0 };
    const each: number[] = [];
    for (let k = 0; k < beats; k++) {
      asks = 0;
      scene.hear({ ear: { x: 0, y: 5, z: -k * move, yaw: 0 }, ground, medium: { absorb: 1, speed: 340 }, level: 1, cutoff: 20000, soft: 0, ...more }, k * 0.1);
      each.push(asks);
    }
    return { each, near, far, scene };
  };
  it('is not at all where there is no air', () => {
    expect(heard({ level: 0 }, 5).each).toEqual([0, 0, 0, 0, 0]);
  });
  it('is twice a second at most, its slopes and what stands over its echoes; a sound too far to be heard costs nothing', () => {
    const { each, near, far, scene } = heard({}, 11);
    expect(scene.land.length).toBeGreaterThan(4);
    expect(near.heard!.echoes.length).toBeGreaterThan(0);
    expect(far.heard).toBeNull();
    expect(each[0]).toBeGreaterThan(500);
    expect(each.filter((n) => n > 100).length).toBeLessThanOrEqual(3);
  });
});
