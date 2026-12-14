// The puddle jumper's inside, what its cockpit and its aft cabin share (cockpit.ts, cabin.ts): one bay after another, each a post, every other one with a
// strut that leaves it under its head and steps in twice as it goes down; aft of it a lamp behind a sheet full of holes under a shell of the vault, then a
// groove up the vault, lit from its foot, over a dark recess; overhead a tray at each shell, two pairs of bars of light in it, the ceiling black between
// them. After the show's films of the set's inside: its places put in space through the cameras that filmed them, both its sides at once, in the set's own
// size, which is the aft cabin's as the clip in the forest shows it. Heights over its floor, m. Pure.
import { COLOURS, MAT, Mesh, add, dot, mul, sub, unit, withHole, type Corner } from './mesh.ts';
import { area2, inset, type P2, type Surface, type V3 } from './relief.ts';
import { sheet } from './sheet.ts';

/** A line up one of its sides: how far out from its middle, how high over its floor. */
export type Line = readonly P2[];
/** Its wall; a post's inner face; its vault, a shell's inner side, up to where the trays hang. */
export const WALL: Line = [[1.075, 0], [1.075, 1.55]];
const POST: Line = [[1.0, 0], [1.0, 1.56]];
/** A strut that steps in twice as it goes down, its steps' feet so high: its post's inner face and its own; then between the two, up its back from the floor, down the post. */
const strutOf = ([low, high]: P2): { inner: Line; gap: Line } => ({
  inner: [[0.9, 0], [0.9, low], [0.95, low + 0.05], [0.95, high], [1.0, high + 0.05], [1.0, 1.56]],
  gap: [[0.945, 0], [0.945, low - 0.02], [0.995, low + 0.03], [0.995, high - 0.02], [1.043, high + 0.028], [1.043, 0]],
});
export const VAULT: Line = [[1.0, 1.56], [0.996, 1.632], [0.974, 1.703], [0.939, 1.78], [0.89, 1.861], [0.833, 1.931], [0.776, 1.977], [0.707, 2.022], [0.65, 2.041]];
/** How far behind its shells its grooves are; the same line so far out. */
const DEEP = 0.062;
export const GROOVE: Line = VAULT.map((p, i) => {
  const [a, b] = [VAULT[Math.max(0, i - 1)]!, VAULT[Math.min(VAULT.length - 1, i + 1)]!];
  const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
  return [p[0] + (DEEP * (b[1] - a[1])) / l, p[1] - (DEEP * (b[0] - a[0])) / l];
});
/** How wide along it a post is; a lamp, from so high to so high, its face out to so far from the middle; the recess's foot and head, how deep it is. */
const WIDE = 0.048;
const LAMP = { low: 1.5, high: 1.561, face: 0.997 };
export const RECESS = { low: 1.55, high: 1.625, deep: 0.04 };
/** Its trays: how high, half as wide, and the black over them. */
export const TRAY = { high: 1.99, half: 0.575, over: GROOVE[GROOVE.length - 1]![1] };
/**
 * A bay along it: its post's fore face (with a strut, if so, its two steps' feet so high), how far aft of that its shell (and its lamp) goes, how far aft its
 * groove; or, where the window or the bulkhead cuts it short, its groove alone and its wall, that so far fore; where its wall is open at its foot, from where to
 * where along the ship and up to how high in the hull (behind a bench, where a pod's piston goes through: pods.ts `WELL`).
 */
export type Bay = { post: number; shell: number; to: number; strut?: P2; wall?: number; open?: { z: readonly [number, number]; up: number } };

const IN = COLOURS[MAT.cabin]!;
const STEEL: V3 = [0.36, 0.365, 0.345];
const BLACK: V3 = [0.03, 0.03, 0.03];
/** The lamps behind their sheets; the bars overhead. */
export const WARM: V3 = [1, 0.84, 0.62];
const BAR: V3 = [0.86, 0.78, 0.66];

