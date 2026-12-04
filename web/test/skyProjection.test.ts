// The sky as the gate's view sees it (a wide-angle camera): bodies' daily paths turn about a point below the
// horizon and never fold back (the moons go through the same projection as the sun), the sun goes left to
// right in the north and right to left in the south, the stars turn about the pole below the horizon in front.
import { bodyAt, deriveEnvironment, skyClock, westIsRight, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { litToward, skyPoint, starPole, starTurn } from '../src/lib/skyProjection.ts';

const base: Environment = deriveEnvironment(4242, { front: 'green', mid: 'green', sky: 'blue' });
const at = (latitude: number): Environment => ({ ...base, day: { minutes: 24, offset: 0, latitude } });
const minute = 60_000;
const vw = 1920;
const horizon = 500;

describe('the sky on the screen', () => {
  it("never draws a visible path folding back: the sun only moves one way across the screen while it is up", () => {
    // Every latitude and declination (a summer sun far north passes behind the view: it leaves by the side).
    for (let latitude = -78; latitude <= 78; latitude += 6) {
      for (let declination = -25; declination <= 25; declination += 5) {
        let prev: number | null = null;
        for (let i = 0; i <= 720; i++) {
          const b = bodyAt((i / 720) * 2 * Math.PI - Math.PI, declination, latitude);
          const p = skyPoint(b, vw, horizon);
          if (b.altitude < 0 || p.x < -0.2 * vw || p.x > 1.2 * vw || p.y < 0) {
            prev = null;
            continue;
          }
          if (prev !== null) expect((p.x - prev) * westIsRight(latitude), `latitude ${latitude}, declination ${declination}`).toBeGreaterThanOrEqual(-1e-9);
          prev = p.x;
        }
      }
    }
  });

  it('turns every visible path about a point below the horizon, the horizon itself a straight line', () => {
    const centre = (a: { x: number; y: number }, b: { x: number; y: number }, c: { x: number; y: number }) => {
      const d = 2 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
      const a2 = a.x ** 2 + a.y ** 2;
      const b2 = b.x ** 2 + b.y ** 2;
      const c2 = c.x ** 2 + c.y ** 2;
      return { x: (a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d, y: (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d };
    };
    for (const [latitude, declination] of [[45, 20], [45, -20], [65, 20], [-30, -20], [-30, 20], [5, 0]] as const) {
      // Three moments while it is well up: before noon, noon, after.
      const at = (h: number) => skyPoint(bodyAt(h, declination, latitude), vw, horizon);
      const c = centre(at(-0.6), at(0), at(0.6));
      expect(c.y, `latitude ${latitude}, declination ${declination}`).toBeGreaterThan(horizon);
    }
    for (const across of [-0.9, -0.3, 0.4, 0.8]) expect(skyPoint({ altitude: 0, across, ahead: Math.sqrt(1 - across * across) }, vw, horizon).y).toBeCloseTo(horizon, 9);
  });

  it('sends the sun left to right in the north, right to left in the south, the stars turning with it', () => {
    const morning = (latitude: number) => skyClock(at(latitude), 7, 9 * minute).sun.across;
    expect(morning(45)).toBeLessThan(0);
    expect(morning(-45)).toBeGreaterThan(0);
    expect(starTurn(45)).toBe(1);
    expect(starTurn(-45)).toBe(-1);
    expect(Math.sign(skyClock(at(-45), 7, 6 * minute).starRotation)).toBe(-1);
  });

  it('turns the stars about the pole in front of the view, below the horizon (on it at the equator)', () => {
    expect(starPole(vw, horizon, 0).y).toBeCloseTo(horizon, 6);
    expect(starPole(vw, horizon, 50).y).toBeGreaterThan(horizon);
    expect(starPole(vw, horizon, -50).y).toBeCloseTo(starPole(vw, horizon, 50).y, 6);
  });
});

describe('which way a lit side faces (moons and the gas giant alike)', () => {
  const angle = (a: number, b: number) => Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b)));

  it('faces the sun along the sky: left when it is to the left, down when it is below the horizon under the body', () => {
    expect(angle(litToward({ altitude: 30, across: 0 }, { altitude: 30, across: -0.3 }, vw, horizon), Math.PI)).toBeLessThan(0.4);
    expect(angle(litToward({ altitude: 30, across: 0 }, { altitude: -40, across: 0 }, vw, horizon), Math.PI / 2)).toBeLessThan(1e-6);
  });

  it('points at where the sun is drawn when the two are close (where a straight line and the arc agree)', () => {
    for (const [body, sun] of [
      [{ altitude: 20, across: 0.2 }, { altitude: 23, across: 0.24 }],
      [{ altitude: 50, across: -0.3 }, { altitude: 47, across: -0.33 }],
    ] as const) {
      const a = skyPoint(body, vw, horizon);
      const b = skyPoint(sun, vw, horizon);
      expect(angle(litToward(body, sun, vw, horizon), Math.atan2(b.y - a.y, b.x - a.x))).toBeLessThan(0.05);
    }
  });

  it('is the same for a body given with its share ahead or without (the giant, placed in front)', () => {
    const across = 0.3;
    const altitude = 25;
    const ahead = Math.sqrt(1 - across * across - Math.sin((altitude * Math.PI) / 180) ** 2);
    const sun = { altitude: -10, across: -0.6, ahead: 0.5 };
    expect(litToward({ altitude, across, ahead }, sun, vw, horizon)).toBeCloseTo(litToward({ altitude, across }, sun, vw, horizon), 9);
  });
});
