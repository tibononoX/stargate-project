// The forest's trees of make.ts drawn in the Witness's painterly way (the owner's choice, 2026-12-10): soft wrapped light, warm where the sun is
// and cool, sky-lit, in the shade, a crown darker and cooler inside, light through its leaves; its leaf cards cut to their shape; its bark painted
// in 3D along the way its wood runs, so it carries on through the forks. Each tree at three levels: in full, at its middle level (make.ts), and
// far off as an octahedral impostor (the owner's request, 2026-12-10; docs/RENDER_TRICKS.md section 9): the full tree baked once on the graphics
// card into a grid of pictures of itself seen from every way over it, its colour and, for the live light, its surface's way, depth and shade;
// drawn as one square turned to the eye, the three pictures nearest the eye's way blended, lit by the same rule as the tree. On a disc of grass,
// shadows cool on it (planar, by the stencil). For the 3D model viewer (models/ModelViewer.tsx), on a canvas of its own; Play in 3D's forest
// (camera/forest.ts) is drawn from the same materials and impostors, in its own light.
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { GL_ATTRIBUTES, releaseSurface, surfaceFor, type Surface } from '../../lib/glSurface.ts';
import { EVEN, type Look } from './kinds.ts';
import { LAND_GLSL, landAt, LANDS, slopeAt, type Land } from './lay.ts';
import { MAT, STRIDE, type Tree } from './make.ts';

type V3 = readonly [number, number, number];
/** What the eye is: its place and its ways (right, up, back from what it looks at), and px a metre at one metre off. */
export type TreeEye = { eye: V3; right: V3; up: V3; back: V3; focal: number };
/** How a tree is drawn: in full, at its middle level, or as its impostor. */
export type TreeLevel = 'full' | 'mid' | 'impostor';
/** A tree to draw: which, how, where its foot is (x, z, m), turned so far round its trunk (radians). */
/**
 * A tree to draw: which, how, where its foot is (x, z, m), turned so far round its trunk (radians); `shown`: the share of its pixels drawn, by a
 * dither fixed on the screen (from, to: 0 to 1; all of them if left out). Two levels of one tree fading into each other share them out.
 */
export type Planted = { tree: Tree; level: TreeLevel; at: readonly [number, number]; /** How high its foot is, m: the ground's height there, a stump's on it; the slope it meets there (lay.ts leanOf), and whether it lies along it, or stands. */ high?: number; lean?: readonly [number, number]; lies?: boolean; turn?: number; shown?: readonly [number, number]; look?: Look; size?: number };

/**
 * Where the levels change, m from the eye to the tree's middle, and over how many metres one fades into the next. In full to 18 m, not 30 (the owner's
 * request, 2026-12-13, the woods closed under one roof that day: their near trees took 6 ms of the card a frame at the gate, 4 so; 16 and 40 m took 3 but thinned
 * the crowns seen from above, 18 and 60 looked as before: frameProfile.mjs, d3d11 at 1920 by 1080).
 */
export const LEVEL_AT = { full: 18, mid: 60 } as const;
export const FADE_OVER = { full: 6, mid: 12 } as const;

/**
 * The level or levels a tree is drawn at, so far from the eye: one, or two through a fade, the next one's share of the pixels growing as the eye
 * goes back (the one going and the one coming take complementary pixels, so the tree never looks doubled or thinned).
 */
export function levelsAt(far: number): { level: TreeLevel; shown: readonly [number, number] }[] {
  for (const [near, next] of [['full', 'mid'], ['mid', 'impostor']] as const) {
    const [at, over] = [LEVEL_AT[near], FADE_OVER[near]];
    if (far < at - over / 2) return [{ level: near, shown: [0, 1] }];
    if (far < at + over / 2) {
      const k = (far - (at - over / 2)) / over;
      return [
        { level: near, shown: [k, 1] },
        { level: next, shown: [0, k] },
      ];
    }
  }
  return [{ level: 'impostor', shown: [0, 1] }];
}

/** The grass the trees stand on (camera/world.ts COLORS `grass`), and its material. */
const GRASS: V3 = [0.446, 0.529, 0.281];
const GROUND = 10;
/** How far the grass reaches, m. */
const GROUND_REACH = 70;
/** The impostor's pictures: so many a side (seen from so many ways), each so many px square. */
export const FRAMES = 12;
export const FRAME_PX = 128;
/** The sun the bark is painted under as it is baked (its moss on the shaded side). */
const BAKE_SUN: V3 = [-0.45, 0.72, 0.53];

/** The light, the same for the tree and its impostor: soft and wrapped, warm in the sun, cool and sky-lit in the shade. */
export const PAINT = `
vec3 paint(vec3 col, vec3 n, float foliage, float ao) {
  float nl = dot(n, u_sun);
  float d = foliage > 0.5 ? smoothstep(-0.25, 0.75, nl) : smoothstep(-0.05, 0.6, nl);
  vec3 shade = col * vec3(0.34, 0.44, 0.62) * ao;
  vec3 sunny = col * vec3(1.28, 1.2, 0.9);
  if (foliage > 0.5) sunny = mix(sunny, sunny * vec3(1.12, 1.14, 0.7) + vec3(0.03, 0.04, 0.0), 0.4);
  vec3 lit = mix(shade, sunny * mix(0.75, 1.0, ao), d);
  lit += (1.0 - d) * foliage * 0.1 * col * vec3(0.9, 1.1, 0.4);
  float lum = dot(lit, vec3(0.3, 0.59, 0.11)); lit = mix(vec3(lum), lit, 1.1);
  return pow(max(lit, 0.0), vec3(0.9));
}`;

/** The impostor's grid of ways: a way over the ground folded flat onto a square, -1 to 1 (a hemi-octahedron), and back; a picture's own frame. */
export const OCTAHEDRON = `
vec2 octOf(vec3 d) { d.y = max(d.y, 0.0); d /= abs(d.x) + abs(d.y) + abs(d.z); return vec2(d.x + d.z, d.x - d.z); }
vec3 wayOf(vec2 uv) { float x = 0.5 * (uv.x + uv.y), z = 0.5 * (uv.x - uv.y); return normalize(vec3(x, 1.0 - abs(x) - abs(z), z)); }
void frameOf(vec3 d, out vec3 right, out vec3 up) {
  vec3 r = cross(vec3(0.0, 1.0, 0.0), d);
  right = length(r) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(r);
  up = cross(d, right);
}`;

/** The dither two levels share a tree's pixels by: a noise fixed on the screen, even and fine (interleaved gradient noise); `shown` its share. */
export const SHOWN_GLSL = `
bool shownBy(vec2 shown) {
  float n = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  return n >= shown.x && n < shown.y;
}`;

/** A tree's materials (its bark, its leaves cut to their shape: `cut`, `painted`) and the shade inside its crown (`crownShade`). */
export const TREE_GLSL = `
uniform vec3 u_bark; uniform vec3 u_crown; uniform vec3 u_crownSize;
uniform highp int u_zero;
float h(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vn2(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + vec2(1, 1)), f.x), f.y); }
float fbm(vec2 p) { return 0.55 * vn2(p) + 0.3 * vn2(p * 2.03 + 7.1) + 0.15 * vn2(p * 4.1 + 3.3); }
float h3(vec3 p) { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float vn3(vec3 p) { vec3 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3(i), h3(i + vec3(1, 0, 0)), f.x), mix(h3(i + vec3(0, 1, 0)), h3(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(h3(i + vec3(0, 0, 1)), h3(i + vec3(1, 0, 1)), f.x), mix(h3(i + vec3(0, 1, 1)), h3(i + vec3(1, 1, 1)), f.x), f.y), f.z); }
float fbm3(vec3 p) { return 0.55 * vn3(p) + 0.3 * vn3(p * 2.03 + 7.1) + 0.15 * vn3(p * 4.1 + 3.3); }
// Cells in 3D: the gap to the nearest edge, and the cell's own number.
vec2 vor3(vec3 p) { vec3 i = floor(p); float d1 = 9.0, d2 = 9.0, id = 0.0;
  for (int z = -1; z <= 1 + u_zero; z++) for (int y = -1; y <= 1 + u_zero; y++) for (int x = -1; x <= 1 + u_zero; x++) {
    vec3 g = vec3(x, y, z); vec3 c = g + vec3(h3(i + g), h3(i + g + 19.7), h3(i + g + 41.3)) * 0.85;
    float d = length(c - fract(p)); if (d < d1) { d2 = d1; d1 = d; id = h3(i + g + 5.3); } else if (d < d2) d2 = d; }
  return vec2(d2 - d1, id); }
// Each leaf card cut to its leaf: u along it, v across (-1 to 1).
bool cut(int m, vec2 uv) {
  float u = uv.x, v = abs(uv.y);
  if (m == ${MAT.beechLeaf}) { float w = pow(max(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.0), 0.75) * (1.0 - 0.35 * u); w *= 0.86 + 0.14 * abs(sin(u * 21.0)); return u < 0.08 ? v > 0.07 : v > w; }
  if (m == ${MAT.oakLeaf}) { float x = clamp((u - 0.08) / 0.92, 0.0, 1.0); float w = pow(max(sin(3.1416 * x), 0.0), 0.6) * (1.0 - 0.25 * x) * (0.62 + 0.38 * pow(abs(sin(x * 3.1416 * 3.5)), 0.6)); return u < 0.08 ? v > 0.07 : v > w; }
  if (m == ${MAT.birchLeaf}) { float x = clamp((u - 0.1) / 0.9, 0.0, 1.0); float w = min(x * 2.2, (1.0 - x) * 1.35) * 0.95; w *= 0.88 + 0.12 * abs(sin(x * 30.0)); return u < 0.1 ? v > 0.06 : v > w; }
  if (m == ${MAT.sprig}) { float w = (1.0 - pow(u, 1.4)) * 0.95 + 0.05; float s = fract(u * 6.5 - v * 1.1); return v > w || (v > 0.22 && s > 0.58) || u > 0.98; }
  return false; }
// A tree's colour before the light, from its material: at its place in the tree's own frame, m; colour the corner's (the wood's: the way it
// runs); sun the way to the sun in the same frame; n its surface's way (the bark's relief bends it); whether it is a leaf.
vec3 painted(int mat, vec2 uv, vec3 at, vec3 colour, vec3 sun, inout vec3 n, out float foliage) {
  vec3 n0 = n; vec3 col = colour; foliage = 0.0;
  if (mat == ${MAT.spruceBark}) { col = u_bark * (0.9 + 0.18 * fbm(uv * vec2(8.0, 3.0))); }
  if (mat == ${MAT.oak} || mat == ${MAT.beech} || mat == ${MAT.birch}) {
    // The wood: the way it runs in the colour; the bark painted in 3D along it.
    vec3 A = normalize(colour); vec3 s1 = normalize(cross(A, normalize(vec3(0.31, 0.52, 0.79)))); vec3 s2 = cross(A, s1);
    vec3 q = vec3(dot(at, s1), dot(at, s2), dot(at, A));
    col = u_bark;
    if (mat == ${MAT.oak}) {
      // Oak, after the owner's photograph, kept quiet: long narrow ridges up the wood, splitting and joining, soft fissures between, now and then
      // a faint crack across a ridge; the tops a little greyer; hardly any relief.
      vec3 qq = q * vec3(15.0, 15.0, 0.9); qq.xy += 0.35 * vec2(vn3(q * vec3(2.0, 2.0, 0.4)), vn3(q * vec3(2.0, 2.0, 0.4) + 5.0));
      vec2 pl = vor3(qq); float id = pl.y;
      float along = q.z * (2.0 + 1.2 * fract(id * 13.7)) + id * 9.0;
      float crack = smoothstep(0.06, 0.0, abs(fract(along) - 0.5) * 2.0 - 0.9) * step(0.8, fract(id * 7.3 + floor(along) * 0.37));
      float rough = vn3(q * vec3(30.0, 30.0, 6.0));
      float H = smoothstep(0.0, 0.16, pl.x) * (1.0 - 0.3 * crack) * (0.95 + 0.05 * rough);
      vec3 dpx = dFdx(at), dpy = dFdy(at); vec3 r1 = cross(dpy, n), r2 = cross(n, dpx); float det = dot(dpx, r1);
      n = normalize(abs(det) * n - sign(det) * (dFdx(H) * r1 + dFdy(H) * r2) * 0.0015);
      vec3 deep = u_bark * 0.84, top = mix(u_bark * 1.04, vec3(0.42, 0.39, 0.35), 0.06 + 0.08 * vn3(q * vec3(3.0, 3.0, 0.8)));
      col = mix(deep, top * (0.97 + 0.05 * rough), H) * (0.97 + 0.06 * id);
      float moss = smoothstep(1.4, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3(q * vec3(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
      col = mix(col, vec3(0.3, 0.42, 0.16), moss * 0.6);
    }
    if (mat == ${MAT.beech}) {
      // Beech: smooth, cool silver-grey; soft round patches a little lighter or darker, laid where they are on the wood, never streaked along it
      // (streaks swirled at the forks: no marbling, the owner's); a few dark eyes where branches were; faint green algae on the shaded side; moss
      // low down.
      col *= 0.82 + 0.3 * fbm3(at * 1.4);
      col = mix(col, col * 1.15 + vec3(0.02, 0.025, 0.03), smoothstep(0.56, 0.7, fbm3(at * 2.9 + 4.0)) * 0.6);
      col = mix(col, col * vec3(0.74, 0.74, 0.74), smoothstep(0.6, 0.72, fbm3(at * 2.2 + 9.0)) * 0.55);
      col *= 0.97 + 0.05 * vn3(at * 16.0);
      vec3 e = q * vec3(2.6, 2.6, 0.9); vec3 f = fract(e) - 0.5;
      float eye = step(0.84, h3(floor(e))) * smoothstep(1.05, 0.75, length(f / vec3(0.3, 0.3, 0.06)));
      col = mix(col, col * 0.5, eye * 0.75);
      float green = smoothstep(0.58, 0.76, fbm3(at * 1.8 + 2.0)) * smoothstep(0.3, -0.4, dot(n0, sun));
      col = mix(col, col * vec3(0.88, 0.96, 0.86), green * 0.5);
      col = mix(col, vec3(0.32, 0.44, 0.18), smoothstep(1.2, 0.0, at.y) * smoothstep(0.5, 0.72, fbm3(at * 4.0)) * 0.7);
    }
    if (mat == ${MAT.birch}) {
      // Birch: white, its dashes across, dark marks, black at the foot.
      float dash = step(0.74, vn3(q * vec3(9.0, 9.0, 32.0))); float mark = smoothstep(0.66, 0.72, fbm3(q * vec3(4.0, 4.0, 1.3)));
      float foot = smoothstep(1.8, 0.2, at.y) * smoothstep(0.35, 0.6, fbm3(q * vec3(6.0, 6.0, 4.0)));
      col = vec3(0.9, 0.88, 0.82) * (0.94 + 0.08 * vn3(q * vec3(14.0, 14.0, 3.0))); col = mix(col, vec3(0.12, 0.11, 0.1), max(max(dash * 0.85, mark), foot));
    }
  }
  if (mat == ${MAT.oakLeaf} || mat == ${MAT.birchLeaf} || mat == ${MAT.beechLeaf}) {
    float v = abs(uv.y); col *= 1.0 + 0.1 * smoothstep(0.06, 0.0, v) * step(0.08, uv.x); col *= 0.94 + 0.12 * uv.x; foliage = 1.0; }
  if (mat == ${MAT.sprig}) { float v = abs(uv.y); col *= 0.9 + 0.2 * uv.x; col *= 1.0 + 0.08 * smoothstep(0.05, 0.0, v); foliage = 1.0; }
  return col;
}
// Inside the crown it is darker and cooler: the light left there, 0.42 to 1.
float crownShade(vec3 at, float foliage) { return foliage > 0.5 ? mix(0.42, 1.0, smoothstep(0.25, 1.0, length((at - u_crown) / u_crownSize))) : 1.0; }`;

