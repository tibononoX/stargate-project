// The look of the land round one, keyed by the planet, not by the chart (docs/PLANET_TERRAIN_PLAN.md phase 6): its woods, its grass's patterns, the
// near ground's earth, the far land's tones and the cloud shadows on it are noises in space of the planet's point under a place, P = R (d - UP) (d its
// way in the gate's frame), the same wherever the chart is centred and whoever looks. Each its own lattice, turned its own way and spread as the
// flat noise was (relief.ts SPREAD: the owner's thresholds keep their meaning). The graphics card reads them from the eye's point, whose cells the
// processor works out in doubles each beat (`lookCells`, the uniforms u_lookCell and u_lookIn), each place's step from it in small numbers. Pure.
import { noise3, TURN_MATRICES, type V3 } from './globeMap.ts';
import { SPREAD } from './relief.ts';
import { SALTS } from './salts.ts';

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));

/** Each noise of the look: its size, m, and its seed (those of the flat noises they replace, where there was one). */
export const LOOKS = {
  // The woods (turf.ts woodsAt, land.ts wood): wooded country, groves and glades.
  broad: [420, 90],
  broad2: [150, 91],
  close: [38, 5],
  close2: [15, 6],
  // The grass (turf.ts turfAt): ragged, bare, tall, dry.
  ragged: [1.9, 33],
  bare: [6.3, 32],
  tall: [7, 34],
  dry: [13, 31],
  dry2: [3.7, 35],
  // The near ground's earth and the wood's floor (glTrial.ts nearGround).
  earth: [4.3, 37],
  floor: [5.1, 38],
  // The far land (glTrial.ts farLand; its groves and rough the planet's far tones' too, globeGlsl.ts groundAt): its trees' tops, groves, grass,
  // how rough, its rock's bands.
  tops: [11, 41],
  tops2: [5, 42],
  groves: [60, 43],
  tint: [47, 44],
  rough: [900, 45],
  rough2: [230, 46],
  stone: [190, 47],
  // The clouds' shadows (glsl.ts cloudsAt); the planet's own country (globeGlsl.ts groundAt); the gusts over the grass (turf.ts).
  clouds: [520, 71],
  clouds2: [190, 72],
  country: [26000, 97],
  country2: [7300, 98],
  gust: [9, 36],
  // Its covers' choosing field (cover.ts; docs/LAND_UP_CLOSE_PLAN.md phase 3): three sizes, each its own lattice.
  choice: [3000, SALTS.choice],
  choice2: [800, SALTS.choice],
  choice3: [190, SALTS.choice],
  // What lies and grows among the trees (thingPlaces.ts): stony ground, beds of ferns, tall tufts; drifts of each of three flowers, ragged at their edges. (The last:
  // only what places them reads them.)
  stony: [26, 8],
  ferns: [9, 41],
  tufts: [7, 10],
  drift: [11, 43],
  drift2: [11, 44],
  drift3: [11, 45],
  ragged2: [3, 52],
  ragged3: [3, 53],
  ragged4: [3, 54],
  // The patches fire keeps open between a savanna's grass and its trees (the plants' patches' salt: docs/biomes-plan/05, phase 3).
  fire: [700, SALTS.patches],
} as const;
export type Look = keyof typeof LOOKS;
/**
 * When the planet's own country (`country`, `country2`: its sand's two tones, how its borders wander) goes to its mean, by how big a pixel is of a patch of it: begun at a
 * twelfth, gone at some three and a half pixels a patch. Kept to one pixel a patch as the other noises are, it was specks all over every desert seen from far up (2026-12-13).
 */
export const COUNTRY_GOES = [0.08, 0.28] as const;
const NAMES = Object.keys(LOOKS) as Look[];
/** Which of the map's turns the first takes (relief.ts takes 3 to 16), each the next, round again. */
const TURN = 17;
const SCALED = NAMES.map((name, i) => TURN_MATRICES[(TURN + i) % TURN_MATRICES.length]!.map((v) => v / LOOKS[name][0]));
const at = (p: V3, i: number): V3 => {
  const m = SCALED[i]!;
  return [m[0]! * p[0] + m[1]! * p[1] + m[2]! * p[2], m[3]! * p[0] + m[4]! * p[1] + m[5]! * p[2], m[6]! * p[0] + m[7]! * p[1] + m[8]! * p[2]];
};

