// A forest tree of make.ts drawn in the Witness's painterly way (the owner's choice, 2026-12-10): soft wrapped light, warm where the sun is and
// cool, sky-lit, in the shade, a crown darker and cooler inside, light through its leaves; its leaf cards cut to their shape; its bark painted in
// 3D along the way its wood runs, so it carries on through the forks. On a disc of grass, its shadow cool on it (planar, by the stencil). For the
// 3D model viewer (models/ModelViewer.tsx), on a canvas of its own; Play in 3D's forest will be drawn from the same shader.
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { GL_ATTRIBUTES, releaseSurface, surfaceFor, type Surface } from '../../lib/glSurface.ts';
import { MAT, STRIDE, type Tree } from './make.ts';

type V3 = readonly [number, number, number];
/** What the eye is: its place and its ways (right, up, back from what it looks at), and px a metre at one metre off. */
export type TreeEye = { eye: V3; right: V3; up: V3; back: V3; focal: number };

/** The grass the trees stand on (camera/world.ts COLORS `grass`), and its material. */
const GRASS: V3 = [0.446, 0.529, 0.281];
const GROUND = 10;
/** How far the grass reaches round the tree, m. */
const GROUND_REACH = 16;

const VS = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec3 a_mat;
uniform mat4 u_view;
uniform int u_pass;
uniform vec3 u_sun;
out vec3 v_normal; out vec3 v_colour; out vec3 v_at; flat out int v_mat; out vec2 v_uv;
void main() {
  v_normal = a_normal; v_colour = a_colour; v_at = a_at; v_mat = int(a_mat.x + 0.5); v_uv = a_mat.yz;
  vec3 q = a_at;
  // Its shadow: laid on the ground along the sun.
  if (u_pass == 1) q = vec3(q.x - u_sun.x / u_sun.y * q.y, 0.002, q.z - u_sun.z / u_sun.y * q.y);
  gl_Position = u_view * vec4(q, 1.0);
}`;

const FS = `#version 300 es
precision highp float; precision highp int;
in vec3 v_normal; in vec3 v_colour; in vec3 v_at; flat in int v_mat; in vec2 v_uv;
uniform int u_pass; uniform vec3 u_sun; uniform vec3 u_bark; uniform vec3 u_crown; uniform vec3 u_crownSize;
uniform highp int u_zero;
out vec4 o;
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
void main() {
  if (cut(v_mat, v_uv)) discard;
  if (u_pass == 1) { o = vec4(0, 0, 0, 1); return; }
  vec3 n = normalize(v_normal); vec3 col = v_colour; float foliage = 0.0;
  vec2 uv = v_uv;
  if (v_mat == ${GROUND}) { col *= 0.8 + 0.3 * fbm(v_at.xz * 1.4); col = mix(col, vec3(0.5, 0.42, 0.28), smoothstep(0.62, 0.75, fbm(v_at.xz * 0.6 + 4.0)) * 0.5); }
  if (v_mat == ${MAT.spruceBark}) { col = u_bark * (0.9 + 0.18 * fbm(uv * vec2(8.0, 3.0))); }
  if (v_mat == ${MAT.oak} || v_mat == ${MAT.beech} || v_mat == ${MAT.birch}) {
    // The wood: the way it runs in the colour; the bark painted in 3D along it.
    vec3 A = normalize(v_colour); vec3 s1 = normalize(cross(A, normalize(vec3(0.31, 0.52, 0.79)))); vec3 s2 = cross(A, s1);
    vec3 q = vec3(dot(v_at, s1), dot(v_at, s2), dot(v_at, A));
    col = u_bark;
    if (v_mat == ${MAT.oak}) {
      // Oak, after the owner's photograph, kept quiet: long narrow ridges up the wood, splitting and joining, soft fissures between, now and then
      // a faint crack across a ridge; the tops a little greyer; hardly any relief.
      vec3 qq = q * vec3(15.0, 15.0, 0.9); qq.xy += 0.35 * vec2(vn3(q * vec3(2.0, 2.0, 0.4)), vn3(q * vec3(2.0, 2.0, 0.4) + 5.0));
      vec2 pl = vor3(qq); float id = pl.y;
      float along = q.z * (2.0 + 1.2 * fract(id * 13.7)) + id * 9.0;
      float crack = smoothstep(0.06, 0.0, abs(fract(along) - 0.5) * 2.0 - 0.9) * step(0.8, fract(id * 7.3 + floor(along) * 0.37));
      float rough = vn3(q * vec3(30.0, 30.0, 6.0));
      float H = smoothstep(0.0, 0.16, pl.x) * (1.0 - 0.3 * crack) * (0.95 + 0.05 * rough);
      vec3 dpx = dFdx(v_at), dpy = dFdy(v_at); vec3 r1 = cross(dpy, n), r2 = cross(n, dpx); float det = dot(dpx, r1);
      n = normalize(abs(det) * n - sign(det) * (dFdx(H) * r1 + dFdy(H) * r2) * 0.0015);
      vec3 deep = u_bark * 0.84, top = mix(u_bark * 1.04, vec3(0.42, 0.39, 0.35), 0.06 + 0.08 * vn3(q * vec3(3.0, 3.0, 0.8)));
      col = mix(deep, top * (0.97 + 0.05 * rough), H) * (0.97 + 0.06 * id);
      float moss = smoothstep(1.4, 0.1, v_at.y) * smoothstep(0.5, 0.72, fbm3(q * vec3(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(normalize(v_normal), u_sun));
      col = mix(col, vec3(0.3, 0.42, 0.16), moss * 0.6);
    }
    if (v_mat == ${MAT.beech}) {
      // Beech: smooth grey, mottled, lichen; dark eyes where branches were, a few wrinkles; greener on the shaded side; moss low down.
      col *= 0.8 + 0.32 * fbm3(q * vec3(3.0, 3.0, 1.0)); col = mix(col, col * vec3(0.95, 1.0, 0.9) * 1.18, smoothstep(0.52, 0.7, fbm3(q * vec3(6.0, 6.0, 2.0) + 4.0)) * 0.7);
      col *= 0.94 + 0.1 * vn3(q * vec3(25.0, 25.0, 1.5));
      col = mix(col, vec3(0.7, 0.74, 0.6), smoothstep(0.66, 0.74, fbm3(q * vec3(9.0, 9.0, 3.0) + 11.0)) * 0.55);
      vec3 e = q * vec3(2.6, 2.6, 0.9); vec3 f = fract(e) - 0.5;
      float eye = step(0.82, h3(floor(e))) * smoothstep(1.05, 0.75, length(f / vec3(0.32, 0.32, 0.06)));
      col = mix(col, col * 0.42, eye * 0.85);
      col *= 1.0 - 0.22 * smoothstep(0.93, 0.98, abs(sin(q.z * 48.0 + 2.5 * vn3(q * 6.0)))) * smoothstep(0.72, 0.88, vn3(q * vec3(4.0, 4.0, 1.0)));
      float green = smoothstep(0.6, 0.8, fbm3(q * vec3(4.0, 4.0, 0.5) + 2.0)) * smoothstep(0.3, -0.4, dot(normalize(v_normal), u_sun));
      col = mix(col, col * vec3(0.75, 0.95, 0.6), green * 0.6);
      col = mix(col, vec3(0.32, 0.44, 0.18), smoothstep(1.2, 0.0, v_at.y) * smoothstep(0.5, 0.72, fbm3(q * vec3(6.0, 6.0, 2.0))) * 0.8);
    }
    if (v_mat == ${MAT.birch}) {
      // Birch: white, its dashes across, dark marks, black at the foot.
      float dash = step(0.74, vn3(q * vec3(9.0, 9.0, 32.0))); float mark = smoothstep(0.66, 0.72, fbm3(q * vec3(4.0, 4.0, 1.3)));
      float foot = smoothstep(1.8, 0.2, v_at.y) * smoothstep(0.35, 0.6, fbm3(q * vec3(6.0, 6.0, 4.0)));
      col = vec3(0.9, 0.88, 0.82) * (0.94 + 0.08 * vn3(q * vec3(14.0, 14.0, 3.0))); col = mix(col, vec3(0.12, 0.11, 0.1), max(max(dash * 0.85, mark), foot));
    }
  }
  if (v_mat == ${MAT.oakLeaf} || v_mat == ${MAT.birchLeaf} || v_mat == ${MAT.beechLeaf}) {
    float v = abs(uv.y); col *= 1.0 + 0.1 * smoothstep(0.06, 0.0, v) * step(0.08, uv.x); col *= 0.94 + 0.12 * uv.x; foliage = 1.0; }
  if (v_mat == ${MAT.sprig}) { float v = abs(uv.y); col *= 0.9 + 0.2 * uv.x; col *= 1.0 + 0.08 * smoothstep(0.05, 0.0, v); foliage = 1.0; }
  float nl = dot(n, u_sun);
  // Soft, wrapped light: the leaves' more than the wood's.
  float d = foliage > 0.5 ? smoothstep(-0.25, 0.75, nl) : smoothstep(-0.05, 0.6, nl);
  // Inside the crown it is darker and cooler.
  float ao = foliage > 0.5 ? mix(0.42, 1.0, smoothstep(0.25, 1.0, length((v_at - u_crown) / u_crownSize))) : 1.0;
  vec3 shade = col * vec3(0.34, 0.44, 0.62) * ao;
  vec3 sunny = col * vec3(1.28, 1.2, 0.9);
  if (foliage > 0.5) sunny = mix(sunny, sunny * vec3(1.12, 1.14, 0.7) + vec3(0.03, 0.04, 0.0), 0.4);
  vec3 lit = mix(shade, sunny * mix(0.75, 1.0, ao), d);
  lit += (1.0 - d) * foliage * 0.1 * col * vec3(0.9, 1.1, 0.4);
  float lum = dot(lit, vec3(0.3, 0.59, 0.11)); lit = mix(vec3(lum), lit, 1.1);
  o = vec4(pow(max(lit, 0.0), vec3(0.9)), 1.0);
}`;

/** The disc of grass, as corners like a tree's. */
function groundCorners(): Float32Array {
  const out: number[] = [];
  const N = 72;
  for (let i = 0; i < N; i++) {
    const [a, b] = [(i / N) * Math.PI * 2, ((i + 1) / N) * Math.PI * 2];
    for (const [x, z] of [[0, 0], [Math.cos(b) * GROUND_REACH, Math.sin(b) * GROUND_REACH], [Math.cos(a) * GROUND_REACH, Math.sin(a) * GROUND_REACH]] as const) out.push(x, 0, z, 0, 1, 0, ...GRASS, GROUND, 0, 0);
  }
  return new Float32Array(out);
}

export class TreeRenderer {
  private readonly surface: Surface;
  private readonly gl: WebGL2RenderingContext;
  private readonly ref: ProgramRef;
  private readonly ground: { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; count: number };
  private tree: { of: Tree; vao: WebGLVertexArrayObject; buffer: WebGLBuffer; count: number } | null = null;

  static create(target: HTMLCanvasElement | Surface): TreeRenderer | null {
    // (Its own depth and stencil: the tree in depth, its shadow laid once on the grass.)
    const surface = surfaceFor(target, { ...GL_ATTRIBUTES, alpha: false, antialias: true, depth: true, stencil: true });
    return surface && new TreeRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.ref = requestProgram(this.gl, VS, FS);
    this.ground = this.upload(groundCorners());
  }

  get failed() {
    return this.ref.failed;
  }

  private upload(data: Float32Array) {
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

  private free(part: { vao: WebGLVertexArrayObject; buffer: WebGLBuffer }) {
    this.gl.deleteVertexArray(part.vao);
    this.gl.deleteBuffer(part.buffer);
  }

  /** Draws `tree` (none yet: the grass alone) seen by `eye` on a stage so big (px), lit from `sun` (a way to it). */
  draw(tree: Tree | null, eye: TreeEye, stage: { width: number; height: number }, dpr: number, sun: V3) {
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return;
    if (tree !== this.tree?.of) {
      if (this.tree) this.free(this.tree);
      this.tree = tree && { of: tree, ...this.upload(tree.data) };
    }
    const [w, h] = [Math.round(stage.width * dpr), Math.round(stage.height * dpr)];
    this.surface.place(w, h, { x: 0, y: 0, w: stage.width, h: stage.height });
    this.surface.bind();
    gl.useProgram(program.program);
    const u = program.u;
    gl.uniformMatrix4fv(u.u_view!, false, viewMatrix(eye, stage));
    const up = Math.hypot(...sun) || 1;
    const way: V3 = [sun[0] / up, sun[1] / up, sun[2] / up];
    gl.uniform3fv(u.u_sun!, way);
    gl.uniform1i(u.u_zero!, 0);
    gl.uniform3fv(u.u_bark!, tree?.bark ?? [0.3, 0.2, 0.15]);
    gl.uniform3fv(u.u_crown!, tree?.crown ?? [0, 5, 0]);
    gl.uniform3fv(u.u_crownSize!, (tree?.crownSize ?? [3, 3, 3]).map((v) => Math.max(0.3, v)));
    gl.clearColor(0.72, 0.84, 0.95, 1);
    gl.clearStencil(0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);
    gl.disable(gl.CULL_FACE);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.uniform1i(u.u_pass!, 0);
    gl.bindVertexArray(this.ground.vao);
    gl.drawArrays(gl.TRIANGLES, 0, this.ground.count);
    if (this.tree) {
      // Its shadow, cool, each pixel of the grass darkened once however many leaves lie over it (the sun high enough to cast one).
      if (way[1] > 0.08) {
        gl.depthMask(false);
        gl.disable(gl.DEPTH_TEST);
        gl.enable(gl.STENCIL_TEST);
        gl.stencilFunc(gl.EQUAL, 0, 0xff);
        gl.stencilOp(gl.KEEP, gl.KEEP, gl.INCR);
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ZERO, gl.CONSTANT_COLOR);
        gl.blendColor(0.45, 0.58, 0.78, 1);
        gl.uniform1i(u.u_pass!, 1);
        gl.bindVertexArray(this.tree.vao);
        gl.drawArrays(gl.TRIANGLES, 0, this.tree.count);
        gl.disable(gl.BLEND);
        gl.disable(gl.STENCIL_TEST);
        gl.enable(gl.DEPTH_TEST);
        gl.depthMask(true);
      }
      gl.uniform1i(u.u_pass!, 0);
      gl.bindVertexArray(this.tree.vao);
      gl.drawArrays(gl.TRIANGLES, 0, this.tree.count);
    }
    gl.bindVertexArray(null);
  }

  dispose() {
    if (this.tree) this.free(this.tree);
    this.free(this.ground);
    this.tree = null;
    releaseSurface(this.surface);
  }
}

/** The eye's view and perspective as one matrix (by columns), into clip space; nearest 5 cm, farthest 400 m. */
function viewMatrix({ eye, right, up, back, focal }: TreeEye, { width, height }: { width: number; height: number }): Float32Array {
  const [near, far] = [0.05, 400];
  const [kx, ky] = [(2 * focal) / width, (2 * focal) / height];
  const kz = (far + near) / (near - far);
  const kw = (2 * far * near) / (near - far);
  const dot = (a: V3) => a[0] * eye[0] + a[1] * eye[1] + a[2] * eye[2];
  // (Rows of the view: right, up, back; then the perspective, the eye looking down -back.)
  const m = new Float32Array(16);
  for (let c = 0; c < 3; c++) {
    m[c * 4] = kx * right[c]!;
    m[c * 4 + 1] = ky * up[c]!;
    m[c * 4 + 2] = kz * back[c]!;
    m[c * 4 + 3] = -back[c]!;
  }
  m[12] = -kx * dot(right);
  m[13] = -ky * dot(up);
  m[14] = -kz * dot(back) + kw;
  m[15] = dot(back);
  return m;
}
