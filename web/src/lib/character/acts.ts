// What a character does with his hands and feet besides going about (docs/CHARACTER_PLAN.md; the owner's request,
// 2026-12-07): getting up on something (`mantle`), climbing over a railing from outside (`over`: the side of the SGC's
// ramp), vaulting one from inside (`vault`). These are the rules: where one can start, how long it takes, where it can
// wait (he clings there, goes along it hand over hand, lets go), where it ends. How it looks is lib/character/anim/acts.ts.
// A new act is an entry of `ACTS` here and its keys there; the other players' pages run it by the same rules
// (lib/character/others.ts), and what can be climbed comes from the ground's solids alone (lib/character/ground.ts). Pure.
import { ACTS as ACT_KINDS } from '@stargate/shared';
import { RADIUS, STEP, TALL, edgeOf, inWay, inWayAt, surfaceAt, topOf, type Ground, type Place, type Solid } from './ground.ts';

export type ActKind = (typeof ACT_KINDS)[number];

/** An edge ahead of him: the place on it, which way goes onto it (radians, as he faces), how high he is now and it is, how high a railing stands on it (0: none), over it. */
export type Edge = { x: number; z: number; way: number; base: number; top: number; rail: number };
export type Act = Edge & {
  kind: ActKind;
  /** How far along it is and how long it takes, s. */
  t: number;
  long: number;
  /** Waiting there, holding on; how far along the edge he has gone since, m. */
  clings: boolean;
  along: number;
  /** How far from the edge he began, m. */
  from: number;
};

/** He gets up on what is this high over his feet at least and at most, m: lower is a step, higher out of his jump's reach. */
export const LOWEST = STEP + 0.08;
export const HIGHEST = 2.4;
/** His hands get to this from the ground without a jump, over his feet, m; higher, he jumps for it. */
export const REACH = 1.28;
/** Lower than this he steps up, his hands free, m. */
export const STEPS_UP = 0.68;
/** A railing he climbs or vaults is this high over what it stands on, m. */
const RAIL_LEAST = 0.35;
const RAIL_MOST = 1.2;
/** One lower than this from inside, he jumps. */
const VAULT_LEAST = 0.6;
/** How near an edge he must be, his middle, m. */
const NEAR = 0.72;
/** He gets up on a thing from in front of it, this far past its corner at most, m. */
const BESIDE = 0.14;
/** Past the edge he stands this far, m. */
export const PAST = 0.36;
/** Hand over hand along an edge, m/s. */
export const ALONG = 0.75;

type Rule = {
  /** How long it takes, s. */
  long: (e: Edge) => number;
  /** When he can wait, as a share of it; null: never. */
  clings: (e: Edge) => number | null;
};
export const ACTS: Record<ActKind, Rule> = {
  mantle: {
    long: (e) => (e.top - e.base > REACH ? 1.15 + 0.35 * (e.top - e.base) : 0.5 + 0.42 * (e.top - e.base)),
    clings: (e) => (e.top - e.base > REACH ? 0.34 : null),
  },
  over: { long: (e) => 1.55 + 0.4 * (e.top - e.base), clings: () => 0.5 },
  vault: { long: () => 0.62, clings: () => null },
};

const wayOf = (way: number) => ({ x: Math.sin(way), z: Math.cos(way) });
const inside = (s: Solid, x: number, z: number, by = 0) => x > s.x0 - by && x < s.x1 + by && z > s.z0 - by && z < s.z1 + by;

/** The nearest point of a box's side to a place outside it, if it lies the way he goes (within some 50 degrees) and near enough. */
function sideAhead(s: Solid, at: Place, way: { x: number; z: number }, near: number): { x: number; z: number; nx: number; nz: number; far: number } | null {
  const x = Math.min(s.x1, Math.max(s.x0, at.x));
  const z = Math.min(s.z1, Math.max(s.z0, at.z));
  const [dx, dz] = [x - at.x, z - at.z];
  const far = Math.hypot(dx, dz);
  if (far > near || far < 1e-4) return null;
  // (Round a corner, the side he goes at most.)
  const alongX = Math.abs(dx) > 1e-6 && (Math.abs(dz) < 1e-6 || Math.abs(way.x) > Math.abs(way.z));
  const [nx, nz] = alongX ? [Math.sign(dx), 0] : [0, Math.sign(dz)];
  if (nx * way.x + nz * way.z < 0.64) return null;
  // (In front of it, not beside its corner.)
  if (Math.abs(nx ? dz : dx) > BESIDE) return null;
  return { x, z, nx, nz, far };
}

/** What stands in the way at a place, higher than he steps over and lower than his head, for someone whose feet are at `y`. */
const blocked = (g: Ground, x: number, z: number, y: number) =>
  g.blocks.some((b) => (b.poly ? ((e) => e.within || Math.hypot(x - e.x, z - e.z) < RADIUS - 0.01)(edgeOf(b, x, z)) && inWayAt(b, x, z, y, TALL) : inside(b, x, z, RADIUS - 0.01) && inWay(b, z, y, TALL)));

