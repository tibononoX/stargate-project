// The trial's own relief (its hills, uplands, massifs and finest bumps: land.ts ownAt), read in space on the planet's sphere, not on the gate's flat
// chart (docs/PLANET_TERRAIN_PLAN.md phase 6): of the point Q = R (d - UP) + OWN_AT under a place, d its way in the gate's frame (the planet's own,
// fixed for each world), R the planet's radius: the gate stands at OWN_AT whatever the world's size, its relief the same round every gate. Each size
// of noise has its own lattice, turned its own way (a plane along a lattice's axes is a smoother land), its values spread back to the flat noise's
// (`SPREAD`): the owner's numbers keep their meaning, only where the land lies changed. The graphics card reads it from a point whose cells the
// processor worked out in doubles (`cellsOf`, the uniforms u_cell and u_in), each place's step from it in small numbers: the same land. Pure.
import { noise3, TURN_MATRICES, type V3 } from './globeMap.ts';

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));

/** How much more the flat noise varies than a plane through the noise in space: 0.2145 against 0.1849 (each over 400,000 places, 2026-12-10). */
export const SPREAD = 1.16;
/** Its ridges' mean, so spread (the flat noise's was 0.643). */
export const RIDGED = 0.648;
/** Its noises' sizes, m, each its own lattice: its finest bumps (4), hills (3), the warp its uplands and massifs are read through, uplands (2), massifs (4). */
export const LATTICES = [130, 47, 13, 3, 1900, 620, 210, 3900, 9000, 3700, 5200, 2100, 860, 340] as const;
/** Which of the map's turns its first lattice takes, each the next (globeMap.ts TURN_MATRICES: any will do, each its own). */
const TURN = 3;
/** Each lattice's turn over its size: from a point (m) to its lattice's. */
const SCALED = LATTICES.map((size, i) => TURN_MATRICES[TURN + i]!.map((v) => v / size));
const at = (q: V3, i: number): V3 => {
  const m = SCALED[i]!;
  return [m[0]! * q[0] + m[1]! * q[1] + m[2]! * q[2], m[3]! * q[0] + m[4]! * q[1] + m[5]! * q[2], m[6]! * q[0] + m[7]! * q[1] + m[8]! * q[2]];
};
/** A lattice's noise at a point, 0 to 1 about (spread as the flat noise is). */
const soft = (q: V3, i: number, n: number) => {
  const p = at(q, i);
  return 0.5 + SPREAD * (noise3(p[0], p[1], p[2], n) - 0.5);
};
/** Its ridges: sharp crests. */
const crest = (q: V3, i: number, n: number) => 1 - Math.abs(2 * soft(q, i, n) - 1);

/**
 * Where in its pattern the gate stands, m (the owner, 2026-12-10: "make the gate spawn on max -/+1 degree slope"): found by web/scripts/ownSearch.ts,
 * where its three parts are gentlest at once within 20 m of it. Nothing of the land bent: the gate stands elsewhere on the same land.
 */
export const OWN_AT: V3 = [38962.22, -9259.59, -13103.65];

/** The point under the way d (the gate's frame) on a planet of that radius (m), where its relief is read. */
export const pointOf = (d: V3, radius: number): V3 => [radius * d[0] + OWN_AT[0], radius * (d[1] - 1) + OWN_AT[1], radius * d[2] + OWN_AT[2]];
/** The same for a place of the flat land round the gate with no planet (x, z m from the gate): as flat. */
export const flatPoint = (x: number, z: number): V3 => [x + OWN_AT[0], OWN_AT[1], z + OWN_AT[2]];

