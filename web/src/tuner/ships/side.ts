// The puddle jumper's side as a surface (jumper.ts lays its plates on it, pods.ts its drive pods): so far along it from the roof's rear end, so far round it
// from the floor's middle, so far off it (m). What stands on it or is cut in it at a slant (`tilted`): a face of its own, flatter than the hull's curve, with
// walls between the two where they part (`standing`, `cutIn`). In the hull's own frame, its port side (+x). Pure.
import { detail } from './detail.ts';
import { COLOURS, MAT, WALL, add, cross, dot, mul, sub, unit, withHoles, type Corner, type Light, type Mesh } from './mesh.ts';
import { along, area2, inset, type P2, type Surface, type V3 } from './relief.ts';
import { SKIRT, ends, halfAt, type Shape } from './shape.ts';

/** Corners round its side: where each is across and up, the way out of it there, how far round it is. */
export type Flank = readonly { p: P2; n: P2; s: number }[];

/** Its side alone, as `section`'s corners: from the foot of what runs on under its floor's edge up to the middle of its roof. */
export function flankOf(s: Shape, half: Flank): Flank {
  const keel = half.reduce((k, c, i) => (c.p[1] === 0 ? i : k), 0);
  const under: { p: P2; n: P2; s: number }[] = [];
  let last = half[keel]!;
  for (let k = 1; k <= 4; k++) {
    const y = (-SKIRT * k) / 4;
    const p: P2 = [halfAt(y, s), y];
    const n = unit([1, -(halfAt(y + 1e-4, s) - halfAt(y - 1e-4, s)) / 2e-4, 0]);
    last = { p, n: [n[0], n[1]], s: last.s - Math.hypot(p[0] - last.p[0], p[1] - last.p[1]) };
    under.push(last);
  }
  return [...under.reverse(), ...half.slice(keel)];
}

/** A place so far round it: across, up, the way out of it. */
export function roundAt(flank: Flank, r: number): { x: number; y: number; n: V3 } {
  let k = 1;
  while (k < flank.length - 1 && flank[k]!.s < r) k++;
  const [a, b] = [flank[k - 1]!, flank[k]!];
  const t = Math.max(0, Math.min(1, (r - a.s) / (b.s - a.s || 1)));
  const n = unit([a.n[0] + (b.n[0] - a.n[0]) * t, a.n[1] + (b.n[1] - a.n[1]) * t, 0]);
  return { x: a.p[0] + (b.p[0] - a.p[0]) * t, y: a.p[1] + (b.p[1] - a.p[1]) * t, n };
}

/** How far round it is so high up. */
export function roundTo(flank: Flank, y: number): number {
  let k = 1;
  while (k < flank.length - 1 && flank[k]!.p[1] < y) k++;
  const [a, b] = [flank[k - 1]!, flank[k]!];
  return a.s + ((y - a.p[1]) / (b.p[1] - a.p[1] || 1)) * (b.s - a.s);
}

/** Its port side (or, `side` -1, its starboard one) as a surface. */
export function sideSurface(s: Shape, flank: Flank, side: 1 | -1 = 1): Surface {
  const { rear } = ends(s);
  return {
    at: (u, r, h) => {
      const q = roundAt(flank, r);
      return [side * (q.x + q.n[0] * h), q.y + q.n[1] * h, rear + u];
    },
    out: (_u, r) => {
      const q = roundAt(flank, r);
      return [side * q.n[0], q.n[1], 0];
    },
    bends: flank.map((c) => c.s),
  };
}

/** How high a slanted face lies at each place, flat between three corners: (along, round, off the surface) each. */
export function slant(a: Readonly<V3>, b: Readonly<V3>, c: Readonly<V3>): (u: number, r: number) => number {
  const n = cross(sub([...b], [...a]), sub([...c], [...a]));
  return (u, r) => a[2] - (n[0] * (u - a[0]) + n[1] * (r - a[1])) / n[2];
}

