// The puddle jumper's drive pods (the owner's request, 2026-12-13: "make the retractable pods on the side"), after the show's film of it folding them and two
// clips of the episodes: each a panel of its side that goes out, down and round, then an engine (engine.ts) that swings up onto its top edge on two bars; a
// broad flat piston of three lengths, one in another, beams with ribbed channels down their sides, the first sliding out of rails pinned under the cabin's
// bench (the owner's word, 2026-12-13: "this whole space under the seats"), holds the panel to the hull, the show's two white rams on its second (the card's
// view of the show's model from behind); as the panel goes its pin on the panel rides a carriage up two grooves and its root slides down, so that it
// straightens in step and ends level, low on the panel, where the owner drew it. Its panel's plates are that film's last frames laid flat on our hull, its way's shape the
// panel's corners followed through twenty-four of them, their cameras solved from the shot alone; where it ends the ship's silhouette from behind in the
// episodes (outside the repo; docs/jumper-plan/06-pods.md). Here the panel, the bay it comes out of, where each part is on its way. Made shut, in the hull's
// own frame, its port side; the starboard one the same the other way round. Pure.
import { detail } from './detail.ts';
import { FOLDED, RAILS_SHORT, engine, half, plateOf, rails, stage, strut } from './engine.ts';
import { COLOURS, MAT, Mesh, add, cross, mul, sub, unit, withHoles, type Corner } from './mesh.ts';
import { rampOn, type RampWay } from './ramp.ts';
import { triangles, type P2, type Surface, type V3 } from './relief.ts';
import { ends, type Shape } from './shape.ts';
import { STAND, cutIn, roundTo, sideSurface, slant, standing, tilted, type Flank } from './side.ts';

const DEG = Math.PI / 180;
const HULL = COLOURS[MAT.hull]!;

/** How deep under the hull's surface the base its plates stand on is sunk; how thick a pod's panel is: shut, it stands just off that base. */
export const SIDE_DEEP = 0.14;
const THICK = 0.13;
/**
 * The panel's rear edge, past the hull's own end there (along it from the roof's rear end, how high: m), as the show's stills from in front and its clip from
 * behind have it; then the panel's outline round from its lower rear corner (along, round): a corner cut off it aslant, its foot over the hull's own, its fore
 * edge, its upper one in steps.
 */
const END: readonly P2[] = [[1.09, 1.3798], [1.135, 1.2], [1.225, 0.95], [1.315, 0.72], [1.35, 0.633]];
const OUTLINE: readonly P2[] = [[1.385, 2.145], [1.985, 2.145], [2.875, 1.592], [5.07, 1.592], [5.06, 2.42], [4.56, 2.73], [3.9, 2.73], [3.6, 3.0]];
/** What is under the corner cut off it stays on the hull: where that begins (along, round), a channel's width from the hull's foot, which runs on unbroken. */
export const CORNER: readonly P2[] = [[-0.2, 2.125], [1.979, 2.125], [2.72, 1.665], [-0.2, 1.665]];
export const FOOT = 1.58;
/**
 * The faces on it, each standing out of it flat, as high all round (side.ts `STAND`): its upper half, its outline stepped (the film's triangle cut in it gone:
 * the owner's word, 2026-12-13); its foot's the same; between them a long recess in steps, its foot deepest, a slot along that deeper still to its fore end.
 * In the upper one and the recess, what runs along the hull runs straight along it, and each slant is as steep as the others that lean its way (the owner,
 * 2026-12-13: "Same for these", "And right under it", after the six-sided plate's edges made parallel to their neighbours'); the foot's one edge along the
 * hull straight too, its slants as they were.
 */
export const UPPER: readonly P2[] = [
  [4.444, 2.402], [4.217, 2.606], [3.735, 2.606], [3.525, 2.795], [3.0, 2.795], [2.894, 2.657], [2.37, 2.657], [2.27, 2.527], [2.1, 2.527], [2.2, 2.657], [1.556, 2.657],
  [1.36, 2.402],
];
export const LOWER: readonly P2[] = [
  [4.89, 1.612], [4.756, 1.694], [4.45, 1.694], [4.4, 1.758], [3.825, 1.758], [3.79, 1.799], [3.48, 1.799], [3.3375, 1.6555], [2.875, 1.6555], [2.9, 1.612],
];
export const RECESS: readonly P2[] = [
  [4.731, 1.951], [4.731, 2.041], [3.98, 2.041], [3.826, 2.1565], [3.1485, 2.1565], [2.9625, 2.296], [2.13, 2.296], [2.3253, 2.1495], [2.7913, 2.1495], [3.056, 1.951],
];
const recess = slant([4.731, 1.951, -0.05], [3.056, 1.951, -0.05], [2.13, 2.3, -0.03]);
const SLOT: readonly P2[] = [[4.723, 1.959], [4.723, 2.034], [3.2, 2.034], [3.075, 1.959]];
const slot = slant([4.723, 1.959, -0.092], [4.723, 2.034, -0.088], [3.075, 1.959, -0.052]);

