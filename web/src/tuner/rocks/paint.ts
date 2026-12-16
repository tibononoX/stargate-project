// A rock's surface (docs/land-up-close-plan/14-the-rocks.md), painted in 3D where it is on the rock, as the trees' bark is (trees/glTrees.ts), in broad soft
// tones: its stone in warmer and cooler patches; its beds, one a little lighter than the next, and the thin cracks it splits along between them; the edges it
// broke along rubbed paler; its foot stained by the soil. Then what time and its climate lay on it: the dark skin of a desert's old stones, lichens, moss on its
// tops, in its hollows and on its shaded side. Its noises are read from two small blocks (grain.ts). The same in the 3D model viewer (glRocks.ts) and in Play in
// 3D (camera/glTrial.ts), near and, as its picture, far (camera/thingsGlsl.ts). What grows there by its place: `GROWS`. Pure.
import type { Rock } from '@stargate/shared';
import type { Cover } from '../camera/cover.ts';
import { CELLS, CLIMBS, SIDE } from './grain.ts';

/**
 * What lies on the rocks of each cover, 0 to 1: moss (wet, shaded ground), lichens (clean air and light; most where little else grows), a desert's varnish (dust
 * and iron baked on over thousands of years: terrain rules 3.9).
 */
export const GROWS: Record<Cover, { moss: number; lichen: number; varnish: number }> = {
  ice: { moss: 0, lichen: 0.05, varnish: 0 },
  'bare rock': { moss: 0.06, lichen: 0.6, varnish: 0 },
  tundra: { moss: 0.34, lichen: 0.9, varnish: 0 },
  taiga: { moss: 0.64, lichen: 0.6, varnish: 0 },
  woods: { moss: 0.52, lichen: 0.35, varnish: 0 },
  meadows: { moss: 0.3, lichen: 0.5, varnish: 0 },
  steppe: { moss: 0.08, lichen: 0.5, varnish: 0.1 },
  savanna: { moss: 0.04, lichen: 0.28, varnish: 0.3 },
  jungle: { moss: 0.9, lichen: 0.16, varnish: 0 },
  desert: { moss: 0, lichen: 0.04, varnish: 0.75 },
  // (The grounds of worlds where nothing grows, the biomes plan's phase 1: no moss nor lichen, dust baked on where it is dry; a sand sea's and a beach's, phases 3, 5.)
  badlands: { moss: 0, lichen: 0, varnish: 0.3 },
  'high ground': { moss: 0, lichen: 0, varnish: 0.2 },
  'lava plain': { moss: 0, lichen: 0, varnish: 0.1 },
  'frost-broken stone': { moss: 0, lichen: 0, varnish: 0 },
  'dried sea bed': { moss: 0, lichen: 0, varnish: 0.1 },
  'sand sea': { moss: 0, lichen: 0.02, varnish: 0.6 },
  beach: { moss: 0, lichen: 0.2, varnish: 0 },
  // (Phase 6: polar desert's stones lichened, a cold desert's varnished a little, a moor's mossy.)
  'polar desert': { moss: 0.1, lichen: 0.9, varnish: 0 },
  'cold desert': { moss: 0, lichen: 0.2, varnish: 0.4 },
  'tussock moor': { moss: 0.6, lichen: 0.5, varnish: 0 },
  // (Phase 7: the evergreen forest's mild, damp shade, moss as a wood's.)
  'evergreen forest': { moss: 0.6, lichen: 0.3, varnish: 0 },
  // (The mediterranean's pale stones in the sun: lichens, a little dust baked on.)
  mediterranean: { moss: 0.1, lichen: 0.5, varnish: 0.15 },
  // (A heath's granite in the wet wind: lichens thick, moss in its cracks.)
  'heath and moor': { moss: 0.5, lichen: 0.8, varnish: 0 },
  // (A rainforest's stones all moss, as a jungle's.)
  'temperate rainforest': { moss: 0.9, lichen: 0.2, varnish: 0 },
  // (Wet ground's few stones, moss on them where it is fresh, phase 8.)
  marsh: { moss: 0.6, lichen: 0.2, varnish: 0 },
  'swamp forest': { moss: 0.9, lichen: 0.2, varnish: 0 },
  bog: { moss: 0.9, lichen: 0.4, varnish: 0 },
  mangrove: { moss: 0.2, lichen: 0.1, varnish: 0 },
  'salt marsh': { moss: 0.1, lichen: 0.2, varnish: 0 },
  'green ribbon': { moss: 0.2, lichen: 0.3, varnish: 0.1 },
  'fresh lava': { moss: 0, lichen: 0, varnish: 0 },
  'old lava': { moss: 0.5, lichen: 0.6, varnish: 0 },
};
/** Each bedrock's own grain: how flecked with crystals (granite's), how pitted (a lava's bubbles, limestone's hollows), how uneven its broad patches are, how much it rusts. */
export const GRAINS: Record<Rock, readonly [flecked: number, pitted: number, patchy: number, rusty: number]> = {
  granite: [1, 0, 1, 0.3],
  basalt: [0.25, 1, 0.9, 0.8],
  sandstone: [0.45, 0.15, 0.9, 0.4],
  limestone: [0, 0.5, 0.9, 0.15],
  slate: [0, 0, 0.8, 0.5],
  quartz: [0.3, 0, 0.7, 0.25],
};
/** Its beds, or the cracks it splits along: how far apart, m; how unlike one another; how dark the line between two. */
export const BEDS: Record<Rock, readonly [apart: number, unlike: number, line: number]> = {
  granite: [0.42, 0.02, 0.5],
  basalt: [0.34, 0.03, 0.5],
  sandstone: [0.085, 0.2, 0.4],
  limestone: [0.17, 0.08, 0.45],
  slate: [0.03, 0.14, 0.5],
  quartz: [0.3, 0.03, 0.35],
};

