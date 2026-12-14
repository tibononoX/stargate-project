// The puddle jumper's cockpit (cabin.ts), after the show's films of the set's inside and the owner's video of it (2026-12-12): the room's bays (room.ts) from
// the bulkhead to the window; under that the dashboard (dash.ts), two seats before it and two behind (seat.ts), behind those a cabinet set across either
// corner, a desk before it under a hood of light. By the seats in front what the video shows on both walls: three lit panels in frames of their own shapes, a
// green one between two white, over them a gauge's housing, slanting slots; further aft a raised band, its foot a zigzag, as far as the bulkhead
// (bulkhead.ts). Each place of it put in space through the cameras that filmed it, the wall's fittings from both its sides at once; along it all is a fifth
// closer together than in the set, as our hull leaves it. Heights over its floor, m. Pure.
import { detail } from './detail.ts';
import { DASH, dash } from './dash.ts';
import { COLOURS, MAT, Mesh, add, cross, mul, sub, unit } from './mesh.ts';
import { inset, type P2, type Surface, type V3 } from './relief.ts';
import { Inside, TRAY, WALL, bay, ceiling, hung, outlined, panel, sloped, tubesOf, wallOf, type Bay, type Half, type Side, type Tube } from './room.ts';
import { seat } from './seat.ts';
import { holes } from './sheet.ts';

const IN = COLOURS[MAT.cabin]!;
const DARK: V3 = [0.04, 0.038, 0.034];
const WHITE: V3 = [0.9, 0.86, 0.73];
const GREEN: V3 = [0.46, 0.84, 0.82];
const AMBER: V3 = [0.6, 0.24, 0.12];
const CRYSTAL: V3 = [0.8, 0.9, 0.98];

/** Its length, from the bulkhead's face to inside the window's foot (m); its posts, forward of that face, its shells so long. */
export const LONG = 3.19;
const POSTS = [0.547, 1.237, 1.953] as const;
const SHELL = 0.345;
const STRUT: P2 = [1.12, 1.33];
/** Two small lamps hung at its tray by the bulkhead: so far out, forward of the bulkhead, their glass so high. */
export const HUNG = { x: 0.318, d: POSTS[0] - 0.15, high: 1.947 };
/**
 * Its seats: the foot of each one's back, across and forward of the bulkhead. Those behind 12 cm further back than the set's (the owner, 2026-12-14: "Move
 * the two cockpit back seats a bit further back for leg room"), as far as the desk aft of each lets their backs go, 4 cm short of its edge.
 */
export const SEATS: readonly { x: number; d: number }[] = [-1, 1].flatMap((side) => [{ x: side * 0.56, d: 1.7 }, { x: side * 0.57, d: 1.0 }]);

/** A lit panel on the wall, forward of the first post's fore face and up: its frame, its opening, its colour; where in that the cut sheet's tile is; how far its frame's sides slope out. */
type Lit = { frame: readonly P2[]; opening: readonly P2[]; light: V3; tile: P2; skirt: number };
const LIT: readonly Lit[] = [
  {
    frame: [[-0.676, 1.453], [-0.436, 1.449], [-0.391, 1.3755], [-0.547, 1.206], [-0.676, 1.202]],
    opening: [[-0.648, 1.43], [-0.446, 1.43], [-0.405, 1.3755], [-0.535, 1.226], [-0.648, 1.225]],
    light: WHITE, tile: [-0.441, 1.379], skirt: 0.012,
  },
  {
    frame: [[-0.342, 1.373], [-0.161, 1.37], [-0.091, 1.273], [-0.103, 1.242], [-0.204, 1.187], [-0.213, 1.2235], [-0.348, 1.2255], [-0.42, 1.278]],
    opening: [[-0.327, 1.356], [-0.168, 1.354], [-0.109, 1.274], [-0.118, 1.249], [-0.194, 1.241], [-0.342, 1.242], [-0.397, 1.279]],
    light: GREEN, tile: [-0.169, 1.303], skirt: 0.04,
  },
  {
    frame: [[0.158, 1.399], [0.37, 1.399], [0.41, 1.3], [0.37, 1.204], [0.042, 1.204], [0.047, 1.3175], [0.09, 1.319]],
    opening: [[0.167, 1.381], [0.36, 1.381], [0.394, 1.3], [0.36, 1.222], [0.062, 1.222], [0.065, 1.301], [0.09, 1.306]],
    light: mul(WHITE, 1.12), tile: [0.286, 1.341], skirt: 0.012,
  },
];
const rect = (a0: number, a1: number, b0: number, b1: number): P2[] => [[a0, b0], [a1, b0], [a1, b1], [a0, b1]];

