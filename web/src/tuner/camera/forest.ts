// Play in 3D's forest (the owner's request, 2026-12-10): the trees of ../trees/ standing where the planet's woods have them (treePlaces.ts; glWoods.ts keeps
// those round the eye), in the trial's own light (its sun and sky, its shadow maps, its clouds, its air), each at the level its size on the screen asks for: in
// full near, its middle level further, its impostor beyond, then a dot of one picture, faded into each other by a dither (glTrees.ts `levelsAt`): never elsewhere,
// never fewer, as far as Graphics says (docs/land-up-close-plan/12-the-trees.md). Their leaves their world's and season's (canopy.ts). The impostors' pictures
// baked once the trees are grown, one layer each of two texture arrays.
import { growKind } from '../trees/grow.ts';
import { FADE_OVER, FLORA_GLSL, FLORA_SOURCES, FRAMES, LEVEL_AT, OCTAHEDRON, SHOWN_GLSL, TREE_GLSL, bakeImpostor, frameAt, impostorGlsl, levelsAt } from '../trees/glTrees.ts';
import { LAG } from '@stargate/shared';
import { STRIDE, type Tree } from '../trees/make.ts';
import { forestLooks, impostorLooks, type LookNow } from './treeYear.ts';
import { ENV, SEED } from './planet.ts';
import { worldForms } from './worldBlock.ts';
import { AIR_GLSL } from './globeGlsl.ts';
import { CORNER_GLSL, OPEN_GLSL, ROUND_GLSL } from './glsl.ts';
import { CROWN_VIEWS, CROWNS_FIRST, crownsOf, LIT_BY_GLSL, FACING_GLSL, RICHER_GLSL, SHADE_GLSL, type Crowns } from './canopy.ts';
import { LAND_SEEN_GLSL } from './light.ts';
import { season, southLater, THIN } from './cover.ts';
import { COMES, type Block, type Run, type Woods } from './glWoods.ts';
import { bigOf, EVERGREEN, footOf, GROVES, leavesOf, POOL, poolOn, SIZES, southOf, treeOf, turnOf, WORDS, type ForestKind } from './treePlaces.ts';
import { planetMade } from './globe.ts';
import { COVERS, coverShares, NOT_ON_MAPS } from './coverMap.ts';
import { drawnGround, type Terrain } from './glTerrain.ts';
import { TREE_OF_GLSL, TREE_SEEN_GLSL } from './treePlacesGlsl.ts';
import { TORCH_GLSL } from './torch.ts';
import { TURF_GLSL } from './turf.ts';

/** Whether a ball, its middle and how far round it, m, is in the view. */
type Seen = (x: number, y: number, z: number, r: number) => boolean;

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
type V3 = readonly [number, number, number];

/** The impostors' pictures, px square: smaller than the model viewer's, for twelve trees' room on the card; their sizes, each half the last, down to a pixel and a half. */
// (64 px a frame: the pool's 39 trees' pictures some 245 MB, as its 12 took 170 at 96.)
const FRAME_PX = 64;
/** The pictures' layers a far tree can name, 8 bits: as many as WebGL2 promises an array of them (MAX_ARRAY_TEXTURE_LAYERS, 256 at least). */
export const LAYERS = 256;
const MIPS = 7;
/** Their copy the crowns' means are read from, so many times halved: 12 px. */
const SMALL = 3;
/** Their texture units: no other's (glLandOnce.ts has up to 25; a far tree reads the sky's tables too). */
const ATLAS_UNITS = [26, 27] as const;
/**
 * Each tree drawn in full or at its middle level: where its foot is, how big (times its own size), its turn, how light, its share of the dither (from, to);
 * whose leaves it has (treePlaces.ts leavesOf), and three spare.
 */
const PLANT = 12;
/**
 * A tree's level goes by its size on the screen (docs/land-up-close-plan/10 phase 3): glTrees.ts's distances (LEVEL_AT, FADE_OVER) are its own size's, seen so
 * big: so many pixels to a metre a metre away. Twice as big a tree, or seen twice as big (a glass, a finer screen): twice as far.
 */
const SEEN_AT = 900;
/**
 * Past its impostor a tree is a dot (`dotVs`): from so far off, over so much more (as LEVEL_AT, m, for a tree of its own size seen at SEEN_AT): some 30 pixels
 * high and less, one picture is enough of it. Its picture read once, its light and the air before it worked out once, what it hides left out: a tenth
 * of an impostor's cost. Millions of them reach as far as one can tell a tree (docs/land-up-close-plan/12-the-trees.md).
 */
const DOTS = { at: 400, over: 80 } as const;
/** The smallest a tree is, of its own size (its own least, in woods at their limit: treePlaces.ts SIZES, cover.ts THIN). */
const LEAST = SIZES[0] * THIN.smallest;
/** How far up a leaf's face is turned, on the whole: what a dot's light is worked out for. */
const DOT_UP = '0.5';
const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));
/** Trees end over the last of how far they are drawn, each its own share of it: from so much of it, over so much. */
const ENDS = [0.84, 0.12, 0.04] as const;

const HEAD = `#version 300 es
precision highp float;
precision highp int;
uniform mat4 u_see;`;
/** Turned round the up way as the trial's things are, radians. */
const SPIN = `vec3 spin(vec3 v, float a) { float c = cos(a), s = sin(a); return vec3(v.x * c - v.z * s, v.y, v.x * s + v.z * c); }`;
/** The forest's light (canopy.ts, the painted woods' too), after the trial's things' (glTrial.ts), and the air before it. */
const LIT = `
uniform vec3 u_direct;
uniform vec3 u_ambient;
uniform vec3 u_grass;
uniform vec4 u_wash;
${LIT_BY_GLSL}
${LAND_SEEN_GLSL}
vec3 litTree(vec3 col, vec3 n, float foliage, float ao, vec3 way, float open_) { return litBy(col, dot(n, u_sunTo), n.y, foliage, ao, max(dot(way, u_sunTo), 0.0), open_); }
vec3 aired(vec3 c, vec4 air, vec4 shine) {
  c = mix(c, air.rgb, air.a);
  return 1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - shine.rgb);
}`;

/** A bare crown's colour seen from afar, as a dot's (its leaves' 0.16, 0.22, 0.1): its branches, grey-brown. */
const BARE_CROWN = [0.17, 0.15, 0.13] as const;
/**
 * Its kind's year (the biomes plan's phase 2): the flora's (trees/glTrees.ts FLORA_GLSL) read from its kind's look now, its north's and its south's
 * (treeYear.ts, set a draw a kind): its leaves fallen, its flowers and its fruit, its own tint against its woods'. Its shadows (`depth`) as its pass 1.
 */
