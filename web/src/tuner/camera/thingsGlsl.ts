// What lies and grows among the trees, on the graphics card (docs/land-up-close-plan/13-rocks-bushes-and-flowers.md; glThings.ts): each as its model while it is
// seen big enough, then as one small picture of itself, one point of the card's, down to a pixel: the same thing at the same place, its colours its ground's
// covers' now (cover.ts tonesNow), in one light (glTrial.ts fs, both its kinds `thing` and `speck`), each giving way to the other by a dither.
import { FIRE_PAINTS } from './firePaint.ts';
import { COVERS, GRASSY, N_COVERS, ofCoverGlsl, TONES_EACH } from './cover.ts';
import { CORNER_GLSL, GATE_CORNER_GLSL, ROUND_GLSL } from './glsl.ts';
import { SIZED, WARMTH } from './thingPlaces.ts';
import { ballOf, isPlant, KINDS, modelOf, ROCK_TINT, type Kind, type Plant } from './things.ts';
import { EVERGREEN } from './treePlaces.ts';
import { BED, BROKEN, FORMS, STONES, WORN, type Form } from '../rocks/make.ts';
import { GROWS, MOSS_GLSL, ROCK_GLSL } from '../rocks/paint.ts';
import { TREE_OF_GLSL, TREE_SEEN_GLSL } from './treePlacesGlsl.ts';
import { TURF_GLSL } from './turf.ts';
import { FOOT_GLSL, SINK } from './foot.ts';
import { MATERIALS } from './groundPaint.ts';
import { look } from './look.ts';
import { OCTAHEDRON, SHOWN_GLSL } from '../trees/glTrees.ts';

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(+n.toFixed(6)));
/**
 * A thing is its model down to so many pixels across (its ball), its picture under that; from the one to the other over these. What is thin is its model farther:
 * its three pictures mixed, seen bigger, had a flower's head in three places.
 */
const SLIGHT: readonly Kind[] = ['tuft', 'white', 'spike'];
const PICTURED = { from: 28, to: 22 } as const;
const PICTURED_SLIGHT = { from: 13, to: 10 } as const;
/**
 * What carpets the ground (a taiga's berry shrubs, its lichen) is its picture sooner: so many of them near would cost too much as models. The flora's clumps
 * (its flowers, a few to a clump, its mushrooms) are pictured as most are, the thin tall ones (umbels, spikes) later (SLIGHT): their faces are many more than
 * today's single flowers'.
 */
export const HEAVY: readonly Kind[] = ['berry', 'lichen'];
/** The small plants drawn in their fewer faces (the flora's middle level): all but the bushes and the dead wood. */
export const FEWER: readonly Kind[] = ['berry', 'lichen', 'cushion', 'fern', 'yellow', 'orange', 'white', 'spike', 'mushroom', 'tussock', 'cotton', 'feather', 'heather', 'glasswort', 'lily', 'reed', 'cattail', 'papyrus', 'iris', 'pencils'];
const PICTURED_HEAVY = { from: 60, to: 48 } as const;
/** What stands in closed beds (a marsh's reeds, a mangrove's breathing roots: phase 8), thousands of them round one: their pictures a little sooner than most. */
export const BEDS: readonly Kind[] = ['reed', 'cattail', 'papyrus', 'pencils'];
const PICTURED_BED = { from: 46, to: 36 } as const;
export const picturedOf = (kind: Kind) => (SLIGHT.includes(kind) ? PICTURED_SLIGHT : HEAVY.includes(kind) ? PICTURED_HEAVY : BEDS.includes(kind) ? PICTURED_BED : PICTURED);
/** It is gone under so many pixels across, from these on. */
export const LEAST = { from: 1.4, to: 0.9 } as const;
/** The pictures of each: seen from so many ways (a side of the hemi-octahedron: glTrees.ts OCTAHEDRON), so many px square, their sizes, each half the last. */
export const FRAMES = 8;
export const FRAME_PX = 32;
export const MIPS = 5;
/** How ready a rock's place is for moss (rocks/paint.ts rockMoss_), in its pictures: from so far under 0, over so much. */
const READY = [0.6, 2.4] as const;
/**
 * The two of the world's colours a kind is painted in, by number (things.ts, its corners' colours); the rest of it its own colours. A plant's (things.ts PLANTS)
 * are its own, its leaves its kind's now (PLANT_TINT: plants.ts plantLooks).
 */
