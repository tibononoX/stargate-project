// The free camera's flight (src/tuner/camera/flight.ts): free in space, turning about its own axes, going straight, as the renderer takes it.
import { describe, expect, it } from 'vitest';
import { atHeight, craftOf, flyerOf, levelled, moved, rightOf, turned, type Craft } from '../src/tuner/camera/flight.ts';
import { RADIUS, wayTo, type V3 } from '../src/tuner/camera/globe.ts';

const RAD = Math.PI / 180;
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
/** Its ways of length 1 and square to each other. */
const square = (c: Craft) => {
  expect(Math.hypot(...c.ahead)).toBeCloseTo(1, 9);
  expect(Math.hypot(...c.up)).toBeCloseTo(1, 9);
  expect(dot(c.ahead, c.up)).toBeCloseTo(0, 9);
};
const angle = (a: number, b: number) => Math.abs(((a - b + 3 * Math.PI) % (2 * Math.PI)) - Math.PI);

describe("the free camera's flight", () => {
  it('is taken as the land lies under it, and back, wherever it is over the planet and however it is turned', () => {
    for (const [x, z] of [[0, 0], [300_000, -1_000_000], [-9_000_000, 4_000_000], [Math.PI * RADIUS * 0.999, 0]] as const)
      for (const [yaw, pitch, roll] of [[0, 0, 0], [40, 30, 0], [-150, -70, 25], [100, 89, -170]] as const) {
        const f = { up: wayTo(x, z), y: 5000, yaw: yaw * RAD, pitch: pitch * RAD };
        const c = craftOf(f, roll * RAD);
        square(c);
        const back = flyerOf(c);
        expect(back.y).toBeCloseTo(5000, 3);
        expect(Math.hypot(...back.up.map((v, i) => v - f.up[i]!))).toBeLessThan(1e-9);
        expect(back.pitch).toBeCloseTo(f.pitch, 6);
        expect(angle(back.yaw, f.yaw)).toBeLessThan(1e-6);
        expect(angle(back.roll, roll * RAD)).toBeLessThan(1e-6);
      }
  });

  it('turns about its own axes: round, up and down past straight up, rolling', () => {
    const level = craftOf({ up: wayTo(0, 0), y: 1000, yaw: 0, pitch: 0 });
    // Round: as the land has it, when it is level.
    const round = flyerOf(turned(level, 30 * RAD, 0, 0));
    expect(round.yaw / RAD).toBeCloseTo(30, 6);
    expect(round.pitch).toBeCloseTo(0, 9);
    expect(round.roll).toBeCloseTo(0, 9);
    // Looking up past straight up: now looking back, upside down.
    let c = level;
    for (let k = 0; k < 120; k++) c = turned(c, 0, -RAD, 0);
    square(c);
    const over = flyerOf(c);
    expect(angle(over.yaw, Math.PI)).toBeLessThan(1e-6);
    expect(over.pitch / RAD).toBeCloseTo(-60, 5);
    expect(angle(over.roll, Math.PI)).toBeLessThan(1e-6);
    // Rolling to its right: its up turned that way.
    const rolled = turned(level, 0, 0, 20 * RAD);
    expect(flyerOf(rolled).roll / RAD).toBeCloseTo(20, 6);
    expect(dot(rolled.up, rightOf(level))).toBeGreaterThan(0);
  });

  it('keeps level with the land when asked, and goes back to it', () => {
    const ground = wayTo(0, 0);
    let c = craftOf({ up: ground, y: 1000, yaw: 0, pitch: 0 });
    for (let k = 0; k < 200; k++) c = turned(c, 0.7 * RAD, 1.3 * RAD, 2 * RAD, ground);
    square(c);
    const f = flyerOf(c);
    expect(Math.abs(f.roll)).toBeLessThan(1e-6);
    // (Never over straight down.)
    expect(f.pitch / RAD).toBeLessThan(89.5);
    const rolled = turned(craftOf({ up: ground, y: 1000, yaw: 0.4, pitch: 0.3 }), 0, 0, 1);
    const back = flyerOf(levelled(rolled, 1));
    expect(Math.abs(back.roll)).toBeLessThan(1e-6);
    expect(back.pitch).toBeCloseTo(0.3, 6);
  });

  it('goes straight, never carried round the planet: flying level it rises off its curve', () => {
    const c = craftOf({ up: wayTo(0, 0), y: 1000, yaw: 0, pitch: 0 });
    const far = moved(c, [0, 0, 100_000]);
    expect(Math.hypot(...far.at.map((v, i) => v - c.at[i]!))).toBeCloseTo(100_000, 3);
    // (Some d² / 2R over where it was.)
    expect(flyerOf(far).y - 1000).toBeCloseTo(Math.hypot(RADIUS + 1000, 100_000) - RADIUS - 1000, 3);
    // Its way ahead the same among the stars: not turned with the land.
    expect(far.ahead).toEqual(c.ahead);
    // (So it looks a little up from there: the land has curved away under it.)
    expect(flyerOf(far).pitch).toBeLessThan(0);
    // Up, along its own up; put back over the ground.
    expect(flyerOf(moved(c, [0, 500, 0])).y).toBeCloseTo(1500, 6);
    expect(flyerOf(atHeight(far, 1000)).y).toBeCloseTo(1000, 6);
  });
});