export const yearGlsl = (depth: boolean) => `
uniform vec3 u_toneAs[2]; uniform vec3 u_toneBs[2]; uniform float u_shares[2]; uniform vec4 u_blooms[2]; uniform vec4 u_fruits[2]; uniform float u_budsOf[2];
#define u_toneA u_toneAs[v_h]
#define u_toneB u_toneBs[v_h]
#define u_leaves u_shares[v_h]
#define u_bloom u_blooms[v_h]
#define u_fruit u_fruits[v_h]
#define u_buds u_budsOf[v_h]
#define u_pass ${depth ? 1 : 0}
${FLORA_GLSL.replace(/^\s*uniform vec3 u_toneA;[^\n]*\n/, '\n')}`;

/** A tree in full or at its middle level, many at once: its corners (glTrees.ts's layout), then each one's place, how big, turn, light and share of the dither. */
const meshVs = (depth: boolean) => `${HEAD}
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec3 a_mat;
layout(location = 4) in vec4 a_place;
layout(location = 5) in vec4 a_how;
// Whose leaves it has (PLANT): its wood's and its half of the planet's (treePlaces.ts leavesOf).
layout(location = 6) in vec4 a_how2;
// Each leaf's own number (make.ts treeOf, loose: when it falls, whether it flowers or fruits: its year, treeYear.ts), its half of the planet.
flat out float v_k; flat out int v_h;
${depth ? '' : `// Every wood's leaves now (canopy.ts leavesNow).
uniform vec3 u_leaves[${EVERGREEN + 1}];
// Its leaves' tint.
flat out vec3 v_leaf;`}
uniform vec3 u_eyeAt;
out vec3 v_local; out vec3 v_normal; out vec3 v_colour; flat out int v_mat; out vec2 v_uv; flat out vec4 v_how; out vec3 v_at;
${depth ? '' : TURF_GLSL + ROUND_GLSL + CORNER_GLSL}
${SPIN}
void main() {
  v_local = a_at; v_normal = a_normal; v_colour = a_colour; v_mat = int(a_mat.x + 0.5); v_uv = a_mat.yz; v_how = a_how;
  v_k = clamp((a_mat.x - floor(a_mat.x + 0.5)) / 0.449, 0.0, 1.0);
  v_h = int(a_how2.y + 0.5);
  vec3 at = spin(a_at, a_how.x) * a_place.w + a_place.xyz;
  v_at = at;
${depth ? '' : '  round_(at);\n  v_leaf = u_leaves[int(a_how2.x + 0.5)];'}
  gl_Position = u_see * vec4(at, 1.0);
}`;
/** (The plants' too, plantsGlsl.ts: their models are the flora's.) */
export const meshFs = (depth: boolean) => `${HEAD}
in vec3 v_local; in vec3 v_normal; in vec3 v_colour; flat in int v_mat; in vec2 v_uv; flat in vec4 v_how; in vec3 v_at;
flat in float v_k; flat in int v_h;
${depth ? '' : 'flat in vec3 v_leaf;\nin vec4 v_air;\nin vec4 v_shine;\nuniform vec3 u_sunTo;\nuniform vec3 u_eyeAt;\nuniform bool u_early;'}
${depth ? '' : OPEN_GLSL}
${SHOWN_GLSL}
${TREE_GLSL}
${yearGlsl(depth)}
${SPIN}
${depth ? '' : LIT + TORCH_GLSL}
out vec4 o;
void main() {
  int is_ = yearOf(v_mat, v_k);
  if (cutFlora(v_mat, v_uv, is_)) discard;
${
  depth
    ? '  o = vec4(0.0);\n}'
    : `  if (!shownBy(v_how.zw)) discard;
  // (The first of its two passes in the view: its depth alone, so that the second lights each pixel once, the nearest leaf's: Forest.draw.)
  if (u_early) {
    o = vec4(0.0);
    return;
  }
  vec3 n = normalize(v_normal);
  float foliage;
  vec3 col = paintedFlora(v_mat, v_uv, v_local, v_colour, spin(u_sunTo, -v_how.x), n, foliage, v_k, is_) * v_how.y;
  col *= mix(vec3(1.0), v_leaf, foliage);
  float ao = crownShade(v_local, foliage);
  vec3 world = normalize(spin(n, v_how.x));
  vec3 way = normalize(v_at - u_eyeAt);
  float open_ = openAt(v_at, world) * v_shine.w;
  // (His flashlight's light, torch.ts: through the leaves a little, less of it inside the crown.)
  // (What it reflects, lit by the star and the sky through the air, through the eye's curve: docs/real-sky-plan/05 phase 2.)
  o = vec4(aired(asSeen(litTree(reflects(col), world, foliage, ao, way, open_)) + col * ao * torchOn(v_at - u_eyeAt, world, 0.6 * foliage), v_air, v_shine), 1.0);
}`
}`;

