// The camera of the camera match (CameraMatch.tsx), which the owner moves by hand until a 3D model lies on a picture of the real thing
// (their request, 2026-12-11): the measuring rig's own camera, so its numbers go to it as they are. Its eye, m; which way it looks (`yaw`:
// 0 towards -z, 90 towards -x; `pitch` up from level; `roll` turning the picture), degrees; its focal length and the picture's centre on the
// lens, in the picture's pixels. It turns round a point it keeps in the middle of its view, so far ahead (`dist`). Pure.

export type V3 = [number, number, number];
export type MatchCamera = { e: V3; yaw: number; pitch: number; roll: number; f: number; cx: number; cy: number; dist: number };

const RAD = Math.PI / 180;
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 => {
  const l = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** Which way it looks, and its picture's right and up. */
export function basis(c: Pick<MatchCamera, 'yaw' | 'pitch' | 'roll'>): { d: V3; right: V3; up: V3 } {
  const [y, p, r] = [c.yaw * RAD, c.pitch * RAD, c.roll * RAD];
  const d: V3 = [-Math.sin(y) * Math.cos(p), Math.sin(p), -Math.cos(y) * Math.cos(p)];
  const right0 = unit(cross(d, [0, 1, 0]));
  const up0 = cross(right0, d);
  const right = unit([right0[0] * Math.cos(r) + up0[0] * Math.sin(r), right0[1] * Math.cos(r) + up0[1] * Math.sin(r), right0[2] * Math.cos(r) + up0[2] * Math.sin(r)]);
  const up = unit([up0[0] * Math.cos(r) - right0[0] * Math.sin(r), up0[1] * Math.cos(r) - right0[1] * Math.sin(r), up0[2] * Math.cos(r) - right0[2] * Math.sin(r)]);
  return { d, right, up };
}

/** Where a point shows in the picture, in its pixels, and how far ahead of the eye it is (m). */
export function project(c: MatchCamera, p: V3): [number, number, number] {
  const { d, right, up } = basis(c);
  const q: V3 = [p[0] - c.e[0], p[1] - c.e[1], p[2] - c.e[2]];
  const z = dot(q, d);
  return [c.cx + (c.f * dot(q, right)) / z, c.cy - (c.f * dot(q, up)) / z, z];
}

/** The point it turns round. */
export const pivotOf = (c: MatchCamera): V3 => {
  const { d } = basis(c);
  return [c.e[0] + d[0] * c.dist, c.e[1] + d[1] * c.dist, c.e[2] + d[2] * c.dist];
};

/** Its eye moved round the point it turns round, by so many degrees. */
export function orbited(c: MatchCamera, yaw: number, pitch: number): MatchCamera {
  const pivot = pivotOf(c);
  const next = { ...c, yaw: c.yaw + yaw, pitch: Math.max(-89.9, Math.min(89.9, c.pitch + pitch)) };
  const { d } = basis(next);
  return { ...next, e: [pivot[0] - d[0] * c.dist, pivot[1] - d[1] * c.dist, pivot[2] - d[2] * c.dist] };
}

/** It and the point it turns round slid so that what is there moves by so many of the picture's pixels (right, down). */
export function slid(c: MatchCamera, dx: number, dy: number): MatchCamera {
  const { right, up } = basis(c);
  const k = c.dist / c.f;
  return { ...c, e: [c.e[0] - (right[0] * dx - up[0] * dy) * k, c.e[1] - (right[1] * dx - up[1] * dy) * k, c.e[2] - (right[2] * dx - up[2] * dy) * k] };
}

/** It brought nearer the point it turns round (`k` < 1) or taken back. */
export function dollied(c: MatchCamera, k: number): MatchCamera {
  const pivot = pivotOf(c);
  const { d } = basis(c);
  const dist = Math.max(0.2, Math.min(400, c.dist * k));
  return { ...c, dist, e: [pivot[0] - d[0] * dist, pivot[1] - d[1] * dist, pivot[2] - d[2] * dist] };
}

/** How wide it sees, up and down, for a picture so high: degrees. */
export const fovOf = (c: MatchCamera, h: number) => (2 * Math.atan(h / 2 / c.f)) / RAD;

/** It seeing so wide (degrees, up and down); if `keep`, gone nearer or back so that what is at the point it turns round stays as big. */
export function widened(c: MatchCamera, h: number, fov: number, keep: boolean): MatchCamera {
  const f = h / 2 / Math.tan((Math.max(1, Math.min(150, fov)) * RAD) / 2);
  const next = { ...c, f };
  return keep ? dollied(next, f / c.f) : next;
}

/** A camera looking at `pivot` from so far, so many degrees round and up, seeing `fov` degrees, its lens on the picture's middle. */
export function looking(pivot: V3, dist: number, yaw: number, pitch: number, fov: number, w: number, h: number): MatchCamera {
  const c: MatchCamera = { e: [0, 0, 0], yaw, pitch, roll: 0, f: h / 2 / Math.tan((fov * RAD) / 2), cx: w / 2, cy: h / 2, dist };
  const { d } = basis(c);
  return { ...c, e: [pivot[0] - d[0] * dist, pivot[1] - d[1] * dist, pivot[2] - d[2] * dist] };
}

/**
 * The matrix (WebGL's, by columns) that draws a point where `project` puts it, on a stage `W`×`H` px where the picture's pixel (x, y) is at
 * (ox + sx·x, oy + sy·y): sx negative for a picture shown mirrored. Depth from `near` to `far`, m.
 */
export function clipMatrix(c: MatchCamera, W: number, H: number, ox: number, oy: number, sx: number, sy: number, near = 0.05, far = 500): Float32Array {
  const { d, right, up } = basis(c);
  // In the eye's frame: across = q·right, high = q·up, ahead = q·d. On the stage: X = ox + sx (cx + f across/ahead), the same for Y.
  const ax = (2 * sx * c.f) / W;
  const bx = (2 * (ox + sx * c.cx)) / W - 1;
  const ay = (2 * sy * c.f) / H;
  const by = 1 - (2 * (oy + sy * c.cy)) / H;
  const A = (far + near) / (far - near);
  const B = (-2 * far * near) / (far - near);
  // Rows of clip = M · (p - e): x = ax·across + bx·ahead, y = ay·high + by·ahead, z = A·ahead + B, w = ahead.
  const rows: [V3, number][] = [
    [[ax * right[0] + bx * d[0], ax * right[1] + bx * d[1], ax * right[2] + bx * d[2]], 0],
    [[ay * up[0] + by * d[0], ay * up[1] + by * d[1], ay * up[2] + by * d[2]], 0],
    [[A * d[0], A * d[1], A * d[2]], B],
    [[d[0], d[1], d[2]], 0],
  ];
  const m = new Float32Array(16);
  rows.forEach(([v, k], r) => {
    m[r] = v[0];
    m[4 + r] = v[1];
    m[8 + r] = v[2];
    m[12 + r] = k - dot(v, c.e);
  });
  return m;
}
