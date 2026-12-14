// A small moon as the rock it is (docs/real-sky-plan/11 phase 3; the owner, 2026-12-14: "keep the smallest ones as asteroids, like Mars has with phobos and
// deimos. I'm sure we can work out the newtonian physics and render for those too so the player can interact"): every moon under ROCK_UNDER of radius. Its
// shape from its own seed (otherWorld.ts moonSeed): three axes, as Phobos's 27 by 22 by 18 km, a few broad lumps and its craters, the bigger the rounder (its
// own pull rounds it); how far its ground is from its middle any way (`rockRadius`), for what draws it (glRock.ts, its mesh: `rockMesh`) and what lands on
// it (CameraTrial.tsx, jumperFly.ts flownAloft `ground`). In its body's own ways: x its prime meridian (its face to its planet), y east of it, z its axis.
// Pure.
import { seededRandom } from '@stargate/shared';

type V3 = readonly [number, number, number];

/** Under so much of radius (m) a moon is a rock of its own in the scene: the smallest world a page is made for (shared system.ts: a dwarf's 0.05 Earths). */
export const ROCK_UNDER = 300_000;
/** From so small (m) its shape is as lumpy as a rock's gets (Phobos, 11 km; Deimos, 6 km); as round as a ball by ROCK_UNDER, its pull rounding it. */
const LUMPIEST = 20_000;

/**
 * Its surface, for its craters (docs/terrain/2-geology.md 2.9): how old it is (Gyr: an airless rock's, its system's; nothing has renewed it), its system's
 * bombardment times what a giant draws onto its moons (`rate`), ice or rock, its pull at its ground (m/s²).
 */
export type RockSurface = { age: number; rate: number; ice: boolean; gravity: number };
/** Rule 2.9: craters over 1 km per km² on a surface so many Gyr old (the Moon's chronology, Neukum et al.): 0.0008 for 1 Gyr, 0.06 for 4. */
export const craters1km = (age: number) => 5.44e-14 * (Math.exp(6.93 * age) - 1) + 8.38e-4 * age;
/** Craters wider than `d` km per km² on a surface (rule 2.9): as D^-2 over 1 km, D^-3 under, never past the equilibrium, 0.08 / D². */
export function cratersOver(d: number, s: Pick<RockSurface, 'age' | 'rate'>): number {
  const n = craters1km(s.age) * s.rate;
  return Math.min(0.08 / (d * d), d >= 1 ? n / (d * d) : n / (d * d * d));
}
/** A fresh crater stays bright, its rays too, so long (Gyr: rule 2.9, 2.11), then space darkens it. */
export const RAYS_LAST = 1;
/**
 * The share of the craters so wide (`d`, km) still bright with rays: those made in the last RAYS_LAST, at today's steady rate, among all it shows (those
 * of its whole age, or under the equilibrium those not yet worn away by the next ones: the smaller, the younger).
 */
export function youngShare(d: number, s: Pick<RockSurface, 'age' | 'rate'>): number {
  const young = 8.38e-4 * Math.min(RAYS_LAST, s.age) * s.rate * (d >= 1 ? 1 / (d * d) : 1 / (d * d * d));
  return Math.min(1, young / Math.max(1e-30, cratersOver(d, s)));
}
/**
 * A moon's surface (rule 2.9): as old as its system (`age`, Gyr: nothing renews a small rock), its system's bombardment, unknown, seeded 0.3 to 3 (stream
 * 2010 of the system's seed), times what a giant draws onto its moons, 2 to 4 (its own seed's stream 78); ice or rock; its pull at its ground.
 */
export function rockSurface(systemSeed: number, seed: number, o: { age: number; giant: boolean; ice: boolean; gravity: number }): RockSurface {
  const system = Math.exp(Math.log(0.3) + seededRandom(systemSeed, 2010)() * Math.log(10));
  return { age: o.age, rate: system * (o.giant ? 2 + 2 * seededRandom(seed, 78)() : 1), ice: o.ice, gravity: o.gravity };
}
/** Its mesh holds its craters from so wide on (their diameters, shares of its radius: its fine mesh's corners some 0.018 of it apart, four across one); finer, its light's (glRock.ts). */
export const MESH_CRATERS_FROM = 0.07;
/** No more than so many on its mesh (each a test wherever its ground is asked for). */
const MOST_CRATERS = 260;
/** Of a lattice of young craters' coarse cells, at most so many hold one with its rays (`rockShape` `fine`). */
const RAYED = 0.3;
/** Its light's craters, as glRock.ts lays them: in so many sizes, the first so many cells to its radius, each next four times finer. */
export const CRATER_SIZES = { count: 5, first: 12, step: 4 } as const;