/** The edge he can get up on from `at`, going `way` (a unit way): the highest he reaches, a railing on it or not. */
export function edgeAhead(g: Ground, at: Place, way: { x: number; z: number }, near = NEAR): Edge | null {
  let best: Edge | null = null;
  for (const s of g.solids) {
    const side = sideAhead(s, at, way, near);
    if (!side) continue;
    const top = topOf(s, side.z);
    // (A tread after another is walked up.)
    if (top - surfaceAt(g, side.x - side.nx * 0.12, side.z - side.nz * 0.12, top - 0.01) < LOWEST) continue;
    const high = top - at.y;
    if (high < LOWEST || high > HIGHEST) continue;
    const to = { x: side.x + side.nx * PAST, z: side.z + side.nz * PAST };
    // There must be room on it, at its own height.
    if (Math.abs(surfaceAt(g, to.x, to.z, top + STEP) - top) > STEP) continue;
    const rail = g.blocks.reduce((r, b) => {
      if (g.solids.includes(b) || !inside(b, side.x + side.nx * 0.06, side.z + side.nz * 0.06)) return r;
      const over = topOf(b, side.z) - top;
      return over >= RAIL_LEAST ? Math.max(r, over) : r;
    }, 0);
    if (rail > RAIL_MOST || high + rail > HIGHEST) continue;
    const past = rail ? PAST + 0.1 : PAST;
    if (blocked(g, side.x + side.nx * past, side.z + side.nz * past, top)) continue;
    if (!best || top > best.top) best = { x: side.x, z: side.z, way: Math.atan2(side.nx, side.nz), base: at.y, top, rail };
  }
  return best;
}

/** A railing ahead he can vault from inside: something thin he can't stand on, with ground past it. */
export function railAhead(g: Ground, at: Place, way: { x: number; z: number }, near = NEAR): Edge | null {
  for (const b of g.blocks) {
    // (What has an outline of its own, a rock, is no railing.)
    if (g.solids.includes(b) || b.poly) continue;
    const side = sideAhead(b, at, way, near);
    if (!side) continue;
    const rail = topOf(b, side.z) - at.y;
    if (rail < VAULT_LEAST || rail > RAIL_MOST) continue;
    const thick = side.nx ? b.x1 - b.x0 : b.z1 - b.z0;
    if (thick > 0.45) continue;
    const to = { x: side.x + side.nx * (thick + 0.55), z: side.z + side.nz * (thick + 0.55) };
    if (blocked(g, to.x, to.z, surfaceAt(g, to.x, to.z, at.y + STEP))) continue;
    return { x: side.x + side.nx * (thick / 2), z: side.z + side.nz * (thick / 2), way: Math.atan2(side.nx, side.nz), base: at.y, top: at.y, rail };
  }
  return null;
}

/** Off the ground as he gets to it, he has his hands on it, or a foot: how far along an act he begins, as a share of it. */
const CAUGHT = { step: 0.2, up: 0.3, pull: 0.18, over: 0.14 };
/** What he does there, going `way`, if anything: over a railing from inside, else up on what is ahead; `flies`: he is off the ground. */
export function actAhead(g: Ground, at: Place, way: { x: number; z: number }, near?: number, flies = false): Act | null {
  const rail = railAhead(g, at, way, near);
  const edge = rail ?? edgeAhead(g, at, way, near);
  if (!edge) return null;
  const kind: ActKind = rail ? 'vault' : edge.rail ? 'over' : 'mantle';
  const n = wayOf(edge.way);
  const long = ACTS[kind].long(edge);
  const high = edge.top - edge.base;
  const t = !flies || rail ? 0 : CAUGHT[edge.rail ? 'over' : high > REACH ? 'pull' : high < STEPS_UP ? 'step' : 'up'] * long;
  return { ...edge, kind, t, long, clings: false, along: 0, from: Math.max(0.25, (edge.x - at.x) * n.x + (edge.z - at.z) * n.z) };
}

/** The same edge, `by` m along it (to his left as he faces it): still there, and how high; null: it ends. */
export function edgeAlong(g: Ground, a: Act, by: number): Act | null {
  const n = wayOf(a.way);
  const [x, z] = [a.x + n.z * by, a.z - n.x * by];
  const found = edgeAhead(g, { x: x - n.x * 0.3, y: a.base, z: z - n.z * 0.3 }, n);
  if (!found || Math.abs(found.way - a.way) > 0.01 || found.rail > 0 !== a.rail > 0 || Math.abs(found.top - a.top) > 0.1) return null;
  return { ...a, x: found.x, z: found.z, top: found.top, rail: found.rail, along: a.along + by };
}

/** Where his feet are by the end of it. */
export function endOf(a: Act): Place {
  const n = wayOf(a.way);
  const past = a.kind === 'vault' ? 0.6 : a.rail ? PAST + 0.1 : PAST;
  return { x: a.x + n.x * past, y: a.kind === 'vault' ? a.base + 0.12 : a.top, z: a.z + n.z * past };
}
