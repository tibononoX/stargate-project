// What a character does with his hands when he has nothing to do, or when the weather or the gate makes him
// (docs/CHARACTER_PLAN.md): a hand on his belt, his vest or his holster; his cap set straight, the iris code's device
// looked at, his neck rubbed; his arms round him in the cold, a forearm before his face in a sandstorm or as the gate
// bursts open. Each is where his hands go on himself, and what his back and his head do: a new one is one more entry.
// Places are on the average man standing straight (m: to his left, up, ahead; rig/skeleton.ts REFERENCE). Pure.
import { RAD, ease, scale, sub, unit, type V3 } from '../rig/math.ts';
import { onBone, wayOn, type Bend, type Grip, type Hold, type Posed } from '../rig/pose.ts';
import { BONE, REFERENCE_JOINTS, type BoneName } from '../rig/skeleton.ts';

/** A hand on himself: what carries the place it holds, the place, the way its fingers go, the way its palm faces, where the elbow points. */
type Touch = { on: BoneName; at: V3; fingers: V3; palm: V3; elbow: V3; fist?: number };
export type Gesture = {
  /** How long it takes, s; how long to get into it, and out. */
  long: number;
  into: number;
  hands: [Touch | null, Touch | null];
  /** Added to how he holds himself: his trunk, his head (degrees: forward, to his left, his left side up); his hips lowered, m. */
  trunk?: Bend;
  head?: Bend;
  low?: number;
  /** A small motion while there, m: up and down, so many times a second. */
  shakes?: [number, number];
};

const beltL: Touch = { on: 'hips', at: [0.115, 0.985, 0.145], fingers: [-0.55, -0.75, 0.1], palm: [-0.2, -0.1, -1], elbow: [0.9, 0, -0.5], fist: 45 };
const beltR: Touch = { on: 'hips', at: [-0.115, 0.985, 0.145], fingers: [0.55, -0.75, 0.1], palm: [0.2, -0.1, -1], elbow: [-0.9, 0, -0.5], fist: 45 };
export const GESTURES = {
  belt: { long: 9, into: 0.7, hands: [beltL, beltR], trunk: [-1, 0, 0] },
  vest: { long: 10, into: 0.7, hands: [{ on: 'upperChest', at: [0.088, 1.318, 0.182], fingers: [-0.35, 0.75, 0.1], palm: [-0.1, 0.1, -1], elbow: [0.6, -0.8, -0.2], fist: 62 }, { on: 'upperChest', at: [-0.088, 1.318, 0.182], fingers: [0.35, 0.75, 0.1], palm: [0.1, 0.1, -1], elbow: [-0.6, -0.8, -0.2], fist: 62 }] },
  holster: { long: 11, into: 0.6, hands: [null, { on: 'rightUpperLeg', at: [-0.222, 0.868, 0.02], fingers: [0.1, -1, 0.25], palm: [1, 0.1, 0], elbow: [-0.6, 0, -1], fist: 30 }] },
  cap: { long: 2.1, into: 0.5, hands: [null, { on: 'head', at: [-0.045, 1.735, 0.168], fingers: [0.7, 0.35, -0.2], palm: [0.1, -0.7, -0.6], elbow: [-0.8, -0.5, 0.3], fist: 48 }], head: [9, 0, 0], shakes: [0.004, 2.2] },
  device: { long: 3.4, into: 0.5, hands: [{ on: 'chest', at: [-0.06, 1.2, 0.335], fingers: [-1, 0.15, 0.15], palm: [0, -1, -0.25], elbow: [0.8, -0.7, 0.1], fist: 40 }, { on: 'chest', at: [0.075, 1.265, 0.345], fingers: [0.75, -0.5, -0.1], palm: [0.1, -0.8, -0.4], elbow: [-0.7, -0.8, 0], fist: 55 }], trunk: [5, 0, 0], head: [24, 6, 0], shakes: [0.006, 3.2] },
  neck: { long: 2.6, into: 0.6, hands: [null, { on: 'neck', at: [-0.03, 1.565, -0.108], fingers: [0.9, 0.2, -0.2], palm: [0.1, -0.1, 1], elbow: [-0.9, 0.55, 0.35], fist: 30 }], trunk: [2, 0, 0], head: [14, 12, -5], shakes: [0.012, 1.5] },
  /** Cold: his arms round him, his shoulders up, shivering. */
  cold: { long: 14, into: 0.8, hands: [{ on: 'upperChest', at: [-0.205, 1.235, 0.115], fingers: [-0.8, 0.25, -0.5], palm: [0.5, 0, -0.85], elbow: [0.5, -0.9, 0.4], fist: 30 }, { on: 'upperChest', at: [0.205, 1.2, 0.15], fingers: [0.8, 0.25, -0.5], palm: [-0.5, 0, -0.85], elbow: [-0.5, -0.9, 0.5], fist: 30 }], trunk: [9, 0, 0], head: [10, 0, 0], low: 0.015, shakes: [0.0025, 8.5] },
  /** Sand, hail or a burst of light in his face: a forearm before it, his head down. */
  shield: { long: 1.6, into: 0.16, hands: [{ on: 'head', at: [-0.05, 1.73, 0.255], fingers: [-0.8, 0.55, 0], palm: [0, 0, 1], elbow: [0.75, -0.75, 0.35], fist: 34 }, null], trunk: [10, -14, 0], head: [18, -8, 0], low: 0.05 },
} satisfies Record<string, Gesture>;
export type GestureName = keyof typeof GESTURES;
/** What he does of himself now and then, standing. */
export const IDLE: readonly GestureName[] = ['belt', 'vest', 'holster', 'cap', 'device', 'neck', 'belt', 'vest'];

