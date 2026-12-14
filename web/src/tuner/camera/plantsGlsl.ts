// The plants among what lies round the eye (things.ts PLANTS), on the graphics card: drawn with the flora's models as the forest's trees are (forest.ts meshFs:
// their materials, their year, their light), where the things' lattices have them (glThings.ts: the things' places, NEAR numbers each); their pictures far
// off painted from those models (glThings.ts paint). The biomes plan's phase 2.
import { FLORA_GLSL, TREE_GLSL } from '../trees/glTrees.ts';
import { CORNER_GLSL, ROUND_GLSL } from './glsl.ts';
import { meshFs } from './forest.ts';
import { isPlant, KINDS, scaleOf } from './things.ts';
import { OWN_GLSL } from './thingsGlsl.ts';
import { EVERGREEN } from './treePlaces.ts';
import { TURF_GLSL } from './turf.ts';

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(+n.toFixed(6)));
const HEAD = `#version 300 es
precision highp float;
precision highp int;`;
/** How much smaller each kind's model is drawn than it is made (things.ts scaleOf; 0: no plant). */
const SCALES_GLSL = () => `const float SCALES[${KINDS.length}] = float[${KINDS.length}](${KINDS.map((k) => f(isPlant(k) ? scaleOf(k) : 0)).join(', ')});`;

/**
 * A plant, many of a kind at once: its corners (the flora's, glTrees.ts's layout, in metres), then where each is and what is its own (glThings.ts NEAR, as
 * thingsGlsl.ts thingVs reads them): standing up, or lying as its ground does; as its model while it is big enough on the screen, then as its picture;
 * there at its season (thingsGlsl.ts thereNow). `depth`: for the shadows, where it is alone. Its pixels: forest.ts meshFs.
 */
export const plantVs = (depth: boolean) => `${HEAD}
uniform mat4 u_see;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec3 a_mat;
layout(location = 4) in vec4 a_place;
layout(location = 5) in vec4 a_how;
layout(location = 6) in vec4 a_own;
uniform vec3 u_eyeAt;
// How many pixels a metre is, a metre from the eye (0: all of it drawn, however far).
uniform float u_focal;
flat out float v_k; flat out int v_h;
${depth ? '' : `// The world's leaves against the flora's (canopy.ts leavesNow, its fir's).\nuniform vec3 u_leaves[${EVERGREEN + 1}];\nflat out vec3 v_leaf;`}
out vec3 v_local; out vec3 v_normal; out vec3 v_colour; flat out int v_mat; out vec2 v_uv; flat out vec4 v_how; out vec3 v_at;
${TURF_GLSL}${depth ? '' : ROUND_GLSL + CORNER_GLSL}
${OWN_GLSL}
${SCALES_GLSL()}
void main() {
  int kind = int(a_own.x + 0.5);
  int where = int(a_own.y + 0.5);
  float south = float((where >> 5) & 1);
  int cover = where & 31;
  float now = warmNow(a_own.z, a_own.w, south);
  float snow = snowOn(cover, now, where >> 6);
  mat3 to = laid(kind, a_how.x, normalize(vec3(-a_how.z, 1.0, -a_how.w)));
  vec3 at = to * a_at * (a_place.w * SCALES[kind]) + a_place.xyz;
  float px = 2.0 * BALLS[kind].w * a_place.w * u_focal / max(length(a_place.xyz + to * BALLS[kind].xyz * a_place.w - u_eyeAt), 0.01);
  v_local = a_at; v_normal = a_normal; v_colour = a_colour; v_mat = int(a_mat.x + 0.5); v_uv = a_mat.yz;
  // (Each leaf's own number, as the forest's: forest.ts meshVs.)
  v_k = clamp((a_mat.x - floor(a_mat.x + 0.5)) / 0.449, 0.0, 1.0);
  v_h = int(south);
  v_how = vec4(a_how.x, a_how.y, u_focal > 0.0 ? givenWay(kind, px) : 0.0, 1.0);
  v_at = at;
${depth ? '' : `  round_(at);\n  v_leaf = u_leaves[${EVERGREEN}];`}
  // (Its chance its light's: each its own, 0.82 to 1.16.)
  gl_Position = v_how.z < 1.0 && thereNow(kind, snow, now, clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999)) ? u_see * vec4(at, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
}`;
export const plantFs = meshFs;

/**
 * What paints a plant's pictures (glThings.ts paint): its model seen flat along a way, over its ground alone, in its look (plants.ts pictureLook). Its own
 * colours where it is no leaf (bark, flowers, fruit); its leaves none of their own but how bright each is against their mean (u_meanLeaf), which the world's
 * colours of the speck then paint (thingsGlsl.ts speckVs: PLANT_TINT).
 */
export const PLANT_PICTURE_VS = `${HEAD}
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec3 a_mat;
uniform mat4 u_view;
// How much smaller it is drawn than it is made.
uniform float u_scale;
out vec3 v_local; out vec3 v_normal; out vec3 v_colour; flat out int v_mat; out vec2 v_uv; flat out float v_k; out float v_high;
void main() {
  v_local = a_at; v_normal = a_normal; v_colour = a_colour; v_mat = int(a_mat.x + 0.5); v_uv = a_mat.yz;
  v_k = clamp((a_mat.x - floor(a_mat.x + 0.5)) / 0.449, 0.0, 1.0);
  v_high = a_at.y;
  gl_Position = u_view * vec4(a_at * u_scale, 1.0);
}`;
export const PLANT_PICTURE_FS = `${HEAD}
in vec3 v_local; in vec3 v_normal; in vec3 v_colour; flat in int v_mat; in vec2 v_uv; flat in float v_k; in float v_high;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_meanLeaf;
${TREE_GLSL}
#define u_pass 0
${FLORA_GLSL}
layout(location = 0) out vec4 o;
layout(location = 1) out vec4 o1;
void main() {
  // (What is under its ground is never seen.)
  if (v_high < -0.01) discard;
  int is_ = yearOf(v_mat, v_k);
  if (cutFlora(v_mat, v_uv, is_)) discard;
  vec3 n = normalize(v_normal);
  float foliage;
  vec3 col = paintedFlora(v_mat, v_uv, v_local, v_colour, vec3(0.0, 1.0, 0.0), n, foliage, v_k, is_);
  float leaf = foliage > 0.5 && is_ == 0 ? 1.0 : 0.0;
  const vec3 LUMA = vec3(0.3, 0.59, 0.11);
  o = vec4(col * (1.0 - leaf), 1.0);
  o1 = vec4(0.5 + 0.5 * dot(n, u_right), 0.5 + 0.5 * dot(n, u_up), 0.5 * leaf * dot(col, LUMA) / max(0.01, dot(u_meanLeaf, LUMA)), 0.0);
}`;
