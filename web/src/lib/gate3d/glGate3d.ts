// Our own gate drawn by the graphics card (docs/GATE_PLAN.md; WebGL2 only): its faces (mesh.ts) in flat tones, its bevels catching the
// light, straight-cut patches of patina on its stone (never marbled, the owner's rule), as the DHD's; its lines engraved over them; the
// shadows its lip and its chevrons cast on it, crisp. Seen as the ground before it is (lib/gl3d.ts). Drawn again only when something of
// it changes.
import type { GateSymbols } from '@stargate/shared';
import { eyeOf, type Eye, type Footing } from '../character/ground.ts';
import { lightingNow } from '../gateLighting.ts';
import { centreOf } from '../gateShine.ts';
import { EYE_GLSL, SPANGLE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from '../gl3d.ts';
import type { Spill } from '../gateSpill.ts';
import { SPILLED_GLSL, SPILL_GLSL, setSpill } from '../glSpill.ts';
import { requestProgram, type Program, type ProgramRef, type Sources } from '../glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from '../glSurface.ts';
import { IRIS } from '../gateMotion.ts';
import type { GatePose } from '../glGate.ts';
import { RING_METRES } from '../mount.ts';
import { ARM, BAND, BLADES, CHEVRONS, DEG, RADIUS, RAISED, RISE, SHUTTING, SYMBOLS, WEDGE, swingFor } from './layout.ts';
import { Lamps, litSectors, type GateLook } from './look.ts';
import { CORNER, LINE, LIT, MOVES, PART, bladeMesh, ringMesh, sectorMesh, type Mesh } from './mesh.ts';
import { ringSigns } from './signs.ts';
import { STONE_NAMES, textureNow } from './texture.ts';

/** How much its lit chevrons give off for the bloom. */
const BLOOM = 0.8;
/** How far past its edge its plates and wedges go, radii. */
const ROOM = 1.04;

const f = (v: number, d = 5) => v.toFixed(d);

/**
 * Its sources seen and lit another way: in a world walked all round (src/tuner/camera/gateWorld.ts). `eye`: GLSL that has `seen(vec3)` in place of the
 * game's eye; what the corners (`vs`, `round`: run once `v_out` is known, `world` its place, m) and the pixels have more; `light`: GLSL that gives `o` from its own colour `c`,
 * the way `n` it faces in the world, what it gives off (`glow`) and how much of the open sky it has (`sky`); its lines': `lineVs`, GLSL that has `lined(vec3)`, run
 * with each end's place in the world, m; `lineFs`, what their pixels have more; `line`, run once `o` is known.
 */
export type Elsewhere = { eye: string; vs: string; round: string; fs: string; light: string; line: string; lineVs?: string; lineFs?: string };
const placeGlsl = (w?: Elsewhere) => `
${w?.eye ?? EYE_GLSL}
// Where it is put (m: its middle's height; the model viewer's: turned before the eye); how far this part is turned, clockwise.
uniform mat4x3 u_place;
uniform vec2 u_turn;
// How far out the chevron's V and its wedge have slid (the top one's, as it locks).
uniform vec2 u_slid;
vec2 slid(vec2 p, int moves) { return p + vec2(0.0, moves == ${MOVES.arms} ? u_slid.x : moves == ${MOVES.wedge} ? u_slid.y : 0.0); }
vec2 turned(vec2 p) { return vec2(p.x * u_turn.x + p.y * u_turn.y, p.y * u_turn.x - p.x * u_turn.y); }
vec4 placed(vec3 p) { return seen(u_place * vec4(p * ${f(RADIUS, 3)}, 1.0)); }`;

const vsOf = (w?: Elsewhere) => `#version 300 es
precision highp float;
precision highp int;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
// What it is made of, its part, its number.
layout(location = 2) in vec3 a_what;
uniform vec3 u_from;
// The colours it is made of, its front's, then its back's (texture.ts); where those of what is drawn now begin.
uniform vec3 u_stone[${2 * STONE_NAMES.length}];
uniform int u_first;
// How far the iris's blades have swung in; how much it bulges (shut, it lies flatter); how far the gaps in its star have opened.
uniform vec2 u_swung;
uniform float u_bulge;
uniform float u_star;
${placeGlsl(w)}
vec2 swung(vec2 p) { return vec2(p.x * u_swung.x + p.y * u_swung.y, p.y * u_swung.x - p.x * u_swung.y); }
out vec3 v_at;
out vec2 v_own;
// Where it is on the face it is on.
out vec2 v_grain;
flat out vec3 v_color;
out vec3 v_out;
flat out ivec2 v_part;
// Its own lights on its stone (lib/glSpill.ts): the event horizon's and the kawoosh's, the chevrons'.
uniform float u_own;
out vec3 v_blue;
out vec3 v_orange;
${SPILL_GLSL}
${w?.vs ?? ''}
void main() {
  ivec3 what = ivec3(floor(a_what + 0.5));
  v_part = what.yz;
  int moves = v_part.x / 10;
  v_part.x -= moves * 10;
  bool blade = v_part.x >= ${PART.blade};
  vec2 held = vec2(0.0, ${f(BLADES.pivot)});
  vec2 own = a_at.xy + (blade && v_part.y == 2 ? a_out.xy * u_star : vec2(0.0));
  vec3 at = vec3(turned(blade ? held + swung(own - held) : slid(own, moves)), a_at.z);
  // (The shade round a sign falls away from the light; round a thin plate, 1, less far.)
  if (v_part.x == ${PART.under}) at.xy -= u_from.xy / u_from.z * (v_part.y == 1 ? 0.0006 : 0.0014);
  // (A blade's shadow, on the next blade, as deep as it stands over it.)
  if (v_part.x == ${PART.cast}) at.xy -= u_from.xy / u_from.z * a_out.z * (v_part.y == 0 ? u_bulge : 1.0);
  v_at = at;
  v_own = a_at.xy;
  v_color = u_stone[u_first + what.x];
  // (On a wall that looks out of the middle or at it: how far round; on one across that: how far out.)
  float far = length(a_at.xy);
  v_grain = abs(a_out.z) > 0.5 ? a_at.xy : vec2(abs(dot(a_at.xy, a_out.xy)) > 0.6 * far ? atan(a_at.x, a_at.y) * far : far, a_at.z);
  v_out = vec3(turned(v_part.x == ${PART.edge} ? swung(a_out.xy) : a_out.xy) * (blade ? u_bulge : 1.0), a_out.z);
  v_blue = vec3(0.0);
  v_orange = vec3(0.0);
  if (u_own > 0.5 && v_part.x < ${PART.lamp}) spillAt(u_place * vec4(at * ${f(RADIUS, 3)}, 1.0), normalize(mat3(u_place) * v_out), v_blue, v_orange);
${w ? `  vec3 world = u_place * vec4(at * ${f(RADIUS, 3)}, 1.0);\n${w.round}` : ''}
  gl_Position = placed(at);
}`;

const fsOf = (w?: Elsewhere) => `#version 300 es
precision highp float;
in vec3 v_at;
in vec2 v_own;
in vec2 v_grain;
flat in vec3 v_color;
in vec3 v_out;
flat in ivec2 v_part;
in vec3 v_blue;
in vec3 v_orange;
${SPILLED_GLSL}
// Its patina: how much, how big its patches, how much one panel differs from the next; what they make of the stone. Small patches: how much, how many to a radius.
uniform vec3 u_patina;
uniform vec3 u_patch[3];
uniform vec2 u_mottle;
uniform vec3 u_from;
uniform vec3 u_light;
// A close pair's other sun: from where, its relief and shadows, how much of the light is its.
uniform vec3 u_from2;
uniform vec2 u_relief2;
uniform vec3 u_weight2;
// How much light and dark sides differ, how dark its own shadows are.
uniform vec2 u_relief;
uniform vec4 u_veil;
// Which ninth of the frame this is; whether its chevron is lit; how far back the opening's inner side shows.
uniform float u_sector;
uniform float u_lit;
uniform float u_back;
// How wide the iris's hole is: a blade's shadow falls on blades, not on what is seen through it.
uniform float u_hole;
// How far down the top chevron's V is.
uniform float u_down;
// 1: its lamps alone, for the bloom.
uniform float u_lights;
// How bright the lit chevrons' glass is, how much it blooms (lib/gateLighting.ts).
uniform vec2 u_glass;
out vec4 o;

float hash(float n) { return fract(sin(n * 127.1) * 43758.5453); }
float past(float v, float edge) { float w = max(fwidth(v), 1e-5); return smoothstep(edge - 0.5 * w, edge + 0.5 * w, v); }

// How much of the light a place has: none under the frame's lip, or where a chevron stands before it.
float open_(vec3 p, vec3 from) {
  vec2 way = from.xy / from.z;
  // (The lip's is short: the sky's light is broad.)
  float under = past(length(p.xy + way * 0.6 * (${f(RISE.lip)} - p.z)), ${f(BAND.lip)}) * step(p.z, ${f(RISE.lip - 0.001)}) * step(length(p.xy), ${f(BAND.lip)});
  // (The V leans: how high its edge is, so far out.)
  float high = ${f(ARM.outer[1][2])} + (length(p.xy) - ${f(ARM.outer[1][1])}) * ${f((ARM.outer[0][2] - ARM.outer[1][2]) / (ARM.outer[0][1] - ARM.outer[1][1]))};
  vec2 q = p.xy + way * max(0.0, high - p.z);
  float ninth = ${f((2 * Math.PI) / CHEVRONS)};
  float a = atan(q.x, q.y);
  float which = floor(a / ninth + 0.5);
  a -= ninth * which;
  vec2 c = length(q) * vec2(abs(sin(a)), cos(a)) + vec2(0.0, which == 0.0 ? u_down : 0.0);
  float edge = ${f(ARM.outer[1][0])} + (c.y - ${f(ARM.outer[1][1])}) * ${f((ARM.outer[0][0] - ARM.outer[1][0]) / (ARM.outer[0][1] - ARM.outer[1][1]))};
  float behind = past(edge - c.x, 0.0) * past(c.y, ${f(ARM.outer[1][1])}) * step(c.y, 1.03) * step(length(p.xy), 1.0) * step(p.z, high - 0.003) * step(${f(BAND.rim)}, length(p.xy));
  return 1.0 - max(under, behind);
}

// Up to three straight-cut patches, as on the DHD's keys, fainter.
vec3 patina(vec3 c, vec2 q, float seed, float size, float much) {
  float w = 0.5 * (fwidth(q.x) + fwidth(q.y));
  for (int i = 0; i < 3; i++) {
    float h = seed + float(i) * 11.3;
    float a = hash(h + 0.1) * 6.2832;
    float which = hash(h + 0.3);
    c *= mix(vec3(1.0), u_patch[which < 0.45 ? 0 : which < 0.7 ? 1 : 2], much * smoothstep(-w, w, dot(q, vec2(cos(a), sin(a))) - size * (0.1 + hash(h + 0.5))));
  }
  return c;
}

${SPANGLE_GLSL}
// How light its stone is under a light from there.
float toneOf(int part, bool inside, vec3 n, vec3 from, vec2 relief) {
  float lit = dot(n, from);
  // (A round wall's light goes down in steps.)
  if (part == ${PART.wall} && !inside) lit = (floor(lit * 5.0) + smoothstep(0.5 - fwidth(lit) * 2.5, 0.5 + fwidth(lit) * 2.5, fract(lit * 5.0))) / 5.0;
  float tone = clamp(1.0 + relief.x * 1.15 * (lit - from.z), part >= ${PART.blade} ? 0.26 : inside ? 0.62 : 0.5, 1.7);
  // (Bright stone held back, never burnt out to white.)
  if (part < ${PART.blade}) tone -= 0.55 * max(0.0, tone - 1.12);
  if (part == ${PART.blade} || part == ${PART.edge}) tone *= 0.94;
  // (None on the iris: it lies right behind the rim, no dark line between, the owner's rule.)
  if (part < ${PART.blade}) tone *= 1.0 - relief.y * (1.0 - open_(v_at, from));
  return tone;
}
${w?.fs ?? ''}
void main() {
  int part = v_part.x;
  if (part == ${PART.cast} && length(v_at.xy) < u_hole) discard;
  bool inside = part == ${PART.wall} && v_part.y == 1;
  if (inside && v_at.z < u_back) discard;
  vec3 glow = vec3(0.0);
  vec3 halo = vec3(0.0);
  vec3 c = v_color;
  if (part == ${PART.lamp} || part == ${PART.slat}) {
    // As in the owner's pictures: the big lamp shines each side of its fold, yellow in the middle, red-orange round it, the glass below that
    // dusky; the side ones shine between the slats, along the ridge and on the slope towards the wedge, most at their foot.
    if (part == ${PART.lamp}) {
      vec2 q = (v_own - vec2(0.0, 0.998)) / vec2(0.042, 0.0265);
      float off = length(q);
      vec3 fire = mix(vec3(0.78, 0.13, 0.03), vec3(1.0, 0.4, 0.06), 1.0 - smoothstep(0.55, 1.1, off));
      fire = mix(fire, vec3(1.0, 0.83, 0.24), 1.0 - smoothstep(0.3, 0.7, off));
      fire = mix(fire, vec3(1.0, 0.97, 0.66), 1.0 - smoothstep(0.1, 0.42, off));
      vec3 dusk = mix(vec3(0.33, 0.12, 0.13), vec3(0.62, 0.15, 0.07), smoothstep(0.955, ${f(WEDGE.hot)}, v_own.y));
      float up = smoothstep(${f(WEDGE.hot - 0.004)}, ${f(WEDGE.hot + 0.004)}, v_own.y);
      glow = mix(dusk, fire, up) * u_lit;
      halo = mix(0.12 * dusk, vec3(1.0, 0.36, 0.07) * (1.0 - 0.5 * smoothstep(0.3, 1.0, off)), up) * u_lit;
    } else {
      float y = v_own.y;
      float inner = ${f(ARM.inner[1][0])} + (y - ${f(ARM.inner[1][1])}) * ${f((ARM.inner[0][0] - ARM.inner[1][0]) / (ARM.inner[0][1] - ARM.inner[1][1]))};
      float outer = ${f(ARM.outer[1][0])} + (y - ${f(ARM.outer[1][1])}) * ${f((ARM.outer[0][0] - ARM.outer[1][0]) / (ARM.outer[0][1] - ARM.outer[1][1]))};
      float across = (abs(v_own.x) - inner) / (outer - inner);
      float heat = (1.0 - smoothstep(0.3, 0.85, across)) * (1.0 - 0.75 * smoothstep(0.952, 0.99, y));
      vec3 fire = mix(vec3(0.34, 0.1, 0.07), vec3(1.0, 0.42, 0.1), smoothstep(0.08, 0.5, heat));
      fire = mix(fire, vec3(1.0, 0.88, 0.5), smoothstep(0.5, 0.95, heat));
      glow = fire * u_lit;
      halo = vec3(1.0, 0.4, 0.1) * heat * u_lit;
    }
    // (Unlit, dull glass, a little paler where the lamp behind it is.)
    if (part == ${PART.lamp}) c = mix(c, c * 1.15 + 0.02, 1.0 - smoothstep(0.1, 1.0, length((v_own - vec2(0.0, 0.985)) / vec2(0.034, 0.034))));
    c *= 1.0 - u_lit;
    glow *= u_glass.x;
    halo *= u_glass.y;
  } else if (u_lights > 0.5) {
    discard;
  }
  if (u_lights > 0.5) {
    o = vec4(halo * (1.0 - 0.5 * u_veil.a), 1.0);
    return;
  }
  if (part == ${PART.panel}) {
    float a = float(v_part.y) * ${f((2 * Math.PI) / SYMBOLS)};
    vec2 q = vec2(v_own.x * cos(a) - v_own.y * sin(a), v_own.x * sin(a) + v_own.y * cos(a) - 0.8678);
    float seed = float(v_part.y) * 3.7 + 2.0;
    c = patina(c * (1.0 + u_patina.z * (hash(seed) - 0.5)), q, seed, 0.06 * u_patina.y, u_patina.x);
  } else if (part == ${PART.frame}) {
    c = patina(c, v_own - vec2(0.22 * float(v_part.y), 0.93), u_sector * 5.1 + float(v_part.y) * 1.9 + 4.0, 0.13 * u_patina.y, u_patina.x);
  } else if (part == ${PART.blade}) {
    // (Its metal: patches a little lighter and darker, cut straight.)
    vec3 worn = patina(patina(c, v_own - vec2(-0.45, 0.72), u_sector * 7.3 + 3.0, 0.16, 0.26), v_own - vec2(-0.7, 0.45), u_sector * 3.1 + 9.0, 0.12, 0.26);
    c *= dot(worn, vec3(1.0)) / dot(c, vec3(1.0));
    vec2 q = v_own * 34.0 + u_sector * 7.7;
    float w = length(fwidth(q));
    float spot = (spangle(q, w) - 0.5) * (1.0 - smoothstep(0.3, 0.9, w));
    c *= 1.0 + vec3(0.15, 0.16, 0.2) * spot;
  }
  if (u_mottle.x > 0.0 && part < ${PART.under}) {
    vec2 q = v_grain * u_mottle.y + u_sector * 7.7;
    float w = length(fwidth(q));
    c *= 1.0 + u_mottle.x * (spangle(q, w) - 0.5) * (1.0 - smoothstep(0.3, 0.9, w));
  }
  vec3 n = part == ${PART.cast} ? vec3(0.0, 0.0, 1.0) : normalize(v_out);
${w ? `  float sky = part < ${PART.blade} ? 1.0 - u_relief.y * (1.0 - open_(v_at, u_from)) : 1.0;\n${w.light}` : OWN_LIGHT}
}`;
const OWN_LIGHT = `  vec3 tone = vec3(toneOf(part, inside, n, u_from, u_relief));
  if (u_weight2.r + u_weight2.g + u_weight2.b > 0.0 && part < ${PART.blade}) tone = mix(tone, vec3(toneOf(part, inside, n, u_from2, u_relief2)), u_weight2);
  o = vec4(min(mix(c * tone * u_light + (part < ${PART.lamp} ? spilled(c, v_blue, v_orange) : vec3(0.0)), u_veil.rgb, u_veil.a) + glow * (1.0 - 0.5 * u_veil.a), vec3(1.0)), 1.0);`;

const lineVsOf = (w?: Elsewhere) => `#version 300 es
layout(location = 0) in vec4 a_ends;
layout(location = 1) in vec4 a_how;
layout(location = 2) in float a_far;
${placeGlsl(w)}
${w?.lineVs ?? ''}
uniform vec2 u_size;
// Device px a radius, a metre off.
uniform float u_px;
uniform vec3 u_from;
// Its cuts (texture.ts): how dark, how wide, their lit side; its worn edges.
uniform vec4 u_cut;
flat out vec2 v_how;
out float v_off;
out float v_half;
void main() {
  int moves = int(a_how.w) / 2;
  float fine = a_how.w - 2.0 * float(moves);
  vec2 from = turned(slid(a_ends.xy, moves));
  vec2 to = turned(slid(a_ends.zw, moves));
  // A groove's far side, where the light falls, is just past it.
  vec2 right = normalize(vec2(to.y - from.y, from.x - to.x) + vec2(0.0, 1e-7));
  float facing = dot(right, u_from.xy) / max(length(u_from.xy), 0.3);
  float light = a_how.z;
  if (light > ${f(LIT, 1)}) {
    light = 1.0 + (light - ${f(LIT + 1, 1)}) * smoothstep(0.1, 0.6, abs(facing)) * u_cut.z;
    vec2 past = right * sign(facing) * (0.00045 + 0.0006 * u_cut.y);
    from -= past;
    to -= past;
  } else light = 1.0 + (light - 1.0) * (light > 1.0 ? u_cut.w : u_cut.x);
  vec4 a = placed(vec3(from, a_how.x + 0.0005));
  vec4 b = placed(vec3(to, a_far + 0.0005));
${w?.lineVs ? `  lined(u_place * vec4((gl_VertexID > 1 ? vec3(to, a_far) : vec3(from, a_how.x)) * ${f(RADIUS, 3)}, 1.0));\n` : ''}${w ? '  if (min(a.w, b.w) < 0.05) {\n    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);\n    return;\n  }' : ''}
  vec2 pa = a.xy / a.w * u_size * 0.5;
  vec2 pb = b.xy / b.w * u_size * 0.5;
  vec2 along = normalize(pb - pa + vec2(1e-5, 0.0));
  bool last = gl_VertexID > 1;
  float side = (gl_VertexID & 1) == 0 ? -1.0 : 1.0;
  vec4 end = last ? b : a;
  float px = u_px / end.w;
  float half_ = abs(a_how.y) * px * (light < 1.0 ? u_cut.y : 1.0);
  // A line thinner than most of a pixel is drawn fainter, not thinner; a fine one only comes in as the gate is big.
  float wide = max(half_, 0.4);
  v_how = vec2(light, min(1.0, half_ / 0.4) * mix(1.0, smoothstep(150.0, 480.0, px), fine));
  v_half = wide;
  v_off = side * (wide + 0.5);
  // (Its ends a little longer, but along a curve.)
  float more = a_how.y < 0.0 ? 0.0 : 0.3 * wide;
  vec2 at = (last ? pb + along * more : pa - along * more) + vec2(-along.y, along.x) * v_off;
  gl_Position = vec4(at / (u_size * 0.5) * end.w, end.zw);
}`;

const lineFsOf = (w?: Elsewhere) => `#version 300 es
precision highp float;
flat in vec2 v_how;
in float v_off;
in float v_half;
uniform vec3 u_light;
uniform vec4 u_veil;
uniform vec3 u_worn;
${w?.lineFs ?? ''}
out vec4 o;
void main() {
  // Engraved: the stone under it darker; a worn edge: paler.
  float cover = v_how.y * clamp(v_half + 0.5 - abs(v_off), 0.0, 1.0);
  bool pale = v_how.x > 1.0;
  o = vec4((pale ? u_worn * u_light * (1.0 - u_veil.a) : vec3(0.0)) + u_veil.rgb * u_veil.a, cover * min(1.0, abs(v_how.x - 1.0)));
${w?.line ?? ''}
}`;
/** Its faces' sources, then its lines'. */
export const gateSources = (w?: Elsewhere): readonly [Sources, Sources] => [[vsOf(w), fsOf(w)], [lineVsOf(w), lineFsOf(w)]];

/** What of the gate shows, as the art's gate is told (lib/glGate.ts GatePose), how much of its opening the wormhole fills (look.ts `filledAt`), and its light. */
export type ModelPose = Pick<GatePose, 'ring' | 'lockTop' | 'lockBottom' | 'lit' | 'lockLit' | 'iris'> & { filled: number; look: GateLook };

/**
 * Seen from anywhere, for the model viewer (src/tuner/models/): the eye, the gate's place before it (a 4 by 3 matrix, by columns), the layer's
 * box; `side` and `back`, a ninth of its outer side and of its back (made as one sees it from behind: drawn turned to its place, unlit); `behind`: a
 * scene's light on its back (its front then has the pose's as it is), else one light from anywhere.
 */
export type Round = { eye: Eye; place: readonly number[]; box: Rect; side: Mesh; back: Mesh; behind?: GateLook | null };

/** Radii a unit of the art's. */
const UNIT = RING_METRES / 756 / RADIUS;
/** How far the top chevron's V and its wedge have slid outwards, radii: the V goes in over the symbol, the wedge out a little. */
export const slidOf = (pose: Pick<GatePose, 'lockTop' | 'lockBottom'>): [number, number] => [-pose.lockBottom * UNIT, -pose.lockTop * UNIT];
/**
 * How far the iris's blades have swung in, radians, where the art's have turned to `iris` (degrees): as far through its time, the hole
 * as wide as the show's then is.
 */
export function swungOf(iris: number): number {
  const way = Math.min(1, Math.max(0, iris / IRIS.closed));
  if (way === 0) return 0;
  // The time that is, the art's timing undone.
  let [lo, hi] = [0, 1];
  for (let i = 0; i < 24; i++) {
    const mid = (lo + hi) / 2;
    if (IRIS.ease(mid) < way) lo = mid;
    else hi = mid;
  }
  const i = Math.max(1, SHUTTING.findIndex(([t]) => t >= hi));
  const [[t0, a0], [t1, a1]] = [SHUTTING[i - 1]!, SHUTTING[i]!];
  return swingFor(a0 + ((a1 - a0) * (hi - t0)) / (t1 - t0));
}

/** How far into the last `part` of its way the iris is, its blades swung in so far, 0 to 1: a funnel till then, it lies flatter once shut, its star formed, as in the owner's pictures. */
const shutBy = (swing: number, part: number) => {
  const t = Math.min(1, Math.max(0, (swing / swingFor(0) - 1 + part) / part));
  return t * t * (3 - 2 * t);
};

/** The box it takes, px, for a gate `size` px wide whose top left is the origin. */
export function modelBox(size: number, footing: Footing): Rect {
  const eye = eyeOf({ cx: size / 2, top: 0, size, raised: RAISED }, footing);
  const k = eye.focal / (eye.distance - RISE.wedge * RADIUS);
  const r = Math.ceil(ROOM * RADIUS * k) + 2;
  const [x, y] = [eye.cx, eye.horizon + (eye.eye - centreOf(footing, RAISED)) * k];
  const [x0, y0] = [Math.floor(x - r), Math.floor(y - r)];
  return { x: x0, y: y0, w: Math.ceil(x + r) - x0, h: Math.ceil(y + r) - y0 };
}

/**
 * Seen from anywhere, the light can be anywhere: on the gate's front (`way` 1) or its back (-1) it never falls level with the stone, nor from behind it (the
 * shadows on it would run off): it is dimmer there instead. Where it comes from, how much of it there is.
 */
export function lightOn([x, y, z]: readonly [number, number, number], way: 1 | -1): { from: [number, number, number]; much: number } {
  const ahead = Math.max(0.45, z * way);
  const size = Math.hypot(x, y, ahead);
  return { from: [x / size, y / size, ahead / size], much: 0.7 + 0.3 * Math.min(1, Math.max(0, (z * way + 0.3) / 0.6)) };
}

/** Its own lights on its stone now: what gives them (lib/gateSpill.ts), the event horizon's level (0 to 1), the server's time; `key` changes with what shows of it. */
export type OwnLight = { spill: Pick<Spill, 'shine' | 'vortex' | 'low'>; level: number; ms: number; key: string };

export type GatePiece = { faces: Buffers; lines: { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; count: number } };
let meshes: { sector: Mesh; blade: Mesh } | null = null;
let ringMade: { key: string; mesh: Mesh } | null = null;
/** Earth's ring, for a gate of no world. */
const EARTHS: GateSymbols = { address: 'bZEjKc', poo: 1 };
const keyOf = ({ address, poo }: GateSymbols) => `${address} ${poo}`;
/** Its parts, its ring with this gate's signs in their slots (shared ring.ts), its own point of origin the one on top; the last gate's kept. */
export function gateMeshes(gate: GateSymbols = EARTHS): { sector: Mesh; ring: Mesh; blade: Mesh } {
  if (ringMade?.key !== keyOf(gate)) ringMade = { key: keyOf(gate), mesh: ringMesh(ringSigns(gate)) };
  return { ...stillMeshes(), ring: ringMade.mesh };
}
/** Those every gate has the same. */
const stillMeshes = () => (meshes ??= { sector: sectorMesh(), blade: bladeMesh() });

/**
 * Its programs, asked for as the scene's canvas is made (features/GlCompositor.tsx), before the scene's own: where the browser compiles them one wave
 * after another (Firefox) they are in the first, and the gate shows before the sky and the land.
 */
const [FACES, LINES] = gateSources();
export const prepareOwnGate = (gl: WebGL2RenderingContext): [ProgramRef, ProgramRef] => [requestProgram(gl, ...FACES), requestProgram(gl, ...LINES)];

/** A part of it on the card: its faces, its lines. */
export function uploadGate(gl: WebGL2RenderingContext, mesh: Mesh): GatePiece {
  const faces = uploadMesh(gl, mesh, [[0, 3, 0], [1, 3, 3], [2, 3, 6]], CORNER);
  const vao = gl.createVertexArray()!;
  const buffer = gl.createBuffer()!;
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  gl.bufferData(gl.ARRAY_BUFFER, mesh.lines, gl.STATIC_DRAW);
  for (const i of [0, 1, 2]) {
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i, i < 2 ? 4 : 1, gl.FLOAT, false, LINE * 4, i * 16);
    gl.vertexAttribDivisor(i, 1);
  }
  gl.bindVertexArray(null);
  return { faces, lines: { vao, buffer, count: mesh.count } };
}

