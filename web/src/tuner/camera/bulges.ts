// The ground pushed up round what has stood in it a long time (docs/land-up-close-plan/16-the-ground-in-relief.md, phase 1; the owner, 2026-12-13: "make a
// 'bulge' around it to show it's well anchored inside the ground", then "smaller, and procedural so it changes for every world"): a low berm along each of the
// gate's legs where its ring goes into the ground, little of it inside the ring, a low mound round the DHD's feet; highest against them, gone within a few
// decimetres, ragged. Each world its own (`bulgesFor`, from its seed), handed to the shaders in the world's block (worldGlsl.ts), never in their text.
// Seen in depth, not moved (the owner, 2026-12-13: "pure displacement should be avoided as it tanks framerate"): the land's pixels follow the view through
// it as through their textures' relief (glTrial.ts GROUND_LAY, raised over the ground); the land, one's feet and the grass stay where they were.
// The same bits on the card as here (integer noise). Pure but for this world's seed; tested (test/bulges.test.ts).
import { seededRandom } from '@stargate/shared';
import { centreOf } from '../../lib/gateShine.ts';
import { BAND, RADIUS, RAISED, RISE } from '../../lib/gate3d/layout.ts';
import { SEED, onWorld } from './planet.ts';
import { feetAt } from '../../lib/dhd/mesh.ts';
import { toWorld } from '../../lib/dhd/place.ts';
import { WORLD_GLSL } from './worldGlsl.ts';

/** Where the DHD stands, m from the gate, and its turn (gateWorld.ts DHD_AT, its height the land's there). */
export const DHD_SPOT = { x: -4.1, z: 4.6, turn: 0.35 } as const;
/** The line round its feet on the ground, m from the gate (lib/dhd/mesh.ts feetAt, turned as it stands: place.ts toWorld). */
export const DHD_FEET: readonly (readonly [number, number])[] = Array.from({ length: 12 }, (_, i) => {
  const [x, , z] = toWorld({ ...DHD_SPOT, y: 0 }, feetAt((i / 12) * 2 * Math.PI));
  return [x, z] as const;
});
/** Which way round that line goes (1: anticlockwise in x, z), by its area. */
const FEET_WAY = Math.sign(DHD_FEET.reduce((s, [x, z], i) => s + x * DHD_FEET[(i + 1) % 12]![1] - DHD_FEET[(i + 1) % 12]![0] * z, 0));
/** How far outside the line round the DHD's feet a place is, m (0 within it). */
export function offFeet(x: number, z: number): number {
  let [d, inside] = [Infinity, true];
  for (let i = 0; i < 12; i++) {
    const [ax, az] = DHD_FEET[i]!;
    const [bx, bz] = DHD_FEET[(i + 1) % 12]!;
    const [ex, ez, wx, wz] = [bx - ax, bz - az, x - ax, z - az];
    const t = Math.min(1, Math.max(0, (wx * ex + wz * ez) / (ex * ex + ez * ez)));
    d = Math.min(d, Math.hypot(wx - ex * t, wz - ez * t));
    if ((ex * wz - ez * wx) * FEET_WAY < 0) inside = false;
  }
  return inside ? 0 : d;
}
/**
 * The shade where the ground meets the gate's legs and the DHD's feet (the owner, 2026-12-13: the ground to the gate and the DHD to be improved): so dark against
 * them, fading over so far, m, and the more over so far; the DHD's so much of the gate's (lit by more of the sky round it).
 */
export const CONTACT = { dark: 0.55, near: 0.035, more: 0.25, far: 0.16, dhd: 0.85 } as const;
/** How shut in the ground is there by the legs and the feet, 0 to 1 (CONTACT; CONTACT_GLSL contactAt's). */
export function contactAt(x: number, z: number): number {
  const dz = Math.max(0, Math.abs(z) - LEGS.thick);
  const leg = Math.min(...[-1, 1].map((side) => Math.hypot(Math.max(0, LEGS.from - side * x, side * x - LEGS.to), dz)));
  const shade = (d: number) => Math.min(1, Math.exp(-d / CONTACT.near) + CONTACT.more * Math.exp(-d / CONTACT.far));
  return Math.max(shade(leg), CONTACT.dhd * shade(offFeet(x, z)));
}

/** Where the gate's ring goes into the ground (its middle `centreOf`'s over it): how far out each leg begins and ends along x, m; how thick, m, either side. */
const CENTRE = centreOf('buried', RAISED);
export const LEGS = {
  from: Math.sqrt(Math.max(0, (RADIUS * BAND.opening) ** 2 - CENTRE ** 2)),
  to: Math.sqrt(Math.max(0, (RADIUS * BAND.outer) ** 2 - CENTRE ** 2)),
  thick: RADIUS * RISE.edge,
};