/** Its finest bumps at a point, m. */
export const fineOf = (q: V3) => 26 * (soft(q, 0, 1) - 0.42) + 9 * (soft(q, 1, 2) - 0.5) + 1.3 * (soft(q, 2, 3) - 0.5) + 0.12 * (soft(q, 3, 4) - 0.5);
/** Its hills, m, at their full. */
export const hillsOf = (q: V3) => 400 * (soft(q, 4, 11) - 0.34) + 120 * (soft(q, 5, 12) - 0.5) + 34 * (soft(q, 6, 13) - 0.5);
/** The point its uplands and massifs are read at: so that none of their crests run straight. */
export const warpedOf = (q: V3): V3 => [q[0] + 2600 * (soft(q, 7, 18) - 0.5), q[1] + 2600 * (soft(q, 7, 19) - 0.5), q[2] + 2600 * (soft(q, 7, 20) - 0.5)];
/** Its uplands cut by their valleys (hill country, dissected plateaus), m at their full: w the warped point. */
export const uplandsOf = (w: V3) => 420 * (0.6 * crest(w, 8, 23) + 0.4 * crest(w, 9, 24) - RIDGED);
/** A massif, its crests branching over it (seen from above, they were thin walls in loops), m at its full: w the warped point, q its own. */
export function massifsOf(w: V3, q: V3): number {
  const r = crest(w, 10, 14);
  const s = crest(w, 11, 15);
  return 2500 * (0.17 + 0.38 * r * r + 0.25 * (0.3 + 0.7 * r) * s + 0.14 * (0.2 + 0.8 * s) * crest(w, 12, 16) + 0.06 * crest(q, 13, 17));
}

const lost = (px: number, size: number) => {
  const t = Math.min(1, Math.max(0, (px / size - 0.22) / 0.58));
  return t * t * (3 - 2 * t);
};
const softAt = (q: V3, i: number, n: number, px: number) => {
  const k = lost(px, LATTICES[i]!);
  return k >= 1 ? 0.5 : soft(q, i, n) * (1 - k) + 0.5 * k;
};
const crestAt = (q: V3, i: number, n: number, px: number) => {
  const k = lost(px, LATTICES[i]!);
  return k >= 1 ? RIDGED : crest(q, i, n) * (1 - k) + RIDGED * k;
};
/** Its hills, uplands and massifs seen over px m, as the graphics card has them (GLSL reliefAt: the same), as mountainous (up) and as cut (cut). */
export function reliefAt(q: V3, up: number, cut: number, px: number): number {
  const hills = 3 * px;
  const t = Math.min(1, Math.max(0, up / 0.6));
  let h = (0.45 + 0.55 * t * t * (3 - 2 * t)) * (400 * (softAt(q, 4, 11, hills) - 0.34) + 120 * (softAt(q, 5, 12, hills) - 0.5) + 34 * (softAt(q, 6, 13, hills) - 0.5));
  if (up <= 0 && cut <= 0) return h;
  const w: V3 = [q[0] + 2600 * (softAt(q, 7, 18, px) - 0.5), q[1] + 2600 * (softAt(q, 7, 19, px) - 0.5), q[2] + 2600 * (softAt(q, 7, 20, px) - 0.5)];
  h += cut * 420 * (0.6 * crestAt(w, 8, 23, px) + 0.4 * crestAt(w, 9, 24, px) - RIDGED);
  if (up <= 0) return h;
  const r = crestAt(w, 10, 14, px);
  const s = crestAt(w, 11, 15, px);
  return h + up * 2500 * (0.17 + 0.38 * r * r + 0.25 * (0.3 + 0.7 * r) * s + 0.14 * (0.2 + 0.8 * s) * crestAt(w, 12, 16, px) + 0.06 * crestAt(q, 13, 17, px));
}

/** Each lattice's whole cell at a point and its place in it (for the graphics card: u_cell, u_in), into `cell` and `inside`, 3 numbers a lattice. */
export function cellsOf(q: V3, cell: Int32Array, inside: Float32Array): void {
  for (let i = 0; i < LATTICES.length; i++) {
    const p = at(q, i);
    for (let k = 0; k < 3; k++) {
      const whole = Math.floor(p[k]!);
      cell[3 * i + k] = whole;
      inside[3 * i + k] = p[k]! - whole;
    }
  }
}

const scaled = (i: number) => {
  const m = SCALED[i]!;
  // (GLSL's matrices are given by columns.)
  return `mat3(${[0, 3, 6, 1, 4, 7, 2, 5, 8].map((k) => m[k]!.toPrecision(9)).join(', ')})`;
};
const soft_ = (i: number, n: number, q: string, px: string) => `soft_(${i}, R${i}_, ${f(LATTICES[i]!)}, ${q}, ${n}, ${px})`;
const crest_ = (i: number, n: number, q: string, px: string) => `crest_(${i}, R${i}_, ${f(LATTICES[i]!)}, ${q}, ${n}, ${px})`;
/**
 * GLSL (needs one3 and lost, globeGlsl.ts LAND_GLSL): the same, of a point's step q (m, the gate's frame) from the one whose cells are in u_cell and
 * u_in (the height maker's patch's middle, the far land's eye; none: q the point itself), each noise faded as the land is (`lost`).
 */