export const PLANT_TINT = 6;
const OF_ROCK = Object.fromEntries(FORMS.map((form) => [form, [2, 4]])) as unknown as Record<Form, readonly [number, number]>;
export const PAIRS: Record<Kind, readonly [number, number]> = {
  ...OF_ROCK, tuft: [3, 1],
  ...(Object.fromEntries(KINDS.filter(isPlant).map((k) => [k, [PLANT_TINT, PLANT_TINT]])) as unknown as Record<Plant, readonly [number, number]>),
};
/** Those that lie as their ground does; the others stand upright. */
const LIES: readonly Kind[] = [...FORMS, 'log'];
/** Those the season's snow covers, as it does the grass; those that only flower while it is warm (°C). */
const LOW: readonly Kind[] = ['fern', ...STONES, 'tuft', 'yellow', 'orange', 'white', 'mushroom', 'berry', 'lichen', 'cushion', 'spike', 'tussock', 'cotton', 'feather'];
const FLOWERS: readonly Kind[] = ['yellow', 'orange', 'white', 'spike'];
const BLOOMS = [4, 9] as const;
const any = (of: readonly Kind[]) => of.map((k) => `kind == ${KINDS.indexOf(k)}`).join(' || ');
/** Whether a kind is one of some that stand side by side in KINDS. */
const among = (of: readonly Kind[]) => `(kind >= ${KINDS.indexOf(of[0]!)} && kind <= ${KINDS.indexOf(of[of.length - 1]!)})`;
const THE_ROCKS = among([...WORN, ...BROKEN]);

/**
 * A thing's own: its ball (its model's middle, its radius); which way it lies; its colours now; whether it is there at this season. After u_tones (cover.ts
 * tonesNow), u_season. `kind`: KINDS.
 */