/**
 * A world's bulges: how high each is against what it is pushed up round, m; how wide (its height down to a third so far off), m; how ragged (a share of its
 * height, in shapes so wide, m); how many times narrower it is inside the ring than out; how much higher on the ring's one face than the other (a share);
 * where its noise is read.
 */
export type Bulges = { gate: { high: number; wide: number }; dhd: { high: number; wide: number }; ragged: number; shapes: number; inside: number; lean: number; shift: number };
/** What a world's are drawn from, each between its two. */
export const BULGE_RANGE = {
  gateHigh: [0.025, 0.07],
  gateWide: [0.06, 0.13],
  dhdHigh: [0.015, 0.045],
  dhdWide: [0.05, 0.1],
  ragged: [0.3, 0.7],
  shapes: [0.1, 0.25],
  inside: [3, 6],
  lean: [-0.35, 0.35],
} as const;
export function bulgesFor(seed: number): Bulges {
  const random = seededRandom(seed, 0xb01e);
  const pick = ([a, b]: readonly [number, number]) => a + (b - a) * random();
  const R = BULGE_RANGE;
  return {
    gate: { high: pick(R.gateHigh), wide: pick(R.gateWide) },
    dhd: { high: pick(R.dhdHigh), wide: pick(R.dhdWide) },
    ragged: pick(R.ragged),
    shapes: pick(R.shapes),
    inside: pick(R.inside),
    lean: pick(R.lean),
    shift: Math.floor(1000 * random()),
  };
}
/** This world's. */
export let BULGES = bulgesFor(SEED);
// (Made again for another world placed in this one's stead: planet.ts setWorld, docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(
  () => void (BULGES = bulgesFor(SEED)),
  () => ((was) => () => void (BULGES = was))(BULGES),
);
/** As the world's block holds them (worldBlock.ts): bulge_, bulgeLook_, bulgeShift_. */
export const bulgeNumbers = (b: Bulges = BULGES) => ({
  bulge_: [b.gate.high, b.gate.wide, b.dhd.high, b.dhd.wide],
  bulgeLook_: [b.ragged, b.shapes, b.inside, b.lean],
  bulgeShift_: b.shift,
});

/** Where any of it may be on any world: so far round these places, m from the gate (the land's pixels follow the view over the ground only there). */
export const BULGE_REACH = [
  { x: 0, z: 0, r: LEGS.to + 3 * BULGE_RANGE.gateWide[1] + 0.1 },
  { x: DHD_SPOT.x, z: DHD_SPOT.z, r: Math.max(...DHD_FEET.map(([x, z]) => Math.hypot(x - DHD_SPOT.x, z - DHD_SPOT.z))) + 3 * BULGE_RANGE.dhdWide[1] + 0.1 },
] as const;

/** A number of a lattice point, 0 to 1: the same in GLSL (`BULGES_GLSL` bulgeOne), bit for bit before its last division. */
function one(i: number, j: number): number {
  let h = (Math.imul(i, 374761393) ^ Math.imul(j, 668265263) ^ 0x2545f491) >>> 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
/** Smooth noise, 0 to 1, in shapes `size` m wide, read so many shapes along. */
function smooth(x: number, z: number, size: number, shift: number): number {
  const [u, v] = [x / size + shift, z / size + shift];
  const [i, j] = [Math.floor(u), Math.floor(v)];
  let [fu, fv] = [u - i, v - j];
  [fu, fv] = [fu * fu * (3 - 2 * fu), fv * fv * (3 - 2 * fv)];
  const a = one(i, j) + (one(i + 1, j) - one(i, j)) * fu;
  const b = one(i, j + 1) + (one(i + 1, j + 1) - one(i, j + 1)) * fu;
  return a + (b - a) * fv;
}
const bump = (d: number, wide: number) => (d > 3 * wide ? 0 : Math.exp(-((d / wide) ** 2)));

/** How much the ground is pushed up at (x, z), m from the gate, m, on a world with these. */
export function bulgeAt(x: number, z: number, b: Bulges = BULGES): number {
  if (BULGE_REACH.every((r) => Math.hypot(x - r.x, z - r.z) > r.r)) return 0;
  const ragged = 1 + b.ragged * (smooth(x, z, b.shapes, b.shift) - 0.5);
  // (Each leg: how far outside its foot on the ground; inside the ring, so many times nearer.)
  const dz = Math.max(0, Math.abs(z) - LEGS.thick);
  const lean = 1 + b.lean * Math.sign(z);
  let most = 0;
  for (const side of [-1, 1]) {
    const dx = Math.max(0, b.inside * (LEGS.from - side * x), side * x - LEGS.to);
    most = Math.max(most, b.gate.high * lean * bump(Math.hypot(dx, dz), b.gate.wide));
  }
  most = Math.max(most, b.dhd.high * bump(offFeet(x, z), b.dhd.wide));
  return most * ragged;
}

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(+n.toFixed(6)));

