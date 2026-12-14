// Play in 3D's star system map moved across the view (the owner, 2026-12-14: "in the star map and galaxy map, holding right click should allow you to
// pan the view, while holding left click lets you rotate"): what it looks at slid as far as the pointer went, at its distance, so what was under the
// pointer stays under it. As the galaxy map already does (features/GalaxyMap.tsx `slide`: the right or the middle button held, or Shift). Picking a
// body, or the whole system, flies there and lets it go. Pure, tested (test/mapSlide.test.ts).
import type { Vec3 } from '@stargate/shared';
import { viewOf } from '../../../lib/starMap.ts';

/** Whether a drag moves the map rather than turns it: the right or the middle button held, or Shift, as on the galaxy map; a finger turns it. */
export const slides = (e: { buttons: number; shiftKey: boolean; pointerType: string }) => e.pointerType !== 'touch' && ((e.buttons & 6) !== 0 || e.shiftKey);

/** Where what the map looks at is carried (its offset from the body it follows, scene units) by a drag of so many px. */
export function slid(offset: readonly number[], cam: { yaw: number; pitch: number; distance: number }, dx: number, dy: number, width: number, height: number): Vec3 {
  const view = viewOf({ target: [0, 0, 0], yaw: cam.yaw, pitch: cam.pitch, distance: cam.distance }, width, height);
  const k = cam.distance / view.f;
  return [0, 1, 2].map((i) => offset[i]! - view.right[i]! * dx * k + view.up[i]! * dy * k) as Vec3;
}
