// The puddle jumper's seats (docs/jumper-plan/09-flight.md, phase 4; the owner, 2026-12-14: "make you go through its interior to sit on the left pilot
// seat", then "make each seats (including the aft benches too) seatable"): its cockpit's four (ships/cockpit.ts `SEATS`, ships/seat.ts), the pilot's the
// front one on his left facing the nose; three places on each of the aft cabin's benches, facing across it (ships/cabin.ts). Sat in: his hips on the
// cushion against its back, his thighs along it, his feet ahead on the floor, his back a little back, his head level, his forearms ahead over the desks in
// the cockpit, on his lap on a bench (`SEATED`); he is set down into it from where he stands in a moment (`SIT`), its hold blended from his; up again, he
// stands in the aisle by it, where nothing is within his reach. Each of his bones from that (lib/character/rig/pose.ts `posed`), as the walker's are from
// its own holds. Pure.
import type { Walker } from '../../lib/character/anim/body.ts';
import { RAD } from '../../lib/character/rig/math.ts';
import { skinOf } from '../../lib/character/rig/model.ts';
import { EASY_ARM, mixHold, posed, type Arm, type FootAt, type Hold } from '../../lib/character/rig/pose.ts';
import { BULKHEAD, FLOOR } from '../ships/cabin.ts';
import { SEATS } from '../ships/cockpit.ts';
import { outOfShip, type Parked } from '../ships/glShip.ts';
import { GROWN, SEAT } from '../ships/seat.ts';

type V3 = readonly [number, number, number];
/**
 * A place to sit, its own frame (m; y over its frame, its floor at `FLOOR`): its name as its key's hint says it; his hips' joints over its cushion; the way
 * he faces (across and along, a unit long); how far ahead his feet are; his arms over desks or on his lap; where it is looked at (a box: across, up,
 * along); where he stands once up, in the aisle by it.
 */
export type Place = { name: string; hips: V3; way: readonly [number, number]; feet: number; arms: 'desk' | 'lap'; box: { lo: V3; hi: V3 }; up: V3 };
/** Where one stands up from the cockpit's seats: in its middle, between the seats behind, forward of the door (clear all round of him, their arms not his). */
const COCKPIT_UP: V3 = [0, FLOOR, BULKHEAD + 1.25];
/** The aft benches: their seat's top (cabin.ts `SEAT`), how far out from the middle one's hips are on it, where its places are along the ship (clear of the parting between its halves). */
const BENCH = { top: 0.49, out: 0.74, along: [-1.75, -1.15, -0.33] } as const;
export const PLACES: readonly Place[] = [
  ...SEATS.map(({ x, d }): Place => ({
    name: x > 0 && d > 1.5 ? 'Sit in the pilot’s seat' : d > 1.5 ? 'Sit in the co-pilot’s seat' : 'Sit in the seat',
    hips: [x, FLOOR + SEAT.high + 0.11, BULKHEAD + d + 0.13 * GROWN],
    way: [0, 1],
    feet: 0.4,
    arms: 'desk',
    box: { lo: [x - 0.33, FLOOR, BULKHEAD + d - 0.12], hi: [x + 0.33, FLOOR + 1.15, BULKHEAD + d + 0.62] },
    up: COCKPIT_UP,
  })),
  ...[1, -1].flatMap((side) =>
    BENCH.along.map((z): Place => ({
      name: 'Sit on the bench',
      hips: [side * BENCH.out, FLOOR + BENCH.top + 0.11, z],
      way: [-side, 0],
      feet: 0.4,
      arms: 'lap',
      box: { lo: [Math.min(side * 0.45, side * 1.0), FLOOR, z - 0.27], hi: [Math.max(side * 0.45, side * 1.0), FLOOR + 1.0, z + 0.27] },
      up: [0, FLOOR, z],
    })),
  ),
];
/** The pilot's: the front seat on his left facing the nose (its port side, +x). */
export const PILOT = PLACES.findIndex((p) => p.name === 'Sit in the pilot’s seat');
/** How long he takes to be set down into it, s. */
export const SIT = 0.6;
/** Turned so many degrees, as the walker's holds are (lib/character/anim/holds.ts). */
const deg = (f: number, l = 0, r = 0): [number, number, number] => [f * RAD, l * RAD, r * RAD];
const ARMS: Record<Place['arms'], Arm> = {
  desk: { ...EASY_ARM, flex: 28 * RAD, out: 12 * RAD, elbow: 72 * RAD, roll: 40 * RAD, fist: 30 * RAD },
  lap: { ...EASY_ARM, flex: 18 * RAD, out: 10 * RAD, elbow: 52 * RAD, roll: 30 * RAD, fist: 25 * RAD },
};
/** Sat: hips upright, his back leaning on its back, his head level again; his arms over the desks, or on his lap. */
export const seatedHold = (arms: Place['arms']): Omit<Hold, 'up'> => ({
  aside: 0,
  ahead: 0,
  hips: deg(-4),
  spine: deg(-4),
  chest: deg(-2),
  upper: deg(0),
  neck: deg(4),
  head: deg(6),
  arms: [ARMS[arms], ARMS[arms]],
  grips: [null, null],
  breath: 0,
});

