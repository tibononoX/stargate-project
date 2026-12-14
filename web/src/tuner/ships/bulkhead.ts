// The wall between the puddle jumper's cockpit and its aft cabin (cabin.ts). It leans, its head further aft than its foot by a third of how high it is, as
// the show's films of the set's inside have it: its doorway's two edges and the corners of what is sunk in it put in space through four cameras, each from
// both its sides at once (17 to 19.5° from upright; on that plane the doorway's sides and the shapes' are parallel). Its doorway lined with metal: a plate
// either side of two grooves, a fin between them, for the doors that shut it, a row of sunk screws down each plate; beside it on both faces a shape sunk in
// the wall, stepped like the ship's other lines; the doors, two leaves that meet in the middle and slide apart into it (the owner's request, 2026-12-13: "Add
// a double sliding door to the middle wall separating the two"), as the show's film of the cockpit has them shut. Heights over its floor, m. Pure.
import { COLOURS, MAT, add, mul, sub, unit, withHoles, type Mesh } from './mesh.ts';
import { type P2, type Surface, type V3 } from './relief.ts';
import { sunken, type Half } from './room.ts';

/** Its doorway: half as wide, how high. */
export const PASSAGE = { half: 0.362, high: 1.886 };
/** How much further fore it is a metre down; how thick it is along the ship. */
export const LEAN = 0.325;
export const THICK = 0.105;
const L = Math.hypot(1, LEAN);
const IN = COLOURS[MAT.cabin]!;
const RAIL: V3 = [0.46, 0.455, 0.43];
const DARK: V3 = [0.03, 0.03, 0.032];
/** The shape sunk in it beside its doorway (out from the middle, up), from its foot by that round: up the near side to its point, down the far one; how deep. */
const SUNK: readonly P2[] = [[0.432, 0.37], [0.432, 0.886], [0.507, 0.95], [0.512, 1.551], [0.615, 1.464], [0.617, 1.186], [0.677, 1.236], [0.677, 0.87], [0.553, 0.777], [0.553, 0.652], [0.677, 0.526], [0.677, 0.37]];
const DEEP = 0.016;
/**
 * How far out its faces go, into the walls either side (m from the middle): past the back of the black recess along them under their vaults (room.ts
 * RECESS, 1.115), which its faces left open by 1.5 cm at their heads, the sky seen through (the owner, 2026-12-14: "there's a gap in the model"); not
 * so far as the pod bay behind it (at 1.125 its edge showed there, its pods out).
 */
export const OUT = 1.12;
/** Across its doorway's lining, from its aft face to its fore one: the two grooves' edges, so much of its thickness; how deep they are; its screws, so far apart. */
const GROOVES: readonly P2[] = [[0.29, 0.45], [0.54, 0.7]];
const GROOVE = 0.02;
const SCREWS = 0.22;

/**
 * Its doorway's two leaves, after the owner's film of the show (its cockpit, the door shut, 17.5 s on): each in one of the lining's grooves, the port one in
 * the fore one, the starboard one in the aft one, a centimetre past the middle so that they overlap there; how thick; how far each slides into the wall to
 * open; the shapes sunk in each (from the middle out, up from the floor; the other's the same the other way round): a long one high up, its foot slanting
 * down to the middle, a narrow one low down, its head slanting up to it; how deep. How long they take to open or shut, s; how gently.
 */
export const LEAF = { seam: 0.012, thick: 0.014, slide: 0.396, deep: 0.004 } as const;
const LEAF_SHAPES: readonly (readonly P2[])[] = [
  [[0.13, 0.98], [0.25, 1.19], [0.25, 1.7], [0.13, 1.7]],
  [[0.15, 0.18], [0.25, 0.18], [0.25, 0.64], [0.15, 0.75]],
];
export const DOORS = { seconds: 1.1, ease: 0.4 } as const;

