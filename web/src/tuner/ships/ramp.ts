// The puddle jumper's ramp (the owner's request, 2026-12-12: "Make the ramp openable"): the door in its rear, which turns down about a hinge along its
// foot until its end rests on the ground. Its outer side is measured on the print model the owner gave as accurate, with the card's view from behind
// and the show's clip of it flying off; its inner side, its rails, its slope and how the doorway's frame lies round it on the show's clip of the set
// piece open in a forest, its ramp solved from four frames whose cameras were (all outside the repo; docs/JUMPER_PLAN.md). Made shut, in the hull's
// own frame (jumper.ts), across (m, its port side +) and up the rear from the floor (m); glShip.ts turns it. Pure.
import { COLOURS, MAT, Mesh, mul, unit, withHoles, type Light } from './mesh.ts';
import { inset, type P2, type Surface, type V3 } from './relief.ts';
import { SHAPE, ends, type Shape } from './shape.ts';

/** How far the rear is set back in its rim (m): the door seats on it, round the doorway. */
export const REAR_SUNK = 0.06;
/** How high up the rear the door's foot is, the hinge along its inner edge. */
const FOOT = 0.16;
/**
 * How long the door is, up the rear from its foot (m): the set piece's ramp as its clip in the forest solved it, and as long as the card's view from behind of
 * the show's own model has it, our hull drawn through that view's camera (outside the repo): 2.31 m (`SET`). The print model's is 2.73 m: the owner found
 * it too tall (2026-12-13); then a bit longer than the set's (2026-12-14: "Make the ramp a bit longer"), 11 cm. Its width is the print model's, the card's
 * within 5 %. The doorway it shuts is as it was for the set's length (it keeps under the cabin's vault): over it, the door covers more of the rear.
 */
const SET = 2.31;
const LONG = 2.42;
/** The print model's drawing of the door, made for one 2.73 m long, brought down to one so long: so far up the rear. */
const drawnAs = (long: number) => (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [x, FOOT + ((v - FOOT) * long) / 2.73]);
const drawn = drawnAs(LONG);
/** The door's outline as drawn: ours, and one of the set's length, which its doorway is cut for. */
const DOOR_OUTLINE: readonly P2[] = [
  [-0.84, FOOT], [0.84, FOOT], [0.84, 2.61], [0.585, 2.89], [0.235, 2.89], [0.22, 2.83], [-0.22, 2.83], [-0.235, 2.89], [-0.585, 2.89], [-0.84, 2.61],
];
const DOOR_AT_SET = drawnAs(SET)(DOOR_OUTLINE);
/**
 * The door: a thick outer plate, its top corners cut, a step in its top edge; on it a plate like a tower, its legs splaying low down; on that its
 * middle standing out further, a notch at its head, a pointed arch cut out between its legs.
 */
export const DOOR: readonly P2[] = drawn(DOOR_OUTLINE);
const TOWER: readonly P2[] = drawn([
  [-0.617, 0.18], [0.617, 0.18], [0.617, 0.55], [0.533, 0.7], [0.533, 2.43], [0.367, 2.65], [-0.367, 2.65], [-0.533, 2.43], [-0.533, 0.7], [-0.617, 0.55],
]);
const TOWER_MIDDLE: readonly P2[] = drawn([
  [-0.493, 0.407], [-0.41, 0.407], [-0.41, 0.317], [-0.16, 0.317], [-0.16, 0.867], [0, 1.067], [0.16, 0.867], [0.16, 0.317], [0.41, 0.317],
  [0.41, 0.407], [0.493, 0.407], [0.493, 0.95], [0.317, 1.133], [0.317, 2.35], [0.16, 2.517], [0.16, 2.367], [-0.16, 2.367], [-0.16, 2.517],
  [-0.323, 2.35], [-0.323, 1.133], [-0.493, 0.95],
]);
/**
 * How far out of the set-back rear each stands (the print model: some 20, 26, 30 cm from its inner side), and where in the door's thickness its inner
 * plate, a little smaller, stands on the outer one (the set piece's two are some 4 cm each).
 */
const UP = { inner: 0.05, door: 0.14, tower: 0.19, middle: 0.23 };
/** The door's outline (ours, unless said) so much smaller all round, but at its foot (so high up the rear). */
const smaller = (by: number, foot: number, outline: readonly P2[] = DOOR): P2[] => inset(outline, by).map(([x, v], k): P2 => (k < 2 ? [x, foot] : [x, v]));
const INNER = smaller(0.025, FOOT);
/**
 * The doorway: the door's inner plate seats on its frame all round, 3.5 cm wide, 11 at its head, which keeps under the cabin's vault. Its foot so
 * high up the rear (as the door's, if not said).
 */
