// Play in 3D's forest (the owner's request, 2026-12-10): the trees of ../trees/ standing where the planet's woods have them (treePlaces.ts; glWoods.ts keeps
// those round the eye), in the trial's own light (its sun and sky, its shadow maps, its clouds, its air), each at the level its size on the screen asks for: in
// full near, its middle level further, its impostor beyond, then a dot of one picture, faded into each other by a dither (glTrees.ts `levelsAt`): never elsewhere,
// never fewer, as far as Graphics says (docs/land-up-close-plan/12-the-trees.md). Their leaves their world's and season's (canopy.ts). The impostors' pictures
// baked once the trees are grown, one layer each of two texture arrays, at half their size (FAR_PX): the dots', the far shadows'; at their full size only for
// the trees standing within an impostor's reach of the eye (NEAR_LAYERS), baked one a beat as they come near (the owner, 2026-12-13: "cut them but only the
// very far ones").
import { GROWN, isDead, YOUNG } from '../trees/ageing.ts';
import { byteOf, NURSE } from './treeStands.ts';
import { growPacked } from '../trees/grow.ts';
import { packedAttributes, unpacked, type PackedLevel, type PackedTree } from '../trees/packed.ts';
import { FADE_OVER, FLORA_GLSL, FRAMES, GROWN_FLORA_GLSL, GROWN_SOURCES, LEVEL_AT, OCTAHEDRON, SHOWN_GLSL, TREE_GLSL, bakeImpostor, frameAt, impostorGlsl, levelsAt, setLeaf } from '../trees/glTrees.ts';
import { LAG } from '@stargate/shared';
import { MAT } from '../trees/make.ts';
import { forestLooks, impostorLooks, kindYears, YEAR_PIXEL_GLSL, type LookNow } from './treeYear.ts';
import { ENV, SEED } from './planet.ts';
import { worldForms, worldTrees } from './worldBlock.ts';
import { ageMade, HAND_MADE, type WorldTrees } from './worldTrees.ts';
import { heightAt } from './land.ts';
import { leanOn } from '../trees/lay.ts';
import { AIR_GLSL, DITHER_GLSL } from './globeGlsl.ts';
import { CORNER_GLSL, OPEN_GLSL, ROUND_GLSL } from './glsl.ts';
import { BARE_CROWN, coverCrowns, CROWN_VIEWS, CROWNS_FIRST, crownsOf, LIT_BY_GLSL, FACING_GLSL, RICHER_GLSL, SHADE_GLSL, type CoverCrowns, type Crowns } from './canopy.ts';
import { LAND_SEEN_GLSL } from './light.ts';
import { season, southLater, THIN, WOOD_HIDES } from './cover.ts';
import { COMES, type Block, type Run, type Woods } from './glWoods.ts';
import { AGED, bigOf, drawOf, footOf, lieOn, FOREST_KINDS, GROVE_BITS, POOL, SIZES, southOf, treeOf, turnOf, WORDS, type ForestKind } from './treePlaces.ts';
import { drawnGround, type Terrain } from './glTerrain.ts';
import { TREE_OF_GLSL, TREE_SEEN_GLSL } from './treePlacesGlsl.ts';
import { GATE_LAMPS_GLSL } from './lamps.ts';
import { TURF_GLSL } from './turf.ts';
import { GROUPS, GROUPS_GLSL, GROUP_LAYERS, groupReach, groupTrees } from './forestGroups.ts';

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
/**
 * Every tree of its world's pictures at half their size, a quarter of their memory (6.29 MB a tree in full: 75 of them, world 3000's, 472 MB): what a dot reads (some
 * 45 px at the most), the far shadows, an impostor until its full ones are baked.
 */
const FAR_PX = FRAME_PX / 2;
const FAR_MIPS = MIPS - 1;
/**
 * Full pictures for so many of the pool's trees at a time: those standing nearest within an impostor's reach of the eye (its runs'), the rest at FAR_PX; NEAR_PX a
 * frame, baked twice as fine and halved, each tree stretched to fill them (glTrees.ts squashOf). Where its impostor takes over (LEVEL_AT.mid) a crown is some
 * 30 px across for each metre of its radius: a woods' 130 to 175, two to three times its pictures' size (the owner saw them blocky, 2026-12-14). Measured
 * that day at (-18, 112) on world 3000: at 96 px, 140 MB more for little more; its middle level drawn farther for a big crown, as sharp as its model, the
 * trees' time 4.8 ms a frame against 1.75.
 */
export const NEAR_LAYERS = 32;
export const NEAR_PX = 64;
const NEAR_MIPS = 7;
/** The pictures' memory, MB: so many trees' far ones and the groups' (GROUP_PAGES), NEAR_LAYERS' full ones (or all of them in full at FRAME_PX: `allFull`); two arrays, their smaller sizes a third more. */
export const picturesMb = (trees: number, allFull = false) => {
  const of = (px: number, layers: number) => (2 * (FRAMES * px) ** 2 * 4 * layers * 4) / 3 / 1e6;
  return allFull ? of(FRAME_PX, trees) : of(FAR_PX, trees + GROUP_PAGES) + of(NEAR_PX, NEAR_LAYERS);
};
/**
 * The far trees' groups' pictures (forestGroups.ts), so many a side of a layer of the far pictures, in so many layers after the trees': drawn by the dots
 * from the same arrays (no texture unit is spare: glLandOnce.ts has up to 25, the land's shadows 3 to 5). Each pixel's kind in its surface's third number,
 * read from the full-size pictures alone (their smaller copies mix them).
 */
const GROUP_SIDE = (FRAMES * FAR_PX) / GROUPS.px;
export const GROUP_PAGES = Math.ceil(GROUP_LAYERS / (GROUP_SIDE * GROUP_SIDE));
/** A group's tree baked into its picture: a square over its sphere, its far picture the group's way read onto it, its kind told; nearer the eye, in front. */
const groupVs = `#version 300 es
layout(location = 0) in vec2 a_corner;
// Where its middle is in the picture and its radius, both over the picture's reach; its depth (0 to 1, the nearest least).
layout(location = 1) in vec4 a_place;
// Its picture seen the group's way (cell), its layer of the far pictures, its kind + 1.
layout(location = 2) in vec4 a_frame;
out vec2 v_f;
flat out vec4 v_frame;
void main() {
  v_f = a_corner;
  v_frame = a_frame;
  gl_Position = vec4(a_place.xy + a_corner * a_place.z, a_place.w, 1.0);
}`;
const groupFs = `#version 300 es
precision highp float;
precision highp sampler2DArray;
in vec2 v_f;
flat in vec4 v_frame;
uniform sampler2DArray u_colours;
uniform sampler2DArray u_surfaces;
layout(location = 0) out vec4 o;
layout(location = 1) out vec4 o1;
void main() {
  if (max(abs(v_f.x), abs(v_f.y)) > 0.995) discard;
  vec3 at = vec3((v_frame.xy + 0.5 + 0.5 * v_f) / ${FRAMES}.0, v_frame.z);
  vec4 c = textureLod(u_colours, at, 0.0);
  if (c.a < 0.5) discard;
  vec4 s = textureLod(u_surfaces, at, 0.0) / c.a;
  o = vec4(c.rgb / c.a, 1.0);
  o1 = vec4(s.xy, v_frame.w / 255.0, s.w);
}`;
/** Their copy the crowns' means are read from, so many times halved: 12 px (the far pictures' once less). */
const SMALL = 3;
/** Their texture units: no other's (glLandOnce.ts has up to 25; a far tree reads the sky's tables too). */
const ATLAS_UNITS = [26, 27] as const;
/**
 * Each tree drawn in full or at its middle level: where its foot is, how big (times its own size), its turn, how light, its share of the dither (from, to);
 * whether it lies, a dead one fallen, which half of the planet's year it has, how its ground slopes along x and z, m a metre.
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
/**
 * How big a tree is seen at its own size: those distances are a grown tree's, some 10 m from its middle to its ends; a young one's, a third as high, as much nearer. `least` and `most` of it.
 * GLSL: seenBig.
 */
const SEEN_BIG = { of: 10, least: 0.4, most: 1.1 } as const;
const seenBig = (radius: number) => Math.min(SEEN_BIG.most, Math.max(SEEN_BIG.least, radius / SEEN_BIG.of));
/** The smallest a tree is, of its own size (its own least, in woods at their limit: treePlaces.ts SIZES, cover.ts THIN). */
const LEAST = SIZES[0] * THIN.smallest * SEEN_BIG.least;
/** How far up a leaf's face is turned, on the whole: what a dot's light is worked out for. */
const DOT_UP = '0.5';
const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));
/** Trees end over the last of how far they are drawn, each its own share of it: from so much of it, over so much. */
export const ENDS = [0.84, 0.12, 0.04] as const;
/**
 * GLSL, the land's. `crownsShown`: how much of the ground is painted as crowns, so far off, where its wood is so full, seen so steeply; u_treesTo: how far trees are
 * drawn, m (0: none). `floorShare`: how much of the open ground under so many trees is their floor, as the ground at one's feet has it (glTrial.ts nearGround: its
 * grass over it while it is grown over a half); `soil`: how much of it grows none.
 */