/** A tree's impostor, many at once, any of the pool: a square turned to the eye (to the sun, for the shadows), its pictures read from the arrays. */
const impostorVs = (depth: boolean) => `${HEAD}
layout(location = 0) in vec2 a_corner;
// A kept tree (treePlaces.ts Trees).
layout(location = 4) in uvec3 a_tree;
// Each tree's sphere in its own frame: its middle, its radius, m.
uniform vec4 u_spheres[${POOL.length}];
// Each of the pool's trees' layer of the pictures (-1: its world grows none).
uniform int u_layerOf[${POOL.length}];
// Each tree's look now, its north's and its south's (treeYear.ts impostorLooks): its tint against its woods', how many of its leaves are on it.
uniform vec4 u_looks[${2 * POOL.length}];
flat out vec4 v_look;
uniform vec3 u_eyeAt;
// How big things are seen (SEEN_AT): a metre's pixels, a metre away, over its; how far trees are drawn, m.
uniform float u_zoom;
uniform float u_reach;
uniform float u_toSun;
${TREE_OF_GLSL}${depth ? '' : TREE_SEEN_GLSL}
out vec3 v_p; out vec3 v_centre; flat out vec4 v_how; flat out float v_radius; flat out vec3 v_toward; flat out float v_gone;
${depth ? 'uniform vec3 u_sunTo;' : `// How high each tree is, of its own size, m; its leaves' tint, how high over it its neighbours' shade begins (canopy.ts SHADE).
uniform float u_tops[${POOL.length}];
flat out vec4 v_own;
` + TURF_GLSL + ROUND_GLSL + CORNER_GLSL + SHADE_GLSL}
${SPIN}
void main() {
  int kind = treeKind(a_tree);
  int layer_ = u_layerOf[kind];
  if (layer_ < 0) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  vec4 sphere = u_spheres[kind];
  vec3 own = treeTurn(a_tree);
  float size = treeSize(a_tree);
  vec3 centre = ${depth ? 'treeAt' : 'treeSeen'}(a_tree) + spin(sphere.xyz, own.x) * size;
  float r = sphere.w * size;
  vec3 toward = u_toSun > 0.5 ? u_sunTo : normalize(u_eyeAt - centre);
  vec3 side = cross(vec3(0.0, 1.0, 0.0), toward);
  vec3 right = length(side) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(side);
  vec3 up = cross(toward, right);
  float off = length(u_eyeAt - centre);
  // Its share of the dither: as its middle level gives way, by its size on the screen; as its block came; gone where trees end, each a little its own.
  float k = min(u_block[3].z, clamp((off * u_zoom / size - ${LEVEL_AT.mid - FADE_OVER.mid / 2}.0) / ${FADE_OVER.mid}.0, 0.0, 1.0));
  k *= 1.0 - clamp((off / u_reach - ${ENDS[0]} - ${ENDS[1]} * own.z) / ${ENDS[2]}, 0.0, 1.0);
  // (And how far it has given way to a dot: from there on, the other pixels.)
  float gone = clamp((off * u_zoom / size - ${DOTS.at}.0) / ${DOTS.over}.0, 0.0, 1.0);
  if (u_toSun > 0.5) { k = 1.0; gone = 0.0; }
  v_gone = gone;
  if (k <= gone) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  v_how = vec4(own.x, own.y, float(layer_), k);
  v_look = u_looks[kind * 2 + treeSouth(a_tree)];
  v_p = (right * a_corner.x + up * a_corner.y) * r;
  v_centre = centre;
  v_radius = r;
  v_toward = toward;
  vec3 at = centre + v_p;
${depth ? '' : '  round_(at);\n  v_own = vec4(treeLeaves(a_tree) * v_look.rgb, centre.y + (u_tops[kind] - sphere.y) * size - shadeUnder(treeGround(a_tree), treeThick(a_tree), own.z));'}
  gl_Position = u_see * vec4(at, 1.0);
}`;
const impostorFs = (depth: boolean) => `${HEAD}
in vec3 v_p; in vec3 v_centre; flat in vec4 v_how; flat in float v_radius; flat in vec3 v_toward; flat in float v_gone; flat in vec4 v_look;
${depth ? '' : 'flat in vec4 v_own;\nin vec4 v_air;\nin vec4 v_shine;\nuniform vec3 u_sunTo;\nuniform vec3 u_eyeAt;'}
precision highp sampler2DArray;
uniform sampler2DArray u_colours;
uniform sampler2DArray u_surfaces;
${depth ? '' : OPEN_GLSL}
${SHOWN_GLSL}
${impostorGlsl(true)}
${SPIN}
${depth ? '' : LIT + TORCH_GLSL}
out vec4 o;
void main() {
  if (!shownBy(vec2(v_gone, v_how.w))) discard;
  vec3 col, n; float depth, foliage, ao;
  // (Its pictures are of the tree as it stands in its own frame: so is the eye's way, and what it shows.)
  if (!impostorAt(u_colours, u_surfaces, v_how.z, v_radius, spin(v_p, -v_how.x), spin(v_toward, -v_how.x), col, n, depth, foliage, ao)) discard;
  vec3 at = v_centre + v_p + v_toward * depth * v_radius;
  // (Its leaves thinned by its year, as its pictures have them in full: so many of its leaves' pixels gone, by where they are in it, a tree's own.)
  if (foliage > 0.5 && fract(sin(dot(floor(spin(at - v_centre, -v_how.x) / 0.35), vec3(12.9898, 78.233, 37.719)) + v_how.z * 7.13) * 43758.5453) >= v_look.a) discard;
  vec4 clip = u_see * vec4(at, 1.0);
  gl_FragDepth = clamp(gl_DepthRange.near + gl_DepthRange.diff * (clip.z / clip.w * 0.5 + 0.5), 0.0, 1.0);
${
  depth
    ? '  o = vec4(0.0);\n}'
    : `  vec3 world = normalize(spin(n, v_how.x));
  float open_ = openAt(at, world) * v_shine.w;
  // (Past the sun's maps, its neighbours' shade.)
  open_ *= mix(smoothstep(-1.0, 1.0, at.y - v_own.w), 1.0, mapped_);
  vec3 own_ = col * mix(vec3(1.0), v_own.rgb, foliage) * v_how.y;
  o = vec4(aired(asSeen(litTree(reflects(own_), world, foliage, ao, normalize(at - u_eyeAt), open_)) + own_ * ao * torchOn(at - u_eyeAt, world, 0.6 * foliage), v_air, v_shine), 1.0);
}`
}`;

/**
 * A far tree, one point of the card's. All that can be is worked out once a tree: which of its pictures the eye sees (the nearest of those round it) and how that
 * lies on the screen; its light in the shade and how much more in the sun, the air before it folded in, as the land's is (glTrial.ts: near the ground airAt's,
 * from high up the planet's own, airAlong); the light the air adds. Handed to its pixels in eight whole numbers: a point's cost on the card is mostly what it
 * hands over (28 numbers apart: two and a half times as slow, 2026-12-12).
 */
