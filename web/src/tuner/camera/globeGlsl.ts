// The planet as the shaders have it (globe.ts has the same land, from its map: globeMap.ts): its seas, its climates and mountains at a place, what the light of its hour is there, its clouds from above,
// its air from anywhere to anywhere. Used by the far land (glTrial.ts) and by the sky's shader, which draws all of it that is beyond (glSky360.ts): one look, one land.
// Everything in radii of the planet but where it says m. Each noise goes to its mean as it gets smaller than a pixel: nothing shimmers. After TURF_GLSL (`same`).
import { TABLE } from './air.ts';
import { HOME, MIDS, RADIUS } from './globe.ts';
import { FACE, LEVELS, TILE, TILE_SIDE, WARP } from './globeMap.ts';
import { FULL, NONE, SLOTS } from './lod.ts';
import { OWN_AT } from './land.ts';
import { midShift } from './place.ts';

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/** The rows of the day's table (world.ts `dayTable`): the sun from 20 degrees down to overhead. */
export const DAY = { wide: 128, low: -20, high: 90 } as const;

/**
 * The gate's own climate (globe.ts Planet `here`, land.ts `here`: the same): its summer's warmth at its ground, °C, its rain, m a year, how fast its air
 * cools with height, °C a m; and what grows by it so high over its ground (land.ts woodyAt, grassyAt).
 */
export const HERE_GLSL = `uniform vec4 u_here;
float summerHere(float high) { return u_here.x - u_here.z * high; }
float wetHere(float high) { return smoothstep(1.0, 2.6, u_here.y / u_here.w) * smoothstep(7.0, 10.0, summerHere(high)); }
float grassyHere(float high) { return smoothstep(0.35, 1.3, u_here.y / u_here.w) * smoothstep(3.0, 7.0, summerHere(high)); }`;
/**
 * The land's own rules as the shaders have them (globe.ts, land.ts: the same): its noises, its map read aside, its rolling land, how cut it is, its hills
 * and ranges. Shared by GLOBE_GLSL and the terrain's height maker (terrainGlsl.ts). After TURF_GLSL (`same`).
 */