export const CROWNS_SHOWN_GLSL = `uniform float u_treesTo;
float woodGaps(float full, float up, float hides) { return pow(1.0 - hides * min(full, 1.0), 1.0 / max(up, 0.08)); }
float crownsShown(float full, float up, float off) {
  float gone = u_treesTo > 0.0 ? smoothstep(${ENDS[0].toFixed(2)}, 1.0, off / u_treesTo) : 1.0;
  float all = woodGaps(full, up, ${WOOD_HIDES.all.toFixed(2)});
  return 1.0 - (gone >= 1.0 ? all : all / mix(woodGaps(full, up, ${WOOD_HIDES.drawn.toFixed(2)}), 1.0, gone));
}
float floorShare(float wood, float soil) { return smoothstep(0.15, 0.6, wood) * (1.0 - (1.0 - soil) * smoothstep(0.3, 0.55, 0.9 * (1.0 - 0.8 * wood))); }
// How much of its visible ground is its woods' floor: in their shade, where no map of the sun's has it.
float floor_ = 0.0;
float shadeOnFloor(float full, float sun) { return floor_ * (1.0 - woodGaps(full, sun, ${WOOD_HIDES.drawn.toFixed(2)})); }`;

/** GLSL: what the colour gauge asks of a tree. */
const ALBEDO = `
// Its own colour alone, unlit and without its air (?show=albedo: scripts/bench/landApproach.mjs).
uniform float u_albedo;
`;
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
// The light the sunlit ground round the eye sends up (light.ts groundLight).
uniform vec3 u_groundLight;
uniform vec4 u_wash;
${LIT_BY_GLSL}
${LAND_SEEN_GLSL}
vec3 litTree(vec3 col, vec3 n, float foliage, float ao, vec3 way, float open_) { return litBy(col, dot(n, u_sunTo), n.y, foliage, ao, max(dot(way, u_sunTo), 0.0), open_); }
// (Its light through the air before it, as the land's: what the air leaves of it by colour and adds of its own, before the eye's curve: glsl.ts airAt.)
vec3 aired(vec3 c, vec4 air, vec4 shine) { return asSeen(c * shine.rgb + air.rgb); }`;

/** How much of the sun a leaf in the shade of others has still: through the gaps between them, and through them. Without it a crown in its own shadow was black. */
const FLECKS = 'mix(open_, 1.0, 0.2 * foliage)';
/** GLSL: each of the pool's trees, its ball in its own frame (its middle, its radius, m); its layer of the pictures bound, of the full ones (-1: none), how high it is, m, whether it lies. And how big it is seen. */
const POOL_GLSL = `uniform vec4 u_spheres[${POOL.length}];
uniform vec4 u_pool[${POOL.length}];
float seenBig(float radius) { return clamp(radius / ${f(SEEN_BIG.of)}, ${f(SEEN_BIG.least)}, ${f(SEEN_BIG.most)}); }`;
/**
 * Its kind's year (the biomes plan's phase 2): the flora's (trees/glTrees.ts FLORA_GLSL) read from its kind's look now, its north's and its south's
 * (treeYear.ts, set a draw a kind): its leaves fallen, its flowers and its fruit, its own tint against its woods'. Its shadows (`depth`) as its pass 1.
 */
/** (`grown`: the trees grown from a seed, their leaves and bark drawn from numbers.) */
export const yearGlsl = (depth: boolean, grown = false) => `
uniform vec3 u_toneAs[2]; uniform vec3 u_toneBs[2]; uniform float u_shares[2]; uniform vec4 u_blooms[2]; uniform vec4 u_fruits[2]; uniform float u_budsOf[2];
#define u_toneA u_toneAs[v_h]
#define u_toneB u_toneBs[v_h]
#define u_leaves u_shares[v_h]
#define u_bloom u_blooms[v_h]
#define u_fruit u_fruits[v_h]
#define u_buds u_budsOf[v_h]
#define u_pass ${depth ? 1 : 0}
${(grown ? GROWN_FLORA_GLSL : FLORA_GLSL).replace(/^\s*uniform vec3 u_toneA;[^\n]*\n/, '\n')}`;

/** A tree in full or at its middle level, many at once: its corners (glTrees.ts's layout), then each one's place, how big, turn, light and share of the dither. */
const meshVs = (depth: boolean) => unpacked(`${HEAD}
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec3 a_mat;
layout(location = 4) in vec4 a_place;
layout(location = 5) in vec4 a_how;
// Whether it lies, its half of the planet, its ground's slope (PLANT).
layout(location = 6) in vec4 a_how2;
// Each leaf's own number (make.ts treeOf, loose: when it falls, whether it flowers or fruits: its year, treeYear.ts), its half of the planet.
flat out float v_k; flat out int v_h;
uniform vec3 u_eyeAt;
out vec3 v_local; out vec3 v_normal; out vec3 v_colour; flat out int v_mat; out vec2 v_uv; flat out vec4 v_how; out vec3 v_at;
${depth ? '' : TURF_GLSL + ROUND_GLSL + CORNER_GLSL}
${SPIN}
void main() {
  v_local = a_at; v_normal = a_normal; v_colour = a_colour; v_mat = int(a_mat.x + 0.5); v_uv = a_mat.yz; v_how = a_how;
  v_k = clamp((a_mat.x - floor(a_mat.x + 0.5)) / 0.449, 0.0, 1.0);
  v_h = int(a_how2.y + 0.5);
  // (Its roots bent to the slope it stands on; one that lies, all along it: trees/lay.ts.)
  vec3 at = spin(a_at, a_how.x) * a_place.w;
  float low_ = 1.0 - smoothstep(0.0, 1.5, a_at.y * a_place.w);
  at.y += dot(a_how2.zw, at.xz) * max(a_how2.x, low_);
  // (A plank root's far end a little deeper: the ground dips more than its big forms do.)
  at.y -= 0.15 * low_ * (1.0 - a_how2.x) * smoothstep(1.5, 4.5, length(at.xz));
  at += a_place.xyz;
  v_at = at;
${depth ? '' : '  round_(at);'}
  gl_Position = u_see * vec4(at, 1.0);
}`);
/** (The plants' too, plantsGlsl.ts: their models are the flora's; `grown`: the trees'.) */
export const meshFs = (depth: boolean, grown = false) => `${HEAD}
in vec3 v_local; in vec3 v_normal; in vec3 v_colour; flat in int v_mat; in vec2 v_uv; flat in vec4 v_how; in vec3 v_at;
flat in float v_k; flat in int v_h;
${depth ? '' : (grown ? '' : 'flat in vec3 v_leaf;\n') + 'in vec4 v_air;\nin vec4 v_shine;\nuniform vec3 u_sunTo;\nuniform vec3 u_eyeAt;\nuniform bool u_early;'}
${depth ? '' : OPEN_GLSL}
${SHOWN_GLSL}
${TREE_GLSL}
${yearGlsl(depth, grown)}
${SPIN}
${depth ? '' : LIT + GATE_LAMPS_GLSL + DITHER_GLSL + ALBEDO}
out vec4 o;
void main() {
  int is_ = yearOf(v_mat, v_k);
${
  grown
    ? `  // (A bare twig as much of a pixel as it covers: some of its pixels, the same in both passes.)
  if (v_mat == ${MAT.twig} ? twigCover(v_uv) < 0.06 + 0.88 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715)))) : cutFlora(v_mat, v_uv, is_)) discard;`
    : '  if (cutFlora(v_mat, v_uv, is_)) discard;'
}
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
${grown ? '' : '  col *= mix(vec3(1.0), v_leaf, foliage);\n'}  float ao = crownShade(v_local, foliage);
  vec3 world = normalize(spin(n, v_how.x));
  vec3 way = normalize(v_at - u_eyeAt);
  float open_ = openAt(v_at, world)${grown ? `;
  open_ = ${FLECKS}` : ''} * v_shine.w;
  // (The place's lamps, lamps.ts: his flashlight, the gate's light; through the leaves a little, less of it inside the crown.)
  // (What it reflects, lit by the star and the sky through the air, through the eye's curve: docs/real-sky-plan/05 phase 2.)
  if (u_albedo > 0.5) {
    o = vec4(min(col, vec3(1.0)), 1.0);
    return;
  }
  o = vec4(dithered(aired(litTree(reflects(col), world, foliage, ao, way, open_) + reflects(col) * ao * lampsOn(v_at, v_at - u_eyeAt, world, 0.6 * foliage), v_air, v_shine)), 1.0);
}`
}`;