export const OWN_GLSL = `
uniform vec3 u_tones[${2 * N_COVERS * TONES_EACH}];
uniform float u_season;
uniform vec3 u_rock;
// Whether anything lives in that world: moss and lichens on its rocks (0: none).
uniform float u_life;
const vec4 BALLS[${KINDS.length}] = vec4[${KINDS.length}](${KINDS.map((k) => `vec4(${[...ballOf(k).centre, ballOf(k).radius].map(f).join(', ')})`).join(', ')});
${ofCoverGlsl('grassyOf', GRASSY)}
bool rocky(int kind) { return ${THE_ROCKS} || ${among(STONES)}; }
// How deep a rock lies sunk in its ground, of its size (foot.ts SINK): its own by where its foot is.
float sunkOf(int kind, vec2 foot) {
  float own = fract(sin(dot(foot, vec2(12.9898, 78.233))) * 43758.5453);
  vec2 s = ${among(WORN)} ? vec2(${f(SINK.worn[0])}, ${f(SINK.worn[1])}) : ${among(BROKEN)} ? vec2(${f(SINK.broken[0])}, ${f(SINK.broken[1])}) : ${among(STONES)} ? vec2(${f(SINK.stone[0])}, ${f(SINK.stone[1])}) : vec2(0.0);
  // (A low one less: of how high its middle is, BALLS's.)
  return mix(s.x, s.y, own) * BALLS[kind].y / ${f(SINK.high)};
}
// What lies on a rock on each cover: moss, lichens, a desert's dark skin (rocks/paint.ts GROWS).
const vec3 GROWS[${N_COVERS}] = vec3[${N_COVERS}](${COVERS.map((c) => `vec3(${[GROWS[c].moss, GROWS[c].lichen, GROWS[c].varnish].map(f).join(', ')})`).join(', ')});
vec3 growsOn(int cover) { return GROWS[cover] * vec3(u_life, u_life, 1.0); }
vec3 toneAt(int cover, float south, int t) { return u_tones[((south > 0.5 ? ${N_COVERS} : 0) + cover) * ${TONES_EACH} + t]; }
// The grass's own colour at a place of the chart (turf.ts TUFT_VS): its cover's plants', its meadow's tint, its dry patches.
vec3 grassThere(int cover, float south, vec2 p) {
  vec3 tone = toneAt(cover, south, 0);
  vec3 q = qAt(p);
  return mix(tone * vec3(0.8, 0.9, 0.78), grassAt(tone, ${look('tint', 'q')}), 0.5) * mix(vec3(0.78, 0.93, 0.8), vec3(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, ${look('dry', 'q')} * 0.7 + ${look('dry2', 'q')} * 0.3)) / vec3(0.93, 0.985, 0.875);
}
// One of the world's colours there (things.ts; p: where, on the chart): its leaves, darker leaves, its rock, its grass, what grows on the rock (nothing where no grass
// does: its rock, paler), bark.
vec3 tintOf(int which, int cover, float south, vec2 p) {
  // (The rocks on a flow and on its ash broke off it: firePaint.ts.)
  if ((which == 2 || which == 4) && (${(['fresh lava', 'old lava'] as const).map((c) => `cover == ${COVERS.indexOf(c)}`).join(' || ')})) return ${`vec3(${FIRE_PAINTS.worn.join(', ')})`};
  if (which == 0) return toneAt(cover, south, 1) * 1.12;
  if (which == 1) return toneAt(cover, south, 1) * 0.95;
  if (which == 3) return grassThere(cover, south, p) * 1.25;
  if (which == 4) return grassyOf(cover) > 0.0 ? grassThere(cover, south, p) * 0.8 : u_rock * 1.07;
  return which == 5 ? vec3(0.29, 0.21, 0.155) : u_rock;
}
// How much light is left in a bush so high over its foot (of its model, some metre high): darker low down, where its own leaves shade it.
float inBush(int kind, float y) { return kind == ${KINDS.indexOf('bush')} ? mix(0.55, 1.08, smoothstep(0.0, 0.55, y)) : 1.0; }
// How warm it is there now, °C, from its year's mean and half its swing; how much snow lies on it, 0 to 1, as on the ground round it: where that is under freezing
// (glTrial.ts coversHere), all year on ice; but never or always where its ground has it so (thingPlaces.ts LIES).
float warmNow(float mean, float half_, float south) { return mean + half_ * (south > 0.5 ? -u_season : u_season); }
float snowOn(int cover, float now, int lies) { return lies > 0 ? float(lies - 1) : cover == ${COVERS.indexOf('ice')} ? 1.0 : smoothstep(-0.3, 0.3, -1.0 - now); }
// Whether one is there at this season (chance: its own, 0 to 1).
bool thereNow(int kind, float snow, float now, float chance) {
  if (${any(LOW)}) {
    if (chance < snow) return false;
    if (${any(FLOWERS)}) return chance < smoothstep(${f(BLOOMS[0])}, ${f(BLOOMS[1])}, now);
  }
  return true;
}
// From its own frame to the world's: turned, then laid as its ground lies (g: its way up), if it lies (laidOf: the same for whoever walks; A CHANGE TO ONE IS A
// CHANGE TO THE OTHER). A rock came to rest a little aslant, each its own way; where
// the bedrock itself shows, its beds lie the same way all round there, and lean with the slope by half.
mat3 laid(int kind, float turn, vec3 g) {
  if (kind == ${KINDS.indexOf('rock8')}) {
    g = normalize(g + vec3(0.0, 1.0, 0.0));
    turn *= 0.05;
  } else if (${THE_ROCKS}) g = normalize(g + 0.16 * vec3(sin(7.0 * turn), 0.0, cos(7.0 * turn)));
  float c = cos(turn);
  float s = sin(turn);
  mat3 spin = mat3(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
  if (!(${any(LIES)})) return spin;
  vec3 x = normalize(vec3(g.y, -g.x, 0.0));
  return mat3(x, g, cross(x, g)) * spin;
}
// How far its model has given way to its picture, so many pixels across: 0 to 1.
float givenWay(int kind, float px) {
  vec2 at = ${any(SLIGHT)} ? vec2(${f(PICTURED_SLIGHT.from)}, ${f(PICTURED_SLIGHT.to)}) : ${any(HEAVY)} ? vec2(${f(PICTURED_HEAVY.from)}, ${f(PICTURED_HEAVY.to)}) : vec2(${f(PICTURED.from)}, ${f(PICTURED.to)});
  return clamp((at.x - px) / (at.x - at.y), 0.0, 1.0);
}`;

/**
 * From a thing's own frame to the world's, as the shaders' `laid` has it (OWN_GLSL): nine numbers, by columns. `g`: its ground's way up there (thingPlaces.ts
 * lieOn: its two climbs, as (-x, 1, -z)), `turn` its own (treePlaces.ts turnOf).
 */
export function laidOf(kind: Kind, turn: number, ground: readonly [number, number, number]): number[] {
  const unit = (v: readonly number[]) => ((l) => v.map((c) => c / l))(Math.hypot(...v));
  let g = unit(ground);
  if (kind === 'rock8') {
    g = unit([g[0]!, g[1]! + 1, g[2]!]);
    turn *= 0.05;
  } else if ((WORN as readonly Kind[]).includes(kind) || (BROKEN as readonly Kind[]).includes(kind)) g = unit([g[0]! + 0.16 * Math.sin(7 * turn), g[1]!, g[2]! + 0.16 * Math.cos(7 * turn)]);
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  if (!LIES.includes(kind)) return [c, 0, s, 0, 1, 0, -s, 0, c];
  const x = unit([g[1]!, -g[0]!, 0]);
  const z = [x[1]! * g[2]! - x[2]! * g[1]!, x[2]! * g[0]! - x[0]! * g[2]!, x[0]! * g[1]! - x[1]! * g[0]!];
  return [...[0, 1, 2].map((k) => c * x[k]! + s * z[k]!), ...g, ...[0, 1, 2].map((k) => -s * x[k]! + c * z[k]!)];
}

