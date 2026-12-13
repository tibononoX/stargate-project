// The puddle jumper's weapon bays (the owner's request, 2026-12-13: "The green area needs a cutout, like the pods, because it'll hold the weapon bay of the
// jumper (it can deploy and retract too, like the pods, independently, and it goes as far as half the deployed pods go)", drawn over its side fore of the
// pod's panel; their choices: its front edge straight as drawn, out straight sideways, the drones in it). In each a panel cut out of the fore plate, the part
// of the face on it that lies aft of its front edge going with it; behind it seven drones, their noses forward, each held to its inner face by a bracket, in
// two staggered columns along its curve, bare ("That's how the drones should be mounted, not encased in a box like right now", drawn over the box it first
// had); an arm of three broad stages along the bay's floor, under them only, that carries it straight out, far enough for the drones to clear the hull. The bay
// it comes out of is cut in the base a ledge in from the panel's edge, over the cockpit's floor and outside its wall. Made shut, in the hull's own frame, its
// port side; the starboard one the same the other way round. Pure.
import { detail } from './detail.ts';
import { COLOURS, MAT, Mesh, add, cross, mul, sub, unit, type Corner } from './mesh.ts';
import { SIDE_DEEP, mirrored } from './pods.ts';
import { rampOn, type RampWay } from './ramp.ts';
import { triangles, type P2, type Surface, type V3 } from './relief.ts';
import { SHAPE, section, type Shape } from './shape.ts';
import { STAND, flankOf, sideSurface, standing, tilted, type Flank } from './side.ts';

const HULL = COLOURS[MAT.hull]!;
/** How thick the panel is (as a pod's): shut, it stands just off the base. */
const THICK = 0.13;

/** The fore plate's aft edge (along the hull from the roof's rear end, round it from the floor's middle: m), which the panel's aft edge runs down. */
export const plateAft = (r: number) => 5.2 + ((2.46 - r) * 0.02) / 1.16;
/** The panel's front edge, straight, as the owner drew it: how far along it is so far round. */
export const seamAt = (r: number) => 6.34 - ((r - 1.65) * (6.34 - 5.947)) / (2.43 - 1.65);
/** Its top, level with the pod's panel's fore corner, and its foot, just over the hull's own; its outline (along, round). */
export const PANEL = { top: 2.42, foot: 1.65 } as const;
export const WEAPON_PANEL: readonly P2[] = [
  [plateAft(PANEL.top), PANEL.top], [seamAt(PANEL.top), PANEL.top], [seamAt(PANEL.foot), PANEL.foot], [plateAft(PANEL.foot), PANEL.foot],
];

/**
 * The bay: from so far round to so far, where the hull's section has corners already (its floor a few centimetres over the cockpit's, which reaches out to
 * the hull under it), a ledge in from the panel's aft and front edges; its back, how far out from the hull's middle, just outside the cockpit's wall.
 */
const HALF = section(SHAPE, 0.04);
const MARKS = HALF.map((c) => c.s);
const nearest = (r: number) => MARKS.reduce((m, s) => (Math.abs(s - r) < Math.abs(m - r) ? s : m));
export const OPENING = { low: nearest(1.75), high: nearest(2.39), back: 1.12, aft: 0.04, fore: 0.045 } as const;
const aftAt = (r: number) => plateAft(r) + OPENING.aft;
const foreAt = (r: number) => seamAt(r) - OPENING.fore;
/** Between two corners round the base: where the bay is open there, along the hull at each of them, from its aft edge to its fore one. */
export function weaponOpenAt(lo: number, hi: number): { aft: P2; fore: P2 } | null {
  if (lo < OPENING.low - 1e-3 || hi > OPENING.high + 1e-3) return null;
  return { aft: [aftAt(lo), aftAt(hi)], fore: [foreAt(lo), foreAt(hi)] };
}

/**
 * Where its drones are held, behind the panel (across, up, along the hull: m, its port side): from the arm's inner end, over its ribs and under the bay's
 * head, clear of the bay's aft wall and of its fore one, which slants, by a centimetre and a half; out to the panel's inner face.
 */
