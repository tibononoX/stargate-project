// How far a tree may be stretched in its pictures (glTrees.ts bakeImpostor). Pure.
type V3 = [number, number, number];
/**
 * How much to stretch a tree across (x, z) and up (y) round its middle as its pictures are baked, so that it fills them: the least ellipsoid round its middle
 * holding every corner (`corners`, STRIDE apart, its place first), made its sphere's (`radius`). A spruce, as tall as its sphere and a third as wide, filled a
 * third of each picture across: its boughs some 25 px of 96 (the owner saw them blocky, 2026-12-14). The impostor reads them stretched the same (impostorAt's p
 * and toward times it).
 */
export function squashOf(corners: Float32Array, centre: V3, radius: number, stride: number): V3 {
  let [across, up] = [1e-3, 1e-3];
  for (let i = 0; i < corners.length; i += stride) {
    across = Math.max(across, Math.hypot(corners[i]! - centre[0], corners[i + 2]! - centre[2]));
    up = Math.max(up, Math.abs(corners[i + 1]! - centre[1]));
  }
  let most = 0;
  for (let i = 0; i < corners.length; i += stride) most = Math.max(most, Math.hypot((corners[i]! - centre[0]) / across, (corners[i + 2]! - centre[2]) / across, (corners[i + 1]! - centre[1]) / up));
  const [a, b] = [radius / (across * most), radius / (up * most)];
  return [a, b, a];
}