const DOT_GLSL = `
// Three numbers, 0 to 4, in one of 30 bits, by their roots: as fine in the dark.
uint in30(vec3 c) { uvec3 k = uvec3(sqrt(clamp(c * 0.25, 0.0, 1.0)) * 1023.0 + 0.5); return k.x | (k.y << 10) | (k.z << 20); }
vec3 from30(uint v) { vec3 k = vec3(uvec3(v, v >> 10, v >> 20) & 1023u) / 1023.0; return 4.0 * k * k; }`;
const dotVs = `${HEAD}
// (Its crowns' mean colours, the land's too: canopy.ts.)
uniform vec4 u_crowns[${2 * CROWN_VIEWS}];
layout(location = 4) in uvec3 a_tree;
uniform vec4 u_spheres[${POOL.length}];
// Each of the pool's trees' layer of the pictures (-1: its world grows none).
uniform int u_layerOf[${POOL.length}];
// Each tree's look now (treeYear.ts impostorLooks): how many of its leaves are on it, its tint against its woods'.
uniform vec4 u_looks[${2 * POOL.length}];
uniform vec3 u_eyeAt;
uniform float u_zoom;
uniform float u_reach;
// The window, px.
uniform vec2 u_window;
${TREE_OF_GLSL}${TREE_SEEN_GLSL}
// Its picture (4 bits each way), its layer of the pictures (8: LAYERS), how small its copy is (7), its share of the dither (8), whether the sun is behind the
// picture (1); how it lies on the screen; the sun's way in its frame; its leaves' tint.
flat out uvec4 v_its;
// Its light in the shade; how much more in the sun; the air's own; how high in it its neighbours' shade begins (8 bits, of its ball: -1.5 to 1), how much of the
// sun's light it has wherever it faces, the light let through its leaves (8, to 2).
flat out uvec4 v_light;
// (One over what its crown reflects on the whole: its light below is as the eye sees it on that.)
flat out float v_tone;
uniform float u_tops[${POOL.length}];
${TURF_GLSL}${ROUND_GLSL}${CORNER_GLSL}${SHADE_GLSL}
${AIR_GLSL}
${OCTAHEDRON}
${SPIN}
${LIT}
${DOT_GLSL}
void main() {
  gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
  gl_PointSize = 1.0;
  v_its = uvec4(0u);
  v_light = uvec4(0u);
  int kind = treeKind(a_tree);
  int layer_ = u_layerOf[kind];
  if (layer_ < 0) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  vec4 sphere = u_spheres[kind];
  vec3 own = treeTurn(a_tree);
  float size = treeSize(a_tree);
  vec3 centre = treeSeen(a_tree) + spin(sphere.xyz, own.x) * size;
  float r = sphere.w * size;
  vec3 toward = u_eyeAt - centre;
  float off = length(toward);
  toward /= off;
  // Its share of the dither: from where its impostor gives way; as its block came; gone where trees end, each a little its own.
  float from = clamp((off * u_zoom / size - ${DOTS.at}.0) / ${DOTS.over}.0, 0.0, 1.0);
  float to = u_block[3].z * (1.0 - clamp((off / u_reach - ${ENDS[0]} - ${ENDS[1]} * own.z) / ${ENDS[2]}, 0.0, 1.0));
  vec4 clip = u_see * vec4(centre, 1.0);
  float px = 2.0 * r * ${SEEN_AT}.0 / u_zoom / max(clip.w, 0.01);
  // (Out of the view: none of the rest is worked out.)
  vec2 edge = clip.w + 2.0 * px / u_window * clip.w;
  if (min(from, to) <= 0.0 || clip.w <= 0.0 || any(greaterThan(abs(clip.xy), edge))) return;
  gl_Position = clip;
  gl_PointSize = max(1.0, px);
  // The picture of it the eye's way is nearest, and the way that one's up lies on the screen.
  vec3 local = spin(toward, -own.x);
  vec2 cell = floor((octOf(local) * 0.5 + 0.5) * ${FRAMES - 1}.0 + 0.5);
  vec3 d = wayOf(-1.0 + 2.0 * cell / ${FRAMES - 1}.0);
  vec3 right, up;
  frameOf(d, right, up);
  vec3 side = cross(vec3(0.0, 1.0, 0.0), toward);
  side = length(side) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(side);
  vec4 tip = u_see * vec4(centre + cross(toward, side) * r, 1.0);
  vec2 lies = (tip.xy / tip.w - clip.xy / clip.w) * u_window;
  lies = length(lies) < 1e-4 ? vec2(0.0, 1.0) : normalize(lies);
  float small = clamp(log2(${FRAME_PX}.0 / max(px, 1.0)) - 0.5, 0.0, ${MIPS - 1}.0);
  vec3 sun = spin(u_sunTo, -own.x);
  sun = vec3(dot(sun, right), dot(sun, up), dot(sun, d));
  vec3 leaf = treeLeaves(a_tree);
  v_its = uvec4(uint(cell.x) | (uint(cell.y) << 4) | (uint(layer_) << 8) | (uint(small * ${f(127 / (MIPS - 1))} + 0.5) << 16) | (uint(min(from, to) * 255.0 + 0.5) << 23) | (sun.z < 0.0 ? 1u << 31 : 0u), packSnorm2x16(lies), packSnorm2x16(sun.xy), in30(leaf));
  // Its light, a white leaf's whose face is turned a little up: wholly in the shade, then in the sun, turned from it and to it.
  round_(centre);
  float behind = max(-dot(toward, u_sunTo), 0.0);
  vec3 shade = litLight(vec3(own.y), 0.0, ${DOT_UP}, 1.0, 1.0, behind, 0.0);
  vec3 from_ = litLight(vec3(own.y), 0.0, ${DOT_UP}, 1.0, 1.0, behind, v_shine.w);
  vec3 more = litLight(vec3(own.y), 1.0, ${DOT_UP}, 1.0, 1.0, behind, v_shine.w) - from_;
  float always = dot(from_ - shade, vec3(1.0)) / max(dot(more, vec3(1.0)), 1e-5);
  float line = ((u_tops[kind] - sphere.y) * size - shadeUnder(treeGround(a_tree), treeThick(a_tree), own.z)) / r;
  // The air before it: how much of that is left, what it adds (the low sun's wash before it, the land's).
  vec3 left = (1.0 - v_air.a) * (1.0 - v_shine.rgb);
  vec3 added = v_air.rgb * v_air.a * (1.0 - v_shine.rgb) + v_shine.rgb;
  float g = u_globe.x;
  if (g > 0.0) {
    vec3 through, shines;
    airAlong(u_frame[1] * (1.0 + u_globe.y), u_frame * -toward, 0.0, off / R_, 8, through, shines);
    // (What the eye has adapted to of it, over a bright planet from high up: the land's landSeen, at about a tree's own colour.)
    vec3 seen = vec3(1.0);
    if (u_adapted.x > 0.0 && u_adapted.x < 0.5) {
      // (A crown, or as many of its leaves as are on it now, its bare branches seen through the rest: its year, treeYear.ts.)
      vec4 look_ = u_looks[kind * 2 + treeSouth(a_tree)];
      vec3 its = clamp(mix(vec3(${BARE_CROWN.join(', ')}), vec3(0.16, 0.22, 0.1) * leaf * look_.rgb, look_.a) * (shade + 0.5 * more), 0.001, 0.999);
      seen = (1.0 - pow(1.0 - its, vec3(2.0 * u_adapted.x))) / its;
    }
    left = mix(left, through * (1.0 - shines) * seen, g);
    added = mix(added, shines, g);
  }
  // (The eye's curve worked out once a dot, at its crown's mean light, not at each of its pixels (a far tree is a few of them; at each, twice the
  // trees' time): what its leaves reflect on the whole, as its crowns are seen from afar (canopy.ts), its light as the eye sees it on that, 0 to 1
  // as in30 holds it (the light itself is up to some ten times that): docs/real-sky-plan/05 phase 2.)
  // (Its pictures' mean colour, its firs' or its broadleaves' (canopy.ts crownsOf, from the eye a little up), times its leaves' tint now, as its
  // pixels are: what it reflects on the whole. An estimate of a dark crown had made every far tree glow, the curve's share over it, 2026-12-14.)
  float bright_ = max(dot(reflects(u_crowns[(CONIFER_OF[treeKind(a_tree)] ? 0 : ${CROWN_VIEWS}) + 1].rgb * leaf), vec3(0.2126, 0.7152, 0.0722)), 1e-4);
  float mean_ = bright_ * dot(shade + 0.5 * more, vec3(0.2126, 0.7152, 0.0722));
  // (The eye's curve linear here, as at the crown's mean; the screen's encoding, which bends each colour apart, at each pixel.)
  float seenAs_ = bright_ * (1.0 - exp(-mean_)) / max(mean_, 1e-6);
  shade *= seenAs_;
  more *= seenAs_;
  v_tone = 1.0 / bright_;
  v_light = uvec4(in30(shade * left), in30(more * left), in30(added), uint(clamp((line + 1.5) / 2.5, 0.0, 1.0) * 255.0 + 0.5) | (uint(clamp(0.5 * always, 0.0, 1.0) * 255.0 + 0.5) << 8));
}`;
const dotFs = `${HEAD}
${LAND_SEEN_GLSL}
flat in uvec4 v_its;
flat in uvec4 v_light;
flat in float v_tone;
precision highp sampler2DArray;
uniform sampler2DArray u_colours;
uniform sampler2DArray u_surfaces;
// How much of a pixel its picture must cover to show in it (its samples are in or out by how much: alpha to coverage).
uniform float u_cut;
${SHOWN_GLSL}
${OCTAHEDRON}
${DOT_GLSL}
${RICHER_GLSL}
${FACING_GLSL}
out vec4 o;
void main() {
  uint its = v_its.x;
  if (!shownBy(vec2(0.0, float((its >> 23) & 255u) / 255.0))) discard;
  vec2 lies = unpackSnorm2x16(v_its.y);
  vec2 p = vec2(2.0 * gl_PointCoord.x - 1.0, 1.0 - 2.0 * gl_PointCoord.y);
  vec2 f = vec2(p.x * lies.y - p.y * lies.x, dot(p, lies));
  if (max(abs(f.x), abs(f.y)) > 0.995) discard;
  vec2 cell = vec2(its & 15u, (its >> 4) & 15u);
  vec3 at = vec3((cell + 0.5 + 0.5 * f) / ${FRAMES}.0, float((its >> 8) & 255u));
  float small = float((its >> 16) & 127u) / ${f(127 / (MIPS - 1))};
  vec4 c = textureLod(u_colours, at, small);
  if (c.a < u_cut) discard;
  vec4 s = textureLod(u_surfaces, at, small) / c.a;
  vec2 xy = s.xy * 2.0 - 1.0;
  float z = sqrt(max(0.0, 1.0 - dot(xy, xy)));
  vec2 to = unpackSnorm2x16(v_its.z);
  vec3 sun = vec3(to, sqrt(max(0.0, 1.0 - dot(to, to))) * ((its >> 31) > 0u ? -1.0 : 1.0));
  // (As glTrees.ts impostorAt has it: leaf or wood, how much light is left in the crown; then as canopy.ts litBy has its light.)
  bool leaf = s.w > 0.3;
  float ao = leaf ? clamp((s.w - 0.25) / 0.75, 0.0, 1.0) : 1.0;
  float facing = dot(vec3(xy, z), sun);
  float d = litFacing(facing, leaf ? 1.0 : 0.0);
  float high = wayOf(-1.0 + 2.0 * cell / ${FRAMES - 1}.0).y;
  float flat_ = sqrt(max(0.0, 1.0 - high * high));
  float up = xy.y * flat_ + z * high;
  // (The sun on it over its neighbours' shade: how high in its ball this is.)
  float lit = smoothstep(-0.15, 0.15, f.y * flat_ + (2.0 * s.z - 1.0) * high - (float(v_light.w & 255u) / 255.0 * 2.5 - 1.5));
  float always = float((v_light.w >> 8) & 255u) / 127.5;
  // (What it reflects, over its crown's on the whole, lit as the eye sees it on that (its vertex shader), the air's light added after: docs/real-sky-plan/05
  // phase 2.)
  vec3 col = reflects(c.rgb / c.a * (leaf ? from30(v_its.w) : vec3(1.0))) * v_tone * (from30(v_light.x) * mix(0.5, 1.0, ao) * (1.0 + 0.16 * (up - ${DOT_UP})) + from30(v_light.y) * lit * (always + d * mix(0.75, 1.0, ao)));
  // (For the screen, sRGB, colour by colour, as asSeen ends: its fit of three roots.)
  vec3 t_ = clamp(richer(col), 0.0, 1.0);
  vec3 s1_ = sqrt(t_);
  vec3 s2_ = sqrt(s1_);
  o = vec4(min(0.662002687 * s1_ + 0.68412206 * s2_ - 0.323583601 * sqrt(s2_) - 0.022541147 * t_ + from30(v_light.z), vec3(1.0)), c.a);
}`;

