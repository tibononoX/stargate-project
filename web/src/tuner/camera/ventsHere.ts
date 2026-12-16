// The vents round the eye, on its chart (steam.ts): its live volcanoes' pools, geysers and craters found once as one nears them, their puffs at a moment for the drawing
// (glSteam.ts), what of them is heard (hearing.ts). The biomes plan's phase 9.
import { LEVEL } from './firePaint.ts';
import { erupting, firesNear, type Fire } from './fire.ts';
import { wayTo } from './globe.ts';
import { bigSlope, fires, groundAt, landVersion, moltenAt, moltenNear, points, seaAt, watersHere } from './land.ts';
import { OWN_AT, pointOf } from './relief.ts';
import { geyserAt, puffsOf, RISES, ventsOf, type Puff, type Vent } from './steam.ts';
import { ENV } from './planet.ts';
import { lampsRound } from './lavaLight.ts';

/** The eye gone so far, m, its volcanoes are looked for again; a place so steep (a tangent) has no pool on it (firePaint.ts: the same). */
const AGAIN = 400;
const STEEP = (LEVEL[0] + LEVEL[1]) / 2;
/** Under so much air (bar) what rises is gone at once: no steam, no smoke. */
const THIN = 0.03;
let kept: { of: readonly Fire[]; x: number; z: number; version: number; at: number; vents: Vent[] } | null = null;
/** The chart moved or another world came: found again. */
export const forgetVents = () => {
  kept = null;
  lava = null;
};

function placeOn(v: Fire, east: number, north: number) {
  const r = points.radius;
  const q = [0, 1, 2].map((k) => v.c[k]! - OWN_AT[k]! + east * v.east[k]! + north * v.north[k]!);
  const d = [q[0]! / r, q[1]! / r + 1, q[2]! / r];
  const l = Math.hypot(...d);
  return points.chart([d[0]! / l, d[1]! / l, d[2]! / l]);
}
/** The vents within sight of a place of the chart. */
export function ventsNear(x: number, z: number): readonly Vent[] {
  if (!fires.all.length) return [];
  // (Read again as the land round him comes finer, a few times a second at most: kept from before it, its steam lay buried.)
  const [version, now] = [landVersion(), performance.now()];
  if (kept && kept.of === fires.all && Math.hypot(x - kept.x, z - kept.z) < AGAIN && (kept.version === version || now - kept.at < 400)) return kept.vents;
  const q = pointOf(wayTo(x, z), points.radius);
  const far = (v: Fire) => Math.hypot(v.c[0] - q[0], v.c[1] - q[1], v.c[2] - q[2]);
  const vents = firesNear(fires.all, q, RISES.crater.far).flatMap((v) => {
    const erupts = erupting(v) && far(v) < RISES.crater.far;
    const near = v.spring[2] > 0 && ((p) => Math.hypot(p.x - x, p.z - z) < RISES.geyser.far + AGAIN)(placeOn(v, v.spring[0], v.spring[1]));
    if (!erupts && !near) return [];
    return ventsOf(near ? v : { ...v, spring: [0, 0, 0], pools: [] }, erupts, (a, b, pool) => {
      const p = placeOn(v, a, b);
      const y = groundAt(p.x, p.z);
      // (None under its sea nor in its lakes.)
      if (pool && (Math.hypot(...bigSlope(p.x, p.z)) > STEEP || y < seaAt(p.x, p.z, y) + 0.5 || watersHere(p.x, p.z).depth > 0)) return null;
      return { x: p.x, y, z: p.z };
    });
  });
  kept = { of: fires.all, x, z, version, at: now, vents };
  return vents;
}
/** Their puffs at a moment (ms of the server's clock), the wind's way over the ground (m/s): each as low as the ground curves away under it. */
export function puffsNear(eye: { x: number; z: number }, ms: number, wind: readonly [number, number]): Puff[] {
  if (ENV.atmosphere.pressure < THIN) return [];
  const out: Puff[] = [];
  for (const v of ventsNear(eye.x, eye.z)) if (Math.hypot(v.x - eye.x, v.z - eye.z) < RISES[v.kind].far) puffsOf(v, ms, wind, out);
  for (const p of out) p.y -= ((p.x - eye.x) ** 2 + (p.z - eye.z) ** 2) / (2 * points.radius);
  return out;
}

/** What of it is heard at a place: molten rock and springs, how loud (0 to 1) and from which way (radians from x towards z). */
export type FireHeard = { kind: 'lava' | 'springs'; loud: number; way: number };
let lava: { x: number; z: number; at: { x: number; z: number; wide: number }[] } | null = null;
/** How near it is as loud as it gets, m; how far it is heard. */
const LOUD = { lava: [45, 420], springs: [14, 160] } as const;
export function firesHeard(x: number, z: number, ms: number): FireHeard[] {
  if (!fires.all.length) return [];
  const out: FireHeard[] = [];
  const heard = (kind: FireHeard['kind'], of: { x: number; z: number; by: number }[]) => {
    let [power, a, b] = [0, 0, 0];
    for (const s of of) {
      const d = Math.hypot(s.x - x, s.z - z);
      const [near, far] = LOUD[kind];
      if (d > far) continue;
      const p = s.by * Math.min(1, near / Math.max(1, d)) ** 2 * (1 - d / far);
      power += p;
      a += p * ((s.x - x) / Math.max(1, d));
      b += p * ((s.z - z) / Math.max(1, d));
    }
    if (power > 1e-4) out.push({ kind, loud: Math.min(1, Math.sqrt(power)), way: Math.atan2(b, a) });
  };
  if (moltenNear(x, z)) {
    if (!lava || Math.hypot(x - lava.x, z - lava.z) > 12) lava = { x, z, at: lampsRound(x, z, moltenAt) };
    heard('lava', lava.at.map((l) => ({ ...l, by: Math.min(1, l.wide / 2500) })));
  }
  heard('springs', ventsNear(x, z).filter((v) => v.kind !== 'crater').map((v) => ({ ...v, by: v.kind === 'geyser' ? 0.15 + 12 * geyserAt((v.seed / 16) | 0, ms).strength : 0.15 })));
  return out;
}