/** An upright plane by a wall, so far out: along it from a place, up; what stands off it goes inboard. */
function board(s: Side, out: number, from: number): Surface {
  const n = (a: number): V3 => unit([-s.side, 0, s.wider(from + a + 0.01) - s.wider(from + a)].map((v, i) => (i === 2 ? v / 0.01 : v)) as V3);
  return { at: (a, h, o) => [s.side * (out + s.wider(from + a) - o), s.floor + h, from + a], out: n, bends: [] };
}
/**
 * The raised band under a lamp, from one place along a wall to another: a strip down at its aft end, up, down to a point in its middle, up, down; a plate in
 * the corner over its aft end. By the bulkhead (`last`) it comes down once and runs on low, its end leaning as that does.
 */
export function zigzag(mesh: Mesh, s: Side, z0: number, z1: number, last = false) {
  const on = (p: readonly P2[]) => p.map(([t, h]): P2 => [z0 + (z1 - z0) * t, h]);
  const start: P2[] = [[0.062, 1.335], [0.07, 1.327], [0.197, 1.327], [0.328, 1.441], [0.414, 1.441]];
  const rest: P2[] = last ? [[0.545, 1.327], [0.72, 1.327], [0.69, 1.39], [0.6, 1.39], [0.48, 1.494]] : [[0.537, 1.348], [0.647, 1.441], [0.715, 1.441], [0.845, 1.328], [0.9, 1.328], [0.935, 1.374], [0.806, 1.494]];
  const band = on([...start, ...rest, [0.256, 1.494]]);
  const plate = on([[0.066, 1.415], [0.165, 1.495], [0.063, 1.495]]);
  for (const p of [band, plate]) {
    mesh.slab(wallOf(s), p, 0.001, 0.013, mul(IN, 1.02), MAT.cabin);
    outlined(mesh, wallOf(s), p, 0.001, 0.013);
  }
}

/** The cockpit: `from` where the bulkhead's face is at its doorway's head, `fore` the inside of the ship's, `aft` the bulkhead's; gives what it is made by, for the bulkhead's face. */
export function cockpit(to: Mesh, floor: number, from: number, inside: { fore: Half; aft: Half }): Inside {
  const z = (d: number) => from + d;
  const [aft, mid, first] = POSTS.map(z) as [number, number, number];
  const sides = ([1, -1] as const).map((side): Side => ({ side, floor, wider: (at) => Math.max(0, at - first) * 0.15 }));
  // (The aft one as far as the bulkhead, which leans and cuts it.)
  const bays: Bay[] = [{ post: aft, shell: SHELL, to: from - 0.2, strut: STRUT }, { post: mid, shell: SHELL, to: aft }, { post: first, shell: SHELL, to: mid, strut: STRUT }, { post: first + 0.716, shell: 0.33, to: first, wall: z(4.4) }];
  // (Besides the lamps, what the white panels light, and the desks before the seats.)
  const lit = (s: Side): Tube[] => [
    ...LIT.filter((l) => l.light !== GREEN).map(({ opening }): Tube => {
      const [a, b] = [Math.min, Math.max].map((f) => f(...opening.map((p) => p[0]))) as [number, number];
      return { a: board(s, 0.9, first).at(a + 0.04, 1.32, 0), b: board(s, 0.9, first).at(b - 0.06, 1.32, 0), power: 0.011, soft: 0.02 };
    }),
    { a: [s.side * 0.3, floor + 0.9, z(DASH.aft) - 0.13], b: [s.side * 0.95, floor + 0.9, z(DASH.aft) - 0.13], power: 0.075, soft: 0.05, up: true, pale: true },
  ];
  const mesh = new Inside(to, [inside.fore, inside.aft], sides.flatMap((s) => [...bays.flatMap((b) => tubesOf(s, b)), ...lit(s)]));
  for (const s of sides) for (const b of bays) bay(mesh, s, b);
  ceiling(mesh, floor, from - 0.2, first, bays.slice(0, 2));
  for (const side of [1, -1]) hung(mesh, [side * HUNG.x, floor + HUNG.high, z(HUNG.d)], TRAY.high - HUNG.high);

  for (const s of sides) fittings(mesh, s, first);
  // (Only through the windshield from as far as the coarser levels of detail serve: the lit panels are kept, but for them what stands in it is left out.)
  if (detail() >= 2) return mesh;
  for (const s of sides) {
    for (const [z0, z1] of [[aft, mid - 0.048], [aft - 0.69, aft - 0.048]] as const) zigzag(mesh, s, z0, z1);
    desk(mesh, s, from);
  }
  for (const { x, d } of SEATS) seat(mesh, floor, x, z(d));
  dash(mesh, floor, from);
  return mesh;
}