/** The near side of a plane: where `n` . p is at most `d`. */
export type Half = { n: V3; d: number };
/**
 * A lamp near the walls, from one end to the other: how strong, how near it is brightest (m²); one hidden at a groove's foot, or a lit desk, lights only what
 * is over it; the desks' light is a pale blue, all others' warm. `roof`: kept with the lamps overhead, apart from the side lamps (the aft cabin's grooves:
 * glShip.ts, its second channel, where the cockpit has its desks').
 */
export type Tube = { a: V3; b: V3; power: number; soft: number; up?: boolean; pale?: boolean; roof?: boolean };
const LIT = new Set<number>([MAT.cabin, MAT.seat, MAT.floor]);
/** What is in it, made on into the ship's mesh: only as much of each polygon as is inside, each corner with how much of the light of the lamps near by reaches it. */
export class Inside extends Mesh {
  override readonly ownLight = true;
  private readonly to: Mesh;
  private readonly within: readonly Half[];
  readonly tubes: readonly Tube[];
  constructor(to: Mesh, within: readonly Half[], tubes: readonly Tube[]) {
    super();
    [this.to, this.within, this.tubes] = [to, within, tubes];
  }
  /** How much of their light reaches a place facing `n`: the warm, the pale (or kept with the lamps overhead, `roof`). */
  near(p: V3, n: V3): P2 {
    const light: [number, number] = [0, 0];
    for (const { a, b, power, soft, up, pale, roof } of this.tubes) {
      if (up && p[1] < a[1] - 0.004) continue;
      const along = sub(b, a);
      const t = Math.min(1, Math.max(0, dot(sub(p, a), along) / dot(along, along)));
      const way = sub(add(a, mul(along, t)), p);
      const far = dot(way, way);
      const faces = Math.max(0, dot(n, way) / (Math.sqrt(far) || 1));
      light[pale || roof ? 1 : 0] += (power * (up ? faces : 0.3 + 0.7 * faces)) / (far + soft);
    }
    return [Math.min(light[0], 2.4), Math.min(light[1], 2.4)];
  }
  override poly(c: readonly Corner[], col: V3, mat: number, how: { facing?: V3; size?: P2; edges?: number } = {}) {
    const facing = how.facing ?? c.reduce<V3>((s, q) => add(s, q.n), [0, 0, 0]);
    let piece = [...c];
    for (const { n, d } of this.within) {
      const off = piece.map((q) => d - dot(n, q.p));
      if (off.every((v) => v >= 0)) continue;
      piece = piece.flatMap((q, i) => {
        const j = (i + 1) % piece.length;
        const [e, f, r] = [off[i]!, off[j]!, piece[j]!];
        const kept = e >= 0 ? [q] : [];
        if (e < 0 === f < 0) return kept;
        const t = e / (e - f);
        const mix = (x: V3, y: V3) => add(mul(x, 1 - t), mul(y, t));
        return [...kept, { p: mix(q.p, r.p), n: unit(mix(q.n, r.n)), l: q.l && r.l ? ([0, 1].map((k) => q.l![k]! * (1 - t) + r.l![k]! * t) as P2) : q.l, lit: q.lit === undefined || r.lit === undefined ? q.lit : q.lit * (1 - t) + r.lit * t }];
      });
      if (piece.length < 3) return;
    }
    this.to.poly(LIT.has(mat) ? piece.map((q) => ({ ...q, l: this.near(q.p, q.n) })) : piece, col, mat, { ...how, facing });
  }
}

/** One side of it: where what is so far out and so high is, so far along (`floor`: how high its floor is; `wider`: how much wider it gets along the way). */
export type Side = { side: 1 | -1; floor: number; wider: (z: number) => number };
const at = ({ side, floor, wider }: Side, [x, h]: P2, z: number): V3 => [side * (x + wider(z)), floor + h, z];
/** How far out a line is so high up. */
export function outAt(line: Line, h: number): number {
  for (let i = 1; i < line.length; i++) {
    const [a, b] = [line[i - 1]!, line[i]!];
    if (h <= b[1]) return a[0] + ((b[0] - a[0]) * Math.max(0, h - a[1])) / (b[1] - a[1] || 1);
  }
  return line[line.length - 1]![0];
}
/**
 * A line drawn out along it, from one place to another, its left as one goes up it towards the middle (or the other way), in pieces no longer than `every` for
 * its lamps' light; smooth if it is a curve.
 */
