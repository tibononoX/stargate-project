// The ground's textures (docs/land-up-close-plan/10-one-ground-at-every-distance.md, phase 2, R5; the owner's choice, 2026-12-11): painted in
// code by the graphics card once a world is made, from its seed (every world its own grain), never while it is played; kept in one texture
// array, its smaller copies made from it. Each layer is a material's grey and shape alone: its brightness about its mean, its height, its slope;
// the land's shader lays each place's own colours on them (its covers' tones: phase 1's colours unchanged on the whole), each material at three
// sizes turned their own ways (no repeat seen), the two strongest of a place's materials alone (GROUND_GLSL). A material is a few lines of
// paint below: a new biome's ground (a wetland's mud, a volcano's ash) is a new one, or one of these coloured its own way. The hub's "Ground
// textures" (web/ground.html) shows them as they are painted and as they are laid.

import { ZERO_GLSL, requestProgram, type ProgramRef } from '../../lib/glProgram.ts';

/** The materials, in the order of their layers (two variants each, one after the other). */
export const MATERIALS = ['grass', 'earth', 'litter', 'rock', 'scree', 'snow', 'sand', 'humus', 'gravel', 'crust', 'mud'] as const;
export type Material = (typeof MATERIALS)[number];
/** Each material's own ways of being painted: the three sizes it is laid at take them in turn (variety at no more reads). */
export const VARIANTS = 2;
export const LAYERS = MATERIALS.length * VARIANTS;
/** Each layer's side, texels: some 3 mm a texel at its smallest size. */
export const PAINT_SIDE = 512;
const LEVELS = Math.log2(PAINT_SIDE) + 1;
/** The sizes each is laid at on the ground, m a repeat: none a whole multiple of another, so their repeats never fall together in sight. */
export const REPEATS = [1.7, 7.3, 31] as const;
/** How each is turned (radians): no two sizes' rows lined up. */
const TURNS = [0.0, 2.17, 4.41] as const;
/** How many rows of the hexagons each size is laid in a repeat holds (2√3: some two hexagons across a repeat, each its own part of it). */
export const HEX = 2 * Math.sqrt(3);
/**
 * How the depth is followed: so many steps along the view (so few looking straight down), no farther sideways than so far, m; its hollows so much darker at
 * most; its second material only over so much of the place; so many steps towards the sun, its shadows softened over so much of the relief's height, the sun
 * taken from them so much (the sky's light left: the shade of the look, docs/LOOK_RULES.md).
 */
export const PARALLAX = { steps: 14, fewest: 6, side: 0.5, shade: 0.15, second: 0.3, sunSteps: 6, soft: 0.25, dark: 0.85 } as const;
/**
 * How deep each material's relief goes under the ground's surface where it is seen in depth, m (glTrial.ts GROUND_LAY's parallax; docs/land-up-close-plan/16,
 * phase 2): its heights at DEPTH_SIZE (REPEATS[1], a hand to a stride across its shapes; sand's ripples at the smallest), its highest at the surface. Grass's hidden by its blades,
 * scree's stones and rock's ledges the deepest, a decimetre between stones as in the owner's references (2026-12-13, a game's
 * parallax ground: chunky stones, deep gaps, crisp shadows in them), in our look.
 */
export const DEPTHS: Record<Material, number> = { grass: 0.02, earth: 0.05, litter: 0.03, rock: 0.1, scree: 0.14, snow: 0.08, sand: 0.015, humus: 0.04, gravel: 0.06, crust: 0.03, mud: 0.04 };
/** The size its relief is seen in depth at (REPEATS' index): the middle one, its shapes a hand to a stride across; sand's ripples at the smallest. */
export const DEPTH_SIZE = 1;
/**
 * Where two materials meet (glTrial.ts GROUND_LAY; docs/land-up-close-plan/16 phase 4): the higher shows, over so much of their heights and shares
 * (0: the higher alone, a hard edge; 1: nearly a plain blend).
 */
export const BLEND = 0.2;
/**
 * Wet ground (GROUND_LAY): wet as its climate's rain goes from the first to the second, m a year; its mud's share of its bare flat ground there; how wet its
 * high places are against its hollows; how much darker it is wholly wet, a little cooler; its glint of the sun, so strong and so tight.
 */
export const WET = { rain: [1.1, 3.0], mud: 0.35, flat: 0.2, dark: [0.76, 0.76, 0.8], glint: 0.3, sharp: 24 } as const;
/**
 * Where humus, gravel and crust lie, in patches so many m wide (GROUND_LAY): each its own, soft at their edges (where its noise goes from the first to the
 * second); how much of the ground each covers on the whole, its mean (measured: groundPaint.test.ts). Faded into it as a patch gets small on the screen, as the
 * textures' sizes are (FADES): drawn whole till the textures stop, some 2.5 px a patch there, they were a camouflage of cells from 600 m up, ending at a
 * line (the owner's video, 2026-12-14).
 */
export const PATCHES = { size: [6.5, 8, 9.5], edges: [[0.42, 0.62], [0.38, 0.6], [0.35, 0.58]], mean: [0.456, 0.504, 0.544] } as const;
/**
 * The ground's colour varying over a few sizes (GROUND_LAY), m a patch, broad and soft (no marbling, docs/LOOK_RULES.md): its tone, so much either way; its
 * warmth between the cool and the warm; their mean its own.
 */