/** A wall's fittings by the seats in front, about its first post: a plate the lit panels stand on, over the green one a gauge's housing on plates in steps, a dark shelf between; fore of the post slanting slots over the last panel. */
function fittings(mesh: Mesh, s: Side, first: number) {
  // (All off the wall's own plane: how far off it what is so far out from the middle stands.)
  const wall = board(s, WALL[0]![0], first);
  const off = (out: number) => WALL[0]![0] - out;
  const plate: P2[] = [[-0.7, 1.215], [-0.5, 1.215], [-0.395, 1.33], [-0.35, 1.215], [-0.12, 1.215], [-0.08, 1.29], [-0.09, 1.4], [-0.15, 1.47], [-0.7, 1.47]];
  mesh.slab(wall, plate, 0, off(1.022), mul(IN, 1), MAT.cabin);
  outlined(mesh, wall, plate, 0, off(1.022), (i) => i === 7);
  mesh.slab(wall, [[-0.3985, 1.378], [-0.3955, 1.378], [-0.369, 1.466], [-0.372, 1.466]], off(1.022), off(1.0212), mul(IN, 0.45), MAT.cabin);
  for (const { frame, opening, light, tile, skirt } of LIT) {
    // (A little smaller a sheet's tile on one side than where it is on the other: the same on both, seen from inside.)
    const base = frame[0]![0] > 0 ? 0 : off(1.022);
    const surf = { ...wall, at: (a: number, b: number, o: number) => wall.at(a, b, base + o) };
    panel(mesh, surf, frame, opening, off(0.985) - base, skirt, light, tile);
  }
  // The housing: two plates in steps behind it, its face with a window in it, its fore side sloping back, a shelf in the dark under it.
  mesh.slab(wall, [[-0.33, 1.375], [-0.086, 1.375], [-0.1535, 1.472], [-0.173, 1.473], [-0.184, 1.486], [-0.33, 1.486]], off(1.022), off(1.014), mul(IN, 1.06), MAT.cabin);
  mesh.slab(wall, [[-0.33, 1.385], [-0.112, 1.385], [-0.162, 1.46], [-0.18, 1.4615], [-0.191, 1.4745], [-0.33, 1.4745]], off(1.014), off(1.006), mul(IN, 1.1), MAT.cabin);
  const [front, root]: [P2[], P2[]] = [[[-0.343, 1.412], [-0.176, 1.411], [-0.213, 1.477], [-0.279, 1.476]], [[-0.36, 1.41], [-0.145, 1.409], [-0.186, 1.48], [-0.29, 1.479]]];
  sloped(mesh, wall, root, front, off(1.006), off(0.978), mul(IN, 1.15));
  mesh.laid(wall, front, off(0.978), mul(IN, 1.02), MAT.cabin);
  mesh.laid(wall, [[-0.303, 1.43], [-0.207, 1.43], [-0.22, 1.459], [-0.277, 1.459]], off(0.978) + 0.0012, DARK, MAT.gap);
  for (const a of [-0.287, -0.262, -0.238]) mesh.laid(wall, [[a, 1.4325], [a + 0.016, 1.4325], [a + 0.022, 1.4475], [a + 0.026, 1.4565], [a + 0.013, 1.4565], [a + 0.007, 1.4475]], off(0.978) + 0.0022, [0.36, 0.35, 0.39], MAT.cabin);
  mesh.slab(wall, [[-0.35, 1.377], [-0.147, 1.377], [-0.15, 1.4095], [-0.35, 1.4095]], off(1.014), off(1.0), mul(IN, 0.4), MAT.cabin);
  // Fore of the post: two dark slots up and fore, the strip between them, the plate they are cut in.
  const over: P2[] = [[0.004, 1.41], [0.4, 1.41], [0.3, 1.552], [0.004, 1.552]];
  mesh.slab(wall, over, 0, 0.012, mul(IN, 1), MAT.cabin);
  for (const [a, h] of [[0.006, 1.418], [0.036, 1.418]] as const) {
    const [up, along] = [1.545 - h, 0.118];
    mesh.laid(wall, [[a, h], [a + 0.016, h], [a + 0.016 + along, h + up], [a + along, h + up]], 0.0132, DARK, MAT.gap);
    mesh.laid(wall, [[a + 0.016, h], [a + 0.0185, h], [a + 0.0185 + along, h + up], [a + 0.016 + along, h + up]], 0.0136, mul(IN, 1.5), MAT.cabin);
  }
}