/** The whole outline of the panel, along and round. */
const panelOf = (flank: Flank): P2[] => [...OUTLINE, ...END.map(([u, y]): P2 => [u, roundTo(flank, y)])];

/** The panel, shut: its skin, its edge, its inner side with the cradle that holds the engine on it. */
function panel(mesh: Mesh, s: Shape, flank: Flank) {
  const surf = sideSurface(s, flank);
  const poly = panelOf(flank);
  mesh.laid(surf, withHoles(poly, [RECESS]), 0, HULL, MAT.hull);
  // (Rubbed but where it comes against the corner that stays.)
  mesh.worn(surf, poly, 0, HULL, { keep: (i) => i > 1 });
  mesh.wall(surf, poly, -THICK, 0, mul(HULL, 0.92), MAT.hull);
  const grooves = groovesOf(s);
  mesh.laid(surf, withHoles(poly, grooves), -THICK, mul(HULL, 0.45), MAT.hull, true);
  // (The carriage's grooves, straight along its way, their floors so far into the panel from the way its pin goes.)
  const inner = innerOf(surf);
  const bed = tilted(inner, (u, r) => {
    const [p, n] = [inner.at(u, r, 0), surf.out(u, r)];
    const m = [-CARRIAGE.way[1], CARRIAGE.way[0]];
    const off = (p[0] - HINGE[0]) * m[0]! + (p[1] - HINGE[1]) * m[1]! + CARRIAGE.deep;
    return off / (n[0] * m[0]! + n[1] * m[1]!);
  });
  for (const groove of grooves) cutIn(mesh, inner, bed, groove, mul(HULL, 0.5), 0.3, [], false);
  const [up, low, floor] = [tilted(surf, () => STAND), tilted(surf, () => STAND), tilted(surf, recess)];
  standing(mesh, surf, up, UPPER, HULL);
  standing(mesh, surf, low, LOWER, HULL);
  cutIn(mesh, surf, floor, RECESS, HULL, 0.3, [SLOT]);
  cutIn(mesh, floor, tilted(surf, slot), SLOT, HULL, 0.12, [], false);
  // (What its inner side carries shows only close by, the pod out: not at the coarser levels of detail.)
  if (detail() < 2) cradle(mesh, surf);
}

/** The panel's inner face, as a surface of its own: off it is into the bay. */
const innerOf = (side: Surface): Surface => ({ at: (u, r, h) => side.at(u, r, -THICK - h), out: (u, r) => mul(side.out(u, r), -1), bends: side.bends });
/**
 * What its inner side carries, between it and the engine: ribs, rails, boxes, no nearer the bars' way than a centimetre nor in the carriage's; the pins its
 * bars turn on; fore of the engine a plate like a fin, pointing in to the hull.
 */
function cradle(mesh: Mesh, side: Surface) {
  const inner = innerOf(side);
  const [DARK, STEEL]: [V3, V3] = [[0.1, 0.105, 0.1], [0.3, 0.305, 0.3]];
  const box = (u0: number, u1: number, r0: number, r1: number, h: number, col: V3) => mesh.slab(inner, [[u0, r0], [u1, r0], [u1, r1], [u0, r1]], -0.01, h, col, MAT.belly);
  for (const [u, r] of [[2.42, 2], [2.78, 2], [3.14, 2], [3.5, 2.15]] as const) box(u, u + 0.05, r, 2.84, 0.022, mul(HULL, 0.95));
  box(2.02, 3.62, 2.72, 2.77, 0.055, STEEL);
  box(1.98, 3.95, 2.5, 2.55, 0.05, mul(STEEL, 0.8));
  for (const [u0, u1, r0, r1, h, k] of [[2.5, 2.74, 2.57, 2.7, 0.045, 1], [2.86, 3.1, 2.3, 2.48, 0.04, 1.4], [3.22, 3.46, 2.57, 2.7, 0.05, 0.9], [2.5, 2.72, 2.2, 2.46, 0.035, 0.8], [3.6, 3.82, 2.15, 2.46, 0.04, 1.2]] as const) box(u0, u1, r0, r1, h, mul(DARK, k * 1.3));
  // (Forward of the bars' way, where there is room: deeper ones, two pipes over them.)
  box(4.12, 4.5, 2.12, 2.56, 0.085, mul(HULL, 0.8));
  box(4.52, 4.86, 1.98, 2.3, 0.08, DARK);
  box(4.16, 4.4, 2.22, 2.44, 0.11, STEEL);
  for (const [y, x] of [[0.66, 1.53], [0.74, 1.53]] as const) mesh.rod([x, y, -0.42], [x, y, 0.2], 0.018, mul(STEEL, 1.3), MAT.belly);
  for (const z of PIVOTS) mesh.rod([BAR.x - 0.016, BAR.y, z], [1.62, BAR.y, z], 0.03, PIN, MAT.belly);
  const fin: Surface = { at: (x, z, h) => [x, 0.325 + h, z], out: () => [0, 1, 0], bends: [] };
  const shape: P2[] = [[1.62, -0.4], [1.62, 0.3], [1.5, 0.3], [1.22, 0.04], [1.22, -0.04]];
  mesh.slab(fin, shape, -0.014, 0.014, mul(HULL, 0.95), MAT.hull);
  mesh.laid(fin, shape, -0.014, mul(HULL, 0.6), MAT.hull, true);
}