export const doorway = (foot = FOOT): P2[] => smaller(0.06, foot, DOOR_AT_SET).map(([x, v], k): P2 => [x, k < 2 ? v : v - 0.075]);
/** Under the door the slot its root turns in, cut in the rear's rim: so far either side of the middle, its lower edge so high up. */
export const SLOT_UNDER = { half: 0.86, from: 0.02 };

/**
 * On its inner side, along it from the hinge and off it (m), as on the set piece, as long as ours: a rail either side (so far out, so thick), low, two
 * handles raised on it, stepping up by the hinge, ending before its corners are cut; a rubber mat down its middle, three tiles of a foot wide, as wide as
 * the rails by the hinge, ending 7.5 cm short of the inner plate's end; but whole tiles only, none of its wide part by the hinge (the owner, 2026-12-14: "Get
 * rid of the outlined floor mat squares"). (Measured on one of the set's length: drawn out along it as much as ours is longer.)
 */
const RAIL = { x: 0.75, thick: 0.03 };
const ALONG = LONG / SET;
const along = (pts: readonly P2[]): P2[] => pts.map(([a, h]): P2 => [a * ALONG, h]);
const RAIL_LINE: readonly P2[] = along([
  [0.02, 0], [2.07, 0], [2.015, 0.025], [1.458, 0.025], [1.34, 0.12], [0.965, 0.12], [0.848, 0.025], [0.677, 0.025], [0.561, 0.12], [0.419, 0.12],
  [0.338, 0.175], [0.02, 0.175],
]);
const RAIL_HOLES: readonly (readonly P2[])[] = [[[0.1, 0.015], [0.1, 0.062], [0.505, 0.062], [0.59, 0.015]], [[0.947, 0.013], [1.018, 0.059], [1.312, 0.059], [1.361, 0.013]]].map((h) => along(h as P2[]));
export const TILE = 0.305;
const RUBBER_TO = 2.16 + (LONG - SET);
const RUBBER = { half: 1.5 * TILE, from: RUBBER_TO - Math.floor(RUBBER_TO / TILE) * TILE, to: RUBBER_TO, thick: 0.012 };

/** The rear as a surface: across, up it from the floor, out of it. */
export function rearSurface(s: Shape = SHAPE): Surface {
  const e = ends(s);
  const up = unit([0, s.tall, -s.rearRun]);
  return {
    at: (x, v, h) => [x + e.rearOut[0] * h, up[1] * v + e.rearOut[1] * h, e.rearAt(0) + up[2] * v + e.rearOut[2] * h],
    out: () => e.rearOut,
    bends: [],
  };
}

const HINGE = rearSurface().at(0, FOOT, -REAR_SUNK);
/**
 * Its hinge, a line across the hull so high and so far along it (y, z), level with the cabin's floor; how long it is from there to its end, and how
 * thick under its inner side there; how long it takes to go down or up, s (the set piece's goes slower: some 6° a second, 12 s in all).
 */
export const RAMP = { hinge: [HINGE[1], HINGE[2]] as const, long: LONG, thick: UP.door, seconds: 3, ease: 0.75 } as const;
/** How far it is turned from shut (radians) once its end rests on level ground so far under the hull's floor (m). */
export function rampDown(under: number): number {
  const lean = Math.atan2(SHAPE.tall, SHAPE.rearRun);
  const reach = Math.hypot(RAMP.long, RAMP.thick);
  return lean + Math.asin(Math.min(1, (RAMP.hinge[0] + under) / reach)) - Math.atan2(RAMP.thick, RAMP.long);
}
/** On its way: how much of it is done (0 shut, 1 down), how fast it goes (so much of it a second). */
export type RampWay = { at: number; speed: number };
/**
 * The same so long after (s), going to a place: gently away, gently to rest; called back on its way, it slows down before it turns round. It takes so many
 * seconds in all, `ease` of them to get under way and as many to come to rest (the pods go the same way in their own time).
 */