/** Where its faces are along the ship so high over the floor, its fore one `at` a place at its doorway's head. */
export const foreFace = (at: number, h: number) => at + (PASSAGE.high - h) * LEAN;
export const aftFace = (at: number, h: number) => foreFace(at, h) - THICK;
/** What is fore of it, and aft of it: up to so far into it (m), past the floor of what is sunk in it, so that nothing shows between. */
const INTO = DEEP + 0.004;
export const sidesOf = (floor: number, at: number): { fore: Half; aft: Half } => {
  const d = (face: number) => (LEAN * floor + face) / L;
  return { fore: { n: [0, -LEAN / L, -1 / L], d: -d(foreFace(at, 0)) + INTO }, aft: { n: [0, LEAN / L, 1 / L], d: d(aftFace(at, 0)) + INTO } };
};

/** It, `at` its fore face at its doorway's head; each face and what lines its doorway made by a mesh of its own, the light of the lamps by it with it. */
export function bulkhead({ fore, aft, lining }: { fore: Mesh; aft: Mesh; lining: Mesh }, floor: number, at: number) {
  const { half, high } = PASSAGE;
  for (const [mesh, face, way, shade] of [[fore, foreFace, 1, 0.98], [aft, aftFace, -1, 0.95]] as const) {
    const surf: Surface = { at: (x, h, o) => [x, floor + h + (way * o * LEAN) / L, face(at, h) + (way * o) / L], out: () => [0, (way * LEAN) / L, way / L], bends: [] };
    for (const side of [1, -1]) {
      const on = (p: readonly P2[]) => p.map(([x, h]): P2 => [side * x, h]);
      // (Its face in two, either side of what is sunk in it.)
      const [foot, tip] = [SUNK[0]!, SUNK[3]!];
      for (const part of [[[half, 0], [foot[0], 0], ...SUNK.slice(0, 4), [tip[0], 2.13], [0, 2.13], [0, high], [half, high]], [[foot[0], 0], [OUT, 0], [OUT, 1.72], [0.8, 2.13], [tip[0], 2.13], ...SUNK.slice(3), foot]] as P2[][]) mesh.shaded(surf, on(part), 0, mul(IN, shade), MAT.cabin, () => 1, 0.14);
      sunken(mesh, surf, on(SUNK), DEEP, mul(IN, shade));
    }
  }
  // Its doorway's lining, from its aft face to its fore one: what of it is sunk in a groove, how deep; the sides, the head, the sill.
  const strips: readonly [number, number, number][] = [[0, GROOVES[0]![0], 0], [...GROOVES[0]!, GROOVE] as [number, number, number], [GROOVES[0]![1], GROOVES[1]![0], 0], [...GROOVES[1]!, GROOVE] as [number, number, number], [GROOVES[1]![1], 1, 0]];
  const z = (h: number, t: number) => aftFace(at, h) + THICK * t;
  for (const side of [1, -1]) {
    const on = (h: number, t: number, o: number): V3 => [side * (half + o), floor + h, z(h, t)];
    for (const [a, b, o] of strips) {
      // (In pieces, for the lamps near by.)
      // (A groove as far up as the one over the doorway, which it meets at the corner.)
      for (let k = 0; k < 12; k++) {
        const [h0, h1] = [((high + o) * k) / 12, ((high + o) * (k + 1)) / 12];
        lining.flat([on(h0, a, o), on(h0, b, o), on(h1, b, o), on(h1, a, o)], [-side, 0, 0], o ? DARK : RAIL, o ? MAT.gap : MAT.cabin);
      }
      if (o) for (const [t, way] of [[a, 1], [b, -1]] as const) lining.flat([on(0, t, 0), on(0, t, o), on(high + o, t, o), on(high + o, t, 0)], [0, (way * LEAN) / L, way / L], mul(RAIL, 0.3), MAT.cabin);
      else if (b - a > 0.2) {
        // (Its screws, each in its hole.)
        const [up, along]: [V3, V3] = [unit(sub(on(1, 0, 0), on(0, 0, 0))), [0, 0, 1]];
        for (let h = high - SCREWS / L; h > 0.1; h -= SCREWS / L)
          for (const [r, off, col] of [[0.0065, 0.0005, mul(RAIL, 0.2)], [0.0045, 0.0009, mul(RAIL, 0.75)]] as const) {
            const ring = Array.from({ length: 6 }, (_, k): V3 => add(on(h, (a + b) / 2, -off), add(mul(up, r * Math.sin((k * Math.PI) / 3)), mul(along, r * Math.cos((k * Math.PI) / 3)))));
            lining.flat(ring, [-side, 0, 0], col, MAT.cabin);
          }
      }
    }
  }
  const over = (x: number, t: number, o: number): V3 => [x, floor + high + o, z(high + o, t)];
  for (const [a, b, o] of strips) {
    const wide = half + o;
    lining.flat([over(-wide, a, o), over(wide, a, o), over(wide, b, o), over(-wide, b, o)], [0, -1, 0], o ? DARK : mul(RAIL, 0.7), o ? MAT.gap : MAT.cabin);
    if (o) for (const [t, way] of [[a, 1], [b, -1]] as const) lining.flat([over(-wide, t, 0), over(wide, t, 0), over(wide, t, o), over(-wide, t, o)], [0, 0, way], mul(RAIL, 0.25), MAT.cabin);
  }
  const sill: Surface = { at: (x, t, o) => [x, floor + o, z(0, t)], out: () => [0, 1, 0], bends: [] };
  lining.slab(sill, [[-half, 0], [half, 0], [half, 1], [-half, 1]], 0, 0.008, mul(RAIL, 0.8), MAT.cabin);
  for (const [a, b] of GROOVES) lining.laid(sill, [[-half, a], [half, a], [half, b], [-half, b]], 0.0092, DARK, MAT.gap);
}

