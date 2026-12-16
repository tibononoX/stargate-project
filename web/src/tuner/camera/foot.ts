// What stands on the ground takes its ground at its foot (the owner's request, 2026-12-13: "assets on the ground can take some dirt/base texture from their
// ground"; terrain blending, games call it): a rock's, a log's, a stump's foot in its ground's own colour and grain, up to so high over it, higher where it faces
// up (dust and soil settle there), its edge ragged, never a line. Play in 3D's things (glTrial.ts FOOT_HERE: its ground's tones and painted texture) and the
// rocks in the 3D model viewer (rocks/glRocks.ts: its ground's one colour). Pure, tested (test/foot.test.ts).
import { COVERS, GRASSY, PLANT_COVERS, WOODED, type Cover } from './cover.ts';
import { MATERIALS, type Material } from './groundPaint.ts';

/**
 * How high its ground climbs it: a share of its radius, no less nor more than so many metres (no more than so much of a pebble's radius, FOOT.pebble, or it
 * covers it whole); how much higher where it faces straight up; how ragged its
 * edge, a share of that height; how much of its own colour it keeps there at the most (none would hide its shape at its foot).
 */
export const FOOT = { share: 0.25, least: 0.04, most: 0.45, up: 0.5, ragged: 0.45, much: 0.8, pebble: 0.33 } as const;

/**
 * How deep a rock lies sunk in its ground, of its size, from the least to the most (the owner's request, 2026-12-13: "sunk in as well, to give the feeling it's
 * been there a long time"): the worn ones, rounded where they have long lain, the deepest; those broken off lately, by frost or a fall, on top or nearly; the
 * small stones a little. Of a rock as high as a boulder whose middle is `high` over its foot (make.ts BALLS), the rest by theirs: a low one, already mostly
 * buried, sinks less (at a boulder's depth it went under). Each rock its own, by where it lies (thingsGlsl.ts sunkOf; the 3D model viewer's, rocks/glRocks.ts).
 */
export const SINK = { worn: [0.04, 0.22], broken: [0, 0.1], stone: [0, 0.1], high: 0.27 } as const;

/** The covers whose open ground is sand, in ripples: the land's (glTrial.ts GROUND_LAY) and a rock's foot in it. */
export const SANDY: readonly Cover[] = ['desert', 'sand sea', 'beach'];
/** The covers nothing grows on, their rock and their ice aside (GROUND_LAY has those apart): none has the grass's texture. */
export const UNGROWN: readonly Cover[] = COVERS.filter((c) => !PLANT_COVERS.includes(c) && c !== 'ice' && c !== 'bare rock');
const SCREE: readonly Cover[] = ['bare rock', 'high ground', 'frost-broken stone', 'lava plain', 'polar desert', 'cold desert', 'fresh lava', 'old lava'];
const SNOW: readonly Cover[] = ['ice'];
const MUD: readonly Cover[] = ['tussock moor', 'marsh', 'swamp forest', 'bog', 'mangrove', 'salt marsh'];

/** The ground at a thing's foot on each cover: of groundPaint.ts's materials, the one its open ground lays most (as GROUND_LAY has it near). */
export function footMaterial(cover: Cover): Material {
  if (SNOW.includes(cover)) return 'snow';
  if (MUD.includes(cover)) return 'mud';
  if (WOODED[cover] >= 0.5) return 'litter';
  if (GRASSY[cover] >= 0.5) return 'grass';
  if (SANDY.includes(cover)) return 'sand';
  if (SCREE.includes(cover)) return 'scree';
  return 'earth';
}

/**
 * The ground the land draws for a cover near (glTrial.ts GROUND_LAY), what the gate's and the DHD's feet take (glTrial.ts groundAtGate): ice's snow, bare
 * rock's rock, the woods' litter, the grassy covers' grass, the rest their soil. Not `footMaterial`, a rock's: a cold desert's rocks lie in scree, but the
 * land draws its soil, and the DHD stood in a pale ring (the owner, 2026-12-13).
 */
export function landsGround(cover: Cover): 'snow' | 'rock' | 'litter' | 'grass' | 'soil' {
  if (cover === 'ice') return 'snow';
  if (cover === 'bare rock') return 'rock';
  if (WOODED[cover] >= 0.5) return 'litter';
  if (GRASSY[cover] >= 0.5) return 'grass';
  return 'soil';
}
/** The shade on the gate's and the DHD's stone where it meets the ground: so dark at the ground, gone so high over it, m (FOOT_PLAIN_GLSL footed). */
export const CONTACT_STONE = { dark: 0.4, high: 0.06 } as const;

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));

