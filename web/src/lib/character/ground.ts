// The ground the experimental character walks on (docs/CHARACTER_PLAN.md), in metres, seen as the platform is
// (lib/mount.ts VIEW): from a person's eyes, 1.7 m up, 12 m in front of the gate, whose ring is the ruler (6.7 m
// across); on Earth from lower, as its ramp is seen (lib/sgcRamp.ts). x to the right from the gate's middle, y up from the ground, z towards the viewer from the ring's plane.
// He walks all the ground in front of the gate: from its foot down to the bottom of the screen, as far as the screen's
// sides, and on what stands there: a planet's platform (its steps, its landing, the walls beside them), Earth's ramp
// (lib/sgcRamp.ts). And a few metres behind it (the owner's request, 2026-12-07), as far as the land's ground is drawn
// there: round the ring, or through it while it is empty. Pure.
import { PLATFORM, RING_BOTTOM, RING_METRES, VIEW, cutOf, type GateBox } from '../mount.ts';
import { FACE_CORNER, KIND } from '../sgcMesh.ts';
import { BASE, FOOTPRINT, RAMP, deckAt, rampMesh } from '../sgcRamp.ts';

/** Where the ground is seen from, on the screen: `focal` px a metre at one metre off, `horizon` the eye's level (y, px). */
export type Eye = { cx: number; horizon: number; focal: number; eye: number; distance: number };
export type Place = { x: number; y: number; z: number };

/**
 * Something he can stand on or bump into, its top level or sloping along z. `low`: its underside, when he can go under it (a beam, a pipe). `poly`: its outline
 * when it is no box (x, z by twos, going one way round; x0 to z1 then the box that holds it), as a rock's (tuner/camera/rockSolids.ts); `surface`: its top over
 * a place of it, when that is neither level nor sloping along z (top0 its highest then).
 */
export type Solid = { x0: number; x1: number; z0: number; z1: number; top0: number; top1: number; low?: number; poly?: readonly number[]; surface?: (x: number, z: number) => number };

/** What can stand in front of him, and take his shade: its corners (x, y, z, how much shade each takes). */
export type Cover = { corners: Float32Array; triangles: Uint16Array };

/** What the gate stands on: its platform, the ground itself, Earth's ramp, or a plain floor (the whole ring on it). */
export type Footing = 'ramp' | 'buried' | 'sgc' | 'floor';

export type Ground = {
  eye: Eye;
  footing: Footing;
  /** How much higher the gate stands (lib/mount.ts GateBox). */
  raised: number;
  view: { width: number; height: number };
  /** Without the screen's limits: another player's, whose screen shows more. */
  free: boolean;
  /** What he can stand on; with what he can only bump into (rails): `blocks`. */
  solids: readonly Solid[];
  blocks: readonly Solid[];
  cover: Cover | null;
  /** The ground's height at a place, without what stands on it. */
  earth: (x: number, z: number) => number;
  /** How near the gate's plane he may stand on the ground at `x`, in front of it. */
  back: (x: number) => number;
  /** Where the near ground begins (z): behind that line it is the land's, drawn behind the gate; how far back that goes at `x`. */
  line: number;
  drawn: (x: number) => number;
  /** The screen shows a way round the gate: one who goes through the empty ring can come back. */
  round: boolean;
  /**
   * What he gets up onto without a jump, where it is more than a step (`STEP`), m: what is near the ground is bumped onto, risen onto smoothly (moves.ts
   * `RISE`), not a wall (Play in 3D: camera/rockSolids.ts `BUMP`). None: `STEP` (the 2D game).
   */
  step?: number;
};
/** What he gets up onto without a jump there (`Ground.step`). */
export const stepOf = (g: Pick<Ground, 'step'>): number => g.step ?? STEP;

/** How much room he takes, m: what keeps off the walls (less than a tread is deep, or the riser after it would keep him off it), and off the screen's sides. */
export const RADIUS = 0.25;
/** How tall he is, and crouched, m: what hangs lower stops him. */
export const TALL = 1.84;
export const DUCK = 1.3;
const SIDE = 0.34;
/** What he steps up or down without a jump or a fall, m (a step of the platform is 17 cm, of the ramp 21). */
export const STEP = 0.22;
/** In front of the ring, its own thickness and his. */
export const RING_FRONT = 0.3;
/**
 * Through the open gate: how far to each side of its middle he can go (the ring's inner edge where his feet are, less
 * his shoulders), and where he is wholly past the event horizon.
 */