/** How much light a kind lets through: leaves (lit as the trees' are: over a half), blades, the rest none. */
const THIN_GLSL = `${any(['bush', 'fern', 'berry'])} ? 0.6 : ${any(['tuft'])} ? 0.4 : 0.0`;
/**
 * What a rock's pixels are told to paint it by (rocks/paint.ts rockPaint), beside its stone's colour: where on it, m, in its own frame, its foot at y 0; where across
 * its beds, m, how light it is there, how much of an edge; what lies on it there (GROWS) and its own number (0: no rock); its moss's colour and its size; its frame
 * in the world.
 */
export const ROCK_OWN_GLSL = (way: 'in' | 'out') => `// Its ground at its foot (foot.ts): its colour, which of groundPaint.ts's materials; how high over its ground a place of it is, how big round it is, m.
flat ${way} vec4 v_ground;
${way} vec2 v_over;
${way} vec3 v_spot;
${way} vec3 v_rocky;
flat ${way} vec4 v_grows;
flat ${way} vec4 v_moss;
flat ${way} mat3 v_to;`;
/** A thing's model, many at once: its corners (things.ts), then where each is and what is its own (glThings.ts NEAR). `depth`: for the shadows, only where it is. */
export const thingVs = (head: string, depth: boolean) => `${head}
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
// Its foot, how big; its turn, how light, how its ground climbs along x and z; its kind, its cover (and 32 more in the south, and 64 times how snow lies there), its
// year's warmth and half its swing.
layout(location = 3) in vec4 a_place;
layout(location = 4) in vec4 a_how;
layout(location = 5) in vec4 a_own;
uniform vec3 u_eyeAt;
// How many pixels a metre is, a metre from the eye (0: all of it drawn, however far).
uniform float u_focal;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out float v_thin;
flat out float v_snow;
flat out vec2 v_shown;
${depth ? '' : `${ROCK_OWN_GLSL('out')}\nuniform vec3 u_floor;\nuniform vec3 u_snow;\n${FOOT_GLSL}`}
${TURF_GLSL}${depth ? '' : ROUND_GLSL + CORNER_GLSL + GATE_CORNER_GLSL}
${OWN_GLSL}
void main() {
  int kind = int(a_own.x + 0.5);
  int where = int(a_own.y + 0.5);
  float south = float((where >> 5) & 1);
  int cover = where & 31;
  float now = warmNow(a_own.z, a_own.w, south);
  v_snow = snowOn(cover, now, where >> 6);
  mat3 to = laid(kind, a_how.x, normalize(vec3(-a_how.z, 1.0, -a_how.w)));
  vec3 at = to * a_at * a_place.w + a_place.xyz;
  // (Sunk in its ground, a rock, as long lain there: foot.ts SINK; its shadow the same.)
  at.y -= sunkOf(kind, a_place.xz) * a_place.w;
  vec3 n = to * a_out;
  float px = 2.0 * BALLS[kind].w * a_place.w * u_focal / max(length(a_place.xyz + to * BALLS[kind].xyz * a_place.w - u_eyeAt), 0.01);
  v_shown = vec2(u_focal > 0.0 ? givenWay(kind, px) : 0.0, 1.0);
  vec3 c = a_color;
  v_thin = 0.0;
${depth ? '' : `  v_spot = a_at * a_place.w;
  v_to = to;
  v_rocky = vec3(0.0);
  v_grows = vec4(0.0);
  v_moss = vec4(0.0, 0.0, 0.0, 1.0);
  // (Its ground at its foot, as the ground at one's feet has it there (glTrial.ts nearGround): its soil under its grass, its woods' floor, its soil, its stones,
  // its snow.)
  int mat_ = v_snow > 0.5 ? ${MATERIALS.indexOf('snow')} : footMaterial(cover);
  vec3 soil_ = toneAt(cover, south, 2);
  vec3 ground_ = mat_ == ${MATERIALS.indexOf('grass')} ? mix(soil_, grassThere(cover, south, a_place.xz), 0.4) : mat_ == ${MATERIALS.indexOf('litter')} ? u_floor : mat_ == ${MATERIALS.indexOf('snow')} ? u_snow : mat_ == ${MATERIALS.indexOf('scree')} ? mix(soil_, u_rock, 0.5) : soil_;
  v_ground = vec4(ground_, float(mat_));
  // (Its ground's plane through its foot, as laid() lays it.)
  v_over = vec2(at.y - a_place.y - a_how.z * (at.x - a_place.x) - a_how.w * (at.z - a_place.z), BALLS[kind].w * a_place.w);