export const LAND_GLSL = `
// Its sea, m over the gate's ground (under it: less than 0); its ranges' crests against the trial's; how fast its air cools with height, °C a m.
uniform vec3 u_land;
const float R_ = ${f(RADIUS)};
float one3(ivec3 i, int n) {
  uint h = (uint(i.x) * 374761393u) ^ (uint(i.y) * 668265263u) ^ (uint(i.z) * 2246822519u) ^ (uint(n) * 1274126177u);
  h = (h ^ (h >> 13)) * 1103515245u;
  return float(h ^ (h >> 16)) / 4294967296.0;
}
float same3(vec3 p, int n) {
  // (One floor for the cell and the place in it: the card's fract() and floor() could disagree on a point all but on a cell's edge, and the noise
  // jumped a whole cell there: the map read 110 km aside, the owner's spikes, 2026-12-10.)
  vec3 cell = floor(p);
  ivec3 i = ivec3(cell);
  vec3 f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  vec4 a = vec4(one3(i, n), one3(i + ivec3(1, 0, 0), n), one3(i + ivec3(0, 1, 0), n), one3(i + ivec3(1, 1, 0), n));
  vec4 b = vec4(one3(i + ivec3(0, 0, 1), n), one3(i + ivec3(1, 0, 1), n), one3(i + ivec3(0, 1, 1), n), one3(i + ivec3(1, 1, 1), n));
  a = mix(a, b, f.z);
  return mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y);
}
// Turned as little as takes the way a to the way b.
vec3 carried(vec3 v, vec3 a, vec3 b) { return v - (a + b) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v); }
// The flat land's place (m) the way d, and back.
vec2 flatAt(vec3 d) { float r = length(d.xz); return r < 1e-7 ? vec2(0.0) : d.xz / r * atan(r, d.y) * R_; }
vec3 wayTo(vec2 p) { float r = length(p); return r < 0.01 ? vec3(0.0, 1.0, 0.0) : vec3(p.x / r * sin(r / R_), cos(r / R_), p.y / r * sin(r / R_)); }
// How much a noise of that size is smaller than a pixel.
float lost(float px, float size) { return smoothstep(0.22, 0.8, px / size); }
float lod(vec2 p, float size, int n, float px) { float k = lost(px, size); return k >= 1.0 ? 0.5 : mix(same(p / size, n), 0.5, k); }
float ridged(vec2 p, float size, int n, float px) { float k = lost(px, size); return k >= 1.0 ? 0.64 : mix(1.0 - abs(2.0 * same(p / size, n) - 1.0), 0.64, k); }
// Its map read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight (globeMap.ts aside); q in the map's frame.
vec3 asideOf(vec3 q) {
  vec3 k = q * ${f(RADIUS / WARP.size)};
  vec3 aside = vec3(same3(k, 72), same3(k + 7.0, 73), same3(k + 15.0, 74)) - 0.5;
  return normalize(q + ${f(WARP.by)} * aside);
}
// Its rolling uplands and lowlands over some tens of km, m (globe.ts midAt); over: how high over the sea the map has it there; px: a pixel there, m.
float midAt(vec3 d, float px, float over) {
  float sum = 0.0;
  float k = ${f(RADIUS / 80_000)};
  float a = 700.0;
  for (int i = 0; i < ${MIDS}; i++) {
    float gone = lost(px, R_ / k);
    if (gone >= 1.0) break;
    sum += a * (same3(d * k + vec3(${midShift(RADIUS).map(f).join(', ')}), 60 + i) - 0.5) * (1.0 - gone);
    k *= 2.1;
    a *= 0.5;
  }
  return sum;
}
float homeAt(vec2 p) { return 1.0 - smoothstep(${f(HOME[0])}, ${f(HOME[1])}, length(p)); }
// How much the land the way d is cut into hills and valleys, 0 to 1 (globe.ts ruggedAt); m: its map there.
float ruggedAt(vec3 d, vec4 m) { return min(1.0, smoothstep(0.42, 0.68, same3(d * ${f(RADIUS / 350_000)} + 4.4, 76)) + 0.5 * smoothstep(500.0, 2000.0, m.x)); }
// land.ts farHeight but how high its map has it (overAt), m; land: how mountainous it is there (its map's), how cut into hills (ruggedAt). Nothing
// made for the gate (docs/TERRAIN_PLAN.md phase 6).
// The same, its hills faded by a size of their own (a pixel's, three times over, as the land is shaded; the terrain's height maker its spacing's,
// terrainGlsl.ts GEOMETRY).
float highOf(vec2 p, vec2 land, float px, float hills) {
  // (Where in its pattern the gate stands: land.ts OWN_AT.)
  p += vec2(${f(OWN_AT[0])}, ${f(OWN_AT[1])});
  float relief = 0.45 + 0.55 * smoothstep(0.0, 0.6, land.x);
  float h = relief * (400.0 * (lod(p, 1900.0, 11, hills) - 0.34) + 120.0 * (lod(p, 620.0, 12, hills) - 0.5) + 34.0 * (lod(p, 210.0, 13, hills) - 0.5));
  float up = land.x;
  float cut = land.y;
  if (up <= 0.0 && cut <= 0.0) return h;
  vec2 q = p + 2600.0 * (vec2(lod(p, 3900.0, 18, px), lod(p, 3900.0, 19, px)) - 0.5);
  // Uplands cut by their valleys: hill country, dissected plateaus.
  h += cut * 420.0 * (0.6 * ridged(q, 9000.0, 23, px) + 0.4 * ridged(q, 3700.0, 24, px) - 0.64);
  if (up <= 0.0) return h;
  float r = ridged(q, 5200.0, 14, px);
  float s = ridged(q, 2100.0, 15, px);
  return h + up * 2500.0 * (0.17 + 0.38 * r * r + 0.25 * (0.3 + 0.7 * r) * s + 0.14 * (0.2 + 0.8 * s) * ridged(q, 860.0, 16, px) + 0.06 * ridged(p, 340.0, 17, px));
}
float highAt(vec2 p, vec2 land, float px) { return highOf(p, land, px, 3.0 * px); }
`;
export const GLOBE_GLSL = `
// How much of the planet's own drawing is seen; how high the eye is; its exposure; how much as from space.
uniform vec4 u_globe;
// Whether the sky draws the land under it from high up (1), or the planet terrain does (0: docs/PLANET_TERRAIN_PLAN.md phase 4).
uniform float u_flatLand;
// The land's right, up and back under the eye, as the planet has them; the sun there.
uniform mat3 u_frame;
uniform vec3 u_sunAt;
// How fast the air and the dust thin out, where it ends; how much its clouds show from above.
uniform vec4 u_airs;
uniform vec3 u_gasScatters;
uniform vec3 u_dustScatters;
uniform vec3 u_gasTakes;
uniform vec3 u_dustTakes;
uniform vec3 u_star;
// Its clouds: how much of the sky they cover, how far they have drifted.
uniform vec2 u_cloudy;
uniform sampler2D u_through;
uniform sampler2D u_day;
// Its map (globeMap.ts): its height over its sea (m), its warmth (°C), its rain (m a year), how mountainous it is; the way from the gate's land to it.
uniform samplerCube u_map;
uniform mat3 u_toMap;
// Its water as it is drawn (globeMap.ts wet), the first level's and its tiles': the surface of its sea or lake there (m over the sea; far under any
// ground where there is none), how much of it a river covers, its salt.
uniform samplerCube u_water;
// Its climate (globeMap.ts GlobeMap.climate, climate.ts CLIMATE): its seasons' swing, its rain's season, its driest moment; the first level's only.
uniform samplerCube u_climate;
uniform highp sampler2DArray u_waterTiles;
// Its finer levels round where one is (lod.ts): their tiles; which is where in each level (0: none; else its slot and one), how far each has faded in;
// where they are finest, as the map has it; each level's reach there (radii; 0: none) and how much of it shows from so high.
uniform highp sampler2DArray u_tiles;
uniform highp usampler2DArray u_where;
// (Four slots to a vector: an array of floats takes a vector each, of the few a shader is sure to have.)
uniform vec4 u_fade[${SLOTS / 4}];
uniform vec3 u_mapFocus;
uniform vec4 u_levelReach;
uniform vec4 u_levelSeen;
${HERE_GLSL}
${LAND_GLSL}
// Its map the way d (globe.ts mapHere): read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight; its finer levels
// over it round where one is, each within its reach, as lod.ts Lod.at has them; its water there in w, read the same way.
vec4 mapAt(vec3 d, out vec4 w) {
  vec3 q = asideOf(u_toMap * d);
  vec4 m = textureLod(u_map, q, 0.0);
  w = textureLod(u_water, q, 0.0);
  float off = length(q - u_mapFocus);
  if (u_levelReach.x <= 0.0 || off >= ${f(NONE)} * u_levelReach.x) return m;
  // (Which face of the cube it is on, where on it: globeMap.ts wayFace.)
  vec3 a = abs(q);
  int face;
  vec2 st;
  if (a.x >= a.y && a.x >= a.z) {
    face = q.x > 0.0 ? 0 : 1;
    st = vec2(q.x > 0.0 ? -q.z : q.z, -q.y) / a.x;
  } else if (a.y >= a.z) {
    face = q.y > 0.0 ? 2 : 3;
    st = vec2(q.x, q.y > 0.0 ? q.z : -q.z) / a.y;
  } else {
    face = q.z > 0.0 ? 4 : 5;
    st = vec2(q.z > 0.0 ? q.x : -q.x, -q.y) / a.z;
  }
  st = st * 0.5 + 0.5;
  for (int l = 0; l < ${LEVELS}; l++) {
    float r = u_levelReach[l];
    float w_ = r > 0.0 ? (1.0 - smoothstep(${f(FULL)} * r, ${f(NONE)} * r, off)) * u_levelSeen[l] : 0.0;
    if (w_ <= 0.0) break;
    float size = ${f(FACE)} * exp2(2.0 * float(l + 1));
    // (To its face's very edge: a tile's cells one more all round are the next face's there, lod.ts Lod.at.)
    vec2 x = st * size - 0.5;
    ivec2 tile = clamp(ivec2(floor(x / ${f(TILE)})), ivec2(0), ivec2(int(size) / ${TILE} - 1));
    uint slot = texelFetch(u_where, ivec3(tile, l * 6 + face), 0).r;
    if (slot == 0u) continue;
    vec2 at = x - vec2(tile) * ${f(TILE)} + 1.0;
    vec3 st3 = vec3((at + 0.5) / ${f(TILE_SIDE)}, float(slot - 1u));
    int s_ = int(slot) - 1;
    float k = w_ * u_fade[s_ >> 2][s_ & 3];
    m = mix(m, textureLod(u_tiles, st3, 0.0), k);
    w = mix(w, textureLod(u_waterTiles, st3, 0.0), k);
  }
  return m;
}
// How high over the gate's ground its map has it the way d, at the flat place p, m (the rest of land.ts farHeight).
float overAt(vec3 d, vec2 p, vec4 m, float px) { return m.x + u_land.x + midAt(d, px, m.x); }
// How much of it the sun leaves so high up, at that height of it (its sine).
vec3 sunThrough(float high, float sun) {
  vec2 at = vec2(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / u_airs.z, 0.0, 1.0)));
  return textureLod(u_through, (at * vec2(${TABLE.sun - 1}.0, ${TABLE.high - 1}.0) + 0.5) / vec2(${TABLE.sun}.0, ${TABLE.high}.0), 0.0).rgb;
}
// The light on level ground at that height of the sun: as the 2D scene lights its land, for an eye used to it; from space, with no such eye.
vec3 dayAt(float sun) {
  float a = clamp((degrees(asin(clamp(sun, -1.0, 1.0))) - ${f(DAY.low)}) / ${f(DAY.high - DAY.low)}, 0.0, 1.0) * ${DAY.wide - 1}.0 + 0.5;
  return mix(textureLod(u_day, vec2(a / ${DAY.wide}.0, 0.25), 0.0).rgb, textureLod(u_day, vec2(a / ${DAY.wide}.0, 0.75), 0.0).rgb, u_globe.w);
}
// What it is made of the way d, at the flat place p, so high (m, over the gate's ground), on ground facing n, m its map there: its colour; a: how much of it is
// sea. Its biomes in a few flat tones (docs/TERRAIN_RULES.md 5.1, quickly): by its warmth there, its rain and its climate (Köppen's thresholds, 4.8:
// its seasons, its rain over its dry edge, its driest month), ice, tundra, taiga, woods and meadows, steppe, savanna, jungle, desert; bare rock and
// snow up its mountains. The gate's country as the far land has it. (The star system viewer names them by these same thresholds,
// biomes.ts biomeAt, and the 3D planet viewer's From space paints them by these same rules, system/surface.ts: a change to one is a change to the other.)
vec4 groundAt(vec3 d, vec2 p, float high, vec3 n, float px, float home, vec4 m, vec4 w) {
  float wild = 1.0 - home;
  // Its sea and its lakes: wherever the ground lies under their surface (docs/TERRAIN_PLAN.md phase 5): the sea's (its surface 0, its level) as it is
  // drawn; a lake's, or none (its surface far under any ground), as its map has it, under the noise drawn over it.
  float surface = w.x + u_land.x;
  float lakes = smoothstep(1.0, 3.0, abs(w.x));
  float sea = mix(1.0 - smoothstep(-1.0, 1.0, (high - surface) / (4.0 + 0.05 * px)), 1.0 - smoothstep(-1.0, 1.0, (m.x - w.x) / (1.0 + 0.01 * px)), lakes);
  // Its warmth there over the year: its place's on the map, cooler as it stands higher than the map has it, its borders never the map's cells; its rain.
  float warm = m.y - u_land.z * (high - m.x - u_land.x) + wild * 3.0 * (mix(same3(d * ${f(RADIUS / 150_000)} + 3.1, 70), 0.5, lost(px, 150000.0)) - 0.5);
  float rain = mix(m.z * (1.0 + wild * 0.9 * (mix(same3(d * ${f(RADIUS / 90_000)} + 8.7, 71), 0.5, lost(px, 90000.0)) - 0.5)), u_here.y, home);
  // Its climate there (climate.ts, its first level's): half its year's swing, what its rain's season adds to its dry edge, its driest moment. Its
  // summer's warmth (what trees, snow and sea ice go by), its coldest season's; its rain over Köppen's dry edge. The gate's country by the gate's own.
  vec4 k = textureLod(u_climate, u_toMap * d, 0.0);
  float summer = mix(warm + k.x, summerHere(high), home);
  float winter = warm - k.x;
  float wets = rain / mix(max(0.02, 0.02 * warm + k.y), u_here.w, home);
  float broad = broadAt(p, px);
  float country = 0.6 * lod(p, 26000.0, 97, px) + 0.4 * lod(p, 7300.0, 98, px);
  // Woods where it rains enough, none where it is too cold for trees.
  float wet = smoothstep(1.0, 2.6, wets + 0.4 * (country - 0.5)) * smoothstep(7.0, 10.0, summer);
  // (The gate's country's: the near land's own, turf.ts woodsAt.)
  float woods = mix(smoothstep(-1.0, 1.0, (broad - (0.98 - wet * 0.85 + 0.5 * (country - 0.5))) / (0.03 + 0.1 * lost(px, 420.0))), woodsAt(p, px, 0.03), home) * mix(1.0, wetHere(high), home);
  float tops = mix(noise(p / 60.0 + 2.0), 0.5, lost(px, 60.0));
  float hot = wild * smoothstep(13.0, 23.0, warm);
  float cold = wild * smoothstep(2.0, -7.0, warm);
  // Desert under half its dry edge.
  float dry = wild * smoothstep(0.62, 0.4, wets + 0.15 * (country - 0.5));
  // Tropical where its coldest season stays over 18 °C: jungle where even its driest month is wet enough (Köppen's A), else savanna.
  float jungle = smoothstep(14.0, 20.0, winter) * smoothstep(-15.0, 15.0, rain * k.z * 1000.0 / 12.0 - min(60.0, 100.0 - 40.0 * rain));
  // Meadows; steppe as it dries, savanna's ochre where it is hot and dry for a season, tundra's browns in the cold.
  vec3 grass = mix(mix(u_grass * vec3(0.8, 0.9, 0.78), u_grass, 0.5), u_grass * mix(vec3(0.82, 0.95, 0.8), vec3(1.14, 1.02, 0.76), smoothstep(1.8, 0.7, wets)), wild);
  grass = mix(grass, vec3(0.6, 0.53, 0.3), hot * (1.0 - jungle) * smoothstep(3.0, 1.2, wets) * 0.75);
  grass = mix(grass, vec3(0.5, 0.47, 0.36), wild * smoothstep(10.0, 6.0, summer));
  vec3 sand = mix(vec3(0.58, 0.54, 0.46), mix(vec3(0.78, 0.64, 0.42), vec3(0.68, 0.45, 0.28), smoothstep(0.35, 0.7, country)), smoothstep(2.0, 16.0, warm));
  // Woods: the taiga's dark blue-greens in the cold, the jungle's deep ones where it is hot and wet.
  vec3 leaf = u_leaf * (0.94 + 0.14 * smoothstep(0.4, 0.6, tops)) * mix(vec3(1.0), vec3(0.72, 0.86, 0.84), cold) * mix(vec3(1.0), vec3(0.7, 0.95, 0.62), hot * jungle);
  // (Seen from afar the meadows are hardly paler than the woods: where a pixel is some hundreds of metres, by what it is, not by the eye's height.)
  grass = mix(grass, leaf * 1.25, 0.45 * smoothstep(30.0, 300.0, px) * (1.0 - dry));
  vec3 c = mix(mix(grass, leaf, woods * (1.0 - dry)), sand, dry);
  float rough = 260.0 * (mix(noise(p / 900.0), 0.5, lost(px, 900.0)) - 0.5) + 120.0 * (mix(noise(p / 230.0 + 5.0), 0.5, lost(px, 230.0)) - 0.5);
  float soft = 14.0 + 0.5 * px;
  // Bare rock over the trees and on what is too steep for soil, snow over the snow line: by its warmth there (the gate's country by its own).
  float steep = smoothstep(-0.02, 0.02, 0.74 - n.y + 0.00012 * (high - 300.0));
  float bare = max(smoothstep(-1.0, 1.0, (4.0 - summer + 0.006 * rough) / (0.1 + 0.004 * soft)), steep);
  c = mix(c, mix(u_rock, sand * 0.8, 0.6 * dry), bare);
  float ice = smoothstep(-1.0, 1.0, (-1.0 - summer - 5.0 * max(0.0, 0.78 - n.y) + 0.005 * rough) / (0.1 + 0.004 * soft));
  c = mix(c, u_snow, ice);
  // Bare gravel: a braided river's bed, a dry fan (docs/TERRAIN_PLAN.md phase 7).
  c = mix(c, mix(vec3(0.6, 0.57, 0.5), sand, 0.35 * dry), clamp(w.w, 0.0, 1.0));
  // A salt lake's white shores and its flats, where the water has gone.
  float salt = clamp(w.z, 0.0, 1.0);
  c = mix(c, vec3(0.88, 0.86, 0.8), 0.85 * salt * smoothstep(0.35, 0.9, salt));
  // Its loess (its water's third number under 0: marks.ts): a pale yellow-brown silt, most where little grows on it.
  c = mix(c, vec3(0.72, 0.64, 0.44), 0.5 * clamp(-w.z, 0.0, 1.0) * (1.0 - 0.6 * woods * (1.0 - dry)) * (1.0 - ice));
  // The sea and the lakes: paler over their shallows, a salt lake's paler and greener; frozen where it is cold all year.
  float under = mix(high - surface, m.x - w.x, lakes);
  vec3 water = mix(vec3(0.025, 0.085, 0.17), vec3(0.06, 0.24, 0.29), smoothstep(-600.0, 0.0, under));
  water = mix(water, vec3(0.2, 0.46, 0.48), 0.7 * salt);
  // Its rivers, as wide as they are: over a pixel wider than them, so much of it. Its ice where its water's summer stays under freezing (the map's
  // warmth over water is its surface's: never colder for its depth), its shallows a little sooner.
  float river = clamp(w.y, 0.0, 1.0) * (1.0 - sea);
  float floes = smoothstep(2.0, -1.0, summer - 1.5 * smoothstep(-300.0, 0.0, under) + 3.0 * (country - 0.5));
  vec3 still = mix(water, u_snow, floes);
  c = mix(c, mix(vec3(0.06, 0.16, 0.24), u_snow, floes), river);
  return vec4(mix(c, still, sea), (sea + river) * (1.0 - floes));
}
// Its clouds the way d, 0 to 1 and more: drifting, in broad swirls, in bands by the latitude.
float cloudAt(vec3 d, float px, int sizes) {
  float lat = (u_toMap * d).y;
  vec3 q = d + 0.1 * (vec3(same3(d * 3.1 + u_cloudy.y, 101), same3(d * 3.1 + 7.0, 102), same3(d * 3.1 + 15.0 - u_cloudy.y, 103)) - 0.5);
  q += 0.045 * (vec3(same3(q * 9.0, 121), same3(q * 9.0 + 7.0, 122), same3(q * 9.0 + 15.0, 123)) - 0.5);
  float bands = 0.07 * cos(lat * 9.0) + 0.05 * smoothstep(0.75, 0.95, abs(lat));
  float norm = 1.4706 * (1.0 - pow(0.66, float(sizes)));
  // (Where it is a cloud's edge, before all is added up.)
  float edge = (0.67 - 0.3 * u_cloudy.x - bands) * norm;
  float sum = 0.0;
  float k = 5.0;
  float a = 0.5;
  for (int i = 0; i < sizes; i++) {
    float gone = lost(px, R_ / k);
    float rest = a * (1.0 - pow(0.66, float(sizes - i))) / 0.34;
    // (What is smaller than a pixel is its mean.)
    if (gone >= 1.0) {
      sum += 0.5 * rest;
      break;
    }
    // (Clear sky, or the thick of a cloud, whatever the smaller sizes would add: no more of them.)
    if (i >= 3 && (sum + rest < edge - 0.01 || sum > edge + 0.2 * norm)) {
      sum += 0.5 * rest;
      break;
    }
    sum += a * mix(same3(q * k + u_cloudy.y * (1.0 + 0.3 * float(i)), 104 + i), 0.5, gone);
    q += 0.35 / k * (sum - 0.3);
    k *= 2.3;
    a *= 0.66;
  }
  // (As much whatever the sizes worked out.)
  return (sum / norm - 0.67 + 0.3 * u_cloudy.x + bands) * 15.0;
}
// The ground or the sea the way d as it is lit: n as the land lies there, sun the sun as that has it; look: the way to the eye from there.
vec3 litGround(vec3 d, vec2 p, float high, vec3 n, float px, float home, vec4 m, vec4 w, vec3 sun, vec3 look) {
  vec4 g = groundAt(d, p, high, n, px, home, m, w);
  n = normalize(mix(n, vec3(0.0, 1.0, 0.0), g.a));
  // (Level ground has the light as it is; a low sun brings out every slope.)
  float share = mix(0.5, 0.82, u_globe.w) * smoothstep(-0.02, 0.08, sun.y);
  vec3 day = dayAt(sun.y);
  float shade = u_airs.w > 0.0 ? 1.0 - 0.6 * u_airs.w * smoothstep(0.0, 1.0, cloudAt(normalize(d + (u_sunAt - d * dot(u_sunAt, d)) * 0.0005 / max(0.25, sun.y)), max(px, 2500.0), 4)) : 1.0;
  vec3 c = g.rgb * day * (1.0 - share + share * shade * clamp(max(0.0, dot(n, sun)) / max(0.22, sun.y), 0.0, 1.9));
  // The sun in the sea.
  if (g.a > 0.0 && sun.y > -0.02) {
    float shine = max(0.0, dot(normalize(look + sun), vec3(0.0, 1.0, 0.0)));
    c += g.a * shade * sunThrough(0.0, sun.y) * (0.5 * pow(shine, 90.0) + 0.5 * pow(shine, 900.0)) * smoothstep(-0.02, 0.1, sun.y);
  }
  return c;
}
// The clouds over the way d: their colour, how much they hide.
vec4 litClouds(vec3 d, float px) {
  float thick = cloudAt(d, px, 9);
  if (thick <= 0.0) return vec4(0.0);
  float sun = dot(d, u_sunAt);
  // (Lit where they face the sun, the side away from it greyer.)
  float ahead = cloudAt(normalize(d + (u_sunAt - d * sun) * max(0.0006, 1.5 * px / R_)), max(px, 1500.0), 5);
  float faces = clamp(0.5 + 0.3 * (thick - ahead), 0.0, 1.0);
  vec3 c = dayAt(sun) * mix(0.66, 1.0, mix(1.0, faces, 0.45 + 0.55 * smoothstep(0.9, 0.1, sun))) * vec3(0.96, 0.975, 1.0);
  // (Crisp edges, thin there; whiter and thicker further in.)
  return vec4(c * (0.9 + 0.1 * smoothstep(0.3, 2.2, thick)), 0.5 * smoothstep(0.0, 0.35, thick) + 0.46 * smoothstep(0.2, 2.4, thick));
}
// The air from o (its place, from the planet's middle) the way d, between t0 and t1: what it lets through, the light it sends to the eye as that sees it.
void airAlong(vec3 o, vec3 d, float t0, float t1, int steps, out vec3 through, out vec3 shines) {
  float c = dot(d, u_sunAt);
  float gasPhase = 0.0596831 * (1.0 + c * c);
  // (Its dust sends light on, blue the most: as the 2D sky's.)
  vec3 g = vec3(0.62, 0.66, 0.7);
  vec3 dustPhase = 0.0795775 * (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * c, vec3(1.5));
  float bend = length(o) - 1.0 < u_airs.z ? 1.7 : 1.0;
  vec2 deep = vec2(0.0);
  vec3 sum = vec3(0.0);
  float before = 0.0;
  for (int i = 0; i < steps; i++) {
    float to = pow((float(i) + 1.0) / float(steps), bend);
    float dt = (to - before) * (t1 - t0);
    vec3 at = o + d * (t0 + 0.5 * (before + to) * (t1 - t0));
    before = to;
    float r = length(at);
    float high = max(0.0, r - 1.0);
    vec2 air = exp(-high / u_airs.xy) * dt;
    vec3 left = exp(-u_gasTakes * (deep.x + 0.5 * air.x) - u_dustTakes * (deep.y + 0.5 * air.y));
    float sun = dot(at, u_sunAt) / r;
    vec3 lit = sunThrough(high, sun);
    // (What other air sends it, a little: it fills the day's sky, and the dusk's.)
    vec3 round_ = 0.022 * smoothstep(-0.16, 0.25, sun) * vec3(0.7, 0.85, 1.0);
    sum += left * (u_gasScatters * air.x * (gasPhase * lit + round_) + u_dustScatters * air.y * (dustPhase * lit + round_));
    deep += air;
  }
  through = exp(-u_gasTakes * deep.x - u_dustTakes * deep.y);
  // (The eye is used to the colour of the light: white stays nearly white under all that air, but where the sun is low.)
  through = mix(vec3(dot(through, vec3(0.2126, 0.7152, 0.0722))), through, 0.25);
  shines = 1.0 - exp(-u_globe.z * u_star * sum);
}
vec3 throughAir(vec3 c, vec3 through, vec3 shines) { return 1.0 - (1.0 - min(c * through, vec3(1.0))) * (1.0 - shines); }
// Where a way from the eye comes to a ball round the planet's middle (high: over the ground): the nearer and the farther; none: x > y.
vec2 meets(vec3 up, vec3 d, float high) {
  float r = 1.0 + u_globe.y;
  float b = r * dot(up, d);
  float c = (u_globe.y - high) * (r + 1.0 + high);
  float s = b * b - c;
  if (s < 0.0) return vec2(1.0, -1.0);
  s = sqrt(s);
  // (Never two near numbers taken from one another.)
  float q = b > 0.0 ? -b - s : -b + s;
  return b > 0.0 ? vec2(q, c / q) : vec2(c / q, q);
}
// All of the planet and its air the way d (as the planet has it), over what is behind it; px: how much of the way a pixel is.
vec3 globeOver(vec3 behind, vec3 d, float px) {
  vec3 up = u_frame[1];
  vec3 o = up * (1.0 + u_globe.y);
  vec2 air = meets(up, d, u_airs.z);
  if (air.x > air.y || air.y <= 0.0) return behind;
  air.x = max(air.x, 0.0);
  vec2 land = meets(up, d, ${f(-100 / RADIUS)});
  bool hits = land.x <= land.y && land.x > 0.0;
  vec3 c = behind;
  if (hits && u_flatLand > 0.5) {
    vec3 at = normalize(o + d * land.x);
    float grazing = max(0.06, -dot(at, d));
    float wide = px * land.x * R_ / sqrt(grazing);
    vec2 p = flatAt(at);
    float home = homeAt(p);
    vec4 w;
    vec4 m = mapAt(at, w);
    vec2 high_ = vec2(m.w * u_land.y, ruggedAt(at, m));
    float e = max(70.0, wide);
    float h = highAt(p, high_, wide);
    // (Its slopes, while they are bigger than a pixel: as steep as they are, never drawn steeper from space; TERRAIN_RULES section 9.)
    vec3 n = vec3(0.0, 1.0, 0.0);
    if (wide < 4000.0) n = normalize(vec3(h - highAt(p + vec2(e, 0.0), high_, wide), e, h - highAt(p + vec2(0.0, e), high_, wide)));
    h += overAt(at, p, m, wide);
    c = litGround(at, p, h, n, wide, home, m, w, carried(u_sunAt, at, vec3(0.0, 1.0, 0.0)), carried(-d, at, vec3(0.0, 1.0, 0.0)));
  }
  if (u_airs.w > 0.0) {
    vec2 deck = meets(up, d, ${f(3200 / RADIUS)});
    if (deck.x <= deck.y && deck.x > 0.0) {
      vec3 at = normalize(o + d * deck.x);
      vec4 clouds = litClouds(at, px * deck.x * R_ / sqrt(max(0.06, -dot(at, d))));
      c = mix(c, clouds.rgb, clouds.a * u_airs.w);
    }
  }
  vec3 through;
  vec3 shines;
  // (Down to the ground the air is even enough for fewer steps; along the limb, where it all changes, more.)
  airAlong(o, d, air.x, hits ? land.x : air.y, hits ? 12 : 20, through, shines);
  return throughAir(c, through, shines);
}`;