/** A tree's impostor, many at once, any of the pool: a square turned to the eye (to the sun, for the shadows), its pictures read from the arrays. */
const impostorVs = (depth: boolean) => `${HEAD}
layout(location = 0) in vec2 a_corner;
// A kept tree (treePlaces.ts Trees).
layout(location = 4) in uvec3 a_tree;
// (No layer: its world grows none, or no full pictures of it now, NEAR_LAYERS: a dot in its place.)
${POOL_GLSL}
// Each kind's look now, its north's and its south's (treeYear.ts impostorLooks): its leaves' tone, how many of them are on it.
uniform vec4 u_looks[${2 * FOREST_KINDS.length}];
flat out vec4 v_look;
// Its kind's place by its half of the planet (YEAR_PIXEL_GLSL).
flat out int v_year;
// How much each of the pool's trees is stretched in its pictures, across and up (glTrees.ts squashOf: its full ones; none in its far ones).
uniform vec3 u_squashes[${POOL.length}];
flat out vec3 v_squash;
uniform vec3 u_eyeAt;
// How big things are seen (SEEN_AT): a metre's pixels, a metre away, over its; how far trees are drawn, m.
uniform float u_zoom;
uniform float u_reach;
uniform float u_toSun;
${TREE_OF_GLSL}${depth ? '' : TREE_SEEN_GLSL}
out vec3 v_p; out vec3 v_centre; flat out vec4 v_how; flat out float v_radius; flat out vec3 v_toward; flat out float v_gone;
// How much higher its ground is there, under one that lies, m.
out float v_low;
${depth ? 'uniform vec3 u_sunTo;' : `// Its leaves' tint, how high over it its neighbours' shade begins (canopy.ts SHADE).
flat out vec4 v_own;
` + TURF_GLSL + ROUND_GLSL + CORNER_GLSL + SHADE_GLSL}
${SPIN}
void main() {
  int kind = treeKind(a_tree);
  int layer_ = int(u_pool[kind].x);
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
  float off = length(u_eyeAt - centre), big_ = size * seenBig(sphere.w);
  // Its share of the dither: as its middle level gives way, by its size on the screen; as its block came; gone where trees end, each a little its own.
  float k = min(u_block[3].z, clamp((off * u_zoom / big_ - ${LEVEL_AT.mid - FADE_OVER.mid / 2}.0) / ${FADE_OVER.mid}.0, 0.0, 1.0));
  k *= 1.0 - clamp((off / u_reach - ${ENDS[0]} - ${ENDS[1]} * own.z) / ${ENDS[2]}, 0.0, 1.0);
  // (And how far it has given way to a dot: from there on, the other pixels.)
  float gone = clamp((off * u_zoom / big_ - ${DOTS.at}.0) / ${DOTS.over}.0, 0.0, 1.0);
  if (u_toSun > 0.5) { k = 1.0; gone = 0.0; }
  v_gone = gone;
  if (k <= gone) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  v_how = vec4(own.x, own.y, float(layer_), k);
  v_year = kind / ${AGED} * 2 + treeSouth(a_tree);
  v_look = u_looks[v_year];
  v_squash = u_squashes[kind];
  v_p = (right * a_corner.x + up * a_corner.y) * r;
  v_centre = centre;
  v_radius = r;
  v_toward = toward;
  vec3 ground_ = treeGround(a_tree), foot_ = spin(sphere.xyz, own.x) * size + v_p;
  v_low = -u_pool[kind].w * dot(ground_.xz / ground_.y, foot_.xz);
  vec3 at = centre + v_p + vec3(0.0, v_low, 0.0);
${depth ? '' : '  round_(at);\n  v_own = vec4(v_look.rgb, centre.y + (u_pool[kind].z - sphere.y) * size - shadeUnder(treeGround(a_tree), treeThick(a_tree), own.z));'}
  gl_Position = u_see * vec4(at, 1.0);
}`;
const impostorFs = (depth: boolean) => `${HEAD}
in vec3 v_p; in vec3 v_centre; in float v_low; flat in vec4 v_how; flat in float v_radius; flat in vec3 v_toward; flat in float v_gone; flat in vec4 v_look; flat in int v_year; flat in vec3 v_squash;
${YEAR_PIXEL_GLSL}
${depth ? '' : 'flat in vec4 v_own;\nin vec4 v_air;\nin vec4 v_shine;\nuniform vec3 u_sunTo;\nuniform vec3 u_eyeAt;'}
precision highp sampler2DArray;
uniform sampler2DArray u_colours;
uniform sampler2DArray u_surfaces;
${depth ? '' : OPEN_GLSL}
${SHOWN_GLSL}
float cover_ = 1.0;
${impostorGlsl(true, true)}
${SPIN}
${depth ? '' : LIT + GATE_LAMPS_GLSL + DITHER_GLSL + ALBEDO}
out vec4 o;
void main() {
  // (How wide a pixel is there, m.)
  float seen_ = 0.7 * length(fwidth(v_p));
  if (!shownBy(vec2(v_gone, v_how.w))) discard;
  vec3 col, n; float depth, foliage, ao;
  // (Its pictures are of the tree as it stands in its own frame: so is the eye's way, and what it shows.)
  // (Read as its pictures have it, stretched to fill them: the eye's ray stretched the same.)
  if (!impostorAt(u_colours, u_surfaces, v_how.z, v_radius, spin(v_p, -v_how.x) * v_squash, normalize(spin(v_toward, -v_how.x) * v_squash), col, n, depth, foliage, ao)) discard;
  // (Bare wood and twigs as much of a pixel as they cover: glTrees.ts TWIG_HAZE.)
  if (cover_ < 0.06 + 0.88 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))))) discard;
  vec3 at = v_centre + v_p + v_toward * depth * v_radius + vec3(0.0, v_low, 0.0);
  // (Its year on its leaves, as its pictures have them in full: so many of its leaves' pixels gone, so many flowers, so many fruit, as its models have
  // them (YEAR_PIXEL_GLSL), by where they are in it, a tree's own.)
  float k_ = fract(sin(dot(floor(spin(at - v_centre, -v_how.x) / 0.35), vec3(12.9898, 78.233, 37.719)) + v_how.z * 7.13) * 43758.5453);
  int is_ = foliage > 0.5 ? yearPixel(v_year, k_, v_look.a) : 0;
  if (is_ < 0) discard;
  vec4 clip = u_see * vec4(at, 1.0);
  gl_FragDepth = clamp(gl_DepthRange.near + gl_DepthRange.diff * (clip.z / clip.w * 0.5 + 0.5), 0.0, 1.0);
${
  depth
    ? '  o = vec4(0.0);\n}'
    : `  vec3 world = normalize(spin(n, v_how.x));
  float open_ = openAt(at, world);
  open_ = ${FLECKS} * v_shine.w;
  // (Past the sun's maps, its neighbours' shade.)
  open_ *= mix(smoothstep(-1.0, 1.0, at.y - v_own.w), 1.0, mapped_);
  vec3 leaf_ = col * mix(vec3(1.0), v_own.rgb, foliage);
  vec3 own_ = is_ > 0 ? yearColour(v_year, is_, k_) : leaf_;
  // (Its flowers one by one while a pixel is narrower than one, 0.35 m.)
  if (foliage > 0.5) own_ = mix(own_, yearMean(v_year, leaf_, v_look.a), smoothstep(0.1, 0.35, seen_));
  else ao *= STEM_AO;
  own_ *= v_how.y;
  if (u_albedo > 0.5) {
    o = vec4(min(own_, vec3(1.0)), 1.0);
    return;
  }
  o = vec4(dithered(aired(litTree(reflects(own_), world, foliage, ao, normalize(at - u_eyeAt), open_) + reflects(own_) * ao * lampsOn(at, at - u_eyeAt, world, 0.6 * foliage), v_air, v_shine)), 1.0);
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
// (Each kind's crown's mean colour, from a little up: canopy.ts crownsOf.)
uniform vec4 u_kindTones[${FOREST_KINDS.length}];
layout(location = 4) in uvec3 a_tree;
// (No layer of the far pictures: its world grows none; of the full ones: none now, its dot drawn from where its impostor would be.)
${POOL_GLSL}
// Each kind's look now (treeYear.ts impostorLooks): its leaves' tone, how many of them are on it.
uniform vec4 u_looks[${2 * FOREST_KINDS.length}];
uniform vec3 u_eyeAt;
${GATE_LAMPS_GLSL}
uniform float u_zoom;
uniform float u_reach;
// The window, px.
uniform vec2 u_window;
${TREE_OF_GLSL}${TREE_SEEN_GLSL}
// Its picture (4 bits each way), its layer of the pictures (8: LAYERS), how small its copy is (7), its share of the dither (8), whether the sun is behind the
// picture (1); how it lies on the screen; the sun's way in its frame; its leaves' tint.
flat out uvec4 v_its;
// Its light in the shade; how much more in the sun; the air's own; how high in it its neighbours' shade begins (8 bits, of its ball: -1.5 to 1), how much of the
// sun's light it has wherever it faces, the light let through its leaves (8, to 2), its kind's place by its half of the planet (8: YEAR_PIXEL_GLSL), how
// many of its leaves are on it (8).
flat out uvec4 v_light;
// (One over what its crown reflects on the whole: its light below is as the eye sees it on that.)
flat out float v_tone;
flat out float v_rods;
// Drawn as a group (forestGroups.ts): 1, the height of its picture (2 bits: GROUPS.views), its half of the planet; a fir's leaves now.
flat out uvec2 v_group;
${GROUPS_GLSL}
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
  v_group = uvec2(0u);
  int kind = treeKind(a_tree);
  int layer_ = int(u_pool[kind].x);
  if (layer_ < 0) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  vec4 sphere = u_spheres[kind];
  vec3 own = treeTurn(a_tree);
  float size = treeSize(a_tree);
  vec3 centre = treeSeen(a_tree) + spin(sphere.xyz, own.x) * size;
  float r = sphere.w * size;
  vec3 toward = u_eyeAt - centre;
  float off = length(toward);
  toward /= off;
  // (Gathered far off: left by its own chance, standing for its neighbours, drawn as a group of its wood's trees, or not at all: forestGroups.ts.)
  float far_ = off * u_zoom / size, big_ = size * seenBig(sphere.w);
  if (!leftAt(far_, own.z)) return;
  int group_ = off * u_zoom / big_ < ${DOTS.at}.0 ? -1 : groupOf(far_, fract(own.z * 91.7 + own.y * 13.1));
  if (group_ >= 0) {
    centre = treeSeen(a_tree) + vec3(0.0, ${GROUPS.up}.0 * size, 0.0);
    r = GROUP_REACH[group_] * size;
    toward = u_eyeAt - centre;
    off = length(toward);
    toward /= off;
  }
  // Its share of the dither: from where its impostor gives way (where its impostor would begin, with no full pictures of it now); as its block came; gone
  // where trees end, each a little its own.
  float from = u_pool[kind].y < 0.0 ? clamp((off * u_zoom / big_ - ${LEVEL_AT.mid - FADE_OVER.mid / 2}.0) / ${FADE_OVER.mid}.0, 0.0, 1.0) : clamp((off * u_zoom / big_ - ${DOTS.at}.0) / ${DOTS.over}.0, 0.0, 1.0);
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
  // (A group's picture: its wood's cover's, its size's, the nearest of their heights, one of its variants; the frame the group's way, in the world's.)
  int view_ = int(clamp(toward.y, 0.0, 1.0) * ${GROUPS.views - 1}.0 + 0.5);
  uint index_ = 0u;
  if (group_ >= 0) {
    float sinV = float(view_) / ${GROUPS.views - 1}.0;
    vec2 h_ = length(toward.xz) < 1e-4 ? vec2(0.0, 1.0) : normalize(toward.xz);
    d = vec3(h_.x * sqrt(1.0 - sinV * sinV), sinV, h_.y * sqrt(1.0 - sinV * sinV));
    right = normalize(cross(vec3(0.0, 1.0, 0.0), length(d.xz) < 1e-3 ? vec3(0.0, 0.0, 1.0) : d));
    up = cross(d, right);
    int cover_ = GROUP_COVER[int((a_tree.z >> 24) & ${(1 << GROVE_BITS) - 1}u) * ${FOREST_KINDS.length} + kind / ${AGED}];
    int led_ = CONIFER_OF[kind / ${AGED}] ? 1 : 0;
    index_ = uint((((cover_ * 2 + led_) * ${GROUPS.sizes.length} + group_) * ${GROUPS.views} + view_) * ${GROUPS.variants} + int(fract(own.y * 7.7) * ${GROUPS.variants}.0));
  }
  vec3 side = cross(vec3(0.0, 1.0, 0.0), toward);
  side = length(side) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(side);
  vec4 tip = u_see * vec4(centre + cross(toward, side) * r, 1.0);
  vec2 lies = (tip.xy / tip.w - clip.xy / clip.w) * u_window;
  lies = length(lies) < 1e-4 ? vec2(0.0, 1.0) : normalize(lies);
  float small = clamp(log2((group_ >= 0 ? ${GROUPS.px}.0 : ${FAR_PX}.0) / max(px, 1.0)) - 0.5, 0.0, ${FAR_MIPS - 1}.0);
  vec3 sun = group_ >= 0 ? u_sunTo : spin(u_sunTo, -own.x);
  sun = vec3(dot(sun, right), dot(sun, up), dot(sun, d));
  // (Its leaves' colour now, its wood's and its own tint: its year, treeYear.ts.)
  vec4 look_ = u_looks[kind / ${AGED} * 2 + treeSouth(a_tree)];
  // (The dead: none, ever.)
  if (kind % ${AGED} >= ${AGED - 2}) look_.a = 0.0;
  // (A group's: each pixel's kind tells its own.)
  if (group_ >= 0) v_group = uvec2(1u | (uint(view_) << 1) | (uint(treeSouth(a_tree)) << 3), 0u);
  v_its = uvec4((group_ >= 0 ? index_ : uint(cell.x) | (uint(cell.y) << 4) | (uint(layer_) << 8)) | (uint(small * ${f(127 / (FAR_MIPS - 1))} + 0.5) << 16) | (uint(min(from, to) * 255.0 + 0.5) << 23) | (sun.z < 0.0 ? 1u << 31 : 0u), packSnorm2x16(lies), packSnorm2x16(sun.xy), in30(look_.rgb));
  // Its light, a white leaf's whose face is turned a little up: wholly in the shade, then in the sun, turned from it and to it.
  round_(centre);
  float behind = max(-dot(toward, u_sunTo), 0.0);
  vec3 shade = litLight(vec3(own.y), 0.0, ${DOT_UP}, 1.0, 1.0, behind, 0.0);
  vec3 from_ = litLight(vec3(own.y), 0.0, ${DOT_UP}, 1.0, 1.0, behind, v_shine.w);
  vec3 more = litLight(vec3(own.y), 1.0, ${DOT_UP}, 1.0, 1.0, behind, v_shine.w) - from_;
  float always = dot(from_ - shade, vec3(1.0)) / max(dot(more, vec3(1.0)), 1e-5);
  // (The place's lamps on it, as on a near tree's leaves, its side to the eye: lamps.ts.)
  shade += lampsOn(centre, centre - u_eyeAt, normalize(u_eyeAt - centre), 0.6);
  float line = ((u_pool[kind].z - sphere.y) * size - shadeUnder(treeGround(a_tree), treeThick(a_tree), own.z)) / r;
  // The air before it, as the land's: what it leaves of the light by colour, what it adds of its own (glsl.ts airAt), before the eye's curve.
  vec3 left = v_shine.rgb;
  vec3 added = v_air.rgb;
  float g = u_globe.x;
  if (g > 0.0) {
    vec3 through, shines;
    airLight(u_frame[1] * (1.0 + u_globe.y), u_frame * -toward, 0.0, off / R_, 8, u_globe.y < u_airs.z ? 1.7 : -1.7, through, shines);
    shines *= u_globe.z;
    // (As the land's: the air's colour as it is, its light laid over; no more dimmed as the 2D's land was for an eye used to the day, docs/real-sky-plan/05
    // phase 3.)
    left = mix(left, through, g);
    added = mix(added, shines, g);
  }
  // (The eye's curve worked out once a dot, at its crown's mean light, not at each of its pixels (a far tree is a few of them; at each, twice the
  // trees' time): what its leaves reflect on the whole, as its crowns are seen from afar (canopy.ts), its light as the eye sees it on that, 0 to 1
  // as in30 holds it (the light itself is up to some ten times that): docs/real-sky-plan/05 phase 2.)
  // (Its pictures' mean colour, its firs' or its broadleaves' (canopy.ts crownsOf, from the eye a little up), times its leaves' tint now, as many of
  // them as are on it, its bare branches seen through the rest (its year, treeYear.ts): what it reflects on the whole. An estimate of a dark crown had
  // made every far tree glow, the curve's share over it, 2026-12-14.)
  float bright_ = max(dot(reflects(mix(vec3(${BARE_CROWN.join(', ')}), u_kindTones[kind / ${AGED}].rgb * look_.rgb, look_.a)), vec3(0.2126, 0.7152, 0.0722)), 1e-4);
  // (Its light through the air, the air's own with it: the curve's share at their mean.)
  float mean_ = bright_ * dot((shade + 0.5 * more) * left, vec3(0.2126, 0.7152, 0.0722)) + dot(added, vec3(0.2126, 0.7152, 0.0722));
  // (The eye's curve linear here, as at the crown's mean; the screen's encoding, which bends each colour apart, at each pixel.)
  float curve_ = (1.0 - exp(-mean_)) / max(mean_, 1e-6);
  float seenAs_ = bright_ * curve_;
  shade *= seenAs_;
  more *= seenAs_;
  added *= curve_;
  v_tone = 1.0 / bright_;
  // (The eye's night sight at its mean light, as asSeen has it at each pixel of all else: its colours going to a blue-grey in the dark. Left out
  // with the curve, the far trees stayed green in the moonlight, 2026-12-14.)
  float cd_ = u_adapted.y > 0.0 ? mean_ * u_adapted.y : 1e9;
  v_rods = cd_ < 3.1623 ? 0.85 * (1.0 - smoothstep(-2.5, 0.5, log(max(cd_, 1e-9)) * 0.4342945)) : 0.0;
  v_light = uvec4(in30(shade * left), in30(more * left), in30(added), uint(clamp((line + 1.5) / 2.5, 0.0, 1.0) * 255.0 + 0.5) | (uint(clamp(0.5 * always, 0.0, 1.0) * 255.0 + 0.5) << 8)
    | (uint(kind / ${AGED} * 2 + treeSouth(a_tree)) << 16) | (uint(look_.a * 255.0 + 0.5) << 24));
}`;
const dotFs = `${HEAD}
${LAND_SEEN_GLSL}
flat in uvec4 v_its;
flat in uvec4 v_light;
flat in float v_tone;
flat in float v_rods;
flat in uvec2 v_group;
precision highp sampler2DArray;
// Each kind's look now (impostorLooks): a group's pixel's. The first layer of the groups' pictures (bakeGroups).
uniform vec4 u_looks[${2 * FOREST_KINDS.length}];
uniform int u_groupPage;
// (The far pictures: FAR_PX.)
uniform sampler2DArray u_colours;
uniform sampler2DArray u_surfaces;
// How much of a pixel its picture must cover to show in it (its samples are in or out by how much: alpha to coverage).
uniform float u_cut;
${SHOWN_GLSL}
${OCTAHEDRON}
${DOT_GLSL}
${YEAR_PIXEL_GLSL}
${RICHER_GLSL}
${FACING_GLSL}
${DITHER_GLSL}${ALBEDO}out vec4 o;
void main() {
  uint its = v_its.x;
  if (!shownBy(vec2(0.0, float((its >> 23) & 255u) / 255.0))) discard;
  vec2 lies = unpackSnorm2x16(v_its.y);
  vec2 p = vec2(2.0 * gl_PointCoord.x - 1.0, 1.0 - 2.0 * gl_PointCoord.y);
  vec2 f = vec2(p.x * lies.y - p.y * lies.x, dot(p, lies));
  if (max(abs(f.x), abs(f.y)) > 0.995) discard;
  vec2 cell = vec2(its & 15u, (its >> 4) & 15u);
  vec3 at = vec3((cell + 0.5 + 0.5 * f) / ${FRAMES}.0, float((its >> 8) & 255u));
  bool grouped = (v_group.x & 1u) > 0u;
  if (grouped) {
    uint gi = its & 65535u, tile = gi % ${GROUP_SIDE * GROUP_SIDE}u;
    at = vec3((vec2(tile % ${GROUP_SIDE}u, tile / ${GROUP_SIDE}u) + 0.5 + 0.5 * f) / ${GROUP_SIDE}.0, float(u_groupPage + int(gi / ${GROUP_SIDE * GROUP_SIDE}u)));
  }
  float small = float((its >> 16) & 127u) / ${f(127 / (FAR_MIPS - 1))};
  vec4 c = textureLod(u_colours, at, small);
  if (c.a < u_cut) discard;
  vec4 s = textureLod(u_surfaces, at, small) / c.a;
  vec2 xy = s.xy * 2.0 - 1.0;
  float z = sqrt(max(0.0, 1.0 - dot(xy, xy)));
  vec2 to = unpackSnorm2x16(v_its.z);
  vec3 sun = vec3(to, sqrt(max(0.0, 1.0 - dot(to, to))) * ((its >> 31) > 0u ? -1.0 : 1.0));
  // (As glTrees.ts impostorAt has it: leaf or wood, how much light is left in the crown; then as canopy.ts litBy has its light.)
  bool leaf = s.w > 0.3;
  // (Its year on its leaves as its impostor has it: so many of its leaves' pixels gone, so many flowers, so many fruit, by where they are in it. A group's
  // pixel its own kind's, told by its picture at its full size.)
  int year_ = int((v_light.w >> 16) & 255u);
  float leaves_ = float(v_light.w >> 24) / 255.0;
  vec3 leafC = from30(v_its.w);
  if (grouped) {
    int k1 = int(texelFetch(u_surfaces, ivec3(clamp(at.xy, 0.0, 0.9999) * ${FRAMES * FAR_PX}.0, int(at.z)), 0).z * 255.0 + 0.5) - 1;
    if (k1 >= 0) {
      int south_ = int((v_group.x >> 3) & 1u);
      vec4 lk = u_looks[k1 * 2 + south_];
      leaves_ = lk.a;
      year_ = k1 * 2 + south_;
      leafC = lk.rgb;
    }
    s.z = 0.5;
  }
  float k_ = fract(sin(dot(floor((f * 0.5 + 0.5) * 16.0), vec2(12.9898, 78.233)) + float((its >> 8) & 255u) * 7.13) * 43758.5453);
  int is_ = leaf ? yearPixel(year_, k_, leaves_) : 0;
  if (is_ < 0) discard;
  float ao = leaf ? clamp((s.w - 0.25) / 0.75, 0.0, 1.0) : STEM_AO;
  float facing = dot(vec3(xy, z), sun);
  float d = litFacing(facing, leaf ? 1.0 : 0.0);
  float high = grouped ? float((v_group.x >> 1) & 3u) / ${GROUPS.views - 1}.0 : wayOf(-1.0 + 2.0 * cell / ${FRAMES - 1}.0).y;
  float flat_ = sqrt(max(0.0, 1.0 - high * high));
  float up = xy.y * flat_ + z * high;
  // (The sun on it over its neighbours' shade: how high in its ball this is.)
  float lit = smoothstep(-0.15, 0.15, f.y * flat_ + (2.0 * s.z - 1.0) * high - (float(v_light.w & 255u) / 255.0 * 2.5 - 1.5));
  float always = float((v_light.w >> 8) & 255u) / 127.5;
  // (What it reflects, over its crown's on the whole, lit as the eye sees it on that (its vertex shader): docs/real-sky-plan/05 phase 2; the air's own light
  // with it before the screen's encoding, as the land's: phase 6.)
  vec3 own_ = leaf ? yearMean(year_, c.rgb / c.a * leafC, leaves_) : c.rgb / c.a;
  if (u_albedo > 0.5) {
    o = vec4(min(own_, vec3(1.0)), c.a);
    return;
  }
  vec3 col = reflects(own_) * v_tone * (from30(v_light.x) * mix(0.5, 1.0, ao) * (1.0 + 0.16 * (up - ${DOT_UP})) + from30(v_light.y) * lit * (always + d * mix(0.75, 1.0, ao)));
  // (For the screen, sRGB, colour by colour, as asSeen ends: its fit of three roots.)
  vec3 r_ = richer(col) + from30(v_light.z);
  vec3 t_ = clamp(mix(r_, dot(r_, vec3(0.02, 0.55, 0.43)) * vec3(0.75, 1.02, 1.55), v_rods), 0.0, 1.0);
  vec3 s1_ = sqrt(t_);
  vec3 s2_ = sqrt(s1_);
  o = vec4(dithered(min(0.662002687 * s1_ + 0.68412206 * s2_ - 0.323583601 * sqrt(s2_) - 0.022541147 * t_, vec3(1.0))), c.a);
}`;

type Part = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };
/** A tree's level on the card: its index's type, where its twigs begin in it. */
type Meshed = Part & { index: number; twigs: number };
type Levels = { full: Meshed; mid: Meshed };

export class Forest {
  private readonly gl: WebGL2RenderingContext;
  private readonly make: (vs: string, fs: string) => Made;
  /** The programs: for the picture (each its uniforms set with the trial's: `all`), and for the shadows. */
  readonly main: { mesh: Made; impostor: Made; dot: Made };
  readonly depth: { mesh: Made; impostor: Made };
  /** What bakes the impostors: asked for with the rest, as the trial asks for its programs (compiled aside, ready later). */
  private readonly baker: Made;
  /** What bakes the far trees' groups' pictures (bakeGroups). */
  private readonly grouper: Made;
  /** Its trees, each at its own place in the pool (`own`); their corners on the card. */
  private trees: (PackedTree | undefined)[] = [];
  private parts: (Levels | undefined)[] = [];
  /**
   * Which tree of the pool each is drawn as: itself, or the same species' under another kind (worldTrees.ts: two kinds may share one); -1 where its world grows none. Each one's layer of the
   * pictures (-1: none); how many layers.
   */
  private readonly own = new Int32Array(POOL.length).fill(-1);
  private readonly layerOf = new Int32Array(POOL.length).fill(-1);
  private readonly layers: number;
  /** The far pictures (FAR_PX), every tree's; the full ones (NEAR_LAYERS), made with the first near tree. */
  private atlas: { colours: WebGLTexture; surfaces: WebGLTexture } | null = null;
  private near: { colours: WebGLTexture; surfaces: WebGLTexture } | null = null;
  /** Each of the pool's trees' layer of the full pictures (-1: none); the tree each layer holds (-1: none) and when it was last wanted; those to bake, nearest first. */
  private readonly nearOf = new Int32Array(POOL.length).fill(-1);
  private readonly nearHolds = new Int32Array(NEAR_LAYERS).fill(-1);
  private readonly nearWanted = new Float64Array(NEAR_LAYERS);
  private wanted: number[] = [];
  /** Each run's trees (glWoods.ts Run), by its block and its first: which of the pool are among them. */
  private readonly runTrees = new WeakMap<Block, Map<number, number[]>>();
  private square: Part;
  private readonly points: WebGLVertexArrayObject;
  /** How much of a pixel a far tree's picture covers to show in it (`dotFs`). */
  private readonly cut: number;
  /** Its trees as its shaders ask (POOL_GLSL): their balls; their layers of the far pictures, of the full ones, how high they are. */
  private balls: Float32Array | null = null;
  private readonly poolFar = new Float32Array(POOL.length * 4).fill(-1);
  private readonly poolNear = new Float32Array(POOL.length * 4).fill(-1);
  /** Its crowns on the whole (canopy.ts), read off its impostors' pictures once they are painted. */
  crowns: Crowns = CROWNS_FIRST;
  /** Each wooded cover's own trees' crowns now (canopy.ts coverCrowns), for the land painted as woods: worked out again as the season or the crowns change. */
  private covers: { year: object; crowns: Crowns; of: CoverCrowns } | null = null;
  coverCrownsNow(): CoverCrowns {
    const year = this.yearNow();
    if (this.covers?.year !== year || this.covers.crowns !== this.crowns) {
      this.covers = { year, crowns: this.crowns, of: coverCrowns(this.crowns, [year.north, year.south], this.covers?.of) };
    }
    return this.covers.of;
  }
  /** Per tree and level: the places drawn this beat, the buffer they are in. */
  private lists: Record<string, WebGLBuffer> = {};

  /** Its world's trees (worldTrees.ts). */
  private readonly world: WorldTrees | null;
  /** The near trees drawn as models, and those left out as out of the view (`gather`), since whoever reads them last set them to 0. */
  counts = { models: 0, outOfView: 0 };
  constructor(gl: WebGL2RenderingContext, make: (vs: string, fs: string) => Made) {
    this.gl = gl;
    this.make = make;
    this.main = { mesh: make(meshVs(false), meshFs(false, true)), impostor: make(impostorVs(false), impostorFs(false)), dot: make(dotVs, dotFs) };
    this.depth = { mesh: make(meshVs(true), meshFs(true, true)), impostor: make(impostorVs(true), impostorFs(true)) };
    // (Baked by the grown trees' own program, which knows all their materials: glTrees.ts GROWN_SOURCES, in full leaf.)
    const [bakeVs, bakeFs] = GROWN_SOURCES();
    this.baker = make(unpacked(bakeVs), bakeFs);
    this.grouper = make(groupVs, groupFs);
    this.square = this.squareOf();
    // (A block's trees as points, one a vertex: `dots`.)
    this.points = gl.createVertexArray()!;
    gl.bindVertexArray(this.points);
    gl.enableVertexAttribArray(4);
    gl.bindVertexArray(null);
    this.cut = (gl.getParameter(gl.SAMPLES) as number) > 0 ? 0.12 : 0.4;
    // (Its world's own species, each in its seven ages at its real height: worldTrees.ts, the seeded trees' plan's phase 4. Those that take the longest asked first: none is left for the last.)
    const world = worldTrees(), asked: { at: number; of: Parameters<typeof growPacked>[0]; age: number }[] = [];
    this.world = world;
    POOL.forEach(({ name, age }, i) => {
      const hand = (HAND_MADE as readonly string[]).includes(name), species = world?.species[name];
      if (hand ? !world?.shares[name] : !species) return;
      const [of, at] = hand ? [name as (typeof HAND_MADE)[number], ageMade(age)] : [species!, age];
      const was = asked.find((a) => a.of === of && a.age === at)?.at;
      if (was === undefined) asked.push({ at: i, of, age: at });
      this.own[i] = was ?? i;
    });
    let n = 0;
    for (const { at } of asked) this.layerOf[at] = n++;
    this.own.forEach((o, i) => void (o >= 0 && (this.layerOf[i] = this.layerOf[o]!)));
    this.layers = Math.max(1, n);
    for (const { at, of, age } of [...asked].sort((a, b) => b.age - a.age)) void growPacked(of, age).then((tree) => (this.trees[at] = tree));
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
    return this.own.every((o, i) => o !== i || this.trees[i]);
  }
  /** Bakes the impostors once the trees are grown (at the start of a beat: it takes the card's target for a moment). */
  prepare() {
    if (this.atlas) this.bakeNear();
    else while (this.warm() === 'on');
  }
  /** Its baking under way. */
  private bakes: Generator<void> | null = null;
  /**
   * A part of it alone, a tree's picture or a page of its groups': a world's held beside the page's is baked so, one a beat (all at once, 0.2 s of the
   * card; glTrial.ts sceneAside). Whether there is more ('on'), it waits for its trees or its programs, or it is all there.
   */
  warm(): 'on' | 'waits' | 'done' {
    if (this.atlas) return 'done';
    if (!this.baker.p || !this.grouper.p || !this.grown) return 'waits';
    (this.bakes ??= this.baking()).next();
    return this.atlas ? 'done' : 'on';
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

  /** A level of a tree on the card, with room for the places of many. */
  private meshOf({ corners, index, twigs }: PackedLevel): Meshed {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const [buffer, order] = [gl.createBuffer()!, gl.createBuffer()!];
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, corners, gl.STATIC_DRAW);
    packedAttributes(gl);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, order);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, index, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    return { vao, buffers: [buffer, order], count: index.length, index: index instanceof Uint32Array ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT, twigs };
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

  /** A pair of picture arrays, `side` px, `mips` sizes, `layers` deep. */
  private arrays(side: number, mips: number, layers: number) {
    const gl = this.gl;
    const array = () => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, mips, gl.RGBA8, side, side, layers);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      return t;
    };
    return { colours: array(), surfaces: array() };
  }
  /** A tree's impostor baked (glTrees.ts `bakeImpostor`): its colours and its surfaces, `px` a frame, each pixel the mean of many. */
  private baked(i: number, px: number, squash?: V3) {
    return bakeImpostor(this.gl, this.baker.p, this.baker.u, this.trees[i]!, this.parts[i]!.full, px, undefined, squash);
  }
  /** Each of the pool's trees' stretch in its full pictures (squash.ts); none: as it is. */
  private readonly squashes = new Float32Array(POOL.length * 3).fill(1);
  private readonly unsquashed = new Float32Array(POOL.length * 3).fill(1);
  /** Every tree's impostor baked into its layer of the far pictures (FAR_PX); the crowns read off them. */
  private *baking(): Generator<void> {
    const gl = this.gl;
    const far = FRAMES * FAR_PX;
    const atlas = this.arrays(far, FAR_MIPS, this.layers + GROUP_PAGES);
    const [read, into_] = [gl.createFramebuffer()!, gl.createFramebuffer()!];
    for (let i = 0; i < POOL.length; i++) {
      const layer = this.layerOf[i]!;
      if (this.own[i] !== i) continue;
      const tree = this.trees[i]!;
      this.parts[i] = { full: this.meshOf(tree.full), mid: this.meshOf(tree.mid) };
      const baked = this.baked(i, FAR_PX);
      for (const [from, into] of [[baked.colour, atlas.colours], [baked.surface, atlas.surfaces]] as const) {
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, read);
        gl.framebufferTexture2D(gl.READ_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, from, 0);
        gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, into_);
        gl.framebufferTextureLayer(gl.DRAW_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, into, 0, layer);
        gl.drawBuffers([gl.COLOR_ATTACHMENT0]);
        gl.blitFramebuffer(0, 0, far, far, 0, 0, far, far, gl.COLOR_BUFFER_BIT, gl.NEAREST);
        gl.deleteTexture(from);
      }
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
      yield;
    }
    gl.deleteFramebuffer(into_);
    for (let page = 0; page < GROUP_PAGES; page++) {
      this.bakeGroups(atlas, page);
      yield;
    }
    // (Each tree's pictures small, read back once: what the woods' crowns are on the whole, for the land painted as woods, canopy.ts.)
    const small = [atlas.colours, atlas.surfaces].map((t) => {
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
      gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
      gl.bindFramebuffer(gl.FRAMEBUFFER, read);
      return Array.from({ length: this.layers }, (_, layer) => {
        const out = new Uint8Array((far >> (SMALL - 1)) ** 2 * 4);
        gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t, SMALL - 1, layer);
        gl.readPixels(0, 0, far >> (SMALL - 1), far >> (SMALL - 1), gl.RGBA, gl.UNSIGNED_BYTE, out);
        return out;
      });
    });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(read);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, null);
    this.crowns = crownsOf(small[0]!, small[1]!, POOL.map((_, i) => this.trees[this.own[i]!]?.radius ?? 0), FRAMES, FAR_PX >> (SMALL - 1), (i, j) => frameAt(i, j).way[1], this.layerOf);
    this.atlas = atlas;
  }

  /**
   * The far trees' groups' pictures (forestGroups.ts), into their layers after the trees' (`atlas`, its full size alone: its smaller copies made after): each
   * group's trees, far first, each its far picture the group's way, its kind in its surface's third number. Drawn a layer at a time aside and copied in (the
   * arrays cannot be read and drawn into at once).
   */
  private bakeGroups(atlas: { colours: WebGLTexture; surfaces: WebGLTexture }, page: number) {
    const gl = this.gl;
    const side = FRAMES * FAR_PX;
    const { px, views, variants, sizes } = GROUPS;
    const temp = [0, 1].map(() => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, side, side);
      return t;
    });
    const depth = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
    gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT16, side, side);
    const fb = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, temp[0]!, 0);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT1, gl.TEXTURE_2D, temp[1]!, 0);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    const corners = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, corners);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const each = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, each);
    for (const k of [1, 2]) {
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, 4, gl.FLOAT, false, 32, (k - 1) * 16);
      gl.vertexAttribDivisor(k, 1);
    }
    gl.useProgram(this.grouper.p);
    for (const [unit, t] of [[ATLAS_UNITS[0], atlas.colours], [ATLAS_UNITS[1], atlas.surfaces]] as const) {
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
    }
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(this.grouper.u.u_colours!, ATLAS_UNITS[0]);
    gl.uniform1i(this.grouper.u.u_surfaces!, ATLAS_UNITS[1]);
    gl.disable(gl.BLEND);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.SCISSOR_TEST);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.colorMask(true, true, true, true);
    gl.clearColor(0, 0, 0, 0);
    // (The tree of a kind its world grows, at an age.)
    const treeAt = (k: ForestKind, age: number) => this.own[FOREST_KINDS.indexOf(k) * AGED + age]!;
    const F = FRAMES - 1;
    {
      gl.viewport(0, 0, side, side);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      for (let t = 0; t < GROUP_SIDE * GROUP_SIDE; t++) {
        const index = page * GROUP_SIDE * GROUP_SIDE + t;
        if (index >= GROUP_LAYERS) break;
        const [variant, view, size, led, cover] = [index % variants, Math.floor(index / variants) % views, Math.floor(index / (variants * views)) % sizes.length, Math.floor(index / (variants * views * sizes.length)) % 2, Math.floor(index / (variants * views * sizes.length * 2))];
        const [sinE, reach] = [view / (views - 1), groupReach(size)];
        const cosE = Math.sqrt(1 - sinE * sinE);
        const data: number[][] = [];
        for (const tree of groupTrees(cover, led, size, variant, (k) => treeAt(k, GROWN) >= 0)) {
          const pool = treeAt(tree.kind, tree.age);
          if (pool < 0 || !this.trees[pool]) continue;
          const { centre: c, radius } = this.trees[pool]!;
          const [ct, st] = [Math.cos(tree.turn), Math.sin(tree.turn)];
          const [cx, cy, cz] = [tree.x + (c[0] * ct - c[2] * st) * tree.size, c[1] * tree.size, tree.z + (c[0] * st + c[2] * ct) * tree.size];
          // (The group's way in the tree's own frame, its nearest picture: glTrees.ts frameAt, the other way.)
          const [lx, ly, lz] = [cosE * st, sinE, cosE * ct];
          const l1 = Math.abs(lx) + Math.abs(ly) + Math.abs(lz);
          const [x, z] = [lx / l1, lz / l1];
          const cell = [Math.round(((x + z + 1) / 2) * F), Math.round(((x - z + 1) / 2) * F)];
          const deep = cy * sinE + cz * cosE;
          data.push([cx / reach, (cy * cosE - cz * sinE - GROUPS.up * cosE) / reach, (radius * tree.size) / reach, 0.5 - deep / (4 * reach), cell[0]!, cell[1]!, this.layerOf[pool]!, FOREST_KINDS.indexOf(tree.kind) + 1]);
        }
        gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(data.flat()), gl.STREAM_DRAW);
        gl.viewport((t % GROUP_SIDE) * px, Math.floor(t / GROUP_SIDE) * px, px, px);
        gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, data.length);
      }
      for (const [k, into] of [[0, atlas.colours], [1, atlas.surfaces]] as const) {
        gl.readBuffer(gl.COLOR_ATTACHMENT0 + k);
        gl.bindTexture(gl.TEXTURE_2D_ARRAY, into);
        gl.copyTexSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, this.layers + page, 0, 0, side, side);
      }
    }
    gl.readBuffer(gl.COLOR_ATTACHMENT0);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, null);
    for (const t of temp) gl.deleteTexture(t);
    gl.deleteRenderbuffer(depth);
    gl.deleteFramebuffer(fb);
    gl.deleteBuffer(corners);
    gl.deleteBuffer(each);
    gl.deleteVertexArray(vao);
  }

  /**
   * Which trees want their full pictures (`wantNear`, a beat's runs near enough for an impostor): those of each run's trees, nearest first, as many as there are
   * layers; each layer whose tree is no longer wanted given to the next. One a beat baked (`bakeNear`: it takes the card's target for a moment).
   */
  private wantNear(runs: readonly Run[], now: number) {
    // (A view with none near, drawn the same beat as the eye's (its reflections): leaves what the eye's wants.)
    if (!runs.length) return;
    const want: number[] = [];
    const seen = new Set<number>();
    for (const r of [...runs].sort((a, b) => a.from - b.from)) {
      let byFirst = this.runTrees.get(r.block);
      if (!byFirst) this.runTrees.set(r.block, (byFirst = new Map()));
      let trees = byFirst.get(r.first);
      if (!trees) {
        const kinds = new Set<number>();
        for (let k = r.first; k < r.first + r.count; k++) kinds.add(this.own[treeOf(r.block.trees.words[k * WORDS + 1]!)]!);
        byFirst.set(r.first, (trees = [...kinds]));
      }
      for (const t of trees) if (t >= 0 && !seen.has(t)) (seen.add(t), want.push(t));
      if (want.length >= NEAR_LAYERS) break;
    }
    for (const t of want.slice(0, NEAR_LAYERS)) if (this.nearOf[t]! >= 0) this.nearWanted[this.nearOf[t]!] = now;
    this.wanted = want.slice(0, NEAR_LAYERS).filter((t) => this.nearOf[t]! < 0);
  }
  private bakeNear() {
    const gl = this.gl;
    const i = this.wanted.shift();
    if (i === undefined || !this.baker.p || this.nearOf[i]! >= 0) return;
    // (The layer wanted least lately: an empty one first.)
    let layer = 0;
    for (let l = 1; l < NEAR_LAYERS; l++) if (this.nearWanted[l]! < this.nearWanted[layer]!) layer = l;
    const was = this.nearHolds[layer]!;
    if (was >= 0) this.nearOf[was] = -1;
    const side = FRAMES * NEAR_PX;
    this.near ??= this.arrays(side, NEAR_MIPS, NEAR_LAYERS);
    // (Drawn several times as fine, then averaged (glTrees.ts averager): its needles' and leaves' edges smooth. At its own size, what was finer than a pixel came
    // out speckled, its outline lumpy, holes in it: the owner saw them blocky, 2026-12-14.)
    const squash = this.trees[i]!.squash;
    this.own.forEach((o, k) => void (o === i && this.squashes.set(squash, k * 3)));
    const baked = this.baked(i, NEAR_PX, squash);
    const read = gl.createFramebuffer()!;
    for (const [from, into] of [[baked.colour, this.near.colours], [baked.surface, this.near.surfaces]] as const) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, read);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, from, 0);
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, into);
      gl.copyTexSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, layer, 0, 0, side, side);
      gl.deleteTexture(from);
      gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(read);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, null);
    this.nearHolds[layer] = i;
    this.nearOf[i] = layer;
    this.nearWanted[layer] = performance.now();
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
    const most = ((LEVEL_AT.mid + FADE_OVER.mid / 2) * (SIZES[0] + SIZES[1]) * SEEN_BIG.most) / zoom;
    if (!only && beyond > most) return lists;
    const at = only?.at ?? eye;
    woods.near(at[0], at[2], only ? only.reach : most + 2, (x, z, k, block) => {
      const [place, kept, lies] = [block.trees.words[k]!, block.trees.words[k + 1]!, block.trees.words[k + 2]!];
      const y = footOf(block.trees, kept);
      const tree = this.own[treeOf(kept)]!;
      // (A tree its world cannot grow: none drawn.)
      if (tree < 0) return;
      const size = bigOf(kept);
      const [turn, light] = turnOf(place);
      const model = this.trees[tree], lean = this.leanAt(block, place, lies, x, y, z, size, turn, model), laid = [model?.end ? 1 : 0, southOf(lies), ...lean] as const;
      if (only) {
        (lists[`${tree} mid`] ??= []).push(x, y, z, size, turn, light, 0, 1, ...laid);
        return void this.nursed(tree, place, x, y, z, size, turn, laid, (t, at, big, own) => (lists[`${t} mid`] ??= []).push(...at, big, turn, light, 0, 1, ...own));
      }
      // (From its middle, as its impostor has it.)
      if (!model) return;
      const { centre, radius } = model;
      const [c, s] = [Math.cos(turn), Math.sin(turn)];
      const [mx, my, mz] = [x + (centre[0] * c - centre[2] * s) * size, y + centre[1] * size, z + (centre[0] * s + centre[2] * c) * size];
      const off = Math.hypot(mx - eye[0], my - eye[1], mz - eye[2]);
      if (off > most || off - radius * size > within || off + radius * size < beyond) return;
      if (seen && !seen(mx, my, mz, radius * size)) return void this.counts.outOfView++;
      this.counts.models++;
      const come = Math.min(1, (now - block.since) / COMES);
      for (const { level, shown } of levelsAt((off * zoom) / (size * seenBig(radius)))) if (level !== 'impostor' && shown[0] < come) (lists[`${tree} ${level}`] ??= []).push(x, y, z, size, turn, light, shown[0], Math.min(shown[1], come), ...laid);
      // (Its young one as far as a tree of a common size is a model: past that, under a pixel or two of its picture.)
      this.nursed(tree, place, x, y, z, size, turn, laid, (t, at, big, own) => {
        for (const { level, shown } of levelsAt(Math.hypot(at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]) * zoom)) if (level !== 'impostor' && shown[0] < come) (lists[`${t} ${level}`] ??= []).push(...at, big, turn, light, shown[0], Math.min(shown[1], come), ...own);
      });
    });
    return lists;
  }
  /** How the ground slopes under a tree, m a metre along x and z: its big forms', kept with it; under one that lies, the land's own from its foot to its far end, over a hump between (trees/lay.ts). */
  private leanAt(block: Block, place: number, lies: number, x: number, y: number, z: number, size: number, turn: number, model: PackedTree | undefined): readonly [number, number] {
    const g = lieOn(block.fit, lies);
    if (!model?.end) return g;
    // (Once a tree, for its block as it is and the chart as it lies.)
    const kept = this.leans.get(block) ?? new Map<string, readonly [number, number]>(), key = `${place} ${block.fit[2]}`;
    this.leans.set(block, kept);
    let lean = kept.get(key);
    if (!lean) {
      // (The processor's land may not be at its finest yet, just after a jump, where the card's block is: its big forms' slope till the two agree.)
      if (Math.abs(heightAt(x, z) - y) > 0.3) return g;
      const [c, s] = [size * Math.cos(turn), size * Math.sin(turn)], [ex, , ez] = model.end;
      kept.set(key, (lean = leanOn(heightAt, g, x, z, [ex * c - ez * s, ex * s + ez * c])));
    }
    return lean;
  }
  private readonly leans = new WeakMap<Block, Map<string, readonly [number, number]>>();
  /** The young tree that grows on a dead one, on so many of those broken or fallen (treeStands.ts NURSE): its own kind's, where its wood is torn or on top of it. */
  private nursed(tree: number, place: number, x: number, y: number, z: number, size: number, turn: number, [lies, south, lx, lz]: readonly [number, number, number, number], put: (tree: number, at: [number, number, number], size: number, laid: readonly number[]) => void) {
    const perch = this.trees[tree]?.perch, young = this.own[Math.floor(tree / AGED) * AGED + YOUNG]!, n = drawOf(place, 7);
    if (!perch || young < 0 || !this.trees[young] || byteOf(n, 0) >= NURSE[0]) return;
    const [c, s] = [size * Math.cos(turn), size * Math.sin(turn)], [dx, dz] = [perch[0] * c - perch[2] * s, perch[0] * s + perch[2] * c];
    put(young, [x + dx, y + perch[1] * size + lies * (lx * dx + lz * dz), z + dz], 0.32 + 0.22 * byteOf(n, 8), [0, south, 0, 0]);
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
      gl.uniform4fv(made.u.u_fit!, tree.fit);
      setLeaf(gl, made.u, tree);
      gl.uniform3fv(made.u.u_bark!, tree.bark);
      gl.uniform3fv(made.u.u_crown!, tree.crown);
      gl.uniform3fv(made.u.u_crownSize!, tree.crownSize.map((v) => Math.max(0.3, v)));
      this.lookOf(made, Number(which));
      gl.drawElementsInstanced(gl.TRIANGLES, part.count, part.index, 0, list.length / PLANT);
    }
    gl.bindVertexArray(null);
  }

  /** Its trees' looks now (treeYear.ts), its north's and its south's: worked out once a beat's season. */
  private year: { at: number; of: typeof ENV; north: Record<ForestKind, LookNow>; south: Record<ForestKind, LookNow>; impostors: Float32Array; kinds: Float32Array } | null = null;
  private yearNow() {
    const at = season.phase - LAG;
    if (this.year?.at !== at || this.year.of !== ENV) {
      const south = at + southLater(ENV, SEED);
      const blossom = worldForms().blooms.blossom;
      const [n, s] = [forestLooks(at, this.world, blossom), forestLooks(south, this.world, blossom)];
      this.year = { at, of: ENV, north: n, south: s, impostors: impostorLooks(n, s, this.year?.impostors), kinds: kindYears(n, s, this.year?.kinds) };
    }
    return this.year;
  }
  /** A tree's look now, its kind's, for its models' draw; a dead one, not a leaf. */
  private lookOf(made: Made, tree: number) {
    const { north, south } = this.yearNow(), { name, age } = POOL[tree]!;
    const [n, s] = [north[name], south[name]].map((l) => (isDead(age) ? { ...l, leaves: 0, bloom: [1, 1, 1, 0], fruit: [1, 1, 1, 0] } : l)) as [LookNow, LookNow];
    const gl = this.gl;
    // (The shadows' program has no colours, but the leaves that are on: without them a wood in full leaf threw the shadows of its boughs alone.)
    if (made.u.u_toneAs) gl.uniform3fv(made.u.u_toneAs, [...n.toneA, ...s.toneA]);
    if (made.u.u_toneBs) gl.uniform3fv(made.u.u_toneBs, [...n.toneB, ...s.toneB]);
    gl.uniform1fv(made.u.u_shares!, [n.leaves, s.leaves]);
    if (made.u.u_blooms) gl.uniform4fv(made.u.u_blooms, [...n.bloom, ...s.bloom]);
    if (made.u.u_fruits) gl.uniform4fv(made.u.u_fruits, [...n.fruit, ...s.fruit]);
    if (made.u.u_budsOf) gl.uniform1fv(made.u.u_budsOf, [n.buds, s.buds]);
  }
  /** Its trees' balls, looks and layers of the pictures (`near`: the full ones bound, an impostor's; else the far ones, a dot's or a far shadow's). */
  private spheres(made: Made, near: boolean) {
    const gl = this.gl, u = made.u, pool = near ? this.poolNear : this.poolFar;
    this.balls ??= Float32Array.from(POOL.flatMap((_, i) => ((b) => (b ? [...b.centre, b.radius] : [0, 0, 0, 0]))(this.trees[this.own[i]!])));
    for (let i = 0; i < POOL.length; i++) {
      const o = this.own[i]!;
      if (o < 0) continue;
      pool[4 * i] = near ? this.nearOf[o]! : this.layerOf[i]!;
      pool[4 * i + 1] = this.nearOf[o]!;
      pool[4 * i + 2] = this.trees[o]!.top;
      pool[4 * i + 3] = this.trees[o]!.end ? 1 : 0;
    }
    gl.uniform4fv(u.u_spheres!, this.balls);
    gl.uniform4fv(u.u_pool!, pool);
    if (u.u_looks) gl.uniform4fv(u.u_looks, this.yearNow().impostors);
    if (u.u_kindYears) gl.uniform4fv(u.u_kindYears, this.yearNow().kinds);
    if (u.u_squashes) gl.uniform3fv(u.u_squashes, near ? this.squashes : this.unsquashed);
    if (u.u_kindTones) gl.uniform4fv(u.u_kindTones, FOREST_KINDS.flatMap((_, k) => [...(this.crowns.kinds ?? []).slice((k * CROWN_VIEWS + 1) * 4, (k * CROWN_VIEWS + 2) * 4)]));
  }
  /** The pictures on their units: the full ones (`near`; the far ones while there are none, none of them then named) or the far ones. */
  private bindAtlas(made: Made, near: boolean) {
    const gl = this.gl;
    const atlas = near ? (this.near ?? this.atlas!) : this.atlas!;
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNITS[0]);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, atlas.colours);
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNITS[1]);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, atlas.surfaces);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(made.u.u_colours!, ATLAS_UNITS[0]);
    gl.uniform1i(made.u.u_surfaces!, ATLAS_UNITS[1]);
  }

  /** Draws so many of some blocks' trees as impostors, or as `dots` (`made`: their program, in use, its uniforms set). */
  private impostors(made: Made, runs: readonly Run[], now: number, dots = false, land: Terrain | null = null, near = false) {
    const gl = this.gl;
    const u = made.u;
    if (u.u_pieces) drawnGround(gl, u, land);
    this.spheres(made, near);
    this.bindAtlas(made, near);
    if (u.u_groupPage) gl.uniform1i(u.u_groupPage, this.layers);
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
   * ones, then as impostors, then as dots the rest, those of `runs` (glWoods.ts); far off, on the land as it is drawn (`land`).
   */
  draw(see: readonly number[], eye: V3, woods: Woods, runs: readonly Run[], land: Terrain, { zoom, reach, now, within, beyond, seen }: { zoom: number; reach: number; now: number; within: number; beyond: number; seen?: Seen }) {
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
    // (A run of them has both where some of its trees are near enough for an impostor, some far enough for a dot. Their trees want their full pictures.)
    const near = runs.filter((r) => r.from < ((DOTS.at + DOTS.over) * (SIZES[0] + SIZES[1]) * SEEN_BIG.most) / zoom);
    this.wantNear(near, performance.now());
    this.impostors(made, near, now, false, land, true);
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
    // (And those near enough for an impostor with no full pictures now: their dots from there.)
    this.impostors(made, this.wanted.length || this.nearOf.some((l, i) => l < 0 && this.own[i] === i) ? runs : runs.filter((r) => r.to > (DOTS.at * LEAST) / zoom), now, true, land);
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
    for (const a of [this.atlas, this.near]) for (const t of a ? [a.colours, a.surfaces] : []) gl.deleteTexture(t);
  }
}