`}  if (rocky(kind)) {
${depth ? '' : `    v_rocky = vec3((a_color.x - ${f(ROCK_TINT)}) / ${f(BED)} * a_place.w, a_color.yz);
    v_grows = vec4(growsOn(cover), clamp((a_how.y - 0.82) / 0.34, 0.001, 0.999));
    v_moss = vec4(tintOf(4, cover, south, a_place.xz), a_place.w);
`}    c = u_rock * a_how.y;
  } else if (c.x < 0.0) {
    v_thin = ${THIN_GLSL};
    c = tintOf(int(-c.x - 0.5), cover, south, a_place.xz) * c.y * a_how.y * inBush(kind, a_at.y);
  }
  v_at = at;
  v_out = n;
  v_color = c;
${depth ? '' : '  round_(at);\n  gateOn(at, n, v_blue, v_orange);'}
  // (Its chance its light's: each its own, 0.82 to 1.16.)
  gl_Position = v_shown.x < 1.0 && thereNow(kind, v_snow, now, clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999)) ? u_see * vec4(at, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
}`;

/** Each kind's least size and how much more at the most (thingPlaces.ts SIZED). */
const SIZED_GLSL = `const vec2 SIZED[${KINDS.length}] = vec2[${KINDS.length}](${KINDS.map((k) => `vec2(${f(SIZED[k][0])}, ${f(SIZED[k][1])})`).join(', ')});
const ivec2 PAIRS[${KINDS.length}] = ivec2[${KINDS.length}](${KINDS.map((k) => `ivec2(${PAIRS[k].join(', ')})`).join(', ')});`;
/**
 * A thing from afar, one point of the card's, from its own four numbers (thingPlaces.ts LAIN): where among its pictures the eye is, how it lies in the world and
 * on the screen, its colours now. Its light its pixels' (`SPECK_READ_GLSL`), the model's own.
 */