/** How much moss lies on a rock, from how ready its place is for it (GLSL rockMoss_, worked out by rockPaint) and how much its cover has. */
export const MOSS_GLSL = `
float mossOn(float ready, float much) { return much > 0.01 ? smoothstep(0.0, 0.1, ready - 1.1 + 0.95 * much) : 0.0; }`;
/**
 * GLSL: `rockPaint`, a rock's colour before the light. at: where on it, m, its foot at y 0, in its own frame; n: its way out there, bent by its relief (the same
 * frame); bed: where that is across its beds, m; stone, moss: their colours there; grows: how much moss, lichen, varnish (GROWS), how much of an edge it is;
 * light: what is left of the light in its hollows (make.ts); own: the rock's own number, 0 to 1; px: how wide a pixel is there, m; up: how far it faces up, in the
 * world; shade: how far to its world's shaded side (0: none); foot: how high over its foot, of its model (the same at any size); cut: how far it lies across its beds, 0 to 1 (along one, its bands would be contour lines: marbling,
 * the owner's no-go). `rockMoss_`: how ready its place is for moss, after it.
 */
export const ROCK_GLSL = `
uniform highp sampler3D u_relief;
uniform highp sampler3D u_marks;
uniform vec4 u_grain;
uniform vec3 u_beds;
${MOSS_GLSL}
float rockMoss_ = 0.0;
float rockPx_ = 0.0;
// The blocks at a place, so many cells a metre; as small as a pixel takes of it there.
vec4 rockRelief(vec3 p, float cells) { return textureLod(u_relief, p * (cells / ${CELLS}.0), log2(max(1e-4, rockPx_ * cells * ${(SIDE / CELLS).toFixed(1)}))); }
vec4 rockMarks(vec3 p, float cells) { return textureLod(u_marks, p * (cells / ${CELLS}.0), log2(max(1e-4, rockPx_ * cells * ${(SIDE / CELLS).toFixed(1)}))); }
float rockNumber(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
vec3 rockPaint(vec3 at, inout vec3 n, float bed, vec3 stone, vec3 moss, vec4 grows, float light, float own, float px, float up, float shade, float foot, float cut) {
  rockPx_ = px;
  // (Each rock elsewhere in the blocks; they lie aslant: on a flat side their cells would stand in rows.)
  vec3 q = mat3(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64) * at + 23.0 * vec3(own, fract(own * 7.31), fract(own * 23.17));
  vec4 wide = rockRelief(q, 1.5);
  vec4 patches = rockMarks(q, 1.3);
  vec4 middle = rockRelief(q, 4.1);
  vec4 close = rockRelief(q, 15.0);
  float broad = wide.x, mid = middle.x, fine = close.x;
  // Its stone: broad patches, warmer and cooler, here and there rusty.
  vec3 c = stone * (0.82 + u_grain.z * (0.26 * broad + 0.1 * mid) + 0.04 * fine);
  c *= mix(vec3(1.05, 1.0, 0.93), vec3(0.95, 1.0, 1.06), smoothstep(0.3, 0.7, patches.b));
  c = mix(c, c * vec3(1.14, 0.93, 0.72), u_grain.w * 0.6 * smoothstep(0.55, 0.8, 0.6 * patches.a + 0.4 * mid));
  // Its beds: each its own tone; between two, here and there, the crack it splits along.
  float across = (bed + min(0.3, 0.6 * u_beds.x) * (broad - 0.5) + min(0.06, 0.3 * u_beds.x) * (mid - 0.5) + min(0.012, 0.16 * u_beds.x) * (fine - 0.5)) / u_beds.x;
  float one_ = floor(across);
  float in_ = across - one_;
  c *= 1.0 + u_beds.y * cut * (1.0 - smoothstep(0.12, 0.4, px / u_beds.x)) * (rockNumber(vec2(one_, floor(own * 97.0))) - 0.5);
  float runs = rockMarks(q + 1.9 * floor(across + 0.5), 2.3).b;
  float thin = 0.001 + 0.0075 * smoothstep(0.56, 0.85, runs) * (0.3 + 1.2 * fine);
  float crack = (1.0 - smoothstep(thin, thin + 0.003 + px, min(in_, 1.0 - in_) * u_beds.x)) * smoothstep(0.54, 0.68, runs) * (1.0 - smoothstep(0.012, 0.05, px)) * cut;
  c *= 1.0 - u_beds.z * crack;
  // Its crystals; its pits, where its fine relief is lowest.
  if (u_grain.x > 0.0) {
    float fleck = rockMarks(q, 46.0).g;
    c *= 1.0 + u_grain.x * (0.15 * smoothstep(0.7, 0.8, fleck) - 0.22 * (1.0 - smoothstep(0.2, 0.3, fleck)));
  }
  float pit = u_grain.y * (1.0 - smoothstep(0.2, 0.3, fine));
  c *= 1.0 - 0.14 * pit;
  // Where it broke, paler, rubbed here and there.
  c = mix(c, c * 1.15 + 0.025, 0.9 * grows.w * smoothstep(0.3, 0.62, 0.6 * mid + 0.4 * fine));
  // Its relief: uneven, as the light shows it.
  vec3 n0 = n;
  // (Smooth here, rough there: where it broke clean, where it crumbled.)
  float crumbled = 0.3 + 0.7 * smoothstep(0.42, 0.68, patches.a);
  vec3 climb = (0.34 * (wide.yzw - 0.5) + crumbled * (0.36 * (middle.yzw - 0.5) + (0.5 + 0.5 * pit) * (close.yzw - 0.5))) * ${(0.3 / CLIMBS).toFixed(4)};
  climb = climb * mat3(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64);
  n = normalize(n - climb + n * dot(n, climb));
  // A desert's dark skin, on what sees the sky.
  c = mix(c, c * vec3(0.62, 0.52, 0.45), grows.z * smoothstep(-0.2, 0.5, up + 0.9 * (broad - 0.5)));
  // Its foot, stained by its soil.
  c = mix(c, c * vec3(0.74, 0.68, 0.57), 0.65 * (1.0 - smoothstep(0.0, 0.15, foot + 0.12 * (mid - 0.5))));
  // Lichens: round crusts in companies, pale, a few of them rust yellow, most where the light is.
  if (grows.y > 0.01) {
    float often = grows.y * smoothstep(0.34, 0.66, patches.a) * (0.85 + 0.15 * up);
    float spot = max(rockMarks(q, 15.0).r, rockMarks(q + 3.7, 34.0).r) + 0.55 * (fine - 0.5) + 0.25 * (mid - 0.5);
    float crust = smoothstep(0.0, 0.12, spot - 1.02 + 0.62 * often);
    c = mix(c, mix(vec3(0.63, 0.66, 0.56), vec3(0.66, 0.5, 0.24), smoothstep(0.68, 0.71, patches.b)) * (0.45 + 0.6 * dot(stone, vec3(0.34))), 0.55 * crust);
  }
  // Moss: on its tops, in its hollows, on its shaded side; its edge ragged.
  float tufts = 0.6 * mid + 0.4 * fine;
  rockMoss_ = 0.82 * up + 0.26 * shade + 0.6 * (1.0 - light) + 0.55 * (tufts - 0.5) + 0.75 * (broad - 0.5);
  float grown = mossOn(rockMoss_, grows.x);
  if (grown > 0.0) {
    c = mix(c, moss * (0.68 + 0.24 * tufts + 0.18 * smoothstep(0.05, 0.5, rockMoss_ - 1.1 + 0.95 * grows.x)), 0.95 * grown);
    n = normalize(mix(n, n0, 0.4 * grown));
  }
  return c;
}
// How far a place lies across its rock's beds (rockPaint's cut): how fast bed goes by there for how far the place moves.
float rockCut(float bed, vec3 at) { return smoothstep(0.5, 0.8, length(vec2(dFdx(bed), dFdy(bed))) / max(length(vec2(length(dFdx(at)), length(dFdy(at)))), 1e-6)); }`;