export function run(mesh: Mesh, s: Side, line: Line, z0: number, z1: number, col: V3, mat: number, { smooth = false, every = 0.14, back = false } = {}) {
  const ways = line.slice(1).map((b, i) => mul(unit([-s.side * (b[1] - line[i]![1]), b[0] - line[i]![0], 0]), back ? -1 : 1));
  const corner = (i: number) => (smooth ? unit(add(ways[Math.max(0, i - 1)]!, ways[Math.min(ways.length - 1, i)]!)) : undefined);
  const nz = Math.max(1, Math.ceil((z1 - z0) / every - 1e-6));
  for (let i = 0; i + 1 < line.length; i++) {
    const [a, b] = [line[i]!, line[i + 1]!];
    const nh = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / every - 1e-6));
    const [na, nb] = [corner(i) ?? ways[i]!, corner(i + 1) ?? ways[i]!];
    const on = (h: number, z: number): Corner => {
      const t = h / nh;
      return { p: at(s, [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], z0 + ((z1 - z0) * z) / nz), n: unit(add(mul(na, 1 - t), mul(nb, t))) };
    };
    for (let h = 0; h < nh; h++) for (let z = 0; z < nz; z++) mesh.poly([on(h, z), on(h + 1, z), on(h + 1, z + 1), on(h, z + 1)], col, mat, { facing: ways[i]! });
  }
}
/** A flat shape across it (out, up), facing fore or aft. */
export function slice(mesh: Mesh, s: Side, shape: Line, z: number, way: 1 | -1, col: V3, mat: number) {
  mesh.laid({ at: (x, h) => at(s, [x, h], z), out: () => [0, 0, 1], bends: [] }, shape, 0, col, mat, way < 0);
}
/** Its wall as a surface: along it (z), up from its floor (m), into it. */
export function wallOf(s: Side): Surface {
  return {
    at: (z, h, o) => [s.side * (outAt(WALL, h) + s.wider(z) - o), s.floor + h, z],
    out: (_z, h) => unit([-s.side, (outAt(WALL, h + 0.01) - outAt(WALL, h - 0.01)) / 0.02, 0]),
    bends: WALL.map(([, h]) => h),
  };
}

/** The tubes one bay lights itself with, for `Inside`: its lamp, the light hidden at its groove's foot. */
export const tubesOf = (s: Side, { post, shell, to, wall }: Bay): Tube[] => [
  ...(wall === undefined ? [{ a: at(s, [0.985, 1.528], post - WIDE), b: at(s, [0.985, 1.528], post - shell), power: 0.062, soft: 0.04 }] : []),
  { a: at(s, [0.985, 1.64], post - shell - 0.03), b: at(s, [0.985, 1.64], post - shell - 0.36 * (post - shell - to)), power: 0.034, soft: 0.022, up: true },
];