/** A surface with another's height on it, its ways out turned as that slopes. */
export function tilted(on: Surface, high: (a: number, b: number) => number): Surface {
  const E = 1e-3;
  return {
    at: (a, b, h) => on.at(a, b, high(a, b) + h),
    out: (a, b) => {
      const n = on.out(a, b);
      const ta = unit(sub(on.at(a + E, b, 0), on.at(a - E, b, 0)));
      const tb = cross(n, ta);
      const right = dot(tb, sub(on.at(a, b + E, 0), on.at(a, b - E, 0))) > 0 ? tb : mul(tb, -1);
      const [da, db] = [(high(a + E, b) - high(a - E, b)) / (2 * E), (high(a, b + E) - high(a, b - E)) / (2 * E)];
      return unit(add(n, add(mul(ta, -da), mul(right, -db))));
    },
    bends: on.bends,
  };
}

/** How little two faces part where no wall, and no rubbed edge, is worth drawing between them (m); how far apart they are, at a place. */
const PART = 1e-3;
const apart = (low: Surface, high: Surface, [u, r]: P2) => Math.max(0, dot(sub(high.at(u, r, 0), low.at(u, r, 0)), low.out(u, r)));
/** Each edge's way out of an outline (or, of one cut in, its wall's way: into it), along the surface. */
function waysOf(poly: readonly P2[], into: boolean): P2[] {
  const right = area2(poly) > 0 !== into;
  return poly.map((a, i) => {
    const b = poly[(i + 1) % poly.length]!;
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return right ? [(b[1] - a[1]) / l, -(b[0] - a[0]) / l] : [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
  });
}
/** Facing the nose, a wall catches the light: its paint is worn pale, as in the show's film of the ship in the sun; the others are dark. */
const faces = ([fore]: P2) => fore > 0.35;
/**
 * The walls between two faces along an outline, where they part: from `low` up to `high` (surfaces both), facing away from the outline's inside (or into
 * it): the wall of what stands out, or of what is cut in.
 */
function walls(mesh: Mesh, low: Surface, high: Surface, poly: readonly P2[], col: V3, into: boolean) {
  const ways = waysOf(poly, into);
  poly.forEach((from, i) => {
    const line = along(from, poly[(i + 1) % poly.length]!, low.bends);
    const o = ways[i]!;
    for (let k = 0; k + 1 < line.length; k++) {
      const [a, b] = [line[k]!, line[k + 1]!];
      const [ta, tb] = [apart(low, high, a), apart(low, high, b)];
      if (Math.max(ta, tb) < PART || Math.hypot(b[0] - a[0], b[1] - a[1]) < 1e-9) continue;
      // (The way it faces, along the surface, then square to itself.)
      const [u, r] = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
      const out = sub(low.at(u + o[0] * 1e-3, r + o[1] * 1e-3, 0), low.at(u - o[0] * 1e-3, r - o[1] * 1e-3, 0));
      const quad = [low.at(a[0], a[1], 0), low.at(b[0], b[1], 0), high.at(b[0], b[1], 0), high.at(a[0], a[1], 0)];
      const square = unit(cross(sub(quad[1]!, quad[0]!), sub(ta > tb ? quad[3]! : quad[2]!, quad[0]!)));
      const n = dot(square, out) >= 0 ? square : mul(square, -1);
      const tall = Math.max(ta, tb);
      // (Its own height measured down from its top: that is where its paint is rubbed.)
      const corners = quad.map((p, q): Corner => ({ p, n, l: [0, q > 1 ? tall : tall - (q === 0 ? ta : tb)] }));
      mesh.poly(corners.filter((c, q) => Math.hypot(...sub(c.p, corners.at(q - 1)!.p)) > 1e-9), mul(col, faces(o) ? 1.55 : 0.8), MAT.hull, { facing: n, size: [1, tall], edges: WALL });
    }
  });
}
/** Which of an outline's edges two faces part along (each by its first corner): the others have no edge to rub. */
const parted = (low: Surface, high: Surface, poly: readonly P2[]) => (i: number) => [poly[i]!, poly[(i + 1) % poly.length]!].some((p) => apart(low, high, p) > 6 * PART);

/**
 * How far the faces that stand out of the sides' plates stand out of them (m): flat on them, as high all round (the owner, 2026-12-13: "should lay flat on
 * the hull's shape, right now they're sinking inside of it"; they were planes standing out along one line and running down flush).
 */
export const STAND = 0.03;
/** How wide the shadow along a step's foot is (m), where the step is at least as high. */
const SHADE = 0.02;
/**
 * A face that stands out of a surface: itself (holes cut in it), its edges rubbed, its walls, and along their foot, but by those that face the nose, a dark
 * line, as narrow as the step is low.
 */
export function standing(mesh: Mesh, on: Surface, face: Surface, poly: readonly P2[], col: V3, holes: readonly (readonly P2[])[] = []) {
  // (A few centimetres proud, nothing from as far as the coarsest level of detail serves.)
  if (detail() === 3) return;
  mesh.laid(face, withHoles(poly, holes), 0, col, MAT.hull);
  mesh.worn(face, poly, 0, col, { keep: parted(on, face, poly) });
  walls(mesh, on, face, poly, col, false);
  const [ways, off] = [waysOf(poly, false), inset(poly, -SHADE)];
  const foot = poly.map((p, i): P2 => {
    const k = Math.min(1, apart(on, face, p) / SHADE);
    return [p[0] + (off[i]![0] - p[0]) * k, p[1] + (off[i]![1] - p[1]) * k];
  });
  poly.forEach((a, i) => {
    const j = (i + 1) % poly.length;
    if (faces(ways[i]!) || !parted(on, face, poly)(i)) return;
    for (const tri of [[a, poly[j]!, foot[j]!], [a, foot[j]!, foot[i]!]]) mesh.laid(on, tri, 0.0025, COLOURS[MAT.gap]!, MAT.gap);
  });
}
/** How far apart the day's light on such a floor is worked out, m: half the way it darkens over towards a wall (7 cm since the weapon bays came: 5 before). */
const FLOOR_CELL = 0.07;
/**
 * A face cut in a surface: its floor (holes cut in it), hammered, the less of the day on it the nearer it is to a wall that stands over it (`dark`: how much
 * is left of it there); its walls; the edge it is cut in rubbed.
 */
export function cutIn(mesh: Mesh, from: Surface, floor: Surface, poly: readonly P2[], col: V3, dark: number, holes: readonly (readonly P2[])[] = [], rub = true) {
  if (detail() === 3) return;
  const ways = waysOf(poly, true);
  const over = poly.map((a, i) => [a, poly[(i + 1) % poly.length]!] as const).filter((edge, i) => !faces(ways[i]!) && ways[i]![1] < 0.5 && edge.some((p) => apart(floor, from, p) > 6 * PART));
  const light: Light = (u, r) => {
    const near = over.reduce((m, [a, b]) => {
      const [du, dr] = [b[0] - a[0], b[1] - a[1]];
      const t = Math.max(0, Math.min(1, ((u - a[0]) * du + (r - a[1]) * dr) / (du * du + dr * dr)));
      return Math.min(m, Math.hypot(u - a[0] - du * t, r - a[1] - dr * t));
    }, 1);
    return dark + (0.95 - dark) * Math.min(1, near / 0.14);
  };
  mesh.shaded(floor, withHoles(poly, holes), 0, col, MAT.rough, light, FLOOR_CELL);
  if (rub) mesh.worn(from, poly, 0, col, { hole: true, keep: parted(floor, from, poly) });
  // (Their foot a hair under the floor, which is cut in squares, not where the surface bends.)
  walls(mesh, tilted(floor, () => -0.002), from, poly, col, true);
}
