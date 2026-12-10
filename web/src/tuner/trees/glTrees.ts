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
export type Planted = { tree: Tree; level: TreeLevel; at: readonly [number, number]; turn?: number; shown?: readonly [number, number] };

/** Where the levels change, m from the eye to the tree's middle, and over how many metres one fades into the next. */
export const LEVEL_AT = { full: 30, mid: 70 } as const;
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
const PAINT = `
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
const OCTAHEDRON = `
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
      // Beech: smooth grey, mottled, lichen; dark eyes where branches were, a few wrinkles; greener on the shaded side; moss low down.
      col *= 0.8 + 0.32 * fbm3(q * vec3(3.0, 3.0, 1.0)); col = mix(col, col * vec3(0.95, 1.0, 0.9) * 1.18, smoothstep(0.52, 0.7, fbm3(q * vec3(6.0, 6.0, 2.0) + 4.0)) * 0.7);
      col *= 0.94 + 0.1 * vn3(q * vec3(25.0, 25.0, 1.5));
      col = mix(col, vec3(0.7, 0.74, 0.6), smoothstep(0.66, 0.74, fbm3(q * vec3(9.0, 9.0, 3.0) + 11.0)) * 0.55);
      vec3 e = q * vec3(2.6, 2.6, 0.9); vec3 f = fract(e) - 0.5;
      float eye = step(0.82, h3(floor(e))) * smoothstep(1.05, 0.75, length(f / vec3(0.32, 0.32, 0.06)));
      col = mix(col, col * 0.42, eye * 0.85);
      col *= 1.0 - 0.22 * smoothstep(0.93, 0.98, abs(sin(q.z * 48.0 + 2.5 * vn3(q * 6.0)))) * smoothstep(0.72, 0.88, vn3(q * vec3(4.0, 4.0, 1.0)));
      float green = smoothstep(0.6, 0.8, fbm3(q * vec3(4.0, 4.0, 0.5) + 2.0)) * smoothstep(0.3, -0.4, dot(n0, sun));
      col = mix(col, col * vec3(0.75, 0.95, 0.6), green * 0.6);
      col = mix(col, vec3(0.32, 0.44, 0.18), smoothstep(1.2, 0.0, at.y) * smoothstep(0.5, 0.72, fbm3(q * vec3(6.0, 6.0, 2.0))) * 0.8);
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
    o1 = vec4(0.5 + 0.5 * vec2(dot(n, u_frameRight), dot(n, u_frameUp)), 0.5 + 0.5 * dot(v_at - u_centre, u_frameBack) / u_radius, foliage > 0.5 ? 0.25 + 0.75 * ao : 0.0);
    return;
  }
  o = vec4(paint(col, n, foliage, ao), 1.0);
}`;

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

/**
 * An impostor's pictures read: what it shows at `p` (in the tree's own frame, m, on the square through its middle turned to the eye), seen from
 * `toward` (the way to the eye, the same frame): its colour, its surface's way (the tree's frame), its depth (towards the eye, in radii), whether
 * it is a leaf and how much light is left inside the crown there; false where nothing is.
 */
export const impostorGlsl = (layered = false) => `${OCTAHEDRON}
// One picture's share: its colour, its cover, the surface's way (in the tree's own frame), its depth and shade, each times its weight.
void take(${layered ? 'sampler2DArray' : 'sampler2D'} colours, ${layered ? 'sampler2DArray' : 'sampler2D'} surfaces, float layer, float radius, vec2 cell, float w, vec3 p, inout vec4 colour, inout vec3 way, inout vec2 rest) {
  if (w <= 0.0) return;
  const float N = ${FRAMES}.0;
  vec3 d = wayOf(-1.0 + 2.0 * cell / (N - 1.0));
  vec3 right, up; frameOf(d, right, up);
  vec2 f = vec2(dot(p, right), dot(p, up)) / radius;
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
  // The three pictures round the eye's way, by how near each is.
  if (f.x + f.y < 1.0) {
    take(colours, surfaces, layer, radius, cell, 1.0 - f.x - f.y, p, colour, way, rest);
    take(colours, surfaces, layer, radius, cell + vec2(1, 0), f.x, p, colour, way, rest);
    take(colours, surfaces, layer, radius, cell + vec2(0, 1), f.y, p, colour, way, rest);
  } else {
    take(colours, surfaces, layer, radius, cell + vec2(1, 1), f.x + f.y - 1.0, p, colour, way, rest);
    take(colours, surfaces, layer, radius, cell + vec2(0, 1), 1.0 - f.x, p, colour, way, rest);
    take(colours, surfaces, layer, radius, cell + vec2(1, 0), 1.0 - f.y, p, colour, way, rest);
  }
  col = vec3(0.0); n = vec3(0.0, 1.0, 0.0); depth = 0.0; foliage = 0.0; ao = 1.0;
  if (colour.a < 0.5) return false;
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

const IMPOSTOR_FS = `#version 300 es
precision highp float; precision highp int;
in vec3 v_p;
uniform int u_pass; uniform vec3 u_sun; uniform mat4 u_view;
uniform vec2 u_shown;
${SHOWN_GLSL}
uniform vec3 u_centre; uniform float u_radius; uniform float u_turn; uniform vec3 u_toward;
uniform sampler2D u_colour; uniform sampler2D u_surface;
out vec4 o;
${PAINT}
${IMPOSTOR_GLSL}
// Turned round the up way, radians.
vec3 turned(vec3 v, float a) { float c = cos(a), s = sin(a); return vec3(c * v.x + s * v.z, v.y, -s * v.x + c * v.z); }
void main() {
  if (!shownBy(u_shown)) discard;
  vec3 col, n; float depth, foliage, ao;
  if (!impostorAt(u_colour, u_surface, 0.0, u_radius, turned(v_p, -u_turn), turned(u_toward, -u_turn), col, n, depth, foliage, ao)) discard;
  if (u_pass == 1) { o = vec4(0, 0, 0, 1); return; }
  o = vec4(paint(col, turned(n, u_turn), foliage, ao), 1.0);
  // Where it is in depth: in front of its square or behind it, as the tree was.
  vec4 clip = u_view * vec4(u_centre + v_p + u_toward * depth * u_radius, 1.0);
  gl_FragDepth = clamp(clip.z / clip.w * 0.5 + 0.5, 0.0, 1.0);
}`;

type Part = { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; count: number };

/** The disc of grass, as corners like a tree's. */
function groundCorners(): Float32Array {
  const out: number[] = [];
  const N = 96;
  for (let i = 0; i < N; i++) {
    const [a, b] = [(i / N) * Math.PI * 2, ((i + 1) / N) * Math.PI * 2];
    for (const [x, z] of [[0, 0], [Math.cos(b) * GROUND_REACH, Math.sin(b) * GROUND_REACH], [Math.cos(a) * GROUND_REACH, Math.sin(a) * GROUND_REACH]] as const) out.push(x, 0, z, 0, 1, 0, ...GRASS, GROUND, 0, 0);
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
export type Atlas = { colour: WebGLTexture; surface: WebGLTexture };
/** The vertex and fragment shaders of a tree drawn in full, in the model viewer, and baked into its impostor (pass 2). */
export const TREE_SOURCES = (): readonly [string, string] => [VS, FS];

/**
 * A tree's impostor baked (the owner's request, 2026-12-10): the full tree drawn from each way of the grid, flat (no perspective), by `program`
 * (TREE_SOURCES' shaders) from `full` (its corners, as glTrees.ts lays them out), its pictures `px` square. Leaves the target the canvas's own.
 */
export function bakeImpostor(gl: WebGL2RenderingContext, program: WebGLProgram, u: Record<string, WebGLUniformLocation | null>, tree: Tree, full: { vao: WebGLVertexArrayObject; count: number }, px = FRAME_PX): Atlas {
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
  gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
  gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, side, side);
  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, atlas.colour, 0);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT1, gl.TEXTURE_2D, atlas.surface, 0);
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
  gl.uniform1i(u.u_pass!, 2);
  gl.uniform1i(u.u_zero!, 0);
  gl.uniform3fv(u.u_offset!, [0, 0, 0]);
  gl.uniform3fv(u.u_sun!, unit(BAKE_SUN));
  gl.uniform3fv(u.u_centre!, tree.centre);
  gl.uniform1f(u.u_radius!, tree.radius);
  gl.bindVertexArray(full.vao);
  const [c, R] = [tree.centre, tree.radius];
  for (let j = 0; j < FRAMES; j++)
    for (let i = 0; i < FRAMES; i++) {
      const { way, right, up } = frameAt(i, j);
      gl.viewport(i * px, j * px, px, px);
      // (Flat along `way`, the tree's sphere filling the picture; nearer the eye, smaller in depth.)
      const m = new Float32Array(16);
      for (let k = 0; k < 3; k++) {
        m[k * 4] = right[k]! / R;
        m[k * 4 + 1] = up[k]! / R;
        m[k * 4 + 2] = -way[k]! / R;
      }
      m[12] = -dot(c, right) / R;
      m[13] = -dot(c, up) / R;
      m[14] = dot(c, way) / R;
      m[15] = 1;
      gl.uniformMatrix4fv(u.u_view!, false, m);
      gl.uniform3fv(u.u_frameRight!, right);
      gl.uniform3fv(u.u_frameUp!, up);
      gl.uniform3fv(u.u_frameBack!, way);
      gl.drawArrays(gl.TRIANGLES, 0, full.count);
    }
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
  private readonly ground: Part;
  private readonly square: Part;
  private readonly parts = new Map<Float32Array, Part>();
  private readonly atlases = new Map<Tree, Atlas>();

  static create(target: HTMLCanvasElement | Surface): TreeRenderer | null {
    // (Its own depth and stencil: the trees in depth, their shadows laid once on the grass.)
    const surface = surfaceFor(target, { ...GL_ATTRIBUTES, alpha: false, antialias: true, depth: true, stencil: true });
    return surface && new TreeRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.ref = requestProgram(this.gl, VS, FS);
    this.impostorRef = requestProgram(this.gl, IMPOSTOR_VS, IMPOSTOR_FS);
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

  /** The tree's own uniforms: its bark, its crown. */
  private treeUniforms(u: Record<string, WebGLUniformLocation | null>, tree: Tree) {
    const gl = this.gl;
    gl.uniform3fv(u.u_bark!, tree.bark);
    gl.uniform3fv(u.u_crown!, tree.crown);
    gl.uniform3fv(u.u_crownSize!, tree.crownSize.map((v) => Math.max(0.3, v)));
  }

  /** Its impostor's pictures, baked the first time it is asked for. */
  private atlasOf(tree: Tree, program: { program: WebGLProgram; u: Record<string, WebGLUniformLocation | null> }): Atlas {
    let atlas = this.atlases.get(tree);
    if (!atlas) this.atlases.set(tree, (atlas = bakeImpostor(this.gl, program.program, program.u, tree, this.part(tree.full))));
    return atlas;
  }

  /** Draws the trees (none: the grass alone) seen by `eye` on a stage so big (px), lit from `sun` (a way to it). */
  draw(trees: readonly Planted[], eye: TreeEye, stage: { width: number; height: number }, dpr: number, sun: V3) {
    const gl = this.gl;
    const program = this.ref.get();
    const impostor = this.impostorRef.get();
    if (!program || !impostor || gl.isContextLost()) return;
    // (Baked first: it has a target of its own.)
    for (const t of trees) if (t.level === 'impostor') this.atlasOf(t.tree, program);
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

    const useMesh = (pass: number) => {
      gl.useProgram(program.program);
      const u = program.u;
      gl.uniformMatrix4fv(u.u_view!, false, view);
      gl.uniform3fv(u.u_sun!, way);
      gl.uniform1i(u.u_zero!, 0);
      gl.uniform1i(u.u_pass!, pass);
      return u;
    };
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
      const offset: V3 = [t.at[0], 0, t.at[1]];
      if (t.level !== 'impostor') {
        const u = useMesh(pass);
        this.treeUniforms(u, t.tree);
        gl.uniform3fv(u.u_offset!, offset);
        gl.uniform2fv(u.u_shown!, t.shown ?? [0, 1]);
        const p = this.part(t.level === 'full' ? t.tree.full : t.tree.mid);
        gl.bindVertexArray(p.vao);
        gl.drawArrays(gl.TRIANGLES, 0, p.count);
        return;
      }
      const u = useImpostor(pass);
      const atlas = this.atlases.get(t.tree)!;
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, atlas.colour);
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, atlas.surface);
      const centre: V3 = [t.tree.centre[0] + offset[0], t.tree.centre[1], t.tree.centre[2] + offset[2]];
      gl.uniform3fv(u.u_centre!, centre);
      gl.uniform1f(u.u_radius!, t.tree.radius);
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
      gl.disable(gl.DEPTH_TEST);
      gl.enable(gl.STENCIL_TEST);
      gl.stencilFunc(gl.EQUAL, 0, 0xff);
      gl.stencilOp(gl.KEEP, gl.KEEP, gl.INCR);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ZERO, gl.CONSTANT_COLOR);
      gl.blendColor(0.45, 0.58, 0.78, 1);
      for (const t of trees) drawTree(t, 1);
      gl.disable(gl.BLEND);
      gl.disable(gl.STENCIL_TEST);
      gl.enable(gl.DEPTH_TEST);
      gl.depthMask(true);
    }
    for (const t of trees) drawTree(t, 0);
    gl.bindVertexArray(null);
  }

  dispose() {
    for (const p of this.parts.values()) this.free(p);
    this.parts.clear();
    for (const a of this.atlases.values()) {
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
function viewMatrix({ eye, right, up, back, focal }: TreeEye, { width, height }: { width: number; height: number }): Float32Array {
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