export const RACK = { back: 1.135, low: 0.303, high: 0.768, aft: 0.712, fore: 1.355 } as const;
/**
 * Its drones, as the owner drew them, along the panel's curve ("Make the mounts follow the curvature of the panel"): how far round the side each one's middle
 * is and how far in from the panel's inner face, square to it, the column by the panel and the one further in staggered between it; how long each is, its
 * nose forward, how thick at its thickest, its outline from its tail to its nose (how far along, how thick, of those); how many faces round.
 */
export const DRONES = {
  at: [[1.9, 0.085], [2.04, 0.085], [2.18, 0.085], [2.32, 0.085], [1.97, 0.2], [2.11, 0.2], [2.25, 0.2]] as readonly P2[],
  long: 0.6,
  r: 0.045,
  shape: [[0, 0], [0.18, 0.62], [0.42, 0.95], [0.62, 1], [0.8, 0.9], [0.93, 0.6], [1, 0]] as readonly P2[],
  sides: 8,
} as const;
/** Their brackets: a flat bar from each drone's middle to the panel's inner face, square to it, so wide along the ship, so thick. */
export const BRACKET = { wide: 0.05, thick: 0.012 } as const;
const STEEL: V3 = mul(HULL, 0.72);
const GOLD: V3 = [0.74, 0.58, 0.22];
/**
 * Its arm, along the bay's floor, under its drones only (the owner, 2026-12-13: "make the weapon pod's arm hold it only on its low part, no up part. and make
 * its arm wide as 70% of the panel's length, and make it look more sturdy"): three stages, one on another, the first fixed in the bay, the middle one going half
 * as far as the panel, the last, its end at the panel's inner face, going with it; each narrower than the one under it along the ship, the first as wide as
 * seven tenths of the panel's length where the arm meets it, its aft edge clear of the bay's aft wall; so thick each; two ribs along the last's top, so high,
 * so wide; its foot up the panel's inner face, so high.
 */
const ARM_WIDE = 0.7 * (seamAt(OPENING.low) - plateAft(OPENING.low));
export const ARM = { aft: 0.712, wide: [ARM_WIDE, ARM_WIDE - 0.04, ARM_WIDE - 0.08], thick: [0.03, 0.025, 0.025], rib: { high: 0.012, wide: 0.016 }, foot: 0.07 } as const;
const ARM_MIDDLE = ARM.aft + ARM.wide[0] / 2;
/**
 * How far out the panel and what it carries come, m: just far enough that its drones are out of the hull, with so much to spare (the owner: half as far as a
 * pod's panel first, then half that, "Make the weapon bay open half less", then "make it open a bit more so the drones can be out with a bit of margin");
 * how long they take, eased as the pods.
 */
const SPARE = 0.05;
const FLANK = flankOf(SHAPE, HALF);
export const WEAPONS = { out: clearOf(sideSurface(SHAPE, FLANK), FLANK) + SPARE, seconds: 1, ease: 0.5 } as const;
export const weaponsOn = (way: RampWay, to: number, later: number): RampWay => rampOn(way, to, later, WEAPONS);

/** Where a drone's middle is, across and up, and the way out of the panel there (across, up). */
export function droneAt(surf: Surface, [round, inward]: P2): { at: P2; out: P2 } {
  const [p, n] = [surf.at(0, round, -THICK - inward), surf.out(0, round)];
  return { at: [p[0], p[1]], out: [n[0], n[1]] };
}
/** How far out its drones must come for the whole of each, round it, to be out of the hull's side at its height. */
function clearOf(surf: Surface, flank: Flank): number {
  const hullAt = (y: number) => {
    for (let k = 1; k < flank.length; k++) {
      const [a, b] = [flank[k - 1]!.p, flank[k]!.p];
      if ((a[1] - y) * (b[1] - y) <= 0 && a[1] !== b[1]) return a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]);
    }
    return 0;
  };
  return Math.max(
    ...DRONES.at.flatMap((place) => {
      const { at: [x, y] } = droneAt(surf, place);
      return Array.from({ length: 16 }, (_, k) => hullAt(y + DRONES.r * Math.sin((k * Math.PI) / 8)) - x - DRONES.r * Math.cos((k * Math.PI) / 8));
    }),
  );
}