export const OPENING = 1.1;
export const THROUGH = -0.5;
/** Behind the ring, its thickness and his; beside it, how far from its middle he is clear of it; how far behind it he goes. */
export const RING_BACK = -0.6;
export const RING_SIDE = RING_METRES / 2 + 0.2;
export const FARTHEST = -4;
/** His feet stay this far above the bottom of the screen, and under the ground's far edge, px. */
const BOTTOM = 6;
const UNDER_EDGE = 3;
/** Never nearer the eye than this, m, on however tall a screen. */
const NEAREST = 1.7;
/** How far towards the viewer the ground's rolls along its far edge even out, m. */
const ROLLS = 8;
/** How much of his shade what stands upright takes; what hides him lies a hair lower than what he stands on, so his soles show. */
const UPRIGHT = 0.2;
const LOWER = 0.012;

/** The ring's outer diameter in the gate art, in gate sizes. */
const RING = 756 / 800;

/** The view of the ground in front of a gate (as lib/mount.ts draws its platform). */
export function eyeOf(gate: GateBox, footing: Footing): Eye {
  const m = (RING * gate.size) / RING_METRES;
  const level = footing === 'floor' ? gate.top + RING_BOTTOM * gate.size : cutOf(gate);
  // The ring meets the platform's top there, or the ramp's, else the ground.
  const up = footing === 'ramp' ? PLATFORM.height : footing === 'sgc' ? RAMP.top : 0;
  const eye = footing === 'sgc' ? RAMP.eye : VIEW.eye;
  return { cx: gate.cx, horizon: level - m * (eye - up), focal: m * VIEW.distance, eye, distance: VIEW.distance };
}

/** How many px a metre is, `z` m in front of the gate. */
export const scaleAt = (eye: Eye, z: number) => eye.focal / (eye.distance - z);

/** Where a place is on the screen, px. */
export function seen(eye: Eye, p: Place): { x: number; y: number } {
  const k = scaleAt(eye, p.z);
  return { x: eye.cx + p.x * k, y: eye.horizon + (eye.eye - p.y) * k };
}

type Standing = Pick<Ground, 'solids' | 'blocks' | 'cover'>;
const NOTHING: Standing = { solids: [], blocks: [], cover: null };

/**
 * Steps up to the gate from behind, `top` m high at `z`: from there he gets back through the empty ring, or into an open
 * gate's back. Not drawn: the deck, or the platform, hides them from where the gate is seen.
 */
const BEHIND = { rise: 0.2, tread: 0.3 };
export function stepsBehind(half: number, z: number, top: number): Solid[] {
  const risers = Math.ceil(top / BEHIND.rise);
  return Array.from({ length: risers - 1 }, (_, i) => {
    const y = top * (1 - (i + 1) / risers);
    return { x0: -half, x1: half, z0: z - (i + 1) * BEHIND.tread, z1: z - i * BEHIND.tread, top0: y, top1: y };
  });
}

/** The platform as he meets it: the landing, the treads, the walls beside them (lib/mount.ts PLATFORM). */
const platform = once((): Standing => {
  const { width: w, height: h, landing: l, stairWidth, rise, tread, wall } = PLATFORM;
  const treads = Math.round(h / rise) - 1;
  const half = stairWidth / 2;
  const solids: Solid[] = [{ x0: -w / 2, x1: w / 2, z0: -1.4, z1: l, top0: h, top1: h }];
  for (let i = 0; i < treads; i++) {
    const top = h - (i + 1) * rise;
    solids.push({ x0: -half, x1: half, z0: l + i * tread, z1: l + (i + 1) * tread, top0: top, top1: top });
  }
  for (const side of [-1, 1]) {
    const [a, b] = [side * half, side * (half + wall)];
    solids.push({ x0: Math.min(a, b), x1: Math.max(a, b), z0: l, z1: l + (treads + 1) * tread, top0: h + 0.12, top1: 0.3 });
  }
  const all = [...solids, ...stepsBehind(half, -1.4, h)];
  return { solids: all, blocks: all, cover: coverOf(solids) };
});

