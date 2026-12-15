// Far from the page's origin, what is near the eye drawn from the eye's own place (the owner, 2026-12-15, of the jumper flown between planets: "What if when
// we leave the influence of a body, we just switch the reference to the ship itself so it becomes 0,0,0, and we moved the actual start system around that
// until another planet "captures" it again?"). The game reckons in its page's frame, its planet's ground's, in 64-bit numbers: a tenth of a millimetre even
// some 7 AU out. What goes to the graphics card is 32-bit, its steps as wide as the numbers are big: 2 m 30,000 km out, 16 m at 25 of the planet's radii,
// 130 km by another planet (the play log of 2026-12-15: the jumper and the eye 1.1e12 m from the gate world's origin near planet 7). The pilot's body,
// whose bones carry their place (model.ts skinOf), came apart; the jumper's lamps lit it from nowhere (glShip.ts v_chart). So past FAR_FROM the eye's place
// is the drawing's origin: the pilot's bones and the jumper's place given from it, its eye and its lamps too, the view's matrix turned to it in 64-bit
// (glTrial.ts); the land, the sky and the other bodies drawn round it as they were, each from the eye already. Till a planet takes the ship: its page's
// own frame (the hand-over), near its origin again.
import type { Quat, V3 } from '../../lib/character/rig/math.ts';
import { skinOf, type Model } from '../../lib/character/rig/model.ts';

/** From so far from the page's origin, m, what is near the eye is drawn from its place: nearer, 32-bit steps are under a centimetre. */
export const FAR_FROM = 100_000;
/**
 * And from so high over the ground, m, past where anything is drawn on it or shaded by the sun's near maps (glTrial.ts BARE): 30 km up the steps are 2 to 4 mm, more than
 * lies between the layers of the pilot's uniform, and his cap and his face were blotched, otherwise each frame (the owner's video, 2026-12-15).
 */
export const HIGH_FROM = 3500;

/** The drawing's origin for an eye so placed (the page's frame), so `high` over its ground: its own place, far out or high up; none near, the page's own. */
export const originFor = (eye: { x: number; y: number; z: number }, high = 0): V3 | null => (high > HIGH_FROM || Math.hypot(eye.x, eye.y, eye.z) > FAR_FROM ? [eye.x, eye.y, eye.z] : null);

/** A place less the origin, worked out in 64-bit before any of it goes to the card. */
export const fromIt = (at: V3, o: V3 | null): V3 => (o ? [at[0] - o[0], at[1] - o[1], at[2] - o[2]] : at);

/**
 * A view's matrix (by columns) that sees what is given from the origin `o` where it truly is: its last column moved by `o`, in 64-bit, the big numbers of
 * the two cancelling there and not on the card. None: the matrix as it is.
 */
export function seenFrom(see: readonly number[], o: V3 | null): readonly number[] {
  if (!o) return see;
  const out = see.slice();
  for (let i = 0; i < 4; i++) out[12 + i] = see[i]! * o[0] + see[4 + i]! * o[1] + see[8 + i]! * o[2] + see[12 + i]!;
  return out;
}

/** What of a walker its skin is made from (anim/body.ts, seated.ts): its model, its bones' turns, its hips' place, its swings. */
export type Skinned = { model: Model; skin: Float32Array; pose: { turns: readonly Quat[]; at: readonly V3[] }; swings?: { turns: ReadonlyMap<number, Quat> } | null };

/** A walker's bones as drawn from the origin: its skin made again from its hips less `o`, each bone's place so much nearer (skinOf: linear in the hips). */
export function skinFrom(w: Skinned, o: V3 | null): Float32Array {
  return o ? skinOf(w.model, w.pose.turns, fromIt(w.pose.at[0]!, o), w.swings?.turns ?? null) : w.skin;
}