const VS = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec3 a_mat;
uniform mat4 u_view;
uniform int u_pass;
uniform vec3 u_sun;
uniform vec3 u_offset;
out vec3 v_normal; out vec3 v_colour; out vec3 v_at; flat out int v_mat; out vec2 v_uv;
void main() {
  v_normal = a_normal; v_colour = a_colour; v_at = a_at; v_mat = int(a_mat.x + 0.5); v_uv = a_mat.yz;
  vec3 q = a_at + u_offset;
  // Its shadow: laid on the ground along the sun.
  if (u_pass == 1) q = vec3(q.x - u_sun.x / u_sun.y * q.y, 0.002, q.z - u_sun.z / u_sun.y * q.y);
  gl_Position = u_view * vec4(q, 1.0);
}`;

// Pass 0 its colours, 1 its shadow, 2 baked into its impostor's pictures (the colour before the light; the surface's way in the picture's own
// frame, its depth along the way it is seen, its shade inside the crown).
const FS = `#version 300 es
precision highp float; precision highp int;
in vec3 v_normal; in vec3 v_colour; in vec3 v_at; flat in int v_mat; in vec2 v_uv;
uniform int u_pass; uniform vec3 u_sun;
uniform vec2 u_shown;
uniform vec3 u_centre; uniform float u_radius; uniform vec3 u_frameRight; uniform vec3 u_frameUp; uniform vec3 u_frameBack;
// How much it is stretched each way as it is baked, across and up (squashOf): its depth in its pictures as they have it.
uniform vec3 u_squash;
layout(location = 0) out vec4 o;
layout(location = 1) out vec4 o1;
${PAINT}
${SHOWN_GLSL}
${TREE_GLSL}
void main() {
  o1 = vec4(0.0);
  if (cut(v_mat, v_uv)) discard;
  if (u_pass != 2 && !shownBy(u_shown)) discard;
  if (u_pass == 1) { o = vec4(0, 0, 0, 1); return; }
  vec3 n = normalize(v_normal);
  float foliage = 0.0;
  vec3 col = v_mat == ${GROUND} ? v_colour : painted(v_mat, v_uv, v_at, v_colour, u_sun, n, foliage);
  if (v_mat == ${GROUND}) { col *= 0.8 + 0.3 * fbm(v_at.xz * 1.4); col = mix(col, vec3(0.5, 0.42, 0.28), smoothstep(0.62, 0.75, fbm(v_at.xz * 0.6 + 4.0)) * 0.5); }
  float ao = crownShade(v_at, foliage);
  if (u_pass == 2) {
    o = vec4(col, 1.0);
    o1 = vec4(0.5 + 0.5 * vec2(dot(n, u_frameRight), dot(n, u_frameUp)), 0.5 + 0.5 * dot((v_at - u_centre) * u_squash, u_frameBack) / u_radius, foliage > 0.5 ? 0.25 + 0.75 * ao : 0.0);
    return;
  }
  o = vec4(paint(col, n, foliage, ao), 1.0);
}`;

/**
 * The flora's trees (kinds.ts), drawn by a program of their own: Play in 3D's forest (camera/forest.ts) keeps TREE_GLSL and its sources as they are
 * until they stand in it. Their year: each leaf's own number (make.ts `treeOf` `loose`: 0.449 times it over its material's) says when it falls, whether
 * it is a flower or a fruit, and how far its colour goes from the season's first tone to its second (`Look`, kinds.ts). Their new leaves, twigs and barks.
 */
export const FLORA_GLSL = `
uniform vec3 u_toneA; uniform vec3 u_toneB; uniform float u_leaves; uniform vec4 u_bloom; uniform vec4 u_fruit; uniform float u_buds;
bool head(int m);
bool leafy(int m) { return m == ${MAT.beechLeaf} || m == ${MAT.oakLeaf} || m == ${MAT.birchLeaf} || m == ${MAT.sprig} || m == ${MAT.needles} || m == ${MAT.tufts} || m == ${MAT.feather}
  || m == ${MAT.frond} || m == ${MAT.fan} || m == ${MAT.fern} || m == ${MAT.lance} || m == ${MAT.hand} || m == ${MAT.bud} || m == ${MAT.strap} || m == ${MAT.blade}
  || head(m) || m == ${MAT.fungus} || m == ${MAT.bead} || m == ${MAT.paddle} || m == ${MAT.heart} || m == ${MAT.beard} || m == ${MAT.lily}; }