/**
 * How its parts are held, in the hull's own frame, shut (across, up; along): the bars' pins on the panel, so far apart, how long they are (as much shorter
 * and pinned as much higher as the engine lies higher folded: engine.ts `FOLDED`), how far in from the panel's own lean they swing up (out of it, here: so
 * that they lie along its inner side and the engine sits on its top edge, as the show's episodes have it);
 * the hull's pin the piston turns on, under the cabin's bench, as high as it can be and still pass under the folded engine (high, so that while the panel
 * goes out the piston, sloping down to it, passes over the bay's floor), and the panel's, low on its inner side, on the carriage; how far along the piston's
 * middle is. Its lengths are each as long as the way between those pins is, shut. How far its root slides down by the end, the piston level then.
 */
export const BAR = { x: 1.56, y: 0.335 + FOLDED, long: 0.863 - FOLDED, lean: -1.65 * DEG };
const PIVOTS = [-1.91, -1.51] as const;
export const ROOT: P2 = [0.72, 0.32];
export const HINGE: P2 = [1.4965, 0.1742];
export const SLIDE = { z: -1.06, long: Math.hypot(HINGE[0] - ROOT[0], HINGE[1] - ROOT[1]) };
export const SINK = 0.14;
/**
 * The carriage the panel's pin is on: where the pin is at the top of its way, as far off the panel's inner face as it is shut, and the piston level with its root,
 * sunk (the panel drops a quarter of a metre there, so a pin fixed on it could only end level lower down: the folded engine and its bars fill the bay over
 * the piston, shut); its way, how far; how deep its grooves' floors are under that way, how far from its middle along the ship they are, how wide, and round
 * the panel from where to where.
 */
const TOP: P2 = [1.5977, 0.4685];
export const CARRIAGE = {
  way: [(TOP[0] - HINGE[0]) / Math.hypot(TOP[0] - HINGE[0], TOP[1] - HINGE[1]), (TOP[1] - HINGE[1]) / Math.hypot(TOP[0] - HINGE[0], TOP[1] - HINGE[1])] as P2,
  long: Math.hypot(TOP[0] - HINGE[0], TOP[1] - HINGE[1]),
  deep: 0.055,
  groove: { at: 0.275, wide: 0.015, from: 1.648, to: 2.105 },
} as const;
/** The grooves' outlines on the panel's inner face (along it from the hull's rear end, round). */
const groovesOf = (s: Shape): P2[][] =>
  [-1, 1].map((way) => {
    const { at, wide, from, to } = CARRIAGE.groove;
    const middle = SLIDE.z - ends(s).rear + way * at;
    return [[middle - wide, from], [middle + wide, from], [middle + wide, to], [middle - wide, to]];
  });
/**
 * Under the bench by the bay, behind a hole in its back: the dark well the piston's root slides down in, its back so far out from the hull's middle (the cabin
 * floor and wall opened round it there, cabin.ts, room.ts), its floor, its head, its ends along the ship.
 */
export const WELL = { back: 0.665, low: 0.12, high: 0.385, aft: SLIDE.z - 0.525, fore: SLIDE.z + 0.525 } as const;
export const PIN: V3 = [0.78, 0.8, 0.82];
/** How far the half of its engine by the hull slides out of the other, once up; how far round it leans then. */
const APART = 0.19;
const ROLL = 16 * DEG;

/**
 * How far each of the piston's lengths is drawn out of the rails, as a share of the last's way (the rails', then each length's, from the hull's pin out): the
 * first so far that its end, the box round it, comes out by the hull's edge, the second, the white rams on it, mid-way between the hull and the panel, as the
 * card's view of the show's model from behind has them (engine.ts `RAMS`).
 */