/** Earth's ramp as he meets it: the deck, the treads and the stringers beside them; the rails and what holds the gate, which he can't stand on. */
const ramp = once((): Standing => {
  const { half, length, rise, tread, treads, rail, clear } = RAMP;
  const top = deckAt(length);
  const solids: Solid[] = [{ x0: -half, x1: half, z0: -1, z1: length, top0: deckAt(-1), top1: top }];
  for (let i = 0; i < treads; i++) solids.push({ x0: -half, x1: half, z0: length + i * tread, z1: length + (i + 1) * tread, top0: top - (i + 1) * rise, top1: top - (i + 1) * rise });
  // (As wide as the event horizon: beside the deck, the ring hides them.)
  solids.push(...stepsBehind(1.8, -1, deckAt(-1)), { x0: -1.8, x1: 1.8, z0: -1, z1: -0.35, top0: deckAt(-1), top1: deckAt(-0.35) });
  const walls = [-1, 1].flatMap((side): Solid[] => {
    const wall = (from: number, to: number, z0: number, z1: number, top0: number, top1: number): Solid => ({ x0: side < 0 ? -to : from, x1: side < 0 ? -from : to, z0, z1, top0, top1 });
    // (The rails begin at the ring: behind it he has the deck's whole width.)
    return [wall(clear, half, -0.35, length, deckAt(-0.35) + rail, top + rail), wall(BASE.from, BASE.to, -1, BASE.near, 9, 9)];
  });
  // (The stringers beside the steps: he can step on one, and off it.)
  for (const side of [-1, 1]) solids.push({ x0: side < 0 ? -FOOTPRINT.half : half, x1: side < 0 ? -half : FOOTPRINT.half, z0: length, z1: FOOTPRINT.near, top0: top, top1: 0.25 });
  // What hides him is the ramp as it is drawn, its rails' gaps with it.
  const mesh = rampMesh();
  const corners = new Float32Array((mesh.corners.length / FACE_CORNER) * 4);
  for (let i = 0; i < corners.length / 4; i++) {
    const c = i * FACE_CORNER;
    // (A light has no shade on it.)
    const shade = mesh.corners[c + 9] === KIND.lamp ? 0 : mesh.corners[c + 4]! > 0.6 ? 1 : UPRIGHT;
    corners.set([mesh.corners[c]!, mesh.corners[c + 1]! - LOWER, mesh.corners[c + 2]!, shade], i * 4);
  }
  return { solids, blocks: [...solids, ...walls], cover: { corners, triangles: mesh.triangles.slice(0, mesh.solid) } };
});

function once<T>(make: () => T): () => T {
  let made: { value: T } | null = null;
  return () => (made ??= { value: make() }).value;
}

/** Solids as what hides him: their tops, then their sides (and the underside of what hangs). */
export function coverOf(solids: readonly Solid[]): Cover {
  const corners: number[] = [];
  const triangles: number[] = [];
  for (const s of solids) {
    const first = corners.length / 4;
    const ring = (shade: number) => corners.push(s.x0, s.top0 - LOWER, s.z0, shade, s.x1, s.top0 - LOWER, s.z0, shade, s.x1, s.top1 - LOWER, s.z1, shade, s.x0, s.top1 - LOWER, s.z1, shade);
    ring(1);
    ring(UPRIGHT);
    const y = s.low ?? 0;
    corners.push(s.x0, y, s.z0, UPRIGHT, s.x1, y, s.z0, UPRIGHT, s.x1, y, s.z1, UPRIGHT, s.x0, y, s.z1, UPRIGHT);
    for (const i of [0, 1, 2, 0, 2, 3, 11, 10, 6, 11, 6, 7, 8, 11, 7, 8, 7, 4, 9, 10, 6, 9, 6, 5, ...(s.low === undefined ? [] : [8, 9, 10, 8, 10, 11])]) triangles.push(first + i);
  }
  return { corners: new Float32Array(corners), triangles: new Uint16Array(triangles) };
}