export function rampOn({ at, speed }: RampWay, to: number, after: number, { seconds, ease }: { seconds: number; ease: number } = RAMP): RampWay {
  const top = 1 / (seconds - ease);
  const [left, pull] = [to - at, top / ease];
  // (No faster than it can still come to rest from in what will be left.)
  const ahead = Math.max(0, Math.abs(left) - Math.max(0, speed * Math.sign(left)) * after);
  const most = Math.sign(left) * Math.min(top, Math.sqrt(2 * pull * ahead));
  const next = speed + Math.max(-pull * after, Math.min(pull * after, most - speed));
  const on = at + ((speed + next) / 2) * after;
  if ((to - on) * left <= 0) return { at: to, speed: 0 };
  // (Stopped by its frame, or by the ground.)
  return on <= 0 || on >= 1 ? { at: Math.max(0, Math.min(1, on)), speed: 0 } : { at: on, speed: next };
}
/** Where a place of it, shut, is once it is turned down so far (radians). */
export function rampAt([x, y, z]: Readonly<V3>, turn: number): V3 {
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  const [up, along] = [y - RAMP.hinge[0], z - RAMP.hinge[1]];
  return [x, RAMP.hinge[0] + up * c + along * s, RAMP.hinge[1] - up * s + along * c];
}

/** The ramp, shut; `light`: how much of the day's light reaches a place on the rear, under the hood. */
export function ramp(mesh: Mesh, s: Shape, light: Light) {
  const surf = rearSurface(s);
  const HULL = COLOURS[MAT.hull]!;
  const off = (h: number) => h - REAR_SUNK;
  // Its outer side: the door, the tower on it, its middle on the tower, a dark line round the foot of each.
  mesh.shaded(surf, DOOR, off(UP.door), mul(HULL, 1.02), MAT.hull, light, 0.16);
  mesh.wall(surf, DOOR, off(UP.inner), off(UP.door), mul(HULL, 1.02 * 0.86), MAT.leaf);
  mesh.slab(surf, TOWER, off(UP.door), off(UP.tower), mul(HULL, 1.05), MAT.hull, light);
  mesh.slab(surf, TOWER_MIDDLE, off(UP.tower), off(UP.middle), mul(HULL, 1.08), MAT.hull, light);
  mesh.groove(surf, [...TOWER, TOWER[0]!], 0.02, off(UP.door), light);
  mesh.groove(surf, [...TOWER_MIDDLE, TOWER_MIDDLE[0]!], 0.02, off(UP.tower), light);
  // Its inner side: the outer plate's edge, from the port corner of its foot up and over to the other and back along the inner plate's; that plate.
  const DECK = COLOURS[MAT.deck]!;
  mesh.laid(surf, [DOOR[1]!, ...DOOR.slice(2), DOOR[0]!, INNER[0]!, ...INNER.slice(2).reverse(), INNER[1]!], off(UP.inner), mul(DECK, 0.94), MAT.deck, true);
  mesh.wall(surf, INNER, off(0), off(UP.inner), mul(DECK, 0.86), MAT.deck);
  mesh.laid(surf, INNER, off(0), DECK, MAT.deck, true);
  // The mat on it, its tiles set out from its far corner.
  const rubber: P2[] = [[-RUBBER.half, RUBBER.from], [RUBBER.half, RUBBER.from], [RUBBER.half, RUBBER.to], [-RUBBER.half, RUBBER.to]].map(([x, d]): P2 => [x!, FOOT + d!]);
  mesh.laid(surf, rubber, off(-RUBBER.thick), COLOURS[MAT.rubber]!, MAT.rubber, true, (x, v) => [x + RUBBER.half, FOOT + RUBBER.to - v]);
  mesh.wall(surf, rubber, off(-RUBBER.thick), off(0), mul(COLOURS[MAT.rubber]!, 0.5), MAT.deck);
  // Its rails: each cut out of one plate, on edge.
  for (const side of [1, -1]) {
    const rail: Surface = { at: (d, q, h) => surf.at(side * (RAIL.x + h), FOOT + d, off(-q)), out: () => [side, 0, 0], bends: [] };
    const whole = withHoles(RAIL_LINE, RAIL_HOLES);
    const half = RAIL.thick / 2;
    mesh.laid(rail, whole, half, mul(DECK, 0.95), MAT.deck);
    mesh.laid(rail, whole, -half, mul(DECK, 0.95), MAT.deck, true);
    mesh.wall(rail, RAIL_LINE, -half, half, mul(DECK, 1.05), MAT.deck, false, (i) => i > 0);
    for (const hole of RAIL_HOLES) mesh.wall(rail, hole, -half, half, mul(DECK, 0.9), MAT.deck, true);
  }
}
