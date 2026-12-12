// The rising camera's trial, drawn (CameraTrial.tsx): the land, what stands on it, our gate, the DHD and the character under one camera, with one
// depth and one sun's shadows, in flat tones as the game's 3D things. The far land (far.ts) and the whole sky (glSky360.ts)
// round them. Rough: a trial.
import { CHOICE, COVER_GLSL, COVERS, N_COVERS, season, THIN, tonesNow, TONES_EACH, WOODED } from './cover.ts';
import { ENV, SEED } from './planet.ts';
import { SHAPE } from './relief.ts';
import { CardTimer } from './cardTimer.ts';
import { MODEL_GLSL, SKIN_GLSL, drawModel } from '../../lib/character/glPerson.ts';
import type { Footing } from '../../lib/character/ground.ts';
import type { Model } from '../../lib/character/rig/model.ts';
import { DHD_CORNER, PART as DHD, dhdMesh } from '../../lib/dhd/mesh.ts';
import { toWorld } from '../../lib/dhd/place.ts';
import { gateMeshes } from '../../lib/gate3d/glGate3d.ts';
import { CHEVRONS, RADIUS } from '../../lib/gate3d/layout.ts';
import { CORNER, PART, type Mesh } from '../../lib/gate3d/mesh.ts';
import { STONE_NAMES, textureNow } from '../../lib/gate3d/texture.ts';
import { HORIZON_RADIUS } from '../../lib/gateShine.ts';
import { backMesh, sideMesh } from '../models/gateBack.ts';
import { STAND_GLSL, standMesh } from './stands.ts';
import { CENTRE, DHD_AT, GateWorld, KEYS, centreFor, type GateNow, type Made } from './gateWorld.ts';
import { CORNER_GLSL, FAR_SHADOWS, GATE_CORNER_GLSL, GATE_GLSL, GLOWS, LAND_SHADOW_GLSL, LAND_SHADOWS, OPEN_GLSL, OWN_SHADOWS, ROUND_GLSL, SHADOWS, STONE_GLSL, WORLD_CORNER_GLSL } from './glsl.ts';
/** The texture unit of the land's own shadow's map (glsl.ts LAND_SHADOW_GLSL): one no other uses (0 to 15 are taken, the sky's pictures on 1 and 2); WebGL2 gives 32 at least. */
const LAND_UNIT = 16;
/** The same map again, read as plain depths by the vertex shaders (glsl.ts LAND_SHADOW_VS_GLSL): through a sampler of its own, that compares nothing. */
const LAND_DEPTH_UNIT = 19;
import { isSeen, planesOf, type Plane } from './cull.ts';
import { FAR_CORNER, FROM, FarLand, hiddenRings, RINGS, SECTORS, TILE, TO, farTriangles, sectorSees, spanFor, tilesRound, treesIn, treesOf, TREES_TO, type Span } from './far.ts';
import { HERE, HOME, MADE, RADIUS as GLOBE, UP, carried, flatAt, follow, frameAt, globeHeight, landReady, origin, planetMade, wayTo } from './globe.ts';
import { cellsOf, LATTICES, pointOf } from './relief.ts';
import { look, LOOK_COUNT, lookCells, lookPoint } from './look.ts';
import { GLOBE_GLSL, HERE_GLSL } from './globeGlsl.ts';
import { SKY_GLSL, Sky360, type Aloft, type SkyNow } from './glSky360.ts';
import { Terrain } from './glTerrain.ts';
import { GRID } from './quadtree.ts';
import { COLS, TERRAIN_VS } from './terrainGlsl.ts';
import { BIG_FORMS, GEOMETRY, SLOPES } from './terrain.ts';
import { compiling, requestProgram, sourcesOf } from '../../lib/glProgram.ts';
import { PIECE, THING, groundOfPiece, here, pieceAt, pieceIn, points, type Piece } from './land.ts';
import { LAG as SEASON_LAG } from '@stargate/shared';
import { cubeKey, cubesRound, middleOf } from './cells.ts';
import { shadedBy, type LandLight } from './light.ts';
import { GROUND_GLSL, GROUND_PX, GroundPaint } from './groundPaint.ts';
import type { GlobeNow } from './world.ts';
import { heldTo } from './pieces.ts';
import { DETAIL_DEFAULTS, lodOf, nearOf, type Detail } from './detail.ts';
import { FROM_G_GLSL, FS_CLASSIFY, FS_COPY, FS_PACK, FS_SMOOTH, FULL_VS, G_INPUTS_GLSL, ONCE_UNITS, OnceBuffers, SLOPES_AT_GLSL, SLOPES_NORMAL_GLSL, onceWay, type OnceWay } from './glLandOnce.ts';
import { KINDS, TALL, farMesh, thingMesh, type Kind } from './things.ts';
import { Forest, PLANT, TREE_KINDS, TRUNK, farPlantedOf, nameOf, plantedOf } from './forest.ts';
import { CARD_DEPTH_FS, CARD_PIXEL_GLSL, CARD_READ_GLSL, CARD_TONE, CARD_UNIT, FADED_GLSL, TONE_MOST, TUFT_FEEDBACK, cardVs } from './grassCards.ts';
import { TUFT_VS, TURF_GLSL, Turf, bladeVs } from './turf.ts';

type V3 = readonly [number, number, number];
export type Colors = { grass: V3; soil: V3; leaf: V3; leaf2: V3; rock: V3; tuft: V3; moss: V3; bark: V3; floor: V3 };
export type TrialView = {
  /** The eye flies: where it is over the planet (none: it is near the ground, by the gate). */
  aloft?: Aloft | null;
  /** The planet's air and light now, the sky's bodies (world.ts globeAt): the sky seen from the eye is worked out from it, from the ground too (docs/REAL_SKY_PLAN.md). */
  globe?: GlobeNow;
  /** How far the land is drawn in detail (none: detail.ts DETAIL_DEFAULTS). */
  detail?: Detail;
  /** The planet terrain's pieces tinted by their depth (a debug view). */
  tint?: boolean;
  /** The terrain's debug views (never kept): its pieces frozen as chosen then (glTerrain.ts prepare); its grid drawn on it. */
  freeze?: boolean;
  grid?: boolean;
  width: number;
  height: number;
  dpr: number;
  /** (`roll`, radians: its up turned to its right; the free camera's.) */
  eye: { x: number; y: number; z: number; pitch: number; yaw: number; level: number; roll?: number };
  focal: number;
  /** Whom it follows; the model, its joints (their x `aside`, their z `from` further on). */
  who: { x: number; y: number; z: number };
  /** Where the land is made round: whoever walks, or the free camera. */
  round: { x: number; y: number; z: number };
  up: number;
  map: number;
  /** The eye so close to things that they need a finer depth; through his eyes: he isn't drawn, only his shadow. */
  close: boolean;
  eyes: boolean;
  /** How much of him is there, dissolving as the eye goes through him to the DHD's dial (dhdUse.ts): 1 all of him (none: the same), 0 none. */
  there?: number;
  model: Model | null;
  skin: Float32Array | null;
  from: number;
  aside: number;
  light: LandLight;
  /** The wind at the ground: its way, how hard (0 to 1). */
  wind: readonly [x: number, z: number, hard: number];
  sky: SkyNow;
  gate: GateNow;
  /** No world round it, only these colours: up, level, and under (the event horizon's tool). */
  plain?: readonly [V3, V3, V3] | null;
  now: number;
  colors: Colors;
};

/** How far the second, coarser shadows go, m. */
const FAR_REACH = 170;
/** The shadow of whoever walks: how far round them it goes, and how far on it falls, m. */
const OWN_REACH = 1.7;
const OWN_DEEP = 60;
const HEAD = `#version 300 es
precision highp float;
precision highp int;
uniform mat4 u_see;`;
/** What is drawn, each by a program of its own: the ground, things on it, whoever walks, the gate and the DHD, the far land, its trees, the grass, the far grass's cards. */
const KIND = { ground: 0, thing: 1, person: 2, stone: 3, far: 4, farTree: 5, grass: 6, card: 7 } as const;
type Drawn = keyof typeof KIND;
/** Grass, as blades or as cards of them: lit the same. */
const isGrass = (kind: number) => kind === KIND.grass || kind === KIND.card;
/**
 * How much of the ground at one's feet its strewn shapes cover (`nearGround`'s three sizes, one over another, three in four drawn): its grass under
 * them is reckoned by it, so that the grass and its blades together are the far land's meadow on the whole (docs/land-up-close-plan/10 R1; the
 * blades 1 / 0.86 of the grass under them, as they were). test/landNear.test.ts measures both from the shapes themselves.
 */
export const STREWN_COVER = 0.182;
/** A blade's shade on the whole, of its grass (0.74 + 0.36 s.y + 0.07 s.z, three in four drawn: s.y over a quarter). */
export const BLADE_MEAN = 0.977;
export const GRASS_UNDER = 1 / (1 - STREWN_COVER + (STREWN_COVER * BLADE_MEAN) / 0.86);
export const GRASS_BLADE = GRASS_UNDER / 0.86;
/** How steeply what is finer than the land's big forms lights it, over their bands: the bands' own steepness on the whole (R2). */
export const SOFT = 1.1;
/** GLSL: a far tree's light, the same all over each of its faces. */
const FAR_TREE_GLSL = `
  float facing = dot(n, u_sunTo);
  float lit = (0.55 * smoothstep(-0.012, 0.012, facing - 0.02) + 0.45 * smoothstep(-0.012, 0.012, facing - 0.42)) * min(1.6, 0.85 / max(u_sunTo.y, 0.4));
  vec3 light = u_ambient * (0.92 + 0.14 * n.y) + u_direct * lit * v_shine.w + u_direct * u_grass * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * v_shine.w);
  v_color = mix(mix(c * light, u_wash.rgb, u_wash.a), v_air.rgb, v_air.a);
  v_color = 1.0 - (1.0 - min(v_color, vec3(1.0))) * (1.0 - v_shine.rgb);`;
const FS_FAR_TREE = `#version 300 es
precision highp float;
in vec3 v_color;
out vec4 o;
void main() { o = vec4(v_color, 1.0); }`;
/** `depth`: for the shadows, only where it is. */
const vs = (kind: number, depth = false) => `${HEAD}
const int u_kind = ${kind};
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
// A thing: where, how big; its turn, how light.
layout(location = 3) in vec4 a_place;
layout(location = 4) in vec2 a_how;
uniform vec3 u_tints[6];
// Small things are gone this far off, m (0: never).
uniform float u_small;
// Where the eye is, and whom it follows.
uniform vec3 u_eyeAt;
uniform vec3 u_whoAt;
// How tall things are: seen from higher and higher they go into the land.
uniform float u_tall;
// Where the far trees grow in as the near ones stop, round whom, m (detail.ts nearOf).
uniform vec2 u_farTrees;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out float v_thin;
${depth ? '' : TURF_GLSL + ROUND_GLSL + CORNER_GLSL}
${depth || kind !== KIND.thing ? '' : GATE_CORNER_GLSL}
${kind === KIND.farTree ? 'uniform vec3 u_direct;\nuniform vec3 u_ambient;\nuniform vec3 u_grass;\nuniform vec4 u_wash;' : ''}
void main() {
  vec3 at = a_at;
  vec3 n = a_out;
  vec3 c = a_color;
  v_thin = 0.0;
  if (u_kind == 5) {
    // A far tree: none where the near ones stand.
    float off = length(a_place.xz - u_whoAt.xz);
    vec2 t = vec2(cos(a_how.x), sin(a_how.x));
    at = vec3(at.x * t.x - at.z * t.y, at.y, at.x * t.y + at.z * t.x) * a_place.w * smoothstep(u_farTrees.x, u_farTrees.y, off) * u_tall + a_place.xyz;
    n = vec3(n.x * t.x - n.z * t.y, n.y, n.x * t.y + n.z * t.x);
    c = u_tints[a_how.y > 0.98 ? 0 : 1] * a_how.y;
  }
  if (u_kind == 1) {
    vec2 t = vec2(cos(a_how.x), sin(a_how.x));
    float big = u_small > 0.0 ? 1.0 - smoothstep(u_small * 0.75, u_small, length(a_place.xyz - u_eyeAt)) : 1.0;
    at = vec3(at.x * t.x - at.z * t.y, at.y, at.x * t.y + at.z * t.x) * a_place.w * big${depth ? '' : ' * u_tall'} + a_place.xyz;
    n = vec3(n.x * t.x - n.z * t.y, n.y, n.x * t.y + n.z * t.x);
    if (c.x < 0.0) {
      v_thin = c.x > -2.5 || abs(c.x + 4.0) < 0.5 ? 0.6 : 0.0;
      c = u_tints[int(-c.x - 0.5)] * c.y * a_how.y;
    }
  }
  v_at = at;
  v_out = n;
  v_color = c;
${depth ? '' : '  round_(at);'}${kind === KIND.farTree ? FAR_TREE_GLSL : ''}${!depth && kind === KIND.thing ? '  gateOn(at, n, v_blue, v_orange);' : ''}
  // (The planet's curve.)
  vec2 away = at.xz - u_eyeAt.xz;
  vec3 seen = at - vec3(0.0, u_kind == 4 ? dot(away, away) / 12742000.0 : 0.0, 0.0);
  gl_Position = u_see * vec4(seen, 1.0);
}`;
/** The far land, round the eye on the planet as it curves (globe.ts): `u_from` from the eye to the mesh's middle, `u_flat` how flat it gets (from high up the sky's shader goes on from it, which has no heights). */
const farVs = `${HEAD}
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec2 a_flat;
uniform vec2 u_from;
uniform vec2 u_level;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out vec3 v_rel;
out float v_depth;
out vec3 v_q;
out vec3 v_way;
// (No slopes kept: terrainGlsl.ts TERRAIN_VS has them.)
flat out ivec4 v_slots;
out vec3 v_abk;
flat out vec3 v_along;
// (No climate of its own: the gate's, u_here; nor where it lies.)
out vec2 v_climate;
out vec3 v_shape;
out vec3 v_k;
out vec3 v_north;
uniform vec3 u_eyeAt;
// (The planet's point under a place of the gate's chart, relief.ts and look.ts: as exact as the old ring mesh needs.)
vec3 pointAt_(vec2 p) {
  float r = max(length(p), 1e-3);
  float t = r / ${GLOBE.toFixed(1)};
  return vec3(p.x / r * sin(t), -2.0 * pow(sin(0.5 * t), 2.0), p.y / r * sin(t)) * ${GLOBE.toFixed(1)};
}
void main() {
  v_climate = vec2(-1000.0, 0.0);
  v_shape = vec3(0.0);
  v_k = vec3(0.0);
  v_north = vec3(0.0, -1.0, 0.5);
  v_depth = -1.0;
  v_slots = ivec4(-1);
  v_abk = vec3(0.0);
  v_along = vec3(1.0, 0.0, 0.0);
  float y = a_at.y * u_level.y - 100.0 * (1.0 - u_level.y);
  v_at = vec3(a_flat.x, a_at.y, a_flat.y);
  // (Where its own relief is read: the point under it, relief.ts pointOf.)
  float r_ = max(length(a_flat), 1e-3);
  float t_ = r_ / ${GLOBE.toFixed(1)};
  v_way = vec3(a_flat.x / r_ * sin(t_), cos(t_), a_flat.y / r_ * sin(t_));
  // (From the eye's: its relief's and look's cells are the eye's, glTrial.ts each beat.)
  v_q = pointAt_(a_flat) - pointAt_(u_eyeAt.xz);
  v_out = a_out;
  v_color = vec3(0.0);
  vec2 off = a_at.xz + u_from;
  float far = max(length(off), 0.001);
  float a = far / ${GLOBE.toFixed(1)};
  float s = sin(0.5 * a);
  v_rel = vec3(off / far * sin(a) * (${GLOBE.toFixed(1)} + y), y - u_level.x - 2.0 * s * s * (${GLOBE.toFixed(1)} + y)).xzy;
  gl_Position = u_see * vec4(v_rel, 1.0);
}`;
const person = (depth = false) => `${HEAD}
${MODEL_GLSL}
${SKIN_GLSL}
uniform vec2 u_from;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out vec4 v_paint;
out vec2 v_look;
${depth ? '' : WORLD_CORNER_GLSL}
void main() {
  v_at = skinned(vec4(a_at, 1.0)) - vec3(u_from.x, 0.0, u_from.y);
  v_out = skinned(vec4(a_out, 0.0));
  v_color = a_color;
  v_paint = a_paint;
  v_look = a_look;
${depth ? '' : '  round_(v_at);'}
  gl_Position = u_see * vec4(v_at, 1.0);
}`;
/**
 * The far land's programs tried side by side on the same frames (Play in 3D's ?landtrials, scripts/bench: landShots.mjs `covers`, landProfile.mjs):
 * its fragment shader as it is (0); the covers' cost cut (docs/LAND_UP_CLOSE_PLAN.md phase 3): the choosing field from its vertices (1: terrainGlsl.ts
 * TERRAIN_VS `field`), that and at a border only its two most covers' tones (2), no field at all (3: what the cut can save at most); one plain colour
 * (4: its vertices and triangles alone, what its pixels cost the rest); its relief pixel by pixel as it was before 2026-12-11 (5: finerGlsl `was`); and
 * with one part of its pixels' work left out, what that part costs (6 to 9: the clouds under the eye, gone since, the air along the way, the planet's own colours
 * far off, its own shadow). 1 to 4 and 6 to 9 not meant to be seen.
 */