/** Two covers as one. */
function both(a: Cover, b: Cover): Cover {
  const corners = new Float32Array(a.corners.length + b.corners.length);
  corners.set(a.corners);
  corners.set(b.corners, a.corners.length);
  const triangles = new Uint16Array(a.triangles.length + b.triangles.length);
  triangles.set(a.triangles);
  triangles.set(b.triangles.map((i) => i + a.corners.length / 4), a.triangles.length);
  return { corners, triangles };
}

/** What people put there besides: each a solid, or a bar he can only bump into, climb over or duck under. */
export type Props = { solids: readonly Solid[]; bars: readonly Solid[] };
function withProps(on: Standing, { solids, bars }: Props): Standing {
  const cover = coverOf([...solids, ...bars]);
  return { solids: [...on.solids, ...solids], blocks: [...on.blocks, ...solids, ...bars], cover: on.cover ? both(on.cover, cover) : cover };
}

/** A line of points (x, y px) at `x`, between its points, evened out a little. */
function lineAt(line: readonly (readonly [number, number])[], x: number): number {
  const at = (px: number) => {
    let lo = 0;
    let hi = line.length - 1;
    if (px <= line[0]![0]) return line[0]![1];
    if (px >= line[hi]![0]) return line[hi]![1];
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (line[mid]![0] <= px) lo = mid;
      else hi = mid;
    }
    const [x0, y0] = line[lo]!;
    const [x1, y1] = line[hi]!;
    return y0 + ((y1 - y0) * (px - x0)) / (x1 - x0 || 1);
  };
  return (at(x - 20) + at(x - 10) + 2 * at(x) + at(x + 10) + at(x + 20)) / 6;
}

/**
 * The ground in front of a gate. `edge`: the near ground's far edge as drawn (lib/mount.ts PuddleSite, px), which rolls
 * by the seed: he goes up and down with it. `land`: the far edge of the land's ground behind it, px: beside a platform
 * he may go on to the gate's plane over that. Neither on Earth, whose floor is level. `props`: what else stands there, to climb
 * or go under (the test planet's: src/tuner/character). `stands`: what he only bumps into and is hidden by (the DHD:
 * lib/dhd/place.ts).
 */
export function groundOf(input: {
  gate: GateBox;
  footing: Footing;
  view: { width: number; height: number };
  edge?: readonly (readonly [number, number])[];
  land?: readonly (readonly [number, number])[];
  props?: Props | null;
  stands?: { block: Solid; cover: Cover } | null;
}): Ground {
  const { gate, footing, view, edge, land, props, stands } = input;
  const eye = eyeOf(gate, footing);
  const raised = footing === 'ramp';
  // Where the near ground's edge lies: at the foot of the platform's face, or along the buried ring.
  const line = raised ? PLATFORM.landing : 0;
  const k = scaleAt(eye, line);
  const flat = footing === 'floor' || footing === 'sgc' || !edge || edge.length < 2;
  /** How far above or below the level the ground is along its edge. */
  const along = (x: number) => (flat ? 0 : eye.eye - (lineAt(edge, eye.cx + x * k) + UNDER_EDGE - eye.horizon) / k);
  const earth = (x: number, z: number) => {
    if (flat) return 0;
    const t = Math.min(1, Math.max(0, (z - line) / ROLLS));
    return along(x) * (1 - t * t * (3 - 2 * t));
  };
  const back = (x: number) => {
    if (flat || !raised) return RING_FRONT;
    // Beside the platform, as far as ground is drawn behind the near ground's edge.
    const px = eye.cx + x * k;
    const top = (land && land.length > 1 ? Math.min(lineAt(edge, px), lineAt(land, px)) : lineAt(edge, px)) + UNDER_EDGE;
    const z = eye.distance - ((eye.eye - along(x)) * eye.focal) / Math.max(1, top - eye.horizon);
    return Math.max(RING_FRONT, Math.min(line, z));
  };
  // The land's ground behind that: as far as it is drawn (a wide window shows more of it further off).
  const drawn = (x: number) => {
    if (flat) return -10;
    if (!land || land.length < 2) return line || RING_FRONT;
    let z = line;
    for (let i = 0; i < 3; i++) {
      const px = eye.cx + x * scaleAt(eye, z);
      const top = Math.min(lineAt(edge, px), lineAt(land, px)) + UNDER_EDGE;
      z = Math.max(-10, Math.min(line || RING_FRONT, eye.distance - ((eye.eye - along(x)) * eye.focal) / Math.max(1, top - eye.horizon)));
    }
    return z;
  };
  const standing = raised ? platform() : footing === 'sgc' ? ramp() : NOTHING;
  const g: Ground = { eye, footing, raised: gate.raised ?? 0, view, free: false, ...(props ? withProps(standing, props) : standing), earth, back, line, drawn, round: footing === 'buried' };
  if (stands) {
    g.blocks = [...g.blocks, stands.block];
    g.cover = g.cover ? both(g.cover, stands.cover) : stands.cover;
  }
  if (raised || footing === 'sgc') {
    const past = (raised ? PLATFORM.width / 2 : BASE.to) + RADIUS + 0.1;
    g.round = sidesAt(g, 0)[1] >= past && [-past, past].some((x) => drawn(x) < -2);
  }
  return g;
}