/** Its moving parts: the panel, its drones and the arm's last stage, which go all the way; the arm's middle stage, which goes half as far. */
export const WEAPON_PARTS = ['outer', 'middle'] as const;
export type WeaponPart = { part: (typeof WEAPON_PARTS)[number]; side: 1 | -1; data: Float32Array };
/** How far one of those parts has come, so much of the way out (0 in, 1 out): straight out of its side. */
export const weaponAt = (part: WeaponPart['part'], side: 1 | -1, out: number): V3 => [side * WEAPONS.out * Math.max(0, Math.min(1, out)) * (part === 'outer' ? 1 : 0.5), 0, 0];

/** The bay's floor and head where they meet the base, across and up, as the hull's section gives them. */
function bayEdges(s: Shape, flank: Flank) {
  const surf = sideSurface(s, flank);
  const [floor, head] = [surf.at(0, OPENING.low, -SIDE_DEEP), surf.at(0, OPENING.high, -SIDE_DEEP)];
  return { floor: floor[1], floorOut: floor[0], head: head[1], headOut: head[0] };
}
/** A bar between two corners, its six faces. */
function bar(mesh: Mesh, [x0, x1]: P2, [y0, y1]: P2, [z0, z1]: P2, col: V3) {
  const q = (a: V3, b: V3, c: V3, d: V3, n: V3) => mesh.flat([a, b, c, d], n, col, MAT.belly);
  q([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [0, -1, 0]);
  q([x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], [0, 1, 0]);
  q([x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [0, 0, -1]);
  q([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0, 0, 1]);
  q([x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [-1, 0, 0]);
  q([x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [1, 0, 0]);
}
/** One of the arm's stages (0 the fixed one, 1 the middle, 2 the last), shut; the last reaches the panel's inner face, its ribs on it, its foot up the panel. */
function stage(mesh: Mesh, edges: ReturnType<typeof bayEdges>, k: 0 | 1 | 2, inner?: (y: number) => number) {
  const [t0, t1] = ARM.thick;
  const from = edges.floor + [0, t0, t0 + t1][k]!;
  const top = from + ARM.thick[k]!;
  const zs: P2 = [ARM_MIDDLE - ARM.wide[k]! / 2, ARM_MIDDLE + ARM.wide[k]! / 2];
  const col = mul(STEEL, 1.15 - 0.15 * k);
  const reach = k === 2 && inner ? inner((from + top) / 2) + 0.003 : edges.floorOut - 0.01;
  bar(mesh, [OPENING.back + 0.005 * (k + 1), reach], [from, top], zs, col);
  if (k !== 2 || !inner) return;
  for (const z of [zs[0] + 0.03, zs[1] - 0.03 - ARM.rib.wide]) bar(mesh, [OPENING.back + 0.03, reach - 0.03], [top, top + ARM.rib.high], [z, z + ARM.rib.wide], mul(col, 1.1));
  bar(mesh, [inner(from) - 0.035, inner(top + ARM.foot) + 0.003], [from, top + ARM.foot], zs, mul(col, 0.95));
}

/** How far out the panel's inner face is so high up, as the hull's section curves. */
const innerOf = (surf: Surface, flank: Flank) => (y: number) => {
  const at = (r: number): P2 => {
    const p = surf.at(0, r, -THICK);
    return [p[0], p[1]];
  };
  for (let k = 1; k < flank.length; k++) {
    const [a, b] = [at(flank[k - 1]!.s), at(flank[k]!.s)];
    if ((a[1] - y) * (b[1] - y) <= 0 && a[1] !== b[1]) return a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]);
  }
  return at(PANEL.top)[0];
};

/** The panel, shut: its skin, its edge rubbed, its walls, its inner side; on it the part of the face that lies aft of its front edge. */
function panel(mesh: Mesh, surf: Surface, face: readonly P2[]) {
  mesh.laid(surf, WEAPON_PANEL, 0, HULL, MAT.hull);
  mesh.worn(surf, WEAPON_PANEL, 0, HULL);
  mesh.wall(surf, WEAPON_PANEL, -THICK, 0, mul(HULL, 0.92), MAT.hull);
  mesh.laid(surf, WEAPON_PANEL, -THICK, mul(HULL, 0.45), MAT.hull, true);
  if (face.length > 2) standing(mesh, surf, tilted(surf, () => STAND), face, HULL);
}

/** Its drones, shut, each turned out of its outline round a line along the ship, its nose forward; the bracket that holds it to the panel's inner face. */
function drones(mesh: Mesh, surf: Surface) {
  // (Nine centimetres thick: nothing from as far as the coarsest level of detail serves.)
  if (detail() === 3) return;
  const middle = (RACK.aft + RACK.fore) / 2;
  const { long, r, shape, sides } = DRONES;
  for (const place of DRONES.at) {
    const { at: [x, y], out } = droneAt(surf, place);
    const ring = (j: number): P2 => [Math.cos((2 * Math.PI * j) / sides), Math.sin((2 * Math.PI * j) / sides)];
    const at = ([t, k]: P2, j: number): Corner => {
      const [c, s] = ring(j);
      const i = Math.max(1, Math.min(shape.length - 1, shape.findIndex((q) => q[0] >= t) || 1));
      const slope = ((shape[i]![1] - shape[i - 1]![1]) * r) / ((shape[i]![0] - shape[i - 1]![0]) * long);
      return { p: [x + c * k * r, y + s * k * r, middle - long / 2 + t * long], n: unit([c, s, -slope]) };
    };
    for (let i = 1; i < shape.length; i++)
      for (let j = 0; j < sides; j++) {
        const [a, b] = [shape[i - 1]!, shape[i]!];
        const quad = [at(a, j), at(a, j + 1), at(b, j + 1), at(b, j)].filter((q, n, all) => n === 0 || Math.hypot(...sub(q.p, all[n - 1]!.p)) > 1e-9);
        const out = quad.reduce<V3>((m, q) => add(m, q.n), [0, 0, 0]);
        mesh.poly(quad[0]!.p.every((v, n) => Math.abs(v - quad.at(-1)!.p[n]!) < 1e-9) ? quad.slice(0, -1) : quad, GOLD, MAT.belly, { facing: out });
      }
    // (Its bracket, square to the panel, from inside the drone to just inside the panel.)
    const [a, b]: [P2, P2] = [[x + out[0] * r * 0.6, y + out[1] * r * 0.6], [x + out[0] * (place[1] + 0.004), y + out[1] * (place[1] + 0.004)]];
    const t: P2 = [(-out[1] * BRACKET.thick) / 2, (out[0] * BRACKET.thick) / 2];
    const [z0, z1] = [middle - BRACKET.wide / 2, middle + BRACKET.wide / 2];
    const c = (p: P2, k: 1 | -1, z: number): V3 => [p[0] + k * t[0], p[1] + k * t[1], z];
    const q = (corners: V3[], n: V3) => mesh.flat(corners, n, STEEL, MAT.belly);
    q([c(a, 1, z0), c(b, 1, z0), c(b, 1, z1), c(a, 1, z1)], [-out[1], out[0], 0]);
    q([c(a, -1, z0), c(b, -1, z0), c(b, -1, z1), c(a, -1, z1)], [out[1], -out[0], 0]);
    q([c(a, 1, z0), c(b, 1, z0), c(b, -1, z0), c(a, -1, z0)], [0, 0, -1]);
    q([c(a, 1, z1), c(b, 1, z1), c(b, -1, z1), c(a, -1, z1)], [0, 0, 1]);
    q([c(a, 1, z0), c(a, -1, z0), c(a, -1, z1), c(a, 1, z1)], [-out[0], -out[1], 0]);
    q([c(b, 1, z0), c(b, -1, z0), c(b, -1, z1), c(b, 1, z1)], [out[0], out[1], 0]);
  }
}

/** Its weapon bays' moving parts, shut; `face`: the part of the face by the nose that lies aft of the panel's front edge, which goes out with it. */
export function weapons(s: Shape, flank: Flank, face: readonly P2[]): WeaponPart[] {
  const surf = sideSurface(s, flank);
  const edges = bayEdges(s, flank);
  const inner = innerOf(surf, flank);
  return ([1, -1] as const).flatMap((side) =>
    WEAPON_PARTS.map((part): WeaponPart => {
      const whole = new Mesh();
      const to = side > 0 ? whole : mirrored(whole);
      if (part === 'outer') {
        panel(to, surf, face);
        drones(to, surf);
        stage(to, edges, 2, inner);
      } else stage(to, edges, 1);
      return { part, side, data: new Float32Array(whole.out) };
    }),
  );
}

/** The way out of a wall straight across the hull, from one place up it to another, facing fore (1) or aft (-1). */
function aftWay(a: V3, b: V3, fore: 1 | -1): V3 {
  const n = unit(cross([1, 0, 0], sub(b, a)));
  return n[2] * fore > 0 ? n : mul(n, -1);
}
/** The bay, and what in it stays: straight in from its edge to its back, dark, the less lit the further in; the arm's fixed stage. */
export function weaponBay(mesh: Mesh, s: Shape, flank: Flank) {
  const surf = sideSurface(s, flank);
  const DARK: V3 = mul(COLOURS[MAT.belly]!, 0.75);
  const at = (u: number, r: number, back: boolean): V3 => {
    const p = surf.at(u, r, -SIDE_DEEP);
    return back ? [OPENING.back, p[1], p[2]] : p;
  };
  const face = (line: readonly (readonly [number, number, boolean])[], n: V3) =>
    mesh.poly(line.map(([u, r, back]): Corner => ({ p: at(u, r, back), n, lit: back ? 0.22 : 0.8 })), DARK, MAT.belly, { facing: n });
  const strips = flank.slice(1).flatMap((b, k) => {
    const open = weaponOpenAt(flank[k]!.s, b.s);
    return open ? [{ lo: flank[k]!.s, hi: b.s, ...open }] : [];
  });
  strips.forEach(({ lo, hi, aft, fore }, k) => {
    face([[aft[0], lo, false], [aft[1], hi, false], [aft[1], hi, true], [aft[0], lo, true]], aftWay(at(aft[0], lo, true), at(aft[1], hi, true), 1));
    face([[fore[0], lo, false], [fore[1], hi, false], [fore[1], hi, true], [fore[0], lo, true]], aftWay(at(fore[0], lo, true), at(fore[1], hi, true), -1));
    if (k === 0) face([[aft[0], lo, false], [fore[0], lo, false], [fore[0], lo, true], [aft[0], lo, true]], [0, 1, 0]);
    if (k === strips.length - 1) face([[aft[1], hi, false], [fore[1], hi, false], [fore[1], hi, true], [aft[1], hi, true]], [0, -1, 0]);
  });
  // (Its back, in one: up its aft edge and down its fore one, along the ship and up.)
  const outline = [...strips.flatMap(({ lo, hi, aft }) => [at(aft[0], lo, true), at(aft[1], hi, true)]), ...[...strips].reverse().flatMap(({ lo, hi, fore }) => [at(fore[1], hi, true), at(fore[0], lo, true)])]
    .map((p): P2 => [p[2], p[1]])
    .filter((p, i, all) => Math.hypot(p[0] - all[(i + all.length - 1) % all.length]![0], p[1] - all[(i + all.length - 1) % all.length]![1]) > 1e-6);
  for (const tri of triangles(outline)) mesh.poly(tri.map((i): Corner => ({ p: [OPENING.back, outline[i]![1], outline[i]![0]], n: [1, 0, 0], lit: 0.22 })), DARK, MAT.belly, { facing: [1, 0, 0] });
  const edges = bayEdges(s, flank);
  stage(mesh, edges, 0);
}