/**
 * GLSL. `footMaterial(cover)`: footMaterial's, its index in MATERIALS. `footShare(over, radius, up, ragged)`: how much its ground covers a place of it so high
 * over its ground (m), on a thing so big round (m), facing up so much (its normal's y), ragged (-0.5 to 0.5, short folds: the owner's no-go on marbling).
 */
export const FOOT_GLSL = `
int footMaterial(int cover) { ${COVERS.map((c, i) => `if (cover == ${i}) return ${MATERIALS.indexOf(footMaterial(c))};`).join(' ')} return ${MATERIALS.indexOf('earth')}; }
float footShare(float over, float radius, float up, float ragged) {
  // (A pebble's no higher than a third of it: at FOOT.least the ground had covered all of one, 2026-12-13.)
  float high = clamp(${f(FOOT.share)} * radius, min(${f(FOOT.least)}, ${f(FOOT.pebble)} * radius), ${f(FOOT.most)}) * (1.0 + ${f(FOOT.up)} * max(up, 0.0));
  return ${f(FOOT.much)} * (1.0 - smoothstep(0.25 * high, high, over + ${f(FOOT.ragged)} * high * ragged));
}`;

/** footShare, in TypeScript (its tests). */
export function footShare(over: number, radius: number, up: number, ragged: number): number {
  const high = Math.min(FOOT.most, Math.max(Math.min(FOOT.least, FOOT.pebble * radius), FOOT.share * radius)) * (1 + FOOT.up * Math.max(up, 0));
  const x = over + FOOT.ragged * high * ragged;
  const t = Math.min(1, Math.max(0, (x - 0.25 * high) / (0.75 * high)));
  return FOOT.much * (1 - t * t * (3 - 2 * t));
}

/**
 * How deep a rock of this sort lies sunk, of its size (SINK), its middle `high` over its foot (make.ts BALLS), `own` its own number (0 to 1): thingsGlsl.ts
 * sunkOf's, for the 3D model viewer and the tests.
 */
export function sunkOf(sort: 'worn' | 'broken' | 'stone', high: number, own: number): number {
  const [least, most] = SINK[sort];
  return (least + (most - least) * own) * (high / SINK.high);
}

/**
 * The gate's and the DHD's foot (FOOT_PLAIN_GLSL footed; the owner, 2026-12-13: "more dirt at the very base, gradually decaying up with some noise, should
 * show the gate's been there for a long time, and it must match the ground's colors"): wholly its ground over a share of how high it climbs, then less and less
 * (decay: the power of it), ragged by so much of that height, flecks so strong as high as so many times it; at the most so much of its ground.
 */
export const FOOT_LONG = { solid: 0.25, decay: 1.6, ragged: 0.35, flecks: 0.6, splashed: 1.3, much: 0.97, hollows: 0.6 } as const;
/**
 * What the years lay on the gate and the DHD (FOOT_PLAIN_GLSL aged; the owner, 2026-12-13: "the marks of its biome accumulated over time, strongly at its base
 * and vaguely and sparse on the rest"): most within so many times how high its ground climbs it; how dark a desert's skin, how much dust on what faces up, how
 * much moss climbs from its foot (against its patches'), how much grime its hollows hold, how much of that higher up (a thin, broken line).
 */
export const AGED = { low: 3, varnish: 0.2, dust: 0.3, mossLow: 0.4, hollow: 0.6, high: 0.35 } as const;

/**
 * GLSL, for what has no ground textures (the gate, the DHD): `footed(c, at, up, radius)`, its colour c at a place of it `at` (m, the world's) taken by its
 * ground at its foot, `u_foot` its ground's colour and how high its ground is there (m): that colour, a little uneven; the same height and edge as a rock's.
 */