/** How far into a gesture he is, 0 to 1, `t` s from its start (`stays`: as long as it is asked for). */
export const intoGesture = (g: Gesture, t: number, stays = false) => ease(t / g.into) * (stays ? 1 : ease((g.long - t) / g.into));

/** A hold with a gesture over it, `share` of it, `t` s into it; `pose`: him, held so. */
export function gestured(hold: Hold, pose: (hold: Hold) => Posed, g: Gesture, share: number, t: number, size: number): Hold {
  if (share <= 0.001) return hold;
  // His back and his head first, then his hands to where that puts them.
  const plus = (b: Bend, by: Bend | undefined, k: number): Bend => (by ? [b[0] + by[0] * RAD * k * share, b[1] + by[1] * RAD * k * share, b[2] + by[2] * RAD * k * share] : b);
  const arm = (i: 0 | 1) => ({ ...hold.arms[i], fist: hold.arms[i].fist + ((g.hands[i]?.fist ?? hold.arms[i].fist / RAD) * RAD - hold.arms[i].fist) * share });
  const held: Hold = { ...hold, up: hold.up - (g.low ?? 0) * share, spine: plus(hold.spine, g.trunk, 0.4), chest: plus(hold.chest, g.trunk, 0.35), upper: plus(hold.upper, g.trunk, 0.25), neck: plus(hold.neck, g.head, 0.4), head: plus(hold.head, g.head, 0.6), arms: [arm(0), arm(1)] };
  const him = pose(held);
  const shake = g.shakes ? g.shakes[0] * Math.sin(t * g.shakes[1] * Math.PI * 2) : 0;
  const grip = (i: 0 | 1): Grip | null => {
    const h = g.hands[i];
    if (!h) return hold.grips[i];
    const b = BONE[h.on];
    return { at: onBone(him, b, scale(sub([h.at[0], h.at[1] + shake, h.at[2]], REFERENCE_JOINTS[b]!), size)), fingers: unit(wayOn(him, b, h.fingers)), palm: unit(wayOn(him, b, h.palm)), elbow: unit(wayOn(him, BONE.upperChest, h.elbow)), share };
  };
  return { ...held, grips: [grip(0), grip(1)] };
}