/** The way he faces on the chart for a way of its own frame, as the walker takes it (radians: 0 along +z, a quarter turn along +x). */
const facingOf = ({ yaw }: Parked, [wx, wz]: readonly [number, number]) => {
  const [c, s] = [Math.cos(yaw), Math.sin(yaw)];
  return Math.atan2(c * wx + s * wz, -s * wx + c * wz);
};
/** Where he is seated on the chart, his space `shift` from it: the place under his hips on its floor, the way he faces; his feet (the model's own units, as `posed` takes them); how high his hips are over the floor, m; how he holds himself. */
export function seatOf(place: Place, parked: Parked, stands: number, size: number, shift: { x: number; z: number }): { at: { x: number; y: number; z: number; facing: number }; feet: [FootAt, FootAt]; up: number; hold: Omit<Hold, 'up'> } {
  const lift = parked.at[1] + stands;
  const [hx, , hz] = outOfShip(parked, place.hips);
  const facing = facingOf(parked, place.way);
  const at = { x: hx + shift.x, y: lift + FLOOR, z: hz + shift.z, facing };
  const [wx, wz] = place.way;
  const foot = (side: 1 | -1): FootAt => {
    // (Either side of his middle, his left first: to his left is the way he faces turned a quarter round.)
    const [lx, lz] = [wz, -wx];
    const [x, , z] = outOfShip(parked, [place.hips[0] + side * 0.11 * lx + place.feet * wx, 0, place.hips[2] + side * 0.11 * lz + place.feet * wz]);
    return { x: (x + shift.x) / size, y: (lift + FLOOR + 0.095 * size) / size, z: (z + shift.z) / size, heading: facing, slope: 0, bend: 0, grade: [0, 0], knee: [Math.sin(facing), 0.35, Math.cos(facing)] };
  };
  return { at, feet: [foot(1), foot(-1)], up: place.hips[1] - FLOOR, hold: seatedHold(place.arms) };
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
  const hold = mixHold(from.hold, { ...seat.hold, up: seat.up / size }, k);
  const feet = [0, 1].map((i): FootAt => {
    const [a, b] = [from.feet[i]!, seat.feet[i]!];
    return { ...b, x: mix(a.x, b.x), y: mix(a.y, b.y), z: mix(a.z, b.z), heading: turnTo(a.heading, b.heading), knee: k > 0.5 ? b.knee : a.knee };
  }) as [FootAt, FootAt];
  const pose = posed(w.model, at, hold, feet);
  return { ...w, hold, pose, skin: skinOf(w.model, pose.turns, pose.at[0]!, w.swings?.turns ?? null), moving: false, atRest: k >= 1 };
}