export type RockShape = {
  /** Its mean radius, m (its card's). */
  radius: number;
  /** Its three half axes over its mean radius (their product 1). */
  axes: V3;
  /** Its broad lumps: each its middle's way, how wide (radians), how high over its radius (a share of it, below none). */
  lumps: { way: V3; wide: number; high: number }[];
  /**
   * Its craters, the largest first: each its middle's way, where that is on its ground (its radii), how wide its bowl (radians), how deep its floor and
   * how high its rim (shares of its radius), whether it is complex (a flat floor, a central peak).
   */
  craters: { way: V3; at: V3; wide: number; deep: number; rim: number; complex: boolean }[];
  /**
   * Its finer craters, drawn by its light (glRock.ts): in each size the share of its cells that hold one, the share of its coarser cells holding a young
   * one with its rays, and how many of them all are worn (those older than its rays last).
   */
  fine: { fill: number[]; young: number[]; wear: number[] };
  surface: RockSurface;
};

const unit = (v: readonly number[]): V3 => {
  const l = Math.hypot(v[0]!, v[1]!, v[2]!) || 1;
  return [v[0]! / l, v[1]! / l, v[2]! / l];
};
/** A way on the sphere, even over it, from two draws. */
const wayOf = (u: number, v: number): V3 => {
  const z = 2 * u - 1;
  const s = Math.sqrt(Math.max(0, 1 - z * z));
  return [s * Math.cos(2 * Math.PI * v), s * Math.sin(2 * Math.PI * v), z];
};
/** How far its ground is from its middle along a unit way, without its craters: its ellipsoid and its lumps, its radii. */
function baseOf(axes: V3, lumps: RockShape['lumps'], d: V3): number {
  const ellipsoid = 1 / Math.sqrt((d[0] / axes[0]) ** 2 + (d[1] / axes[1]) ** 2 + (d[2] / axes[2]) ** 2);
  let k = 0;
  for (const l of lumps) k += l.high * Math.exp((d[0] * l.way[0] + d[1] * l.way[1] + d[2] * l.way[2] - 1) / (1 - Math.cos(l.wide)));
  return ellipsoid * (1 + k);
}
/** An airless rock as dense as Phobos (1.86 g/cm³): its pull at its ground so big, m/s². */
const rockPull = (radius: number) => 6.674e-11 * (4 / 3) * Math.PI * radius * 1_860;

/**
 * Its shape (its seed's stream 77; its mean radius, m; its surface, else an old airless rock's of its system at rate 1). Its axes, as rocks' go (Phobos
 * 1 : 0.81 : 0.67, Deimos 1 : 0.83 : 0.69), less apart the bigger it is; eight broad lumps, some 6 % high at most. Its craters by rule 2.9: as many as its
 * surface's age and its system's rate make them over its area, never past the equilibrium, from MESH_CRATERS_FROM of its radius wide to nine tenths of
 * it (a Stickney); a fresh one's bowl a fifth of its diameter deep, its rim 0.036 of it (Pike), worn shallower the older it is, flatter on ice; complex
 * past 3 km over its pull in g (on ice half): its depth growing slower, a flat floor, a central peak.
 */
