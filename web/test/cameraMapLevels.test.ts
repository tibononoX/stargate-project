// Play in 3D's map and compass (src/tuner/camera/mapLevels.ts; the owner's request, 2026-12-13).
import { describe, expect, it } from 'vitest';
import type { V3 } from '../src/tuner/camera/globe.ts';
import {
  BAND, GROUND_HIGH, LEVELS, ORBIT_FAR, ORBIT_FROM, POIS, SPACE_FROM, bearingOf, farWords, inFrom, keptOn, levelFor, marks, northAt, offHeading, onScreen,
  orbitDragged, orbitOnScreen, orbitZoomed, outFrom, situationOf, wayTowards, zoomed,
} from '../src/tuner/camera/mapLevels.ts';

const R = 6_000_000;
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v);
  return [v[0] / n, v[1] / n, v[2] / n];
};
/** A latitude and longitude, the planet turning about y, its longitude from x towards z. */
const at = (lat: number, lon: number): V3 => {
  const [a, o] = [(lat * Math.PI) / 180, (lon * Math.PI) / 180];
  return [Math.cos(a) * Math.cos(o), Math.sin(a), Math.cos(a) * Math.sin(o)];
};
const AXIS: V3 = [0, 1, 0];

describe("Play in 3D's map levels", () => {
  it('opens the level that fits where the player is', () => {
    expect(situationOf({ flying: false, high: 0 }, R)).toBe('walking');
    expect(situationOf({ flying: true, high: ORBIT_FROM - 1 }, R)).toBe('low');
    expect(situationOf({ flying: true, high: ORBIT_FROM }, R)).toBe('orbit');
    expect(situationOf({ flying: true, high: SPACE_FROM * R }, R)).toBe('space');
    expect(situationOf({ flying: false, high: 0, inShip: true }, R)).toBe('ship');
    expect(['walking', 'low', 'orbit', 'space', 'ship'].map((s) => levelFor(s as never))).toEqual(['ground', 'ground', 'orbit', 'system', 'system']);
  });

  it('goes out and in a level at a time', () => {
    expect(LEVELS).toEqual(['ground', 'orbit', 'system', 'galaxy']);
    expect(outFrom('ground')).toBe('orbit');
    expect(outFrom('galaxy')).toBeNull();
    expect(inFrom('system')).toBe('orbit');
    expect(inFrom('ground')).toBeNull();
  });

  it('zooms the ground within its heights, and the orbit within its distances', () => {
    expect(zoomed(900, 1, GROUND_HIGH)).toBeCloseTo(1125);
    expect(zoomed(900, -40, GROUND_HIGH)).toBe(GROUND_HIGH[0]);
    expect(zoomed(900, 40, GROUND_HIGH)).toBe(GROUND_HIGH[1]);
    expect(orbitZoomed({ up: [0, 1, 0], far: 3 }, 99).far).toBeCloseTo(ORBIT_FAR[1]);
    expect(orbitZoomed({ up: [0, 1, 0], far: 3 }, -99).far).toBeCloseTo(ORBIT_FAR[0]);
  });

  it('turns the planet under the orbit with the mouse, and shows the point under it in the middle', () => {
    const o = { up: [0, 1, 0] as V3, far: 3 };
    const centre = orbitOnScreen(o, o.up, 800, 1600, 900)!;
    expect(centre.x).toBeCloseTo(800);
    expect(centre.y).toBeCloseTo(450);
    // (Dragged right, the point that was in the middle goes right with the mouse.)
    const moved = orbitDragged(o, 100, 0, 900, 60);
    expect(orbitOnScreen(moved, o.up, 800, 1600, 900)!.x).toBeGreaterThan(820);
    // (The far side is hidden behind the planet.)
    expect(orbitOnScreen(o, [0, -1, 0], 800, 1600, 900)).toBeNull();
  });

  it('puts a point of the chart on the screen, and keeps one off it at its edge', () => {
    // (Looking straight ahead, along -z: a point ahead in the middle, one to the right on the right, one behind nowhere.)
    const eye = { x: 0, y: 0, z: 0, yaw: 0, pitch: 0 };
    expect(onScreen(eye, { x: 0, y: 0, z: -10 }, 500, 1000, 600)).toEqual({ x: 500, y: 300 });
    expect(onScreen(eye, { x: 1, y: 0, z: -10 }, 500, 1000, 600)!.x).toBeGreaterThan(500);
    expect(onScreen(eye, { x: 0, y: 1, z: -10 }, 500, 1000, 600)!.y).toBeLessThan(300);
    expect(onScreen(eye, { x: 0, y: 0, z: 10 }, 500, 1000, 600)).toBeNull();
    expect(keptOn({ x: -50, y: 300 }, 1000, 600, 20)).toEqual({ x: 20, y: 300, off: true });
    expect(keptOn({ x: 400, y: 300 }, 1000, 600, 20)).toEqual({ x: 400, y: 300, off: false });
  });
});

describe("Play in 3D's compass", () => {
  it('reads north, east, south and west where the longitude grows to the east', () => {
    const here = at(10, 30);
    const north = northAt(here, AXIS);
    expect(bearingOf(here, north, AXIS)).toBeCloseTo(0);
    expect(wayTowards(here, at(10, 31), AXIS, R).bearing).toBeCloseTo(90, 0);
    expect(wayTowards(here, at(9, 30), AXIS, R).bearing).toBeCloseTo(180, 0);
    expect(wayTowards(here, at(10, 29), AXIS, R).bearing).toBeCloseTo(270, 0);
  });

  it('tells how far a place is along the ground', () => {
    const { distance } = wayTowards(at(0, 0), at(0, 90), AXIS, R);
    expect(distance).toBeCloseTo((Math.PI / 2) * R, 0);
    expect(wayTowards(at(0, 0), unit([1, 0, 1e-9]), AXIS, R).distance).toBeLessThan(1);
  });

  it('puts a place on its band by how far off where one looks', () => {
    expect(offHeading(10, 350)).toBe(20);
    expect(offHeading(350, 10)).toBe(-20);
    expect(offHeading(180, 0)).toBe(-180);
    expect(BAND).toBeGreaterThan(60);
    const m = marks();
    expect(m).toHaveLength(72);
    expect(m.filter((x) => x.big).map((x) => x.label)).toEqual(['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW']);
    expect(m.find((x) => x.deg === 15)!.label).toBe('15');
    expect(m.find((x) => x.deg === 5)!.label).toBeNull();
  });

  it('says distances in words, and knows the gate', () => {
    expect(farWords(420.4)).toBe('420 m');
    expect(farWords(2350)).toBe('2.4 km');
    expect(farWords(123_456)).toBe('123 km');
    expect(POIS.map((p) => p.id)).toEqual(['gate']);
  });
});