/**
 * One of its doorway's leaves, shut (`side`: 1 port, -1 starboard), `at` the wall's fore face at its doorway's head: its fore face and what is sunk in it made by
 * one mesh, lit by the cockpit's lamps, its aft face by another, lit by the cabin's; its edges with the first. To open, it slides `LEAF.slide` that way.
 */
export function leaf({ fore, aft }: { fore: Mesh; aft: Mesh }, side: 1 | -1, floor: number, at: number) {
  const [a, b] = GROOVES[side > 0 ? 1 : 0]!;
  const t = (a + b) / 2;
  // (Its middle's plane, so far off it towards the cockpit (1) or the cabin (-1); across, up, off.)
  const plane = (o: number, way: 1 | -1): Surface => ({
    at: (x, h, d) => [x, floor + h + ((o + way * d) * LEAN) / L, aftFace(at, h) + THICK * t + (o + way * d) / L],
    out: () => [0, (way * LEAN) / L, way / L],
    bends: [],
  });
  const on = (p: readonly P2[]) => p.map(([x, h]): P2 => [side * x, h]);
  // (Just over the sill, up into the head's groove, from past the middle out into the side's.)
  const outline = on([[-LEAF.seam, 0.012], [PASSAGE.half + GROOVE - 0.003, 0.012], [PASSAGE.half + GROOVE - 0.003, PASSAGE.high + GROOVE - 0.003], [-LEAF.seam, PASSAGE.high + GROOVE - 0.003]]);
  const shapes = LEAF_SHAPES.map(on);
  for (const [mesh, way] of [[fore, 1], [aft, -1]] as const) {
    const surf = plane((way * LEAF.thick) / 2, way);
    mesh.laid(surf, withHoles(outline, shapes), 0, mul(IN, 0.96), MAT.cabin);
    for (const shape of shapes) sunken(mesh, surf, shape, LEAF.deep, mul(IN, 0.96));
    // (Where the two meet, a dark line down its edge, as the film shows the seam.)
    mesh.laid(surf, on([[-LEAF.seam, 0.012], [0.005 - LEAF.seam, 0.012], [0.005 - LEAF.seam, PASSAGE.high], [-LEAF.seam, PASSAGE.high]]), 0.0004, DARK, MAT.gap);
  }
  fore.wall(plane(-LEAF.thick / 2, 1), outline, 0, LEAF.thick, mul(IN, 0.75), MAT.cabin);
}