/** How high a tree's corners go, m. */
const highest = (corners: Float32Array) => {
  let top = 0;
  for (let i = 1; i < corners.length; i += STRIDE) top = Math.max(top, corners[i]!);
  return top;
};

type Part = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };
type Levels = { full: Part; mid: Part };

export class Forest {
  private readonly gl: WebGL2RenderingContext;
  private readonly make: (vs: string, fs: string) => Made;
  /** The programs: for the picture (each its uniforms set with the trial's: `all`), and for the shadows. */
  readonly main: { mesh: Made; impostor: Made; dot: Made };
  readonly depth: { mesh: Made; impostor: Made };
  /** What bakes the impostors: asked for with the rest, as the trial asks for its programs (compiled aside, ready later). */
  private readonly baker: Made;
  private trees: (Tree | undefined)[] = [];
  private parts: (Levels | undefined)[] = [];
  /** Which of the pool's trees its world can grow (treePlaces.ts poolOn); each one's layer of the pictures (-1: none); how many layers. */
  private readonly present: boolean[];
  private readonly layerOf: Int32Array;
  private readonly layers: number;
  private atlas: { colours: WebGLTexture; surfaces: WebGLTexture } | null = null;
  private square: Part;
  private readonly points: WebGLVertexArrayObject;
  /** How much of a pixel a far tree's picture covers to show in it (`dotFs`). */
  private readonly cut: number;
  /** How high each of its trees is, m. */
  private tops: number[] | null = null;
  /** Its crowns on the whole (canopy.ts), read off its impostors' pictures once they are painted. */
  crowns: Crowns = CROWNS_FIRST;
  /** Per tree and level: the places drawn this beat, the buffer they are in. */
  private lists: Record<string, WebGLBuffer> = {};