/** One side of a bay. */
export function bay(mesh: Mesh, s: Side, { post, shell, to, strut, wall, open }: Bay) {
  const aft = post - shell;
  if (wall === undefined) shellOf(mesh, s, post, shell, strut, open);
  // Its groove up the vault; the recess under that, black, a ledge at its foot; its wall.
  const foot: P2 = [outAt(GROOVE, RECESS.high), RECESS.high];
  run(mesh, s, [foot, ...GROOVE.filter((p) => p[1] > RECESS.high)], to, aft, mul(IN, 1.02), MAT.cabin, { smooth: true, every: 0.07 });
  const back = WALL[WALL.length - 1]![0] + RECESS.deep;
  run(mesh, s, [WALL[WALL.length - 1]!, [back, RECESS.low]], to, aft, mul(IN, 0.5), MAT.cabin);
  run(mesh, s, [[back, RECESS.low], [back, RECESS.high]], to, aft, BLACK, MAT.gap);
  run(mesh, s, [[back, RECESS.high], foot], to, aft, BLACK, MAT.gap);
  // (Its ends clear of the posts' and the shells' own faces there.)
  for (const [z, way] of [[to + 0.001, 1], [aft - 0.001, -1]] as const) slice(mesh, s, [[foot[0] - 0.004, RECESS.low], [back, RECESS.low], [back, RECESS.high], [foot[0] - 0.004, RECESS.high]], z, way, BLACK, MAT.gap);
  const end = wall ?? post - WIDE;
  if (!open || open.z[0] >= end || open.z[1] <= to) run(mesh, s, WALL, to, end, mul(IN, 0.98), MAT.cabin);
  else {
    // (Over the opening all along; beside it, down to the floor.)
    const [foot, head] = [WALL[0]!, WALL[WALL.length - 1]!];
    const top: P2 = [outAt(WALL, open.up - s.floor), open.up - s.floor];
    run(mesh, s, [top, head], to, end, mul(IN, 0.98), MAT.cabin);
    if (open.z[0] > to) run(mesh, s, [foot, top], to, open.z[0], mul(IN, 0.98), MAT.cabin);
    if (open.z[1] < end) run(mesh, s, [foot, top], open.z[1], end, mul(IN, 0.98), MAT.cabin);
  }
}
/** Its post, the shell of the vault over it, its lamp under that. */
function shellOf(mesh: Mesh, s: Side, post: number, shell: number, strut?: P2, open?: Bay['open']) {
  const aft = post - shell;
  // Their faces fore and aft, their inner sides; a strut's back, the post behind it. (Their feet cut off where the wall is open behind the bench.)
  const foot = open && open.z[0] < post && open.z[1] > post - WIDE ? open.up - s.floor : 0;
  const raise = (line: Line): Line => line.map(([x, h]): P2 => [x, Math.max(h, foot)]);
  const { inner, gap } = strut ? (({ inner, gap }) => ({ inner: raise(inner), gap: raise(gap) }))(strutOf(strut)) : { inner: raise(POST), gap: undefined };
  const deep = WALL[0]![0] + 0.015;
  for (const [z, way] of [[post, 1], [post - WIDE, -1]] as const) slice(mesh, s, [...inner, [deep, 1.566], [deep, foot], ...(gap ? [...gap].reverse() : [])], z, way, mul(STEEL, way > 0 ? 1 : 0.8), MAT.cabin);
  run(mesh, s, inner, post - WIDE, post, mul(STEEL, 1.15), MAT.cabin);
  if (gap) {
    run(mesh, s, gap.slice(0, 5), post - WIDE, post, mul(STEEL, 0.6), MAT.cabin, { back: true });
    run(mesh, s, [gap[5]!, gap[4]!], post - WIDE, post, mul(STEEL, 0.75), MAT.cabin);
  }
  for (const [z, way] of [[post, 1], [aft, -1]] as const) for (let i = 0; i + 1 < VAULT.length; i++) slice(mesh, s, [VAULT[i]!, VAULT[i + 1]!, GROOVE[i + 1]!, GROOVE[i]!], z, way, mul(STEEL, way > 0 ? 0.95 : 0.7), MAT.cabin);
  run(mesh, s, VAULT, aft, post, mul(IN, 1.08), MAT.cabin, { smooth: true });
  run(mesh, s, [GROOVE[0]!, VAULT[0]!], aft, post, mul(IN, 0.7), MAT.cabin);
  run(mesh, s, [WALL[WALL.length - 1]!, [WALL[0]![0] + 0.003, 1.566]], aft, post, mul(IN, 0.7), MAT.cabin);
  run(mesh, s, [VAULT[VAULT.length - 1]!, GROOVE[GROOVE.length - 1]!], aft, post, mul(IN, 0.6), MAT.cabin);
  // Its lamp: a sheet bent over its front, shut at its ends. (Where it is on that: along it, round it; how long it is.)
  const long = shell - WIDE - 0.004;
  const round: Line = [[WALL[0]![0], LAMP.low - 0.004], [1.05, LAMP.low - 0.003], [1.028, LAMP.low], [1.009, LAMP.low + 0.009], [1.0, LAMP.low + 0.023], [LAMP.face, LAMP.low + 0.04], [LAMP.face, LAMP.high]];
  for (let i = 0, up = 0; i + 1 < round.length; i++) {
    const [p, q] = [round[i]!, round[i + 1]!];
    const tall = Math.hypot(q[0] - p[0], q[1] - p[1]);
    const n = unit([-s.side * (q[1] - p[1]), q[0] - p[0], 0]);
    const on = (c: P2, u: number, l: number): Corner => ({ p: at(s, c, post - WIDE - u), n, l: [u, l] });
    mesh.poly([on(p, 0, up), on(p, long, up), on(q, long, up + tall), on(q, 0, up + tall)], WARM, MAT.grille, { facing: n, size: [long, 1] });
    up += tall;
  }
  for (const [z, way] of [[post - WIDE, 1], [post - WIDE - long, -1]] as const) slice(mesh, s, [...round, [WALL[0]![0], LAMP.high]], z, way, mul(STEEL, 0.8), MAT.cabin);
}