export const SHARES = [0, 0.345, 0.86, 1] as const;
/** Its moving parts: the piston's rails and its lengths from the hull's pin out. */
export const POD_PARTS = ['panel', 'carriage', 'engine', 'half', 'aftBar', 'foreBar', 'socket', 'rails', 'stage1', 'stage2', 'stage3'] as const;
export type PodPart = (typeof POD_PARTS)[number];
/** Where a part is: the ways its three axes point, and where its own origin is. */
export type Place = { x: V3; y: V3; z: V3; at: V3 };
/** A place of a part, and a way, once it is there. */
export const put = (m: Place, [x, y, z]: Readonly<V3>): V3 => add(m.at, facing(m, [x, y, z]));
export const facing = (m: Place, [x, y, z]: Readonly<V3>): V3 => [m.x[0] * x + m.y[0] * y + m.z[0] * z, m.x[1] * x + m.y[1] * y + m.z[1] * z, m.x[2] * x + m.y[2] * y + m.z[2] * z];
/** One after another: what `b` puts somewhere, put by `a`; what undoes one (none of them stretches anything). */
const after = (a: Place, b: Place): Place => ({ x: facing(a, b.x), y: facing(a, b.y), z: facing(a, b.z), at: put(a, b.at) });
const undo = (m: Place): Place => {
  const turned: Place = { x: [m.x[0], m.y[0], m.z[0]], y: [m.x[1], m.y[1], m.z[1]], z: [m.x[2], m.y[2], m.z[2]], at: [0, 0, 0] };
  return { ...turned, at: mul(facing(turned, m.at), -1) };
};
/** The same on the other side of the ship. */
export const across = ({ x, y, z, at }: Place): Place => ({ x: [x[0], -x[1], -x[2]], y: [-y[0], y[1], y[2]], z: [-z[0], z[1], z[2]], at: [-at[0], at[1], at[2]] });
/** Turned so far about a line along the ship (radians, its top inward), from one place across it to another, so far along. */
const about = (turn: number, [x, y]: P2, [tx, ty]: P2, along = 0): Place => {
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  return { x: [c, s, 0], y: [-s, c, 0], z: [0, 0, 1], at: [tx - (x * c - y * s), ty - (x * s + y * c), along] };
};

const soft = (t: number) => {
  const k = Math.max(0, Math.min(1, t));
  return k * k * (3 - 2 * k);
};
/**
 * The panel's way: out so far and down so far (m), its top leaning out by so much, quicker at first; straight out for the first hand's breadth, off the hull's
 * foot. Then, as the engine swings up, a little more. It turns about this place (across, up). Its shape the film's; where it ends the show's episodes' (the
 * ship's silhouette from behind, its camera fitted to the hull's: docs/jumper-plan/06-pods.md), nearer the hull, higher and turned further than the film had it.
 */
const HUB: P2 = [1.75, 1];
const WAY = { out: 1.32, down: 0.48, turn: 27.5 * DEG, straight: 0.06, bent: 0.8 };
const LAST = { out: 0.01, up: 0.03, turn: 4.5 * DEG };
/**
 * How much of it all is the panel's way, from its start, and the engine's, to its end: they overlap. How far into the engine's the carriage takes the rest of
 * its way up; how gently it comes to the top of its way before that; how far up its way it may go while the bars lie along the panel over it (they leave it
 * more as they swing up, all of it a little before half their way).
 */
const SHARE = 0.56;
const RISE = 0.5;
const EASE = 0.12;
const UNDER_BARS = 0.55;
/** So much, kept between 0 and 1, eased into 1 over so much either side of it. */
const within = (k: number, e: number) => (k < 0 ? 0 : k < 1 - e ? k : k > 1 + e ? 1 : k - (k - 1 + e) ** 2 / (4 * e));
/** The less of two, eased where they meet over so much. */
const least = (a: number, b: number, e: number) => {
  const h = Math.max(0, Math.min(1, 0.5 + (b - a) / (2 * e)));
  return b + (a - b) * h - e * h * (1 - h);
};

/** Where each part of the port pod is, so much of the way out (0 shut, 1 out), from where it is shut. */
export function podPlaces(out: number): Record<PodPart, Place> {
  const now = posed(out);
  return Object.fromEntries(POD_PARTS.map((part) => [part, after(now[part], undo(SHUT[part]))])) as Record<PodPart, Place>;
}
/** The panel so much of the way out: how far along its own way and the engine's, how far turned, its place. */
function panelAt(out: number) {
  const [go, swing] = [soft(out / SHARE), soft((out - 1 + SHARE) / SHARE)];
  const down = (k: number) => k - WAY.straight * (1 - Math.exp(-k / WAY.straight));
  const turn = (WAY.turn * (1 + WAY.bent) * go) / (go + WAY.bent) + LAST.turn * swing;
  const by: P2 = [WAY.out * go + LAST.out * swing, (-WAY.down * down(go)) / down(1) + LAST.up * swing];
  return { go, swing, turn, panel: about(-turn, HUB, [HUB[0] + by[0], HUB[1] + by[1]]) };
}
/**
 * The carriage so much of the way out, and the panel's pin on it: up the panel as the panel goes down, keeping that pin as high as it was, as far as the bars
 * lying over it let it; what is left of its way once the engine is up.
 */