/** A desk across the corner aft of a seat: a cabinet, its screen facing fore and inboard, a hood of light along its head, under that a field cut like the panels' sheets, its holes raised; before it a top lit amber. */
function desk(mesh: Mesh, s: Side, from: number) {
  const [high, top] = [0.76, 0.99];
  // (Its corners, out from the middle and forward of the bulkhead: its screen's inner and outer ends, its back; its top's edge.)
  const deep = WALL[0]![0] - 0.004;
  const [a, b, c]: [P2, P2, P2] = [[0.737, 0.6], [deep, 0.812], [deep, 0.6]];
  const edge: [P2, P2] = [[0.775, 0.86], [deep, 1.005]];
  const on = ([x, d]: P2, h: number): V3 => [s.side * x, s.floor + h, from + d];
  const level = (h: number): Surface => ({ at: (x, d, o) => [s.side * x, s.floor + h + o, from + d], out: () => [0, 1, 0], bends: [] });
  const along = unit(sub(on(b, 0), on(a, 0)));
  const way = unit(cross(along, [0, 1, 0]));
  const out = way[2] > 0 ? way : mul(way, -1);
  const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const screen: Surface = { at: (u, h, o) => add(add(on(a, h), mul(along, u)), mul(out, o)), out: () => out, bends: [] };
  // The cabinet: its screen, its back, its hollow head.
  mesh.laid(screen, rect(0, long, 0, top), 0, mul(IN, 0.95), MAT.cabin);
  const behind = unit(sub(on(a, 0), on(c, 0)));
  const rear: Surface = { at: (u, h, o) => add(add(on(c, h), mul(behind, u)), [0, 0, -o]), out: () => [0, 0, -1], bends: [] };
  mesh.laid(rear, rect(0, c[0] - a[0], 0, top), 0, mul(IN, 0.7), MAT.cabin);
  const rim = [a, b, c];
  mesh.laid(level(top), rim, 0, mul(IN, 0.3), MAT.cabin);
  const inner = inset(rim, 0.016);
  rim.forEach((p, i) => {
    const j = (i + 1) % 3;
    mesh.slab(level(top), [p, rim[j]!, inner[j]!, inner[i]!], 0, 0.006, mul(IN, 1.1), MAT.cabin);
  });
  // (The hood: a strip of light set back under it, the field under that in a frame.)
  mesh.slab(screen, rect(0, long, top - 0.016, top), 0, 0.022, mul(IN, 0.9), MAT.cabin);
  mesh.laid(screen, [[0.012, top - 0.07], [long - 0.004, top - 0.07], [long - 0.004, top - 0.02], [0.026, top - 0.02]], 0.004, [0.86, 0.83, 0.7], MAT.lamp);
  const field = rect(0.022, long - 0.012, high + 0.028, top - 0.084);
  mesh.slab(screen, inset(field, -0.006), 0, 0.005, mul(IN, 1.05), MAT.cabin);
  mesh.laid(screen, field, 0.0058, mul(IN, 0.8), MAT.cabin);
  for (const hole of holes(inset(field, 0.004), [0.14, high + 0.09])) mesh.slab(screen, hole, 0.0058, 0.0078, mul(IN, 0.9), MAT.cabin);
  // Its top, lit amber, things of crystal on it; the box under it.
  const flat: P2[] = [a, edge[0], edge[1], b];
  mesh.slab(level(0), flat, high - 0.045, high, mul(IN, 1.05), MAT.cabin);
  mesh.laid(level(high - 0.045), flat, 0, mul(IN, 0.5), MAT.cabin, true);
  mesh.laid(level(high), inset(flat, 0.016), 0.002, AMBER, MAT.lamp);
  for (const [x, d, w, l] of [[0.86, 0.76, 0.03, 0.09], [0.94, 0.83, 0.07, 0.05], [0.82, 0.8, 0.02, 0.03]] as const) mesh.slab(level(high), rect(x, x + w, d, d + l), 0.002, 0.018, CRYSTAL, MAT.lamp);
  mesh.slab(level(0), [a, [0.79, 0.74], [deep, 0.9], b], 0, high - 0.045, mul(IN, 0.55), MAT.cabin);
}