export const LAND_TRIALS = ['as it is', 'the field at the vertices', 'and two covers a border', 'no field (the most saved)', 'one plain colour', 'the relief pixel by pixel as it was', 'the same: no clouds under the eye any more (2026-12-11)', 'no air worked out along the way', 'no planet\'s own colours far off', 'its own shadow never read'] as const;
/** The plain colour's fragment shader (LAND_TRIALS 4): nothing worked out a pixel. */
const FS_PLAIN = `${HEAD}
out vec4 o;
void main() { o = vec4(0.45, 0.5, 0.35, 1.0); }`;
/**
 * The ground's textures laid on the planet terrain (docs/land-up-close-plan/10-one-ground-at-every-distance.md, phase 2; groundPaint.ts): each
 * material's share of the place as its colours have it (its grass, its litter under trees, its bare earth or a desert's sand, its rock, scree where
 * the rock lies gently, its snow; the far woods' canopy untextured: its trees' tops are its detail), the two strongest read at their three sizes,
 * their brightness against their mean over its colour (R1: its colour kept on the whole), their bumps in its light as softly as its finer slopes
 * (R2). None read where a pixel is wider than their biggest size's shapes (GROUND_PX), each size faded out before (FADES). Mud is painted for the biomes to come (a
 * wetland's), none of today's covers lay it.
 */
const GROUND_LAY = `  vec3 gdx = dFdx(v_at);
  vec3 gdy = dFdy(v_at);
  if (u_groundOn > 0.5 && px < ${GROUND_PX.toFixed(2)}) {
    float gNear = off < u_nearGround.y ? 1.0 - smoothstep(u_nearGround.x, u_nearGround.y, off) : 0.0;
    // (In the order its colours are laid, farLand: its cover's rock, its cover's snow and the season's, then its lines, the bare rock's over the
    // snow. The snow's first, as it was, a plateau of bare rock had the snow's texture, 2026-12-12.)
    float gSnow = mix((1.0 - (1.0 - cw0_) * (1.0 - snowNow_)) * (1.0 - lines_.x), 1.0, lines_.y);
    float gRock = mix(cw1_ * (1.0 - cw0_) * (1.0 - snowNow_), 1.0, lines_.x) * (1.0 - lines_.y);
    float gOpen = max(0.0, 1.0 - gSnow - gRock);
    float gCanopy = (1.0 - gNear) * woods_g * gOpen;
    float gGround = gOpen - gCanopy;
    float gSand = soil_ > 0.001 ? clamp(cw9_ / soil_, 0.0, 1.0) : 0.0;
    // (No grass's on a desert, as none grows there: its near ground's had ignored it, and a desert was blotched like a meadow, 2026-12-12.)
    float gGrass = mix(1.0 - soil_, grown_g * (1.0 - under_g), gNear) * (1.0 - cw${COVERS.indexOf('desert')}_);
    float gLitter = gNear * under_g;
    float gBare = max(0.0, 1.0 - gGrass - gLitter);
    float gSteep = smoothstep(0.25, 0.45, 1.0 - mesh.y);
    // (The two strongest, in groundPaint.ts MATERIALS' order; each chosen, not indexed: no array a GPU would keep out of its registers.)
    int gA = 0;
    int gB = 0;
    float gWa = -1.0;
    float gWb = -1.0;
    for (int i = 0; i < 7; i++) {
      float w = i == 0 ? gGround * gGrass : i == 1 ? gGround * gBare * (1.0 - gSand) : i == 2 ? gGround * gLitter : i == 3 ? gRock * gSteep : i == 4 ? gRock * (1.0 - gSteep) : i == 5 ? gSnow : gGround * gBare * gSand;
      if (w > gWa) {
        gWb = gWa;
        gB = gA;
        gWa = w;
        gA = i;
      } else if (w > gWb) {
        gWb = w;
        gB = i;
      }
    }
    vec3 gPlanes = groundPlanes(mesh);
    vec4 gT = groundOf(ivec2(gA, gB), vec2(gWa, gWb > 0.01 ? gWb : 0.0), gCanopy + 0.0001, v_at, gdx, gdy, gPlanes, px);
    // (Each size faded into its mean by GROUND_GLSL before GROUND_PX: nothing ends at a line.)
    c *= gT.x;
    // (Their bumps: the light as on its finer slopes, R2.)
    float gFacing = dot(normalize(n - gT.yzw), u_sunTo);
    lit = max(0.0, lit + ${SOFT.toFixed(2)} * (gFacing - facing) * min(1.5, 0.75 / max(level, 0.45)));
  }`;
/**
 * The fragment shaders, each kind's; the far land's covers tried (`cover`, LAND_TRIALS); `once`: the far land's as B (glLandOnce.ts), over the window
 * once a pixel, its inputs from G (`fromG`), its slopes' normal and its footprint G's, nothing near (from 3 km up), no grid.
 */