function carriageAt(panel: Place, swing: number) {
  const foot = put(panel, [HINGE[0], HINGE[1], 0]);
  const wanted = within((HINGE[1] - foot[1]) / (facing(panel, [CARRIAGE.way[0], CARRIAGE.way[1], 0])[1] * CARRIAGE.long), EASE);
  const kept = Math.max(0, least(wanted, UNDER_BARS + swing, 0.08));
  const last = kept + (1 - kept) * soft((swing - RISE) / (1 - RISE));
  const carriage = after(panel, about(0, HINGE, [HINGE[0] + CARRIAGE.way[0] * CARRIAGE.long * last, HINGE[1] + CARRIAGE.way[1] * CARRIAGE.long * last]));
  return { carriage, tip: put(carriage, [HINGE[0], HINGE[1], 0]) };
}
/**
 * The piston passes over the bay floor's outer edge (`bay`; across, up), and over its floor by the hole to the well, its rails' end lowest there: so much clear
 * of them at least. How steep it is shut.
 */
export const LEDGE: P2 = [1.475, 0.099];
const BY_WELL = 0.12;
const CLEAR = 0.006;
const SHUT_SLOPE = Math.atan2(HINGE[1] - ROOT[1], HINGE[0] - ROOT[0]);
/**
 * How little the piston can slope down so much of the way out, its root no lower than it sinks, clear of the bay's floor: its first length over the edge (the
 * box round its end is past it by the time this counts), its rails over the floor by the well.
 */
function flattest(out: number): number {
  const { panel, swing } = panelAt(out);
  const { tip } = carriageAt(panel, swing);
  const [dx, t] = [tip[0] - ROOT[0], plateOf(1, SLIDE.long).thick];
  let root = ROOT[1] - SINK;
  for (let k = 0; k < 3; k++) {
    const reach = Math.hypot(dx, tip[1] - root);
    // (Over each, the piston's middle at least so high: its depth under that, straight down.)
    const over = (x: number, floor: number, deep: number) => {
      const a = (x - ROOT[0]) / dx;
      return (floor + (deep * reach) / dx + CLEAR - tip[1] * a) / (1 - a);
    };
    const rails = ROOT[0] + ((SLIDE.long - RAILS_SHORT) * dx) / reach;
    root = Math.max(ROOT[1] - SINK, over(LEDGE[0], LEDGE[1], t), over(rails, BY_WELL, t + 0.006));
  }
  return Math.atan2(tip[1] - root, dx);
}
/** From each moment on (so far out, so many steps along the way), the steepest it must still be: it only ever straightens. */
const STEPS = 400;
const AHEAD = Array.from({ length: STEPS + 1 }, (_, k) => flattest(k / STEPS));
for (let k = STEPS - 1; k >= 0; k--) AHEAD[k] = Math.min(AHEAD[k]!, AHEAD[k + 1]!);
const ahead = (out: number) => {
  const at = Math.max(0, Math.min(STEPS, out * STEPS));
  const k = Math.min(STEPS - 1, Math.floor(at));
  return AHEAD[k]! + (AHEAD[k + 1]! - AHEAD[k]!) * (at - k);
};
/** How much of the panel's way the piston takes to straighten from how it lies shut to that. */
const BEND = 0.6;

/** The frame each part is made in (the panel, the engine and its half: the hull's own), so much of the way out. */
function posed(out: number): Record<PodPart, Place> {
  const { go, swing, turn, panel } = panelAt(out);
  // Its bars: up in a plane that leans in from the panel's own. (While the engine is still by the hull they hold it level, whatever the panel does.)
  const pin = put(panel, [BAR.x, BAR.y, 0]);
  const low = Math.max(0, BAR.y - pin[1]) / BAR.long;
  const held = Math.asin(low / Math.pow(1 + Math.pow(low / 0.22, 6), 1 / 6));
  const lift = held + (Math.PI / 2 - held) * swing;
  const lean = turn - BAR.lean;
  const up: V3 = [Math.sin(lean), Math.cos(lean), 0];
  const bz = add(mul([0, 0, 1], Math.cos(lift)), mul(up, Math.sin(lift)));
  const bx: V3 = [Math.cos(lean), -Math.sin(lean), 0];
  const bar = (along: number): Place => ({ x: bx, y: cross(bz, bx), z: bz, at: [pin[0], pin[1], along] });
  const end = put(bar(PIVOTS[0]), [0, 0, BAR.long]);
  const engineAt = about(ROLL * swing, [BAR.x, BAR.y], [end[0], end[1]], end[2] - PIVOTS[0] - BAR.long);
  const slid = APART * soft((swing - 0.35) / 0.65);
  // Its piston, straight from the hull's pin to the carriage's, turning about the one. As the panel goes out the carriage rides up the panel and the root slides
  // down its well, so that it straightens in step with the panel, never bending further down (the owner's word, 2026-12-13: "more synched so the arms don't
  // have to bend downwards initially"): from how it lies shut to the steepest it must still be, clear of the bay's floor. Its rails at the one, its lengths
  // each as much further out than the one before, the last at the carriage.
  const { carriage, tip } = carriageAt(panel, swing);
  const steep = SHUT_SLOPE + (ahead(out) - SHUT_SLOPE) * soft(go / BEND);
  const root: P2 = [ROOT[0], Math.max(ROOT[1] - SINK, Math.min(ROOT[1], tip[1] - Math.tan(steep) * (tip[0] - ROOT[0])))];
  const reach = Math.hypot(tip[0] - root[0], tip[1] - root[1]);
  const sx: V3 = [(tip[0] - root[0]) / reach, (tip[1] - root[1]) / reach, 0];
  const length = (k: number): Place => {
    const at = SHARES[k]! * (reach - SLIDE.long);
    return { x: sx, y: [-sx[1], sx[0], 0], z: [0, 0, 1], at: [root[0] + sx[0] * at, root[1] + sx[1] * at, 0] };
  };
  return {
    panel, carriage, engine: engineAt, half: after(engineAt, about(0, [0, 0], [-slid, 0])), aftBar: bar(PIVOTS[0]), foreBar: bar(PIVOTS[1]),
    socket: about(0, ROOT, root), rails: length(0), stage1: length(1), stage2: length(2), stage3: length(3),
  };
}
const SHUT = posed(0);

