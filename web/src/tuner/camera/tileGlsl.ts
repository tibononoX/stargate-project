// A finer level's tile worked out by the graphics card (glTiles.ts; the owner's request, 2026-12-09: "Port to the graphics card now, it'll be MUCH
// better going forward"): each of its cells in one fragment, by the very rules of the processor's loop (globeMap.ts tileOf, and what it calls:
// its plates and its land's shape, its glaciers' wear, its volcanoes, volcanoes.ts; its valleys, valleys.ts valleyAt; its mouths, fans and lake
// districts, shapes.ts; its marks of deep time, marks.ts; its low coasts, its warmth and its rain): A CHANGE TO ONE IS A CHANGE TO THE OTHER, and src/tuner/camera/tileCompare.ts
// says how far apart they are. From the planet's own textures (its first level's numbers) and the tile's lists (tileLists.ts: what the processor
// follows once a tile, its rivers' trees). The card's numbers are 32 bits, the processor's 64: its angles by their chord, never an arc cosine near 0.
// (No backticks inside the shader: they would end its string.)
// Cheap to compile (the owner's Floorp, 2026-12-09: Firefox compiles on the thread that draws its canvases and keeps nothing between two loads; it
// took 7.4 s): Windows' compiler pastes every function in wherever it is called and copies out every loop it can count, so each big one is called from
// one place only, in a loop it cannot count (to N + u_zero): the land's noises all in one loop (NOISES), the fans and the mouths in one (two turns
// of main's), a mouth's ragged edge one noise chosen by its kind.
import { EDGES, PLAINS, STRAYS } from './coasts.ts';
import { BENCHES_SHOWN, CHANNELS, CRUST, DRY, JUNCTION, LAKES, LOW_COAST, SEA_OVER, SALT_LIES, SALT_SIDES, STANDS, TILE, TURN_MATRICES } from './globeMap.ts';
import { DOMES, FLOODS, GULLIES, SCABS, TERRACES } from './marks.ts';
import { ANASTOMOSING, BRAIDED, DISTRICT_SCALES, FAN_THICK, LAKE_BANKS, LAKE_CELLS, LAKE_HOLDS, MEANDERING, PLAIN, SHELF } from './shapes.ts';
import { LAID_TEXELS, PIECE_TEXELS, RECTS, RIVER_LEVELS, VOLCANO_TEXELS } from './tileLists.ts';
import { BED_FROM, HEAD, MEANDER, NARROWEST, PAST_MOUTH, RIVERS_KEPT, RIVERS_FELT, SHORE_BANK, SHORE_RISE, SWAY, THREADED, WAVES_SEEN } from './valleys.ts';
import { CRATER_SHAPE_GLSL } from './craters.ts';

/** The lists' texture is so many texels wide. */
export const LIST_WIDE = 1024;
/** Plates at most (globeMap.ts build: 16 big ones, as many small). */
export const PLATES = 32;
const f = (v: number) => (Number.isInteger(v) ? `${v}.0` : String(v));
/** A river's bed and how far its land's relief is let be, in one (valleys.ts bedPacked). */
const bedGlsl = (bed: string, calm: string) => `floor((${bed} - ${f(BED_FROM)}) * 8.0 + 0.5) * 64.0 + floor(${calm} * 63.0 + 0.5)`;
void CHANNELS;

export const TILE_VS = `#version 300 es
void main() {
  // (One triangle over it all.)
  gl_Position = vec4(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0, 0.0, 1.0);
}`;