export const VARY = { sizes: [2.6, 11, 29], tone: 0.16, cool: [0.96, 1.0, 1.04], warm: [1.04, 1.0, 0.96] } as const;
/** The texture unit it is read on (one the land's program had free once the map's water tiles joined its land's, glSky360.ts TILE_UNITS). */
export const GROUND_UNIT = 13;
/**
 * How each material shows at each of its sizes (REPEATS): how far its brightness swings about its mean (0: none, 1: as painted), and how steep
 * its bumps light it (1: as painted). Flat, crisp, never photographic (docs/LOOK_RULES.md): a few broad tones, the fine ones soft.
 * Ripples (sand's, snow's) are a hand apart: painted in their first variant alone, laid at the smallest size alone (`variantAt`).
 */
export const SHOWN: Record<Material, { tone: readonly [number, number, number]; bump: readonly [number, number, number] }> = {
  grass: { tone: [0.35, 0.55, 0.6], bump: [0.35, 0.3, 0.2] },
  earth: { tone: [0.6, 0.55, 0.45], bump: [0.6, 0.5, 0.3] },
  litter: { tone: [0.6, 0.45, 0.35], bump: [0.4, 0.3, 0.15] },
  rock: { tone: [0.55, 0.7, 0.6], bump: [1.0, 0.8, 0.45] },
  humus: { tone: [0.55, 0.5, 0.4], bump: [0.6, 0.45, 0.25] },
  gravel: { tone: [0.65, 0.5, 0.35], bump: [0.85, 0.6, 0.3] },
  crust: { tone: [0.5, 0.5, 0.4], bump: [0.7, 0.55, 0.3] },
  scree: { tone: [0.7, 0.5, 0.4], bump: [0.8, 0.6, 0.3] },
  snow: { tone: [0.25, 0.35, 0.4], bump: [0.5, 0.3, 0.2] },
  sand: { tone: [0.4, 0.3, 0.25], bump: [0.7, 0.3, 0.2] },
  mud: { tone: [0.5, 0.5, 0.45], bump: [0.4, 0.3, 0.2] },
};
const [SNOW, SAND] = [MATERIALS.indexOf('snow'), MATERIALS.indexOf('sand')];
/** Which variant a size (REPEATS) lays: the two in turn; snow's and sand's second, without ripples, past the smallest (GROUND_GLSL groundRead: the same). */
export const variantAt = (material: number, size: number) => (material === SNOW || material === SAND ? Math.min(size, 1) : size & 1);
/** How many pixels a texel may span before its bumps fade (seen so close, a size's slopes are only its texels' blur: no shapes, a zigzag). */
export const BUMP_MAGNIFIED = [4, 16] as const;
/** How small a size's repeat may get on screen, pixels: its shapes fade from the first to the second, then it is left unread (their mean). */
export const FADES = [24, 12] as const;
/**
 * Where the textures stop being read: a pixel so wide on the ground (m) that the biggest size has faded into its mean (FADES). Their detail fades
 * out over a doubling of the distance, never ends at a line (before, 1.5 m: the biggest size cut off while still strong, its edge seen).
 */
export const GROUND_PX = REPEATS[REPEATS.length - 1]! / FADES[1];

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));

