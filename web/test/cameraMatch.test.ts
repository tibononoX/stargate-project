// The camera match's camera (src/tuner/match/camera.ts): the rig's own, turned, slid, brought nearer and widened by hand, and drawn by
// WebGL where it says a point shows.
import { describe, expect, it } from 'vitest';
import { clipMatrix, dollied, fovOf, looking, orbited, pivotOf, project, slid, widened, type V3 } from '../src/tuner/match/camera.ts';

const cam = { ...looking([0, 1.3, 0], 12, 35, -10, 40, 1600, 900), roll: 3, cx: 830, cy: 430 };
const near = (a: readonly number[], b: readonly number[], d = 1e-6) => a.forEach((v, i) => expect(v).toBeCloseTo(b[i]!, -Math.log10(d)));

describe('the camera match', () => {
  it('shows the point it turns round at the lens centre, so far ahead', () => {
    const [x, y, z] = project(cam, pivotOf(cam));
    near([x, y, z], [830, 430, 12]);
  });

  it('turns round that point, keeping it there and as far', () => {
    const turned = orbited(cam, 30, 12);
    near(pivotOf(turned), pivotOf(cam));
    near(project(turned, pivotOf(cam)), [830, 430, 12]);
    expect(turned.yaw).toBeCloseTo(65, 9);
    expect(orbited(cam, 0, 200).pitch).toBeLessThan(90);
  });

  it('slides so that what is there moves by as many pixels as asked', () => {
    const p: V3 = [0.4, 1.9, -0.6];
    const [x, y] = project(cam, p);
    const [x2, y2] = project(slid(cam, 25, -12), p);
    // (Exact for points as far as the one it turns round; nearly so for others.)
    const [cx, cy] = project(slid(cam, 25, -12), pivotOf(cam));
    near([cx, cy], [830 + 25, 430 - 12]);
    expect(Math.abs(x2 - x - 25)).toBeLessThan(2);
    expect(Math.abs(y2 - y + 12)).toBeLessThan(2);
  });

  it('comes nearer and widens, keeping what is at that point as big if asked', () => {
    expect(dollied(cam, 0.5).dist).toBeCloseTo(6, 9);
    near(pivotOf(dollied(cam, 0.5)), pivotOf(cam));
    const wide = widened(cam, 900, 60, true);
    expect(fovOf(wide, 900)).toBeCloseTo(60, 9);
    const off: V3 = [pivotOf(cam)[0], pivotOf(cam)[1] + 0.01, pivotOf(cam)[2]];
    const size = (c: typeof cam) => Math.hypot(project(c, off)[0] - project(c, pivotOf(c))[0], project(c, off)[1] - project(c, pivotOf(c))[1]);
    // (As big within a part in a thousand: the step off it is not square to the way it looks.)
    expect(Math.abs(size(wide) / size(cam) - 1)).toBeLessThan(1e-3);
    expect(widened(cam, 900, 60, false).dist).toBe(cam.dist);
  });

  it('draws a point with WebGL where it says it shows, on a stage where the picture is placed, mirrored or not', () => {
    const [W, H] = [1200, 700];
    for (const [ox, oy, sx, sy] of [
      [40, 20, 0.7, 0.7],
      [1160, 20, -0.7, 0.7],
    ] as const) {
      const m = clipMatrix(cam, W, H, ox, oy, sx, sy);
      for (const p of [
        [0, 0, 0],
        [1.5, 2.2, 3],
        [-1.8, 0.4, -4],
      ] as V3[]) {
        const c = [0, 1, 2, 3].map((r) => m[r]! * p[0] + m[4 + r]! * p[1] + m[8 + r]! * p[2] + m[12 + r]!);
        const [x, y, z] = project(cam, p);
        near([((c[0]! / c[3]! + 1) / 2) * W, ((1 - c[1]! / c[3]!) / 2) * H, c[3]!], [ox + sx * x, oy + sy * y, z], 1e-4);
        expect(Math.abs(c[2]! / c[3]!)).toBeLessThan(1);
      }
    }
  });
});