/** On its way out or in, as the ramp goes (ramp.ts): gently away, gently to rest; how long it takes, s (the film's: a second for the panel, as long for the engine). */
export const PODS = { seconds: 2.4, ease: 0.5 } as const;
export const podsOn = (way: RampWay, to: number, later: number): RampWay => rampOn(way, to, later, PODS);

/**
 * The carriage the panel's pin rides up on: a block either side of the piston's eye, the lugs it is pinned in, each with a shoe sunk in its groove; the pin
 * through them. Made shut, in the hull's own frame.
 */
function carriage(mesh: Mesh) {
  const [w, m] = [CARRIAGE.way, [-CARRIAGE.way[1], CARRIAGE.way[0]] as P2];
  // (Along the ship, up its way, off it into the bay.)
  const on: Surface = { at: (z, a, h) => [HINGE[0] + w[0] * a + m[0] * h, HINGE[1] + w[1] * a + m[1] * h, z], out: () => [m[0], m[1], 0], bends: [] };
  const block = (z0: number, z1: number, a: number, h0: number, h1: number, col: V3, mat: number) => {
    const shape: P2[] = [[Math.min(z0, z1), -a], [Math.max(z0, z1), -a], [Math.max(z0, z1), a], [Math.min(z0, z1), a]];
    mesh.slab(on, shape, h0, h1, col, mat);
    mesh.laid(on, shape, h0, mul(col, 0.7), mat, true);
  };
  const { at, wide } = CARRIAGE.groove;
  for (const way of [1, -1]) {
    block(SLIDE.z + way * 0.198, SLIDE.z + way * (at + wide + 0.004), 0.04, -0.012, 0.018, mul(HULL, 0.8), MAT.hull);
    block(SLIDE.z + way * (at - wide + 0.003), SLIDE.z + way * (at + wide - 0.003), 0.04, 0.004 - CARRIAGE.deep, -0.01, [0.3, 0.305, 0.3], MAT.belly);
  }
  mesh.rod([HINGE[0], HINGE[1], SLIDE.z - at], [HINGE[0], HINGE[1], SLIDE.z + at], 0.016, PIN, MAT.belly);
}

/** The block the piston's root turns on, sliding down the well's back: its plate, its two lugs out to the pin, the pin. Made shut (up), in the hull's own frame. */
function socket(mesh: Mesh) {
  const [x, y] = ROOT;
  const w = WELL.fore - SLIDE.z - 0.03;
  mesh.box([WELL.back + 0.004, y - 0.05, SLIDE.z - w], [WELL.back + 0.026, y + 0.05, SLIDE.z + w], mul(HULL, 0.7), MAT.hull);
  for (const way of [1, -1]) mesh.box([WELL.back + 0.02, y - 0.035, SLIDE.z + way * (w - 0.021)], [x + 0.032, y + 0.03, SLIDE.z + way * (w - 0.001)], mul(HULL, 0.8), MAT.hull);
  mesh.rod([x, y, SLIDE.z - w + 0.005], [x, y, SLIDE.z + w - 0.005], 0.016, PIN, MAT.belly);
}