export const FOOT_PLAIN_GLSL = `${FOOT_GLSL}
uniform vec4 u_foot;
float footHash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float footNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(footHash(i), footHash(i + vec2(1.0, 0.0)), f.x), mix(footHash(i + vec2(0.0, 1.0)), footHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
// (Read across its faces whichever way they stand: the sideways and the height together, never in streaks down a wall.)
float footAt(vec3 at, float size) { return 0.5 * footNoise(vec2(at.x + 0.6 * at.z, at.y + 0.3 * at.z) * size) + 0.5 * footNoise(vec2(at.z - 0.6 * at.x, at.y - 0.3 * at.x) * size + 17.0); }
// (hollow: how shut in a place of it is, 0 open to the sky, 1 deep in a groove, a glyph, a corner: what the wind and rain leave there stays.)
vec3 footed(vec3 c, vec3 at, float up, float high, float hollow) {
  float over = at.y - u_foot.w;
  // (Wholly its ground at the very base; up from it less and less, ragged at every size, higher in its hollows; a few flecks higher, splashed.)
  float e = over / high + ${f(FOOT_LONG.ragged)} * (footAt(at, 3.0) - 0.5) + ${f(FOOT_LONG.ragged / 2)} * (footAt(at, 11.0) - 0.5) - ${f(FOOT_LONG.hollows)} * hollow;
  float k = pow(1.0 - clamp(e, 0.0, 1.0), ${f(FOOT_LONG.decay)});
  k = max(k, (1.0 - smoothstep(0.0, ${f(FOOT_LONG.solid)} * high, over)));
  k = max(k, ${f(FOOT_LONG.flecks)} * smoothstep(0.78, 0.86, footAt(at, 31.0)) * (1.0 - smoothstep(0.0, ${f(FOOT_LONG.splashed)} * high, over)));
  // (Darker where it is thickest, as packed soil is; uneven as the ground.)
  vec3 ground = u_foot.rgb * (0.66 + 0.3 * footAt(at, 5.0)) * mix(1.0, 0.8, k * k) * mix(1.0, 0.75, hollow);
  // (Darker still where it meets the ground, shut in there: CONTACT_STONE; the ground's own, bulges.ts contactAt.)
  return mix(c, ground, ${f(FOOT_LONG.much)} * k) * (1.0 - ${f(CONTACT_STONE.dark)} * (1.0 - smoothstep(0.0, ${f(CONTACT_STONE.high)}, over)));
}
// What its years there have laid on it, by its ground's covers (u_aged: moss, lichens, a desert's dark skin, as on its rocks: rocks/paint.ts GROWS; u_moss
// its moss's colour), where such things gather (the owner, 2026-12-13, a weathered sculpture as the example): grime in its corners and at the feet of its walls,
// thick low down, a thin line of it higher; dust on its ledges, mostly low; moss only low and in its corners; lichens a few spots on its open faces. Its open
// faces stay clean. high: how high its ground climbs it (footed's); hollow: how shut in that place is (0 to 1).
uniform vec3 u_aged;
uniform vec3 u_moss;
vec3 aged(vec3 c, vec3 at, float up, float high, float hollow) {
  float low = 1.0 - smoothstep(0.0, ${f(AGED.low)} * high, at.y - u_foot.w);
  float patches = footAt(at, 1.7);
  float facing = max(up, 0.0);
  // Grime in its corners, at the feet of its walls: anywhere, thick low down, faint and broken higher.
  float grime = hollow * mix(${f(AGED.high)} * smoothstep(0.35, 0.65, footAt(at, 4.0)), 1.0, low);
  c = mix(c, u_foot.rgb * (0.5 + 0.2 * footAt(at, 7.0)), ${f(AGED.hollow)} * grime);
  // A desert's dark skin, on what faces the sky.
  c *= 1.0 - ${f(AGED.varnish)} * u_aged.z * smoothstep(-0.2, 0.6, up) * (0.5 + 0.5 * patches);
  // Dust and soil settled on what faces up, more low down.
  c = mix(c, u_foot.rgb * (0.85 + 0.3 * footAt(at, 8.0)), ${f(AGED.dust)} * smoothstep(0.5, 0.95, up) * (0.4 + 0.6 * hollow) * (0.2 + 0.8 * low));
  // Moss: only low down, from its foot and up its corners, in patches.
  float moss = u_aged.x * low * smoothstep(0.55, 0.65, 0.35 * patches + 0.15 * footAt(at, 6.0) + ${f(AGED.mossLow)} * low + 0.35 * hollow + 0.1 * facing);
  c = mix(c, u_moss * (0.7 + 0.35 * footAt(at, 9.0)), 0.9 * moss);
  // Lichens: round crusts, pale, a few rust yellow, sparse, a few more low down.
  // (On its open faces, where the light is: not down in its hollows.)
  float crust = u_aged.y * (1.0 - hollow) * smoothstep(0.9, 0.94, footNoise(vec2(at.x + 0.6 * at.z, at.y + 0.3 * at.z) * 14.0) + 0.06 * low + 0.06 * (patches - 0.5));
  c = mix(c, mix(vec3(0.63, 0.66, 0.56), vec3(0.66, 0.5, 0.24), step(0.7, footAt(at, 3.3))) * (0.6 + 0.3 * patches), 0.6 * crust);
  return c;
}`;