/** Whether someone there is behind the gate (not on his way through it). */
export const isBehind = (p: { x: number; z: number }) => p.z < 0 && !(Math.abs(p.x) <= OPENING + 0.01 && p.z >= THROUGH - 0.01);

/** How far back he may go at `x`, his feet at `y`: a few metres behind the gate, where there is ground; on a platform, off its back only where there is some. */
export function farAt(g: Ground, x: number, y: number): number {
  const far = Math.max(FARTHEST, g.drawn(x));
  return g.footing === 'ramp' && y > PLATFORM.height / 2 ? (far < -2 ? far : -1.25) : far;
}

export const topOf = (s: Solid, z: number) => s.top0 + ((s.top1 - s.top0) * Math.min(1, Math.max(0, (z - s.z0) / (s.z1 - s.z0))));

/**
 * Where a place is against a solid's outline (its box, or its `poly`): whether it is within it; the nearest point of its edge; the way out of it there, a unit
 * way (from within: through its nearest side).
 */
export function edgeOf(s: Solid, x: number, z: number): { within: boolean; x: number; z: number; nx: number; nz: number } {
  const p = s.poly;
  if (!p) {
    const within = x > s.x0 && x < s.x1 && z > s.z0 && z < s.z1;
    if (within) {
      const [d, nx, nz] = [[x - s.x0, -1, 0], [s.x1 - x, 1, 0], [z - s.z0, 0, -1], [s.z1 - z, 0, 1]].sort((a, b) => a[0]! - b[0]!)[0]!;
      return { within, x: x + nx! * d!, z: z + nz! * d!, nx: nx!, nz: nz! };
    }
    const [ex, ez] = [Math.min(s.x1, Math.max(s.x0, x)), Math.min(s.z1, Math.max(s.z0, z))];
    const off = Math.hypot(x - ex, z - ez) || 1;
    return { within, x: ex, z: ez, nx: (x - ex) / off, nz: (z - ez) / off };
  }
  // (Which way round it goes: its area's sign.)
  let area = 0;
  for (let i = 0; i < p.length; i += 2) area += p[i]! * p[(i + 3) % p.length]! - p[(i + 2) % p.length]! * p[i + 1]!;
  const turn = area < 0 ? -1 : 1;
  let [within, best, bx, bz, bnx, bnz] = [true, Infinity, x, z, 0, 0];
  for (let i = 0; i < p.length; i += 2) {
    const [ax, az, cx, cz] = [p[i]!, p[i + 1]!, p[(i + 2) % p.length]!, p[(i + 3) % p.length]!];
    const [ex, ez] = [cx - ax, cz - az];
    const long = ex * ex + ez * ez || 1e-12;
    if (turn * (ex * (z - az) - ez * (x - ax)) < 0) within = false;
    const t = Math.min(1, Math.max(0, ((x - ax) * ex + (z - az) * ez) / long));
    const [qx, qz] = [ax + ex * t, az + ez * t];
    const d = Math.hypot(x - qx, z - qz);
    if (d < best) {
      const k = 1 / Math.sqrt(long);
      [best, bx, bz, bnx, bnz] = [d, qx, qz, turn * ez * k, -turn * ex * k];
    }
  }
  if (within) return { within, x: bx, z: bz, nx: bnx, nz: bnz };
  return { within, x: bx, z: bz, nx: (x - bx) / (best || 1), nz: (z - bz) / (best || 1) };
}
/** So far within a rock's edge its top is what stands in his way from outside it, m: a steep side stops him, a low slab is stepped onto. */
const WITHIN_EDGE = 0.12;
/** A solid's top near a place, as he meets it there: over it, where he is; from outside, a little within its edge; a box's as before. */
export function topNear(s: Solid, x: number, z: number): number {
  if (!s.poly) return topOf(s, Math.min(s.z1, Math.max(s.z0, z)));
  if (!s.surface) return s.top0;
  const e = edgeOf(s, x, z);
  const top = e.within ? s.surface(x, z) : s.surface(e.x - e.nx * WITHIN_EDGE, e.z - e.nz * WITHIN_EDGE);
  return Number.isFinite(top) ? top : s.top0;
}
const over = (s: Solid, x: number, z: number) => x >= s.x0 && x <= s.x1 && z >= s.z0 && z <= s.z1;