/** A mesh made somewhere else in another: each place and each way of it as `at` and `way` put them. */
class Elsewhere extends Mesh {
  private readonly to: Mesh;
  private readonly at: (p: V3) => V3;
  private readonly way: (n: V3) => V3;
  constructor(to: Mesh, at: (p: V3) => V3, way: (n: V3) => V3) {
    super();
    [this.to, this.at, this.way] = [to, at, way];
  }
  override poly(c: readonly Corner[], col: V3, mat: number, how: { facing?: V3; size?: P2; edges?: number } = {}) {
    const want = how.facing ?? c.reduce<V3>((m, q) => add(m, q.n), [0, 0, 0]);
    this.to.poly(c.map((q) => ({ ...q, p: this.at(q.p), n: this.way(q.n) })), col, mat, { ...how, facing: this.way(want) });
  }
}
/** What is made for the port side, on the starboard one. */
export const mirrored = (to: Mesh): Mesh => new Elsewhere(to, ([x, y, z]) => [-x, y, z], ([x, y, z]) => [-x, y, z]);
const made = (to: Mesh, place: Place): Mesh => new Elsewhere(to, (p) => put(place, p), (n) => facing(place, n));
/** Where the engine lies folded, from where it is made. */
const FOLD: Place = { x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1], at: [0, FOLDED, -FOLDED] };

/** A moving part of one of its pods: which, on which side (1 port, -1 starboard), its triangles, shut. */
export type Pod = { part: PodPart; side: 1 | -1; data: Float32Array };
/** Its pods' parts, shut. */
export function pods(s: Shape, flank: Flank): Pod[] {
  return ([1, -1] as const).flatMap((side) =>
    POD_PARTS.map((part): Pod => {
      const whole = new Mesh();
      const to = side > 0 ? whole : mirrored(whole);
      if (part === 'panel') panel(to, s, flank);
      else if (part === 'carriage') carriage(to);
      else if (part === 'socket') socket(to);
      else if (part === 'engine') engine(made(to, FOLD), PIVOTS.map((z): V3 => [BAR.x, BAR.y - FOLDED, z + BAR.long + FOLDED]));
      else if (part === 'half') half(made(to, FOLD));
      else if (part === 'aftBar' || part === 'foreBar') strut(made(to, SHUT[part]), BAR.long);
      else if (part === 'rails') rails(made(to, SHUT[part]), SLIDE);
      else stage(made(to, SHUT[part]), Number(part.at(-1)), SLIDE);
      return { part, side, data: new Float32Array(whole.out) };
    }),
  );
}

/**
 * The bay a pod comes out of, cut in the base behind its panel, a ledge left all round that the panel covers: its aft edge and its fore one, each from its foot
 * up (along, round); how far out from the hull's middle its back is, just outside the cabin's wall.
 */
const AFT: readonly P2[] = [[2.97, 1.615], [2.022, 2.204], [1.46, 2.88]];
const FORE: readonly P2[] = [[4.97, 1.615], [4.97, 2.365], [4.5, 2.655], [3.85, 2.655], [3.6, 2.88]];
export const BAY = { back: 1.115, steps: [...new Set([...AFT, ...FORE].map(([, r]) => r))] } as const;
/** Between two corners round the base: where the bay is open there, along the hull at each of them, from its aft edge to its fore one. */
export function openAt(lo: number, hi: number): { aft: P2; fore: P2 } | null {
  const middle = (lo + hi) / 2;
  const edge = (line: readonly P2[]): P2 | null => {
    const i = line.findIndex(([, r], k) => k > 0 && line[k - 1]![1] < middle && middle < r);
    if (i < 0) return null;
    const [a, b] = [line[i - 1]!, line[i]!];
    const at = (r: number) => a[0] + ((b[0] - a[0]) * (r - a[1])) / (b[1] - a[1]);
    return [at(lo), at(hi)];
  };
  const [aft, fore] = [edge(AFT), edge(FORE)];
  return aft && fore && { aft, fore };
}

/**
 * The bay, and what in it stays: straight in from its edge to its back, dark; a hole low in its back to the well under the bench where its piston's root is,
 * the lugs it turns in; two rows of cylinders under its head, a strut aft.
 */