export function rockShape(seed: number, radius: number, surface: RockSurface = { age: 4.5, rate: 1, ice: false, gravity: rockPull(radius) }): RockShape {
  const random = seededRandom(seed, 77);
  const rough = Math.min(1, Math.max(0, (ROCK_UNDER - radius) / (ROCK_UNDER - LUMPIEST)));
  const b = 1 - rough * (0.12 + 0.12 * random());
  const c = b - rough * (0.08 + 0.1 * random());
  const scale = Math.cbrt(b * c);
  const axes: V3 = [1 / scale, b / scale, c / scale];
  const lumps = Array.from({ length: 8 }, () => ({ way: wayOf(random(), random()), wide: 0.5 + 0.8 * random(), high: rough * 0.06 * (2 * random() - 1) }));
  // (Its craters on its mesh: how many over its area, then each so wide as their counts fall with size, the largest first.)
  const km = radius / 1000;
  const area = 4 * Math.PI * km * km;
  const [lo, hi] = [MESH_CRATERS_FROM * km, 0.9 * km];
  const over = (d: number) => cratersOver(d, surface);
  const count = Math.min(MOST_CRATERS, Math.floor(area * over(lo) + random()));
  const soft = surface.ice ? 0.7 : 1;
  const complexFrom = ((surface.ice ? 1.5 : 3) * 9.80665) / Math.max(1e-6, surface.gravity);
  const sizes = Array.from({ length: count }, () => {
    const target = random() * over(lo);
    if (target <= over(hi)) return hi;
    let [a, z] = [Math.log(lo), Math.log(hi)];
    for (let i = 0; i < 40; i++) {
      const m = (a + z) / 2;
      if (over(Math.exp(m)) > target) a = m;
      else z = m;
    }
    return Math.exp((a + z) / 2);
  }).sort((x, y) => y - x);
  const craters = sizes.map((d) => {
    const way = wayOf(random(), random());
    const wide = d / (2 * km);
    // (Worn by its age and by those that fell on it since; the youngest still as made.)
    const worn = random() < youngShare(d, surface) ? 1 : 0.3 + 0.7 * (1 - random()) ** 2;
    const complex = d > complexFrom;
    const shallower = complex ? (complexFrom / d) ** 0.7 : 1;
    return { way, at: way.map((x) => x * baseOf(axes, lumps, way)) as unknown as V3, wide, deep: 0.4 * wide * worn * soft * shallower, rim: 0.072 * wide * worn * soft * shallower, complex };
  });
  // (Its finer craters: in each size, its cells' share holding one, as many over a cell as there are of the smallest it may hold, twice for what of a
  // lattice its ground passes by; of those the young, over the sixteen cells of the coarser lattice their rays are laid on, at most RAYED: under the
  // equilibrium every small one is young, yet few show rays. The rest worn, as many as are older than rays last.)
  const fill: number[] = [];
  const young: number[] = [];
  const wear: number[] = [];
  for (let o = 0; o < CRATER_SIZES.count; o++) {
    const cell = km / (CRATER_SIZES.first * CRATER_SIZES.step ** o);
    const f = Math.min(1, 2 * over(0.2 * cell) * cell * cell);
    const share = youngShare(0.4 * cell, surface);
    fill.push(f);
    young.push(Math.min(RAYED, 16 * f * share));
    wear.push(1 - share);
  }
  return { radius, axes, lumps, craters, fine: { fill, young, wear }, surface };
}

/**
 * A crater's height over its ground so far from its middle (`s`: over its bowl's radius), a share of its radius: a simple one's bowl and rim; a complex
 * one's flat floor, its walls, its central peak; nothing far off.
 */
function crater(s: number, deep: number, rim: number, complex: boolean): number {
  if (s >= 2) return 0;
  if (s >= 1) return rim * Math.exp(-9 * (s - 1) ** 2);
  if (!complex) return deep * (s * s - 1) + rim * s ** 6;
  const t = Math.min(1, Math.max(0, (s - 0.55) / 0.45));
  return -deep + (deep + rim) * t * t * (3 - 2 * t) + 0.3 * deep * Math.exp(-((s / 0.12) ** 2));
}

/** How far its ground is from its middle along a way in its body's own ways (`way`, any length), m. */
export function rockRadius(shape: RockShape, way: readonly number[]): number {
  const d = unit(way);
  const base = baseOf(shape.axes, shape.lumps, d);
  // (Each crater round on its ground, not by its angle from its middle: so far from its middle's place there, over its radius there.)
  let craters = 0;
  for (const k of shape.craters) {
    const cos = d[0] * k.way[0] + d[1] * k.way[1] + d[2] * k.way[2];
    if (cos < Math.cos(Math.min(Math.PI, 2.6 * k.wide))) continue;
    const off = Math.hypot(d[0] * base - k.at[0], d[1] * base - k.at[1], d[2] * base - k.at[2]);
    craters += crater(off / (k.wide * Math.hypot(...k.at)), k.deep, k.rim, k.complex);
  }
  return shape.radius * (base + craters);
}

/** How far its ground is from its middle under `p` (in the frame it is kept in, as `centre` and its body's ways `rows`: its prime meridian, east, its axis), m. */
export function rockGround(shape: RockShape, rows: readonly (readonly number[])[], centre: readonly number[], p: readonly number[]): number {
  const off = [p[0]! - centre[0]!, p[1]! - centre[1]!, p[2]! - centre[2]!];
  return rockRadius(shape, rows.map((r) => r[0]! * off[0]! + r[1]! * off[1]! + r[2]! * off[2]!));
}

/**
 * Where a place of the frame the scene is worked out in (`at`, from the planet's middle, in its land's frame) is on the chart the scene is drawn on: from
 * the place both know (`anchor`: the jumper's, else the eye's), by the chart's ways there (`frame`: right, up, back as the land has them, globe.ts frameAt).
 * The chart is the planet's sphere laid out, true only near where one is: what is near it drawn as it is (the jumper is placed so, jumperFly.ts chartOf).
 */
