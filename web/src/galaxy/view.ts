// How the galaxy explorer looks at the galaxy (/galaxyexplorer): from so far that nothing gets smaller with distance, Earth
// at the top, tilted from above (0) to its side (90). Pure.
import type { Vec3 } from '../lib/galaxy/system.ts';

/**
 * What is in the middle, how many light years the window's smaller side shows, turned and tilted, in degrees; `stretch`: the
 * heights drawn that many times as high (the galaxy is some thirty times as wide as it is thick).
 */
export type View = { x: number; y: number; z: number; across: number; turn: number; tilt: number; stretch: number };
export type Size = { w: number; h: number };
export const HOME: View = { x: 0, y: 0, z: 0, across: 112_000, turn: 0, tilt: 0, stretch: 5 };

const DEG = Math.PI / 180;
export const fitting = (across: number) => Math.min(160_000, Math.max(20, across));
/** Pixels a light year. */
export const pixels = (view: View, size: Size) => Math.min(size.w, size.h) / view.across;

/** Where a place is drawn. */
export function onScreen(view: View, size: Size): (p: Vec3) => [number, number] {
  const s = pixels(view, size);
  const [ca, sa, ct, st] = [Math.cos(view.turn * DEG), Math.sin(view.turn * DEG), Math.cos(view.tilt * DEG), Math.sin(view.tilt * DEG) * view.stretch];
  return (p) => {
    const [x, y, z] = [p[0] - view.x, p[1] - view.y, p[2] - view.z];
    return [size.w / 2 + (y * ca - x * sa) * s, size.h / 2 + ((y * sa + x * ca) * ct - z * st) * s];
  };
}

/** The view `by` times as wide, what is at that point of the window (from its middle, pixels) staying there. */
export function zoomed(view: View, size: Size, by: number, x = 0, y = 0): View {
  const next = { ...view, across: fitting(view.across * by) };
  const nearer = view.across / next.across;
  return moved(next, size, x * (1 - nearer), y * (1 - nearer));
}

/** The view dragged by that many pixels: what was under the pointer stays under it, in the galaxy's plane. */
export function moved(view: View, size: Size, dx: number, dy: number): View {
  const s = pixels(view, size);
  const [ca, sa] = [Math.cos(view.turn * DEG), Math.sin(view.turn * DEG)];
  // (Seen from the side the plane is a line: up and down there moves in height.)
  const side = view.tilt > 80;
  const [right, down] = [-dx / s, side ? 0 : -dy / s / Math.cos(view.tilt * DEG)];
  return { ...view, x: view.x + down * ca - right * sa, y: view.y + right * ca + down * sa, z: side ? view.z + dy / s / Math.sin(view.tilt * DEG) / view.stretch : view.z };
}