  /** The near trees drawn as models, and those left out as out of the view (`gather`), since whoever reads them last set them to 0. */
  counts = { models: 0, outOfView: 0 };
  constructor(gl: WebGL2RenderingContext, make: (vs: string, fs: string) => Made) {
    this.gl = gl;
    this.make = make;
    this.main = { mesh: make(meshVs(false), meshFs(false)), impostor: make(impostorVs(false), impostorFs(false)), dot: make(dotVs, dotFs) };
    this.depth = { mesh: make(meshVs(true), meshFs(true)), impostor: make(impostorVs(true), impostorFs(true)) };
    // (Baked by the flora's own program, which knows all their materials: glTrees.ts FLORA_SOURCES, in full leaf.)
    this.baker = make(...FLORA_SOURCES());
    this.square = this.squareOf();
    // (A block's trees as points, one a vertex: `dots`.)
    this.points = gl.createVertexArray()!;
    gl.bindVertexArray(this.points);
    gl.enableVertexAttribArray(4);
    gl.bindVertexArray(null);
    this.cut = (gl.getParameter(gl.SAMPLES) as number) > 0 ? 0.12 : 0.4;
    // (The flora's trees, each kind in its three ages at its real height: trees/kinds.ts, the biomes plan's phase 2; those of its own world alone, their
    // pictures each a layer: treePlaces.ts poolOn.)
    const made = planetMade();
    // (A beach is on no map but along every coast of a world with water and plants: coverMap.ts NOT_ON_MAPS.)
    const shares = made ? Float32Array.from(coverShares(made.map)) : null;
    if (shares && made!.map.kit.noWater < 0.5 && made!.map.kit.noPlants < 0.5) for (const c of NOT_ON_MAPS) shares[COVERS.indexOf(c)] = 1;
    this.present = poolOn(shares, worldForms().bits);
    let n = 0;
    this.layerOf = Int32Array.from(this.present, (p) => (p ? n++ : -1));
    this.layers = Math.max(1, n);
    POOL.forEach(({ name, variant }, i) => this.present[i] && void growKind(name, variant).then((t) => (this.trees[i] = t)));
  }

  /** The programs whose uniforms the trial sets with its own. */
  get all(): Made[] {
    return [this.main.mesh, this.main.impostor, this.main.dot, this.depth.mesh, this.depth.impostor];
  }

  /** All its trees grown, their impostors baked: the forest stands (the page shows its view once it does). */
  get ready(): boolean {
    return !!this.atlas;
  }
  /** All its trees grown: all it needs but the pictures of their impostors, baked the next beat. */
  get grown(): boolean {
    return POOL.every((_, i) => !this.present[i] || this.trees[i]);
  }
  /** Bakes the impostors once the trees are grown (at the start of a beat: it takes the card's target for a moment). */
  prepare() {
    if (!this.atlas && this.baker.p && this.grown) this.bake();
  }