export const speckVs = (head: string) => `${head}
precision highp usampler2D;
precision highp usampler2DArray;
layout(location = 4) in uvec4 a_thing;
uniform vec3 u_eyeAt;
uniform float u_focal;
// A plant's leaves now, its kind's in each half of the planet, and whether it is seen now (a flower out of bloom is not: plants.ts plantLooks); with the
// world's leaves against the flora's (u_leaves, treePlacesGlsl.ts TREE_SEEN_GLSL's: canopy.ts leavesNow, its fir's).
uniform vec4 u_plantLooks[${2 * KINDS.length}];
// How far they are drawn, m; the window, px.
uniform float u_reach;
uniform vec2 u_window;
${TREE_OF_GLSL}
// The world's leaves against the flora's (canopy.ts leavesNow, its fir's).
uniform vec3 u_leaves[${EVERGREEN + 1}];
${TREE_SEEN_GLSL}
${TURF_GLSL}${ROUND_GLSL}${CORNER_GLSL}${GATE_CORNER_GLSL}
${OCTAHEDRON}
${OWN_GLSL}
${SIZED_GLSL}
flat out vec3 v_centre;
flat out vec4 v_ball;
flat out mat3 v_to;
flat out vec3 v_right;
flat out vec3 v_up;
flat out vec4 v_cell;
flat out vec2 v_lies;
flat out vec3 v_tintA;
flat out vec3 v_tintB;
flat out vec2 v_much;
flat out float v_snow;
flat out vec2 v_shown;
void main() {
  gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
  gl_PointSize = 1.0;
  v_centre = v_right = v_up = v_tintA = v_tintB = vec3(0.0);
  v_ball = v_cell = vec4(0.0);
  v_to = mat3(1.0);
  v_lies = vec2(0.0, 1.0);
  v_snow = 0.0;
  v_much = vec2(0.0);
  v_shown = vec2(0.0);
  v_air = v_shine = vec4(0.0);
  v_blue = v_orange = vec3(0.0);
  int kind = int(a_thing.y >> 24);
  vec2 sized = SIZED[kind];
  float size = sized.x + sized.y * float((a_thing.y >> 16) & 255u) / 255.0;
  vec4 ball = BALLS[kind];
  float r = ball.w * size;
  // (First roughly, its foot where it is kept: most are too small there or out of the view, whatever the land drawn there does to it.)
  vec3 about = treeAt(a_thing.xyz);
  float far = length(u_eyeAt - about);
  float spare = 2.0 * r + 0.02 * far;
  vec4 there = u_see * vec4(about, 1.0);
  if (2.0 * r * u_focal < ${f(LEAST.to)} * (far - spare) || abs(there.x) > there.w + (1.0 + 2.0 * u_focal / u_window.x) * spare || abs(there.y) > there.w + (1.0 + 2.0 * u_focal / u_window.y) * spare) return;
  vec3 own = treeTurn(a_thing.xyz);
  vec3 foot = treeSeen(a_thing.xyz);
  mat3 to = laid(kind, own.x, treeGround(a_thing.xyz));
  vec3 centre = foot + to * ball.xyz * size;
  vec3 toward = u_eyeAt - centre;
  float off = length(toward);
  toward /= off;
  float px = 2.0 * r * u_focal / max(off, 0.01);
  // Its share of the dither: from where its model gives way; as its block came; gone as it is too small to be seen, and by how far they are drawn, each a little its own.
  float gone = clamp((px - ${f(LEAST.to)}) / ${f(LEAST.from - LEAST.to)}, 0.0, 1.0) * (1.0 - clamp((off / u_reach - 0.8 - 0.14 * own.z) / 0.06, 0.0, 1.0));
  float shown = min(givenWay(kind, px), u_block[3].z * gone);
  vec4 clip = u_see * vec4(centre, 1.0);
  vec2 edge = clip.w + 2.0 * px / u_window * clip.w;
  float south = float((a_thing.z >> 29) & 1u);
  int cover = int((a_thing.z >> 24) & 31u);
  float now = warmNow(float(a_thing.w & 1023u) / ${f(WARMTH.of)} + ${f(WARMTH.from)}, float((a_thing.w >> 10) & 255u) / ${f(WARMTH.of)}, south);
  float snow = snowOn(cover, now, int((a_thing.w >> 18) & 3u));
  bool plant = PAIRS[kind].x == ${PLANT_TINT};
  vec4 look_ = plant ? u_plantLooks[kind * 2 + int(south)] : vec4(1.0);
  float chance_ = clamp((own.y - 0.82) / 0.34, 0.0, 0.999);
  if (shown <= 0.0 || clip.w <= 0.0 || any(greaterThan(abs(clip.xy), edge)) || !thereNow(kind, snow, now, chance_) || chance_ >= look_.a) return;
  // (As near as its ball's near side: its own ground never hides its foot.)
  vec4 near = u_see * vec4(centre + toward * r, 1.0);
  gl_Position = vec4(clip.xy, near.z / max(near.w, 0.01) * clip.w, clip.w);
  // (Half a pixel more round it: a pixel hardly covered shows in one of its samples alone, always the same; at the very edge, what was there was lost.)
  gl_PointSize = px + 1.0;
  // Where the eye is among its pictures; the square it is seen on, turned to the eye, in its own frame, and how that one lies on the screen.
  vec3 right, up;
  frameOf(toward, right, up);
  v_to = to;
  v_right = right * to;
  v_up = up * to;
  vec4 tip = u_see * vec4(centre + up * r, 1.0);
  vec2 lies = (tip.xy / tip.w - clip.xy / clip.w) * u_window;
  v_lies = (length(lies) < 1e-4 ? vec2(0.0, 1.0) : normalize(lies)) * (px + 1.0) / px;
  v_cell = vec4((octOf(toward * to) * 0.5 + 0.5) * ${f(FRAMES - 1)}, float(kind), clamp(log2(${f(FRAME_PX)} / max(px, 1.0)) - 0.4, 0.0, ${f(MIPS - 1)}));
  v_centre = centre;
  // (Its radius; how soft its light's edges are, the smaller the softer, but a flower's, flat; how much of a pixel it fills where it is less than one; how thick its wood is there.)
  v_ball = vec4(r, ${any(FLOWERS)} ? 0.03 : mix(0.34, 0.03, clamp((px - 4.0) / 20.0, 0.0, 1.0)), min(1.0, px * px), treeThick(a_thing.xyz));
  v_tintA = (plant ? look_.rgb * u_leaves[${EVERGREEN}] : tintOf(PAIRS[kind].x, cover, south, foot.xz)) * own.y;
  v_tintB = plant ? vec3(0.0) : tintOf(PAIRS[kind].y, cover, south, foot.xz) * own.y;
  if (rocky(kind)) {
    // (A rock: its lichens on the whole, as its model has them one by one; how much moss and dark skin its cover has.)
    vec3 grows = growsOn(cover);
    v_tintA = mix(v_tintA, vec3(0.63, 0.63, 0.5) * (0.45 + 0.6 * dot(v_tintA, vec3(0.34))), 0.12 * grows.y);
    v_much = grows.xz;
  }
  // (A plant's model wears no snow, as the trees' don't.)
  v_snow = plant ? 0.0 : snow;
  v_shown = vec2(0.0, shown);
  round_(centre);
  gateOn(centre, normalize(toward + vec3(0.0, 1.0, 0.0)), v_blue, v_orange);
}`;