/** The ceiling from one place to another: black, at each bay a tray hung under it, its two pairs of bars of light, pale between them, the aft ones shorter. */
export function ceiling(mesh: Mesh, floor: number, from: number, to: number, bays: readonly Bay[]) {
  const level = (high: number): Surface => ({ at: (x, z, o) => [x, floor + high - o, z], out: () => [0, -1, 0], bends: [] });
  const rect = (x0: number, x1: number, z0: number, z1: number): P2[] => [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
  const { high, half, over } = TRAY;
  const [edge, top] = [VAULT[VAULT.length - 1]!, GROOVE[GROOVE.length - 1]!];
  mesh.laid(level(over), rect(-top[0] - 0.03, top[0] + 0.03, from, to), 0, mul(IN, 0.16), MAT.cabin);
  for (const { post, shell } of bays) {
    const aft = post - shell - 0.015;
    mesh.shaded(level(high), rect(-half, half, aft, post), 0, mul(IN, 0.46), MAT.cabin, () => 1, 0.16);
    for (const side of [1, -1] as const) {
      const s: Side = { side, floor, wider: () => 0 };
      run(mesh, s, [edge, [half, high]], aft, post, mul(IN, 0.7), MAT.cabin);
    }
    const end: P2[] = [[-edge[0], edge[1]], [-half, high], [half, high], [edge[0], edge[1]], [top[0], over], [-top[0], over]];
    for (const [z, way] of [[post, 1], [aft, -1]] as const) mesh.laid({ at: (x, h) => [x, floor + h, z], out: () => [0, 0, 1], bends: [] }, end, 0, mul(IN, way > 0 ? 0.75 : 0.5), MAT.cabin, way < 0);
    const [fore, rear] = [post - 0.05, post - shell + 0.035];
    for (const side of [1, -1]) {
      const bar = (z: number, long: number) => {
        mesh.laid(level(high), rect(side * 0.03, side * (long + 0.012), z - 0.034, z + 0.034), 0.002, mul(IN, 0.2), MAT.gap);
        mesh.laid(level(high), rect(side * 0.04, side * long, z - 0.022, z + 0.022), 0.004, BAR, MAT.lamp);
      };
      bar(fore, 0.498);
      bar(rear, 0.39);
      mesh.laid(level(high), side > 0 ? [[0.03, rear + 0.045], [0.39, rear + 0.045], [0.39, fore - 0.045], [0.075, fore - 0.045]] : [[-0.39, rear + 0.045], [-0.045, rear + 0.045], [0.0, fore - 0.045], [-0.39, fore - 0.045]], 0.003, mul(IN, 0.85), MAT.cabin);
    }
  }
}

/** A small lamp hung overhead, its glass at a place, its box up to so high over that (m): it throws a beam straight down (glShip.ts `beams`). */
export function hung(mesh: Mesh, [x, y, z]: V3, tall: number) {
  const rect = (r: number): P2[] => [[x - r, z - r], [x + r, z - r], [x + r, z + r], [x - r, z + r]];
  mesh.box([x - 0.045, y, z - 0.045], [x + 0.045, y + tall, z + 0.045], mul(IN, 0.5), MAT.cabin);
  mesh.laid({ at: (a, b, o) => [a, y - o, b], out: () => [0, -1, 0], bends: [] }, rect(0.03), 0.001, [1, 0.96, 0.88], MAT.lamp);
}

/** What outlines a plate on a surface: a line of shade on what it lies on, all round it, and its own edge catching the light; only along the edges `keep` says. */
export function outlined(mesh: Mesh, surf: Surface, shape: readonly P2[], lo: number, hi: number, keep: (i: number) => boolean = () => true) {
  const [out, edge] = [inset(shape, -0.007), inset(shape, 0.0035)];
  shape.forEach((a, i) => {
    if (!keep(i)) return;
    const j = (i + 1) % shape.length;
    mesh.laid(surf, [a, shape[j]!, out[j]!, out[i]!], lo + 0.0008, mul(IN, 0.22), MAT.cabin);
    mesh.laid(surf, [a, shape[j]!, edge[j]!, edge[i]!], hi + 0.0006, mul(IN, 1.55), MAT.cabin);
  });
}
/** A shape sunk in a surface so deep: its floor, the shade along its sides dying out on that, its sides, the surface's own edge round it catching the light. (The surface cut out round it is the caller's.) */
export function sunken(mesh: Mesh, surf: Surface, shape: readonly P2[], deep: number, col: V3) {
  mesh.shaded(surf, shape, -deep, col, MAT.cabin, () => 1, 0.14);
  mesh.wall(surf, shape, -deep, 0, mul(col, 0.7), MAT.cabin, true);
  const [inner, rim] = [inset(shape, 0.024), inset(shape, -0.0035)];
  const on = ([x, y]: P2, lit: number): Corner => ({ p: surf.at(x, y, 0.0008 - deep), n: surf.out(x, y), lit });
  shape.forEach((a, i) => {
    const j = (i + 1) % shape.length;
    const b = shape[j]!;
    mesh.poly([on(a, 0.3), on(b, 0.3), on(inner[j]!, 1), on(inner[i]!, 1)], col, MAT.cabin, { facing: surf.out(a[0], a[1]) });
    mesh.laid(surf, [a, b, rim[j]!, rim[i]!], 0.0006, mul(IN, 1.55), MAT.cabin);
  });
}
/** Sides sloping up from an outline on a surface to another off it, facing away from what they hold. */
export function sloped(mesh: Mesh, surf: Surface, foot: readonly P2[], head: readonly P2[], lo: number, hi: number, col: V3) {
  foot.forEach((a, i) => {
    const j = (i + 1) % foot.length;
    mesh.rise(surf, [a, foot[j]!], [head[i]!, head[j]!], lo, hi, area2(foot) > 0, col, MAT.cabin);
  });
}
/**
 * A lit panel on a surface: its frame's front, `o` off it, flat, thin about its opening; its sides down to the surface, sloping out from it by so much; its
 * opening a little deep, in it the cut sheet, that's tile about `at`, its light behind it.
 */
export function panel(mesh: Mesh, surf: Surface, frame: readonly P2[], opening: readonly P2[], o: number, skirt: number, light: V3, at: P2) {
  sloped(mesh, surf, inset(frame, -skirt), frame, 0, o, mul(IN, 1.15));
  mesh.laid(surf, withHole(frame, opening), o, mul(IN, 0.95), MAT.cabin);
  mesh.wall(surf, opening, o - 0.012, o, mul(IN, 0.45), MAT.cabin, true);
  sheet(mesh, surf, opening, at, o - 0.012, light);
}
