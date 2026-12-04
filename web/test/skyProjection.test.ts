// The sky as the gate's view sees it: bodies' daily paths are ellipses on the screen (the moons go through the
// same projection as the sun), the sun goes left to
// right in the north and right to left in the south, the stars turn about the pole below the horizon in front.
import { deriveEnvironment, skyClock, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { skyPoint, starPole, starTurn } from '../src/lib/skyProjection.ts';

const base: Environment = deriveEnvironment(4242, { front: 'green', mid: 'green', sky: 'blue' });
const at = (latitude: number): Environment => ({ ...base, day: { minutes: 24, offset: 0, latitude } });
const minute = 60_000;
const vw = 1920;
const horizon = 500;

describe('the sky on the screen', () => {
  it("draws the sun's daily path as an ellipse, round at its top (not peaked), at any latitude", () => {
    for (const latitude of [-60, -5, 0, 5, 45, 70]) {
      const env = at(latitude);
      const p = (t: number) => skyPoint(skyClock(env, 7, t * 24 * minute).sun, vw, horizon);
      // x = a sin H, y = b + c cos H: a from 6 h (H = -90°), b from there, c from noon.
      const six = p(0.25);
      const noon = p(0.5);
      const a = Math.abs(six.x - vw / 2);
      const c = noon.y - six.y;
      for (const t of [0.05, 0.2, 0.33, 0.41, 0.47, 0.53, 0.6, 0.7, 0.9]) {
        const q = p(t);
        expect(((q.x - vw / 2) / a) ** 2 + ((q.y - six.y) / c) ** 2, `latitude ${latitude}, ${t}`).toBeCloseTo(1, 6);
      }
    }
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