const PAINT_VS = `#version 300 es
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

/**
 * The painting: one layer a draw, its material and variant asked; its texels in [0, 1), every pattern repeating at the layer's edge (its noises'
 * and cells' lattices wrap). R its brightness (some 0.5 on the whole), G its height, B and A its slope along its two axes (0.5: level; ±0.5 a
 * slope of 1): heights read at four points round each texel, through one call of `paint` (Windows' compiler copies each call; its loop once).
 */
export const PAINT_FS = `#version 300 es
precision highp float;
precision highp int;
uniform int u_material;
uniform int u_variant;
uniform uint u_seed;
out vec4 o;
const float SIDE = ${f(PAINT_SIDE)};
uint mixed(uvec3 v) {
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> 16u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return v.x ^ v.y ^ v.z;
}
// A cell's own random, k its use: the lattice wrapped at period cells.
float rnd(ivec2 c, int period, int k) {
  c = ((c % period) + period) % period;
  return float(mixed(uvec3(uvec2(c), u_seed ^ uint(k * 7919 + u_variant * 104729 + u_material * 1299709))) & 0xffffffu) / 16777215.0;
}
float vnoise(vec2 p, int period, int k) {
  ivec2 i = ivec2(floor(p));
  vec2 t = fract(p);
  vec2 u = t * t * (3.0 - 2.0 * t);
  return mix(mix(rnd(i, period, k), rnd(i + ivec2(1, 0), period, k), u.x), mix(rnd(i + ivec2(0, 1), period, k), rnd(i + ivec2(1, 1), period, k), u.x), u.y);
}
// Noise over the layer, its coarsest period cells a side, four octaves.
float fbm(vec2 uv, int period, int k) {
  float s = 0.0;
  float a = 0.5;
  float n = 0.0;
  for (int i = 0; i < 4; i++) {
    int pe = period << i;
    s += a * vnoise(uv * float(pe), pe, k + 11 * i);
    n += a;
    a *= 0.5;
  }
  return s / n;
}
// Cells, period a side: the distance to the nearest point and to the next, the nearest's own random, the way to it (cells).
vec3 cells(vec2 uv, int period, int k, out vec2 rel) {
  vec2 p = uv * float(period);
  ivec2 i = ivec2(floor(p));
  vec2 t = fract(p);
  float d1 = 9.0;
  float d2 = 9.0;
  float id = 0.0;
  rel = vec2(0.0);
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    ivec2 c = i + ivec2(x, y);
    vec2 pt = vec2(x, y) + 0.15 + 0.7 * vec2(rnd(c, period, k), rnd(c, period, k + 1));
    float d = length(pt - t);
    if (d < d1) {
      d2 = d1;
      d1 = d;
      id = rnd(c, period, k + 2);
      rel = t - pt;
    } else if (d < d2) d2 = d;
  }
  return vec3(d1, d2, id);
}
// Flat tones with a soft edge a texel or so wide (crisp, never photographic).
float step_(float e, float v) { return smoothstep(e - 0.02, e + 0.02, v); }
// A dome over a cell's point (rel, in cells), so wide: 1 at its middle, 0 at its edge.
float dome(vec2 rel, float wide) { return sqrt(max(0.0, 1.0 - dot(rel, rel) / (wide * wide))); }
// A stick lying in a cell, turned by its own random (id), half so long and so thick (in cells): how high it stands, rounded.
float stick(vec2 rel, float id, float half_, float thick) {
  float a = 6.283 * id;
  vec2 r = vec2(rel.x * cos(a) + rel.y * sin(a), rel.y * cos(a) - rel.x * sin(a));
  float d = length(vec2(max(abs(r.x) - half_, 0.0), r.y));
  return sqrt(max(0.0, 1.0 - (d * d) / (thick * thick)));
}
// A material's brightness and height there (its variant the second's own numbers). Its shapes small against the layer, eight or more a side and
// even over it: one shape the eye could pick out, once a repeat, is seen again in rows (the three sizes and the land's own noises vary it more
// broadly). Its heights in several sizes, each smaller one over the larger (the owner, 2026-12-13: "the painted heights need more details"), seen in
// depth near (GROUND_GLSL groundHeight); its tones as they were, a few broad ones.
vec2 paint(vec2 uv) {
  float v = float(u_variant);
  vec2 rel;
  if (u_material == 0) {
    // Grass: clumps and tufts in patches, greener and drier; blades lying every way over them, a fine thatch.
    float big = fbm(uv, 8 + 2 * u_variant, 1);
    float tuft = fbm(uv, 32, 5);
    float clump = step_(0.5, big);
    vec3 b1 = cells(uv, 40, 41, rel);
    float blade = stick(rel, b1.z, 0.42, 0.07) * step(0.35, b1.z);
    vec3 b2 = cells(uv + 0.37, 56, 43, rel);
    blade = max(blade, 0.8 * stick(rel, b2.z, 0.4, 0.08) * step(0.45, b2.z));
    float thatch = fbm(uv, 64, 45);
    return vec2(0.4 + 0.16 * clump + 0.14 * step_(0.55, tuft) + 0.05 * (tuft - 0.5) + 0.04 * blade, 0.3 * big + 0.3 * tuft + 0.28 * blade + 0.12 * thatch);
  }
  if (u_material == 1) {
    // Earth: damper and drier patches, clods, pebbles and grit; its second variant dry, cracked here and there.
    vec3 c = cells(uv, 12 + 4 * u_variant, 1, rel);
    float clod = dome(rel, 0.75);
    vec3 s = cells(uv, 40, 7, rel);
    float stone = (1.0 - step_(0.16 + 0.05 * s.z, s.x)) * step(0.8, s.z);
    float pebble = dome(rel, 0.18 + 0.06 * s.z) * step(0.7, s.z);
    vec3 g = cells(uv, 96, 15, rel);
    float grit = dome(rel, 0.3) * step(0.4, g.z);
    float crack = v * (1.0 - smoothstep(0.0, 0.04, c.y - c.x)) * step_(0.5, fbm(uv, 8, 17));
    float grain = fbm(uv, 10, 13);
    float fine = fbm(uv, 48, 19);
    return vec2(0.46 + 0.14 * step_(0.52, grain) + 0.04 * (c.z - 0.5) + 0.1 * stone - 0.16 * crack, 0.24 * clod + 0.3 * pebble + 0.12 * grit + 0.22 * grain + 0.12 * fine - 0.28 * crack);
  }
  if (u_material == 2) {
    // Litter: leaves and needles lying over one another, each its own tone, twigs over them, the soil's grain under.
    float b = 0.42;
    float h = 0.1 * fbm(uv, 24, 27);
    for (int k = 0; k < 3; k++) {
      vec3 c = cells(uv + 0.13 * float(k), 20 + 6 * k, 20 + 5 * k, rel);
      float a = 6.283 * c.z;
      vec2 r = vec2(rel.x * cos(a) + rel.y * sin(a), rel.y * cos(a) - rel.x * sin(a));
      float leaf = 1.0 - step_(0.32, length(r * vec2(1.0, 2.2 + v)));
      // (A leaf curled up a little at its edges, not flat.)
      float curl = leaf * (0.75 + 0.25 * smoothstep(0.1, 0.32, length(r * vec2(1.0, 2.2 + v))));
      b = mix(b, 0.3 + 0.45 * fract(c.z * 7.3), leaf);
      h = max(h, curl * (0.35 + 0.15 * float(k)));
    }
    vec3 n1 = cells(uv, 44, 35, rel);
    float needle = stick(rel, n1.z, 0.4, 0.05) * step(0.3, n1.z);
    b = mix(b, 0.34, 0.6 * needle);
    h = max(h, 0.62 * needle);
    vec3 t1 = cells(uv, 10, 37, rel);
    float twig = stick(rel, t1.z, 0.45, 0.035) * step(0.62, fract(t1.z * 3.7));
    b = mix(b, 0.5, twig);
    return vec2(b, max(h, 0.9 * twig));
  }
  if (u_material == 3) {
    // Rock: flat faces, each tilted its own way (seen in the light more than in its tone), smaller faces broken off them, pits, cracks in some places,
    // lichen in patches.
    vec3 c = cells(uv, 8 + 2 * u_variant, 1, rel);
    float a = 6.283 * c.z;
    float face = 0.5 + 0.9 * dot(rel, vec2(cos(a), sin(a))) * (0.4 + 0.6 * fract(c.z * 5.1));
    float crack = (1.0 - smoothstep(0.0, 0.07, c.y - c.x)) * step_(0.55, fbm(uv, 8, 29));
    vec3 small = cells(uv, 24, 9, rel);
    float chip = 0.5 + 0.5 * dot(rel, vec2(0.6, 0.8)) * small.z;
    vec3 f2 = cells(uv, 40, 31, rel);
    float facet = 0.5 + 0.6 * dot(rel, vec2(cos(6.283 * f2.z), sin(6.283 * f2.z)));
    vec3 p = cells(uv, 70, 33, rel);
    float pit = (1.0 - step_(0.14, p.x)) * step(0.6, p.z);
    float lichen = step_(0.62, fbm(uv, 10, 21));
    return vec2(0.48 + 0.06 * (c.z - 0.5) + 0.05 * (small.z - 0.5) + 0.12 * lichen - 0.22 * crack - 0.05 * pit, 0.5 * face + 0.2 * chip + 0.14 * facet + 0.06 * fbm(uv, 48, 39) - 0.16 * crack - 0.1 * pit);
  }
  if (u_material == 4) {
    // Scree: stones, each round with a rough top, smaller stones and gravel in the gaps between them, grit, dark gaps.
    vec3 c = cells(uv, 22 + 8 * u_variant, 1, rel);
    float stone = sqrt(max(0.0, 1.0 - c.x * c.x / 0.36));
    float rough = fbm(uv, 64, 47);
    vec3 m = cells(uv + 0.29, 50, 49, rel);
    float middle = dome(rel, 0.48);
    vec3 g = cells(uv, 64, 5, rel);
    float gravel = sqrt(max(0.0, 1.0 - g.x * g.x / 0.3));
    vec3 q = cells(uv, 128, 53, rel);
    float grit = dome(rel, 0.35);
    float gap = 1.0 - smoothstep(0.0, 0.08, c.y - c.x);
    float h = max(0.72 * stone + 0.08 * rough * stone, max(0.42 * middle, 0.24 * gravel)) + 0.05 * grit - 0.1 * gap;
    return vec2(0.36 + 0.3 * c.z + 0.08 * (g.z - 0.5) - 0.2 * gap + 0.05 * (rough - 0.5) * stone, h);
  }
  if (u_material == 5) {
    // Snow: soft drifts, the wind's ripples on them, small scoops the wind took out, a fine crust; its second variant smaller drifts in their place
    // (ripples, laid metres apart, had shown from afar as a faint weave, 2026-12-12).
    float drift = fbm(uv, 8 + 2 * u_variant, 1);
    float w = fbm(uv, 5, 7);
    // (Across it a little, by whole turns over the layer: no seam where it meets itself.)
    float ripple = u_variant > 0 ? fbm(uv, 22, 9) : 0.5 + 0.5 * sin(6.283 * (uv.y * 14.0 + 1.6 * w + uv.x));
    vec3 s = cells(uv, 26, 43, rel);
    float scoop = dome(rel, 0.5) * step(0.65, s.z);
    float crust = fbm(uv, 64, 45);
    return vec2(0.5 + 0.06 * step_(0.55, drift) + 0.04 * (ripple - 0.5), 0.62 * drift + 0.12 * ripple + 0.08 * crust - 0.14 * scoop);
  }
  if (u_material == 6) {
    // Sand: ripples across it, bent, steeper on their lee side, a few pebbles in it, a fine grain; its second variant soft patches in their place (as
    // snow's).
    float w = fbm(uv, 3, 1);
    float x = fract(uv.y * 18.0 + 1.4 * w + uv.x * 2.0);
    float ripple = u_variant > 0 ? fbm(uv, 12, 5) : x < 0.7 ? x / 0.7 : (1.0 - x) / 0.3;
    float grain = rnd(ivec2(uv * SIDE), int(SIDE), 31);
    vec3 p = cells(uv, 36, 51, rel);
    float pebble = dome(rel, 0.2) * step(0.86, p.z);
    return vec2(0.48 + 0.08 * step_(0.5, ripple) + 0.06 * (grain - 0.5) + 0.06 * pebble, 0.72 * ripple + 0.05 * grain + 0.35 * pebble);
  }
  if (u_material == ${MATERIALS.indexOf('humus')}) {
    // Humus: dark soil where things rot, crumbs and clumps, thin roots across it, soft pads of moss; its second variant more of the roots and the moss.
    vec3 c = cells(uv, 16, 71, rel);
    float clump = dome(rel, 0.6) * step(0.35, c.z);
    float crumb = fbm(uv, 40, 73);
    vec3 r1 = cells(uv, 12, 75, rel);
    float root = stick(rel, r1.z, 0.48, 0.03) * step(0.55 - 0.15 * v, fract(r1.z * 5.3));
    float moss = step_(0.6 - 0.06 * v, fbm(uv, 10, 77));
    float fine = fbm(uv, 64, 79);
    return vec2(0.42 + 0.08 * step_(0.5, crumb) + 0.1 * root + 0.06 * moss - 0.05 * clump, 0.3 * clump + 0.3 * crumb + 0.25 * root + 0.12 * moss + 0.1 * fine);
  }
  if (u_material == ${MATERIALS.indexOf('gravel')}) {
    // Gravel: small angular stones close together, flat-topped, a few larger pebbles among them, soil's grain between; its second variant coarser.
    vec3 g = cells(uv, 48 - 12 * u_variant, 81, rel);
    float facet = 0.75 + 0.4 * dot(rel, vec2(cos(6.283 * g.z), sin(6.283 * g.z)));
    float stone = min(1.0, 1.5 * dome(rel, 0.62)) * facet;
    vec3 f = cells(uv, 96, 83, rel);
    float fine = dome(rel, 0.5);
    vec3 p = cells(uv, 18, 85, rel);
    float pebble = dome(rel, 0.3) * step(0.78, p.z);
    float gap = 1.0 - smoothstep(0.0, 0.1, g.y - g.x);
    return vec2(0.4 + 0.24 * g.z + 0.06 * (f.z - 0.5) - 0.14 * gap + 0.06 * pebble, max(0.55 * stone, max(0.25 * fine, 0.85 * pebble)) - 0.08 * gap + 0.05 * fbm(uv, 64, 87));
  }
  if (u_material == ${MATERIALS.indexOf('crust')}) {
    // Crust: a dry ground's skin in plates, cracked between them, their edges curled up a little, flakes off them, a few pebbles left on it (a desert's
    // pavement); its second variant smaller plates, more pebbles.
    vec3 c = cells(uv, 10 + 6 * u_variant, 91, rel);
    float edge = c.y - c.x;
    float crack = 1.0 - smoothstep(0.0, 0.035, edge);
    float curl = 1.0 - smoothstep(0.02, 0.2, edge);
    vec3 fl = cells(uv, 44, 93, rel);
    float flake = (1.0 - step_(0.2, fl.x)) * step(0.72, fl.z);
    vec3 p = cells(uv, 30, 95, rel);
    float pebble = dome(rel, 0.22) * step(0.82 - 0.1 * v, p.z);
    float grain = fbm(uv, 48, 97);
    return vec2(0.5 + 0.05 * (c.z - 0.5) - 0.18 * crack + 0.05 * flake - 0.08 * pebble + 0.04 * (grain - 0.5), 0.45 + 0.12 * curl - 0.4 * crack + 0.08 * flake + 0.35 * pebble + 0.08 * grain);
  }
  // Mud: smooth, wetter (darker) hollows, lumps, dried cracks in its second variant.
  float m = fbm(uv, 8, 1);
  vec3 c = cells(uv, 12, 3, rel);
  float crack = v * (1.0 - smoothstep(0.0, 0.05, c.y - c.x));
  vec3 l = cells(uv, 30, 61, rel);
  float lump = dome(rel, 0.4) * step(0.5, l.z);
  float wet = 1.0 - step_(0.42, m);
  return vec2(0.52 - 0.18 * wet - 0.25 * crack + 0.05 * (c.z - 0.5), 0.8 * m + 0.15 * lump + 0.05 * fbm(uv, 48, 63) - 0.35 * crack);
}
void main() {
  vec2 uv = gl_FragCoord.xy / SIDE;
  // (Its own brightness, then its height half a texel either side along each axis: one call in a loop.)
  vec2 at[5] = vec2[5](vec2(0.0), vec2(0.5, 0.0), vec2(-0.5, 0.0), vec2(0.0, 0.5), vec2(0.0, -0.5));
  float h[5];
  float b = 0.5;
  for (int i = 0; i < 5; i++) {
    vec2 p = paint(fract(uv + at[i] / SIDE));
    h[i] = p.y;
    if (i == 0) b = p.x;
  }
  // (Its relief: how high its shapes stand against the layer's side, so that a slope of 1 is as steep as 45 degrees.)
  float relief = ${f(0.012)};
  vec2 slope = vec2(h[1] - h[2], h[3] - h[4]) * SIDE * relief;
  o = vec4(clamp(b, 0.0, 1.0), clamp(h[0], 0.0, 1.0), clamp(slope * 0.5 + 0.5, 0.0, 1.0));
}`;

/**
 * What the land's shader reads them with (glTrial.ts, the planet terrain's): a place's two materials at their three sizes, in the ground's plane,
 * and where it is steep in the walls' own (no colour stretched down a slope), each faded to its mean as it shrinks under a pixel (its smaller
 * copies, then left unread); their brightness against their mean (1 on the whole, R1: the place's colour kept) and their slope in the world.
 * Never repeated (the owner's request, 2026-12-12: a grid showed from 800 m up, a size's repeat some 20 pixels across): each size is laid in
 * hexagons some half a repeat wide, each its own part of the texture, chosen at random, blended into its neighbours along their edges, the
 * higher shapes over the lower (after Mikkelsen, "Practical real-time hex-tiling", 2022, and Heitz and Neyret, 2018); a part too faint at a
 * pixel is left unread. Ripples (snow's, sand's) are shifted along their crests alone: their rows run on, their bends each hexagon's own.
 * Its loops run to so many + u_zero (lib/glProgram.ts ZERO_GLSL): one reading compiled, Windows' compiler copying none of it out.
 */
export const GROUND_GLSL = `${ZERO_GLSL}
uniform highp sampler2DArray u_ground;
// Each layer's mean (its smallest copy's: brightness, height, slopes), and whether they are painted yet.
uniform vec4 u_groundMeans[${LAYERS}];
uniform float u_groundOn;
const float G_REPEAT[3] = float[3](${REPEATS.map(f).join(', ')});
const float G_TURN[3] = float[3](${TURNS.map(f).join(', ')});
const float G_TONE[${MATERIALS.length * 3}] = float[${MATERIALS.length * 3}](${MATERIALS.flatMap((m) => SHOWN[m].tone.map(f)).join(', ')});
const float G_BUMP[${MATERIALS.length * 3}] = float[${MATERIALS.length * 3}](${MATERIALS.flatMap((m) => SHOWN[m].bump.map(f)).join(', ')});
// (How many hexagons' rows to a repeat: 2√3, some two hexagons across it.)
const float G_HEX = ${f(HEX)};
uint gMixed(uvec3 v) {
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> 16u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return v.x ^ v.y ^ v.z;
}
// Where in the texture the hexagon round corner shows from (repeats), for material m at size s.
vec2 gPart(ivec2 corner, int s, int m) {
  uint h = gMixed(uvec3(uvec2(corner), uint(s * ${MATERIALS.length} + m)));
  vec2 r = vec2(float(h & 0xffffu), float(h >> 16u)) / 65536.0;
  // (Snow's and sand's ripples along their crests alone: as groundPaint.ts PAINT_FS draws them, so many a layer, slanted so much.)
  if (s == 0 && m == ${SNOW}) return r.x * vec2(1.0, -1.0 / 14.0);
  if (s == 0 && m == ${SAND}) return r.x * vec2(1.0, -2.0 / 18.0);
  return r;
}
// One plane's reading of material m at size s, p its place on that plane (m), dx and dy its steps a pixel: its brightness's step from its mean
// (vec3.x) and its slope along the plane's two axes (vec3.yz).
vec3 groundRead(int m, int s, vec2 p, vec2 dx, vec2 dy) {
  float c = cos(G_TURN[s]);
  float sn = sin(G_TURN[s]);
  mat2 r = mat2(c, sn, -sn, c);
  float k = 1.0 / G_REPEAT[s];
  int layer = m * ${VARIANTS} + (m == ${SNOW} || m == ${SAND} ? min(s, 1) : s & 1);
  vec2 uv = r * p * k;
  vec2 gx = r * dx * k;
  vec2 gy = r * dy * k;
  // (The triangle of the hexagons' grid uv is in: its corners, each a hexagon's middle, and how near each is.)
  vec2 sk = G_HEX * vec2(uv.x - 0.57735027 * uv.y, 1.15470054 * uv.y);
  ivec2 base = ivec2(floor(sk));
  vec2 t = fract(sk);
  float z = 1.0 - t.x - t.y;
  int up = z < 0.0 ? 1 : 0;
  float s2 = float(2 * up - 1);
  vec3 w = max(vec3(-z * s2, float(up) - t.y * s2, float(up) - t.x * s2), 0.0);
  // (Sharpened: most of each hexagon its own part alone.)
  vec3 sharp = w * w * w;
  sharp *= sharp * w;
  sharp /= sharp.x + sharp.y + sharp.z;
  vec3 sum = vec3(0.0);
  float total = 0.0;
  // (Its three corners written out, not looped: the card fetches them together, not one after another; none indexed (a GPU keeps no array
  // it indexes as it runs in its registers). Where two meet, the higher shapes over the lower.)
${[['x', 'ivec2(up, up)'], ['y', 'ivec2(up, 1 - up)'], ['z', 'ivec2(1 - up, up)']].map(([c, at]) => `  if (sharp.${c} >= 0.02) {
    vec4 t${c} = textureGrad(u_ground, vec3(uv + gPart(base + ${at}, s, m), float(layer)), gx, gy);
    float k${c} = sharp.${c} * (0.5 + t${c}.g);
    sum += k${c} * vec3(t${c}.r, t${c}.ba);
    total += k${c};
  }`).join('\n')}
  sum /= max(total, 1e-6);
  vec4 mean = u_groundMeans[layer];
  // (Its bumps faded where its texels are magnified, each spanning many pixels: BUMP_MAGNIFIED.)
  float texel = G_REPEAT[s] / ${f(PAINT_SIDE)} / max(length(dx), 1e-5);
  float bump = G_BUMP[m * 3 + s] * (1.0 - smoothstep(${f(BUMP_MAGNIFIED[0])}, ${f(BUMP_MAGNIFIED[1])}, texel));
  return vec3(G_TONE[m * 3 + s] * (sum.x / max(mean.r, 0.05) - 1.0), bump * 2.0 * (transpose(r) * (sum.yz - mean.ba)));
}
// Material m's height there (0 to 1), as groundRead lays it (its hexagons, the higher over the lower), at the size its shapes are a hand to a stride across
// (DEPTH_SIZE: the middle one, its stones some 30 cm; sand's ripples at the smallest), a pixel px m wide: what its relief is seen in depth by (glTrial.ts
// GROUND_LAY's parallax).
const float G_DEPTH[${MATERIALS.length}] = float[${MATERIALS.length}](${MATERIALS.map((m) => f(DEPTHS[m])).join(', ')});
float groundHeight(int m, vec2 p, float px) {
  int s = m == ${SAND} ? 0 : ${DEPTH_SIZE};
  float c = cos(G_TURN[s]);
  float sn = sin(G_TURN[s]);
  vec2 uv = mat2(c, sn, -sn, c) * p / G_REPEAT[s];
  int layer = m * ${VARIANTS} + (m == ${SNOW} || m == ${SAND} ? min(s, 1) : s & 1);
  float lod = max(0.0, log2(px * ${f(PAINT_SIDE)} / G_REPEAT[s]));
  vec2 sk = G_HEX * vec2(uv.x - 0.57735027 * uv.y, 1.15470054 * uv.y);
  ivec2 base = ivec2(floor(sk));
  vec2 t = fract(sk);
  float z = 1.0 - t.x - t.y;
  int up = z < 0.0 ? 1 : 0;
  float s2 = float(2 * up - 1);
  vec3 w = max(vec3(-z * s2, float(up) - t.y * s2, float(up) - t.x * s2), 0.0);
  vec3 sharp = w * w * w;
  sharp *= sharp * w;
  sharp /= sharp.x + sharp.y + sharp.z;
  float sum = 0.0;
  float total = 0.0;
${[['x', 'ivec2(up, up)'], ['y', 'ivec2(up, 1 - up)'], ['z', 'ivec2(1 - up, up)']].map(([c, at]) => `  if (sharp.${c} >= 0.02) {
    float h${c} = textureLod(u_ground, vec3(uv + gPart(base + ${at}, s, m), float(layer)), lod).g;
    float k${c} = sharp.${c} * (0.5 + h${c});
    sum += k${c} * h${c};
    total += k${c};
  }`).join('\n')}
  return sum / max(total, 1e-6);
}
// A place's two materials (mats, their shares; untextured: the share of what has none, a far wood's canopy) at all their sizes there (at, the
// chart's metres; dx and dy its steps a pixel; planes the planes' shares: the ground's, then the walls' facing x and z; px a pixel's width):
// their brightness against their mean, then how they tilt the ground's normal (x, y, z).
vec4 groundOf(ivec2 mats, vec2 shares, float untextured, vec3 at, vec3 dx, vec3 dy, vec3 planes, float px) {
  vec2 tone = vec2(1.0);
  vec3 tiltA = vec3(0.0);
  vec3 tiltB = vec3(0.0);
  for (int s = 0; s < 3 + u_zero; s++) {
    // (Its shapes gone under the pixel: left unread, their mean.)
    float keep = 1.0 - smoothstep(G_REPEAT[s] / ${f(FADES[0])}, G_REPEAT[s] / ${f(FADES[1])}, px);
    if (keep <= 0.0) continue;
    vec2 g = vec2(0.0);
    // (Each material, each plane in turn, chosen, not indexed: j a material, pl a plane.)
    for (int i = 0; i < 6 + u_zero; i++) {
      bool first = i < 3;
      int pl = first ? i : i - 3;
      float wp = pl == 0 ? planes.x : pl == 1 ? planes.y : planes.z;
      if (wp <= 0.02 || (first ? shares.x : shares.y) <= 0.0) continue;
      vec2 pp = pl == 0 ? at.xz : pl == 1 ? at.zy : at.xy;
      vec2 px_ = pl == 0 ? dx.xz : pl == 1 ? dx.zy : dx.xy;
      vec2 py_ = pl == 0 ? dy.xz : pl == 1 ? dy.zy : dy.xy;
      vec3 r = groundRead(first ? mats.x : mats.y, s, pp, px_, py_);
      vec3 t = keep * wp * (pl == 0 ? vec3(r.y, 0.0, r.z) : pl == 1 ? vec3(0.0, r.z, r.y) : vec3(r.y, r.z, 0.0));
      if (first) {
        g.x += wp * r.x;
        tiltA += t;
      } else {
        g.y += wp * r.x;
        tiltB += t;
      }
    }
    tone *= 1.0 + keep * g;
  }
  float all = shares.x + shares.y + untextured;
  return vec4((tone.x * shares.x + tone.y * shares.y + untextured) / all, (tiltA * shares.x + tiltB * shares.y) / all);
}
// The planes' shares by the land's normal n: the ground's (its own up), the walls' where it is steep, sharply (seldom more than one read).
vec3 groundPlanes(vec3 n) {
  vec3 a = pow(abs(vec3(n.y, n.x, n.z)), vec3(6.0));
  return a / (a.x + a.y + a.z);
}`;

/** Each layer's mean, as the land's shader takes them (u_groundMeans): brightness, height, slope x, slope y, four a layer. */
export type Means = Float32Array;

/**
 * The textures of one world, on the graphics card: painted once its program is compiled (aside, never waited for), again only for another seed.
 * Till then `means` is null and the land is drawn as before (u_groundOn 0).
 */
export class GroundPaint {
  readonly tex: WebGLTexture;
  means: Means | null = null;
  /** The seed it was last painted for, and how long that took (ms, the painting's own; the card's work then, read back with the means). */
  seed: number | null = null;
  took = 0;
  private ref: ProgramRef;
  private fbo: WebGLFramebuffer;

  constructor(private gl: WebGL2RenderingContext) {
    this.tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.tex);
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, LEVELS, gl.RGBA8, PAINT_SIDE, PAINT_SIDE, LAYERS);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.REPEAT]] as const) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
    // (Seen low along the ground, as the land is: sharper with the card's anisotropic filtering, where it has it.)
    const aniso = gl.getExtension('EXT_texture_filter_anisotropic');
    if (aniso) gl.texParameterf(gl.TEXTURE_2D_ARRAY, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(8, gl.getParameter(aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT) as number));
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, null);
    this.fbo = gl.createFramebuffer()!;
    this.ref = requestProgram(gl, PAINT_VS, PAINT_FS);
  }

  /**
   * Paints the seed's textures if they aren't yet and the program is ready: whether they are painted. The first world's at once; another's, its frame the
   * page's in place of it (docs/ONE_SYSTEM_PLAN.md phase 6), a layer each call, then their copies, then their means without waiting for the card: painted
   * all at once they held the page some 50 ms, out in space where none of the ground is seen. The last world's grain is read meanwhile. Restores what it
   * changes of the card's state.
   */
  ready(seed: number): boolean {
    if (this.means && this.seed === seed) return true;
    const p = this.ref.get();
    if (!p) return false;
    const t0 = performance.now();
    if (!this.means) {
      const back = this.held();
      for (let layer = 0; layer < LAYERS; layer++) this.paint(p, seed, layer);
      this.copies();
      const means = new Float32Array(LAYERS * 4);
      const texel = new Uint8Array(4);
      this.eachMean((layer) => {
        this.gl.readPixels(0, 0, 1, 1, this.gl.RGBA, this.gl.UNSIGNED_BYTE, texel);
        for (let c = 0; c < 4; c++) means[layer * 4 + c] = texel[c]! / 255;
      });
      back();
      [this.means, this.seed, this.took] = [means, seed, performance.now() - t0];
      return true;
    }
    if (this.next?.seed !== seed) this.next = { seed, layer: 0, fence: null, buffer: this.next?.buffer ?? this.gl.createBuffer()! };
    if (this.step(p, this.next)) [this.seed, this.took, this.next] = [seed, performance.now() - t0, null];
    return true;
  }
  /** Another world's being painted: how many layers are, then the card's work on their means waited for, and where they go. */
  private next: { seed: number; layer: number; fence: WebGLSync | null; buffer: WebGLBuffer } | null = null;
  /** A step of it: whether it was the last. */
  private step(p: NonNullable<ReturnType<ProgramRef['get']>>, n: NonNullable<GroundPaint['next']>): boolean {
    const gl = this.gl;
    if (n.fence) {
      const state = gl.clientWaitSync(n.fence, 0, 0);
      if (state !== gl.ALREADY_SIGNALED && state !== gl.CONDITION_SATISFIED) return false;
      gl.deleteSync(n.fence);
      const texels = new Uint8Array(LAYERS * 4);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, n.buffer);
      gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, texels);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      gl.deleteBuffer(n.buffer);
      this.means = Float32Array.from(texels, (t) => t / 255);
      return true;
    }
    const back = this.held();
    if (n.layer < LAYERS) this.paint(p, n.seed, n.layer);
    else if (n.layer === LAYERS) this.copies();
    else {
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, n.buffer);
      gl.bufferData(gl.PIXEL_PACK_BUFFER, LAYERS * 4, gl.STREAM_READ);
      this.eachMean((layer) => gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, layer * 4));
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      n.fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    }
    n.layer++;
    back();
    return false;
  }
  /** One layer painted: one of a material's. */
  private paint(p: NonNullable<ReturnType<ProgramRef['get']>>, seed: number, layer: number) {
    const gl = this.gl;
    gl.useProgram(p.program);
    gl.uniform1ui(p.u.u_seed!, seed >>> 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.viewport(0, 0, PAINT_SIDE, PAINT_SIDE);
    gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, this.tex, 0, layer);
    gl.uniform1i(p.u.u_material!, Math.floor(layer / VARIANTS));
    gl.uniform1i(p.u.u_variant!, layer % VARIANTS);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  /** All the layers' smaller copies. */
  private copies() {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + GROUND_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.tex);
    gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
  }
  /** Each layer's mean, its smallest copy, one texel, bound to be read. */
  private eachMean(read: (layer: number) => void) {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    for (let layer = 0; layer < LAYERS; layer++) {
      gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, this.tex, LEVELS - 1, layer);
      read(layer);
    }
  }
  /** The card's state as it is, made ready for painting; what puts it back. */
  private held(): () => void {
    const gl = this.gl;
    const was = {
      fbo: gl.getParameter(gl.FRAMEBUFFER_BINDING) as WebGLFramebuffer | null,
      read: gl.getParameter(gl.READ_FRAMEBUFFER_BINDING) as WebGLFramebuffer | null,
      view: gl.getParameter(gl.VIEWPORT) as Int32Array,
      program: gl.getParameter(gl.CURRENT_PROGRAM) as WebGLProgram | null,
      unit: gl.getParameter(gl.ACTIVE_TEXTURE) as number,
      on: [gl.DEPTH_TEST, gl.BLEND, gl.CULL_FACE, gl.SCISSOR_TEST, gl.STENCIL_TEST].map((cap) => [cap, gl.isEnabled(cap)] as const),
      mask: gl.getParameter(gl.COLOR_WRITEMASK) as boolean[],
    };
    for (const [cap] of was.on) gl.disable(cap);
    gl.colorMask(true, true, true, true);
    return () => {
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
      gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, null, 0, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, was.fbo);
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, was.read);
      gl.viewport(was.view[0]!, was.view[1]!, was.view[2]!, was.view[3]!);
      gl.useProgram(was.program);
      gl.activeTexture(was.unit);
      for (const [cap, on] of was.on) if (on) gl.enable(cap);
      gl.colorMask(was.mask[0]!, was.mask[1]!, was.mask[2]!, was.mask[3]!);
    };
  }

  /** Its texture on its unit, its means and whether they are painted, for a program that reads GROUND_GLSL. */
  bind(u: Record<string, WebGLUniformLocation | null | undefined>) {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + GROUND_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.tex);
    gl.activeTexture(gl.TEXTURE0);
    if (u.u_ground) gl.uniform1i(u.u_ground, GROUND_UNIT);
    if (u.u_groundMeans && this.means) gl.uniform4fv(u.u_groundMeans, this.means);
    if (u.u_groundOn) gl.uniform1f(u.u_groundOn, this.means ? 1 : 0);
  }
}