const fs = (kind: number, cover = 0, once = false) => `${HEAD}
${kind === KIND.card ? '// (A card: its tuft lit as blades are.)\n' : ''}const int v_kind = ${kind === KIND.card ? KIND.grass : kind};
${once ? '' : 'in vec3 v_at;\nin vec3 v_out;\nin vec3 v_color;'}
${kind === KIND.card ? `${CARD_PIXEL_GLSL}\nfloat v_thin;` : kind === KIND.grass ? `in float v_thin;\n${FADED_GLSL}` : kind === KIND.thing ? 'in float v_thin;' : 'const float v_thin = 0.0;'}${isGrass(kind) ? '\n// The ground under a blade: what it is lit by, as its ground (turf.ts bladeVs).\nin vec3 v_ground;' : ''}
${kind === KIND.person ? 'in vec4 v_paint;\nin vec2 v_look;' : 'const vec4 v_paint = vec4(0.0);\nconst vec2 v_look = vec2(0.0);'}
${kind === KIND.far && once ? `uniform float u_tintLevels;\nuniform float u_gridShown;\nuniform float u_finer;\n// (Its slopes worked out in G: every piece has them.)\nconst ivec4 v_slots = ivec4(0);\nuniform mat3 u_origin;\n${G_INPUTS_GLSL}` : kind === KIND.far ? "in vec3 v_rel;\n// Its piece's depth and how far turned into its parent (terrainGlsl.ts; -1: the old ring mesh), tinted by them or not (the debug view).\nin float v_depth;\nuniform float u_tintLevels;\nuniform float u_gridShown;\n// Whether the relief finer than its pieces lights it pixel by pixel (Graphics, detail.ts relief).\nuniform float u_finer;\n// Its slopes' places and frame (terrainGlsl.ts TERRAIN_VS; the old ring mesh: none), the slopes' atlas.\nflat in ivec4 v_slots;\nin vec3 v_abk;\nflat in vec3 v_along;\n" + SLOPES_AT_GLSL + "\n// Where its own relief is read, from the eye's point (relief.ts: u_cell and u_in the eye's; the old ring mesh: the point itself, none set).\nin vec3 v_q;\nin vec3 v_way;\n// The chart's axes at its origin (globe.ts origin).\nuniform mat3 u_origin;" : 'in vec4 v_air;\nin vec4 v_shine;'}
${once ? '// (Nothing near from 3 km up: no sun map read, glsl.ts OPEN_GLSL.)\nuniform float u_shaded;\nfloat openAt(vec3 at, vec3 n) { return 1.0; }' : OPEN_GLSL}
${kind === KIND.far ? (cover === 9 ? '// (Its own shadow never read: LAND_TRIALS 9.)\nuniform float u_landShaded;\nfloat landOpen(vec3 rel, vec3 n) { return 1.0; }' : LAND_SHADOW_GLSL) : ''}
uniform vec4 u_wash;
uniform vec3 u_floor;
// Where the ground's fine detail gives way to the far land's colours, from the eye, m (detail.ts nearOf).
uniform vec2 u_nearGround;
${kind === KIND.far ? '// The land\'s own colour alone, unlit and without its air (?show=albedo: what scripts/bench/landApproach.mjs reads).\nuniform float u_albedo;' : ''}
${kind === KIND.far && !once ? `// Its ground's textures (groundPaint.ts, docs/land-up-close-plan/10 phase 2).\n${GROUND_GLSL}` : ''}
uniform vec3 u_leaf;
uniform vec3 u_rock;
uniform vec3 u_snow;
uniform vec3 u_grass;
uniform vec3 u_soil;
uniform vec3 u_eyeAt;
out vec4 o;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
${TURF_GLSL}
${ROUND_GLSL}
${kind === KIND.far ? GLOBE_GLSL : HERE_GLSL}
${STONE_GLSL}
${kind === KIND.person ? '' : GATE_GLSL}
${kind === KIND.person ? '// The gate\'s light on them: the way to it, how far round them it reaches; its colour.\nuniform vec4 u_glowFrom[2];\nuniform vec3 u_glow[2];\n// How much of them is there: pixel by pixel, in a fine even pattern.\nuniform float u_there;' : 'const vec4 u_glowFrom[2] = vec4[2](vec4(0.0), vec4(0.0));\nconst vec3 u_glow[2] = vec3[2](vec3(0.0), vec3(0.0));'}
${kind === KIND.far || kind === KIND.ground || kind === KIND.stone || kind === KIND.person ? '' : 'in vec3 v_blue;\nin vec3 v_orange;'}
float tone(float v, float w) { float e = max(fwidth(v), w); return smoothstep(-e, e, v); }
${kind === KIND.far ? `// Its own place's climate (docs/LAND_UP_CLOSE_PLAN.md phase 1: no country of the gate's): its warmth at the sea's level and its rain, its patch's
// (terrainGlsl.ts pass 0), its seasons' swing and its rain's season, its first level's: its summer so high (m over the gate's ground), what grows by it
// (land.ts woodyAt, the trees: their climate the same, globe.ts climateAt). The old ring mesh has none: the gate's.
// Where it lies (terrainGlsl.ts pass 0): a valley's floor, a ridge, a closed hollow's depth, m (to 255).
// Its climate's year and the way north (TERRAIN_VS, at its vertices: read aside as the trees' is, globe.ts climateAt). (B: G's, glLandOnce.ts.)
${once ? '' : 'in vec2 v_climate;\nin vec3 v_shape;\nin vec3 v_k;\nin vec3 v_north;'}
vec4 own_;
vec3 k_;
${cover === 1 || cover === 2 ? '// The choosing field from its vertices (the cost cut tried: LAND_TRIALS).\nin float v_choice;\n' : ''}void ownClimate() {
  k_ = v_k;
  own_ = v_climate.x < -500.0 ? vec4(u_here.x, u_here.y, u_here.w, -1.0) : vec4(v_climate.x + u_land.z * u_land.x + k_.x, v_climate.y, k_.y, k_.x);
}
${COVER_GLSL}
// Its covers here (cover.ts: one a spot, a pixel wide at their borders) and their tones now, mixed by their shares: its open ground's plants, its woods'
// canopy, its soil, how wooded (docs/LAND_UP_CLOSE_PLAN.md phase 3); the season's warmth now over its year's (its north's or its south's).
vec3 grassC_;
vec3 leafC_;
vec3 soilC_;
float woodedC_;
float seasonC_;
float snowNow_;
// How sunny its slope n (the chart's frame at its origin) is: facing the equator, by the sine of its slope (cover.ts SHIFTS); none near the equator.
float sunnyOf(vec3 n) { return -sign(v_north.z) * smoothstep(0.05, 0.3, abs(v_north.z)) * dot(n.xz, v_north.xy); }
void coversHere(vec3 q, float high, vec3 n, float px) {
  // (The old ring mesh: the old look, the gate's own colours and woods by its climate, as its trees have them, land.ts oldLand.)
  if (own_.w < -0.5) {
${COVERS.map((_, i) => `    cw${i}_ = 0.0;`).join('\n')}
    grassC_ = u_grass;
    leafC_ = u_leaf;
    soilC_ = u_soil;
    woodedC_ = wetHere(high);
    seasonC_ = 99.0;
    snowNow_ = 0.0;
    return;
  }
  // (Where it lies and how its slope faces: docs/LAND_UP_CLOSE_PLAN.md phase 4.)
  vec2 sr = shiftedBy(own_.x - u_land.z * high, own_.y, v_shape.x, v_shape.y, v_shape.z, sunnyOf(n));
  float summer = sr.x;
  float rainHere = sr.y;
  float half_ = own_.w;
  float warm = summer - half_;
  float wets = rainHere / max(0.02, 0.02 * warm + own_.z);
  float field = ${cover === 1 || cover === 2 ? 'v_choice' : cover === 3 ? '0.0' : 'choiceAt(q, px)'};
  // (Its borders a pixel wide: how much its margins change across one.)
  float s = 0.6 * (fwidth(field) + fwidth(summer) / ${CHOICE.warmth.toFixed(1)}) + 0.002;
  float growing = growingWarmth(warm, half_);
  coverWeights(summer, warm, warm - half_, wets, growing, dryOf(rainHere, k_.z), 0.0, field, s);
  float north = smoothstep(-0.05, 0.05, v_north.z);
  // (One cover a spot but at its borders: that one's tones alone; one hemisphere's but near the equator.)
  int top = 0;
  float most = cw0_;
${COVERS.slice(1).map((_, j) => `  if (cw${j + 1}_ > most) { most = cw${j + 1}_; top = ${j + 1}; }`).join('\n')}
  if (most > 0.999) {
    grassC_ = toneOf(north, top, 0);
    leafC_ = toneOf(north, top, 1);
    soilC_ = toneOf(north, top, 2);
  }${cover === 2 ? ` else {
    // (Its two most covers' tones alone, by their shares: LAND_TRIALS 2.)
    int second = top == 0 ? 1 : 0;
    float next = -1.0;
${COVERS.map((_, i) => `    if (${i} != top && cw${i}_ > next) { next = cw${i}_; second = ${i}; }`).join('\n')}
    float w = most / max(most + next, 1e-6);
    grassC_ = mix(toneOf(north, second, 0), toneOf(north, top, 0), w);
    leafC_ = mix(toneOf(north, second, 1), toneOf(north, top, 1), w);
    soilC_ = mix(toneOf(north, second, 2), toneOf(north, top, 2), w);
  }` : ` else {
    int h = north > 0.5 ? 0 : ${N_COVERS};
    grassC_ = tonesOf(h, 0);
    leafC_ = tonesOf(h, 1);
    soilC_ = tonesOf(h, 2);
    if (north > 0.001 && north < 0.999) {
      int o = ${N_COVERS} - h;
      float k = north > 0.5 ? 1.0 - north : north;
      grassC_ = mix(grassC_, tonesOf(o, 0), k);
      leafC_ = mix(leafC_, tonesOf(o, 1), k);
      soilC_ = mix(soilC_, tonesOf(o, 2), k);
    }
  }`}
  woodedC_ = ${COVERS.map((c, i) => (WOODED[c] ? `${WOODED[c].toFixed(2)} * cw${i}_` : '')).filter(Boolean).join(' + ')};
  // (Its woods thinning towards their limit as their trees do: land.ts woodedAt, docs/LAND_UP_CLOSE_PLAN.md phase 5.)
  woodedC_ *= ${THIN.fewest.toFixed(2)} + ${(1 - THIN.fewest).toFixed(2)} * grownIn(growing, 0.0, wets, field);
  // (Its season now: its winter's warmth at its year's coldest, the field making its snow's edge ragged.)
  seasonC_ = warm + half_ * mix(-u_season, u_season, north) + 1.5 * field;
  snowNow_ = tone(-1.0 - seasonC_, 0.3);
}
#define GRASS_ grassC_
#define SOIL_ soilC_
// (The ground at one's feet: the far land's own covers under its detail, its snow lying now among them, docs/land-up-close-plan/10 R1.)
#define NOW_LINES(l) (l)
#define COVER_SNOW cw0_
#define COVER_ROCK cw1_
#define WOODED_ woodedC_
#define SNOW_NOW snowNow_
// Its bare soil among its plants: a desert's, a tundra's patches by its trees' tops' noise (the far land's and the ground's at one's feet alike).
float soilOf(float tops) { return cw9_ + 0.35 * cw2_ * tone(tops - 0.62, 0.03); }
float summerOwn(float high) { return own_.x - u_land.z * high; }
float wetOwn(float high) {
  float s = summerOwn(high);
  float edge = own_.w < -0.5 ? own_.z : max(0.02, 0.02 * (s - own_.w) + own_.z);
  return smoothstep(1.0, 2.6, own_.y / edge) * smoothstep(7.0, 10.0, s);
}
#define LAPSE u_land.z` : '#define summerOwn summerHere\n#define wetOwn wetHere\n#define LAPSE u_here.z\n#define GRASS_ u_grass\n#define SOIL_ u_soil\n#define NOW_LINES(l) (l)\n#define COVER_SNOW 0.0\n#define COVER_ROCK 0.0\n#define WOODED_ 1.0\n#define SNOW_NOW 0.0\nfloat soilOf(float tops) { return 0.0; }'}
// Bare rock over the trees and where it is too steep for soil; snow where it lies all year (summer under -1 °C): by its place's climate so high, ragged.
// The far land's lines, and the ground's at one's feet (docs/LAND_UP_CLOSE_PLAN.md phase 1: rock and snow underfoot where they are seen from afar).
vec2 linesAt(vec3 q, float high, vec3 n) {
  float rough = 260.0 * (${look('rough', 'q')} - 0.5) + 120.0 * (${look('rough2', 'q')} - 0.5);
  float bare = max(tone(4.0 - summerOwn(high + rough), 12.0 * LAPSE), tone(steepOver(n.y, high), 0.01));
  return vec2(bare, tone(-1.0 - summerOwn(high + 0.7 * rough - 900.0 * max(0.0, 0.78 - n.y)), 14.0 * LAPSE));
}
// The colours the far land and the ground at one's feet share (docs/land-up-close-plan/10 R1): its trees' tops' lumps (and its soil's patches), its
// meadow's grass, its rock in bands by height (its bare rock's, its cover's too).
// (Worked out once a pixel, before either is drawn and out of their branches (basesAt): their derivatives taken where every pixel takes them, each
// read once. Within the branches, copied into both, they had doubled the land's compile on Windows, 2026-12-11.)
float tops_;
vec3 meadow_;
vec3 stone_;
float soil_;
vec2 lines_;
// (What its textures are chosen by, docs/land-up-close-plan/10 phase 2: the ground at one's feet's grass and litter, the far land's woods; 0 where
// that one isn't drawn.)
float grown_g = 0.0;
float under_g = 0.0;
float woods_g = 0.0;
void basesAt(vec3 q, vec3 n) {
  tops_ = ${look('tops', 'q')} * 0.6 + ${look('tops2', 'q')} * 0.4;
  meadow_ = mix(GRASS_ * vec3(0.8, 0.9, 0.78), grassAt(GRASS_, ${look('tint', 'q')}), 0.5);
  stone_ = u_rock * (0.9 + 0.16 * tone(${look('stone', 'q + vec3(0.0, v_at.y * 2.4, 0.0)')} - 0.5, 0.03));
  soil_ = soilOf(tops_);
  lines_ = linesAt(q, v_at.y, n);
}
// The far land's colour: woods, with the tops of their trees, and meadows; higher, bare rock, then snow where it can lie: as its place's climate has them
// so high (land.ts woodyAt, its trees).
vec3 farLand(vec3 q, float off) {
  vec2 p = v_at.xz;
  float px = max(${once ? 'g_L' : 'length(fwidth(p))'}, 0.01);
  // (Their tops: lumps, lost as they get too small to see.)
  float tops = tops_;
  float groves = ${look('groves', 'q')};
  float lumps = 0.84 + 0.3 * mix(0.5, tone(tops - 0.5, 0.03), 1.0 - smoothstep(2.0, 9.0, px)) + 0.14 * mix(0.5, tone(groves - 0.5, 0.03), 1.0 - smoothstep(12.0, 50.0, px));
  vec3 stone = stone_;
${kind === KIND.far ? `  // (By its covers there, their tones now: cover.ts. The woods as the near land and the planet have them, turf.ts woodsAt, where its cover is woods.)
  float woods = woodsAt(q, px, 0.03) * woodedC_;
  woods_g = woods;
  vec3 open = mix(meadow_, soilC_, soil_);
  vec3 c = mix(open, leafC_ * lumps, woods);
  c = mix(c, stone, cw1_);
  c = mix(c, u_snow, cw0_);
  // (Snow lying in its cold season, where its warmth now is under freezing: less of it seen on its woods' canopy.)
  c = mix(c, u_snow * 0.97, snowNow_ * mix(1.0, 0.55, woods));` : `  // (The woods as the near land and the planet have them: turf.ts woodsAt.)
  float woods = woodsAt(q, px, 0.03) * wetOwn(v_at.y);
  vec3 c = mix(meadow_, u_leaf * lumps, woods);`}
  c = mix(c, stone, lines_.x);
  return mix(c, u_snow, lines_.y);
}
// Small flat shapes strewn about, one in each square of a grid turned its own way: how much of one is here, its chance, which half of it.
vec3 strewn(vec2 p, float size, float narrow, int n, float px) {
  float t = float(n);
  p = vec2(p.x * cos(t) - p.y * sin(t), p.x * sin(t) + p.y * cos(t)) / size;
  ivec2 i = ivec2(floor(p));
  vec3 r = vec3(one(i, n), one(i, n + 50), one(i, n + 90));
  vec2 q = fract(p) - 0.5 - 0.34 * (r.xy - 0.5);
  float a = r.z * 6.283;
  q = vec2(q.x * cos(a) + q.y * sin(a), q.y * cos(a) - q.x * sin(a));
  float w = narrow * (1.0 - pow(abs(q.x) / (0.2 + 0.12 * r.x), 1.6));
  float e = px / size;
  return vec3(smoothstep(-e, e, w - abs(q.y)) * (1.0 - smoothstep(narrow * 0.7, narrow * 2.4, e)), r.x * 0.5 + r.y * 0.5, step(0.0, q.y));
}
// The ground at one's feet (docs/land-up-close-plan/10-one-ground-at-every-distance.md R1): the far land's own colours (its meadow, its soil, its woods
// where its cover is woods, its cover's rock and snow, its snow lying now, its lines), each with its detail round it, its mean theirs, so that as it
// fades into the far land's nothing changes but the detail: blades over its grass, litter under the trees, grit and stones over rock, snow a little
// uneven. steep and lines by its big forms, as the far land's.
vec3 nearGround(vec3 q, vec2 p, float steep, float px, vec2 lines, out float wood) {
  vec4 turf = turfAt(q, p);
  // (Its woods where its cover is woods, as the far land's and the trees': none over the tree line, its grass grown back there.)
  float wild = turf.y;
  turf.y *= WOODED_;
  turf.x *= (1.0 - 0.8 * turf.y) / max(1.0 - 0.8 * wild, 0.2);
  turf.x *= (1.0 - lines.x) * (1.0 - lines.y);
  turf.y *= (1.0 - lines.x) * (1.0 - lines.y);
  wood = turf.y;
  // (Its grass the far land's meadow, drier and greener patch by patch round it: their mean the meadow's.)
  vec3 grass = meadow_ * mix(vec3(0.78, 0.93, 0.8), vec3(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, turf.w)) / vec3(0.93, 0.985, 0.875);
  // Earth, darker where it is damp; under the trees, needles and dead leaves.
  float grain = ${look('earth', 'q')};
  vec3 earth = SOIL_ * (0.9 + 0.2 * grain);
  float under_ = smoothstep(0.15, 0.6, wood);
  under_g = under_;
  vec3 under = mix(earth, u_floor * (0.9 + 0.2 * ${look('floor', 'q')}), under_);
  float grown = turf.x * (1.0 - smoothstep(0.1, 0.3, steep));
  grown_g = grown;
  vec3 a = strewn(p, 0.25, 0.1, 61, px);
  vec3 b = strewn(p, 0.16, 0.11, 62, px);
  vec3 d = strewn(p + 3.1, 0.1, 0.13, 63, px);
  // (Its grass under its blades and its blades, by how much of it they cover: STREWN_COVER, their mean the grass's.)
  vec3 c = mix(under, grass * ${GRASS_UNDER.toFixed(4)}, smoothstep(0.3, 0.55, grown + 0.35 * (same(p / 0.31, 39) - 0.5)));
  // (Where one becomes the other, leaf by leaf and blade by blade: never an outline.)
  for (int i = 0; i < 3; i++) {
    vec3 s = i == 0 ? a : i == 1 ? b : d;
    float chance = fract(s.y * 9.7);
    vec3 blade = grass * ${GRASS_BLADE.toFixed(4)} * (0.74 + 0.36 * s.y + 0.07 * s.z);
    vec3 litter = mix(u_floor * (0.72 + 0.75 * s.y), vec3(0.56, 0.38, 0.17), step(0.86, chance) * 0.7) * (0.92 + 0.12 * s.z);
    vec3 grit = mix(SOIL_ * (0.78 + 0.5 * s.y), u_rock * 0.9, step(0.8, chance));
    c = mix(c, chance < grown * 1.15 ? blade : wood > 0.3 * chance + 0.12 ? litter : grit, s.x * step(0.25, s.y));
  }
  // (Its bare soil, as the far land's open ground has it.)
  c = mix(c, earth, soil_ * (1.0 - under_));
  if (COVER_ROCK + COVER_SNOW + SNOW_NOW + lines.x + lines.y > 0.0) {
    vec3 stone = stone_;
    vec3 rock = stone * (0.9 + 0.2 * grain);
    for (int i = 0; i < 2; i++) {
      vec3 s = i == 0 ? a : d;
      rock = mix(rock, stone * (0.62 + 0.6 * s.y), s.x * step(0.3, s.y));
    }
    vec3 snow = u_snow * (1.0 + 0.06 * (grain - 0.5)) * (1.0 - 0.06 * b.x * step(0.6, b.y));
    // (In the far land's order: its cover's rock, its cover's snow, its snow lying now (less of it under the trees), its lines.)
    c = mix(c, rock, COVER_ROCK);
    c = mix(c, snow, COVER_SNOW);
    c = mix(c, snow * 0.97, SNOW_NOW * mix(1.0, 0.55, wood));
    c = mix(c, rock, lines.x);
    c = mix(c, snow, lines.y);
  }
  return c;
}
// Whoever walks, as the game lights the characters (lib/character/glPerson.ts): four even tones, creases, the sky's edge of light, glints.
vec3 person(vec3 n, vec3 eye, vec3 all, float open_) {
  vec3 own = mix(v_paint.rgb, v_color, tone(v_paint.w - 0.5, 0.002));
  float strong = clamp(dot(u_direct, vec3(1.0)) / max(dot(all, vec3(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  vec3 from = normalize(mix(vec3(0.0, 1.0, 0.0) + 0.25 * vec3(eye.x, 0.0, eye.z), u_sunTo * 1.6, strong));
  float dark = v_look.x;
  float facing = dot(n, from);
  float seen_ = facing - 0.7 * dark;
  float lit = (0.5 * tone(seen_ + 0.02, 0.002) + 0.5 * tone(seen_ - 0.3, 0.002)) * mix(1.0, open_, strong);
  float high = tone(seen_ - 0.8, 0.002) * lit;
  float deep = tone(dark - 0.62 - 0.2 * facing, 0.002);
  float gloss = v_look.y;
  float low = 0.76 - 0.14 * strong;
  vec3 dim = all * vec3(low, low + 0.015, low + 0.06);
  vec3 shade = dim * (abs(gloss - 0.15) < 0.05 ? vec3(1.14, 0.98, 0.9) : vec3(1.0));
  vec3 light = mix(shade * (1.0 - 0.3 * deep), all * (1.0 + 0.07 * high), lit * (1.0 - 0.45 * deep));
  float rim = 1.0 - dot(n, eye);
  light += (all - dim) * 0.55 * (1.0 - lit) * tone(rim - 0.62 - 0.35 * dark + min(0.0, n.y * 0.5 + 0.1), 0.002) * (1.0 - deep);
  float glint = tone(dot(n, normalize(from + eye)) - mix(0.93, 0.972, gloss), 0.002) * smoothstep(0.1, 0.9, gloss) * (1.0 - dark) * step(0.0, facing + 0.15) * mix(1.0, open_, strong);
  vec3 grey = mix(own, vec3(dot(own, vec3(0.3, 0.6, 0.1)) + 0.05), 0.5);
  vec3 glow = grey * u_glow[0] * (0.2 + 1.7 * tone(dot(n, u_glowFrom[0].xyz) - 0.5 * dark + u_glowFrom[0].w, 0.002)) + grey * u_glow[1] * (0.14 + 1.2 * tone(dot(n, u_glowFrom[1].xyz) - 0.5 * dark + u_glowFrom[1].w, 0.002));
  return own * light + (own * 0.9 + 0.12 + 0.5 * step(0.9, gloss)) * all * glint * 0.6 + glow;
}
${once ? FROM_G_GLSL : ''}
void main() {
${kind === KIND.person ? '  if (u_there < 1.0) {\n    ivec2 at_ = ivec2(gl_FragCoord.xy);\n    int mixed = at_.x ^ at_.y;\n    if ((float((mixed & 1) << 3 | (at_.y & 1) << 2 | (mixed & 2) | (at_.y & 2) >> 1) + 0.5) / 16.0 >= u_there) discard;\n  }\n' : ''}${once ? '  fromG();\n' : ''}${kind === KIND.card ? `${CARD_READ_GLSL}\n  v_thin = mix(0.33, pic_.g / pic_.a, v_grain);\n` : ''}  vec3 n = normalize(v_out);
  vec3 c = v_color${kind === KIND.card ? ` * mix(${CARD_TONE.toFixed(2)}, ${TONE_MOST.toFixed(2)} * pic_.r / pic_.a, v_grain)` : ''};
  float off = ${kind === KIND.far ? 'length(v_rel)' : 'length(u_eyeAt - v_at)'};
  float px = max(${once ? 'g_L' : 'length(fwidth(v_at.xz))'} * 0.7, 0.0005);
  // (The planet's point there, a step from the eye's: what its look is read by, look.ts.)
  vec3 q_ = ${kind === KIND.far ? 'v_q' : 'qAt(v_at.xz)'};
${kind === KIND.far ? '  ownClimate();\n' : ''}${kind === KIND.far ? finerGlsl(cover === 5, once) : ''}${kind === KIND.far ? '\n  // (Its covers after its slopes, by its big forms\' (mesh): the same seen from any distance, docs/land-up-close-plan/10 R1.)\n  coversHere(q_, v_at.y, mesh, px);\n' : ''}
  vec3 way = normalize(${kind === KIND.far ? 'v_rel' : 'v_at - u_eyeAt'});
  float facing = dot(n, u_sunTo);
  // Level ground has the light as it is; what is turned to a low sun more of it.
  float level = max(u_sunTo.y, 0.3);
  float lit = v_kind == 0 || v_kind == 6 ? min(1.7, max(0.0, facing) / level) : v_kind == 4 ? (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015)) * min(1.5, 0.75 / max(level, 0.45)) : (0.55 * tone(facing - 0.02, 0.012) + 0.45 * tone(facing - 0.42, 0.012)) * min(1.6, 0.85 / max(level, 0.4));
${kind === KIND.far ? `  // (One light at every distance, docs/land-up-close-plan/10-one-ground-at-every-distance.md R2: its big forms (mesh, terrain.ts BIG_FORMS) in the far
  // land's bands, what is finer (its slopes near, the relief a pixel sees far) softly over them, as steep as the bands are on the whole: nothing
  // switches as one nears it. Before, the ground within some 300 m had a light of its own, plain, crossfaded into the bands. Its shadows the
  // sun's maps' near and its own far, its sky dimmed under the trees near: ground_, as before.)
  float ground_ = 1.0 - smoothstep(u_nearGround.y, u_nearGround.y * 1.25, off);
  float big_ = dot(mesh, u_sunTo);
  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, big_) + 0.3 * tone(big_ - 0.18, 0.015) + 0.3 * tone(big_ - 0.5, 0.015) + ${SOFT.toFixed(2)} * (facing - big_)) * min(1.5, 0.75 / max(level, 0.45));` : ''}
  float sky = v_kind == 1 || v_kind == 5 ? 0.92 + 0.14 * n.y : 1.0;
${kind === KIND.ground || kind === KIND.far ? `  // (The ground: its fine colours near, the far land's beyond, their mean the same (R1). Each program only the land it draws: the old ring
  // mesh's ground (KIND.ground) or the terrain (KIND.far, its normal its big forms', mesh).)
  {
    vec3 nrm = ${kind === KIND.far ? 'mesh' : 'n'};
    basesAt(q_, nrm);
    float wood = 0.0;
    if (off < u_nearGround.y) c = nearGround(q_, v_at.xz, 1.0 - nrm.y, px, lines_, wood);
    if (off > u_nearGround.x) c = mix(c, farLand(q_, off), smoothstep(u_nearGround.x, u_nearGround.y, off));
    sky *= 1.0 - 0.28 * wood;
  }` : ''}
${kind === KIND.far && !once ? GROUND_LAY : ''}
${isGrass(kind) ? `  // (Lit as the ground it stands on, docs/land-up-close-plan/10 R2: the far land's bands by its ground's lie, the blade's own turn softly over them;
  // a little darker at its foot, lighter at its tip, on the whole as its ground.)
  float big_ = dot(normalize(v_ground), u_sunTo);
  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, big_) + 0.3 * tone(big_ - 0.18, 0.015) + 0.3 * tone(big_ - 0.5, 0.015) + ${(SOFT / 2).toFixed(2)} * (facing - big_)) * min(1.5, 0.75 / max(level, 0.45));
  sky = 0.9 + 0.2 * v_thin;` : ''}
  // What stands in the way of the light.
  float open_ = ${kind === KIND.far ? 'ground_ > 0.0 ? mix(1.0, openAt(v_at, n), ground_) : 1.0' : 'openAt(v_at, n)'};
  // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
  open_ *= ${kind === KIND.far ? 'landOpen(v_rel, n)' : 'v_shine.w'};
  vec3 light = u_ambient * sky + u_direct * lit * open_;
  // A leaf or a blade between the eye and the light lets it through.
  float through = max(dot(way, u_sunTo), 0.0);
  light += u_direct * open_ * v_thin * 0.75 * through * through * through * vec3(1.05, 1.1, 0.6);
  // (The sunlit ground lights what is turned to it.)
  // (The land's by its own colour there, the ground round it as its own: a snowfield's white, a meadow's green. Before, the gate's grass's
  // everywhere, and a peak's snow in the shade came out olive up close, docs/land-up-close-plan/10 R1.)
  light += u_direct * ${kind === KIND.far || isGrass(kind) ? 'c' : 'u_grass'} * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  vec3 own_ = c;
${kind === KIND.far ? '  if (u_albedo > 0.5) {\n    o = vec4(own_, 1.0);\n    return;\n  }' : ''}
  if (v_kind == 3) c = stone(v_at, u_eyeAt, c, n, open_, 1.0);
  else if (v_kind == 2) c = person(n, -way, u_ambient + u_direct, open_);
  else c *= light;
  // (The low sun's wash: the land's the same near and far, the ground's at one's feet as it was (before, the far land took all of it, R2).)
  c = mix(c, u_wash.rgb, u_wash.a * (v_kind == 0 || v_kind == 6 ? 0.45 : v_kind == 4 ? ${kind === KIND.far ? '0.45' : '1.0'} : v_kind == 5 ? 1.0 : 0.6));
${kind === KIND.person ? '' : `  // The gate's own light: the event horizon's waves thrown over it.
  if (u_gate > 0.5 && length(v_at) < ${GLOWS}.0) {
${kind === KIND.ground || kind === KIND.stone || kind === KIND.far ? '    vec3 v_blue;\n    vec3 v_orange;\n    gateOn(v_at, n, v_blue, v_orange);' : ''}
    c += spilled(min(own_, vec3(1.0)), v_blue * shimmer(v_at), v_orange);
  }`}
${kind === KIND.far ? `  // Elsewhere on the planet, and from high up: its own seas and climates (globeGlsl.ts), as the sky's shader has them beyond.
  // (By where it is, never by how high the eye is: docs/PLANET_TERRAIN_PLAN.md phase 4. Its sea, wherever it is.)
  // (The near land's country round where the chart is centred, the gate's near it: one walks in it wherever one is, docs/PLANET_TERRAIN_PLAN.md phase 6.)
  vec3 middle_ = u_origin[1];
  float home = 1.0 - smoothstep(${HOME[0].toFixed(1)}, ${HOME[1].toFixed(1)}, ${GLOBE.toFixed(1)} * angleOf(length(cross(normalize(v_way), middle_)), dot(normalize(v_way), middle_)));
  // (From high up, where a pixel is some hundreds of metres, the planet's own colours and light: no disc of the gate's country seen from space.)
  float planet = max(max(1.0 - home, 1.0 - step(u_land.x + 0.5, v_at.y)), smoothstep(300.0, 3000.0, px));
  if (${cover === 8 ? 'false' : 'planet > 0.0'}) {
    if (!mapRead) {
      d_ = normalize(v_way);
      m_ = mapAt(d_, w_);
    }
    float h = reliefAt(v_q, vec2(m_.w * u_land.y, ruggedAt(d_, m_)), px);
    // (Its coasts finer than the mesh.)
    h += overAt(d_, v_at.xz, m_, px);
    c = mix(c, litGround(d_, v_q, h, n, px, home, m_, w_, carried(u_sunAt, d_, vec3(0.0, 1.0, 0.0)), -way), planet);
  }` : ''}
  // The air between: it fades into the sky behind it; towards the sun, that air shines too.
${kind === KIND.far ? '  // (The mist of its valleys is the gate country\'s, not the sea\'s.)\n  vec4 v_air = airAt(v_at, way, off, home);\n  vec4 v_shine = vec4(shineAt(way, off), 1.0);' : ''}
${kind === KIND.far ? `  vec3 bare = landSeen(c);` : ''}
  c = mix(c, v_air.rgb, v_air.a);
  c = 1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - v_shine.rgb);
${kind === KIND.far ? `  if (${cover === 7 ? 'false' : 'u_globe.x > 0.0'}) {
    vec3 through;
    vec3 shines;
    vec3 to = u_frame * way;
    // (From where the way comes into the air, from above it: from orbit, all of its steps in the air.)
    float into = max(0.0, meets(u_frame[1], to, u_airs.z).x);
    airAlong(u_frame[1] * (1.0 + u_globe.y), to, min(into, off / R_), off / R_, 8, through, shines);
    c = mix(c, throughAir(bare, through, shines), u_globe.x);
  }` : ''}
${kind === KIND.far ? '  if (u_tintLevels > 0.0 && v_depth >= 0.0) c = mix(c, clamp(abs(fract(v_depth / 6.0 + vec3(0.0, 2.0, 1.0) / 3.0) * 6.0 - 3.0) - 1.0, 0.0, 1.0), 0.5);' : ''}
${kind === KIND.far && !once ? GRID_GLSL : ''}
  o = vec4(c, ${kind === KIND.card ? 'faded(pic_.a)' : kind === KIND.grass ? 'faded(1.0)' : '1.0'});
}`;
/** So high over the ground (m) nothing on it is drawn any more: it has shrunk into it by then. */
const BARE = 3000;
const smoothly = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/**
 * GLSL, the far land's (the terrain's): the slopes finer than its mesh added to its normal, per pixel, as steep as they are (TERRAIN_RULES section 9,
 * the owner's decision 3): those a pixel sees less those the mesh has, its heights faded as the height maker fades them (terrainGlsl.ts GEOMETRY).
 * Where the mesh is finer than some 70 m, none. Before phase 4 they were all of the slopes from 500 m up and none under it, the mesh's own aside.
 * The map read here is kept for what follows (mapRead, d_, m_, w_).
 */
/**
 * The relief finer than its mesh, pixel by pixel (Graphics, detail.ts `relief`), after its mesh's own slopes. `was`: as it was before 2026-12-11
 * (LAND_TRIALS 5, to time against): its six reads in full wherever its mesh was coarser than a pixel or 70 m, faded in or not.
 */
const finerGlsl = (was = false, once = false) => `  // (What the land is, rock or soil by how steep: by its mesh's slopes, as it was; the finer ones light it only.)
  vec3 mesh = n;
${once ? '  // (Its slopes\' normal, G\'s.)\n  n = g_n;' : SLOPES_NORMAL_GLSL}
  bool mapRead = false;
  vec3 d_ = vec3(0.0, 1.0, 0.0);
  vec4 m_ = vec4(0.0);
  vec4 w_ = vec4(0.0);
  {
    // (How finely its slopes are kept here, m: its mesh's spacing by its depth, less as far as it has turned into its parent, and half that, its
    // slopes at twice its resolution; the old ring mesh: as fine as can be near the ground, all of its slopes added from high up, as it had them.)
    float spacing = v_depth >= 0.0 ? ${((2 * GLOBE) / 3 / 32).toFixed(1)} / exp2(v_depth) * (v_slots.x >= 0 ? 0.5 : 1.0) : 1e7 * u_globe.x;
    float e = max(${BIG_FORMS.toFixed(1)}, px);
${was ? `    float fade = smoothstep(e, 2.0 * e, spacing);
    if (spacing > e && u_finer > 0.5) {` : `    // (Faded in as its mesh is coarser than e, from a twentieth: under it, too faint to be seen, its reads not made at all. From 10 km up the
    // nearest pieces' slopes are 77 m apart, faded in at a thirtieth: their six reads had been half the land's time there, 2026-12-11.)
    float fade = max(0.0, smoothstep(e, 2.0 * e, spacing) - 0.05) / 0.95;
    if (fade > 0.0 && u_finer > 0.5) {`}
      mapRead = true;
      d_ = normalize(v_way);
      m_ = mapAt(d_, w_);
      vec2 up = vec2(m_.w * u_land.y, ruggedAt(d_, m_));
      // (Along the chart's x and z there.)
      vec3 ex = carried(u_origin[0], u_origin[1], d_) * e;
      vec3 ez = carried(u_origin[2], u_origin[1], d_) * e;
      float g = ${GEOMETRY.toFixed(2)} * spacing;
${was ? `      float h = reliefAt(v_q, up, px);
      vec2 seen = vec2(h - reliefAt(v_q + ex, up, px), h - reliefAt(v_q + ez, up, px)) / e;
      float k = reliefOf(v_q, up, g, g);
      vec2 held = vec2(k - reliefOf(v_q + ex, up, g, g), k - reliefOf(v_q + ez, up, g, g)) / e;` : `      // (As the pixel sees it and as its mesh has it, each point's lattices read once for both: relief.ts reliefOf2. Its three points in a loop the
      // compiler can't unroll (u_zero, relief.ts): its body compiled once. Copied out three times, with reliefOf twice in each, Windows' compiler
      // took minutes over the land's shader, the screen black meanwhile in Floorp, 2026-12-11.)
      vec2 hs[3];
      for (int i = 0; i < 3 + u_zero; i++) hs[i] = reliefOf2(v_q + (i == 1 ? ex : i == 2 ? ez : vec3(0.0)), up, px, 3.0 * px, g, g);
      vec2 h0 = hs[0];
      vec2 hx = hs[1];
      vec2 hz = hs[2];
      vec2 seen = vec2(h0.x - hx.x, h0.x - hz.x) / e;
      vec2 held = vec2(h0.y - hx.y, h0.y - hz.y) / e;`}
      // (Kept as smooth as its land on a valley's floor: relief.ts floored, docs/LAND_UP_CLOSE_PLAN.md phase 2.)
      n = normalize(n + vec3(seen.x - held.x, 0.0, seen.y - held.y) * fade * (1.0 - ${(1 - SHAPE.keep).toFixed(3)} * v_shape.x));
    }
  }`;
// (The debug view's grid: each piece's lines, a pixel wide, its edges darker.)
const GRID_GLSL = `  if (u_gridShown > 0.0 && v_slots.x >= 0) {
    vec2 g_ = abs(fract(v_abk.xy + 0.5) - 0.5) / max(fwidth(v_abk.xy), vec2(1e-6));
    vec2 e_ = min(v_abk.xy, ${GRID.toFixed(1)} - v_abk.xy) / max(fwidth(v_abk.xy), vec2(1e-6));
    c = mix(c, vec3(0.02), 0.45 * (1.0 - clamp(min(g_.x, g_.y), 0.0, 1.0)));
    c = mix(c, vec3(0.9, 0.2, 0.1), 1.0 - clamp(min(e_.x, e_.y) - 0.5, 0.0, 1.0));
  }`;
const FS_DEPTH = `#version 300 es
precision lowp float;
void main() {}`;


/** A far tree: two cones, no more. */
function farTree(sides: number): Float32Array {
  const out: number[] = [];
  for (const [y0, y1, r] of [[0.08, 0.72, 0.22], [0.42, 1, 0.15]] as const)
    for (let i = 0; i < sides; i++) {
      const [a, b] = [(i / sides) * 2 * Math.PI, ((i + 1) / sides) * 2 * Math.PI];
      const n = [Math.cos((a + b) / 2) * 0.94, 0.34, Math.sin((a + b) / 2) * 0.94];
      for (const p of [[Math.cos(a) * r, y0, Math.sin(a) * r], [Math.cos(b) * r, y0, Math.sin(b) * r], [0, y1, 0]]) out.push(...p, ...n, 0, 0, 0);
    }
  return new Float32Array(out);
}

/** Drawn in full this near, m (to a piece's middle). */
const NEAR = 80;
/** All that shines of the gate, the DHD and the kawoosh at its longest are this near the gate's middle, m. */
const SHINES = 16;
/** Small things are gone this far off, m. */
const SMALL = 50;

type Shadow = { tex: WebGLTexture; fbo: WebGLFramebuffer };
type Solid = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };
type Things = Solid & { places: WebGLBuffer; many: number };
type Many = Partial<Record<Kind, Things>>;

const DHD_COLORS: Record<number, V3> = { [DHD.key]: [0.27, 0.25, 0.225], [DHD.bevel]: [0.4, 0.36, 0.32], [DHD.dome]: [0.36, 0.07, 0.05], [DHD.rim]: [0.3, 0.28, 0.26] };
/** Our gate and the DHD where they stand: place, way out, colour. */
function built(): { mesh: Float32Array; gate: number } {
  const out: number[] = [];
  const { palette } = textureNow();
  const middle = CENTRE;
  const lay = (mesh: Mesh, turn: number, flip: 1 | -1) => {
    const [c, s] = [Math.cos(turn), Math.sin(turn)];
    for (const t of mesh.triangles) {
      const v = mesh.corners.subarray(t * CORNER, t * CORNER + CORNER);
      if (v[7]! % 10 >= PART.blade) continue;
      const stone = 3 * (v[6]! + (flip < 0 && v[6]! < STONE_NAMES.length ? STONE_NAMES.length : 0));
      out.push((v[0]! * c + v[1]! * s) * RADIUS, (v[1]! * c - v[0]! * s) * RADIUS + middle, v[2]! * RADIUS * flip);
      out.push(v[3]! * c + v[4]! * s, v[4]! * c - v[3]! * s, v[5]! * flip, palette[stone]!, palette[stone + 1]!, palette[stone + 2]!);
    }
  };
  const { sector, ring } = gateMeshes();
  const [side, back] = [sideMesh(), backMesh()];
  for (let i = 0; i < CHEVRONS; i++) {
    const turn = (i * 2 * Math.PI) / CHEVRONS;
    lay(sector, turn, 1);
    lay(side, turn, 1);
    lay(back, turn, -1);
  }
  lay(ring, 0, 1);
  const gate = out.length / 9;
  const dhd = dhdMesh(KEYS);
  const foot = toWorld(DHD_AT, [0, 0, 0]);
  for (const t of dhd.triangles.subarray(0, dhd.solid)) {
    const v = dhd.corners.subarray(t * DHD_CORNER, t * DHD_CORNER + DHD_CORNER);
    const way = toWorld(DHD_AT, [v[3]!, v[4]!, v[5]!]);
    out.push(...toWorld(DHD_AT, [v[0]!, v[1]!, v[2]!]), way[0] - foot[0], way[1] - foot[1], way[2] - foot[2], ...(DHD_COLORS[Math.round(v[6]!)] ?? [0.2, 0.185, 0.17]).map((c) => c * 1.08));
  }
  return { mesh: new Float32Array(out), gate };
}

/** Two matrices as one, by columns: `b` first. */
const times = (a: readonly number[], b: readonly number[]) => Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((t, k) => t + a[k * 4 + (i % 4)]! * b[(i >> 2) * 4 + k]!, 0));

/** Corners told once, however many faces share them. */
function shared(mesh: Float32Array): { corners: Float32Array; triangles: Uint16Array } {
  const seen = new Map<string, number>();
  const corners: number[] = [];
  const triangles = new Uint16Array(mesh.length / 9);
  for (let i = 0; i < triangles.length; i++) {
    const v = mesh.subarray(i * 9, i * 9 + 9);
    const key = v.join();
    let at = seen.get(key);
    if (at === undefined) {
      seen.set(key, (at = corners.length / 9));
      corners.push(...v);
    }
    triangles[i] = at;
  }
  return { corners: new Float32Array(corners), triangles };
}

type Ball = { x: number; y: number; z: number; r: number };
/** A piece of land, and the ball that holds its ground and its trees. */
type Held = Ball & { key: string; piece: Piece; ground: Solid | null };
/** When the eye is close to things, the depth is in two halves: what is within this, m, and what is beyond that. */
const HALVES = [42, 40] as const;
/** Where the middle third of the depth ends and the last begins, m (the terrain's: 3 km to the horizon). */
const MIDDLE = 3000;
const SMALLS: readonly Kind[] = KINDS.filter((k) => !TALL.includes(k) && k !== 'log' && k !== 'stump');
const CASTS: readonly Kind[] = KINDS.filter((k) => !SMALLS.includes(k) || k === 'fern');
/** Where the gate and the DHD are. */
const STONES: Ball = { x: -1, y: 3, z: 1.5, r: 9.5 };

/** How much colder than its summer the chart's origin is now, °C (its half swing, its hemisphere's season: cover.ts season), for the grass's blades. */
function seasonDrop(): number {
  const c = Math.cos(2 * Math.PI * (season.phase - 0.25 - SEASON_LAG));
  const lat = points.north(0, 0)[1];
  const t = Math.min(1, Math.max(0, (lat + 0.05) / 0.1));
  const north = t * t * (3 - 2 * t);
  return here.half * (1 - (north * c - (1 - north) * c));
}
export class TrialRenderer {
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private main: Record<Exclude<Drawn, 'ground'>, Made>;
  /** The near land's own ground's (?terrain=old's): with the planet terrain, it draws the ground at one's feet (docs/PLANET_TERRAIN_PLAN.md phase 5). */
  private ground: Made | null = null;
  private depth: Record<'thing' | 'stone' | 'person' | 'grass', Made>;
  /** The terrain's depth alone: what of it stands before the gate's lights. */
  private terrainDepth: Made | null = null;
  private built: Solid;
  /** How many of its corners are the gate's. */
  private ofGate: number;
  /** What it may stand on. */
  private stands: Partial<Record<Footing, Solid>> = {};
  private backdrop: Made;
  private pieces = new Map<string, Held>();
  /** The same, the nearest first. */
  private sorted: Held[] = [];
  /** What stands near, in full; further off, roughly; what the near and the far shadows are made of. */
  private things: Many = {};
  private rough: Many = {};
  /** The same for the depth's second half: handed over anew each beat, one for the two would be. */
  private things2: Many = {};
  private rough2: Many = {};
  private casts: Many = {};
  private casts2: Many = {};
  /** Which pieces' things those hold now. */
  private holds = new Map<Many, string>();
  /** The pieces each has things of, in their order, and where each piece's end. */
  private ends = new Map<Many, { from: readonly Held[]; ends: Partial<Record<Kind, number[]>> }>();
  private scratch = new Float32Array(1 << 16);
  private turf: Turf;
  /** What works out every tuft of the grass (turf.ts TUFT_VS), its blades and cards drawn after by `main.grass` and `main.card`; the cards' depth alone; what the tufts are worked out from. */
  private tufts: Made;
  private cardDepth: Made;
  private tuftsFrom = new Float32Array(2 * N_COVERS * TONES_EACH * 3 + 5);
  /** The near shadows and the far ones, kept until something of them changes; whoever walks. */
  private shadow: Shadow & { key: readonly number[]; see: number[] };
  private shadow2: Shadow & { key: readonly number[]; see: number[] };
  private shadow3: Shadow & { see: number[] };
  /** Goes up as the land held changes. */
  private changes = 0;
  private begun = false;
  private footing: Footing = 'buried';
  /** Its DHD is there. */
  private dialled = true;
  /** All the near land there should be is made. */
  private whole = false;
  /** And all that may cast a near shadow (put down somewhere else, it takes a few beats). */
  private close = false;
  private sky: Sky360;
  /** The ground's textures (groundPaint.ts), painted once their program is ready; none on the old ring mesh's land. */
  private painted: GroundPaint | null = null;
  private gate: GateWorld;
  /** The pieces the eye saw last. */
  private shown: readonly Held[] = [];
  /** The far land: being made, as it is drawn, where round, how far; the map's levels it was made from (lod.ts `version`), whether they have changed since. */
  private far: { land: FarLand | null; solid: Solid; at: { x: number; z: number } | null; span: Span; version: number; stale: boolean };
  private tiles = new Map<string, Ball & { places: WebGLBuffer; count: number; trees: Float32Array }>();
  /** The forest's trees (forest.ts): once they are grown, they stand for the firs and the leafy trees. */
  private forest: Forest;
  private farTrees: readonly Solid[];

  /** The planet terrain (glTerrain.ts; none: the old ring mesh, far.ts, ?terrain=old); the holes it leaves shown in magenta, no sky (?holes). */
  private readonly terrain: Terrain | null;
  private readonly holes: boolean;
  /** How far the far pass reaches, m: to the horizon with the terrain. */
  private farOut = 70_000;

  /** Each program asked for, filled in once it is ready (`lazy`); none left: all drawn. A program that will never be: why, said once. */
  private pending: (() => boolean)[] = [];
  broken: string | null = null;
  /** It has drawn a frame: its programs were all ready (till then the page says it is preparing the view). */
  firstDrawn = false;
  /** How much of what is waited for is ready, by the size of each program's sources (the bigger compile far longer): the page's loading bar. */
  private load = { total: 0, done: 0 };
  get loading(): number {
    return this.load.total ? this.load.done / this.load.total : 1;
  }
  private lazy(vertex: string, fragment: string, feedback: readonly string[] | null = null): Made {
    const ref = requestProgram(this.gl, vertex, fragment, undefined, feedback);
    const made: Made = { p: null as unknown as WebGLProgram, u: {} };
    const weight = vertex.length + fragment.length;
    this.load.total += weight;
    this.pending.push(() => {
      const p = ref.get();
      if (!p) {
        if (ref.failed) this.broken ??= 'camera trial: a shader program did not compile (the console says why).';
        return false;
      }
      this.load.done += weight;
      made.p = p.program;
      for (const [name, at] of Object.entries(p.u)) if (at) made.u[name] = at;
      return true;
    });
    return made;
  }
  /**
   * The same for a program that may fail: its step left out then (said once in the console), the rest drawn (glLandOnce.ts). Where the browser
   * compiles aside (Chrome, Edge), not waited for: drawn as before till it is ready; in Firefox with the first wave (the owner's choice, 2026-12-11).
   */
  private aside: (() => boolean)[] = [];
  private optional(vertex: string, fragment: string): Made & { failed?: boolean } {
    const ref = requestProgram(this.gl, vertex, fragment);
    const made: Made & { failed?: boolean } = { p: null as unknown as WebGLProgram, u: {} };
    const aside = !!this.gl.getExtension('KHR_parallel_shader_compile');
    const weight = aside ? 0 : vertex.length + fragment.length;
    this.load.total += weight;
    (aside ? this.aside : this.pending).push(() => {
      const p = ref.get();
      if (!p) {
        if (ref.failed) {
          made.failed = true;
          this.load.done += weight;
        }
        return ref.failed;
      }
      this.load.done += weight;
      made.p = p.program;
      for (const [name, at] of Object.entries(p.u)) if (at) made.u[name] = at;
      return true;
    });
    return made;
  }
  /** Whether every program is ready, none compiling in a wave (Firefox: drawing then would wait for them). */
  private settled(): boolean {
    if (this.aside.length) this.aside = this.aside.filter((done) => !done());
    if (this.pending.length) this.pending = this.pending.filter((done) => !done());
    return !this.pending.length && !compiling(this.gl);
  }

  /** Its covers' tones now (cover.ts tonesNow). */
  private readonly tones = new Float32Array(2 * N_COVERS * TONES_EACH * 3);
  /** The card's own time a frame, when asked (`?timing`: cardTimer.ts). */
  readonly timer: CardTimer | null;
  /** The far land's other programs tried (`?landtrials`: LAND_TRIALS 1 to 9; none unless asked), and which one draws (0: its own). */
  private readonly trials: Made[] = [];
  landTrial = 0;
  /**
   * The land coloured once a pixel from high up (glLandOnce.ts; detail.ts `once`, `edges`): its programs, asked for with the rest (in Firefox in the
   * first wave: a longer first load, never a pause in flight, the owner's choice, 2026-12-11), its buffers, and how it is drawn this beat.
   */
  private readonly onceMade: Record<'copy' | 'pack' | 'classify' | 'colour' | 'smooth', Made & { failed?: boolean }> | null = null;
  private readonly onceBuf: OnceBuffers | null = null;
  private onceNow: OnceWay = { once: 0, smooth: false };
  /** How it is drawn now, which of its programs are ready or failed, its buffers' memory (the bench's scripts: landShot.once). */
  /** Every program's sources, for the checks of how long each takes to compile. */
  sources() {
    return sourcesOf(this.gl);
  }
  onceProbe(x: number, y: number) {
    return this.onceBuf?.probe(x, y) ?? null;
  }
  get onceState() {
    const made = this.onceMade;
    return { now: this.onceNow, programs: made && Object.fromEntries(Object.entries(made).map(([k, m]) => [k, m.failed ? 'failed' : m.p ? 'ready' : 'waiting'])), failed: this.onceBuf?.failed, bytes: this.onceBuf?.bytes ?? 0, pending: this.pending.length };
  }

  /** The land's own colour alone, unlit and without its air (?show=albedo, scripts/bench/landApproach.mjs: docs/land-up-close-plan/10 phase 1). */
  private readonly albedo: boolean;
  constructor(canvas: HTMLCanvasElement, { terrain = true, holes = false, timing = false, landTrials = false, smooth = true, albedo = false }: { terrain?: boolean; holes?: boolean; timing?: boolean; landTrials?: boolean; smooth?: boolean; albedo?: boolean } = {}) {
    this.canvas = canvas;
    this.albedo = albedo;
    // (smooth: its edges smoothed by the card, four samples a pixel; off with ?noaa, to time what that costs: scripts/bench/landProfile.mjs.)
    const gl = canvas.getContext('webgl2', { antialias: smooth, alpha: false, powerPreference: 'high-performance' });
    if (!gl) throw new Error('This browser has no WebGL2.');
    this.gl = gl;
    this.timer = timing ? new CardTimer(gl) : null;
    const sources: Record<Exclude<Drawn, 'ground'>, readonly [string, string]> = {
      thing: [vs(KIND.thing), fs(KIND.thing)],
      person: [person(), fs(KIND.person)],
      stone: [vs(KIND.stone), fs(KIND.stone)],
      far: [terrain ? TERRAIN_VS(HEAD, true) : farVs, fs(KIND.far)],
      farTree: [vs(KIND.farTree), FS_FAR_TREE],
      grass: [`${HEAD}${bladeVs(`${ROUND_GLSL}${CORNER_GLSL}${GATE_CORNER_GLSL}`)}`, fs(KIND.grass)],
      card: [`${HEAD}${cardVs(`${ROUND_GLSL}${CORNER_GLSL}${GATE_CORNER_GLSL}`)}`, fs(KIND.card)],
    };
    // (All asked for without waiting: lib/glProgram.ts, the browser compiling them aside, or Firefox in waves; nothing drawn till they are ready.)
    this.main = Object.fromEntries(Object.entries(sources).map(([k, [v, f]]) => [k, this.lazy(v, f)])) as typeof this.main;
    this.depth = Object.fromEntries(Object.entries({ thing: vs(KIND.thing, true), stone: vs(KIND.stone, true), person: person(true), grass: `${HEAD}${bladeVs(null)}` }).map(([k, v]) => [k, this.lazy(v, FS_DEPTH)])) as typeof this.depth;
    this.cardDepth = this.lazy(`${HEAD}${cardVs(null)}`, CARD_DEPTH_FS);
    if (terrain) this.terrainDepth = this.lazy(TERRAIN_VS(HEAD), FS_DEPTH);
    if (terrain && landTrials) for (const trial of [1, 2, 3, 4, 5, 6, 7, 8, 9]) this.trials.push(this.lazy(TERRAIN_VS(HEAD, true, trial === 1 || trial === 2), trial === 4 ? FS_PLAIN : fs(KIND.far, trial)));
    else this.ground = this.lazy(vs(KIND.ground), fs(KIND.ground));
    const { mesh, gate } = built();
    this.built = this.solid(mesh, 9);
    this.ofGate = gate;
    this.backdrop = this.lazy(...STAND_GLSL);
    for (const kind of KINDS) this.things[kind] = this.instanced(thingMesh(kind));
    for (const kind of KINDS) this.things2[kind] = this.again(this.things[kind]!);
    for (const kind of CASTS) this.casts[kind] = this.again(this.things[kind]!);
    for (const kind of TALL) {
      this.rough[kind] = this.instanced(farMesh(kind));
      this.rough2[kind] = this.again(this.rough[kind]!);
      this.casts2[kind] = this.again(this.rough[kind]!);
    }
    this.turf = new Turf(gl);
    this.tufts = this.lazy(`${HEAD}${TUFT_VS}`, `${HEAD}void main() {}`, TUFT_FEEDBACK);
    this.farTrees = [6, 4].map((sides) => this.solid(farTree(sides), 9));
    this.far = { land: null, solid: this.solid(new Float32Array(6), 6, farTriangles()), at: null, span: [FROM, TO], version: 0, stale: false };
    gl.bindVertexArray(this.far.solid.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.far.solid.buffers[0]!);
    for (const [at, n, from] of [[0, 3, 0], [1, 3, 3], [2, 2, 6]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, n, gl.FLOAT, false, FAR_CORNER * 4, from * 4);
    }
    gl.bindVertexArray(null);
    this.shadow = { ...this.shadowMap(SHADOWS), key: [], see: [] };
    this.shadow2 = { ...this.shadowMap(FAR_SHADOWS), key: [], see: [] };
    this.shadow3 = { ...this.shadowMap(OWN_SHADOWS), see: [] };
    // (Made in both ways of drawing the land: its sampler then always has its own kind of texture, used or not.)
    this.landMap = { ...this.shadowMap(LAND_SHADOWS), key: [], chart: [], at: 0, shines: false, whole: false };
    this.landDepths = gl.createSampler()!;
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_COMPARE_MODE, gl.NONE]] as const) gl.samplerParameteri(this.landDepths, k, v);
    this.sky = new Sky360(gl, (_, v, f) => this.lazy(v, f));
    this.sky.flatLand = !terrain;
    if (terrain) this.painted = new GroundPaint(gl);
    this.gate = new GateWorld(gl, ([v, f]) => this.lazy(v, f));
    this.terrain = terrain ? new Terrain(gl, (v, f) => this.lazy(v, f)) : null;
    this.holes = holes;
    this.forest = new Forest(gl, (v, f) => this.lazy(v, f));
    if (terrain) {
      this.onceMade = {
        copy: this.optional(TERRAIN_VS(HEAD), FS_COPY),
        pack: this.optional(TERRAIN_VS(HEAD, true), FS_PACK),
        classify: this.optional(FULL_VS, FS_CLASSIFY),
        colour: this.optional(FULL_VS, fs(KIND.far, 0, true)),
        smooth: this.optional(FULL_VS, FS_SMOOTH),
      };
      this.onceBuf = new OnceBuffers(gl);
    }
  }

  /** The kinds the trial draws itself: the trees' too until the forest stands. */
  private own(kinds: readonly Kind[]): readonly Kind[] {
    return this.forest.ready ? kinds.filter((k) => !TREE_KINDS.includes(k)) : kinds;
  }

  private shadowMap(size: number): Shadow {
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, size, size);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, tex, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return { tex, fbo };
  }

  private corners(size: 6 | 9) {
    const gl = this.gl;
    for (let i = 0; i < size / 3; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 3, gl.FLOAT, false, size * 4, i * 12);
    }
  }
  private places() {
    const gl = this.gl;
    for (const [at, n, from] of [[3, 4, 0], [4, 2, 4]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, n, gl.FLOAT, false, THING * 4, from * 4);
      gl.vertexAttribDivisor(at, 1);
    }
  }
  private solid(data: Float32Array, size: 6 | 9, triangles?: Uint16Array | Uint32Array): Solid {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    const buffers = [gl.createBuffer()!];
    gl.bindBuffer(gl.ARRAY_BUFFER, buffers[0]!);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    this.corners(size);
    if (triangles) {
      buffers.push(gl.createBuffer()!);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffers[1]!);
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    }
    gl.bindVertexArray(null);
    return { vao, buffers, count: triangles?.length ?? data.length / size };
  }
  /** A mesh drawn in many places at once. */
  private instanced(mesh: Float32Array): Things {
    const { corners, triangles } = shared(mesh);
    return this.placed(this.solid(corners, 9, triangles));
  }
  /** The same mesh, in places of its own. */
  private again({ buffers, count }: Things): Things {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffers[0]!);
    this.corners(9);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffers[1]!);
    return this.placed({ vao, buffers, count });
  }
  private placed(s: Solid): Things {
    const gl = this.gl;
    const places = gl.createBuffer()!;
    gl.bindVertexArray(s.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, places);
    this.places();
    gl.bindVertexArray(null);
    return { ...s, places, many: 0 };
  }

  /** The far land made again round whoever walks once they have gone far enough, a few rings a beat; its trees, a tile a beat. */
  private prepareFar(who: { x: number; z: number }, high: number, bare: boolean) {
    const gl = this.gl;
    const f = this.far;
    const gone = f.at ? Math.hypot(f.at.x - who.x, f.at.z - who.z) : Infinity;
    // (From high up it is coarser in its middle: one goes farther before it is made again. Flying fast, never all of it in one beat, but when none of it is under the eye.)
    const span = spanFor(high, f.span, bare);
    // (Made again too once the map's levels it was made from have changed: a tile come in whole, or gone.)
    const version = planetMade()?.lod.version ?? 0;
    if (version !== f.version) [f.version, f.stale] = [version, true];
    if (!this.terrain && !f.land && (gone > Math.max(45, 0.15 * high) || span !== f.span || f.stale)) {
      f.land = new FarLand(who.x, who.z, span, this.reaches);
      f.stale = false;
    }
    if (f.land?.step(!f.at || gone > Math.max(6000, f.span[1] * 0.4) ? 999 : gone > 150 || high > 1000 ? 14 : 4)) {
      gl.bindBuffer(gl.ARRAY_BUFFER, f.solid.buffers[0]!);
      gl.bufferData(gl.ARRAY_BUFFER, f.land.corners, gl.DYNAMIC_DRAW);
      f.at = { x: f.land.x0, z: f.land.z0 };
      f.span = f.land.span;
      f.land = null;
    }
    if (bare) return;
    // (The planet terrain's keyed by the planet, cubes of its lattice: cells.ts; the old ring mesh's by the gate's chart.)
    const wanted: { key: string; at: { x: number; z: number }; make: () => Float32Array }[] = this.terrain
      ? cubesRound(points.at(who.x, who.z), points.radius, TILE, TREES_TO).map((c) => ({ key: cubeKey(c), at: points.chart(middleOf(c, TILE, points.radius)), make: () => treesIn(c) }))
      : tilesRound(who.x, who.z).map(([tx, tz]) => ({ key: `${tx},${tz}`, at: { x: (tx + 0.5) * TILE, z: (tz + 0.5) * TILE }, make: () => treesOf(tx, tz) }));
    // (Each tile once the map's levels there are all there: what is made of them then never changes.)
    const missing = wanted.filter((w) => !this.tiles.has(w.key) && landReady(w.at.x, w.at.z));
    if (missing.length === 0) return;
    for (const w of this.tiles.size ? missing.slice(0, gone > 150 ? 5 : 1) : missing) {
      const trees = w.make();
      const places = gl.createBuffer()!;
      gl.bindBuffer(gl.ARRAY_BUFFER, places);
      gl.bufferData(gl.ARRAY_BUFFER, trees, gl.STATIC_DRAW);
      this.tiles.set(w.key, { ...ballOf(trees, THING, w.at.x, w.at.z, this.terrain ? TILE * 1.8 : TILE), places, count: trees.length / THING, trees });
      this.forest.hold(`tile ${w.key}`, farPlantedOf(trees));
    }
    if (this.tiles.size > wanted.length + 40) {
      const keep = new Set(wanted.map((w) => w.key));
      for (const [key, tile] of this.tiles) {
        if (keep.has(key)) continue;
        gl.deleteBuffer(tile.places);
        this.tiles.delete(key);
        this.forest.letGo((k) => k !== `tile ${key}`);
      }
    }
  }

  /** The land round whoever walks made ahead of them, a piece or two a beat, the nearest first; what is far behind let go. */
  private prepare(v: TrialView) {
    const gl = this.gl;
    // (The planet terrain's keyed by the planet, cubes of its lattice: cells.ts; the old ring mesh's by the gate's chart.)
    const wanted: { key: string; at: { x: number; z: number }; make: () => Piece }[] = this.terrain
      ? cubesRound(points.at(v.round.x, v.round.z), points.radius, PIECE, this.detail.near).map((c) => ({ key: cubeKey(c), at: points.chart(middleOf(c, PIECE, points.radius)), make: () => pieceIn(c) }))
      : heldTo(v.round, this.detail.near).map(([px, pz]) => ({ key: `${px},${pz}`, at: { x: (px + 0.5) * PIECE, z: (pz + 0.5) * PIECE }, make: () => pieceAt(px, pz) }));
    const until = performance.now() + 2;
    let made = 0;
    this.whole = true;
    for (const w of wanted) {
      const key = w.key;
      if (this.pieces.has(key)) continue;
      // (Each piece once the map's levels there are all there.)
      if (!landReady(w.at.x, w.at.z)) {
        this.whole = false;
        continue;
      }
      if (this.begun && made > 0 && performance.now() > until) {
        this.whole = false;
        break;
      }
      made++;
      const piece = w.make();
      // (With the planet terrain, no ground of its own: the terrain draws it. Its ball from its heights; its cube's part of the land up to some 70 m
      // across.)
      if (this.terrain) this.pieces.set(key, { ...ballOf(piece.heights, 1, piece.x + PIECE / 2, piece.z + PIECE / 2, PIECE * 1.8), key, piece, ground: null });
      else {
        const { corners, triangles } = groundOfPiece(piece);
        this.pieces.set(key, { ...ballOf(corners, 6, piece.x + PIECE / 2, piece.z + PIECE / 2, PIECE), key, piece, ground: this.solid(corners, 6, triangles) });
      }
      this.forest.hold(key, plantedOf(piece.things));
    }
    this.begun = true;
    this.close = wanted.slice(0, this.terrain ? 120 : 60).every((w) => this.pieces.has(w.key));
    if (this.pieces.size > wanted.length + 60) {
      const keep = new Set(wanted.map((w) => w.key));
      for (const [key, { ground }] of this.pieces) {
        if (keep.has(key)) continue;
        if (ground) {
          gl.deleteVertexArray(ground.vao);
          ground.buffers.forEach((b) => gl.deleteBuffer(b));
        }
        this.pieces.delete(key);
        made++;
      }
      this.forest.letGo((k) => k.startsWith('tile') || this.pieces.has(k));
    }
    if (made) this.changes++;
    const off = (p: Held) => Math.hypot(p.x - v.eye.x, p.z - v.eye.z);
    this.sorted = [...this.pieces.values()].map((p) => [off(p), p] as const).sort((a, b) => a[0] - b[0]).map(([, p]) => p);
  }

  /** What these pieces hold of these kinds, handed to the card: only when they aren't the ones it has. */
  private fill(into: Many, kinds: readonly Kind[], from: readonly Held[]) {
    const key = from.map((p) => `${p.piece.x},${p.piece.z}`).join(' ');
    if (this.holds.get(into) === key) return;
    this.holds.set(into, key);
    const ends: Partial<Record<Kind, number[]>> = {};
    this.ends.set(into, { from, ends });
    const gl = this.gl;
    for (const kind of kinds) {
      const t = into[kind]!;
      const long = from.reduce((n, p) => n + p.piece.things[kind].length, 0);
      t.many = long / THING;
      let end = 0;
      ends[kind] = from.map((p) => (end += p.piece.things[kind].length / THING));
      if (long === 0) continue;
      if (long > this.scratch.length) this.scratch = new Float32Array(long * 2);
      let at = 0;
      for (const { piece } of from) {
        this.scratch.set(piece.things[kind], at);
        at += piece.things[kind].length;
      }
      gl.bindBuffer(gl.ARRAY_BUFFER, t.places);
      gl.bufferData(gl.ARRAY_BUFFER, this.scratch, gl.DYNAMIC_DRAW, 0, long);
    }
  }

  /** The trunks and rocks near a place, to bump into: where, how wide. */
  near(x: number, z: number): { x: number; z: number; r: number }[] {
    const out: { x: number; z: number; r: number }[] = [];
    const ready = this.forest.ready;
    for (const { key, piece } of this.pieces.values()) {
      if (Math.abs(piece.x + PIECE / 2 - x) > PIECE / 2 + 3 || Math.abs(piece.z + PIECE / 2 - z) > PIECE / 2 + 3) continue;
      for (const kind of ['fir', 'fir2', 'tree', 'tree2', 'rock', 'rock2', 'stump'] as const) {
        // (The forest's trees, those it kept, by their own trunks.)
        if (ready && TREE_KINDS.includes(kind)) continue;
        const l = piece.things[kind];
        for (let i = 0; i < l.length; i += THING)
          if (Math.hypot(l[i]! - x, l[i + 2]! - z) < 3 && (!kind.startsWith('rock') || l[i + 3]! > 0.5)) out.push({ x: l[i]!, z: l[i + 2]!, r: (kind === 'rock' ? 0.5 : kind === 'rock2' ? 0.36 : kind === 'stump' ? 0.4 : 0.032) * l[i + 3]! });
      }
      const trees = ready ? this.forest.placesOf(key) : undefined;
      if (trees)
        for (let i = 0; i < trees.length; i += PLANT)
          if (Math.hypot(trees[i]! - x, trees[i + 2]! - z) < 3) out.push({ x: trees[i]!, z: trees[i + 2]!, r: TRUNK[nameOf(trees[i + 6]!)] * trees[i + 3]! });
    }
    return out;
  }

  /** How many of the pieces it has things of, the nearest first, to have all that is within `reach` of the eye, m. */
  private upTo(of: Many, eye: { x: number; y: number; z: number }, reach: number): number {
    return (this.ends.get(of)?.from ?? []).reduce((last, p, i) => (Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z) - p.r < reach ? i + 1 : last), 0);
  }
  /** The things of a kind; of its first `pieces` alone. */
  private some(of: Many, kind: Kind, pieces: number) {
    const [t, many] = [of[kind], pieces > 0 ? (this.ends.get(of)?.ends[kind]?.[pieces - 1] ?? 0) : 0];
    if (!t || many === 0) return;
    this.gl.bindVertexArray(t.vao);
    this.gl.drawElementsInstanced(this.gl.TRIANGLES, t.count, this.gl.UNSIGNED_SHORT, 0, many);
  }
  private many(t: Things | undefined) {
    if (!t?.many) return;
    this.gl.bindVertexArray(t.vao);
    this.gl.drawElementsInstanced(this.gl.TRIANGLES, t.count, this.gl.UNSIGNED_SHORT, 0, t.many);
  }
  private use({ p, u }: Made, see: readonly number[]): Made['u'] {
    this.gl.useProgram(p);
    this.gl.uniformMatrix4fv(u.u_see!, false, see);
    return u;
  }
  private person(made: Made, see: readonly number[], v: TrialView) {
    if (!v.model || !v.skin) return;
    const u = this.use(made, see);
    this.gl.uniform2f(u.u_from!, v.aside, v.from);
    this.gl.uniform4fv(u.u_bones!, v.skin);
    if (u.u_there) this.gl.uniform1f(u.u_there, v.there ?? 1);
    if (u.u_glow) {
      const glows = this.gate.glows(v.who);
      this.gl.uniform4fv(u.u_glowFrom!, glows.flatMap((l) => [...l.from, l.round]));
      this.gl.uniform3fv(u.u_glow, glows.flatMap((l) => l.color));
    }
    drawModel(this.gl, v.model);
  }
  private stones(made: Made, see: readonly number[]) {
    const { gl } = this;
    // (The gate stands where the chart is its own: elsewhere it is far.)
    if (!origin.atGate) return;
    const up = this.gate.centre - CENTRE;
    this.use(made, up ? times(see, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, up, 0, 1]) : see);
    gl.bindVertexArray(this.built.vao);
    gl.drawArrays(gl.TRIANGLES, 0, this.ofGate);
    this.use(made, see);
    if (this.dialled) gl.drawArrays(gl.TRIANGLES, this.ofGate, this.built.count - this.ofGate);
    this.stand(made, see);
  }
  /** The platform or the ramp, where it stands on one. */
  private stand(made: Made, see: readonly number[]) {
    const footing = this.footing;
    if (footing !== 'ramp' && footing !== 'sgc') return;
    const s = (this.stands[footing] ??= this.solid(standMesh(footing), 9));
    this.use(made, see);
    this.gl.bindVertexArray(s.vao);
    this.gl.drawArrays(this.gl.TRIANGLES, 0, s.count);
  }

  /** What the eye sees, the nearest first; `within`, `beyond`: only what is so near, or farther, m. */
  private all(see: readonly number[], planes: readonly Plane[], v: TrialView, within = Infinity, beyond = 0, lens: readonly number[] | null = null) {
    const gl = this.gl;
    const { eye } = v;
    const off = (p: Ball) => Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z);
    const isIn = (p: Ball) => off(p) - p.r < within && off(p) + p.r > beyond && isSeen(planes, p.x, p.y, p.z, p.r);
    const shown = this.sorted.filter(isIn);
    if (beyond === 0) this.shown = shown;
    if (!v.eyes && beyond < 12) this.person(this.main.person, see, v);
    if (!this.bare && origin.atGate && isIn(STONES)) this.gate.draw(see, [eye.x, eye.y, eye.z], v.focal * v.dpr, this.canvas.width, this.canvas.height, v.light, this.dialled);
    if (!this.bare && origin.atGate && isIn(STONES)) this.stand(this.main.stone, see);
    if (v.plain) return;
    if (!this.bare) this.nearLand(see, v, shown, within, beyond);
    // (The far trees and the land in each range that reaches past the near one, as far as it goes: its lens.)
    if (!lens) return;
    if (!this.bare && within > 300 && beyond < TREES_TO) this.farWoods(see, v, isIn, off);
    this.farLand(lens, planes, v, within);
  }

  private farSeen: { turn: readonly number[]; level: number; eye: TrialView['eye'] } | null = null;
  /** How far the land is drawn in detail, this beat, and what follows from it. */
  private detail: Detail = DETAIL_DEFAULTS;
  private reaches = nearOf(DETAIL_DEFAULTS.near);
  /** Nothing of the land but its shape is drawn. */
  private bare = false;

  /** The ground near by, what stands and grows on it. */
  private nearLand(see: readonly number[], v: TrialView, shown: readonly Held[], within: number, beyond: number) {
    const gl = this.gl;
    const { eye } = v;
    const isNear = (p: Held) => Math.hypot(p.x - v.round.x, p.z - v.round.z) < NEAR;
    const things = this.use(this.main.thing, see);
    const [full, rough] = beyond > 0 ? [this.things2, this.rough2] : [this.things, this.rough];
    this.fill(full, KINDS, shown.filter(isNear));
    // (The small ones that are gone by there: not drawn at all.)
    const small = this.upTo(full, eye, SMALL);
    for (const kind of this.own(KINDS)) {
      gl.uniform1f(things.u_small!, SMALLS.includes(kind) ? SMALL : 0);
      if (SMALLS.includes(kind)) this.some(full, kind, small);
      else this.many(full[kind]);
    }
    gl.uniform1f(things.u_small!, 0);
    this.fill(rough, TALL, shown.filter((p) => !isNear(p)));
    for (const kind of this.own(TALL)) this.many(rough[kind]);
    this.forest.draw(see, [eye.x, eye.y, eye.z], shown.map((p) => p.key), []);
    this.use(this.main.grass, see);
    this.turf.draw(within, beyond);
    this.turf.far.draw({ u: this.use(this.main.card, see) }, within, beyond);
    if (!this.ground) return;
    this.use(this.ground, see);
    for (const { ground } of shown) {
      if (!ground) continue;
      gl.bindVertexArray(ground.vao);
      gl.drawElements(gl.TRIANGLES, ground.count, gl.UNSIGNED_SHORT, 0);
    }
  }

  private farWoods(see: readonly number[], v: TrialView, isIn: (p: Ball) => boolean, off: (p: Ball) => number) {
    const gl = this.gl;
    if (this.forest.ready) {
      const tiles = [...this.tiles.entries()].filter(([, t]) => isIn(t) && Math.hypot(t.x - v.who.x, t.z - v.who.z) + t.r > 225).sort((a, b) => off(a[1]) - off(b[1]));
      this.forest.draw(see, [v.eye.x, v.eye.y, v.eye.z], [], tiles.map(([key]) => `tile ${key}`));
      return;
    }
    this.use(this.main.farTree, see);
    // (None where the near ones stand: as the shader has them, u_farTrees.)
    for (const tile of [...this.tiles.values()].filter((t) => isIn(t) && Math.hypot(t.x - v.who.x, t.z - v.who.z) + t.r > this.reaches.trees[0]).sort((a, b) => off(a) - off(b))) {
      const mesh = this.farTrees[off(tile) < 900 ? 0 : 1]!;
      gl.bindVertexArray(mesh.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, tile.places);
      this.places();
      gl.drawArraysInstanced(gl.TRIANGLES, 0, mesh.count, tile.count);
    }
    gl.bindVertexArray(null);
  }

  private farLand(lens: readonly number[], planes: readonly Plane[], v: TrialView, within = Infinity) {
    const gl = this.gl;
    const { turn, level, eye } = this.farSeen!;
    if (this.terrain) {
      // (Coloured once a pixel: laid into the view by its pieces, the card's samples deciding its edges; smoothed by a filter, laid in after the halves.)
      if (this.onceNow.once && this.onceNow.smooth) return;
      this.terrainBy(this.onceNow.once ? this.onceMade!.copy : (this.trials[this.landTrial - 1] ?? this.main.far), lens, within);
      return;
    }
    // (Wholly flattened into the planet from 70 km up: the sky's globe shows it, as it always did. Drawn, its depth now tested, it hid it: 2026-12-10.)
    if (level <= 0) return;
    const u = this.use(this.main.far, times(lens, turn));
    const { at, span } = this.far;
    if (at) gl.uniform2f(u.u_from!, ...this.fromEye(eye, at));
    gl.uniform2f(u.u_level!, eye.y, level);
    gl.bindVertexArray(this.far.solid.vao);
    const each = this.far.solid.count / SECTORS;
    // (Under the near land it shows only until that is made.)
    const under = at && !this.bare && span[0] === FROM && span[1] === TO && this.whole && Math.hypot(at.x - v.round.x, at.z - v.round.z) < 80 ? (hiddenRings(this.reaches.hidden) * each) / (RINGS - 1) : 0;
    if (at) for (let s = 0; s < SECTORS; s++) if (sectorSees(s, at.x, at.z, planes, span[1])) gl.drawElements(gl.TRIANGLES, each - under, gl.UNSIGNED_INT, (s * each + under) * 4);
    gl.bindVertexArray(null);
  }

  /**
   * The terrain's pieces drawn by `made` in one range of the depth: as far as it goes, as far off as its far end is at the window's corners, `within`
   * (the terrain's pieces sorted by how near they come, not by their depth: a piece off to the side, farther than the range's end but not as deep,
   * fell between the ranges, the sky showing through it from space: the owner's screenshots, 2026-12-10), or its lens's far end.
   */
  private terrainBy(made: Made, lens: readonly number[], within: number) {
    const u = this.use(made, times(lens, this.farSeen!.turn));
    this.timer?.begin('land');
    this.terrain!.draw(u, Number.isFinite(within) ? within : lens[14]! / (lens[10]! + 1));
    this.timer?.end('land');
  }

  /**
   * The land coloured once a pixel (glLandOnce.ts), before it is laid into the view: step 1, its own program at one sample a pixel into A; step 2, its
   * pieces into G, the edges' squares marked, its colour once a pixel (B), those squares on their own triangles (E). Then, smoothed by a filter, the
   * sky behind it. In the two halves of the depth as the view has them (`halves`: each lens and how far it reaches).
   */
  private landOnce(halves: readonly (readonly [readonly number[], number])[], w: number, h: number, sky: () => void) {
    const gl = this.gl;
    const buf = this.onceBuf!;
    const made = this.onceMade!;
    const { once, smooth } = this.onceNow;
    const both = (m: Made) =>
      halves.forEach(([lens, within], k) => {
        gl.depthRange(k / 2, (k + 1) / 2);
        this.terrainBy(m, lens, within);
      });
    gl.viewport(0, 0, w, h);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(true);
    gl.enable(gl.STENCIL_TEST);
    gl.stencilMask(0xff);
    gl.stencilFunc(gl.ALWAYS, 1, 0xff);
    gl.stencilOp(gl.KEEP, gl.KEEP, gl.REPLACE);
    if (once === 2) {
      buf.bindG();
      for (let i = 0; i <= 4; i++) gl.clearBufferuiv(gl.COLOR, i, [0, 0, 0, 0]);
      gl.clearBufferfi(gl.DEPTH_STENCIL, 0, 1, 0);
      both(made.pack);
      buf.bindA();
      gl.clearBufferfv(gl.COLOR, 0, [0, 0, 0, 0]);
      gl.depthRange(0, 1);
      gl.disable(gl.DEPTH_TEST);
      gl.bindVertexArray(null);
      this.timer?.begin('land');
      // (The squares that cross an edge: 2.)
      gl.colorMask(false, false, false, false);
      gl.stencilFunc(gl.ALWAYS, 2, 0xff);
      gl.useProgram(made.classify.p);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.colorMask(true, true, true, true);
      // (The rest of the land, once a pixel.)
      gl.stencilFunc(gl.EQUAL, 1, 0xff);
      gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP);
      gl.useProgram(made.colour.p);
      this.terrain!.frameFor(made.colour.u);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      this.timer?.end('land');
      // (The edges' squares on their own triangles, a hair nearer than G's depth, so that its own nearest passes and nothing behind it.)
      gl.enable(gl.DEPTH_TEST);
      gl.depthMask(false);
      gl.enable(gl.POLYGON_OFFSET_FILL);
      gl.polygonOffset(-1, -2);
      gl.stencilFunc(gl.EQUAL, 2, 0xff);
      both(this.main.far);
      gl.disable(gl.POLYGON_OFFSET_FILL);
      gl.depthMask(true);
    } else {
      buf.bindA();
      gl.clearBufferfv(gl.COLOR, 0, [0, 0, 0, 0]);
      gl.clearBufferfi(gl.DEPTH_STENCIL, 0, 1, 0);
      both(this.trials[this.landTrial - 1] ?? this.main.far);
    }
    gl.disable(gl.STENCIL_TEST);
    gl.depthRange(0, 1);
    if (smooth) sky();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    buf.bindTextures();
  }

  /** From the eye to the far mesh's middle, m, as the land lies under the eye: far round the planet the flat land is stretched. */
  private fromEye(eye: { x: number; z: number }, at: { x: number; z: number }): [number, number] {
    if (Math.hypot(at.x, at.z) < 100_000) return [at.x - eye.x, at.z - eye.z];
    const { x, z } = flatAt(carried(wayTo(at.x, at.z), wayTo(eye.x, eye.z), UP));
    return [x, z];
  }

  /** What stands in the light's way. Near and far, drawn again only once one has gone some way, or the sun has, or the land there is new; whoever walks, each beat. */
  private shade(v: TrialView, back: readonly number[]) {
    const gl = this.gl;
    const flat = Math.hypot(back[0]!, back[2]!);
    const right = flat > 1e-3 ? [back[2]! / flat, 0, -back[0]! / flat] : [1, 0, 0];
    const top = [back[1]! * right[2]!, back[2]! * right[0]! - back[0]! * right[2]!, -back[1]! * right[0]!];
    const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
    const seenBy = (at: readonly number[], reach: number, texels: number, deep: number) => {
      const texel = (2 * reach) / texels;
      const held = (a: readonly number[]) => Math.round(dot(a, at) / texel) * texel;
      return [...[0, 1, 2].flatMap((i) => [right[i]! / reach, top[i]! / reach, -back[i]! / deep, 0]), -held(right) / reach, -held(top) / reach, dot(back, at) / deep, 1];
    };
    const into = (s: Shadow, size: number) => {
      gl.bindFramebuffer(gl.FRAMEBUFFER, s.fbo);
      gl.viewport(0, 0, size, size);
      gl.clear(gl.DEPTH_BUFFER_BIT);
    };
    /** Whether a piece may cast a shadow on what is so far round a place, or stand there. */
    const casts = (p: Ball, at: readonly number[], to: number, deep: number) => {
      const d = [p.x - at[0]!, p.y - at[1]!, p.z - at[2]!];
      return Math.abs(dot(d, right)) < to + p.r && Math.abs(dot(d, top)) < to + p.r && Math.abs(dot(d, back)) < deep + p.r;
    };
    const isOld = (key: readonly number[], at: readonly number[], by: number, rest: readonly number[]) => key.length === 0 || Math.hypot(at[0]! - key[0]!, at[1]! - key[1]!, at[2]! - key[2]!) > by || rest.some((c, i) => c !== key[3 + i]);
    const shines = Math.max(...v.light.direct) > 0.004 ? 1 : 0;
    const reach = 30 + (v.up > 0.5 ? 60 * v.up : 0) + 190 * v.map;
    const ahead = 14 * Math.max(0, 1 - v.up);
    const near = [v.round.x - ahead * Math.sin(v.eye.yaw), v.round.y, v.round.z - ahead * Math.cos(v.eye.yaw)];
    const spare = reach * 0.1;
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(1.2, 2);
    const [s1, s2, s3] = [this.shadow, this.shadow2, this.shadow3];
    // (The far ones wait until all the land is made.)
    const stage = (v.plain ? 10 : 0) + ['buried', 'ramp', 'sgc', 'floor'].indexOf(this.footing);
    const rest = [...back, reach, shines, this.close ? 1 : 0, stage];
    const drawn = isOld(s1.key, near, spare, rest);
    if (drawn) {
      s1.key = [...near, ...rest];
      s1.see = seenBy(near, reach + spare, SHADOWS, 150);
      into(s1, SHADOWS);
      if (shines) {
        const casting = this.sorted.filter((p) => casts(p, near, reach + spare, 150));
        this.fill(this.casts, CASTS, casting);
        const u = this.use(this.depth.thing, s1.see);
        gl.uniform3f(u.u_eyeAt!, v.round.x, v.round.y, v.round.z);
        for (const kind of this.own(CASTS)) {
          gl.uniform1f(u.u_small!, SMALLS.includes(kind) ? SMALL : 0);
          this.many(this.casts[kind]);
        }
        this.stones(this.depth.stone, s1.see);
        this.forest.shade(s1.see, casting.map((p) => p.key), { at: [near[0]!, near[1]!, near[2]!], reach: reach + spare + 8 });
      }
    }
    const far = Math.max(FAR_REACH, reach * 1.5);
    const round = [v.round.x, v.round.y, v.round.z];
    const rest2 = [...back, far, shines, v.plain ? 1 : 0];
    // (Never both at one beat, but at first.)
    if (s2.key.length === 0 || (!drawn && this.whole && isOld(s2.key, round, 9, rest2))) {
      s2.key = [...round, ...rest2];
      s2.see = seenBy(round, far, FAR_SHADOWS, 420);
      into(s2, FAR_SHADOWS);
      if (shines) {
        const casting = this.sorted.filter((p) => casts(p, round, far, 420));
        this.fill(this.casts2, TALL, casting);
        const u = this.use(this.depth.thing, s2.see);
        gl.uniform1f(u.u_small!, 0);
        for (const kind of this.own(TALL)) this.many(this.casts2[kind]);
        this.forest.shade(s2.see, casting.map((p) => p.key), null);
      }
    }
    s3.see = seenBy([v.who.x, v.who.y + 1, v.who.z], OWN_REACH, OWN_SHADOWS, OWN_DEEP);
    into(s3, OWN_SHADOWS);
    if (shines) this.person(this.depth.person, s3.see, v);
    gl.disable(gl.POLYGON_OFFSET_FILL);
  }

  /**
   * The land's own shadow (docs/PLANET_TERRAIN_PLAN.md phase 7): the terrain seen from the sun so far round the ground under the eye (Graphics, detail.ts
   * `shadow`; none at 0), from any height, made again once that has gone 1.5 km, or the sun some 0.15°, or the chart moved (`moved`); its box held to its texels on the chart, so that its edges
   * stay where they are as one goes. Looked up from the eye (`landSee`): the terrain as it is drawn, what stands at its vertices (glsl.ts round_).
   */
  private landShade(v: TrialView, back: readonly number[]) {
    const s = this.landMap;
    const eye = [v.eye.x, v.eye.y, v.eye.z];
    const under = [v.eye.x, globeHeight(v.eye.x, v.eye.z), v.eye.z];
    const at = (e: readonly number[]) => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, e[0]!, e[1]!, e[2]!, 1];
    const reach = (v.detail ?? DETAIL_DEFAULTS).shadow * 1000;
    if (!this.terrain || !this.terrainDepth?.p || reach <= 0) {
      if (this.terrain) this.terrain.shadowCount = 0;
      return void (this.landSee = null);
    }
    const shines = Math.max(...v.light.direct) > 0.004 && back[1]! > 0;
    const rest = [...back.map((c) => Math.round(c * 400)), shines ? 1 : 0, reach];
    // (Made again while the land round one is still being made: what it has so far, a quarter of a second apart.)
    // (None waiting, and some drawn: at first none is asked for yet.)
    const whole = this.terrain.counts.missing === 0 && this.terrain.counts.quarters > 0;
    const old = s.key.length === 0 || !s.whole || Math.hypot(under[0]! - s.key[0]!, under[1]! - s.key[1]!, under[2]! - s.key[2]!) > 1500 || rest.some((c, i) => c !== s.key[3 + i]);
    if (old && performance.now() - s.at > 250) {
      const gl = this.gl;
      [s.key, s.at, s.shines, s.whole] = [[...under, ...rest], performance.now(), shines, whole];
      const flat = Math.hypot(back[0]!, back[2]!);
      const right = flat > 1e-3 ? [back[2]! / flat, 0, -back[0]! / flat] : [1, 0, 0];
      const top = [back[1]! * right[2]!, back[2]! * right[0]! - back[0]! * right[2]!, -back[1]! * right[0]!];
      const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
      const texel = (2 * reach) / LAND_SHADOWS;
      const held = (a: readonly number[]) => Math.round(dot(a, under) / texel) * texel;
      s.chart = [...[0, 1, 2].flatMap((i) => [right[i]! / reach, top[i]! / reach, -back[i]! / reach, 0]), -held(right) / reach, -held(top) / reach, dot(back, under) / reach, 1];
      gl.bindFramebuffer(gl.FRAMEBUFFER, s.fbo);
      gl.viewport(0, 0, LAND_SHADOWS, LAND_SHADOWS);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      if (shines) {
        gl.enable(gl.DEPTH_TEST);
        gl.depthMask(true);
        gl.enable(gl.POLYGON_OFFSET_FILL);
        gl.polygonOffset(1.5, 3);
        const light = times(s.chart, at(eye));
        this.terrain.shadow(this.use(this.terrainDepth, light), light);
        gl.disable(gl.POLYGON_OFFSET_FILL);
      }
    }
    this.landSee = s.shines && s.chart.length === 16 ? times(s.chart, at(eye)) : null;
  }
  /** The land's own shadow's map, its box on the chart, when and for what it was made; from the eye to it this beat (none: none). */
  private landMap: Shadow & { key: number[]; chart: number[]; at: number; shines: boolean; whole: boolean };
  private landSee: number[] | null = null;
  private landDepths: WebGLSampler;

  draw(view: TrialView) {
    // (Its shade lit by the real sky's own colour, as its meter last read it: light.ts shadedBy, the owner's request, 2026-12-11.)
    const v: TrialView = { ...view, light: shadedBy(view.light, this.sky.skyLight) };
    const [w, h] = [Math.round(v.width * v.dpr), Math.round(v.height * v.dpr)];
    if (this.canvas.width !== w || this.canvas.height !== h) Object.assign(this.canvas, { width: w, height: h });
    if (!this.settled()) return;
    this.firstDrawn = true;
    // (Its ground's textures painted for this world once, as soon as their program is ready: the land drawn without them till then.)
    this.painted?.ready(SEED);
    const t = this.timer;
    if (!t) return this.drawn(v);
    t.ready();
    t.next();
    t.begin('all');
    try {
      this.drawn(v);
    } finally {
      t.end('all');
    }
  }
  private drawn(v: TrialView) {
    const gl = this.gl;
    const [w, h] = [this.canvas.width, this.canvas.height];
    this.footing = v.gate.footing ?? 'buried';
    this.dialled = !v.plain && this.footing !== 'sgc';
    const centre = centreFor(this.footing);
    const { aloft } = v;
    // (How far the land is drawn in detail: made again as far as it changes.)
    const detail = v.detail ?? DETAIL_DEFAULTS;
    if (detail.near !== this.detail.near) [this.reaches, this.far.stale] = [nearOf(detail.near), true];
    this.detail = detail;
    // (High up, or far from the gate: no tree, no blade of grass.)
    // (The planet terrain's land is made wherever one is: docs/PLANET_TERRAIN_PLAN.md phase 6.)
    const bare = !!aloft && (aloft.high > BARE || (!this.terrain && Math.hypot(v.round.x, v.round.z) > MADE));
    // The map's finer levels round where the land is made (lod.ts).
    // (The planet terrain's nodes need theirs out to some K times their side: glTerrain.ts reachFor.)
    follow(v.round.x, v.round.z, aloft?.high ?? 0, performance.now(), this.terrain ? Math.max(detail.levels, Terrain.reachFor(lodOf(detail))) : detail.levels, !!this.terrain);
    if (!bare) this.prepare(v);
    else this.sorted = [];
    if (v.plain) this.sorted = [];
    this.prepareFar(v.round, aloft?.high ?? 0, bare);
    const level = aloft ? 1 - smoothly(30_000, 70_000, aloft.high) : 1;
    const reach_ = this.far.span[1] * 1.6;
    // The eye: level or looking down, turned.
    const { eye } = v;
    const [c, s] = [Math.cos(eye.pitch), Math.sin(eye.pitch)];
    const shape = (near: number, far: number) => [(2 * v.focal) / v.width, 0, 0, 0, 0, (2 * v.focal) / v.height, 0, 0, 0, -(1 - 2 * eye.level), -(far + near) / (far - near), -1, 0, 0, (-2 * far * near) / (far - near), 0];
    const [sa, ca] = [Math.sin(eye.yaw), Math.cos(eye.yaw)];
    const [right0, up0] = [[ca, 0, -sa], [-sa * s, c, -ca * s]];
    const [cr, sr] = [Math.cos(eye.roll ?? 0), Math.sin(eye.roll ?? 0)];
    const axes = [right0.map((v, i) => v * cr - up0[i]! * sr), up0.map((v, i) => v * cr + right0[i]! * sr), [sa * c, s, ca * c]];
    const turn = [...[0, 1, 2].flatMap((i) => [...axes.map((a) => a[i]!), 0]), ...axes.map((a) => -(a[0]! * eye.x + a[1]! * eye.y + a[2]! * eye.z)), 1];
    // (From the window to the ways of the sky: right, up, ahead.)
    const [wx, wy] = [v.width / 2 / v.focal, v.height / 2 / v.focal];
    const column = (a: readonly number[], k: number) => [a[0]! * k, a[1]! * k, -a[2]! * k];
    const ahead3 = axes[2]!.map((b, i) => -b - axes[1]![i]! * wy * (1 - 2 * eye.level));
    const way = [...column(axes[0]!, wx), ...column(axes[1]!, wy), ...column(ahead3, 1)];
    const toGate = Math.max(1.2, Math.hypot(eye.x, eye.y - centre, eye.z) - 1);
    const disc = { ...STONES, x: 0, y: centre, z: 0, r: HORIZON_RADIUS + 6 };
    const seesDisc = origin.atGate && isSeen(planesOf(times(shape(0.08, 70_000), turn)), disc.x, disc.y, disc.z, disc.r);
    this.gate.prepare(v.gate, v.now, seesDisc ? (2 * HORIZON_RADIUS * v.focal * v.dpr) / toGate : 0);
    this.gate.from([eye.x, eye.y, eye.z]);
    if (this.terrain) {
      // (To the horizon, the land's highest beyond it: the terrain is the whole planet.)
      const H = Math.max(0, eye.y - (planetMade()?.sea ?? 0) + 11_000);
      this.farOut = Math.max(70_000, 1.05 * (Math.sqrt(H * (2 * GLOBE + H)) + Math.sqrt(2 * GLOBE * 20_000)));
      this.terrain.prepare(eye, times(shape(0.5, this.farOut), [...turn.slice(0, 12), 0, 0, 0, 1]), performance.now(), this.sky, lodOf(detail), detail.work, detail.memory, !!v.freeze);
    }
    this.forest.prepare();
    gl.disable(gl.BLEND);
    // The sky seen from the eye, its air worked out from there: all that fades into it reads it (glSky360.ts see).
    if (v.globe) this.sky.see(aloft ?? { up: wayTo(eye.x, eye.z), y: eye.y, high: Math.max(0, eye.y - v.round.y), space: 0, globe: v.globe }, v.sky);
    const back = v.light.from;
    if (!bare) this.shade(v, back);
    this.landShade(v, back);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    gl.clearColor(this.holes ? 1 : 0, 0, this.holes ? 1 : 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    // (Its depth tested whether or not its shadows were made this beat: from 3,000 m up they are not, and the far land was drawn untested, the sky's
    // flat land over it: the jump the owner saw, 2026-12-10.)
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    const gone = (v.now / 1000) % 100000;
    const shadows = [this.shadow, this.shadow2, this.shadow3];
    shadows.forEach(({ tex }, i) => {
      gl.activeTexture(gl.TEXTURE3 + i);
      gl.bindTexture(gl.TEXTURE_2D, tex);
    });
    gl.activeTexture(gl.TEXTURE0 + LAND_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.landMap.tex);
    gl.activeTexture(gl.TEXTURE0 + LAND_DEPTH_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.landMap.tex);
    gl.bindSampler(LAND_DEPTH_UNIT, this.landDepths);
    gl.activeTexture(gl.TEXTURE0);
    const { leaf, leaf2, rock, tuft, moss, bark, grass, soil, floor } = v.colors;
    // (Where the land's look and relief are read from: the eye's point on the planet, its cells worked out in doubles; its frame there. look.ts,
    // relief.ts: the same land whatever the chart.)
    const eyeWay = wayTo(eye.x, eye.z);
    lookCells(lookPoint(eyeWay, GLOBE), this.eyeLook.cell, this.eyeLook.inside);
    cellsOf(pointOf(eyeWay, GLOBE), this.eyeRelief.cell, this.eyeRelief.inside);
    const eyeAxes = frameAt(eyeWay).flat();
    const threes = {
      u_direct: v.light.direct,
      u_ambient: v.light.ambient,
      u_sunTo: back,
      u_tints: [...leaf, ...leaf2, ...rock, ...tuft, ...moss, ...bark],
      u_leaf: leaf,
      u_rock: rock,
      u_snow: [0.93, 0.95, 0.97],
      u_grass: grass,
      u_soil: soil,
      u_floor: floor,
      u_eyeAt: [eye.x, eye.y, eye.z],
      u_whoAt: [v.who.x, v.who.y, v.who.z],
      u_stands: [v.who.x, v.who.y, v.who.z],
    };
    const onceAll = this.onceMade ? Object.values(this.onceMade).filter((m) => m.p) : [];
    for (const made of [...Object.values(this.main), ...this.trials, ...onceAll, ...(this.ground ? [this.ground] : []), this.depth.grass, this.cardDepth, this.tufts, ...this.gate.all, ...this.forest.all]) {
      const { p, u } = made;
      gl.useProgram(p);
      shadows.forEach(({ see }, i) => {
        const n = i ? i + 1 : '';
        if (u[`u_sunMap${n}`]) gl.uniform1i(u[`u_sunMap${n}`]!, 3 + i);
        // (None made yet, flying high from the first: nothing to give.)
        if (u[`u_sunsee${n}`] && see.length === 16) gl.uniformMatrix4fv(u[`u_sunsee${n}`]!, false, see);
      });
      if (u.u_shaded) gl.uniform1f(u.u_shaded, !bare && this.shadow.see.length === 16 ? 1 : 0);
      for (const [name, value] of Object.entries(threes)) if (u[name]) gl.uniform3fv(u[name], value);
      if (u.u_wash) gl.uniform4f(u.u_wash, ...v.light.wash.color, v.light.wash.amount);
      // (The gate's own climate, what grows round it: land.ts here.)
      if (u.u_here) gl.uniform4fv(u.u_here, (planetMade()?.here ?? HERE).slice(0, 4));
      if (u.u_sea) gl.uniform1f(u.u_sea, planetMade()?.sea ?? -320);
      // (Its covers' tones now and its season: cover.ts, docs/LAND_UP_CLOSE_PLAN.md phase 3.)
      if (u.u_tones) gl.uniform3fv(u.u_tones, tonesNow(ENV, SEED, season.phase - 0.25 - SEASON_LAG, this.tones));
      if (u.u_season) gl.uniform1f(u.u_season, Math.cos(2 * Math.PI * (season.phase - 0.25 - SEASON_LAG)));
      // (The grass's blades under the season's snow as the ground at one's feet: how much colder than its summer it is now, turf.ts.)
      if (u.u_drop) gl.uniform1f(u.u_drop, seasonDrop());
      if (u.u_wind) gl.uniform4f(u.u_wind, ...v.wind, gone);
      if (u.u_gate) this.gate.shine(made);
      // (Its light and its clearing only where the chart is the gate's: elsewhere it is far.)
      if (u.u_gate && !origin.atGate) gl.uniform1f(u.u_gate, 0);
      if (u.u_gateAt) gl.uniform2f(u.u_gateAt, ...((origin.atGate ? [0, 0] : [1e6, 1e6]) as [number, number]));
      this.sky.setSky(made, v.sky);
      this.sky.setGlobe(made, aloft ?? null);
      // (G's program reads no air: its vertex shader's map and climate given as the patch maker's are, glLandOnce.ts.)
      if (made === this.onceMade?.pack) this.sky.setLand(made);
      if (u.u_tall) gl.uniform1f(u.u_tall, aloft ? 1 - smoothly(BARE * 0.5, BARE * 0.95, aloft.high) : 1);
      if (u.u_farTrees) gl.uniform2f(u.u_farTrees, ...this.reaches.trees);
      if (u.u_nearGround) gl.uniform2f(u.u_nearGround, ...this.reaches.ground);
      if (u.u_albedo) gl.uniform1f(u.u_albedo, this.albedo ? 1 : 0);
      if (u.u_grassReach) gl.uniform1f(u.u_grassReach, detail.grass);
      if (u.u_tintLevels) gl.uniform1f(u.u_tintLevels, v.tint ? 1 : 0);
      if (u.u_gridShown) gl.uniform1f(u.u_gridShown, v.grid ? 1 : 0);
      if (u.u_finer) gl.uniform1f(u.u_finer, (v.detail ?? DETAIL_DEFAULTS).relief);
      if (u.u_origin) gl.uniformMatrix3fv(u.u_origin, false, origin.turn);
      if (u.u_lookCell) gl.uniform3iv(u.u_lookCell, this.eyeLook.cell);
      if (u.u_lookIn) gl.uniform3fv(u.u_lookIn, this.eyeLook.inside);
      if (u.u_cell) gl.uniform3iv(u.u_cell, this.eyeRelief.cell);
      if (u.u_in) gl.uniform3fv(u.u_in, this.eyeRelief.inside);
      if (u.u_eyeAxes) gl.uniformMatrix3fv(u.u_eyeAxes, false, eyeAxes);
      if (u.u_lookEye) gl.uniform2f(u.u_lookEye, eye.x, eye.z);
      if (u.u_unrolled) gl.uniform2f(u.u_unrolled, ...origin.unrolled);
      if (u.u_landMap) gl.uniform1i(u.u_landMap, LAND_UNIT);
      if (u.u_ground && this.painted) this.painted.bind(u);
      if (u.u_cards) gl.uniform1i(u.u_cards, CARD_UNIT);
      if (u.u_landDepth) gl.uniform1i(u.u_landDepth, LAND_DEPTH_UNIT);
      if (u.u_landShaded) gl.uniform1f(u.u_landShaded, this.landSee ? 1 : 0);
      if (u.u_landSee && this.landSee) gl.uniformMatrix4fv(u.u_landSee, false, this.landSee);
      if (u.u_onceColor) gl.uniform1i(u.u_onceColor, ONCE_UNITS.color);
      if (u.u_onceDepth) gl.uniform1i(u.u_onceDepth, ONCE_UNITS.depth);
      if (u.u_g) gl.uniform1i(u.u_g, ONCE_UNITS.g);
      if (u.u_w) gl.uniform1i(u.u_w, ONCE_UNITS.w);
    }
    // (From high up nothing is near.)
    const seeLens = shape(aloft ? Math.max(0.5, 0.03 * aloft.high) : 0.5, Math.max(this.farOut, aloft ? reach_ + 2 * aloft.high : 0));
    const see = times(seeLens, turn);
    this.farSeen = { turn: [...turn.slice(0, 12), 0, 0, 0, 1], level, eye };
    this.bare = bare;
    const planes = planesOf(see);
    this.turf.unrolled = origin.unrolled;
    if (!bare) {
      this.turf.prepare(eye, planes, detail.grass);
      // (Every tuft's numbers, once: before anything draws its blades, the shadows' maps too.)
      // (What the cards' are kept till it changes: the season's tones and how much colder it is, the wind's way, whether the ground's textures are painted.)
      const from = this.tuftsFrom;
      from.set(this.tones);
      from.set([seasonDrop() / 20, v.wind[0], v.wind[1], this.painted?.means ? 1 : 0, SEED % 997], this.tones.length);
      if (this.tufts.p) this.turf.work(this.tufts, from);
    }
    // (What is so far ahead is farther off at the window's sides.)
    const corner = Math.hypot(1, wx, 2 * wy);
    if (v.close) {
      // (In three thirds of the depth, or far ranges would show through nearer ones, or fight each other, the terrain reaching the horizon:
      // docs/PLANET_TERRAIN_PLAN.md phase 3.)
      const lenses = [shape(0.08, HALVES[0]), shape(HALVES[1], MIDDLE), shape(MIDDLE * 0.98, this.farOut)];
      const [near, middle, far] = lenses.map((l) => times(l, turn));
      gl.depthRange(0, 1 / 3);
      // (The terrain in it too: far from the gate there is no near land, and nothing drew the ground at one's feet.)
      this.all(near!, planes, v, HALVES[0] * corner, 0, this.terrain ? lenses[0] : null);
      gl.depthRange(1 / 3, 2 / 3);
      this.all(middle!, planes, v, MIDDLE * corner, HALVES[1], lenses[1]);
      gl.depthRange(2 / 3, 1);
      this.all(far!, planes, v, Infinity, MIDDLE * 0.98, lenses[2]);
      gl.depthRange(0, 1);
      if (!this.holes) this.sky.draw(v.sky, way);
      for (const [k, seen] of [far!, middle!, near!].entries()) {
        gl.depthRange((2 - k) / 3, (3 - k) / 3);
        if (seesDisc) this.gate.disc(seen);
      }
      gl.depthRange(0, 1);
    } else {
      // (From high up, in two halves: the near one as deep as a hundred times its first metres.)
      const first = aloft ? Math.max(0.5, 0.03 * aloft.high) : 0.5;
      const last = Math.max(this.farOut, aloft ? reach_ + 2 * aloft.high : 0);
      const cut = Math.min(last / 2, Math.max(MIDDLE, 100 * first));
      const lenses = [shape(first, cut), shape(cut * 0.98, last)];
      // (From 3 km up, the land coloured once a pixel, as Graphics has it: detail.ts `once`, `edges`; glLandOnce.ts.)
      const made = this.onceMade;
      const buf = this.onceBuf;
      const ready = (m: (Made & { failed?: boolean }) | undefined) => !!m && !m.failed && !!m.p;
      this.onceNow = onceWay({ once: detail.once, edges: detail.edges, bare, terrain: !!this.terrain, close: !!v.close, plain: !!v.plain, holes: this.holes, grid: !!v.grid, trial: this.landTrial, has1: ready(made?.copy) && !buf?.failed.one, has2: ready(made?.pack) && ready(made?.classify) && ready(made?.colour) && !buf?.failed.once, hasSmooth: ready(made?.smooth) });
      if (this.onceNow.once && !buf!.fit(w, h, this.onceNow.once === 2)) this.onceNow = buf!.failed.one ? { once: 0, smooth: false } : { ...this.onceNow, once: 1 };
      const skyNow = () => this.sky.draw(v.sky, way, aloft, { u_grass: grass, u_leaf: leaf, u_rock: rock, u_snow: [0.93, 0.95, 0.97] });
      if (this.onceNow.once) this.landOnce([[lenses[0]!, cut * corner], [lenses[1]!, Infinity]], w, h, skyNow);
      gl.depthRange(0, 0.5);
      this.all(times(lenses[0]!, turn), planes, v, cut * corner, 0, lenses[0]);
      gl.depthRange(0.5, 1);
      this.all(times(lenses[1]!, turn), planes, v, Infinity, cut * 0.98, lenses[1]);
      gl.depthRange(0, 1);
      if (v.plain) {
        gl.useProgram(this.backdrop.p);
        gl.uniformMatrix3fv(this.backdrop.u.u_way!, false, way);
        gl.uniform3fv(this.backdrop.u.u_colors!, v.plain.flat());
        gl.bindVertexArray(null);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
      } else if (this.onceNow.once && this.onceNow.smooth) {
        // (The land and the sky behind it, A, laid in at once, its edges smoothed: its depth A's, what stands nearer kept.)
        const { p, u } = this.onceMade!.smooth;
        gl.useProgram(p);
        gl.uniform4f(u.u_texel!, ...this.onceBuf!.texel(w, h));
        gl.depthFunc(gl.LEQUAL);
        gl.bindVertexArray(null);
        this.timer?.begin('land');
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        this.timer?.end('land');
      } else if (!this.holes) skyNow();
      for (const [k, l] of [lenses[1]!, lenses[0]!].entries()) {
        gl.depthRange((1 - k) / 2, (2 - k) / 2);
        if (seesDisc) this.gate.disc(times(l, turn));
      }
      gl.depthRange(0, 1);
    }
    // (The gate is far too small to see.)
    if (bare) return;
    const one = v.close ? times(shape(0.08, 900), turn) : see;
    /** What may stand before the gate's lights, its depth alone: nothing that is farther off than all of them. */
    const reach = toGate + 1 + SHINES;
    const hide = (grass: boolean) => {
      if (!v.eyes && (v.there ?? 1) > 0.5) this.person(this.depth.person, one, v);
      this.stones(this.depth.stone, one);
      if (v.plain) return;
      // (The land: the terrain within reach, placed from the eye as it is drawn; or the near land's own ground.)
      if (this.terrain && this.terrainDepth) {
        const u = this.use(this.terrainDepth, times(v.close ? shape(0.08, 900) : seeLens, this.farSeen!.turn));
        this.terrain.drawWithin(u, reach);
      }
      for (const p of this.shown) {
        if (!p.ground || Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z) - p.r > reach) continue;
        gl.bindVertexArray(p.ground.vao);
        gl.drawElements(gl.TRIANGLES, p.ground.count, gl.UNSIGNED_SHORT, 0);
      }
      const u = this.use(this.depth.thing, one);
      gl.uniform1f(u.u_small!, 0);
      const [full, rough] = [this.things, this.rough].map((of) => this.upTo(of, eye, reach)) as [number, number];
      for (const kind of this.own(CASTS)) this.some(this.things, kind, full);
      for (const kind of this.own(TALL)) this.some(this.rough, kind, rough);
      if (!grass) return;
      this.use(this.depth.grass, one);
      this.turf.draw(reach);
      this.turf.far.draw({ u: this.use(this.cardDepth, one) }, reach);
    };
    if (origin.atGate) this.gate.vortex(one, w, h, v.focal * v.dpr, (2 * HORIZON_RADIUS * v.focal * v.dpr) / toGate, () => hide(true));
    // What shines spreads, hidden by what stands before it.
    if (!origin.atGate || !this.gate.shines || toGate > GLOWS * 2 || !isSeen(planes, STONES.x, STONES.y, STONES.z, STONES.r + 4)) return;
    this.gate.spread(one, [eye.x, eye.y, eye.z], v.light, w, h, () => hide(false), this.dialled);
  }

  /**
   * The chart moved (globe.ts recentre) by `by`, its new middle on the old one: all that stands round one moved back as far (near one, the old chart
   * and the new differ by no more than that), kept, nothing made again: what is keyed by the planet stays where it is on it. `fresh`: what grows
   * by the chart's own places (the grass, keyed by how far it moved) made again: it went back to the gate's own.
   */
  moved(by: { x: number; z: number }, fresh: boolean) {
    const gl = this.gl;
    const [dx, dz] = [-by.x, -by.z];
    const shiftThings = (l: Float32Array) => {
      for (let i = 0; i < l.length; i += THING) [l[i], l[i + 2]] = [l[i]! + dx, l[i + 2]! + dz];
    };
    for (const held of this.pieces.values()) {
      [held.x, held.z, held.piece.x, held.piece.z] = [held.x + dx, held.z + dz, held.piece.x + dx, held.piece.z + dz];
      Object.values(held.piece.things).forEach(shiftThings);
    }
    for (const tile of this.tiles.values()) {
      [tile.x, tile.z] = [tile.x + dx, tile.z + dz];
      shiftThings(tile.trees);
      gl.bindBuffer(gl.ARRAY_BUFFER, tile.places);
      gl.bufferData(gl.ARRAY_BUFFER, tile.trees, gl.STATIC_DRAW);
    }
    this.forest.shift(dx, dz);
    this.turf.moved(dx, dz, fresh);
    this.shadow.key = [];
    this.landMap.key = [];
    this.changes++;
  }
  /** The eye's cells of the land's look and relief (look.ts, relief.ts), each beat. */
  private eyeLook = { cell: new Int32Array(3 * LOOK_COUNT), inside: new Float32Array(3 * LOOK_COUNT) };
  private eyeRelief = { cell: new Int32Array(3 * LATTICES.length), inside: new Float32Array(3 * LATTICES.length) };

  dispose() {
    this.gate.dispose();
    this.forest.dispose();
    for (const { ground } of this.pieces.values()) {
      if (!ground) continue;
      this.gl.deleteVertexArray(ground.vao);
      ground.buffers.forEach((b) => this.gl.deleteBuffer(b));
    }
    this.pieces.clear();
  }
}

/** The ball round a square of land, so wide, whose places (x, y, z first, `step` numbers each) are these; up to the tops of its trees. */
function ballOf(places: Float32Array, step: number, x: number, z: number, side: number): Ball {
  let [low, high] = [Infinity, -Infinity];
  for (let i = 1; i < places.length; i += step) [low, high] = [Math.min(low, places[i]!), Math.max(high, places[i]!)];
  if (low > high) return { x, y: 0, z, r: side };
  high += 13;
  return { x, y: (low + high) / 2, z, r: Math.hypot(side * 0.75, (high - low) / 2) };
}