/** The planet's point under the way d (the gate's frame), on a planet of that radius, m: where the look is read. */
export const lookPoint = (d: V3, radius: number): V3 => [radius * d[0], radius * (d[1] - 1), radius * d[2]];
/** A noise of the look at a point, 0 to 1 about. */
export function lookAt(p: V3, name: Look): number {
  const i = NAMES.indexOf(name);
  const q = at(p, i);
  return 0.5 + SPREAD * (noise3(q[0], q[1], q[2], LOOKS[name][1]) - 0.5);
}
/** Each noise's whole cell at a point and its place in it (the eye's, for the graphics card: u_lookCell, u_lookIn), 3 numbers each. */
export function lookCells(p: V3, cell: Int32Array, inside: Float32Array): void {
  for (let i = 0; i < NAMES.length; i++) {
    const q = at(p, i);
    for (let k = 0; k < 3; k++) {
      const whole = Math.floor(q[k]!);
      cell[3 * i + k] = whole;
      inside[3 * i + k] = q[k]! - whole;
    }
  }
}
export const LOOK_COUNT = NAMES.length;

const scaled = (i: number) => {
  const m = SCALED[i]!;
  return `mat3(${[0, 3, 6, 1, 4, 7, 2, 5, 8].map((k) => m[k]!.toPrecision(9)).join(', ')})`;
};
/** GLSL: a noise of the look at a step q (m, the gate's frame) from the eye's point. */
export const look = (name: Look, q: string) => `lookAt_(${NAMES.indexOf(name)}, LOOK${NAMES.indexOf(name)}_, ${q}, ${LOOKS[name][1]})`;
/** Its size, as GLSL. */
export const lookSize = (name: Look) => f(LOOKS[name][0]);
/**
 * GLSL, once a shader (guarded): the eye's cells (per beat, glTrial.ts), the eye's frame on the planet (its chart's x, up and z there, the gate's
 * frame, by columns) and where it is on the chart (u_lookEye), the lattices; \`qAt\`: a place of the chart as a step from the eye's point (as flat as the land is
 * round one: millimetres off at a few hundred metres, the same each beat). \`u_unrolled\`: how far the chart has moved since the gate's own, along
 * its own axes (globe.ts origin), so that what goes by the chart's x and z, the grass's gusts, never jumps as it moves.
 */
export const LOOK_GLSL = `
#ifndef LOOK_GLSL_
#define LOOK_GLSL_
uniform ivec3 u_lookCell[${NAMES.length}];
uniform vec3 u_lookIn[${NAMES.length}];
uniform mat3 u_eyeAxes;
uniform vec2 u_lookEye;
uniform vec2 u_unrolled;
${NAMES.map((_, i) => `const mat3 LOOK${i}_ = ${scaled(i)};`).join('\n')}
float lookHash_(ivec3 i, int n) {
  uint h = (uint(i.x) * 374761393u) ^ (uint(i.y) * 668265263u) ^ (uint(i.z) * 2246822519u) ^ (uint(n) * 1274126177u);
  h = (h ^ (h >> 13)) * 1103515245u;
  return float(h ^ (h >> 16)) / 4294967296.0;
}
float lookAt_(int i, mat3 m, vec3 q, int n) {
  vec3 p = u_lookIn[i] + m * q;
  vec3 cell = floor(p);
  ivec3 c = u_lookCell[i] + ivec3(cell);
  vec3 f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  vec4 a = vec4(lookHash_(c, n), lookHash_(c + ivec3(1, 0, 0), n), lookHash_(c + ivec3(0, 1, 0), n), lookHash_(c + ivec3(1, 1, 0), n));
  vec4 b = vec4(lookHash_(c + ivec3(0, 0, 1), n), lookHash_(c + ivec3(1, 0, 1), n), lookHash_(c + ivec3(0, 1, 1), n), lookHash_(c + ivec3(1, 1, 1), n));
  a = mix(a, b, f.z);
  return 0.5 + ${f(SPREAD)} * (mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y) - 0.5);
}
vec3 qAt(vec2 p) {
  vec2 d = p - u_lookEye;
  return u_eyeAxes * vec3(d.x, -dot(d, d) / ${f(2 * 7.5e6)} /* (any planet's radius will do: millimetres) */, d.y);
}
#endif
`;

/** A noise in space of that size (m) and seed at a point, 0 to 1 about, turned and spread as the look's (the processor's alone: land.ts's odds). */
export function spaceNoise(p: V3, size: number, n: number): number {
  const m = TURN_MATRICES[n % TURN_MATRICES.length]!;
  const [x, y, z] = [(m[0]! * p[0] + m[1]! * p[1] + m[2]! * p[2]) / size, (m[3]! * p[0] + m[4]! * p[1] + m[5]! * p[2]) / size, (m[6]! * p[0] + m[7]! * p[1] + m[8]! * p[2]) / size];
  return 0.5 + SPREAD * (noise3(x, y, z, n) - 0.5);
}