// A flower's head: a cup, a spike, an umbel, a globe (make.ts, flower), a bud of its form.
bool head(int m) { return m == ${MAT.cup} || m == ${MAT.spike} || m == ${MAT.umbel} || m == ${MAT.globe}; }
// What its year makes of a card, by its own number: 2 a fruit, 1 a flower, 0 as it is, -1 fallen. Bark and twigs stay.
int yearOf(int m, float k) {
  if (!leafy(m)) return 0;
  // (A bud is a flower or a fruit, else nothing; so is a flower's head. Grass blades, an agave's swords, a mushroom never flower themselves, nor
  // any leaf of a look whose flowers are its buds, u_buds: their flowers are their buds.)
  bool bud = m == ${MAT.bud} || head(m);
  // (Beards of moss stay all year, on a bare tree too.)
  if (m == ${MAT.beard}) return 0;
  if (!bud && (m == ${MAT.strap} || m == ${MAT.blade} || m == ${MAT.fungus} || m == ${MAT.bead} || m == ${MAT.beard} || u_buds > 0.5)) return k < u_leaves ? 0 : -1;
  if (k < u_fruit.a) return 2;
  if (k < u_fruit.a + u_bloom.a) return 1;
  return !bud && k < u_leaves ? 0 : -1;
}
// Round heads of flowers, or of berries, in cells along the card.
bool heads(vec2 uv, vec2 cells, float r) {
  vec2 g = vec2(uv.x, uv.y * 0.5 + 0.5) * cells; vec2 i = floor(g); vec2 f = fract(g) - 0.5;
  vec2 c = (vec2(h(i + 1.3), h(i + 7.9)) - 0.5) * 0.35;
  return length(f - c) > r * (0.8 + 0.4 * h(i + 3.1));
}
// The distance from a point to a segment, in the card's own measure (its length along u, so many times less across v).
float toSegment(vec2 p, vec2 a, vec2 b) { vec2 pa = p - a, ba = b - a; return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0)); }
// A card of leaves (the flora's broadleaves): a twig along it with four pairs of leaves and one at its end, each about a third of the card long, a
// little wider than life: smaller than Play in 3D's one leaf a card, bigger than real ones, the card as full (the owner, 2026-12-13: one big leaf
// too big beside a man; real-size ones too small, the crown too thin, and dear). An oak's lobed, a beech's oval, a birch's toothed, an acacia's
// narrow feathers, combed. A point's pair found from where it is: five leaves tested a pixel, whatever the card. Which leaf (9: the twig), or -1.
float leafWidth(int m, float x) {
  if (x < 0.1) return 0.04;
  if (m == ${MAT.feather}) return 0.2 * pow(sin(3.1416 * x), 0.5) * (0.6 + 0.4 * abs(sin(x * 48.0)));
  if (m == ${MAT.lance}) return 0.14 * pow(sin(3.1416 * x), 0.6) * (1.0 - 0.2 * x);
  if (m == ${MAT.oakLeaf}) return 0.36 * pow(sin(3.1416 * x), 0.7) * (0.6 + 0.4 * abs(sin(x * 11.0)));
  if (m == ${MAT.birchLeaf}) return 0.44 * min(x * 2.3, (1.0 - x) * 1.4) * (0.88 + 0.12 * abs(sin(x * 30.0)));
  return 0.34 * pow(sin(3.1416 * x), 0.8) * (1.0 - 0.3 * x);
}
bool inLeaf(int m, vec2 p, vec2 base, vec2 d, float l) {
  vec2 q = p - base;
  float x = dot(q, d) / l;
  return x >= 0.0 && x <= 1.0 && abs(dot(q, vec2(-d.y, d.x))) / l < leafWidth(m, x);
}
int leafOf(int m, vec2 uv) {
  vec2 p = vec2(uv.x, uv.y * 0.42);
  if (abs(p.y) < 0.012 * (1.3 - uv.x) && uv.x > 0.02 && uv.x < 0.8) return 9;
  bool oak = m == ${MAT.oakLeaf};
  // (The pairs' feet along the twig at 0.06, 0.22, 0.38, 0.54; a leaf reaches some 0.22 further along: this pair and the one before.)
  float last = clamp(floor((uv.x - 0.06) / 0.16), 0.0, 3.0);
  for (int dj = 0; dj < 2; dj++) {
    float j = last - float(dj);
    if (j < 0.0) break;
    for (int s = 0; s < 2; s++) {
      int i = int(j) * 2 + s;
      float h1 = h(vec2(float(i), 4.1)), h2 = h(vec2(float(i), 9.3));
      vec2 d = normalize(vec2(0.62 + 0.3 * (h1 - 0.5), (s == 0 ? 1.0 : -1.0) * (0.72 + 0.2 * (h2 - 0.5))));
      float l = 0.36 * (0.88 + 0.24 * h2) * (oak ? 0.9 + 0.2 * j / 3.0 : 1.0 - 0.15 * j / 3.0);
      if (inLeaf(m, p, vec2(0.06 + 0.16 * j + 0.05 * float(s), 0.0), d, l)) return i;
    }
  }
  return inLeaf(m, p, vec2(0.62, 0.0), vec2(1.0, 0.0), 0.38) ? 8 : -1;
}
bool smallLeaves(int m) { return m == ${MAT.oakLeaf} || m == ${MAT.beechLeaf} || m == ${MAT.birchLeaf} || m == ${MAT.feather} || m == ${MAT.lance}; }
// The jungle's big leaves, one a card (the flora's): a feather palm's frond, its leaflets combed forwards from a bare stalk; a fan palm's fan, pleated,
// cut into points to half way; a tree fern's frond, cut three times over into lace; cecropia's hand of deep lobes. Whether a point is off it.
bool offBigLeaf(int m, vec2 uv) {
  float u = uv.x, v = abs(uv.y);
  if (m == ${MAT.frond}) {
    if (v < 0.05) return false;
    float w = 0.95 * pow(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.5);
    return u < 0.08 || v > w || fract(u * 34.0 - v * 2.2) > 0.5;
  }
  if (m == ${MAT.fern}) {
    if (v < 0.035) return false;
    float w = 0.9 * pow(sin(3.1416 * clamp((u - 0.05) / 0.95, 0.0, 1.0)), 0.7) * (1.0 - 0.3 * u);
    return u < 0.05 || v > w || fract(u * 26.0 - v * 0.8) > 0.46 || fract(v * 17.0 + u * 9.0) > 0.68;
  }
  vec2 p = vec2(u, uv.y * 0.8);
  float r = length(p), a = atan(p.y, p.x);
  if (m == ${MAT.fan}) return r > 0.95 || abs(a) > 1.4 || (r > 0.5 && fract(a * 5.2 + 0.5) < 0.12);
  // (Cecropia's hand round the card's middle, its stalk under it: nine lobes cut nearly to the centre.)
  vec2 c = vec2((u - 0.5) * 2.0, uv.y);
  float rc = length(c), ac = atan(c.y, c.x);
  if (m == ${MAT.hand}) return rc > 0.95 * (0.3 + 0.7 * pow(abs(cos(ac * 4.5)), 0.5));
  if (m == ${MAT.paddle}) {
    if (v < 0.05) return false;
    float w = 0.95 * pow(sin(3.1416 * clamp((u - 0.03) / 0.97, 0.0, 1.0)), 0.35);
    float tear = floor(u * 11.0);
    return v > w || (v > 0.2 + 0.5 * h(vec2(tear, 5.0)) && abs(fract(u * 11.0) - 0.5) < 0.04);
  }
  if (m == ${MAT.heart}) return v > 0.95 * pow(sin(3.1416 * (0.1 + 0.9 * u)), 0.65) * (1.0 - 0.3 * u) || (u < 0.16 && v < 0.3 * (1.0 - u / 0.16));
  return false;
}
bool bigLeaf(int m) { return m == ${MAT.frond} || m == ${MAT.fan} || m == ${MAT.fern} || m == ${MAT.hand} || m == ${MAT.paddle} || m == ${MAT.heart}; }
// A banana's paddle, rounded at both ends, torn from its edge towards its midrib in strips; an elephant ear's heart, its two lobes either side of
// the stalk; a beard of moss, strands hanging, ragged at their ends; cast-up weed, forked straps with bladders.
bool offStrips(int m, vec2 uv) {
  float u = uv.x, v = abs(uv.y);
  if (m == ${MAT.beard}) return fract(uv.y * 4.0 + 0.3 * sin(u * 9.0)) > 0.55 || u > 0.55 + 0.45 * h(vec2(floor(uv.y * 4.0 + 0.3 * sin(u * 9.0)), 2.0));
  float x = clamp(u * 5.0, 0.0, 5.0), cell = floor(x);
  float strap = abs(uv.y - (h(vec2(cell, 1.0)) - 0.5) * 1.2) * 4.0;
  return strap > 0.5 && length(vec2(fract(x) - 0.5, strap - 0.9)) > 0.3 || u > 0.98;
}
// A flower's head, in flower (is 1) or gone to seed (is 2): a cup of five petals; an umbel, a plate of small flowers; a globe, ragged; a spike, florets
// narrowing up its card (u: 0 at its foot). Their seed heads smaller: a round pod, brown dots, white fluff, thin pods.
bool offHead(int m, vec2 uv, int is) {
  vec2 p = vec2((uv.x - 0.5) * 2.0, uv.y);
  float r = length(p), a = atan(p.y, p.x);
  if (m == ${MAT.cup}) return is == 1 ? r > 0.95 * (0.68 + 0.32 * abs(cos(a * 2.5))) : r > 0.35;
  if (m == ${MAT.umbel}) { vec2 g = fract(p * 5.0) - 0.5; return r > 0.95 || length(g) > (is == 1 ? 0.44 : 0.26); }
  if (m == ${MAT.globe}) return r > (is == 1 ? 0.9 * (0.84 + 0.16 * sin(a * 18.0)) : 0.85 * (0.78 + 0.22 * sin(a * 30.0)));
  float w = is == 1 ? 0.95 * pow(1.0 - uv.x, 0.45) * (0.6 + 0.4 * abs(sin(uv.x * 26.0))) : 0.35 * (1.0 - uv.x);
  return abs(uv.y) > w || uv.x < 0.02;
}
// An agave's or aloe's sword: thick, tapering to a dark point, toothed along its edges. Grass: three blades a card, tapering, spreading a little.
bool offBlade(int m, vec2 uv) {
  float u = uv.x, v = abs(uv.y);
  if (m == ${MAT.strap}) return v > 0.95 * pow(1.0 - u, 0.7) * (0.93 + 0.07 * abs(sin(u * 70.0))) || u > 0.99;
  float c = (abs(uv.y) < 0.33 ? 0.0 : sign(uv.y) * 0.62) * (0.45 + 0.55 * u);
  return abs(uv.y - c) > 0.3 * (1.0 - 0.9 * u) || u > 0.985;
}
bool cutFlora(int m, vec2 uv, int is) {
  if (is < 0) return true;
  if (head(m)) return offHead(m, uv, is);
  // (A bud card's flowers or fruit fewer and bigger: three along it, a cactus's flower, an agave's plate, a grass head's tuft.)
  if (m == ${MAT.bud} && is > 0) return heads(uv, vec2(3.0, 1.0), is == 1 ? 0.44 : 0.32);
  if (is == 1) return uv.x < 0.05 || heads(uv, vec2(5.0, 2.0), 0.4);
  if (is == 2) return uv.x < 0.12 || heads(uv, vec2(7.0, 2.5), 0.22);
  if (smallLeaves(m)) return leafOf(m, uv) < 0;
  if (m == ${MAT.beard} || m == ${MAT.wrack}) return offStrips(m, uv);
  // (A lily's pad: round, a notch cut into it from its edge to its middle.)
  if (m == ${MAT.lily}) { vec2 p = vec2((uv.x - 0.5) * 2.0, uv.y); return length(p) > 0.96 || (p.x > 0.0 && abs(p.y) < 0.12 * p.x + 0.01); }
  if (bigLeaf(m)) return offBigLeaf(m, uv);
  if (m == ${MAT.strap} || m == ${MAT.blade}) return offBlade(m, uv);
  float u = uv.x, v = abs(uv.y);
  // Pine needles: a brush, long needles fanning forward from the twig, densest at its end.
  // (Three brushes along a twig, to one side and the other: each a pine's shoot, its needles a few centimetres, not one brush the card's size.)
  if (m == ${MAT.needles}) {
    if (abs(uv.y) < 0.035 * (1.0 - 0.5 * u) && u < 0.95) return false;
    float tile = floor(u * 3.0); float uu = fract(u * 3.0); float side = mod(tile, 2.0) < 0.5 ? 1.0 : -1.0;
    float vv = abs((uv.y - side * 0.38) * 1.9);
    float w = 0.96 * smoothstep(0.0, 0.42, uu) * (1.0 - 0.28 * uu); float s = fract(uu * 6.5 - vv * 1.3);
    return vv > w || (vv > 0.06 && s > 0.42) || uu > 0.985;
  }
  // Larch: soft tufts of needles in a row along a thin twig.
  // (Twelve small tufts on short spurs either side of a thin twig: a larch's, a few centimetres across, not five the card's width.)
  if (m == ${MAT.tufts}) { if (v < 0.03 && u < 0.97) return false; float n = 10.0; float i = floor(u * n); float c = (i + 0.5) / n; float side = mod(i, 2.0) < 0.5 ? 1.0 : -1.0; vec2 p = vec2((u - c) * n * 0.8, (uv.y - side * 0.24) * 1.05); return length(p) > 0.5 + 0.12 * sin(atan(p.y, p.x) * 13.0); }
      // A bare twig: its stem, and four side twigs forking off it, fine, never thinner than half a pixel: far off, a haze. (Their shadow as fine as they
  // are: laid flat on the ground, a card's pixels are no measure.)
  if (m == ${MAT.twig}) {
    vec2 p = vec2(u, uv.y * 0.34);
    float aa = u_pass == 1 ? 0.0 : 0.45 * fwidth(p.y);
    // (Thinner while its leaves are on, far off too: under them, twigs are hardly seen; bare, they are a haze.)
    float bare = 1.0 - 0.6 * u_leaves;
    if (abs(p.y) < max(mix(0.014, 0.004, u), aa) * bare && u < 0.97) return false;
    for (int i = 0; i < 4 + u_zero; i++) {
      float u0 = 0.16 + 0.19 * float(i);
      vec2 a = vec2(u0, 0.0), b = vec2(min(u0 + 0.32, 0.98), (i % 2 == 0 ? 0.26 : -0.26) * (0.8 + 0.4 * h(vec2(float(i), 2.0))));
            if (toSegment(p, a, b) < max(mix(0.008, 0.0025, (u - u0) / 0.32), aa) * bare) return false;
    }
    return true;
  }
  return cut(m, uv);
}
// A leaf's colour at this moment of its year: a flower's, a fruit's, or its own times the season's tone.
vec3 year(vec3 col, vec2 uv, float k, int is) {
  if (is == 1) return u_bloom.rgb * (0.86 + 0.2 * uv.x);
  if (is == 2) return u_fruit.rgb * (0.82 + 0.36 * h(floor(uv * vec2(7.0, 2.5))));
  return col * mix(u_toneA, u_toneB, k);
}
// As painted(), with the flora's barks (small scales; a pine's grey plates below, thin orange flakes above), twigs and needles, and the year.
vec3 paintedFlora(int mat, vec2 uv, vec3 at, vec3 colour, vec3 sun, inout vec3 n, out float foliage, float k, int is) {
  foliage = 0.0;
  if (mat == ${MAT.scales} || mat == ${MAT.pine}) {
    vec3 n0 = n; vec3 A = normalize(colour); vec3 s1 = normalize(cross(A, normalize(vec3(0.31, 0.52, 0.79)))); vec3 s2 = cross(A, s1);
    vec3 q = vec3(dot(at, s1), dot(at, s2), dot(at, A));
    float upper = mat == ${MAT.pine} ? smoothstep(0.3, 0.55, at.y / max(1.0, u_crown.y + u_crownSize.y)) : 0.0;
    vec2 pl = vor3(q * mix(mat == ${MAT.pine} ? vec3(5.0, 5.0, 1.7) : vec3(11.0, 11.0, 6.0), vec3(13.0, 13.0, 5.0), upper));
    float H = smoothstep(0.0, mat == ${MAT.pine} ? 0.12 : 0.18, pl.x);
    vec3 dpx = dFdx(at), dpy = dFdy(at); vec3 r1 = cross(dpy, n), r2 = cross(n, dpx); float det = dot(dpx, r1);
    n = normalize(abs(det) * n - sign(det) * (dFdx(H) * r1 + dFdy(H) * r2) * mix(mat == ${MAT.pine} ? 0.003 : 0.0012, 0.0005, upper));
    vec3 grey = mat == ${MAT.pine} ? vec3(0.37, 0.32, 0.28) : u_bark;
    vec3 col = mix(grey * 0.72, grey * (0.96 + 0.14 * pl.y), H);
    col = mix(col, u_bark * (0.9 + 0.2 * pl.y) * (0.9 + 0.15 * vn3(q * vec3(22.0, 22.0, 5.0))), upper);
    float moss = smoothstep(1.3, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3(q * vec3(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
    return mix(col, vec3(0.3, 0.42, 0.16), moss * 0.55);
  }
  if (mat == ${MAT.twig}) return colour * (0.82 + 0.3 * uv.x);
  // A palm's or bamboo's ringed trunk (v, metres along it): a darker ring every 22 cm. A mossy bark: moss over most of it, all round.
  if (mat == ${MAT.rings}) { float d = abs(fract(uv.y / 0.22) - 0.5); return u_bark * (0.92 + 0.14 * fbm(vec2(uv.x * 3.0, uv.y * 0.6))) * (1.0 - 0.35 * smoothstep(0.43, 0.5, d)); }
  if (mat == ${MAT.moss}) { vec3 q = at * 4.0; float f = fbm3(q); return mix(u_bark * 0.85, vec3(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3(q * 3.0)), smoothstep(0.3, 0.55, f) * 0.8 + 0.12); }
  // A cactus's skin: ribs (u: a crest at each whole number), pale stars of spines along their crests every few centimetres; a pad's, dotted
  // all over with them (uv: metres on the pad). Red earth: crumbly, streaked by the rain running down, damp at its foot.
  if (mat == ${MAT.cactus} || mat == ${MAT.pad}) {
    vec3 skin = u_bark * (0.88 + 0.2 * fbm(uv * vec2(3.0, 1.2)));
    float spine;
    if (mat == ${MAT.cactus}) { float crest = 1.0 - smoothstep(0.03, 0.12, abs(fract(uv.x + 0.5) - 0.5)); spine = crest * smoothstep(0.22, 0.08, abs(fract(uv.y / 0.04) - 0.5)); skin *= 0.86 + 0.14 * crest; }
    else { vec2 g = fract(uv / 0.035) - 0.5; spine = smoothstep(0.16, 0.06, length(g)); }
    return mix(skin, vec3(0.86, 0.82, 0.66), spine * 0.6);
  }
  if (mat == ${MAT.earth}) {
    float streak = fbm(vec2(atan(at.z, at.x) * 4.0, at.y * 0.4));
    return u_bark * (0.78 + 0.3 * fbm3(at * 3.0)) * (0.9 + 0.18 * streak) * (0.82 + 0.18 * smoothstep(0.0, 0.5, at.y));
  }
  // A flower's head as the year says, a cup's heart yellow. A cushion: tiny rosettes, pink stars over it while the year has flowers. Pale lichen:
  // a grey-white sponge. A mushroom: its cap's colour, white spots on a red one, its gills darker. A fallen trunk's bark, moss on what faces the sky.
  if (head(mat)) {
    foliage = 1.0;
    vec3 c = year(colour, uv, k, is);
    return mat == ${MAT.cup} && is == 1 ? mix(c, vec3(0.95, 0.78, 0.2), smoothstep(0.3, 0.14, length(vec2((uv.x - 0.5) * 2.0, uv.y)))) : c;
  }
  if (mat == ${MAT.cushion}) {
    vec3 c = u_bark * (0.78 + 0.32 * vn3(at * 70.0)) * (0.9 + 0.15 * fbm3(at * 12.0));
    return u_bloom.a > 0.0 ? mix(c, u_bloom.rgb, smoothstep(0.6, 0.68, vn3(at * 55.0 + 3.1)) * min(1.0, u_bloom.a * 2.0)) : c;
  }
  if (mat == ${MAT.lichen}) return u_bark * (0.72 + 0.36 * fbm3(at * 30.0)) * (0.85 + 0.2 * vn3(at * 95.0));
  // (A glasswort's beads, fleshy, the season's colour: green, then red to purple.)
  if (mat == ${MAT.bead}) return year(colour * (0.9 + 0.15 * vn3(at * 40.0)), uv, k, is);
  if (mat == ${MAT.fungus}) {
    vec3 c = colour * (0.9 + 0.15 * fbm(uv * vec2(6.0, 30.0)));
    if (colour.r > 0.55 && colour.g < 0.3 && n.y > 0.3) c = mix(c, vec3(0.95, 0.93, 0.88), smoothstep(0.62, 0.68, vn3(at * 80.0)));
    return n.y < -0.3 ? c * 0.7 : c;
  }
  if (mat == ${MAT.log}) {
    vec3 bark = u_bark * (0.8 + 0.3 * fbm3(at * vec3(6.0, 2.0, 6.0)));
    return mix(bark, vec3(0.24, 0.36, 0.12) * (0.8 + 0.4 * vn3(at * 9.0)), smoothstep(0.25, 0.75, n.y + 0.3 * (fbm3(at * 3.0) - 0.5)));
  }
  // Its buds: as the year says, flowers or fruit. An agave's swords paler down their middle, dark at their points; grass green at its foot, straw
  // at its tips.
  if (mat == ${MAT.bud}) { foliage = 1.0; return year(colour, uv, k, is); }
  if (mat == ${MAT.strap}) { foliage = 1.0; return year(mix(colour * (0.9 + 0.16 * (1.0 - abs(uv.y))), colour * 0.45, smoothstep(0.88, 0.99, uv.x)), uv, k, is); }
  // (A blade redder than green is a dead one: the season does not turn it.)
  if (mat == ${MAT.blade}) { foliage = 1.0; vec3 c = mix(colour, colour * vec3(1.35, 1.25, 0.75), 0.6 * uv.x * uv.x); return colour.r > colour.g ? c : year(c, uv, k, is); }
  // Beards of moss grey-green, paler at their ends; cast-up weed dark and wet-shining, its card's own colour.
  if (mat == ${MAT.beard}) { foliage = 1.0; return year(colour * (0.85 + 0.3 * uv.x), uv, k, is); }
  // The mats' own stone, banded like an onion (its bands straight and faint, uneven: never a marbled swirl, the owner's rule); the living mat on
  // what faces the sky, its share the season's (u_leaves): thick and bright in the warm season, grey and cracked in the dry; its colour the
  // corner's times the season's tone.
  if (mat == ${MAT.matStone}) {
    float band = 0.5 + 0.3 * sin(at.y * 170.0) + 0.2 * sin(at.y * 61.0 + 1.3);
    vec3 stone = u_bark * (0.9 + 0.1 * band) * (0.9 + 0.12 * fbm3(at * 4.0));
    float top = smoothstep(0.25, 0.75, n.y) * smoothstep(1.0 - u_leaves, 1.25 - u_leaves, 0.55 + 0.45 * fbm3(at * 5.0));
    float crack = u_leaves < 0.6 ? smoothstep(0.05, 0.0, abs(fract(fbm3(at * 9.0) * 4.0) - 0.5)) : 0.0;
    return mix(stone, colour * mix(u_toneA, u_toneB, 0.5) * (0.8 + 0.3 * vn3(at * 30.0)), top * (1.0 - 0.7 * crack));
  }
  if (mat == ${MAT.lily}) { foliage = 1.0; vec2 p = vec2((uv.x - 0.5) * 2.0, uv.y); return year(colour * (0.85 + 0.15 * length(p) + 0.08 * sin(atan(p.y, p.x) * 14.0)), uv, k, is); }
  if (mat == ${MAT.wrack}) return colour * (0.8 + 0.3 * vn3(at * 20.0));
  // A banana's midrib pale; an elephant ear's veins.
  if (mat == ${MAT.paddle} || mat == ${MAT.heart}) {
    foliage = 1.0;
    float rib = mat == ${MAT.paddle} ? smoothstep(0.07, 0.03, abs(uv.y)) : smoothstep(0.05, 0.0, abs(abs(uv.y) - 0.5 * uv.x) * (1.0 - uv.x)) * 0.5;
    return year(mix(colour * (0.88 + 0.2 * uv.x), colour * 1.45 + 0.08, rib), uv, k, is);
  }
  // The big leaves: paler towards their tips, a fan's pleats in light and shade.
  if (bigLeaf(mat)) {
    foliage = 1.0;
    float pleat = mat == ${MAT.fan} ? 0.9 + 0.2 * abs(sin(atan(uv.y * 0.8, uv.x) * 26.0)) : 1.0;
    return year(colour * (0.86 + 0.22 * uv.x) * pleat, uv, k, is);
  }
  if (mat == ${MAT.needles} || mat == ${MAT.tufts}) {
    foliage = 1.0;
    return year(colour * (0.88 + 0.22 * uv.x) * (1.0 + 0.08 * smoothstep(0.05, 0.0, abs(uv.y))), uv, k, is);
  }
  // (Its leaves each a little lighter or darker, its twig darker.)
  if (smallLeaves(mat)) {
    foliage = 1.0;
    int i = leafOf(mat, uv);
    return year(i == 9 ? colour * 0.62 : colour * (0.86 + 0.26 * h(vec2(float(i), 1.7))), uv, k, is);
  }
  vec3 col = painted(mat, uv, at, colour, sun, n, foliage);
  return foliage > 0.5 ? year(col, uv, k, is) : col;
}`;
// (As VS, each tree turned round its trunk and of its own size: its light worked out in its own frame, the sun turned into it, its shadow by the world's.)
const FLORA_VS = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec3 a_mat;
uniform mat4 u_view;
uniform int u_pass;
uniform vec3 u_sunWorld;
uniform vec3 u_offset;
uniform float u_turn; uniform float u_size;
flat out float v_k; out vec3 v_normal; out vec3 v_colour; out vec3 v_at; flat out int v_mat; out vec2 v_uv;
vec3 turnedBy(vec3 v, float a) { float c = cos(a), s = sin(a); return vec3(c * v.x + s * v.z, v.y, -s * v.x + c * v.z); }
void main() {
  v_normal = a_normal; v_colour = a_colour; v_at = a_at; v_mat = int(a_mat.x + 0.5); v_uv = a_mat.yz;
  v_k = clamp((a_mat.x - floor(a_mat.x + 0.5)) / 0.449, 0.0, 1.0);
  vec3 q = u_offset + turnedBy(a_at * u_size, u_turn);
  if (u_pass == 1) q = vec3(q.x - u_sunWorld.x / u_sunWorld.y * q.y, 0.002, q.z - u_sunWorld.z / u_sunWorld.y * q.y);
  gl_Position = u_view * vec4(q, 1.0);
}`;
// A grown tree on the tree maker's ground (lay.ts): one that lies follows the slope; of one that stands its foot alone, its roots bent to it. Its shadow on the ground where the sun's line
// through each corner meets it, found step by step.
const ON_LAND = `${LAND_GLSL}
uniform vec2 u_lean; uniform float u_lies;
vec3 shadowOn(vec3 q, vec3 sun) {
  if (u_land == vec2(0.0)) return vec3(q.x - sun.x / sun.y * q.y, 0.002, q.z - sun.z / sun.y * q.y);
  vec3 p = q;
  for (int i = 0; i < 6; i++) p -= sun * ((p.y - landAt(p.xz)) / sun.y);
  return vec3(p.x, landAt(p.xz) + 0.04, p.z);
}`;
const GROWN_VS = FLORA_VS.replace('void main() {', `${ON_LAND}\nvoid main() {`)
  .replace('  if (u_pass == 1)', '  q.y += dot(u_lean, q.xz - u_offset.xz) * max(u_lies, 1.0 - smoothstep(0.0, 1.5, a_at.y * u_size));\n  if (u_pass == 1)')
  .replace('q = vec3(q.x - u_sunWorld.x / u_sunWorld.y * q.y, 0.002, q.z - u_sunWorld.z / u_sunWorld.y * q.y);', 'q = shadowOn(q, u_sunWorld);');
const FLORA_FS = FS.replace('in vec3 v_normal;', 'flat in float v_k; in vec3 v_normal;')
  .replace('void main() {', `${FLORA_GLSL}\nvoid main() {`)
  .replace('if (cut(v_mat, v_uv)) discard;', 'int is_ = yearOf(v_mat, v_k);\n  if (cutFlora(v_mat, v_uv, is_)) discard;')
  .replace('painted(v_mat, v_uv, v_at, v_colour, u_sun, n, foliage)', 'paintedFlora(v_mat, v_uv, v_at, v_colour, u_sun, n, foliage, v_k, is_)');
/** The flora's trees' shaders, drawn and baked as TREE_SOURCES' are. */
export const FLORA_SOURCES = (): readonly [string, string] => [FLORA_VS, FLORA_FS];
/** A cover between two of a pixel's samples given to one or the other by the pixel (alpha to coverage has so few): right on the whole. */
const DITHERED = `float dithered(float c) { return c > 0.99 ? 1.0 : clamp(c + 0.25 * (fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715)))) - 0.5), 0.0, 1.0); }`;
/**
 * The trees grown from a seed (species.ts): the flora's program, and one more material, a spray: a twig with its leaves in pairs and one at its end, each leaf's
 * shape drawn from its species' numbers (foliage.ts leafNumbers): how wide, where widest, its lobes, its teeth, its tip, its leaflets. A program apart
 * until they stand in Play in 3D: its own keeps its text.
 */
export const GROWN_GLSL = `
// Pairs, each leaf's length and the card's half width (shares of the card's length), its half width over its length; lobes, how deep, teeth, tip; leaflets, belly, stalk.
uniform vec4 u_leafA; uniform vec4 u_leafB; uniform vec4 u_leafC;
// Whether a point is in a leaf: x along it, y across, both shares of its length.
bool inBlade(float x, float y) {
  if (x < 0.0 || x > 1.0) return false;
  if (x < u_leafC.z) return y < 0.022;
  float t = (x - u_leafC.z) / (1.0 - u_leafC.z), n = u_leafC.x;
  if (n > 0.5) {
    // (Leaflets in pairs along its stalk, slanting forward, shorter towards its ends.)
    if (y < 0.014) return true;
    float at = t * n - y * 0.55 * n, cell = floor(at);
    if (cell < 0.0 || at > n) return false;
    float reach = u_leafA.z * pow(sin(3.1416 * (cell + 0.75) / (n + 0.6)), 0.4);
    return y < reach && abs(fract(at) - 0.5) < 0.46 * pow(max(sin(3.1416 * y / reach), 0.0), 0.6);
  }
  float body = 1.0 - 0.2 * u_leafB.w;
  float w = t < body ? pow(max(sin(3.1416 * pow(t / body, u_leafC.y)), 0.0), 0.72) : 0.0;
  if (u_leafB.x > 0.5) w *= 1.0 - u_leafB.y * (1.0 - abs(sin(3.1416 * (t * u_leafB.x + 0.15))));
  w *= 1.0 - u_leafB.z * fract(t * 13.0);
  w = max(w, u_leafB.w * 0.16 * (1.0 - t));
  return y < w * u_leafA.z;
}
// How much of its pixel a line covers: from a to b on the card, its half widths at either end, the card's way across a pixel (x, y). Thinner than a pixel, so
// much fainter, never narrower: it stays a line.
float lineCover(vec2 p, vec2 a, vec2 b, vec2 w, vec2 x, vec2 y) {
  vec2 t = b - a; float long_ = length(t); t /= long_;
  float s = dot(p - a, t) / long_;
  if (s < 0.0 || s > 1.0) return 0.0;
  vec2 n = vec2(-t.y, t.x);
  float px = max(length(vec2(dot(x, n), dot(y, n))), 1e-5), half_ = mix(w.x, w.y, s) / px, wide = max(half_, 0.5);
  return clamp(wide + 0.5 - abs(dot(p - a, n)) / px, 0.0, 1.0) * half_ / wide;
}
// A bare twig's cover: its stem and four side twigs (as cutFlora's), thinner while its leaves are on.
float twigCover(vec2 uv) {
  vec2 p = vec2(uv.x, uv.y * 0.34), x = dFdx(p), y = dFdy(p);
  // (Its card's own number: how thick its wood is against its length.)
  float thick = v_k > 0.0 ? v_k : 1.0;
  float c = lineCover(p, vec2(0.0), vec2(0.97, 0.0), vec2(0.014, 0.004) * thick, x, y);
  for (int i = 0; i < 4 + u_zero; i++) {
    float u0 = 0.16 + 0.19 * float(i);
    c = max(c, lineCover(p, vec2(u0, 0.0), vec2(min(u0 + 0.32, 0.98), (i % 2 == 0 ? 0.26 : -0.26) * (0.8 + 0.4 * h(vec2(float(i), 2.0)))), vec2(0.008, 0.0025) * thick, x, y));
  }
  // (None in full leaf: they stood round the crown as hairs.)
  return c * (1.0 - smoothstep(0.35, 0.95, u_leaves));
}
${DITHERED}
// A tuft's leaves (fronds.ts, its numbers frondNumbers in u_leafA: which, how many leaflets along it, how broad each in its own room, how far they slant forwards): whether a point is off them.
// uv: along the frond and from its rib out; a fan's, round it and out; a sword is whole.
bool offPlume(vec2 uv) {
  if (u_leafA.x > 3.5 || uv.y < 0.03) return false;
  vec2 px = fwidth(uv);
  // (From further each leaflet stands for two, then four: never a shimmer, nor one flat blade.)
  float lod = clamp(ceil(log2(max((px.x + px.y * u_leafA.w / max(u_leafA.y, 1.0)) * u_leafA.y * 2.6, 1e-3))), 0.0, 2.0), n = u_leafA.y * exp2(-lod), v = uv.y;
  if (u_leafA.x > 2.5) return v > 0.5 && abs(fract(uv.x * n) - 0.5) * 2.0 > 1.02 - 1.0 * pow((v - 0.5) / 0.5, 1.4);
  float at = abs(fract(uv.x * n - v * u_leafA.w * exp2(-lod)) - 0.5) * 2.0;
  if (u_leafA.x > 1.5) {
    // (Lace: each leaflet a small frond, cut again along its own length.)
    float broad = u_leafA.z * pow(max(0.0, 1.0 - v), 0.45);
    return at > broad || (at > 0.2 && lod < 1.5 && abs(fract(v * 13.0 - at * 0.5) - 0.5) * 2.0 > 0.7);
  }
  return at > u_leafA.z * min(1.0, 4.0 * v + 0.4) * pow(max(0.0, 1.0 - v * v * v), 0.8);
}
// Needles: whether a point is among those of a shoot: s along it (0 to 1), d off it, both as the card's length is 1; long_ the shoot's length, w how far they stand out.
// fine: how far past telling needles apart the eye is (0 to 1), dens: how many to the card's length, by how near it is: from further each stands for two, then four.
bool amongNeedles(float s, float d, float long_, float w, float fine, float dens) {
  if (s < 0.0 || s > 1.02) return false;
  // (Rounded off at its end, where the last point forwards; thinner at its foot.)
  float env = w * sqrt(max(0.0, 1.0 - pow(max(0.0, (s - 0.72) / 0.3), 2.0))) * smoothstep(-0.06, 0.16, s);
  if (u_leafC.w > 2.5 && u_leafC.w < 3.5) env *= 0.35 + 0.9 * abs(sin(3.1416 * s * long_ * 22.0));
  if (d > env) return false;
  // (Each needle its own, pointing forwards, near by; from further the comb closes into one soft edge.)
  float comb = abs(fract((s * long_ - 0.75 * d) * dens) - 0.5) * 2.0, gap = 0.75 * (d / max(env, 1e-4)) * (1.25 - 0.6 * u_leafB.y);
  return d < 0.16 * w || comb > gap * (1.0 - fine) || (fine > 0.5 && d < env * 0.86);
}
int needlesOf(vec2 uv, out vec2 q) {
  vec2 p = vec2(uv.x, abs(uv.y) * u_leafA.w), px = fwidth(uv);
  float side = uv.y < 0.0 ? 0.0 : 1.0, w = u_leafA.z, fit = max(px.x, px.y * u_leafA.w) * u_leafB.z * (u_leafC.w > 1.5 && u_leafC.w < 2.5 ? 1.5 : 1.0);
  float lod = clamp(ceil(log2(max(fit * 3.0, 1e-3))), 0.0, 2.0), dens = u_leafB.z * exp2(-lod), fine = smoothstep(0.3, 0.6, fit * exp2(-lod));
  q = vec2(p.x, p.y / w);
  if (u_leafC.w > 1.5 && u_leafC.w < 2.5) {
    // (Brushes at the ends of its twig and of two side shoots: needles bursting forwards from the last of each, every one its own length; from afar their thick of it alone.)
    for (int k = -1; k < 2 + u_zero; k++) {
      float i = float(k), a = k < 0 ? 0.0 : u_leafB.x * (0.8 + 0.5 * h(vec2(i, side + 2.0))), l = k < 0 ? 1.0 : 0.46 + 0.2 * h(vec2(i, side + 5.0));
      vec2 way = vec2(cos(a), sin(a)), o = p - vec2(k < 0 ? 0.0 : 0.1 + 0.2 * i + 0.12 * side, 0.0);
      float x = dot(o, way), e = abs(dot(o, vec2(-way.y, way.x))), end = l - w * 0.92, start = end - min(0.42 * l, 1.9 * w);
      if (x > 0.0 && x < end && e < 0.0065 * (1.4 - x / l)) { q = vec2(0.0); return 20; }
      float foot = x - 0.8 * e, n = foot * dens * 1.5, r = e * 1.28;
      // (Past its end they fan round it.)
      if (foot > end) { float turn = atan(e, x - end); r = length(vec2(x - end, e)); n = (end + turn * 0.16) * dens * 1.5 + 40.0; }
      if (foot < start || r > w * (0.72 + 0.4 * h(vec2(floor(n), side + i * 7.0)))) continue;
      if (abs(fract(n) - 0.5) * 2.0 > (0.18 + 0.62 * r / w) * (1.1 - 0.35 * u_leafB.y) * (1.0 - fine) && (fine < 0.5 || r < 0.8 * w)) { q = vec2(clamp(r / w, 0.0, 1.0), 0.6); return k < 0 ? 18 : k * 2 + int(side); }
    }
    return -1;
  }
  if (amongNeedles(p.x, p.y, 1.0, w, fine, dens)) return p.y < 0.006 ? 20 : 18;
  float gap = 0.82 / u_leafA.x, last = floor((p.x - 0.08 - 0.5 * gap * side) / gap);
  for (int d = 0; d < 5 + u_zero; d++) {
    float j = last - float(d);
    if (j < 0.0) break;
    if (j >= u_leafA.x) continue;
    float i = j * 2.0 + side, foot = 0.08 + gap * (j + 0.5 * side + 0.5 * (h(vec2(i, 6.7)) - 0.5)), a = u_leafB.x * (0.8 + 0.4 * h(vec2(i, 4.1)));
    // (Long and short as they come, not a fern's even taper; a cypress's fans even.)
    float l = u_leafA.y * (u_leafC.w > 3.5 ? (0.82 + 0.36 * h(vec2(i, 9.3))) * (1.0 - 0.78 * foot) : (0.55 + 0.85 * h(vec2(i, 9.3))) * (1.0 - 0.5 * foot));
    vec2 way = vec2(cos(a), sin(a)), o = p - vec2(foot, 0.0);
    float s = dot(o, way) / l, e = abs(dot(o, vec2(-way.y, way.x)));
    if (amongNeedles(s, e, l, w * (0.95 - 0.25 * foot), fine, dens)) { q = vec2(s, e / w); return int(i); }
    // (Cords fork again: two or three small ones along each.)
    if (u_leafC.w > 3.5) for (int b = 0; b < 3; b++) {
      float f = 0.28 + 0.2 * float(b), s2 = b % 2 == 0 ? 1.0 : -1.0;
      vec2 w2 = vec2(cos(a + 0.6 * s2), sin(a + 0.6 * s2)), o2 = o - way * f * l;
      if (amongNeedles(dot(o2, w2) / (0.42 * l), abs(dot(o2, vec2(-w2.y, w2.x))), 0.42 * l, 0.85 * w, 1.0, dens)) { q = vec2(s, 0.5); return int(i); }
    }
  }
  return -1;
}
// Which leaf of the card a point is in (20: its twig), or -1; q: where on it, along and across.
int sprayOf(vec2 uv, out vec2 q) {
  if (u_leafC.w > 0.5) return needlesOf(uv, q);
  vec2 p = vec2(uv.x, abs(uv.y) * u_leafA.w);
  float each = u_leafA.y, side = uv.y < 0.0 ? 0.0 : 1.0;
  q = vec2(0.0);
  // (The one at its end; then, of the pairs, only those on this side whose feet are near: a leaf stays on its own side of its twig.)
  q = vec2((p.x - 1.0 + each) / each, p.y / each);
  if (inBlade(q.x, q.y)) return 18;
  float gap = (0.9 - each) / u_leafA.x;
  float last = floor((p.x - 0.1 - 0.4 * gap * side) / gap);
  for (int d = 0; d < 4 + u_zero; d++) {
    float j = last - float(d);
    if (j < 0.0) break;
    if (j >= u_leafA.x) continue;
    float i = j * 2.0 + side, h1 = h(vec2(i, 4.1)), h2 = h(vec2(i, 9.3));
    float a = 0.94 + 0.24 * (h1 - 0.5), reach = each * (0.84 + 0.3 * h2) * (j < 0.5 ? 0.85 : 1.0);
    vec2 way = vec2(cos(a), sin(a)), o = p - vec2(0.1 + gap * (j + 0.4 * side), 0.0);
    float along = dot(o, way) / reach, across = abs(dot(o, vec2(-way.y, way.x))) / reach;
    if (inBlade(along, across)) { q = vec2(along, across); return int(i); }
  }
  if (p.y < 0.0075 * (1.3 - p.x) && p.x < 1.0 - 0.8 * each) return 20;
  return -1;
}`;
/**
 * A grown tree's bark from its numbers (bark.ts), painted in 3D along the way its wood runs, so it never swims nor has a seam: what has peeled, in round patches; its furrows,
 * cells drawn out along the wood, in relief; dashes across; lichen in spots; moss low down, on its shaded side. Nothing streaks round a fork (no marbling: the owner's).
 */
export const BARK_GLSL = `
// How deep its furrows, how far apart (m), how long its ridges, how much has peeled; what is under it, its dashes; its moss, its lichen.
uniform vec4 u_barkA; uniform vec4 u_barkB; uniform vec4 u_barkC;
// Wood torn open (breaks.ts): pale, streaked along its grain, darker in its depth.
vec3 tornWood(vec3 at, vec3 runs) {
  vec3 A = normalize(runs), s1 = normalize(cross(A, normalize(vec3(0.31, 0.52, 0.79)))), s2 = cross(A, s1);
  vec3 q = vec3(dot(at, s1), dot(at, s2), dot(at, A));
  return mix(u_bark, vec3(0.5, 0.42, 0.32), 0.6) * (0.66 + 0.34 * vn3(q * vec3(38.0, 38.0, 2.5)) + 0.16 * vn3(q * vec3(9.0, 9.0, 1.2)));
}
vec3 grownBark(vec3 at, vec3 runs, vec3 sun, inout vec3 n) {
  vec3 A = normalize(runs), s1 = normalize(cross(A, normalize(vec3(0.31, 0.52, 0.79)))), s2 = cross(A, s1), n0 = n;
  vec3 q = vec3(dot(at, s1), dot(at, s2), dot(at, A));
  vec3 col = u_bark * (0.84 + 0.3 * fbm3(at * 1.5)) * (0.96 + 0.08 * vn3(at * 17.0));
  // (Finer than a pixel, its detail goes: it would only tremble.)
  float step_ = length(fwidth(at)), near = smoothstep(0.9, 0.3, step_ / u_barkA.y);
  // (Where the way its wood runs turns fast, at a root's or a fork's shoulder, its ridges would swirl round it: there they run straight up, whatever the wood does. Faded there, as they were at first,
  // an old trunk's shoulders were blots.)
  float turns = smoothstep(1.15, 1.9, length(fwidth(q)) / max(step_, 1e-6));
  float H = 1.0, shed = 0.0;
  // (Rings where leaves have stood, all the way up: a palm's.)
  if (u_barkC.z > 0.0) {
    float ring = abs(fract(q.z / u_barkC.z + 0.22 * vn3(at * 2.2)) - 0.5) * 2.0, line = smoothstep(0.72, 0.97, ring) * u_barkC.w * smoothstep(0.9, 0.25, step_ / (0.4 * u_barkC.z));
    col *= 1.0 - 0.5 * line;
    H -= 0.6 * line;
  }
  if (u_barkA.w > 0.01) {
    float p = fbm3(at * vec3(3.1, 2.2, 3.1) + 4.0);
    float t = mix(0.74, 0.3, u_barkA.w);
    shed = smoothstep(t, t + 0.025, p);
    col = mix(col, u_barkB.rgb * (0.9 + 0.18 * vn3(at * 6.0)), shed);
    col *= 1.0 - 0.3 * near * smoothstep(0.03, 0.0, abs(p - t - 0.012));
    H -= 0.5 * shed;
  }
  if (u_barkA.x > 0.01) {
    vec3 qq = q / vec3(u_barkA.yy, u_barkA.y * u_barkA.z);
    qq.xy += 0.3 * vec2(vn3(q * vec3(2.0, 2.0, 0.4)), vn3(q * vec3(2.0, 2.0, 0.4) + 5.0));
    vec2 cell = vor3(qq);
    float ridge = smoothstep(0.0, 0.1 + 0.16 * u_barkA.x, cell.x);
    if (turns > 0.01) {
      vec2 up = vor3(at.xzy / vec3(u_barkA.yy, u_barkA.y * min(u_barkA.z, 3.0)) + 7.3);
      ridge = mix(ridge, smoothstep(0.0, 0.1 + 0.16 * u_barkA.x, up.x), turns);
      cell.y = mix(cell.y, up.y, turns);
    }
    float deep = u_barkA.x * (1.0 - 0.8 * shed);
    ridge = mix(0.8, ridge, near);
    col = mix(mix(col, u_barkB.rgb * 0.9, 0.85 * deep), col * (0.95 + 0.1 * cell.y * near), ridge);
    H += deep * (ridge - 1.0);
  }
  if (u_barkB.w > 0.01) col = mix(col, u_barkB.rgb * 0.6, 0.8 * near * (1.0 - turns) * smoothstep(1.0 - 0.3 * u_barkB.w, 1.06 - 0.3 * u_barkB.w, vn3(q * vec3(9.0, 9.0, 34.0))));
  vec3 dpx = dFdx(at), dpy = dFdy(at), r1 = cross(dpy, n), r2 = cross(n, dpx); float det = dot(dpx, r1);
  n = normalize(abs(det) * n - sign(det) * (dFdx(H) * r1 + dFdy(H) * r2) * 0.05 * u_barkA.y * near);
  col = mix(col, vec3(0.5, 0.53, 0.44), 0.55 * smoothstep(0.82 - 0.3 * u_barkC.y, 0.88 - 0.3 * u_barkC.y, fbm3(at * 5.0 + 11.0)));
  float shade = smoothstep(0.25, -0.4, dot(n0, sun)), low = smoothstep(0.6 + 3.0 * u_barkC.x, 0.05, at.y);
  return mix(col, vec3(0.28, 0.38, 0.15) * (0.8 + 0.4 * vn3(at * 24.0)), 0.75 * u_barkC.x * max(low, 0.5 * shade) * smoothstep(0.4, 0.62, fbm3(at * 3.6)));
}`;
/** What the flora's paint is, the grown trees' leaves and bark with it. */
const grownIn = (glsl: string) => glsl.replace('bool leafy(int m) { return ', `${GROWN_GLSL}\n${BARK_GLSL}\nbool leafy(int m) { return m == ${MAT.spray} || m == ${MAT.plume} || `)
  .replace('  if (smallLeaves(m)) return leafOf(m, uv) < 0;', `  if (m == ${MAT.spray}) { vec2 q; return sprayOf(uv, q) < 0; }\n  if (m == ${MAT.plume}) return offPlume(uv);\n  if (smallLeaves(m)) return leafOf(m, uv) < 0;`)
  .replace(
    '  if (smallLeaves(mat)) {',
    `  if (mat == ${MAT.bark}) { foliage = 0.0; return grownBark(at, colour, sun, n); }
  if (mat == ${MAT.torn}) { foliage = 0.0; return tornWood(at, colour); }
  if (mat == ${MAT.plume}) {
    foliage = 1.0;
    // (Each leaflet, each fold of a fan, a little lighter or darker; a sword's edges paler.)
    float n = u_leafA.x > 3.5 ? 1.0 : u_leafA.y, strip = floor(uv.x * n - uv.y * (u_leafA.x < 2.5 ? u_leafA.w : 0.0)), fold = u_leafA.x > 2.5 && u_leafA.x < 3.5 ? 0.16 * (fract(uv.x * n) - 0.5) : 0.0;
    float own = u_leafA.x > 3.5 ? 0.14 * smoothstep(0.55, 1.0, abs(uv.y)) - 0.06 : 0.18 * (h(vec2(strip, 3.3)) - 0.5) + fold;
    return year(colour * (0.98 + own - 0.1 * uv.x * float(u_leafA.x > 3.5)), uv, k, is);
  }
  if (mat == ${MAT.spray}) {
    foliage = 1.0;
    vec2 q; int i = sprayOf(uv, q);
    if (i == 20) return colour * 0.55;
    // (Each leaf a little lighter or darker, paler along its midrib and towards its tip.)
    float rib = u_leafC.x > 0.5 || u_leafC.w > 0.5 ? 0.0 : smoothstep(0.03, 0.0, q.y) * 0.14;
    // (Needles: each shoot's end, this year's, paler; its heart dark.)
    if (u_leafC.w > 0.5) return year(colour * (0.74 + 0.16 * h(vec2(float(i), 1.7)) + 0.34 * smoothstep(0.55, 1.0, q.x) + 0.14 * q.y), uv, k, is);
    return year(colour * (0.84 + 0.24 * h(vec2(float(i), 1.7)) + 0.1 * q.x + rib), uv, k, is);
  }
  if (smallLeaves(mat)) {`,
  );
export const GROWN_FLORA_GLSL = grownIn(FLORA_GLSL);
const GROWN_FS = grownIn(FLORA_FS)
  // (A twig covers as much of a pixel as it does, drawn or baked: never widened into a solid patch, as the first far pictures in winter, nor all or nothing,
  // which made them hop at the least move of the eye (the owner saw both, 2026-12-16). Its kind in the pictures said apart, 0.12, between wood's and leaves'.)
  .replace(
    'if (cutFlora(v_mat, v_uv, is_)) discard;',
    `float cover_ = v_mat == ${MAT.twig} ? twigCover(v_uv) : 1.0;
  if (cover_ < 0.03 || (v_mat != ${MAT.twig} && cutFlora(v_mat, v_uv, is_))) discard;`,
  )
  .replace('o = vec4(0, 0, 0, 1); return;', 'o = vec4(0, 0, 0, dithered(cover_)); return;')
  .replace('o = vec4(paint(col, n, foliage, ao), 1.0);', 'o = vec4(paint(col, n, foliage, ao), dithered(cover_));')
  .replace(
    '  if (u_pass == 2) {',
    `  if (u_pass == 2 && v_mat == ${MAT.twig}) {
    o = vec4(col, 1.0) * cover_;
    o1 = vec4(0.5 + 0.5 * vec2(dot(n, u_frameRight), dot(n, u_frameUp)), 0.5 + 0.5 * dot((v_at - u_centre) * u_squash, u_frameBack) / u_radius, 0.12) * cover_;
    return;
  }
  if (u_pass == 2) {`,
  );
export const GROWN_SOURCES = (): readonly [string, string] => [GROWN_VS, GROWN_FS];
/** A grown tree's leaf and its bark, where the program draws them. */
export function setLeaf(gl: WebGL2RenderingContext, u: Record<string, WebGLUniformLocation | null>, tree: Pick<Tree, 'leaf' | 'barks'>) {
  if (u.u_leafA && tree.leaf) for (const [k, at] of [u.u_leafA, u.u_leafB, u.u_leafC].entries()) if (at) gl.uniform4fv(at, tree.leaf.slice(k * 4, k * 4 + 4));
  if (u.u_barkA && tree.barks) for (const [k, at] of [u.u_barkA, u.u_barkB, u.u_barkC].entries()) if (at) gl.uniform4fv(at, tree.barks.slice(k * 4, k * 4 + 4));
}
/** A look's uniforms, where the program has them (the flora's). */
function setLook(gl: WebGL2RenderingContext, u: Record<string, WebGLUniformLocation | null>, look: Look = EVEN) {
  if (!u.u_toneA) return;
  gl.uniform3fv(u.u_toneA, look.tone[0]);
  gl.uniform3fv(u.u_toneB!, look.tone[1]);
  gl.uniform1f(u.u_leaves!, look.leaves);
  gl.uniform4fv(u.u_bloom!, look.bloom ? [...look.bloom.colour, look.bloom.share] : [1, 1, 1, 0]);
  gl.uniform4fv(u.u_fruit!, look.fruit ? [...look.fruit.colour, look.fruit.share] : [1, 1, 1, 0]);
  gl.uniform1f(u.u_buds!, look.onBuds ? 1 : 0);
}

const IMPOSTOR_VS = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec2 a_corner;
uniform mat4 u_view;
uniform int u_pass;
uniform vec3 u_sun;
uniform vec3 u_centre;
uniform float u_radius;
uniform vec3 u_right; uniform vec3 u_up;
out vec3 v_p;
void main() {
  vec3 p = (u_right * a_corner.x + u_up * a_corner.y) * u_radius;
  v_p = p;
  vec3 q = u_centre + p;
  if (u_pass == 1) q = vec3(q.x - u_sun.x / u_sun.y * q.y, 0.002, q.z - u_sun.z / u_sun.y * q.y);
  gl_Position = u_view * vec4(q, 1.0);
}`;

/** (The grown trees' far pictures: where bare wood and twigs stand, as much of a pixel as they cover, `cover_`; leaves nearly so, their edges kept crisp.) */
const TWIG_HAZE = `  float bareness = rest.y / max(colour.a, 1e-4);
  cover_ = mix(min(1.0, colour.a * 1.15), smoothstep(0.42, 0.62, colour.a), smoothstep(0.12, 0.3, bareness));
  if (cover_ < 0.04) return false;`;

/**
 * An impostor's pictures read: what it shows at `p` (in the tree's own frame, m, on the square through its middle turned to the eye), seen from
 * `toward` (the way to the eye, the same frame): its colour, its surface's way (the tree's frame), its depth (towards the eye, in radii), whether
 * it is a leaf and how much light is left inside the crown there; false where nothing is.
 */
export const impostorGlsl = (layered = false, twigs = false) => `${OCTAHEDRON}
// One picture's share: its colour, its cover, the surface's way (in the tree's own frame), its depth and shade, each times its weight. Read where the eye's
// ray (along \`toward\`, through p on the middle plane) meets its surface by its own depth, not where it crosses the middle plane: its three pictures, some
// 16 degrees apart, then show a bough where the eye sees it, not a metre apart from one another, their blend crisp. Read on the middle plane, as they first
// were, a crown came out a soft lump and a spruce a cone (the owner saw them blocky, 2026-12-14).
void take(${layered ? 'sampler2DArray' : 'sampler2D'} colours, ${layered ? 'sampler2DArray' : 'sampler2D'} surfaces, float layer, float radius, vec2 cell, float w, vec3 p, vec3 toward, inout vec4 colour, inout vec3 way, inout vec2 rest) {
  if (w <= 0.0) return;
  const float N = ${FRAMES}.0;
  vec3 d = wayOf(-1.0 + 2.0 * cell / (N - 1.0));
  vec3 right, up; frameOf(d, right, up);
  vec2 f = vec2(dot(p, right), dot(p, up)) / radius;
  vec2 a0 = (cell + 0.5 + 0.5 * clamp(f, -0.995, 0.995)) / N;
  float c0 = texture(colours, ${layered ? 'vec3(a0, layer)' : 'a0'}).a;
  if (c0 > 0.05) {
    float z = texture(surfaces, ${layered ? 'vec3(a0, layer)' : 'a0'}).z / c0 * 2.0 - 1.0;
    vec3 q = p + toward * ((z * radius - dot(p, d)) / max(dot(toward, d), 0.3));
    f = vec2(dot(q, right), dot(q, up)) / radius;
  }
  if (abs(f.x) > 0.995 || abs(f.y) > 0.995) return;
  vec2 at = (cell + 0.5 + 0.5 * f) / N;
  vec4 c = texture(colours, ${layered ? 'vec3(at, layer)' : 'at'});
  vec4 s = texture(surfaces, ${layered ? 'vec3(at, layer)' : 'at'});
  if (c.a < 0.004) return;
  vec2 xy = (s.xy / c.a) * 2.0 - 1.0;
  vec3 n = right * xy.x + up * xy.y + d * sqrt(max(0.0, 1.0 - dot(xy, xy)));
  colour += w * c;
  way += w * c.a * n;
  rest += w * s.zw;
}
bool impostorAt(${layered ? 'sampler2DArray' : 'sampler2D'} colours, ${layered ? 'sampler2DArray' : 'sampler2D'} surfaces, float layer, float radius, vec3 p, vec3 toward, out vec3 col, out vec3 n, out float depth, out float foliage, out float ao) {
  const float N = ${FRAMES}.0;
  vec2 g = (octOf(toward) * 0.5 + 0.5) * (N - 1.0);
  vec2 cell = min(floor(g), vec2(N - 2.0));
  vec2 f = g - cell;
  vec4 colour = vec4(0.0); vec3 way = vec3(0.0); vec2 rest = vec2(0.0);
  // The three pictures round the eye's way, by how near each is: the nearest the most, the others only where the eye is between them (their weights cubed),
  // a gap between boughs in one not filled by the boughs of the other two.
  bool lower = f.x + f.y < 1.0;
  vec3 w = lower ? vec3(1.0 - f.x - f.y, f.x, f.y) : vec3(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x);
  w = w * w * w;
  w /= max(w.x + w.y + w.z, 1e-6);
  if (lower) {
    take(colours, surfaces, layer, radius, cell, w.x, p, toward, colour, way, rest);
    take(colours, surfaces, layer, radius, cell + vec2(1, 0), w.y, p, toward, colour, way, rest);
    take(colours, surfaces, layer, radius, cell + vec2(0, 1), w.z, p, toward, colour, way, rest);
  } else {
    take(colours, surfaces, layer, radius, cell + vec2(1, 1), w.x, p, toward, colour, way, rest);
    take(colours, surfaces, layer, radius, cell + vec2(1, 0), w.y, p, toward, colour, way, rest);
    take(colours, surfaces, layer, radius, cell + vec2(0, 1), w.z, p, toward, colour, way, rest);
  }
  col = vec3(0.0); n = vec3(0.0, 1.0, 0.0); depth = 0.0; foliage = 0.0; ao = 1.0;
${twigs ? TWIG_HAZE : '  if (colour.a < 0.5) return false;'}
  col = colour.rgb / colour.a;
  n = normalize(way);
  depth = rest.x / colour.a * 2.0 - 1.0;
  float kind = rest.y / colour.a;
  foliage = kind > 0.3 ? 1.0 : 0.0;
  ao = foliage > 0.5 ? clamp((kind - 0.25) / 0.75, 0.0, 1.0) : 1.0;
  return true;
}
`;
/** The same, its pictures in a texture of their own (`impostorGlsl(true)`: in a 2D array of them, a layer a tree, `layer`). */
export const IMPOSTOR_GLSL = impostorGlsl();
/** On the tree maker's ground: the picture of one that lies slanted with it; its shadow where its middle's falls. */
const GROWN_IMPOSTOR_VS = IMPOSTOR_VS.replace('out vec3 v_p;', `out vec3 v_p; out float v_low;\n${ON_LAND}`)
  .replace('  vec3 q = u_centre + p;', '  v_low = u_lies * dot(u_lean, p.xz);\n  vec3 q = u_centre + p + vec3(0.0, v_low, 0.0);')
  .replace(/q = vec3\(q\.x - u_sun\.x[^;]+;/, 'q = shadowOn(q, u_sun);');

const impostorFs = (twigs: boolean) => `#version 300 es
precision highp float; precision highp int;
in vec3 v_p;${twigs ? ' in float v_low;' : '\nconst float v_low = 0.0;'}
uniform int u_pass; uniform vec3 u_sun; uniform mat4 u_view;
uniform vec2 u_shown;
${SHOWN_GLSL}
uniform vec3 u_centre; uniform float u_radius; uniform float u_turn; uniform vec3 u_toward;
uniform sampler2D u_colour; uniform sampler2D u_surface;
out vec4 o;
${PAINT}
float cover_ = 1.0;
${DITHERED}
${impostorGlsl(false, twigs)}
// Turned round the up way, radians.
vec3 turned(vec3 v, float a) { float c = cos(a), s = sin(a); return vec3(c * v.x + s * v.z, v.y, -s * v.x + c * v.z); }
void main() {
  if (!shownBy(u_shown)) discard;
  vec3 col, n; float depth, foliage, ao;
  if (!impostorAt(u_colour, u_surface, 0.0, u_radius, turned(v_p, -u_turn), turned(u_toward, -u_turn), col, n, depth, foliage, ao)) discard;
  if (u_pass == 1) { o = vec4(0, 0, 0, dithered(cover_));
    // (One flat square for its shadow, on ground that is not: let it lie a twenty-fifth nearer the eye than it is; viewMatrix's near and far.)
    float far_ = 0.96 * 60.0 / (600.05 - (2.0 * gl_FragCoord.z - 1.0) * 599.95);
    gl_FragDepth = clamp(0.5 + 0.5 * (600.05 - 60.0 / far_) / 599.95, 0.0, 1.0);
    return; }
  o = vec4(paint(col, turned(n, u_turn), foliage, ao), dithered(cover_));
  // Where it is in depth: in front of its square or behind it, as the tree was.
  vec4 clip = u_view * vec4(u_centre + v_p + vec3(0.0, v_low, 0.0) + u_toward * depth * u_radius, 1.0);
  gl_FragDepth = clamp(clip.z / clip.w * 0.5 + 0.5, 0.0, 1.0);
}`;

type Part = { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; count: number };

/** The disc of grass, as corners like a tree's. */
function groundCorners(grass: V3 = GRASS, reach = GROUND_REACH, land: Land = 'flat'): Float32Array {
  const out: number[] = [];
  if (land !== 'flat') {
    // (Squares, the finer the nearer its middle.)
    const n = 72, to = (k: number) => Math.sign(k) * reach * (0.4 * Math.abs(k / n) + 0.6 * Math.abs(k / n) ** 3);
    const corner = (i: number, j: number) => {
      const [x, z] = [to(i), to(j)], [a, b] = slopeAt(land, x, z), l = Math.hypot(a, 1, b);
      out.push(x, landAt(land, x, z), z, -a / l, 1 / l, -b / l, ...grass, GROUND, 0, 0);
    };
    for (let i = -n; i < n; i++) for (let j = -n; j < n; j++) for (const [a, b] of [[0, 0], [0, 1], [1, 1], [0, 0], [1, 1], [1, 0]] as const) corner(i + a, j + b);
    return new Float32Array(out);
  }
  const N = 96;
  for (let i = 0; i < N; i++) {
    const [a, b] = [(i / N) * Math.PI * 2, ((i + 1) / N) * Math.PI * 2];
    for (const [x, z] of [[0, 0], [Math.cos(b) * reach, Math.sin(b) * reach], [Math.cos(a) * reach, Math.sin(a) * reach]] as const) out.push(x, 0, z, 0, 1, 0, ...grass, GROUND, 0, 0);
  }
  return new Float32Array(out);
}

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (a: V3): V3 => {
  const l = Math.hypot(...a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** Turned round the up way, radians: as the shaders' `turnedBy` and the impostor's `turned`. */
const turnedBy = (v: V3, a: number): V3 => [Math.cos(a) * v[0] + Math.sin(a) * v[2], v[1], -Math.sin(a) * v[0] + Math.cos(a) * v[2]];
/** The way a picture of the grid was baked from (as the shader's `wayOf`), and its frame (`frameOf`). */
export function frameAt(i: number, j: number): { way: V3; right: V3; up: V3 } {
  const [u, v] = [-1 + (2 * i) / (FRAMES - 1), -1 + (2 * j) / (FRAMES - 1)];
  const [x, z] = [0.5 * (u + v), 0.5 * (u - v)];
  const way = unit([x, 1 - Math.abs(x) - Math.abs(z), z]);
  const r = cross([0, 1, 0], way);
  const right: V3 = Math.hypot(...r) < 1e-4 ? [1, 0, 0] : unit(r);
  return { way, right, up: cross(way, right) };
}

/** An impostor's pictures: colour and cover; the surface's way, depth and shade. */
export { squashOf } from './squash.ts';
export type Atlas = { colour: WebGLTexture; surface: WebGLTexture };
/** The vertex and fragment shaders of a tree drawn in full, in the model viewer, and baked into its impostor (pass 2). */
export const TREE_SOURCES = (): readonly [string, string] => [VS, FS];

/** How many times finer a grown tree's pictures are drawn, each way: 16 samples a pixel. */
const FINER = 4;
/** Where one picture is drawn fine, and halved twice into its place in the atlas. */
function averager(gl: WebGL2RenderingContext, atlas: Atlas, px: number) {
  const made = (size: number) =>
    [0, 1].map(() => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, size, size);
      return t;
    });
  const [textures, half] = [made(px * FINER), made((px * FINER) / 2)];
  const [from, to] = [gl.createFramebuffer()!, gl.createFramebuffer()!];
  const average = (a: WebGLTexture, size: number, b: WebGLTexture, x: number, y: number) => {
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, from);
    gl.framebufferTexture2D(gl.READ_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, a, 0);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, to);
    gl.framebufferTexture2D(gl.DRAW_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, b, 0);
    gl.blitFramebuffer(0, 0, size, size, x, y, x + size / 2, y + size / 2, gl.COLOR_BUFFER_BIT, gl.LINEAR);
  };
  return {
    px: px * FINER,
    textures,
    into(back: WebGLFramebuffer, x: number, y: number) {
      [atlas.colour, atlas.surface].forEach((into, k) => {
        average(textures[k]!, px * FINER, half[k]!, 0, 0);
        average(half[k]!, (px * FINER) / 2, into, x, y);
      });
      gl.bindFramebuffer(gl.FRAMEBUFFER, back);
    },
    dispose() {
      for (const t of [...textures, ...half]) gl.deleteTexture(t);
      gl.deleteFramebuffer(from);
      gl.deleteFramebuffer(to);
    },
  };
}

/** What a tree's pictures are baked from: a tree as it is made, or packed (packed.ts). */
type Baked = Pick<Tree, 'bark' | 'crown' | 'crownSize' | 'centre' | 'radius' | 'leaf' | 'barks'> & { full: unknown; fit?: readonly [number, number, number, number] };
/** Where a grown tree's twigs begin among its corners: they are laid last (grownMesh.ts). */
function twigsFrom(full: Float32Array): number {
  let at = full.length;
  while (at > 0 && Math.round(full[at - STRIDE + 9]!) === MAT.twig) at -= STRIDE;
  return at / STRIDE;
}

/**
 * A tree's impostor baked (the owner's request, 2026-12-10): the full tree drawn from each way of the grid, flat (no perspective), by `program`
 * (TREE_SOURCES' shaders) from `full` (its corners, as glTrees.ts lays them out), its pictures `px` square. Leaves the target the canvas's own.
 */
export function bakeImpostor(gl: WebGL2RenderingContext, program: WebGLProgram, u: Record<string, WebGLUniformLocation | null>, tree: Baked, full: { vao: WebGLVertexArrayObject; count: number; /** Its index's type, where it is drawn by one (packed.ts), and where its twigs begin in it. */ index?: number; twigs?: number }, px = FRAME_PX, look?: Look, squash: V3 = [1, 1, 1]): Atlas {
  const side = FRAMES * px;
  const texture = () => {
    const t = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texStorage2D(gl.TEXTURE_2D, 5, gl.RGBA8, side, side);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return t;
  };
  const atlas = { colour: texture(), surface: texture() };
  const fbo = gl.createFramebuffer()!;
  const depth = gl.createRenderbuffer()!;
  // (A grown tree's: each picture drawn so many times finer, then averaged: its thin boughs faint whole lines, not chunks of them.)
  const fine = u.u_leafA ? averager(gl, atlas, px) : null;
  const drawn = fine ? fine.px : side;
  gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
  gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, drawn, drawn);
  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, fine ? fine.textures[0]! : atlas.colour, 0);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT1, gl.TEXTURE_2D, fine ? fine.textures[1]! : atlas.surface, 0);
  gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
  gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
  gl.viewport(0, 0, side, side);
  gl.disable(gl.BLEND);
  gl.disable(gl.STENCIL_TEST);
  gl.disable(gl.CULL_FACE);
  gl.enable(gl.DEPTH_TEST);
  gl.depthMask(true);
  gl.clearColor(0, 0, 0, 0);
  gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.useProgram(program);
  gl.uniform3fv(u.u_bark!, tree.bark);
  gl.uniform3fv(u.u_crown!, tree.crown);
  gl.uniform3fv(u.u_crownSize!, tree.crownSize.map((v) => Math.max(0.3, v)));
  setLeaf(gl, u, tree);
  gl.uniform1i(u.u_pass!, 2);
  gl.uniform1i(u.u_zero!, 0);
  gl.uniform3fv(u.u_offset!, [0, 0, 0]);
  gl.uniform3fv(u.u_sun!, unit(BAKE_SUN));
  gl.uniform3fv(u.u_centre!, tree.centre);
  gl.uniform1f(u.u_radius!, tree.radius);
  gl.uniform3fv(u.u_squash ?? null, squash);
  // (The flora's program: baked in the tree's own frame, its own size.)
  gl.uniform1f(u.u_turn ?? null, 0);
  gl.uniform1f(u.u_size ?? null, 1);
  gl.uniform2f(u.u_lean ?? null, 0, 0);
  setLook(gl, u, look);
  gl.bindVertexArray(full.vao);
  if (tree.fit && u.u_fit) gl.uniform4fv(u.u_fit, tree.fit);
  const solid = full.twigs ?? (u.u_leafA && tree.full instanceof Float32Array ? twigsFrom(tree.full) : full.count);
  const some = (from: number, many: number) => (full.index ? gl.drawElements(gl.TRIANGLES, many, full.index, from * (full.index === gl.UNSIGNED_INT ? 4 : 2)) : gl.drawArrays(gl.TRIANGLES, from, many));
  const [c, R] = [tree.centre, tree.radius];
  for (let j = 0; j < FRAMES; j++)
    for (let i = 0; i < FRAMES; i++) {
      const { way, right, up } = frameAt(i, j);
      if (fine) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
        gl.viewport(0, 0, fine.px, fine.px);
        gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      } else gl.viewport(i * px, j * px, px, px);
      // (Flat along `way`, the tree's sphere filling the picture, the tree stretched across and up to fill it (`squash`); nearer the eye, smaller in depth.)
      const m = new Float32Array(16);
      for (let k = 0; k < 3; k++) {
        m[k * 4] = (right[k]! * squash[k]!) / R;
        m[k * 4 + 1] = (up[k]! * squash[k]!) / R;
        m[k * 4 + 2] = (-way[k]! * squash[k]!) / R;
      }
      const cs = [0, 1, 2].map((k) => c[k]! * squash[k]!) as unknown as V3;
      m[12] = -dot(cs, right) / R;
      m[13] = -dot(cs, up) / R;
      m[14] = dot(cs, way) / R;
      m[15] = 1;
      gl.uniformMatrix4fv(u.u_view!, false, m);
      gl.uniform3fv(u.u_frameRight!, right);
      gl.uniform3fv(u.u_frameUp!, up);
      gl.uniform3fv(u.u_frameBack!, way);
      if (!fine) {
        some(0, full.count);
        continue;
      }
      // (A grown tree's: its wood and leaves first, then its twigs only where nothing stands, each adding what it covers.)
      some(0, solid);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.depthFunc(gl.EQUAL);
      gl.depthRange(1, 1);
      gl.depthMask(false);
      if (full.count > solid) some(solid, full.count - solid);
      gl.depthMask(true);
      gl.depthRange(0, 1);
      gl.depthFunc(gl.LESS);
      gl.disable(gl.BLEND);
      fine.into(fbo, i * px, j * px);
    }
  fine?.dispose();
  gl.bindVertexArray(null);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.deleteFramebuffer(fbo);
  gl.deleteRenderbuffer(depth);
  for (const t of [atlas.colour, atlas.surface]) {
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.generateMipmap(gl.TEXTURE_2D);
  }
  gl.bindVertexArray(null);
  return atlas;
}


export class TreeRenderer {
  private readonly surface: Surface;
  private readonly gl: WebGL2RenderingContext;
  private readonly ref: ProgramRef;
  private readonly impostorRef: ProgramRef;
  private ground: Part;
  private land: Land = 'flat';
  private grass: readonly [V3, number] = [GRASS, GROUND_REACH];
  private readonly looks = new WeakMap<Look, string>();
  private readonly square: Part;
  private readonly parts = new Map<Float32Array, Part>();
  /** Its impostors' pictures, a tree's for each look of its year it is shown in. */
  private readonly atlases = new Map<Tree, Map<string, Atlas>>();

  /** `flora`: by the flora's program (FLORA_SOURCES: their materials and their year), which draws the forest's four as their own does; `grown`: by that of the trees grown from a seed as well (GROWN_SOURCES). */
  static create(target: HTMLCanvasElement | Surface, flora = false, grown = false): TreeRenderer | null {
    // (Its own depth and stencil: the trees in depth, their shadows laid once on the grass.)
    const surface = surfaceFor(target, { ...GL_ATTRIBUTES, alpha: false, antialias: true, depth: true, stencil: true });
    return surface && new TreeRenderer(surface, flora, grown);
  }

  private readonly grown: boolean;

  private constructor(surface: Surface, flora: boolean, grown: boolean) {
    this.surface = surface;
    this.grown = grown;
    this.gl = surface.gl;
    this.ref = grown ? requestProgram(this.gl, GROWN_VS, GROWN_FS) : flora ? requestProgram(this.gl, FLORA_VS, FLORA_FS) : requestProgram(this.gl, VS, FS);
    this.impostorRef = requestProgram(this.gl, grown ? GROWN_IMPOSTOR_VS : IMPOSTOR_VS, impostorFs(grown));
    this.ground = this.upload(groundCorners());
    this.square = this.uploadSquare();
  }

  get failed() {
    return this.ref.failed || this.impostorRef.failed;
  }

  private upload(data: Float32Array): Part {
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
    return { vao, buffer, count: data.length / STRIDE };
  }

  private uploadSquare(): Part {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0);
    gl.bindVertexArray(null);
    return { vao, buffer, count: 6 };
  }

  private part(data: Float32Array): Part {
    let p = this.parts.get(data);
    if (!p) this.parts.set(data, (p = this.upload(data)));
    return p;
  }

  private free(part: { vao: WebGLVertexArrayObject; buffer: WebGLBuffer }) {
    this.gl.deleteVertexArray(part.vao);
    this.gl.deleteBuffer(part.buffer);
  }

  /** Lets go of every other tree's corners: the tree maker grows a new one at each move of a slider. */
  keep(trees: readonly Tree[]) {
    const used = new Set(trees.flatMap((t) => [t.full, t.mid]));
    for (const [data, p] of this.parts)
      if (!used.has(data)) {
        this.free(p);
        this.parts.delete(data);
      }
  }

  /** The tree's own uniforms: its bark, its crown. */
  private treeUniforms(u: Record<string, WebGLUniformLocation | null>, tree: Tree) {
    const gl = this.gl;
    gl.uniform3fv(u.u_bark!, tree.bark);
    gl.uniform3fv(u.u_crown!, tree.crown);
    gl.uniform3fv(u.u_crownSize!, tree.crownSize.map((v) => Math.max(0.3, v)));
    setLeaf(gl, u, tree);
  }

  /** Its impostor's pictures in that look, baked the first time they are asked for. */
  private atlasOf(tree: Tree, program: { program: WebGLProgram; u: Record<string, WebGLUniformLocation | null> }, look?: Look): Atlas {
    // (Its name written once a look: a wood asks for it hundreds of times a frame.)
    const of = look ?? EVEN;
    let key = this.looks.get(of);
    if (!key) this.looks.set(of, (key = JSON.stringify(of)));
    let looks = this.atlases.get(tree);
    if (!looks) this.atlases.set(tree, (looks = new Map()));
    let atlas = looks.get(key);
    if (!atlas) looks.set(key, (atlas = bakeImpostor(this.gl, program.program, program.u, tree, this.part(tree.full), FRAME_PX, look)));
    return atlas;
  }

  /** The grass they stand on, another world's; how far it reaches, m. */
  setGrass(grass: V3 = GRASS, reach = GROUND_REACH, land: Land = 'flat') {
    if (reach === this.grass[1] && land === this.land && grass.every((v, k) => v === this.grass[0][k])) return;
    [this.grass, this.land] = [[grass, reach], land];
    this.free(this.ground);
    this.ground = this.upload(groundCorners(grass, reach, land));
  }

  /** Draws the trees (none: the grass alone) seen by `eye` on a stage so big (px), lit from `sun` (a way to it). */
  draw(trees: readonly Planted[], eye: TreeEye, stage: { width: number; height: number }, dpr: number, sun: V3) {
    const gl = this.gl;
    const program = this.ref.get();
    const impostor = this.impostorRef.get();
    if (!program || !impostor || gl.isContextLost()) return;
        // (Baked first: it has a target of its own. Those no longer shown let go: each look of a tree's year is a picture of its own, 25 MB.)
    const used = new Set<Atlas>();
    for (const t of trees) if (t.level === 'impostor') used.add(this.atlasOf(t.tree, program, t.look));
    for (const [tree, looks] of this.atlases) {
      for (const [key, a] of looks)
        if (!used.has(a)) {
          gl.deleteTexture(a.colour);
          gl.deleteTexture(a.surface);
          looks.delete(key);
        }
      if (!looks.size) this.atlases.delete(tree);
    }
    const [w, h] = [Math.round(stage.width * dpr), Math.round(stage.height * dpr)];
    this.surface.place(w, h, { x: 0, y: 0, w: stage.width, h: stage.height });
    this.surface.bind();
    const view = viewMatrix(eye, stage);
    const way = unit(sun);
    const shadows = way[1] > 0.08;
    // (Its shadow's square turned to the sun.)
    const sunRight = unit(cross([0, 1, 0], way));
    const sunUp = cross(way, sunRight);
    gl.clearColor(0.72, 0.84, 0.95, 1);
    gl.clearStencil(0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.BLEND);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);

    // (The ground's own height, and the slope a tree meets: the grown trees' programs alone have them.)
    const onLand = (u: typeof program.u, t?: Planted) => {
      gl.uniform2fv(u.u_land ?? null, LANDS[this.land]);
      gl.uniform2fv(u.u_lean ?? null, t?.lean ?? [0, 0]);
      gl.uniform1f(u.u_lies ?? null, t?.lies ? 1 : 0);
    };
    const useMesh = (pass: number) => {
      gl.useProgram(program.program);
      const u = program.u;
      gl.uniformMatrix4fv(u.u_view!, false, view);
      gl.uniform3fv(u.u_sun!, way);
      gl.uniform1i(u.u_zero!, 0);
      gl.uniform1i(u.u_pass!, pass);
      // (The flora's program: turned and sized tree by tree, untouched and its own size till then; the game's has none of these.)
      gl.uniform1f(u.u_turn ?? null, 0);
      gl.uniform1f(u.u_size ?? null, 1);
      gl.uniform3fv(u.u_sunWorld ?? null, way);
      onLand(u);
      return u;
    };
    // (The grown trees': each pixel's samples in or out by how much of it a twig covers.)
    if (this.grown) gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    const useImpostor = (pass: number) => {
      gl.useProgram(impostor.program);
      const u = impostor.u;
      gl.uniformMatrix4fv(u.u_view!, false, view);
      gl.uniform3fv(u.u_sun!, way);
      gl.uniform1i(u.u_pass!, pass);
      gl.uniform1i(u.u_colour!, 0);
      gl.uniform1i(u.u_surface!, 1);
      return u;
    };
    const drawTree = (t: Planted, pass: number) => {
      const offset: V3 = [t.at[0], t.high ?? 0, t.at[1]];
      if (t.level !== 'impostor') {
        const u = useMesh(pass);
        this.treeUniforms(u, t.tree);
                setLook(gl, u, t.look);
        gl.uniform3fv(u.u_offset!, offset);
        onLand(u, t);
        if (u.u_turn) {
          gl.uniform1f(u.u_turn, t.turn ?? 0);
          gl.uniform1f(u.u_size!, t.size ?? 1);
          gl.uniform3fv(u.u_sun!, turnedBy(way, -(t.turn ?? 0)));
        }
        gl.uniform2fv(u.u_shown!, t.shown ?? [0, 1]);
        const p = this.part(t.level === 'full' ? t.tree.full : t.tree.mid);
        gl.bindVertexArray(p.vao);
        gl.drawArrays(gl.TRIANGLES, 0, p.count);
        return;
      }
      const u = useImpostor(pass);
      const atlas = this.atlasOf(t.tree, program, t.look);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, atlas.colour);
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, atlas.surface);
      const size = t.size ?? 1;
      const middle = turnedBy([t.tree.centre[0] * size, t.tree.centre[1] * size, t.tree.centre[2] * size], t.turn ?? 0);
      const centre: V3 = [middle[0] + offset[0], middle[1] + offset[1] + (t.lies && t.lean ? t.lean[0] * middle[0] + t.lean[1] * middle[2] : 0), middle[2] + offset[2]];
      onLand(u, t);
      gl.uniform3fv(u.u_centre!, centre);
      gl.uniform1f(u.u_radius!, t.tree.radius * size);
      gl.uniform1f(u.u_turn!, t.turn ?? 0);
      gl.uniform2fv(u.u_shown!, t.shown ?? [0, 1]);
      gl.uniform3fv(u.u_toward!, pass === 1 ? way : unit(sub(eye.eye, centre)));
      gl.uniform3fv(u.u_right!, pass === 1 ? sunRight : eye.right);
      gl.uniform3fv(u.u_up!, pass === 1 ? sunUp : eye.up);
      gl.bindVertexArray(this.square.vao);
      gl.drawArrays(gl.TRIANGLES, 0, this.square.count);
    };

    useMesh(0);
    gl.uniform2fv(program.u.u_shown!, [0, 1]);
    gl.uniform3fv(program.u.u_offset!, [0, 0, 0]);
    gl.bindVertexArray(this.ground.vao);
    gl.drawArrays(gl.TRIANGLES, 0, this.ground.count);
    if (shadows && trees.length) {
      // Their shadows, cool, each pixel of the grass darkened once however many leaves lie over it.
      gl.depthMask(false);
      // (On flat ground nothing hides them; among hills one hill does another's.)
      if (this.land === 'flat') gl.disable(gl.DEPTH_TEST);
      gl.enable(gl.POLYGON_OFFSET_FILL);
      gl.polygonOffset(-3, -6);
      gl.enable(gl.STENCIL_TEST);
      gl.stencilFunc(gl.EQUAL, 0, 0xff);
      gl.stencilOp(gl.KEEP, gl.KEEP, gl.INCR);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ZERO, gl.CONSTANT_COLOR);
      gl.blendColor(0.45, 0.58, 0.78, 1);
      for (const t of trees) drawTree(t, 1);
      gl.disable(gl.BLEND);
      gl.disable(gl.STENCIL_TEST);
      gl.disable(gl.POLYGON_OFFSET_FILL);
      gl.enable(gl.DEPTH_TEST);
      gl.depthMask(true);
    }
    for (const t of trees) drawTree(t, 0);
    gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    gl.bindVertexArray(null);
  }

  dispose() {
    for (const p of this.parts.values()) this.free(p);
    this.parts.clear();
    for (const looks of this.atlases.values())
      for (const a of looks.values()) {
        this.gl.deleteTexture(a.colour);
        this.gl.deleteTexture(a.surface);
      }
    this.atlases.clear();
    this.free(this.ground);
    this.free(this.square);
    releaseSurface(this.surface);
  }
}

/** The eye's view and perspective as one matrix (by columns), into clip space; nearest 5 cm, farthest 600 m. */
export function viewMatrix({ eye, right, up, back, focal }: TreeEye, { width, height }: { width: number; height: number }): Float32Array {
  const [near, far] = [0.05, 600];
  const [kx, ky] = [(2 * focal) / width, (2 * focal) / height];
  const kz = (far + near) / (near - far);
  const kw = (2 * far * near) / (near - far);
  // (Rows of the view: right, up, back; then the perspective, the eye looking down -back.)
  const m = new Float32Array(16);
  for (let c = 0; c < 3; c++) {
    m[c * 4] = kx * right[c]!;
    m[c * 4 + 1] = ky * up[c]!;
    m[c * 4 + 2] = kz * back[c]!;
    m[c * 4 + 3] = -back[c]!;
  }
  m[12] = -kx * dot(right, eye);
  m[13] = -ky * dot(up, eye);
  m[14] = -kz * dot(back, eye) + kw;
  m[15] = dot(back, eye);
  return m;
}
