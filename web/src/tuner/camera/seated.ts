// The puddle jumper's pilot's seat (docs/jumper-plan/09-flight.md, phase 4; the owner, 2026-12-14: "make you go through its interior to sit on the left
// pilot seat"): the front one on the port side, on his left facing the nose (ships/cockpit.ts `SEATS`, ships/seat.ts). Sat in: his hips on its cushion
// against its back, his thighs along it, his feet ahead on the floor, his back a little back, his forearms ahead over the desks, his head level
// (`SEATED`); he is set down into it from where he stands in a moment (`SIT`), its hold blended from his; up again, he stands in the cockpit behind its
// seats, by the door, the one place there clear all round of him. Each of his bones from that (lib/character/rig/pose.ts `posed`), as the walker's are from its own holds. Pure.
import type { Walker } from '../../lib/character/anim/body.ts';
import { RAD } from '../../lib/character/rig/math.ts';
import { skinOf } from '../../lib/character/rig/model.ts';
import { EASY_ARM, mixHold, posed, type FootAt, type Hold } from '../../lib/character/rig/pose.ts';
import { BULKHEAD, FLOOR } from '../ships/cabin.ts';
import { SEATS } from '../ships/cockpit.ts';
import { outOfShip, type Parked } from '../ships/glShip.ts';
import { GROWN, SEAT } from '../ships/seat.ts';

type V3 = readonly [number, number, number];
/** The pilot's: its back's foot, across and along the ship (its own frame, m). */
export const PILOT = (() => {
  const s = SEATS.find((q) => q.x > 0 && q.d > 1.5)!;
  return { x: s.x, z: BULKHEAD + s.d };
})();
/** How long he takes to be set down into it, s. */
export const SIT = 0.6;
/**
 * Where he is in it, its own frame (m; y over its frame, its floor at `FLOOR`): his hips' joints over its cushion (its top, and a hand's breadth more) and
 * forward of its back's foot; his ankles ahead on the floor, either side of his middle.
 */
export const SITS = {
  hips: [PILOT.x, FLOOR + SEAT.high + 0.11, PILOT.z + 0.13 * GROWN] as V3,
  feet: [0.11, 0.095, 0.4] as const,
};
/** Where he stands once up, its own frame: in the cockpit's middle behind its seats, by the door, facing the nose (nearer them, their arms within his reach). */
export const UP_AT: V3 = [0, FLOOR, BULKHEAD + 0.76];
/** Turned so many degrees, as the walker's holds are (lib/character/anim/holds.ts). */
const deg = (f: number, l = 0, r = 0): [number, number, number] => [f * RAD, l * RAD, r * RAD];
/** Sat: hips upright, his back leaning on its back, his head level again; his upper arms a little ahead, his forearms ahead over the desks. */
export const SEATED: Omit<Hold, 'up'> = {
  aside: 0,
  ahead: 0,
  hips: deg(-4),
  spine: deg(-4),
  chest: deg(-2),
  upper: deg(0),
  neck: deg(4),
  head: deg(6),
  arms: [
    { ...EASY_ARM, flex: 28 * RAD, out: 12 * RAD, elbow: 72 * RAD, roll: 40 * RAD, fist: 30 * RAD },
    { ...EASY_ARM, flex: 28 * RAD, out: 12 * RAD, elbow: 72 * RAD, roll: 40 * RAD, fist: 30 * RAD },
  ],
  grips: [null, null],
  breath: 0,
};

/** Where he is seated on the chart, his space `shift` from it: the place under his hips on its floor, the way he faces; his feet (the model's own units, as `posed` takes them); how high his hips are over the floor, m. */
export function seatOf(parked: Parked, stands: number, size: number, shift: { x: number; z: number }): { at: { x: number; y: number; z: number; facing: number }; feet: [FootAt, FootAt]; up: number } {
  const lift = parked.at[1] + stands;
  const [hx, , hz] = outOfShip(parked, SITS.hips);
  const facing = parked.yaw;
  const at = { x: hx + shift.x, y: lift + FLOOR, z: hz + shift.z, facing };
  const foot = (side: 1 | -1): FootAt => {
    const [x, , z] = outOfShip(parked, [SITS.hips[0] + side * SITS.feet[0], 0, SITS.hips[2] + SITS.feet[2]]);
    return { x: (x + shift.x) / size, y: (lift + FLOOR + SITS.feet[1]) / size, z: (z + shift.z) / size, heading: facing, slope: 0, bend: 0, grade: [0, 0], knee: [Math.sin(facing), 0.35, Math.cos(facing)] };
  };
  return { at, feet: [foot(1), foot(-1)], up: SITS.hips[1] - FLOOR };
}

/**
 * Him seated, so far set down into it (0: as he stood, 1: in it), from how he stood (`from`: where he was, his hold, his feet): his place, his hold and
 * his feet each the share of the way, eased; every bone from that and his skin with it. What else of him is as it was.
 */
export function seated(w: Walker, from: { at: { x: number; y: number; z: number; facing: number }; hold: Hold; feet: readonly [FootAt, FootAt] }, seat: ReturnType<typeof seatOf>, t: number): Walker {
  const k = t <= 0 ? 0 : t >= 1 ? 1 : t * t * (3 - 2 * t);
  const mix = (a: number, b: number) => a + (b - a) * k;
  const turnTo = (a: number, b: number) => a + Math.atan2(Math.sin(b - a), Math.cos(b - a)) * k;
  const size = w.model.size;
  const at = { x: mix(from.at.x, seat.at.x), y: mix(from.at.y, seat.at.y), z: mix(from.at.z, seat.at.z), facing: turnTo(from.at.facing, seat.at.facing) };
  const hold = mixHold(from.hold, { ...SEATED, up: seat.up / size }, k);
  const feet = [0, 1].map((i): FootAt => {
    const [a, b] = [from.feet[i]!, seat.feet[i]!];
    return { ...b, x: mix(a.x, b.x), y: mix(a.y, b.y), z: mix(a.z, b.z), heading: turnTo(a.heading, b.heading), knee: k > 0.5 ? b.knee : a.knee };
  }) as [FootAt, FootAt];
  const pose = posed(w.model, at, hold, feet);
  return { ...w, hold, pose, skin: skinOf(w.model, pose.turns, pose.at[0]!, w.swings?.turns ?? null), moving: false, atRest: k >= 1 };
}