/** What is under a place: the highest surface there no higher than `reach` (the ground, at least). */
export function surfaceAt(g: Ground, x: number, z: number, reach = Infinity): number {
  let y = g.earth(x, z);
  for (const s of g.solids) {
    if (!over(s, x, z)) continue;
    const top = topOf(s, z);
    if (top <= reach && top > y) y = top;
  }
  return y;
}

/** How much what is under a place rises a metre, to the right and towards the viewer. */
export type Grade = readonly [x: number, z: number];
export const LEVEL: Grade = [0, 0];
const APART = 0.12;
export function gradeAt(g: Ground, x: number, z: number, reach = Infinity): Grade {
  let y = g.earth(x, z);
  let grade: Grade | null = null;
  for (const s of g.solids) {
    if (!over(s, x, z)) continue;
    const top = topOf(s, z);
    if (top > reach || top <= y) continue;
    y = top;
    grade = s.top0 === s.top1 ? LEVEL : [0, (s.top1 - s.top0) / (s.z1 - s.z0)];
  }
  return grade ?? [(g.earth(x + APART, z) - g.earth(x - APART, z)) / (2 * APART), (g.earth(x, z + APART) - g.earth(x, z - APART)) / (2 * APART)];
}

/** The underside of the lowest thing over someone whose feet are at `y`, if it hangs over any of the room he takes. */
export function ceilingAt(g: Ground, x: number, z: number, y: number, room = RADIUS * 0.8): number {
  let low = Infinity;
  for (const s of g.blocks) if (s.low !== undefined && s.low > y + DUCK * 0.75 && x > s.x0 - room && x < s.x1 + room && z > s.z0 - room && z < s.z1 + room) low = Math.min(low, s.low);
  return low;
}

/** Whether a solid stands in the way of someone whose feet are at `y`, `tall` m: higher than he steps on (`step`: `stepOf`), lower than his head. */
export const inWay = (s: Solid, z: number, y: number, tall: number, step = STEP) => topOf(s, Math.min(s.z1, Math.max(s.z0, z))) > y + step && (s.low === undefined || s.low < y + tall);
/** The same at a place, whatever its outline (topNear). */
export const inWayAt = (s: Solid, x: number, z: number, y: number, tall: number, step = STEP) => topNear(s, x, z) > y + step && (s.low === undefined || s.low < y + tall);

/** How far to each side of him the ground he goes over counts, m. */
const AROUND = 0.3;
/**
 * What carries him, how high, going `way` (a unit way): the ground's mean height just before and behind him, so that steps
 * of any kind are a slope to his hips; what he would have to jump onto or fall from doesn't count.
 */
