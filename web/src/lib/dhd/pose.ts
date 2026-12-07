// How the DHD is held before an eye: where its middle is on the screen, how big, how near, how it is turned. The panel's and
// the one standing by the gate are two poses of the same DHD, and it goes from one to the other as the panel is opened and
// put away (features/DhdFace.tsx). Places in the head's frame (layout.ts), px on the screen. Pure.
import { blend, facing, mix, turn, undo, type Quat } from '../character/rig/math.ts';
import type { Rect } from '../glSurface.ts';

type V3 = readonly [number, number, number];

/**
 * `at`: its middle on the screen, px; `focal`: px a metre at one metre off; `far`: how far its middle is, m; `skew`: how far aside of where
 * the eye looks that is (right, up; a metre a metre off): an eye that looks level sees what stands low a little aslant; `turned`: from its
 * own frame to the eye's (right, up, towards the eye).
 */
export type Pose = { at: readonly [number, number]; focal: number; far: number; skew: readonly [number, number]; turned: Quat };

/** The pose of a DHD seen from `eye` (a place in its frame), the eye's ways `right`, `up` and `ahead` in it, looking at (cx, cy) px. */
export function poseFrom(eye: V3, right: V3, up: V3, ahead: V3, cx: number, cy: number, focal: number): Pose {
  const along = (v: V3) => -(v[0] * eye[0] + v[1] * eye[1] + v[2] * eye[2]);
  const far = along(ahead);
  const skew = [along(right) / far, along(up) / far] as const;
  return { at: [cx + focal * skew[0], cy - focal * skew[1]], focal, far, skew, turned: facing([right[0], up[0], -ahead[0]], [right[1], up[1], -ahead[1]], [right[2], up[2], -ahead[2]]) };
}

/** Where a place of it is on the screen, px. */
export function posed(p: Pose, at: V3): [number, number] {
  const [x, y, back] = turn(p.turned, at);
  const k = p.focal / (p.far - back);
  return [p.at[0] + k * (x + p.skew[0] * back), p.at[1] - k * (y + p.skew[1] * back)];
}

/** The eye's place in its frame. */
export const eyeOfPose = (p: Pose): V3 => turn(undo(p.turned), [-p.skew[0] * p.far, -p.skew[1] * p.far, p.far]);

/** From one pose to another, 0 to 1: as it grows, evenly to the eye. */
export function between(a: Pose, b: Pose, t: number): Pose {
  if (t <= 0) return a;
  if (t >= 1) return b;
  const far = mix(a.far, b.far, t);
  const size = (a.focal / a.far) ** (1 - t) * (b.focal / b.far) ** t;
  return { at: [mix(a.at[0], b.at[0], t), mix(a.at[1], b.at[1], t)], focal: size * far, far, skew: [mix(a.skew[0], b.skew[0], t), mix(a.skew[1], b.skew[1], t)], turned: blend(a.turned, b.turned, t) };
}

/** The same as a matrix (by columns) into the clip space of a layer laid at `box`, px; nearest 0.3 m. */
export function poseMatrix(p: Pose, box: Rect): Float32Array {
  const [near, end] = [0.3, p.far + 4];
  const columns = ([[1, 0, 0], [0, 1, 0], [0, 0, 1]] as const).map((axis) => turn(p.turned, axis));
  const [kx, ky] = [(2 * p.focal) / box.w, (2 * p.focal) / box.h];
  const mx = (2 * (p.at[0] - box.x)) / box.w - 1;
  const my = 1 - (2 * (p.at[1] - box.y)) / box.h;
  const kz = (end + near) / (end - near);
  return new Float32Array([
    ...columns.flatMap(([x, y, back]) => [kx * (x + p.skew[0] * back) - mx * back, ky * (y + p.skew[1] * back) - my * back, -kz * back, -back]),
    mx * p.far, my * p.far, kz * p.far - (2 * end * near) / (end - near), p.far,
  ]);
}

/** The smallest box round places of it, px, whole pixels, within `view`. */
export function boxOf(p: Pose, places: readonly V3[], view: { width: number; height: number }, room = 2): Rect {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const at of places) {
    const [x, y] = posed(p, at);
    x0 = Math.min(x0, x);
    x1 = Math.max(x1, x);
    y0 = Math.min(y0, y);
    y1 = Math.max(y1, y);
  }
  return within({ x: x0 - room, y: y0 - room, w: x1 - x0 + 2 * room, h: y1 - y0 + 2 * room }, view);
}

/** A box's part in the view, on whole pixels (a pixel at least). */
export function within(b: Rect, view: { width: number; height: number }): Rect {
  const x = Math.floor(Math.min(view.width - 1, Math.max(0, b.x)));
  const y = Math.floor(Math.min(view.height - 1, Math.max(0, b.y)));
  return { x, y, w: Math.max(1, Math.ceil(Math.min(view.width, b.x + b.w)) - x), h: Math.max(1, Math.ceil(Math.min(view.height, b.y + b.h)) - y) };
}

/** A box round two. */
export function round(a: Rect, b: Rect): Rect {
  const x = Math.min(a.x, b.x);
  const y = Math.min(a.y, b.y);
  return { x, y, w: Math.max(a.x + a.w, b.x + b.w) - x, h: Math.max(a.y + a.h, b.y + b.h) - y };
}