  private squareOf(): Part {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0);
    // (Its trees', one an instance, from their block's buffer: `impostors`.)
    gl.enableVertexAttribArray(4);
    gl.vertexAttribDivisor(4, 1);
    gl.bindVertexArray(null);
    return { vao, buffers: [buffer], count: 6 };
  }

  /** A tree's corners on the card, with room for the places of many. */
  private meshOf(data: Float32Array): Part {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    for (let k = 0; k < 4; k++) {
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, 3, gl.FLOAT, false, STRIDE * 4, k * 12);
    }
    gl.bindVertexArray(null);
    return { vao, buffers: [buffer], count: data.length / STRIDE };
  }

  /** Places (PLANT numbers each) as a mesh's instances, in its vertex array. */
  private placesIn(vao: WebGLVertexArrayObject, buffer: WebGLBuffer) {
    const gl = this.gl;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    for (const [at, from] of [[4, 0], [5, 4], [6, 8]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, 4, gl.FLOAT, false, PLANT * 4, from * 4);
      gl.vertexAttribDivisor(at, 1);
    }
  }

  /** The four impostors baked (glTrees.ts `bakeImpostor`), each copied into its layer of the two arrays. */
  private bake() {
    const gl = this.gl;
    const side = FRAMES * FRAME_PX;
    const array = () => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, MIPS, gl.RGBA8, side, side, this.layers);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      return t;
    };
    const atlas = { colours: array(), surfaces: array() };
    const baker = this.baker;
    const read = gl.createFramebuffer()!;
    POOL.forEach((_, i) => {
      const layer = this.layerOf[i]!;
      if (layer < 0) return;
      const tree = this.trees[i]!;
      const full = this.meshOf(tree.full);
      const mid = this.meshOf(tree.mid);
      this.parts[i] = { full, mid };
      // (In its world's own bark: forms.ts.)
      const bark = worldForms().bark;
      const baked = bakeImpostor(gl, baker.p, baker.u, { ...tree, bark: [0, 1, 2].map((c) => tree.bark[c]! * bark[c]!) as typeof tree.bark }, full, FRAME_PX);
      for (const [from, into] of [[baked.colour, atlas.colours], [baked.surface, atlas.surfaces]] as const) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, read);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, from, 0);
        gl.bindTexture(gl.TEXTURE_2D_ARRAY, into);
        gl.copyTexSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, layer, 0, 0, side, side);
        gl.deleteTexture(from);
      }
    });
    gl.deleteProgram(baker.p);
    // (Each tree's pictures small, read back once: what the woods' crowns are on the whole, for the land painted as woods, canopy.ts.)
    const small = [atlas.colours, atlas.surfaces].map((t) => {
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
      gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
      gl.bindFramebuffer(gl.FRAMEBUFFER, read);
      return Array.from({ length: this.layers }, (_, layer) => {
        const out = new Uint8Array((side >> SMALL) ** 2 * 4);
        gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t, SMALL, layer);
        gl.readPixels(0, 0, side >> SMALL, side >> SMALL, gl.RGBA, gl.UNSIGNED_BYTE, out);
        return out;
      });
    });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(read);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, null);
    this.crowns = crownsOf(small[0]!, small[1]!, POOL.map((_, i) => this.trees[i]?.radius ?? 0), FRAMES, FRAME_PX >> SMALL, (i, j) => frameAt(i, j).way[1], this.layerOf);
    this.atlas = atlas;
  }

  /** How big things are seen, from a metre's pixels a metre away (the view's `focal` times its pixels' ratio): the distances of a tree's levels times this. */
  static zoomOf = (focal: number) => SEEN_AT / Math.max(1, focal);

  /**
   * The trees near enough to be drawn as models this beat, sorted by tree and level, with each one's share of the dither (`levelsAt`), from `beyond` to `within`
   * of the eye, m, those in the view alone (`seen`: a ball in it; the owner's request, 2026-12-13: nothing drawn that cannot be seen); `only`: their middle level
   * alone, all of it, those within `reach` of `at` (for the shadows, wherever they are).
   */
  private gather(woods: Woods, eye: V3, zoom: number, now: number, [beyond, within]: readonly [number, number], only?: { at: V3; reach: number }, seen?: Seen) {
    const lists: Record<string, number[]> = {};
    const most = ((LEVEL_AT.mid + FADE_OVER.mid / 2) * (SIZES[0] + SIZES[1])) / zoom;
    if (!only && beyond > most) return lists;
    const at = only?.at ?? eye;
    woods.near(at[0], at[2], only ? only.reach : most + 2, (x, z, k, block) => {
      const [place, kept, lies] = [block.trees.words[k]!, block.trees.words[k + 1]!, block.trees.words[k + 2]!];
      const y = footOf(block.trees, kept);
      const tree = treeOf(kept);
      // (Taller where its world pulls less: forms.ts, as the card's treeSize.)
      const size = bigOf(kept) * worldForms().tall;
      const [turn, light] = turnOf(place);
      if (only) return void (lists[`${tree} mid`] ??= []).push(x, y, z, size, turn, light, 0, 1, 0, 0, 0, 0);
      // (From its middle, as its impostor has it.)
      // (A tree its world cannot grow: none drawn, treePlaces.ts poolOn.)
      if (!this.trees[tree]) return;
      const { centre, radius } = this.trees[tree]!;
      const [c, s] = [Math.cos(turn), Math.sin(turn)];
      const [mx, my, mz] = [x + (centre[0] * c - centre[2] * s) * size, y + centre[1] * size, z + (centre[0] * s + centre[2] * c) * size];
      const off = Math.hypot(mx - eye[0], my - eye[1], mz - eye[2]);
      if (off > most || off - radius * size > within || off + radius * size < beyond) return;
      if (seen && !seen(mx, my, mz, radius * size)) return void this.counts.outOfView++;
      this.counts.models++;
      const come = Math.min(1, (now - block.since) / COMES);
      const own = [leavesOf(kept, lies), southOf(lies), 0, 0];
      for (const { level, shown } of levelsAt((off * zoom) / size)) if (level !== 'impostor' && shown[0] < come) (lists[`${tree} ${level}`] ??= []).push(x, y, z, size, turn, light, shown[0], Math.min(shown[1], come), ...own);
    });
    return lists;
  }

  /** Draws the meshes of the gathered trees with `made` (its uniforms set); `again`: as they were just drawn, their places already sent. */
  private drawMeshes(lists: Record<string, number[]>, made: Made, tag: string, again = false) {
    const gl = this.gl;
    for (const [key, list] of Object.entries(lists)) {
      const [which, level] = key.split(' ') as [string, 'full' | 'mid'];
      const tree = this.trees[Number(which)];
      const parts = this.parts[Number(which)];
      if (!tree || !parts) continue;
      const part = parts[level];
      const buffer = (this.lists[`${tag} ${key}`] ??= gl.createBuffer()!);
      if (!again) {
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
        gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(list), gl.DYNAMIC_DRAW);
      }
      this.placesIn(part.vao, buffer);
      gl.uniform3fv(made.u.u_bark!, [0, 1, 2].map((c) => tree.bark[c]! * worldForms().bark[c]!));
      gl.uniform3fv(made.u.u_crown!, tree.crown);
      gl.uniform3fv(made.u.u_crownSize!, tree.crownSize.map((v) => Math.max(0.3, v)));
      this.lookOf(made, POOL[Number(which)]!.name);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, part.count, list.length / PLANT);
    }
    gl.bindVertexArray(null);
  }

  /** Its trees' looks now (treeYear.ts), its north's and its south's: worked out once a beat's season. */
  private year: { at: number; of: typeof ENV; north: Record<ForestKind, LookNow>; south: Record<ForestKind, LookNow>; impostors: Float32Array } | null = null;
  private yearNow() {
    const at = season.phase - LAG;
    if (this.year?.at !== at || this.year.of !== ENV) {
      const south = at + southLater(ENV, SEED);
      const blossom = worldForms().blooms.blossom;
      this.year = { at, of: ENV, north: forestLooks(at, blossom), south: forestLooks(south, blossom), impostors: impostorLooks(at, south, this.year?.impostors, blossom) };
    }
    return this.year;
  }
  /** A kind's look now, for its models' draw. */
  private lookOf(made: Made, name: ForestKind) {
    if (!made.u.u_toneAs) return;
    const { north, south } = this.yearNow();
    const [n, s] = [north[name], south[name]];
    const gl = this.gl;
    gl.uniform3fv(made.u.u_toneAs, [...n.toneA, ...s.toneA]);
    gl.uniform3fv(made.u.u_toneBs!, [...n.toneB, ...s.toneB]);
    gl.uniform1fv(made.u.u_shares!, [n.leaves, s.leaves]);
    gl.uniform4fv(made.u.u_blooms!, [...n.bloom, ...s.bloom]);
    gl.uniform4fv(made.u.u_fruits!, [...n.fruit, ...s.fruit]);
    gl.uniform1fv(made.u.u_budsOf!, [n.buds, s.buds]);
  }
  private spheres(made: Made) {
    this.gl.uniform4fv(made.u.u_spheres!, POOL.flatMap((_, i) => (this.trees[i] ? [...this.trees[i]!.centre, this.trees[i]!.radius] : [0, 0, 0, 0])));
    if (made.u.u_layerOf) this.gl.uniform1iv(made.u.u_layerOf, this.layerOf);
    if (made.u.u_looks) this.gl.uniform4fv(made.u.u_looks, this.yearNow().impostors);
    if (made.u.u_tops) this.gl.uniform1fv(made.u.u_tops, (this.tops ??= POOL.map((_, i) => (this.trees[i] ? highest(this.trees[i]!.mid) : 0))));
  }
  private bindAtlas(made: Made) {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNITS[0]);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.atlas!.colours);
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNITS[1]);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.atlas!.surfaces);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(made.u.u_colours!, ATLAS_UNITS[0]);
    gl.uniform1i(made.u.u_surfaces!, ATLAS_UNITS[1]);
  }

  /** Draws so many of some blocks' trees as impostors, or as `dots` (`made`: their program, in use, its uniforms set). */
  private impostors(made: Made, runs: readonly Run[], now: number, dots = false, land: Terrain | null = null) {
    const gl = this.gl;
    const u = made.u;
    if (u.u_pieces) drawnGround(gl, u, land);
    this.spheres(made);
    this.bindAtlas(made);
    gl.bindVertexArray(dots ? this.points : this.square.vao);
    let of: Block | null = null;
    const block = new Float32Array(16);
    const on = new Float32Array(8).fill(-1);
    for (const r of runs) {
      if (of !== r.block) {
        of = r.block;
        block.set(of.fit);
        block.set([of.trees.low, of.trees.range, Math.min(1, (now - of.since) / COMES), 0], 12);
        gl.uniform4fv(u.u_block!, block);
        if (u.u_on) gl.uniform4fv(u.u_on, land ? land.blockAt(of.face, of.i, of.j, on) : on);
        gl.bindBuffer(gl.ARRAY_BUFFER, of.buffer);
      }
      gl.vertexAttribIPointer(4, WORDS, gl.UNSIGNED_INT, 4 * WORDS, r.first * 4 * WORDS);
      if (dots) gl.drawArrays(gl.POINTS, 0, r.count);
      else gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, r.count);
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    gl.bindVertexArray(null);
  }

  /**
   * Draws the woods' trees, seen with `see` from `eye`, `zoom` (`zoomOf`) and as far as `reach`, those from `beyond` to `within` of the eye, m: as models the near
   * ones, then as impostors, then as dots the rest, those of `runs` (glWoods.ts); far off, on the land as it is drawn (`land`; null: ?terrain=old).
   */
  draw(see: readonly number[], eye: V3, woods: Woods, runs: readonly Run[], land: Terrain | null, { zoom, reach, now, within, beyond, seen }: { zoom: number; reach: number; now: number; within: number; beyond: number; seen?: Seen }) {
    const gl = this.gl;
    if (!this.ready) return;
    let made = this.main.mesh;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, see);
    // (Twice: their depth alone, then lit where theirs is the nearest, each pixel once however many leaves are behind it: their cut-outs keep the card from
    // leaving out by itself what is hidden, and lighting them was most of a frame in the woods, 2026-12-13.)
    const lists = this.gather(woods, eye, zoom, now, [beyond, within], undefined, seen);
    gl.colorMask(false, false, false, false);
    gl.uniform1i(made.u.u_early!, 1);
    this.drawMeshes(lists, made, 'see');
    gl.colorMask(true, true, true, true);
    gl.depthMask(false);
    gl.uniform1i(made.u.u_early!, 0);
    this.drawMeshes(lists, made, 'see', true);
    gl.depthMask(true);
    made = this.main.impostor;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, see);
    gl.uniform1f(made.u.u_toSun!, 0);
    gl.uniform1f(made.u.u_zoom!, zoom);
    gl.uniform1f(made.u.u_reach!, reach);
    // (A run of them has both where some of its trees are near enough for an impostor, some far enough for a dot.)
    this.impostors(made, runs.filter((r) => r.from < ((DOTS.at + DOTS.over) * (SIZES[0] + SIZES[1])) / zoom), now, false, land);
    made = this.main.dot;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, see);
    gl.uniform1f(made.u.u_zoom!, zoom);
    gl.uniform1f(made.u.u_reach!, reach);
    gl.uniform1f(made.u.u_cut!, this.cut);
    gl.uniform2f(made.u.u_window!, gl.drawingBufferWidth, gl.drawingBufferHeight);
    // (Each of a pixel's samples in or out by how much of it the tree covers.)
    const smooth = this.cut < 0.4;
    if (smooth) gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    this.impostors(made, runs.filter((r) => r.to > (DOTS.at * LEAST) / zoom), now, true, land);
    if (smooth) gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
  }

  /** Their shadows into the near map (each at its middle level, within `reach` of `at`) or the far one (`runs`' impostors turned to the sun). */
  shade(see: readonly number[], woods: Woods, now: number, of: { at: V3; reach: number } | { runs: readonly Run[] }) {
    const gl = this.gl;
    if (!this.ready) return;
    if ('at' in of) {
      const made = this.depth.mesh;
      gl.useProgram(made.p);
      gl.uniformMatrix4fv(made.u.u_see!, false, see);
      this.drawMeshes(this.gather(woods, [0, 0, 0], 1, now, [0, Infinity], of), made, 'shade');
      return;
    }
    const made = this.depth.impostor;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, see);
    gl.uniform1f(made.u.u_toSun!, 1);
    this.impostors(made, of.runs, now);
  }

  dispose() {
    const gl = this.gl;
    for (const p of this.parts) for (const part of p ? [p.full, p.mid] : []) {
      gl.deleteVertexArray(part.vao);
      part.buffers.forEach((b) => gl.deleteBuffer(b));
    }
    for (const b of Object.values(this.lists)) gl.deleteBuffer(b);
    gl.deleteVertexArray(this.points);
    for (const t of this.atlas ? [this.atlas.colours, this.atlas.surfaces] : []) gl.deleteTexture(t);
  }
}