export function carriedAt(g: Ground, x: number, z: number, y: number, way: { x: number; z: number }): number {
  if (!g.solids.length) return y;
  let sum = 0;
  for (const side of [-1, 1]) {
    let at = y;
    for (let i = 1; i <= 4; i++) {
      const d = (side * AROUND * i) / 4;
      const next = surfaceAt(g, x + way.x * d, z + way.z * d, at + STEP);
      if (Math.abs(next - at) <= STEP) at = next;
      sum += at * (i === 4 ? 0.5 : 1);
    }
  }
  return (sum + y) / 8;
}
/** How steep the steps are there, going `way`: 0 a slope or a single step, which he takes as he goes, 1 stairs. */
export function steepAt(g: Ground, x: number, z: number, y: number, way: { x: number; z: number }): number {
  if (!g.solids.length) return 0;
  let up = y;
  let from = y;
  for (let i = 1; i <= 3; i++) {
    const [a, b] = [surfaceAt(g, x + way.x * 0.15 * i, z + way.z * 0.15 * i, up + STEP), surfaceAt(g, x - way.x * 0.15 * i, z - way.z * 0.15 * i, from + STEP)];
    if (Math.abs(a - up) <= STEP) up = a;
    if (Math.abs(b - from) <= STEP) from = b;
  }
  return Math.min(1, Math.max(0, (Math.abs(up - from) / 0.9 - 0.24) / 0.16));
}

/** The same ground, as far as any screen shows it. */
export const boundless = (g: Ground): Ground => ({ ...g, free: true, round: g.footing !== 'floor' });

const sized = new WeakMap<Ground, { size: number; ground: Ground }>();
/** What is underfoot as someone `size` times as tall as the average man meets it, lengths in shares of their own size: to them it is that much bigger. */
export function groundFor(g: Ground, size: number): Ground {
  if (size === 1) return g;
  const had = sized.get(g);
  if (had?.size === size) return had.ground;
  const k = 1 / size;
  const solid = (s: Solid): Solid => ({
    x0: s.x0 * k, x1: s.x1 * k, z0: s.z0 * k, z1: s.z1 * k, top0: s.top0 * k, top1: s.top1 * k, ...(s.low === undefined ? {} : { low: s.low * k }),
    ...(s.poly ? { poly: s.poly.map((v) => v * k) } : {}), ...(s.surface ? { surface: (x: number, z: number) => s.surface!(x * size, z * size) * k } : {}),
  });
  const ground: Ground = { ...g, solids: g.solids.map(solid), blocks: g.blocks.map(solid), earth: (x, z) => g.earth(x * size, z * size) * k, back: (x) => g.back(x * size) * k, line: g.line * k, drawn: (x) => g.drawn(x * size) * k };
  sized.set(g, { size, ground });
  return ground;
}

/** How far to each side he may go at `z`: to the screen's sides. */
export function sidesAt(g: Ground, z: number): [number, number] {
  if (g.free) return [-60, 60];
  const k = scaleAt(g.eye, z);
  const left = -g.eye.cx / k + SIDE;
  const right = (g.view.width - g.eye.cx) / k - SIDE;
  return left <= right ? [left, right] : [(left + right) / 2, (left + right) / 2];
}

/** Whether feet at a place are above the bottom of the screen. */
export const onScreen = (g: Ground, p: Place) => g.eye.distance - p.z >= NEAREST && (g.free || seen(g.eye, p).y <= g.view.height - BOTTOM);

/**
 * The nearest place to (x, z) where he can stand, on whatever is highest there: inside the screen's sides, in front of
 * the gate, his feet above the bottom of the screen (moved back towards the gate until they are; in a window so low
 * that the ground beside the gate is under it, up in front of the gate).
 */
export function standAt(g: Ground, x: number, z: number): Place {
  let at = Math.min(z, g.eye.distance - NEAREST);
  const place = (): Place => {
    const [left, right] = sidesAt(g, at);
    const px = Math.min(right, Math.max(left, x));
    return { x: px, y: surfaceAt(g, px, at), z: at };
  };
  let p = place();
  // (The landing is as far back as it goes; beside it, the ground ends a little nearer.)
  const last = (q: Place) => backAt(g, q.x, q.y);
  while (!onScreen(g, p) && at > last(p)) {
    at -= 0.05;
    p = place();
  }
  if (at < last(p)) {
    at = last(p);
    p = place();
  }
  if (x !== 0 && g.solids.length && !onScreen(g, p)) {
    const up = standAt(g, 0, z);
    if (onScreen(g, up)) return up;
  }
  return p;
}

/** How near the gate's plane he may stand at `x`, his feet at `y`: the ring's front on the landing, else the ground's edge. */
export const backAt = (g: Ground, x: number, y: number) => (g.footing === 'ramp' && y > PLATFORM.height / 2 ? RING_FRONT : g.back(x));