/**
 * What its pixels are given, and their reading: what its three pictures nearest the eye's way show there, by how near each is (as the trees' impostors:
 * glTrees.ts impostorGlsl; one alone, a flower's head seen from a little above was gone, and each gave way to the next at once), as the model's own corners
 * would have it (glTrial.ts fs, `speck`).
 */
export const SPECK_PIXEL_GLSL = `
vec3 v_at;
vec3 v_out;
vec3 v_color;
float v_thin;
flat in vec3 v_centre;
flat in vec4 v_ball;
flat in mat3 v_to;
flat in vec3 v_right;
flat in vec3 v_up;
flat in vec4 v_cell;
flat in vec2 v_lies;
flat in vec3 v_tintA;
flat in vec3 v_tintB;
flat in vec2 v_much;
flat in float v_snow;
${MOSS_GLSL}
bool rocky(int kind) { return ${THE_ROCKS} || ${among(STONES)}; }
flat in vec2 v_shown;
precision highp sampler2DArray;
uniform sampler2DArray u_pictures;
uniform sampler2DArray u_pictureWays;
// Whether its pixels' samples are in or out by how much of them it fills (alpha to coverage); else it is in them or not.
uniform float u_smooth;
${SHOWN_GLSL}
${OCTAHEDRON}
// One picture's share: its own colours and its cover, then its surface's way (in its own frame) and how much of each of its two tints, each times its weight.
void take(vec2 cell, float w, vec3 p, inout vec4 colour, inout vec3 way, inout vec2 tints) {
  if (w <= 0.0) return;
  vec3 d = wayOf(-1.0 + 2.0 * cell / ${f(FRAMES - 1)});
  vec3 right, up;
  frameOf(d, right, up);
  vec2 f_ = vec2(dot(p, right), dot(p, up));
  if (max(abs(f_.x), abs(f_.y)) > 1.0) return;
  // (Half a texel of its size there inside its edges: none of the next picture's, nothing of its own lost to it.)
  f_ = clamp(f_, exp2(v_cell.w) / ${f(FRAME_PX)} - 1.0, 1.0 - exp2(v_cell.w) / ${f(FRAME_PX)});
  vec3 at_ = vec3((cell + 0.5 + 0.5 * f_) / ${f(FRAMES)}, v_cell.z);
  vec4 c_ = textureLod(u_pictures, at_, v_cell.w);
  if (c_.a < 0.004) return;
  vec4 s_ = textureLod(u_pictureWays, at_, v_cell.w);
  vec2 xy_ = s_.xy / c_.a * 2.0 - 1.0;
  colour += w * c_;
  way += w * c_.a * (right * xy_.x + up * xy_.y + d * sqrt(max(0.0, 1.0 - dot(xy_, xy_))));
  tints += w * s_.zw;
}
// How much of a pixel is its picture. The card gives it as many of its four samples as are nearest: so a little more or less at random, as much on the whole.
float filled_ = 1.0;
float grain_() { return fract(52.9829189 * fract(dot(gl_FragCoord.xy + 17.0, vec2(0.06711056, 0.00583715)))); }
float partly(float cover) { return cover + 0.25 * grain_() - 0.125; }`;
export const SPECK_READ_GLSL = `  if (!shownBy(v_shown)) discard;
  vec2 p_ = vec2(2.0 * gl_PointCoord.x - 1.0, 1.0 - 2.0 * gl_PointCoord.y);
  vec3 spot_ = v_right * (p_.x * v_lies.y - p_.y * v_lies.x) + v_up * dot(p_, v_lies);
  vec2 cell_ = min(floor(v_cell.xy), vec2(${f(FRAMES - 2)}));
  vec2 in_ = v_cell.xy - cell_;
  // (The three of a cell's four that lie towards the sheet's middle and away from it, up and down there: the other way, near its corners all three were seen from
  // the ground, where what is flat has gone.)
  vec2 from_ = v_cell.xy - ${f((FRAMES - 1) / 2)};
  bool turn_ = from_.x * from_.y < 0.0;
  if (turn_) in_.x = 1.0 - in_.x;
  vec2 a_ = vec2(0.0);
  vec2 b_ = in_.x > in_.y ? vec2(1.0, 0.0) : vec2(0.0, 1.0);
  vec2 d_ = vec2(1.0);
  if (turn_) {
    a_.x = 1.0 - a_.x;
    b_.x = 1.0 - b_.x;
    d_.x = 1.0 - d_.x;
  }
  vec4 c_ = vec4(0.0);
  vec3 n_ = vec3(0.0);
  vec2 t_ = vec2(0.0);
  take(cell_ + a_, 1.0 - max(in_.x, in_.y), spot_, c_, n_, t_);
  take(cell_ + b_, abs(in_.x - in_.y), spot_, c_, n_, t_);
  take(cell_ + d_, min(in_.x, in_.y), spot_, c_, n_, t_);
  filled_ = c_.a * v_ball.z;
  if (filled_ < (u_smooth > 0.5 ? 0.02 : max(grain_(), 0.02))) discard;
  int kind = int(v_cell.z + 0.5);
  // (A flower in its head's light: its stalks' ways, mixed with it, turned it from the sun.)
  v_out = v_to * (${any(FLOWERS)} ? vec3(0.0, 1.0, 0.0) : n_);
  v_at = v_centre + v_to * spot_ * v_ball.x;
  v_color = (c_.rgb + 2.0 * (t_.x * v_tintA + t_.y * v_tintB)) / c_.a;
  if (rocky(kind)) {
    // (A rock: its stone painted, times its colour here; how much light is left; how ready it is for moss there, its place in the world moved by how it lies.)
    rock_ = true;
    left_ = 2.0 * t_.x / c_.a;
    vec3 up_ = normalize(v_out);
    float ready_ = ${f(READY[1])} * t_.y / c_.a - ${f(READY[0])} + 0.82 * (up_.y - normalize(n_).y);
    // (Its dark skin on what sees the sky, as on its model: rocks/paint.ts.)
    vec3 skin_ = mix(vec3(1.0), vec3(0.62, 0.52, 0.45), v_much.y * smoothstep(-0.2, 0.5, up_.y));
    v_color = mix(2.0 * c_.rgb / c_.a * v_tintA * skin_, 0.86 * v_tintB, 0.95 * mossOn(ready_, v_much.x));
  }
  v_thin = ${THIN_GLSL};`;

