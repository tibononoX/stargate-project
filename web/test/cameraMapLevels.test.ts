// Play in 3D's map and compass (src/tuner/camera/mapLevels.ts; the owner's request, 2026-12-13).
import { describe, expect, it } from 'vitest';
import type { V3 } from '../src/tuner/camera/globe.ts';
import { gateBasis } from '../src/tuner/camera/heavens.ts';
import {
  BAND, GROUND_HIGH, LEVELS, ORBIT_FROM, POIS, SPACE_FROM, bearingOf, farWords, inFrom, keptOn, levelFor, marks, northAt, offHeading, onBall, onScreen, outFrom,
  situationOf, wayTowards, zoomed,
} from '../src/tuner/camera/mapLevels.ts';

const R = 6_000_000;
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v);
  return [v[0] / n, v[1] / n, v[2] / n];
};
/** A latitude and longitude, the planet turning about y (right-handed: x towards -z), its longitude growing to the east as it turns. */
const at = (lat: number, lon: number): V3 => {
  const [a, o] = [(lat * Math.PI) / 180, (lon * Math.PI) / 180];
  return [Math.cos(a) * Math.cos(o), Math.sin(a), -Math.cos(a) * Math.sin(o)];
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

  it('zooms the ground within its heights', () => {
    expect(zoomed(900, 1, GROUND_HIGH)).toBeCloseTo(1125);
    expect(zoomed(900, -40, GROUND_HIGH)).toBe(GROUND_HIGH[0]);
    expect(zoomed(900, 40, GROUND_HIGH)).toBe(GROUND_HIGH[1]);
  });

  it("puts the gate on its world's ball at its own meridian and latitude, and a place east of it to its east", () => {
    for (const [latitude, facing] of [[23, 0.4], [-41, 2.9]] as const) {
      const basis = gateBasis(latitude, facing);
      const gate = onBall([0, 1, 0], basis);
      const phi = (latitude * Math.PI) / 180;
      expect(gate[0]).toBeCloseTo(Math.cos(phi));
      expect(gate[1]).toBeCloseTo(0);
      expect(gate[2]).toBeCloseTo(Math.sin(phi));
      // (A step east of the gate, along the ground: east on the ball, as the system map turns it.)
      const step = 0.01;
      const east = onBall([basis.east[0] * step, Math.sqrt(1 - step * step), basis.east[2] * step], basis);
      expect(east[1]).toBeGreaterThan(0.009);
      // (And the compass, at the gate, reads that way as the east.)
      expect(bearingOf([0, 1, 0], basis.east, basis.axis)).toBeCloseTo(90);
    }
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
  it('reads north, east, south and west, the east the way the planet turns', () => {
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