/** GLSL: `bulgeAt(xz)`, `bulgeAt`'s, xz m from the gate, this world's from its block. */
export const BULGES_GLSL = `${WORLD_GLSL}
float bulgeOne(int i, int j) {
  uint h = (uint(i) * 374761393u) ^ (uint(j) * 668265263u) ^ 0x2545f491u;
  h = (h ^ (h >> 13u)) * 1274126177u;
  return float(h ^ (h >> 16u)) / 4294967296.0;
}
float bulgeSmooth(vec2 p, float size) {
  vec2 u = p / size + bulgeShift_;
  vec2 i = floor(u);
  vec2 fr = u - i;
  fr = fr * fr * (3.0 - 2.0 * fr);
  ivec2 k = ivec2(i);
  float a = mix(bulgeOne(k.x, k.y), bulgeOne(k.x + 1, k.y), fr.x);
  float b = mix(bulgeOne(k.x, k.y + 1), bulgeOne(k.x + 1, k.y + 1), fr.x);
  return mix(a, b, fr.y);
}
float bulgeBump(float d, float wide) { return d > 3.0 * wide ? 0.0 : exp(-(d / wide) * (d / wide)); }
const vec2 DHD_FEET[12] = vec2[12](${DHD_FEET.map(([x, z]) => `vec2(${f(x)}, ${f(z)})`).join(', ')});
float offFeet(vec2 p) {
  float d = 1e9;
  bool inside = true;
  for (int i = 0; i < 12; i++) {
    vec2 a = DHD_FEET[i];
    vec2 e = DHD_FEET[(i + 1) % 12] - a;
    vec2 w = p - a;
    float t = clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    d = min(d, length(w - e * t));
    if ((e.x * w.y - e.y * w.x) * ${f(FEET_WAY)} < 0.0) inside = false;
  }
  return inside ? 0.0 : d;
}
float contactShade(float d) { return min(1.0, exp(-d / ${f(CONTACT.near)}) + ${f(CONTACT.more)} * exp(-d / ${f(CONTACT.far)})); }
float contactAt(vec2 p) {
  if (length(p) > ${f(BULGE_REACH[0].r)} && length(p - vec2(${f(BULGE_REACH[1].x)}, ${f(BULGE_REACH[1].z)})) > ${f(BULGE_REACH[1].r)}) return 0.0;
  float dz = max(0.0, abs(p.y) - ${f(LEGS.thick)});
  float leg = min(length(vec2(max(0.0, max(${f(LEGS.from)} + p.x, -p.x - ${f(LEGS.to)})), dz)), length(vec2(max(0.0, max(${f(LEGS.from)} - p.x, p.x - ${f(LEGS.to)})), dz)));
  return max(contactShade(leg), ${f(CONTACT.dhd)} * contactShade(offFeet(p)));
}
float bulgeAt(vec2 p) {
  if (length(p) > ${f(BULGE_REACH[0].r)} && length(p - vec2(${f(BULGE_REACH[1].x)}, ${f(BULGE_REACH[1].z)})) > ${f(BULGE_REACH[1].r)}) return 0.0;
  float ragged = 1.0 + bulgeLook_.x * (bulgeSmooth(p, bulgeLook_.y) - 0.5);
  float dz = max(0.0, abs(p.y) - ${f(LEGS.thick)});
  float lean = 1.0 + bulgeLook_.w * sign(p.y);
  float most = 0.0;
  for (int s = 0; s < 2; s++) {
    float side = s == 0 ? -1.0 : 1.0;
    float dx = max(0.0, max(bulgeLook_.z * (${f(LEGS.from)} - side * p.x), side * p.x - ${f(LEGS.to)}));
    most = max(most, bulge_.x * lean * bulgeBump(length(vec2(dx, dz)), bulge_.y));
  }
  most = max(most, bulge_.z * bulgeBump(offFeet(p), bulge_.w));
  return most * ragged;
}`;