/** What paints the pictures: a model seen flat along a way, over its ground alone. */
export const PICTURE_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
uniform mat4 u_view;
out vec3 v_out;
out vec3 v_color;
out vec3 v_spot;
void main() {
  v_out = a_out;
  v_color = a_color;
  v_spot = a_at;
  gl_Position = u_view * vec4(a_at, 1.0);
}`;
/**
 * Its own colours and how much of it is there; its way in the picture's frame, how much of each of its kind's two of the world's colours (PAIRS, over 2). A rock's:
 * its stone as it is painted (rocks/paint.ts), a grey stone's, over it; how much light is left in its hollows, how ready it is for moss (READY).
 */
export const PICTURE_FS = `#version 300 es
precision highp float;
precision highp int;
in vec3 v_out;
in vec3 v_color;
in vec3 v_spot;
uniform vec3 u_right;
uniform vec3 u_up;
uniform ivec2 u_pair;
// Whether it is a bush (darker low down: thingsGlsl.ts inBush).
uniform float u_bush;
// Whether it is a rock; how wide a pixel of its picture is, m.
uniform float u_rocky;
uniform float u_wide;
${ROCK_GLSL}
layout(location = 0) out vec4 o;
layout(location = 1) out vec4 o1;
void main() {
  // (What is under its ground is never seen.)
  float cut_ = rockCut(v_color.x, v_spot);
  if (v_spot.y < -0.01) discard;
  vec3 n = normalize(v_out);
  bool own = v_color.x >= 0.0;
  int which = int(-v_color.x - 0.5);
  float left = u_bush > 0.5 ? mix(0.55, 1.08, smoothstep(0.0, 0.55, v_spot.y)) : 1.0;
  if (u_rocky > 0.5) {
    vec3 bent_ = n;
    o = vec4(rockPaint(v_spot, bent_, (v_color.x - ${f(ROCK_TINT)}) / ${f(BED)}, vec3(0.5), vec3(0.0), vec4(0.0, 0.0, 0.0, v_color.z), v_color.y, 0.37, u_wide, n.y, 0.0, v_spot.y, cut_), 1.0);
    o1 = vec4(0.5 + 0.5 * dot(n, u_right), 0.5 + 0.5 * dot(n, u_up), 0.5 * v_color.y, (rockMoss_ + ${f(READY[0])}) / ${f(READY[1])});
    return;
  }
  o = vec4(own ? v_color : vec3(0.0), 1.0);
  o1 = vec4(0.5 + 0.5 * dot(n, u_right), 0.5 + 0.5 * dot(n, u_up), !own && which == u_pair.x ? 0.5 * left * v_color.y : 0.0, !own && which == u_pair.y ? 0.5 * left * v_color.y : 0.0);
}`;