export function bay(mesh: Mesh, s: Shape, flank: Flank) {
  const surf = sideSurface(s, flank);
  const DARK: V3 = mul(COLOURS[MAT.belly]!, 0.75);
  const at = (u: number, r: number, back: boolean): Corner['p'] => {
    const p = surf.at(u, r, -SIDE_DEEP);
    return back ? [BAY.back, p[1], p[2]] : p;
  };
  // (The less of the day reaches a place the further in it is.)
  const face = (line: readonly (readonly [number, number, boolean])[], n: V3) =>
    mesh.poly(line.map(([u, r, back]) => ({ p: at(u, r, back), n, lit: back ? 0.22 : 0.8 })), DARK, MAT.belly, { facing: n });
  const strips = flank.slice(1).flatMap((b, k) => {
    const open = openAt(flank[k]!.s, b.s);
    return open ? [{ lo: flank[k]!.s, hi: b.s, ...open }] : [];
  });
  strips.forEach(({ lo, hi, aft, fore }, k) => {
    face([[aft[0], lo, false], [aft[1], hi, false], [aft[1], hi, true], [aft[0], lo, true]], aftWay(at(aft[0], lo, true), at(aft[1], hi, true), 1));
    face([[fore[0], lo, false], [fore[1], hi, false], [fore[1], hi, true], [fore[0], lo, true]], aftWay(at(fore[0], lo, true), at(fore[1], hi, true), -1));
    // (Its floor, its head, and where one of its edges steps in, a piece of head.)
    const under = strips[k - 1];
    if (!under) face([[aft[0], lo, false], [fore[0], lo, false], [fore[0], lo, true], [aft[0], lo, true]], [0, 1, 0]);
    else if (under.fore[1] > fore[0] + 1e-4) face([[fore[0], lo, false], [under.fore[1], lo, false], [under.fore[1], lo, true], [fore[0], lo, true]], [0, -1, 0]);
    if (!strips[k + 1]) face([[aft[1], hi, false], [fore[1], hi, false], [fore[1], hi, true], [aft[1], hi, true]], [0, -1, 0]);
  });
  // (Its back, in one, round the hole: up its aft edge and down its fore one, along the ship and up.)
  const edge = [...strips.flatMap(({ lo, hi, aft }) => [at(aft[0], lo, true), at(aft[1], hi, true)]), ...[...strips].reverse().flatMap(({ lo, hi, fore }) => [at(fore[1], hi, true), at(fore[0], lo, true)])];
  const outline = edge.map((p): P2 => [p[2], p[1]]).filter((p, i, all) => Math.hypot(p[0] - all[(i + all.length - 1) % all.length]![0], p[1] - all[(i + all.length - 1) % all.length]![1]) > 1e-6);
  const back = withHoles(outline, [[[WELL.aft, WELL.low], [WELL.fore, WELL.low], [WELL.fore, WELL.high], [WELL.aft, WELL.high]]]);
  for (const tri of triangles(back)) mesh.poly(tri.map((i): Corner => ({ p: [BAY.back, back[i]![1], back[i]![0]], n: [1, 0, 0], lit: 0.22 })), DARK, MAT.belly, { facing: [1, 0, 0] });
  // (The well: its floor, its head, its ends and its back, darker the further in.)
  const well = (corners: readonly V3[], n: V3) => mesh.poly(corners.map((p): Corner => ({ p, n, lit: p[0] > BAY.back - 0.01 ? 0.22 : 0.08 })), DARK, MAT.belly, { facing: n });
  const [x0, x1, y0, y1, z0, z1] = [WELL.back, BAY.back, WELL.low, WELL.high, WELL.aft, WELL.fore];
  well([[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], [0, 1, 0]);
  well([[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0, -1, 0]);
  well([[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], [0, 0, 1]);
  well([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0, 0, -1]);
  well([[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]], [1, 0, 0]);
  // (The socket's two tracks down the well's back: their faces and their sides, the rest against the well.)
  for (const way of [1, -1]) {
    const [za, zb, front] = [SLIDE.z + way * (z1 - SLIDE.z - 0.028), SLIDE.z + way * (z1 - SLIDE.z - 0.006), x0 + 0.03];
    mesh.flat([[front, y0, za], [front, y0, zb], [front, y1, zb], [front, y1, za]], [1, 0, 0], mul(PIN, 0.5), MAT.belly);
    for (const [z, n] of [[za, -way], [zb, way]] as const) mesh.flat([[x0, y0, z], [front, y0, z], [front, y1, z], [x0, y1, z]], [0, 0, n], mul(PIN, 0.4), MAT.belly);
  }
  // (Its cylinders just under its head, over the folded engine: not at the coarser levels of detail.)
  if (detail() >= 2) return;
  const PALE: V3 = [0.4, 0.41, 0.41];
  for (const x of [1.27, 1.45]) {
    for (const [z0, z1] of [[-2.62, -2.2], [-2.12, -1.7], [-1.62, -1.2]] as const) mesh.rod([x, 1.208, z0], [x, 1.208, z1], 0.03, PALE, MAT.belly);
    mesh.rod([x, 1.208, -2.7], [x, 1.208, -1.12], 0.018, mul(PALE, 0.4), MAT.belly);
  }
  mesh.rod([1.12, 0.78, -2.56], [1.5, 1.14, -2.78], 0.035, mul(PALE, 0.8), MAT.belly);
  mesh.rod([1.12, 0.7, -2.5], [1.5, 0.98, -2.66], 0.02, mul(PALE, 0.5), MAT.belly);
}
/** The way out of a wall straight across the hull, from one place up it to another, facing fore (1) or aft (-1). */
function aftWay(a: V3, b: V3, fore: 1 | -1): V3 {
  const n = unit(cross([1, 0, 0], sub(b, a)));
  return n[2] * fore > 0 ? n : mul(n, -1);
}