export class GateModelRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private faces: ProgramRef;
  private lines: ProgramRef;
  private samples: Samples;
  private sector: GatePiece;
  /** Made once its gate is known (`wear`), or at the first drawing. */
  private ring: GatePiece | null = null;
  private blade: GatePiece;
  private round: { side: GatePiece; back: GatePiece } | null = null;
  private lamps = new Lamps();
  private worn = '';
  private drawn = '';
  /** It has been drawn. */
  shown = false;

  static create(target: HTMLCanvasElement | Surface): GateModelRenderer | null {
    const surface = surfaceFor(target);
    return surface && new GateModelRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    [this.faces, this.lines] = prepareOwnGate(this.gl);
    const { sector, blade } = stillMeshes();
    this.sector = uploadGate(this.gl, sector);
    this.blade = uploadGate(this.gl, blade);
  }

  /** The symbols its ring has from now on: this gate's. */
  wear(gate: GateSymbols = EARTHS) {
    if (this.worn === keyOf(gate)) return;
    this.worn = keyOf(gate);
    if (this.ring) this.free(this.ring);
    this.ring = uploadGate(this.gl, gateMeshes(gate).ring);
    this.drawn = '';
  }

  private free(p: GatePiece) {
    freeMesh(this.gl, p.faces);
    this.gl.deleteVertexArray(p.lines.vao);
    this.gl.deleteBuffer(p.lines.buffer);
  }

  get failed() {
    return this.faces.failed || this.lines.failed;
  }

  /** Draws it `size` px wide (or as `round` says), if anything of it changed (once its programs are there); `now`: the beat's time, ms. */
  draw(size: number, footing: Footing, dpr: number, pose: ModelPose, now: number, round: Round | null = null, own: OwnLight | null = null) {
    const lit = this.lamps.step(litSectors(pose.lit, pose.lockLit), now);
    const { texture, palette, front: shades, back: shadesBehind, turn: which } = textureNow();
    const key = JSON.stringify([size, footing, dpr, pose, lit, which, own?.key, round && [round.place, round.box, round.eye, round.behind]]);
    // (The samples' memory is only held while it changes.)
    if (key === this.drawn) return this.samples.free();
    const gl = this.gl;
    const [faces, lines] = [this.faces.get(), this.lines.get()];
    if (!faces || !lines || gl.isContextLost()) return;
    if (!this.ring) this.wear();
    const ring = this.ring!;
    this.drawn = key;
    const box = round?.box ?? modelBox(size, footing);
    const eye = round?.eye ?? eyeOf({ cx: size / 2, top: 0, size, raised: RAISED }, footing);
    const [w, h] = [Math.round(box.w * dpr), Math.round(box.h * dpr)];
    this.surface.place(w, h, box);
    this.samples.begin(w, h);
    const { look } = pose;
    const { numbers: t } = texture;
    const front = round && !round.behind ? lightOn(look.from, 1) : { from: look.from, much: 1 };
    const start = (p: Program) => {
      gl.useProgram(p.program);
      setEye(gl, p, eye, box);
      gl.uniformMatrix4x3fv(p.u.u_place!, false, round?.place ?? [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, centreOf(footing, RAISED), 0]);
      gl.uniform3fv(p.u.u_light!, look.light.map((v) => v * front.much));
      gl.uniform4fv(p.u.u_veil!, look.veil);
    };
    const turn = (p: Program, a: number) => gl.uniform2f(p.u.u_turn!, Math.cos(a), Math.sin(a));
    const slid = slidOf(pose);
    const slide = (p: Program, i: number) => gl.uniform2f(p.u.u_slid!, i === 0 ? slid[0] : 0, i === 0 ? slid[1] : 0);
    const each = (p: Program, piece: (which: GatePiece) => void, sector?: (i: number) => void) => {
      for (let i = 0; i < CHEVRONS; i++) {
        turn(p, (i * 2 * Math.PI) / CHEVRONS);
        slide(p, i);
        sector?.(i);
        piece(this.sector);
      }
      turn(p, pose.ring * DEG);
      sector?.(-1);
      piece(ring);
    };
    const solid = (piece: GatePiece) => {
      gl.bindVertexArray(piece.faces.vao);
      gl.drawElements(gl.TRIANGLES, piece.faces.count, gl.UNSIGNED_SHORT, 0);
    };
    start(faces);
    gl.uniform3fv(faces.u.u_from!, front.from);
    gl.uniform2f(faces.u.u_relief!, look.relief * t.relief, look.shadow);
    const { second } = look;
    gl.uniform3fv(faces.u.u_from2!, second?.from ?? front.from);
    gl.uniform2f(faces.u.u_relief2!, (second?.relief ?? 0) * t.relief, second?.shadow ?? 0);
    gl.uniform3fv(faces.u.u_weight2!, second?.weight ?? [0, 0, 0]);
    gl.uniform1f(faces.u.u_own!, own ? 1 : 0);
    gl.uniform2f(faces.u.u_glass!, lightingNow().glass, lightingNow().bloom);
    if (own) setSpill(gl, faces, own.spill, own.level, own.ms, null, 0);
    gl.uniform3fv(faces.u.u_stone!, palette);
    gl.uniform1i(faces.u.u_first!, 0);
    gl.uniform3f(faces.u.u_patina!, t.patina, t.patinaSize, t.panels);
    gl.uniform3fv(faces.u.u_patch!, shades.patches);
    gl.uniform2f(faces.u.u_mottle!, t.mottle, (RADIUS * 100) / t.mottleSize);
    gl.uniform1f(faces.u.u_lights!, 0);
    gl.uniform1f(faces.u.u_down!, -slid[0]);
    const swing = swungOf(pose.iris);
    gl.uniform2f(faces.u.u_swung!, Math.cos(swing), -Math.sin(swing));
    gl.uniform1f(faces.u.u_bulge!, 1 - 0.52 * shutBy(swing, 0.22));
    gl.uniform1f(faces.u.u_star!, shutBy(swing, 0.4));
    gl.uniform1f(faces.u.u_hole!, BLADES.inner - 2 * BLADES.pivot * Math.sin(swing / 2));
    gl.uniform1f(faces.u.u_back!, (pose.filled - 1) * (RISE.inside + 0.001));
    const ninth = (i: number) => {
      gl.uniform1f(faces.u.u_sector!, i);
      gl.uniform1f(faces.u.u_lit!, lit[i] ?? 0);
    };
    each(faces, solid, ninth);
    // All round it, for the model viewer: its side, its back in its own shade.
    const behind = (p: Program, piece: (which: GatePiece) => void) => {
      if (!round || !this.round) return;
      gl.uniformMatrix4x3fv(p.u.u_place!, false, round.place.map((v, i) => (i >= 6 && i < 9 ? -v : v)));
      gl.uniform2f(p.u.u_slid!, 0, 0);
      for (let i = 0; i < CHEVRONS; i++) {
        turn(p, (i * 2 * Math.PI) / CHEVRONS);
        if (p === faces) gl.uniform1f(p.u.u_sector!, i + 20);
        piece(this.round.back);
      }
    };
    if (round) {
      this.round ??= { side: uploadGate(this.gl, round.side), back: uploadGate(this.gl, round.back) };
      for (let i = 0; i < CHEVRONS; i++) {
        turn(faces, (i * 2 * Math.PI) / CHEVRONS);
        ninth(i);
        solid(this.round.side);
      }
      const of = round.behind ?? look;
      const back = round.behind ? { from: of.from, much: 1 } : lightOn(look.from, -1);
      gl.uniform3fv(faces.u.u_from!, back.from);
      gl.uniform3fv(faces.u.u_light!, of.light.map((v) => v * back.much));
      gl.uniform2f(faces.u.u_relief!, of.relief * t.relief, of.shadow);
      const two = round.behind?.second;
      if (two) gl.uniform3fv(faces.u.u_from2!, two.from);
      if (two) gl.uniform2f(faces.u.u_relief2!, two.relief * t.relief, two.shadow);
      gl.uniform1f(faces.u.u_lit!, 0);
      gl.uniform1i(faces.u.u_first!, STONE_NAMES.length);
      gl.uniform3fv(faces.u.u_patch!, shadesBehind.patches);
      behind(faces, solid);
      start(faces);
      gl.uniform2f(faces.u.u_relief!, look.relief * t.relief, look.shadow);
      if (second) gl.uniform3fv(faces.u.u_from2!, second.from);
      if (second) gl.uniform2f(faces.u.u_relief2!, second.relief * t.relief, second.shadow);
      gl.uniform3fv(faces.u.u_patch!, shades.patches);
      gl.uniform3fv(faces.u.u_from!, front.from);
      gl.uniform1i(faces.u.u_first!, 0);
    }
    // (Open, the iris is behind the ring.)
    for (let i = 0; swing > 0.001 && i < BLADES.count; i++) {
      turn(faces, (i * 2 * Math.PI) / BLADES.count);
      gl.uniform1f(faces.u.u_sector!, i);
      solid(this.blade);
    }
    start(lines);
    gl.uniform3fv(lines.u.u_from!, front.from);
    gl.uniform4f(lines.u.u_cut!, t.cutsDark, t.cutsWide, t.cutsLit, t.worn);
    gl.uniform3fv(lines.u.u_worn!, shades.worn);
    gl.uniform2f(lines.u.u_size!, w, h);
    gl.uniform1f(lines.u.u_px!, RADIUS * eye.focal * dpr);
    gl.enable(gl.BLEND);
    gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ZERO, gl.ONE);
    gl.depthMask(false);
    const cut = (piece: GatePiece) => {
      gl.bindVertexArray(piece.lines.vao);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, piece.lines.count);
    };
    each(lines, cut);
    for (let i = 0; this.round && round && i < CHEVRONS; i++) {
      turn(lines, (i * 2 * Math.PI) / CHEVRONS);
      slide(lines, i);
      cut(this.round.side);
    }
    gl.uniform3fv(lines.u.u_worn!, shadesBehind.worn);
    behind(lines, cut);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
    this.samples.end(this.surface);
    this.shown = true;
    const lights = this.surface.lights?.();
    if (!lights) return;
    lights.lit = lit.some((v) => v > 0);
    lights.weight = BLOOM;
    if (!lights.lit) return;
    lights.bind();
    gl.disable(gl.BLEND);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    start(faces);
    gl.uniform1f(faces.u.u_lights!, 1);
    for (let i = 0; i < CHEVRONS; i++) {
      if (!lit[i]) continue;
      turn(faces, (i * 2 * Math.PI) / CHEVRONS);
      slide(faces, i);
      ninth(i);
      solid(this.sector);
    }
    gl.bindVertexArray(null);
  }

  dispose() {
    for (const p of [this.sector, ...(this.ring ? [this.ring] : []), this.blade, ...(this.round ? [this.round.side, this.round.back] : [])]) this.free(p);
    this.samples.free();
    releaseSurface(this.surface);
  }
}
