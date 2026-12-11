// The spatial sound engine's rules (lib/spatial/): the ways a sound takes to the ear, the land that answers, the air by height.
import { ATMOSPHERE_PRESETS } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { aloft, airAt } from '../src/lib/spatial/air.ts';
import { echoesOf, enclosureOf, landHeard, lateOf, reverberant, surroundings } from '../src/lib/spatial/land.ts';
import { REFERENCE, blocking, bounce, direct, screened, towards, type Ear, type Heights } from '../src/lib/spatial/paths.ts';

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

  it('comes off the ground just after, dull and faint off grass, stronger off rock, not at all from high up', () => {
    const [from, at] = [{ x: 0, y: 2, z: 0 }, ear(0, 1.7, 20)];
    const [grass, rock] = [bounce(from, at, FLAT, AIR, 1)!, bounce(from, at, FLAT, AIR, 0)!];
    const straight = direct(from, at, FLAT, AIR);
    expect(grass.delay - straight.delay).toBeGreaterThan(0);
    expect(grass.delay - straight.delay).toBeLessThan(0.02);
    expect(rock.gain).toBeGreaterThan(2 * grass.gain);
    expect(rock.gain).toBeLessThan(straight.gain);
    expect(grass.cutoff).toBeLessThan(rock.cutoff);
    expect(bounce(from, ear(0, 300, 20), FLAT, AIR, 0)).toBeNull();
  });
});

describe('the land that answers', () => {
  it('finds the slopes that face the ear, none on open ground', () => {
    expect(surroundings({ x: 0, y: 1.7, z: 0 }, FLAT)).toEqual([]);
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

  it('rings on longer as the land closes round; the farther a sound, the more of its echo against it', () => {
    const [open, valley] = [lateOf([]), lateOf(surroundings({ x: 0, y: 1.7, z: 0 }, VALLEY))];
    expect(valley.decay).toBeGreaterThan(open.decay);
    expect(valley.send).toBeGreaterThan(open.send);
    expect(reverberant(400)).toBeGreaterThan(reverberant(20));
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

  it('keeps what is on the ground standing on it, little of it high over it', () => {
    expect(aloft(0)).toBe(1);
    expect(aloft(30)).toBeCloseTo(0.5, 9);
    expect(aloft(500)).toBeLessThan(0.05);
  });
});