export function inChart(anchor: { land: readonly number[]; chart: readonly number[]; frame: readonly (readonly number[])[] }, at: readonly number[]): V3 {
  const d = [at[0]! - anchor.land[0]!, at[1]! - anchor.land[1]!, at[2]! - anchor.land[2]!];
  const f = anchor.frame;
  return [0, 1, 2].map((k) => anchor.chart[k]! + f[k]![0]! * d[0]! + f[k]![1]! * d[1]! + f[k]![2]! * d[2]!) as unknown as V3;
}
/** And a way. */
export const wayInChart = (frame: readonly (readonly number[])[], v: readonly number[]): V3 => [0, 1, 2].map((k) => frame[k]![0]! * v[0]! + frame[k]![1]! * v[1]! + frame[k]![2]! * v[2]!) as unknown as V3;

/**
 * Whether a nearer body covers some of it, seen from `eye` (all in one frame): drawn then by the sky as the disc it is, in front of it or behind it as the
 * sky has them (glSky360.ts PLANETS); its mesh none, which nothing in the sky would hide.
 */
export function rockCovered(eye: readonly number[], rock: { at: readonly number[]; reach: number }, bodies: readonly { at: readonly number[]; radius: number }[]): boolean {
  const to = [rock.at[0]! - eye[0]!, rock.at[1]! - eye[1]!, rock.at[2]! - eye[2]!];
  const far = Math.hypot(to[0]!, to[1]!, to[2]!);
  const wide = Math.asin(Math.min(1, rock.reach / far));
  for (const b of bodies) {
    const off = [b.at[0]! - eye[0]!, b.at[1]! - eye[1]!, b.at[2]! - eye[2]!];
    const d = Math.hypot(off[0]!, off[1]!, off[2]!);
    if (d >= far || d <= b.radius) continue;
    const apart = Math.acos(Math.min(1, Math.max(-1, (off[0]! * to[0]! + off[1]! * to[1]! + off[2]! * to[2]!) / (d * far))));
    if (apart < Math.asin(b.radius / d) + wide) return true;
  }
  return false;
}

/** Its farthest ground from its middle, m (a ball holding it: what is culled and where it is drawn). */
export const rockReach = (shape: RockShape) => shape.radius * (Math.max(...shape.axes) * 1.07 + 0.01 + Math.max(0, ...shape.craters.map((k) => k.rim)));

/**
 * Its mesh, a sphere of twenty triangles cut in four `level` times (5: 10,242 corners; 6: 40,962), each corner put where its ground is along its way, in its
 * radii (drawn so many m big); each corner's way out of its ground from the triangles round it.
 */
export function rockMesh(shape: RockShape, level: number): { at: Float32Array; normal: Float32Array; index: Uint32Array } {
  const t = (1 + Math.sqrt(5)) / 2;
  const ways: number[][] = [[-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0], [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t], [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1]].map((v) => [...unit(v)]);
  let faces: number[][] = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
  for (let k = 0; k < level; k++) {
    const middles = new Map<number, number>();
    const middle = (i: number, j: number) => {
      const key = i < j ? i * 4_000_000 + j : j * 4_000_000 + i;
      let m = middles.get(key);
      if (m === undefined) {
        const [a, b] = [ways[i]!, ways[j]!];
        m = ways.push([...unit([a[0]! + b[0]!, a[1]! + b[1]!, a[2]! + b[2]!])]) - 1;
        middles.set(key, m);
      }
      return m;
    };
    faces = faces.flatMap(([i, j, l]) => {
      const [a, b, c] = [middle(i!, j!), middle(j!, l!), middle(l!, i!)];
      return [[i!, a, c], [j!, b, a], [l!, c, b], [a, b, c]];
    });
  }
  const n = ways.length;
  const at = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) {
    const r = rockRadius(shape, ways[i]!) / shape.radius;
    for (let k = 0; k < 3; k++) at[i * 3 + k] = ways[i]![k]! * r;
  }
  const sum = new Float64Array(n * 3);
  for (const [i, j, l] of faces) {
    const [ax, ay, az, bx, by, bz, cx, cy, cz] = [at[i! * 3]!, at[i! * 3 + 1]!, at[i! * 3 + 2]!, at[j! * 3]!, at[j! * 3 + 1]!, at[j! * 3 + 2]!, at[l! * 3]!, at[l! * 3 + 1]!, at[l! * 3 + 2]!];
    const [ux, uy, uz, vx, vy, vz] = [bx - ax, by - ay, bz - az, cx - ax, cy - ay, cz - az];
    const f = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    for (const v of [i!, j!, l!]) for (let k = 0; k < 3; k++) sum[v * 3 + k]! += f[k]!;
  }
  const normal = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) {
    const u = unit([sum[i * 3]!, sum[i * 3 + 1]!, sum[i * 3 + 2]!]);
    for (let k = 0; k < 3; k++) normal[i * 3 + k] = u[k]!;
  }
  return { at, normal, index: Uint32Array.from(faces.flat()) };
}
