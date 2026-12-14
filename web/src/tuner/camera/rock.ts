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

export type RockShape = {
  /** Its mean radius, m (its card's). */
  radius: number;
  /** Its three half axes over its mean radius (their product 1). */
  axes: V3;
  /** Its broad lumps: each its middle's way, how wide (radians), how high over its radius (a share of it, below none). */
  lumps: { way: V3; wide: number; high: number }[];
  /** Its craters: each its middle's way, how wide its bowl (radians), how deep its floor and how high its rim (shares of its radius). */
  craters: { way: V3; wide: number; deep: number; rim: number }[];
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

/**
 * Its shape (its seed's stream 77; its mean radius, m). Its axes, as rocks' go (Phobos 1 : 0.81 : 0.67, Deimos 1 : 0.83 : 0.69), less apart the bigger
 * it is; eight broad lumps, some 6 % high at most; its craters, small ones many and big ones few (their sizes as the power -1.8 of a share: a Stickney now
 * and then, as wide as a third of its radius), each a bowl deep a fifth of its width, a rim round it.
 */
export function rockShape(seed: number, radius: number): RockShape {
  const random = seededRandom(seed, 77);
  const rough = Math.min(1, Math.max(0, (ROCK_UNDER - radius) / (ROCK_UNDER - LUMPIEST)));
  const b = 1 - rough * (0.12 + 0.12 * random());
  const c = b - rough * (0.08 + 0.1 * random());
  const scale = Math.cbrt(b * c);
  const axes: V3 = [1 / scale, b / scale, c / scale];
  const lumps = Array.from({ length: 8 }, () => ({ way: wayOf(random(), random()), wide: 0.5 + 0.8 * random(), high: rough * 0.06 * (2 * random() - 1) }));
  const craters = Array.from({ length: 36 }, (_, k) => {
    const way = wayOf(random(), random());
    // (The first, now and then, a Stickney.)
    const wide = k === 0 && random() < 0.5 ? 0.45 + 0.25 * random() : Math.min(0.5, 0.06 * Math.pow(1 - 0.97 * random(), -1 / 1.8));
    return { way, wide, deep: (0.2 + 0.05 * random()) * wide * (0.4 + 0.6 * rough), rim: 0.04 * wide };
  });
  return { radius, axes, lumps, craters };
}

/** A crater's height over its ground so far from its middle (`s`: its angle over its bowl's), a share of its radius: its bowl, its rim, nothing far off. */
function crater(s: number, deep: number, rim: number): number {
  if (s >= 2) return 0;
  if (s < 1) return deep * (s * s - 1) + rim * s ** 6;
  return rim * Math.exp(-9 * (s - 1) ** 2);
}

/** How far its ground is from its middle along a way in its body's own ways (`way`, any length), m. */
export function rockRadius(shape: RockShape, way: readonly number[]): number {
  const d = unit(way);
  const [a, b, c] = shape.axes;
  const ellipsoid = 1 / Math.sqrt((d[0] / a) ** 2 + (d[1] / b) ** 2 + (d[2] / c) ** 2);
  let lumps = 0;
  for (const l of shape.lumps) {
    const cos = d[0] * l.way[0] + d[1] * l.way[1] + d[2] * l.way[2];
    lumps += l.high * Math.exp((cos - 1) / (1 - Math.cos(l.wide)));
  }
  let craters = 0;
  for (const k of shape.craters) {
    const cos = d[0] * k.way[0] + d[1] * k.way[1] + d[2] * k.way[2];
    if (cos < Math.cos(2 * k.wide)) continue;
    craters += crater(Math.acos(Math.min(1, cos)) / k.wide, k.deep, k.rim);
  }
  return shape.radius * (ellipsoid * (1 + lumps) + craters);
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
export const rockReach = (shape: RockShape) => shape.radius * (Math.max(...shape.axes) * 1.07 + 0.01);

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