export const RELIEF_GLSL = `
uniform ivec3 u_cell[${LATTICES.length}];
uniform vec3 u_in[${LATTICES.length}];
${LATTICES.map((_, i) => `const mat3 R${i}_ = ${scaled(i)};`).join('\n')}
float lattice_(int i, mat3 m, vec3 q, int n) {
  vec3 p = u_in[i] + m * q;
  vec3 cell = floor(p);
  ivec3 c = u_cell[i] + ivec3(cell);
  vec3 f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  vec4 a = vec4(one3(c, n), one3(c + ivec3(1, 0, 0), n), one3(c + ivec3(0, 1, 0), n), one3(c + ivec3(1, 1, 0), n));
  vec4 b = vec4(one3(c + ivec3(0, 0, 1), n), one3(c + ivec3(1, 0, 1), n), one3(c + ivec3(0, 1, 1), n), one3(c + ivec3(1, 1, 1), n));
  a = mix(a, b, f.z);
  return 0.5 + ${f(SPREAD)} * (mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y) - 0.5);
}
float soft_(int i, mat3 m, float size, vec3 q, int n, float px) { float k = lost(px, size); return k >= 1.0 ? 0.5 : mix(lattice_(i, m, q, n), 0.5, k); }
float crest_(int i, mat3 m, float size, vec3 q, int n, float px) {
  float k = lost(px, size);
  return k >= 1.0 ? ${f(RIDGED)} : mix(1.0 - abs(2.0 * lattice_(i, m, q, n) - 1.0), ${f(RIDGED)}, k);
}
// Its hills, uplands and massifs (relief.ts), as mountainous and as cut as land has it, faded by px, its hills by their own.
float reliefOf(vec3 q, vec2 land, float px, float hills) {
  float h = (0.45 + 0.55 * smoothstep(0.0, 0.6, land.x)) * (400.0 * (${soft_(4, 11, 'q', 'hills')} - 0.34) + 120.0 * (${soft_(5, 12, 'q', 'hills')} - 0.5) + 34.0 * (${soft_(6, 13, 'q', 'hills')} - 0.5));
  if (land.x <= 0.0 && land.y <= 0.0) return h;
  vec3 w = q + 2600.0 * (vec3(${soft_(7, 18, 'q', 'px')}, ${soft_(7, 19, 'q', 'px')}, ${soft_(7, 20, 'q', 'px')}) - 0.5);
  h += land.y * 420.0 * (0.6 * ${crest_(8, 23, 'w', 'px')} + 0.4 * ${crest_(9, 24, 'w', 'px')} - ${f(RIDGED)});
  if (land.x <= 0.0) return h;
  float r = ${crest_(10, 14, 'w', 'px')};
  float s = ${crest_(11, 15, 'w', 'px')};
  return h + land.x * 2500.0 * (0.17 + 0.38 * r * r + 0.25 * (0.3 + 0.7 * r) * s + 0.14 * (0.2 + 0.8 * s) * ${crest_(12, 16, 'w', 'px')} + 0.06 * ${crest_(13, 17, 'q', 'px')});
}
float reliefAt(vec3 q, vec2 land, float px) { return reliefOf(q, land, px, 3.0 * px); }
// Its finest bumps.
float fineOf(vec3 q, float px) {
  return 26.0 * (${soft_(0, 1, 'q', 'px')} - 0.42) + 9.0 * (${soft_(1, 2, 'q', 'px')} - 0.5) + 1.3 * (${soft_(2, 3, 'q', 'px')} - 0.5) + 0.12 * (${soft_(3, 4, 'q', 'px')} - 0.5);
}
// The point under the way d on the sphere, as it is read with no cells set (the sky's flat land: not exact, nor needed there).
vec3 pointOf(vec3 d) { return vec3(R_ * d.x, -2.0 * R_ * pow(sinOf(0.5 * angleOf(length(d.xz), d.y)), 2.0), R_ * d.z) + vec3(${OWN_AT.map(f).join(', ')}); }
`;