export const TILE_FS = `#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
precision highp sampler2DArray;
// One picture a draw, its land, its water or one of its two for the land near one (u_pass): a program that writes two at once is compiled a second time at its first draw (ANGLE on
// Direct3D makes its pixel shader again for each set of pictures but the plainest: 6 s more in Floorp, measured 2026-12-09).
out vec4 o_tile;
uniform int u_pass;
// An impact crater's shape (craters.ts), for the big ones on its map (volcano below).
${CRATER_SHAPE_GLSL}

// The tile: its level, its face, which along it and down it; its level's cells a face's side; the first level's.
uniform ivec4 u_tile;
uniform float u_G;
// Nothing: what a loop's end is counted to, so that the compiler cannot copy its turns out.
uniform int u_zero;
uniform int u_size;
// The planet: its radius (km), a cell of this level (m, and radians), the step upwind (radians), a face's side (m).
uniform float u_radiusKm;
uniform float u_box;
uniform float u_cellRad;
uniform float u_step;
uniform float u_faceSide;
// How many sizes finer each noise goes (globeMap.ts Finer: warp, crust, interior, floor, worn, swell, rough, rift).
uniform int u_finer[8];
// Its land (geology.ts GlobeLand): its peaks (m), how fast its air cools (deg C a km), its salt, and what its own land noises add to theirs (globeMap.ts ownSalt).
uniform float u_peak;
uniform float u_lapse;
uniform int u_saltN;
uniform int u_own;
// The sea its land was worn down to, in its raw height (m); its tropics' edge (degrees); its last jet (degrees, under 0: none), its spin's sign.
uniform float u_level;
// Its sea against its land (globeMap.ts Standing): how high its continents' insides would stand over that sea, had nothing worn them down, m; how much higher its sea
// stands now, how much lower, m; how deep its floors are over what its plates' own would be. And how much wider its continents have spread (SPREAD).
uniform vec4 u_standing;
uniform float u_spread;
uniform float u_tropics;
uniform float u_lastJet;
uniform float u_spin;
// The way to its sun, for a world with one face for ever to it (w 1; climate.ts sunwardOf): its latitude is then how high that stands.
uniform vec4 u_sunward;
// Its ice ages: how much colder their summers, whether glaciers wore its land at all.
uniform vec2 u_ice;
// Its plates: where and how far each reaches; how each turns and whether it carries a continent.
uniform int u_plates;
uniform vec4 u_plateAt[${PLATES}];
uniform vec4 u_plateSpin[${PLATES}];
// Its lists (tileLists.ts): each river level's rectangles (face, i0, j0, w; h, where its entries begin), how many levels of streams; where its
// volcanoes, its fans and its mouths begin and how many.
uniform ivec4 u_rects[${RIVER_LEVELS * RECTS}];
uniform ivec2 u_rectsAt[${RIVER_LEVELS * RECTS}];
uniform int u_streams;
uniform ivec2 u_volcanoes;
uniform ivec2 u_fans;
uniform ivec2 u_mouths;
// A lake district's cells a face's side, each scale; its inselbergs' lattice's.
uniform int u_districtG[${DISTRICT_SCALES.length}];
uniform int u_domesG;
// The first level: its cells (height, warmth, rain, mountains); (raised, settled, lakes, surface); (salt, the belts' rain, lakes' share, district).
uniform sampler2DArray u_cells;
uniform sampler2DArray u_planeB;
uniform sampler2DArray u_planeC;
// Its marks of deep time (marks.ts): its benches (how much, from which level, to which, a bench every so many m); its loess (m), its inselbergs, its
// scablands (how much), how high its continents' insides stand (m).
uniform sampler2DArray u_planeD;
uniform sampler2DArray u_planeE;
// Its coasts and its sea's floor (globeMap.ts shelvesOf): how far down its crust's edge it is filled, its shelf's brink (m), how much steeper its front; its ocean floor's depth for its
// age (m).
uniform sampler2DArray u_planeF;
// Its warmest season at its sea by latitude, °C, every tenth of a degree from the south pole (globeMap.ts MapPlan summers).
uniform sampler2D u_summers;
uniform sampler2D u_lists;

const float PI = 3.141592653589793;
const float BIG = 1.0e30;
const mat3 TURN[${TURN_MATRICES.length}] = mat3[${TURN_MATRICES.length}](
${TURN_MATRICES.map((m) => `  mat3(${[m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]].map((v) => f(v!)).join(', ')})`).join(',\n')}
);

float smooth_(float a, float b, float v) {
  float t = clamp((v - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
vec3 unit(vec3 v) {
  float l = length(v);
  return l > 0.0 ? v / l : v;
}
// The angle between two ways (radians), by their chord: the card's arc sine made exact by a step of Newton's (its own is some 1e-4 off).
float angle(vec3 a, vec3 b) {
  float s = min(1.0, 0.5 * length(a - b));
  float t = asin(s);
  float c = cos(t);
  if (c > 0.05) t -= (sin(t) - s) / c;
  return 2.0 * t;
}
float asinExact(float s) {
  float t = asin(clamp(s, -1.0, 1.0));
  float c = cos(t);
  if (c > 0.05) t -= (sin(t) - clamp(s, -1.0, 1.0)) / c;
  return t;
}
// globeMap.ts hash3 and noise3: the same numbers.
float hash3(ivec3 i, int n) {
  uint h = (uint(i.x) * 374761393u) ^ (uint(i.y) * 668265263u) ^ (uint(i.z) * 2246822519u) ^ (uint(n) * 1274126177u);
  h = (h ^ (h >> 13)) * 1103515245u;
  return float(h ^ (h >> 16)) / 4294967296.0;
}
float noise3(vec3 p, int n) {
  ivec3 i = ivec3(floor(p));
  vec3 u = p - floor(p);
  u = u * u * (3.0 - 2.0 * u);
  float a = mix(hash3(i, n), hash3(i + ivec3(1, 0, 0), n), u.x);
  float b = mix(hash3(i + ivec3(0, 1, 0), n), hash3(i + ivec3(1, 1, 0), n), u.x);
  float c = mix(hash3(i + ivec3(0, 0, 1), n), hash3(i + ivec3(1, 0, 1), n), u.x);
  float e = mix(hash3(i + ivec3(0, 1, 1), n), hash3(i + ivec3(1, 1, 1), n), u.x);
  return mix(mix(a, b, u.y), mix(c, e, u.y), u.z);
}
// globeMap.ts fbm.
float fbm(vec3 d, float k, int octaves, int n, int finer) {
  float sum = 0.0;
  float a = 1.0;
  float all = 0.0;
  for (int i = 0; i < octaves + finer; i++) {
    vec3 p = i < octaves ? d : TURN[i % ${TURN_MATRICES.length}] * d;
    float v = noise3(vec3(p.x * k + 17.1 * float(i), p.y * k + 3.3, p.z * k - 9.7 * float(i)), n + i);
    if (i < octaves) {
      sum += a * v;
      all += a;
    } else sum += a * (v - 0.5);
    k *= 2.03;
    a *= 0.5;
  }
  return sum / all;
}
// marks.ts stepped, markHash, netAt.
float stepped(float over, float high) {
  float x = over / high;
  return high * (floor(x) + smooth_(0.75, 1.0, x - floor(x)));
}
float markHash(int c, int n) {
  uint h = ((uint(c + 1) * 0x9e3779b1u) ^ (uint(2051 + n) * 0x632be5abu)) * 0x85ebca6bu;
  return float(h) / 4294967296.0;
}
float net(float v, float from, float to) { return smooth_(from, to, 1.0 - abs(2.0 * v - 1.0)); }
float bell(float v, float width) { return exp(-(v * v) / (width * width)); }
float wedge(float edge, float crest, float steep, float gentle) { return bell(edge - crest, edge < crest ? steep : gentle); }

// The cube (globeMap.ts faceWay, wayFace, cellOf, cellAround).
vec3 faceVec(int face, float a, float b) {
  if (face == 0) return vec3(1.0, -b, -a);
  if (face == 1) return vec3(-1.0, -b, a);
  if (face == 2) return vec3(a, 1.0, b);
  if (face == 3) return vec3(a, -1.0, -b);
  if (face == 4) return vec3(a, -b, 1.0);
  return vec3(-a, -b, -1.0);
}
void wayFace(vec3 d, out int face, out vec2 st) {
  vec3 a = abs(d);
  float sc;
  float tc;
  float ma;
  if (a.x >= a.y && a.x >= a.z) {
    ma = a.x;
    tc = -d.y;
    if (d.x > 0.0) { face = 0; sc = -d.z; } else { face = 1; sc = d.z; }
  } else if (a.y >= a.z) {
    ma = a.y;
    sc = d.x;
    if (d.y > 0.0) { face = 2; tc = d.z; } else { face = 3; tc = -d.z; }
  } else {
    ma = a.z;
    tc = -d.y;
    if (d.z > 0.0) { face = 4; sc = d.x; } else { face = 5; sc = -d.x; }
  }
  st = (vec2(sc, tc) / ma + 1.0) / 2.0;
}
// The cell of a level of so many cells a side the way d is in: (i, j, face).
ivec3 cellIn(vec3 d, int size) {
  int face;
  vec2 st;
  wayFace(d, face, st);
  // (Never under 0: at a cube's corner a number over itself may come out a hair over 1 here, and a cell numbered -1 reads as nothing.)
  return ivec3(clamp(ivec2(floor(st * float(size))), ivec2(0), ivec2(size - 1)), face);
}
ivec3 around(int face, int i, int j, int size) {
  if (i >= 0 && j >= 0 && i < size && j < size) return ivec3(i, j, face);
  return cellIn(faceVec(face, (2.0 * (float(i) + 0.5)) / float(size) - 1.0, (2.0 * (float(j) + 0.5)) / float(size) - 1.0), size);
}
// A first level's numbers the way d, between its cells (globeMap.ts mapAt, oneAt).
vec4 plane(sampler2DArray tex, vec3 d) {
  int face;
  vec2 st;
  wayFace(d, face, st);
  vec2 xy = st * float(u_size) - 0.5;
  ivec2 ij = ivec2(floor(xy));
  vec2 uv = xy - floor(xy);
  vec4 a = texelFetch(tex, around(face, ij.x, ij.y, u_size), 0);
  vec4 b = texelFetch(tex, around(face, ij.x + 1, ij.y, u_size), 0);
  vec4 c = texelFetch(tex, around(face, ij.x, ij.y + 1, u_size), 0);
  vec4 e = texelFetch(tex, around(face, ij.x + 1, ij.y + 1, u_size), 0);
  return (a * (1.0 - uv.x) + b * uv.x) * (1.0 - uv.y) + (c * (1.0 - uv.x) + e * uv.x) * uv.y;
}
// How much of a lake there is the way d, its level (globeMap.ts lakeAt): its own cells' alone; how much of its sea's level.
vec3 lakeAt(vec3 d) {
  int face;
  vec2 st;
  wayFace(d, face, st);
  vec2 xy = st * float(u_size) - 0.5;
  ivec2 ij = ivec2(floor(xy));
  vec2 uv = xy - floor(xy);
  vec3 sum = vec3(0.0);
  for (int k = 0; k < 4 + u_zero; k++) {
    vec4 c = texelFetch(u_planeB, around(face, ij.x + (k & 1), ij.y + (k >> 1), u_size), 0);
    float by = ((k & 1) == 1 ? uv.x : 1.0 - uv.x) * ((k >> 1) == 1 ? uv.y : 1.0 - uv.y);
    sum += by * vec3(c.z, c.z * c.w, c.z == 0.0 && c.w >= 0.0 ? 1.0 : 0.0);
  }
  return vec3(sum.x, sum.x > 0.0 ? sum.y / sum.x : 0.0, sum.z);
}
vec4 listed(int at) { return texelFetch(u_lists, ivec2(at % ${LIST_WIDE}, at / ${LIST_WIDE}), 0); }

// The noises of a place's land, each worked out once, in one loop (main): its plates' edges' three, its crust, its continents' insides, its ocean
// floors, its old ranges, its rifts' basins; with one crust, its swells and its rough land. Each: from a radius over so much, so many sizes, its
// salt, which of the finer counts (u_finer) it goes on by.
const int NOISE_COUNT = 10;
const vec4 NOISES[NOISE_COUNT] = vec4[NOISE_COUNT](
  vec4(2.2, 3.0, 41.0, 0.0), vec4(2.2, 3.0, 42.0, 0.0), vec4(2.2, 3.0, 43.0, 0.0), vec4(2.4, 5.0, 51.0, 1.0), vec4(4.0, 3.0, 52.0, 2.0),
  vec4(6.0, 2.0, 53.0, 3.0), vec4(5.5, 2.0, 54.0, 4.0), vec4(12.0, 2.0, 55.0, 7.0), vec4(1.6, 5.0, 0.0, 5.0), vec4(5.0, 3.0, 31.0, 6.0)
);
// Which plates are round a place (globeMap.ts roundOf): the one it is on, the next two, the nearest of the other kind (-1: none); how far off each is.
void roundOf(vec3 d, float N[NOISE_COUNT], out ivec4 who, inout vec4 off) {
  vec3 w = unit(d + 0.3 * (vec3(N[0], N[1], N[2]) - 0.5));
  who = ivec4(0, 0, 0, -1);
  off = vec4(BIG);
  ivec2 kinds = ivec2(-1);
  vec2 kindsOff = vec2(BIG);
  for (int k = 0; k < u_plates; k++) {
    float o = angle(w, u_plateAt[k].xyz) - u_plateAt[k].w;
    if (o < off.x) {
      who.xyz = ivec3(k, who.x, who.y);
      off.xyz = vec3(o, off.x, off.y);
    } else if (o < off.y) {
      who.yz = ivec2(k, who.y);
      off.yz = vec2(o, off.y);
    } else if (o < off.z) {
      who.z = k;
      off.z = o;
    }
    int kind = u_plateSpin[k].w > 0.5 ? 0 : 1;
    if (o < kindsOff[kind]) {
      kinds[kind] = k;
      kindsOff[kind] = o;
    }
  }
  int other = u_plateSpin[who.x].w > 0.5 ? 1 : 0;
  who.w = kinds[other];
  off.w = kindsOff[other];
}
// How two plates move against each other at a place of the first: over 0 together, under it apart (globeMap.ts pushOf).
float pushOf(int mine, int other, vec3 d) {
  vec3 toward = u_plateAt[other].xyz - u_plateAt[mine].xyz;
  vec3 across = unit(toward - d * dot(d, toward));
  return clamp(-dot(cross(u_plateSpin[other].xyz, d) - cross(u_plateSpin[mine].xyz, d), across), -1.5, 1.5);
}
// How a continent's crust thins out towards an ocean's plate, and a trench (coasts.ts thinned, trench).
float thinned(float into, float push, float grain) {
  float parts = smooth_(0.05, 0.35, -push);
  float dives = smooth_(0.05, 0.35, push);
  float wide = ${f(EDGES.parts)} * parts + ${f(EDGES.slides)} * (1.0 - parts - dives) + ${f(EDGES.dives)} * dives;
  float middle = ${f(EDGES.ridge)} * parts + ${f(EDGES.trench)} * dives;
  return smooth_(middle - wide, middle + wide, into + ${f(STRAYS)} * grain * (1.0 - dives));
}
float trench(float over) { return bell(over, over > 0.0 ? 60.0 : 45.0); }
float brings(int plate, float grain) { return smooth_(0.3, 0.7, (u_plateSpin[plate].w > 0.5 ? ${f(CRUST.land)} : ${f(CRUST.sea)}) + grain); }
// A place's land before its sea and its volcanoes: its height (m), how mountainous (globeMap.ts shapeAt); deep: its ocean floor's depth for its age there (m).
void landAt(vec3 d, float N[NOISE_COUNT], ivec4 who, vec4 off, float deep, out float raw, out float mount) {
  if (u_plates == 0) {
    raw = u_peak * 0.7 * (N[8] - 0.5);
    mount = smooth_(0.55, 0.75, N[9]);
    return;
  }
  float own = 1.9 * (N[3] - 0.5);
  float grain = own + u_spread;
  bool mine = u_plateSpin[who.x].w > 0.5;
  float crust = (mine ? ${f(CRUST.land)} : ${f(CRUST.sea)}) + grain;
  if (who.w >= 0) {
    float into = ((off.w - off.x) / 2.0) * u_radiusKm * (mine ? 1.0 : -1.0);
    crust = ${f(CRUST.sea)} + ${f(CRUST.land - CRUST.sea)} * thinned(into, pushOf(who.x, who.w, d), own) + grain;
  }
  float continent = smooth_(0.3, 0.7, crust);
  float interior = 300.0 + 800.0 * (N[4] - 0.5);
  float floor_ = -deep - 600.0 * (N[5] - 0.5);
  float h = floor_ + (interior - floor_) * continent;
  float here = brings(who.x, grain);
  // What its two nearest edges make there, each as much as it is the nearer.
  vec2 edges = vec2((off.y - off.x) / 2.0, (off.z - off.x) / 2.0) * u_radiusKm;
  float nearer = 0.5 + 0.5 * smooth_(0.0, ${f(JUNCTION)}, edges.y - edges.x);
  float up = 0.0;
  for (int k = 0; k < 2 + u_zero; k++) {
    int with_ = k == 0 ? who.y : who.z;
    float edge = k == 0 ? edges.x : edges.y;
    float part = k == 0 ? nearer : 1.0 - nearer;
    if (part <= 0.0 || (k == 0 ? off.y : off.z) >= BIG) continue;
    float push = pushOf(who.x, with_, d);
    float there = brings(with_, grain);
    if (push > 0.05) {
      float m = min(1.0, push);
      float over = who.x < with_ ? edge : -edge;
      float both = here * there;
      float landward = here * (1.0 - there);
      float seaward = (1.0 - here) * there;
      float seas = (1.0 - here) * (1.0 - there);
      float range = m * (0.62 * bell(over, over < 0.0 ? 150.0 : 320.0) + 0.25 * bell(over - 360.0, 520.0));
      float coast = m * (landward * wedge(edge, 170.0, 110.0, 300.0) + seaward * wedge(-edge, 170.0, 110.0, 300.0));
      float arc = 0.7 * m * bell(over - 140.0, 80.0);
      up += part * (both * range + coast + seas * arc);
      h += part * (u_peak * (0.62 * both * range + 0.55 * coast) + (deep + 900.0) * 1.3 * seas * arc - 3500.0 * m * (landward * trench(edge) + seaward * trench(-edge) + seas * trench(over)));
    } else if (push < -0.05) {
      float m = min(1.0, -push);
      float basins = 0.25 + 0.75 * smooth_(0.35, 0.65, N[7]);
      float shoulder = bell(edge - 170.0, 110.0);
      h += part * continent * (-1300.0 * basins * bell(edge, 90.0) + 600.0 * shoulder) * m;
      up += part * continent * 0.3 * m * shoulder;
    }
  }
  float worn = continent * smooth_(0.82, 0.95, 1.0 - abs(2.0 * N[6] - 1.0)) * 0.35;
  raw = h + u_peak * 0.18 * worn;
  mount = min(1.0, up + worn);
}

// The land worn down towards its sea (globeMap.ts lowered).
float lowered(float h, float inside, float to) {
  if (h <= 0.0 || to >= inside) return h;
  float r = to / inside;
  float e = h - inside;
  float w = ${f(STANDS.round)} * inside;
  float low = e < 0.0 ? r * h * (1.0 + (1.0 - r) * (1.0 - h / inside)) : to + r * r * e;
  float over = e <= -w ? 0.0 : e >= w ? e : ((e + w) * (e + w)) / (4.0 * w);
  return low + (1.0 - r * r) * over + (inside - to) * smooth_(${f(STANDS.ranges[0])}, ${f(STANDS.ranges[1])}, e);
}
// How deep its sea is over its coasts' shelves and past them (coasts.ts drowned); shelf: how far down its crust's edge it is filled, its brink, how much steeper its front.
float drowned(float deep, vec3 shelf) {
  float scale = u_standing.w;
  float sunk = scale * deep;
  if (deep <= 0.0 || shelf.x < 1.0) return sunk;
  float edge = min((shelf.y * shelf.x) / (shelf.x + 2.0 * shelf.y), scale * shelf.x);
  if (deep <= shelf.x) return min(sunk, edge * pow(deep / shelf.x, 2.0 / 3.0));
  return min(max(sunk, edge), edge + max(1.5 * scale, shelf.z) * (deep - shelf.x));
}
// Its coasts' own plains (coasts.ts plainAt).
float plainAt(float h, float fill) {
  float p = ${f(PLAINS.high)} * min(1.0, fill / ${f(PLAINS.fill)});
  return p > 0.0 && h > 0.0 ? (h * (h + ${f(PLAINS.kept)} * p)) / (h + p) : h;
}
// A place's height over its sea as it stands now (globeMap.ts standsAt): made as its plates made it, lift its volcanoes' over that, to where its insides stand.
float standsAt(float made, float lift, float to, vec3 shelf) {
  float h = (made > 0.0 ? lowered(made, u_standing.x, to) : made) + lift - u_standing.y;
  return (h < 0.0 ? -drowned(-h, shelf) : plainAt(h, shelf.x)) + u_standing.z;
}

// A volcano (volcanoes.ts riseOf, roughOf; its kinds in KINDS' order: shield, giant, swell, strato, caldera, patera, seamount; then an impact crater,
// simple and complex: craters.ts, mapCraters.ts).
void volcano(int at, vec3 d, inout float rise, inout float rough, inout float raw) {
  vec4 v0 = listed(at);
  vec4 v1 = listed(at + 1);
  float wide = max(v0.w, 1.2 * u_cellRad);
  float off = angle(d, v0.xyz);
  if (off >= wide) return;
  int kind = int(v1.y + 0.5);
  if (kind >= 7) {
    float r = wide / 2.0;
    float kc = (v1.w / r) * (v1.w / r);
    float gone = r > v1.w ? 1.0 : clamp((u_cellRad / v1.w - 0.3) / 0.3, 0.0, 1.0);
    // (A hollow of its land, worn with it: added to it, not over it.)
    raw += craterSeen_(off / r, listed(at + 2).x * kc, v1.x * kc, kind == 8, gone);
    return;
  }
  float s = off / wide;
  float k = (v0.w / wide) * (v0.w / wide);
  float h;
  if (kind == 3) h = pow(1.0 - s, v1.z > 0.5 ? 1.4 : 1.8);
  else if (kind == 6) h = pow(1.0 - s, 1.3);
  else if (kind == 2 || kind == 4 || kind == 5) h = (1.0 - s * s) * (1.0 - s * s);
  else h = pow(1.0 - s * s, 1.5);
  h *= v1.x * k;
  if (v1.w > 1.5 * u_cellRad && off < v1.w) h -= listed(at + 2).x * (1.0 - pow(off / v1.w, 6.0));
  rise += h;
  float steep = kind == 3 || kind == 6 ? 0.6 : kind == 1 ? 0.35 : 0.2;
  rough = max(rough, steep * (1.0 - s * s) * min(1.0, v0.w / wide));
}

// A mouth or a fan (shapes.ts shapeAt; its kinds: fan, wave, river, tide, estuary).
float hashOf(int c, int n) {
  uint h = ((uint(c + 1) * 0x9e3779b1u) ^ (uint(2052 + n) * 0x632be5abu)) * 0x85ebca6bu;
  return float(h) / 4294967296.0;
}
float soft(float own, float box) { return max(own, 1.5 * box); }
float built(float h) { return 1.0 - smooth_(${f(SHELF / 2)}, ${f(SHELF)}, -h); }
float plain_(float h) { return 1.0 - smooth_(${f(PLAIN / 4)}, ${f(PLAIN)}, h); }
float channel(float off, float wide, float box) { return clamp((min(off + box / 2.0, wide) - max(off - box / 2.0, -wide)) / box, 0.0, 1.0); }
void shaped(int at, vec3 d, float radiusM, float box, inout float H, inout float river, inout float gravel, inout bool sea) {
  vec4 t0 = listed(at);
  vec4 t1 = listed(at + 1);
  vec4 t2 = listed(at + 2);
  vec4 t3 = listed(at + 3);
  vec3 rel = d - t0.xyz;
  float v = dot(rel, t1.xyz) * radiusM;
  float u = dot(rel, t2.xyz) * radiusM;
  float R = t1.w;
  float dist = length(vec2(u, v));
  if (dist > 1.2 * R) return;
  int kind = int(t0.w + 0.5);
  int cell = int(t3.w + 0.5);
  float wide = t3.z;
  // (Its ragged edge: one noise, its size and its salt its kind's; a tide's islands a second.)
  float size = kind == 0 ? R / 3.0 : kind == 1 ? R / 4.0 : kind == 2 ? R / 10.0 : R / 5.0;
  float rag = noise3(d * (radiusM / size), 2052 + (kind == 0 ? 1 : kind == 1 ? 2 : kind == 2 ? 3 : 4)) - 0.5;
  if (kind == 0) {
    if (v <= 0.0) return;
    float ang = atan(abs(u), v);
    float blend = (1.0 - smooth_(0.75 * R, R, dist * (1.0 + 0.3 * rag))) * (1.0 - smooth_(1.05, 1.45, ang));
    if (blend <= 0.0) return;
    H += blend * min(${f(FAN_THICK)}, t3.x * R * 0.25) * pow(max(0.0, 1.0 - dist / R), 1.5);
    gravel = max(gravel, blend * (t3.y > 0.5 ? 0.6 : 0.15));
    return;
  }
  if (kind == 1) {
    if (v < -0.1 * R) return;
    float rho = length(vec2(u / R, max(0.0, v) / (0.55 * R))) * (1.0 + 0.12 * rag);
    float land = 0.6 + 2.4 * (1.0 - min(1.0, rho));
    float blend = (1.0 - smooth_(1.02 - soft(0.1 * R, box) / R, 1.02, rho)) * built(H);
    if (blend > 0.0 && H < land) H += (land - H) * blend;
    return;
  }
  if (kind == 2) {
    vec4 t4 = listed(at + 4);
    vec4 t5 = listed(at + 5);
    int k = int(t4.x + 0.5);
    float land = -BIG;
    float weight = 0.0;
    for (int i = 0; i < k; i++) {
      float t = i == 0 ? t4.y : i == 1 ? t4.z : i == 2 ? t4.w : i == 3 ? t5.x : t5.y;
      float s = sin(t);
      float c = cos(t);
      float a = u * s + v * c;
      float perp = abs(u * c - v * s);
      float L = R * (0.7 + 0.3 * hashOf(cell, 20 + i));
      if (a < -0.05 * R || a > L) continue;
      float half_ = (R / 14.0) * (1.0 - 0.6 * (a / L)) * (1.0 + 0.4 * rag) + 2.0 * wide;
      float b = soft(0.15 * half_, box);
      float w = (1.0 - smooth_(half_ - b, half_ + b, perp)) * (1.0 - smooth_(L - b, L + b, a));
      if (w > 0.0) {
        land = max(land, 0.5 + 1.5 * (1.0 - a / L));
        weight = max(weight, w);
      }
      river = max(river, channel(perp, wide / sqrt(float(k)), box) * (a > 0.0 ? 1.0 : 0.0));
    }
    if (dist < 0.25 * R) {
      land = max(land, 2.0);
      weight = max(weight, 1.0 - smooth_(0.25 * R - soft(0.02 * R, box), 0.25 * R, dist));
    }
    if (land > H) H += (land - H) * built(H) * weight;
    return;
  }
  bool tide = kind == 3;
  float from = tide ? -0.6 * R : -R;
  float to = tide ? 0.35 * R : 0.1 * R;
  if (v < from || v > to) return;
  float half_ = R * (tide ? 0.06 + 0.34 * smooth_(from, to, v) : 0.03 + 0.2 * smooth_(from, to, v)) * (1.0 + 0.2 * rag);
  if (abs(u) > half_) return;
  float edge = 1.0 - smooth_(0.75, 1.0, abs(u) / half_);
  float e = tide ? min(0.25, 0.03 + (0.25 * soft(0.0, box)) / (0.1 * R)) : 0.0;
  float island = tide ? smooth_(0.45 - e, 0.45 + e, noise3(vec3(u / (0.1 * R) + 0.8 * (noise3(d * (radiusM / (R / 3.0)), 2057) - 0.5), v / (0.45 * R), float(cell) * 0.37), 2064)) : 0.0;
  float before = H;
  float k = plain_(before) * edge * (1.0 - island);
  if (k > 0.0) H -= max(0.0, H - (-2.0 - 8.0 * (1.0 - abs(u) / half_) * smooth_(from, 0.0, v))) * k;
  if (island > 0.0) {
    if (before < 1.2) H += (1.2 - H) * built(before) * island;
    else if (v < 0.0) H -= max(0.0, H - (1.2 + 3.0 * (1.0 - abs(u) / half_))) * plain_(before) * edge * island;
  }
  sea = H < 0.0;
}

// Its valleys (valleys.ts valleyAt, rise): the lowest they let the ground be, the nearest river.
struct Valley { float low; float bed; float off; float floor_; float wide; float phase; float side; int pattern; float stepHigh; float slope; };
// The rivers beside a place (valleys.ts besideAt): the nearest piece of each, the nearest rivers alone, in one go through the lists: how far off each's banks are, where its piece is
// in the lists, its river's number.
float nearOff_[${RIVERS_KEPT}];
ivec2 near_[${RIVERS_KEPT}];
// (The way they were looked for from, wandered aside.)
vec3 nearWay_;
void besides(int at, vec4 p0, vec4 p1, vec4 p2, vec3 d, float box) {
  if (p2.w < ${f(NARROWEST)}) return;
  float R = u_radiusKm * 1000.0;
  vec3 ab = p1.xyz - p0.xyz;
  float len2 = dot(ab, ab);
  float reach = ${f(RIVERS_FELT)} * box + p2.w * ${f(1 + 2 * SWAY)};
  vec3 md = d - (p0.xyz + p1.xyz) / 2.0;
  float far = reach / R + sqrt(len2) / 2.0;
  if (dot(md, md) > far * far) return;
  vec3 ad = d - p0.xyz;
  float along = len2 > 0.0 ? dot(ad, ab) / len2 : 0.0;
  float off = length(ad - clamp(along, 0.0, 1.0) * ab) * R;
  float banks = off - p2.w;
  if (off > reach || banks >= nearOff_[${RIVERS_KEPT - 1}]) return;
  int bits = int(listed(at + 3).x);
  int stem = (bits >> 7) & 2047;
  int was = ${RIVERS_KEPT - 1};
  for (int j = 0; j < ${RIVERS_KEPT}; j++)
    if (near_[j].y == stem) {
      if (banks >= nearOff_[j]) return;
      was = j;
      break;
    }
  int to = was;
  for (int j = ${RIVERS_KEPT - 1}; j > 0; j--) {
    if (j > was) continue;
    if (banks >= nearOff_[j - 1]) break;
    nearOff_[j] = nearOff_[j - 1];
    near_[j] = near_[j - 1];
    to = j - 1;
  }
  nearOff_[to] = banks;
  near_[to] = ivec2(at, stem);
}
// One of them as a tile keeps it (globeMap.ts NEAR), from its piece: how far off it is as it wanders, its width and how much of a river it is yet (its source: HEAD), its bed, its numbers.
vec4 riverKept(int at, vec3 d, float box, float calm) {
  float R = u_radiusKm * 1000.0;
  vec4 p0 = listed(at);
  vec4 p1 = listed(at + 1);
  vec4 p2 = listed(at + 2);
  vec4 p3 = listed(at + 3);
  // (Whole, to 2^24: half more would round it up.)
  int bits = int(p3.x);
  int pattern = bits & 15;
  vec3 ab = p1.xyz - p0.xyz;
  float len2 = dot(ab, ab);
  float length_ = sqrt(len2) * R;
  vec3 ad = d - p0.xyz;
  float along = len2 > 0.0 ? dot(ad, ab) / len2 : 0.0;
  float t = clamp(along, 0.0, 1.0);
  vec3 ov = ad - t * ab;
  vec3 left = cross(p0.xyz, ab);
  // (Before its source and past its mouth by its line gone on straight.)
  bool past = (along > 1.0 && (bits & 32) != 0) || (along < 0.0 && (bits & 16) != 0 && bits >> 19 == 0);
  float s = past ? dot(ad, left) / length(left) * R : length(ov) * R * (dot(ov, left) < 0.0 ? -1.0 : 1.0);
  if (pattern == ${MEANDERING} && (bits & 64) != 0) {
    float wave = ${f(2 * MEANDER)} * p2.w;
    float p = p3.y + (2.0 * PI * (1.0 - t) * length_) / wave;
    s -= ${f(SWAY)} * 2.0 * p2.w * smooth_(${f(WAVES_SEEN[0])}, ${f(WAVES_SEEN[1])}, wave / box) * sin(p + 0.9 * sin(p / 3.7)) * (0.75 + 0.25 * sin(p / 5.3));
  }
  float fed = float(bits >> 19) / 31.0;
  float grown = (bits & 16) != 0 ? smooth_(0.0, min(${f(HEAD)}, 0.8 * length_), t * length_) : 1.0;
  // (From its source as nothing; or, fed there, all of a river, as wide as the stream that feeds it brings.)
  float full = fed > 0.0 ? 1.0 : grown;
  float wide = fed > 0.0 ? p2.w * (fed + (1.0 - fed) * grown) : p2.w;
  if (along > 1.0 && (bits & 32) != 0) full *= 1.0 - smooth_(${f(PAST_MOUTH[0])}, ${f(PAST_MOUTH[1])}, (along - 1.0) * length_ / box);
  float threads = pattern == ${BRAIDED} && p2.w >= ${f(THREADED.braids)} ? 2.0 : pattern == ${ANASTOMOSING} && p2.w >= ${f(THREADED.branches)} ? 0.0 : 1.0;
  return vec4(floor(s * 10.0 + 0.5) / 10.0, floor(wide * 10.0 + 0.5) * 128.0 + floor(full * 127.0 + 0.5), ${bedGlsl('p0.w + (p1.w - p0.w) * t', 'calm')}, float((bits >> 7) & 2047) + 2048.0 * float(int(p3.z + 0.5) & 1023) + ((bits & 262144) != 0 ? 2097152.0 : 0.0) + 4194304.0 * threads);
}
float rise(float x, float floor_, float side, float up) {
  float y = abs(x);
  float top = floor_ + up / side;
  float g = y <= floor_ ? 0.0 : y <= top ? (side * (y - floor_) * (y - floor_)) / 2.0 : (up * up) / (2.0 * side) + up * (y - top);
  return x < 0.0 ? -g : g;
}
void valleys(ivec2 list, vec3 d, float box, float h, inout Valley o) {
  float half_ = box / 2.0;
  float R = u_radiusKm * 1000.0;
  for (int n = 0; n < list.y; n++) {
    int at = list.x + n * ${PIECE_TEXELS};
    vec4 p0 = listed(at);
    vec4 p1 = listed(at + 1);
    vec4 p2 = listed(at + 2);
    if (u_pass > 1) besides(at, p0, p1, p2, d, box);
    vec3 ab = p1.xyz - p0.xyz;
    float len2 = dot(ab, ab);
    float halfLen = sqrt(len2) / 2.0;
    float reach = (min(p2.z, max((h - min(p0.w, p1.w)) / p2.x + p2.y, p2.y + box)) + half_) / R + halfLen;
    vec3 md = d - (p0.xyz + p1.xyz) / 2.0;
    if (dot(md, md) > reach * reach) continue;
    vec3 ad = d - p0.xyz;
    float t = len2 > 0.0 ? clamp(dot(ad, ab) / len2, 0.0, 1.0) : 0.0;
    vec3 ov = ad - t * ab;
    float off = length(ov) * R;
    float bed = p0.w + (p1.w - p0.w) * t;
    float up = h - bed;
    if (up <= 0.0) continue;
    float side = max(p2.x, up / max(1.0, p2.z - p2.y));
    float low = bed + (rise(off + half_, p2.y, side, up) - rise(off - half_, p2.y, side, up)) / box;
    if (low < o.low) o.low = low;
    if (off < o.off) {
      vec4 p3 = listed(at + 3);
      o.off = off;
      o.bed = bed;
      o.floor_ = p2.y;
      o.wide = p2.w;
      o.pattern = int(p3.x) & 15;
      o.phase = (int(p3.x) & 64) != 0 ? p3.y + (2.0 * PI * (1.0 - t) * 2.0 * halfLen * R) / (${f(2 * MEANDER)} * p2.w) : 0.0;
      o.side = dot(ov, cross(p0.xyz, ab)) < 0.0 ? -1.0 : 1.0;
      o.stepHigh = p3.w;
      o.slope = side;
    }
  }
}
// The list of a river level's cell (tileLists.ts): where it begins, how many pieces.
ivec2 listOf(int level, ivec3 cell) {
  for (int r = 0; r < ${RECTS}; r++) {
    ivec4 q = u_rects[level * ${RECTS} + r];
    ivec2 e = u_rectsAt[level * ${RECTS} + r];
    if (q.w == 0) break;
    if (q.x != cell.z) continue;
    ivec2 xy = cell.xy - q.yz;
    if (xy.x < 0 || xy.y < 0 || xy.x >= q.w || xy.y >= e.x) continue;
    vec4 t = listed(e.y + xy.y * q.w + xy.x);
    return ivec2(int(t.x + 0.5), int(t.y + 0.5));
  }
  return ivec2(0);
}

// A lake district's lake by a place (shapes.ts districtLake): its middle, how far off its shore, how deep, its islands' knobs, how far it holds its land.
struct Pond { vec3 at; float off; float deep; float knob; float holds; bool here; };
Pond districtLake(vec3 d, float share, int kind, float box, float radiusM) {
  Pond o = Pond(vec3(0.0), 0.0, 0.0, 0.0, 0.0, false);
  if (share <= 0.0 || kind == 0) return o;
  float nearest = BIG;
  int face;
  vec2 st;
  wayFace(d, face, st);
  // (Metres a step of the face's ways is, here, each way: worked out, where the processor measures it.)
  vec2 ab = 2.0 * st - 1.0;
  float q = 1.0 + dot(ab, ab);
  float js = radiusM * 2.0 * sqrt(1.0 + ab.y * ab.y) / q;
  float jt = radiusM * 2.0 * sqrt(1.0 + ab.x * ab.x) / q;
  for (int k = 0; k < ${DISTRICT_SCALES.length}; k++) {
    float g = k == 0 ? ${f(DISTRICT_SCALES[0])} : k == 1 ? ${f(DISTRICT_SCALES[1])} : ${f(DISTRICT_SCALES[2])};
    if (g < 2.0 * box) break;
    int G = u_districtG[k];
    ivec2 c = ivec2(floor(st * float(G)));
    for (int dj = -1; dj <= 1; dj++)
      for (int di = -1; di <= 1; di++) {
        int i = c.x + di;
        int j = c.y + dj;
        if (i < 0 || j < 0 || i >= G || j >= G) continue;
        int id = (face * G + j) * G + i;
#define lakeHash(n) (float(((uint(id + 1) * 0x9e3779b1u) ^ (uint(2053 + 31 * k + (n)) * 0x632be5abu)) * 0x85ebca6bu) / 4294967296.0)
        if (lakeHash(0) > 2.0 * share) continue;
        float r = g * (0.15 + 0.15 * lakeHash(3));
        if (r < ${f(LAKE_CELLS)} * box) continue;
        vec2 at = vec2(float(i) + lakeHash(1), float(j) + lakeHash(2)) / float(G);
        float off = length(vec2((at.x - st.x) * js, (at.y - st.y) * jt));
        float holds = ${f(LAKE_HOLDS[0])} * r + ${f(LAKE_HOLDS[1])} * box;
        if (off > 1.3 * r + holds) continue;
        float edge = off / r + (kind == 1 ? 0.55 : 0.15) * (noise3(d * (radiusM / (0.6 * r)), 2055 + k) - 0.5);
        if (edge >= nearest || (edge - 1.0) * r >= holds) continue;
        nearest = edge;
        float deep = edge < 1.0 ? (kind == 1 ? 4.0 + 16.0 * lakeHash(4) : 1.0 + 2.0 * lakeHash(4)) * (1.0 - edge * edge) : 0.0;
        float n = kind == 1 && edge < 1.0 ? noise3(d * (radiusM / (0.25 * r)), 2063 + k) : 0.0;
        o = Pond(unit(faceVec(face, 2.0 * at.x - 1.0, 2.0 * at.y - 1.0)), (edge - 1.0) * r, deep * (1.0 - smooth_(0.7, 0.8, n)), 20.0 * max(0.0, n - 0.8), holds, true);
      }
  }
  return o;
}
// The ground by it at so high a level (shapes.ts lakeGround).
float lakeGround(Pond l, float level, float h) {
  if (l.off < 0.0) return l.knob > 0.0 ? level + l.knob : level - max(0.2, l.deep);
  float low = level + min(0.6, 0.03 * l.off) - ${f(LAKE_BANKS)} * max(0.0, l.off - 0.5 * l.holds);
  return min(level + 0.6 + ${f(LAKE_BANKS)} * l.off, max(low, h));
}

// Its inselbergs (marks.ts domesAt): how high they stand there.
float domesAt(vec3 d, float box, float radiusM) {
  if (box >= ${f(DOMES.shown)}) return 0.0;
  int face;
  vec2 st;
  wayFace(d, face, st);
  vec2 ab = 2.0 * st - 1.0;
  float q = 1.0 + dot(ab, ab);
  float js = radiusM * 2.0 * sqrt(1.0 + ab.y * ab.y) / q;
  float jt = radiusM * 2.0 * sqrt(1.0 + ab.x * ab.x) / q;
  int G = u_domesG;
  ivec2 c = ivec2(floor(st * float(G)));
  float up = 0.0;
  for (int dj = -1; dj <= 1; dj++)
    for (int di = -1; di <= 1; di++) {
      int i = c.x + di;
      int j = c.y + dj;
      if (i < 0 || j < 0 || i >= G || j >= G) continue;
      int id = (face * G + j) * G + i;
      if (markHash(id, 20) > ${f(DOMES.share)}) continue;
      float r = ${f(DOMES.least)} + ${f(DOMES.more)} * markHash(id, 23);
      float wide = max(r, 1.2 * box);
      float off = length(vec2(((float(i) + markHash(id, 21)) / float(G) - st.x) * js, ((float(j) + markHash(id, 22)) / float(G) - st.y) * jt));
      if (off >= wide) continue;
      float s = off / wide;
      up += (${f(DOMES.low)} + ${f(DOMES.high)} * markHash(id, 24)) * sqrt(1.0 - s * s) * (r / wide) * (r / wide);
    }
  return up;
}

// globeMap.ts rainUp.
float rainUp(float over, float lat) {
  if (over <= 0.0) return 1.0;
  float top = 1250.0 + 1250.0 * smooth_(u_tropics - 5.0, u_tropics + 5.0, abs(lat));
  return over < top ? 1.0 + (0.6 * over) / top : max(0.6, 1.6 - (0.5 * (over - top)) / top);
}

void main() {
  ivec2 here = ivec2(gl_FragCoord.xy);
  // (Its cells one more all round: past its face's edge, the next face's land there.)
  vec2 g = vec2(u_tile.zw * ${TILE} - 1 + here);
  vec3 own = unit(faceVec(u_tile.y, 2.0 * ((g.x + 0.5) / u_G) - 1.0, 2.0 * ((g.y + 0.5) / u_G) - 1.0));
  float radiusM = u_radiusKm * 1000.0;
  float box = u_box;
  // A lake district's lake by it: its level its ground's at its own middle (globeMap.ts tileOf), worked out first, the same way.
  // (Its planes there, read once: its salt, its belts' rain, its lakes' share.)
  vec4 C = plane(u_planeC, own);
  float share = C.z;
  Pond pond = districtLake(own, share, share > 0.0 ? int(texelFetch(u_planeC, cellIn(own, u_size), 0).w + 0.5) : 0, box, radiusM);
  float pondAt = -BIG;
  vec3 d;
  float h;
  float mount;
  float lat;
  float river;
  float gravel;
  bool sea;
  Valley valley;
  vec4 B;
  vec3 lake;
  float still;
  for (int turn_ = pond.here ? 0 : 1; turn_ < 2 + u_zero; turn_++) {
  d = turn_ == 0 ? pond.at : own;
  for (int j = 0; j < ${RIVERS_KEPT}; j++) {
    nearOff_[j] = BIG;
    near_[j] = ivec2(0);
  }
  ivec4 who = ivec4(0, 0, 0, -1);
  vec4 off = vec4(BIG);
  float N[NOISE_COUNT];
  for (int q = 0; q < NOISE_COUNT; q++) N[q] = 0.5;
  for (int q = u_plates > 0 ? 0 : 8; q < (u_plates > 0 ? 8 : NOISE_COUNT) + u_zero; q++) N[q] = fbm(d, NOISES[q].x, int(NOISES[q].y), q == 8 ? u_saltN : u_own + int(NOISES[q].z), u_finer[int(NOISES[q].w)]);
  if (u_plates > 0) roundOf(d, N, who, off);
  vec4 F = plane(u_planeF, d);
  float raw;
  landAt(d, N, who, off, F.w, raw, mount);
  // Its volcanoes stand over all the rest.
  float lift = 0.0;
  float rough = 0.0;
  for (int n = 0; n < u_volcanoes.y; n++) volcano(u_volcanoes.x + n * ${VOLCANO_TEXELS}, d, lift, rough, raw);
  lat = degrees(asinExact(u_sunward.w > 0.5 ? dot(d, u_sunward.xyz) : d.y));
  // Worn down towards its sea, or its sea's floor filled by what came off it; then worn by its glaciers, as the first level is (globeMap.ts standsAt; iceCap, worn).
  vec4 E = plane(u_planeE, d);
  h = standsAt(raw - u_level, lift, E.w, F.xyz) - lift;
  if (h > 300.0 && u_ice.y > 0.5) {
    float summer = texelFetch(u_summers, ivec2(clamp(int(floor((lat + 90.0) * 10.0 + 0.5)), 0, 1800), 0), 0).r - u_ice.x;
    float cap = max(0.0, (summer / u_lapse) * 1000.0) + 300.0;
    float cut = h > cap ? 0.75 * (h - cap) : 0.0;
    h -= cut;
    mount *= 1.0 - 0.6 * smooth_(0.0, 1500.0, cut);
  }
  // Its hollows filled by its rivers' rock; its ridges over its mean as far as its valleys go under it (valleys.ts ridgeOver).
  B = plane(u_planeB, d);
  if (B.x > 0.0) h += B.x * max(0.0, B.y - h);
  // Its loess: a mantle over its land, smoothing it, cut by steep gullies where its cells show them.
  if (E.x > 0.0 && h > 0.0) {
    mount *= 1.0 - 0.6 * smooth_(0.0, 150.0, E.x);
    h += E.x * (1.0 - (box < ${f(GULLIES.shown)} ? ${f(GULLIES.cut)} * net(noise3(d * (radiusM / ${f(GULLIES.size)}), ${GULLIES.salt}), 0.82, 0.95) : 0.0));
  }
  h += h > 0.0 ? min((300.0 + 2700.0 * min(1.0, mount)) / 2.0, min(${f(SHORE_BANK)}, ${f(SHORE_RISE)} * h) + h) : 0.0;
  // Its fans, before its rivers cut through them; then its rivers' valleys; then its mouths (two turns of one loop: the compiler pastes a mouth's
  // whole shape in wherever it is called from).
  river = 0.0;
  gravel = 0.0;
  sea = false;
  valley = Valley(BIG, 0.0, BIG, 0.0, 0.0, 0.0, 1.0, 0, 0.0, 1.0);
  for (int turn = 0; turn < 2 + u_zero; turn++) {
  ivec2 laid = turn == 0 ? u_fans : u_mouths;
  for (int n = 0; n < laid.y; n++) shaped(laid.x + n * ${LAID_TEXELS}, d, radiusM, box, h, river, gravel, sea);
  if (turn > 0) break;
  // Its rivers' valleys, the way wandered aside so that none runs straight (globeMap.ts tileSetup's warp).
// (Nine noises, three sizes each way: one after the other in a loop, the noise pasted in once.)
  vec3 aside = vec3(0.0);
  for (int i = 0; i < (box < 3000.0 ? 9 : box < 10000.0 ? 6 : 3) + u_zero; i++) {
    float k = i < 3 ? u_radiusKm / 30.0 : i < 6 ? u_radiusKm / 8.0 : u_radiusKm / 2.5;
    aside[i % 3] += (i < 3 ? 12.0 : i < 6 ? 4.0 : 1.2) * (noise3(vec3(d.x * k + float(i), d.y * k - float(i), d.z * k + 2.0 * float(i)), 2053 + i) - 0.5);
  }
  vec3 wd = unit(d + aside / u_radiusKm);
  int side = u_size;
  for (int l = 0; l <= u_streams; l++) {
    nearWay_ = wd;
    valleys(listOf(l, cellIn(wd, side)), wd, box, h, valley);
    side *= 4;
  }
  if (valley.low < h) {
    float cut = h - valley.low;
    h = valley.low;
    // Its valley's sides in steps: its terraces, the first few up from its river; a canyon's walls, all the way; where a tread is as wide as its cells,
    // and its valley has cut a step's height at least.
    float s = abs(valley.stepHigh);
    if (s > 0.0 && h > valley.bed) {
      float rel = h - valley.bed;
      float k = smooth_(0.5 * box, 1.5 * box, s / valley.slope) * smooth_(0.0, s, cut) * (valley.stepHigh > 0.0 ? 1.0 - smooth_(${f(TERRACES.steps - 1)} * s, ${f(TERRACES.steps)} * s, rel) : 1.0);
      h += k * (valley.bed + stepped(rel, s) - h);
    }
  }
  // Under a lake's water, never higher than its floor.
  // (Its surface falling away under its land at its end, and its land no lower there: globeMap.ts LAKES.)
  lake = lakeAt(d);
  still = ${f(DRY)};
  if (lake.x > 0.0) {
    h += lake.x * min(0.0, B.y - h);
    lake.y -= ${f(LAKES.by)} * (1.0 - smooth_(0.0, ${f(LAKES.falls)}, lake.x));
    h = max(h, lake.y + 2.0 - 1000.0 * smooth_(${f(LAKES.sill[0])}, ${f(LAKES.sill[1])}, lake.x));
    still = lake.y;
  }
  // (Its sea, where no lake is: held back from a hollow lower than it the same way.)
  float seas = lake.z * (1.0 - smooth_(0.0, ${f(LAKES.falls)}, lake.x));
  if (seas > 0.0) {
    float top = -${f(LAKES.by)} * (1.0 - smooth_(0.0, ${f(LAKES.falls)}, seas));
    if (seas < ${f(LAKES.sill[1])}) h = max(h, top + ${f(SEA_OVER)} - 20000.0 * smooth_(${f(LAKES.sill[0])}, ${f(LAKES.sill[1])}, seas));
    still = max(still, top);
  }
  }
  // Its benches: raised beaches, a dried lake's old shorelines, level steps between two heights.
  vec4 D = plane(u_planeD, d);
  if (D.x > 0.0) {
    vec4 own = texelFetch(u_planeD, cellIn(d, u_size), 0);
    if (own.w > 0.0 && h > own.y && h < own.z) h += smooth_(0.5, 1.0, D.x) * (1.0 - smooth_(${f(BENCHES_SHOWN[0])}, ${f(BENCHES_SHOWN[1])}, box)) * (1.0 - smooth_(0.2, 0.5, mount)) * (own.y + stepped(h - own.y, own.w) - h);
  }
  // A megaflood's scabland: bare rock, cut in dry channels.
  if (E.z > 0.0 && h > 0.0) {
    if (box < ${f(SCABS.shown)}) h -= E.z * ${f(FLOODS.deep)} * net(noise3(d * (radiusM / ${f(SCABS.size)}), ${SCABS.salt}), 0.55, 0.75);
    gravel = max(gravel, 0.7 * E.z);
  }
  h += lift;
  // Its inselbergs: domes of sound rock over its worn plain.
  if (E.y > 0.0 && h > 5.0 && !sea) h += E.y * domesAt(d, box, radiusM);
  // Its low coasts never flat at the sea's level (globeMap.ts LOW_COAST).
  float low = 1.0 - smooth_(1.5, ${f(LOW_COAST.within)}, abs(h));
  if (low > 0.0) {
    float wobble = 0.0;
    // (Its sizes one after the other in a loop: km, its number.)
    for (int i = 0; i < ${LOW_COAST.sizes.length} + u_zero; i++) {
      vec2 size = ${LOW_COAST.sizes.map(([km, n], i) => (i < LOW_COAST.sizes.length - 1 ? `i == ${i} ? vec2(${f(km)}, ${f(n)}) : ` : `vec2(${f(km)}, ${f(n)})`)).join('')};
      if (box >= size.x * 400.0) continue;
      int n = int(size.y);
      vec3 p = TURN[(n + 7) % ${TURN_MATRICES.length}] * d;
      float k = u_radiusKm / size.x;
      wobble += noise3(vec3(p.x * k + size.y, p.y * k - size.y, p.z * k), 2070 + n) - 0.5;
    }
    h += low * ${f(LOW_COAST.by)} * wobble;
  }
  mount = max(mount, rough);
  if (turn_ == 0 && h > 2.0 && !sea && lake.x <= 0.0) pondAt = floor(h + 0.5);
  }
  // (None where it would stand in the sea or in a greater lake.)
  bool ponded = pondAt > -1.0e20 && h > 2.0 && !sea && lake.x <= 0.0;
  if (ponded) h = lakeGround(pond, pondAt, h);
  // Its warmth: the first level's, cooler or warmer as it stands higher or lower; its rain: the first level's, but for its own height on a slope the
  // wind climbs (climate.ts windFrom) and on a range.
  vec4 m = plane(u_cells, d);
  float warmth = m.y + (u_lapse * (max(0.0, m.x) - max(0.0, h))) / 1000.0;
  float a = abs(lat);
  float from = a < u_tropics || u_lastJet < 0.0 || a > u_lastJet + 10.0 ? u_spin : -u_spin;
  vec3 east = unit(cross(vec3(0.0, 1.0, 0.0), d));
  // (On a world locked to its sun, the wind from its night: climate.ts windAt.)
  vec3 windward = u_sunward.w > 0.5 ? unit(d * dot(d, u_sunward.xyz) - u_sunward.xyz) : east * from;
  float upwind = max(0.0, plane(u_cells, unit(d + windward * u_step)).x);
#define climb(high) ((high) > 0.0 ? clamp(((high) - upwind) / 1500.0, 0.0, 2.0) : 0.0)
  float rain = (m.z + C.y * 0.3 * (climb(h) - climb(m.x))) * (rainUp(h, lat) / rainUp(m.x, lat));
  // (As the processor rounds them.)
  vec4 land = vec4(floor(h * 10.0 + 0.5) / 10.0, floor(warmth * 10.0 + 0.5) / 10.0, floor(max(0.0, rain) * 1000.0 + 0.5) / 1000.0, floor(mount * 1000.0 + 0.5) / 1000.0);

  // Its water: its sea's or its lake's surface, the river that covers so much of it by its pattern, its salt, its gravel.
  float surface = sea ? 0.0 : floor((ponded ? pondAt : still) + 0.5);
  float W = valley.wide;
  float stream = 0.0;
  if (valley.pattern == ${MEANDERING}) {
    float p = valley.phase;
    float bend = sin(p + 0.9 * sin(p / 3.7)) * (0.75 + 0.25 * sin(p / 5.3));
    stream = channel(valley.side * valley.off - ${f(SWAY)} * 2.0 * W * bend, W, box);
  } else if (valley.pattern == ${BRAIDED}) {
    float bed = channel(valley.off, 2.5 * W, box);
    stream = 0.4 * bed;
    gravel = max(gravel, 0.6 * bed);
  } else if (valley.pattern == ${ANASTOMOSING}) stream = 0.5 * channel(valley.off, 2.0 * W, box);
  else stream = channel(valley.off, W, box);
  if (ponded && pond.off < 0.0) stream = 0.0;
  float salt = C.x > 0.0 ? C.x * (${f(1 - SALT_SIDES.share)} * (1.0 - smooth_(${f(SALT_LIES[0])}, ${f(SALT_LIES[1])}, h - m.x)) + ${f(SALT_SIDES.share)} * (1.0 - smooth_(${f(SALT_SIDES.high[0])}, ${f(SALT_SIDES.high[1])}, h - m.x))) : C.x;
  vec4 water = vec4(surface, floor(max(stream, river) * 1000.0 + 0.5) / 1000.0, floor(salt * 1000.0 + 0.5) / 1000.0, floor(gravel * 1000.0 + 0.5) / 1000.0);
  // Its rivers for the land near one (globeMap.ts NEAR, valleys.ts besideAt): the nearest of those that have not ended before it, one a draw; how far its land's relief is let be.
  if (u_pass > 1) {
    float calm = lake.x > 0.0 ? 0.0 : ponded ? smooth_(0.0, pond.holds - ${f(LAKE_HOLDS[1])} * box, pond.off) : 1.0;
    ivec2 it = near_[u_pass - 2];
    o_tile = it.y == 0 ? vec4(${f(RIVERS_FELT)} * box, 0.0, ${bedGlsl('0.0', 'calm')}, 0.0) : riverKept(it.x, nearWay_, box, calm);
    return;
  }
  o_tile = u_pass == 0 ? land : water;
}`;
