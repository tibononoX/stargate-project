// The puddle jumper of jumper.ts drawn for the 3D model viewer (models/ModelViewer.tsx), in the trees' painterly light (the owner's choice for
// the 3D world, 2026-12-10): soft and wrapped, warm where the sun is, cool and sky-lit in the shade, the ground's own light from under. Its
// plates are real relief; here each cell's edges are shaded: shade gathered at a wall's foot, a plate's rim worn pale, a seam a thin dark line.
// Its cabin is lit by its own lamps (`power`: they, the console and the engines' faces glow), and a little by the day through the glass; the
// glass mirrors the sky more the flatter one looks along it. On the trees' grass, its shadow laid on it (planar, by the stencil).
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { GL_ATTRIBUTES, releaseSurface, surfaceFor, type Surface } from '../../lib/glSurface.ts';
import { viewMatrix, type TreeEye } from '../trees/glTrees.ts';
import { CORNERS, ENGINE, LAMPS, MAT, SPLIT, STRIDE, WINDSHIELD, type Jumper } from './jumper.ts';

type V3 = readonly [number, number, number];
type Part = { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; count: number };

/** The grass it stands on (camera/world.ts COLORS `grass`), its material, how far it reaches, m. */
const GRASS: V3 = [0.446, 0.529, 0.281];
const GROUND = 20;
const GROUND_REACH = 90;

const f = (v: number) => (Number.isInteger(v) ? `${v}.0` : `${v}`);
const vec = (v: readonly number[]) => `vec${v.length}(${v.map(f).join(', ')})`;
/** The windshield's outline, for the tiles set round it: each corner on its plate, m, and how far along the outline it is. */
const PANE = (() => {
  const o = WINDSHIELD.outline;
  let along = 0;
  const corners = o.map((p, i) => {
    const was = along;
    const q = o[(i + 1) % o.length]!;
    along += Math.hypot(q[0] - p[0], q[1] - p[1]);
    return [p[0], p[1], was] as const;
  });
  return { n: o.length, glsl: `const vec3 PANE[${o.length}] = vec3[${o.length}](${corners.map(vec).join(', ')});` };
})();

const VS = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec4 a_local;
layout(location = 4) in vec3 a_how;
uniform mat4 u_view;
uniform int u_pass;
uniform vec3 u_sun;
uniform float u_lift;
out vec3 v_normal; out vec3 v_colour; out vec3 v_at; out vec3 v_world; out vec4 v_local; flat out vec3 v_how;
void main() {
  v_normal = a_normal; v_colour = a_colour; v_at = a_at; v_local = a_local; v_how = a_how;
  vec3 q = a_at + vec3(0.0, a_how.x > ${GROUND - 0.5} ? 0.0 : u_lift, 0.0);
  v_world = q;
  // Its shadow: laid on the ground along the sun.
  if (u_pass == 1) q = vec3(q.x - u_sun.x / u_sun.y * q.y, 0.002, q.z - u_sun.z / u_sun.y * q.y);
  gl_Position = u_view * vec4(q, 1.0);
}`;

// Pass 0 its colours, 1 its shadow, 2 its glass.
const FS = `#version 300 es
precision highp float; precision highp int;
in vec3 v_normal; in vec3 v_colour; in vec3 v_at; in vec3 v_world; in vec4 v_local; flat in vec3 v_how;
uniform int u_pass; uniform vec3 u_sun; uniform vec3 u_eye; uniform float u_power; uniform float u_drive;
uniform highp int u_zero;
out vec4 o;
${PANE.glsl}
float h(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vn2(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + vec2(1, 1)), f.x), f.y); }
float fbm(vec2 p) { return 0.55 * vn2(p) + 0.3 * vn2(p * 2.03 + 7.1) + 0.15 * vn2(p * 4.1 + 3.3); }
float h3(vec3 p) { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float vn3(vec3 p) { vec3 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3(i), h3(i + vec3(1, 0, 0)), f.x), mix(h3(i + vec3(0, 1, 0)), h3(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(h3(i + vec3(0, 0, 1)), h3(i + vec3(1, 0, 1)), f.x), mix(h3(i + vec3(0, 1, 1)), h3(i + vec3(1, 1, 1)), f.x), f.y), f.z); }
float fbm3(vec3 p) { return 0.55 * vn3(p) + 0.3 * vn3(p * 2.03 + 7.1) + 0.15 * vn3(p * 4.1 + 3.3); }
// The sky a way looks at, and the grass under the skyline.
vec3 sky(vec3 d) {
  return d.y > 0.0 ? mix(vec3(0.8, 0.88, 0.95), vec3(0.4, 0.58, 0.9), pow(d.y, 0.6)) : mix(vec3(0.62, 0.68, 0.52), vec3(0.34, 0.41, 0.23), min(1.0, -d.y * 3.0));
}
// The day's light on a surface: the sun warm, the shade lit by the sky from above and by the ground from under.
vec3 paint(vec3 col, vec3 n, float sheen) {
  float nl = dot(n, u_sun);
  float d = smoothstep(-0.08, 0.6, nl) * smoothstep(-0.05, 0.12, u_sun.y);
  vec3 around = mix(vec3(0.33, 0.33, 0.25), vec3(0.38, 0.47, 0.66), smoothstep(-0.7, 0.5, n.y));
  vec3 lit = mix(col * around, col * vec3(1.27, 1.2, 0.98), d);
  vec3 v = normalize(u_eye - v_world);
  lit += sheen * (vec3(1.0, 0.96, 0.85) * pow(max(dot(n, normalize(v + u_sun)), 0.0), 36.0) * d * 0.2 + sky(reflect(-v, n)) * 0.09 * pow(1.0 - max(dot(n, v), 0.0), 3.0));
  float lum = dot(lit, vec3(0.3, 0.59, 0.11)); lit = mix(vec3(lum), lit, 1.08);
  return pow(max(lit, 0.0), vec3(0.9));
}
// Its cell's edges: a wall darker to its foot; on a face, shade at the foot of a wall, a plate's rim worn pale, a seam a thin line.
vec3 marked(vec3 col, float kind, float gap, float fine) {
  if (kind > 2.5) return col * (1.0 - 0.5 * fine * smoothstep(0.013, 0.004, gap));
  if (kind > 1.5) return col * (1.0 + 0.2 * mix(0.4, 1.0, fine) * smoothstep(0.028, 0.004, gap));
  if (kind > 0.5) return col * (1.0 - 0.46 * smoothstep(0.055, 0.0, gap));
  return col;
}
vec3 edged(vec3 col) {
  float f = v_how.y;
  if (f < -0.5) return col * mix(0.6, 0.95, clamp(v_local.y / max(v_local.w, 1e-4), 0.0, 1.0));
  float corners = floor(f / ${CORNERS}.0); f -= corners * ${CORNERS}.0;
  float way = floor(f / ${SPLIT}.0); f -= way * ${SPLIT}.0;
  vec2 at = v_local.xy, to = v_local.zw - v_local.xy;
  float across = way < 1.5 ? abs(at.x * v_local.w - at.y * v_local.z) : abs(at.x * v_local.w + at.y * v_local.z - v_local.z * v_local.w);
  float span = length(v_local.zw);
  float gap[5] = float[5](at.x, to.x, at.y, to.y, across / span);
  // (Thin lines fade where a pixel is wider than they are.)
  float fine = clamp(0.012 / max(fwidth(v_local.x) + fwidth(v_local.y), 1e-5), 0.0, 1.0);
  for (int k = 0; k < 5; k++) { col = marked(col, mod(f, 4.0), gap[k], fine); f = floor(f / 4.0); }
  // A slanted wall through a corner of the cell: bottom left, bottom right, top right, top left.
  float slant[4] = float[4](at.x * v_local.w + at.y * v_local.z, to.x * v_local.w + at.y * v_local.z, to.x * v_local.w + to.y * v_local.z, at.x * v_local.w + to.y * v_local.z);
  for (int k = 0; k < 4; k++) { col = marked(col, mod(corners, 4.0), slant[k] / span, fine); corners = floor(corners / 4.0); }
  return col;
}
// The hull's metal: weathered in broad soft patches, a fine grain, grimier low down.
vec3 worn(vec3 col) {
  col *= 0.89 + 0.22 * fbm3(v_at * 0.85);
  col *= 0.97 + 0.06 * vn3(v_at * 15.0);
  return col * mix(0.86, 1.0, smoothstep(0.0, 1.1, v_at.y));
}
// The cabin: its lamps overhead, fore and aft, and a little of the day through the glass.
vec3 within(vec3 col, vec3 n) {
  float l = 0.0;
  for (int k = 0; k < 2; k++) {
    vec3 d = (k == 0 ? ${vec(LAMPS[0]!)} : ${vec(LAMPS[1]!)}) - v_at; float far = dot(d, d);
    l += (0.25 + 0.75 * max(dot(n, normalize(d)), 0.0)) / (0.7 + 0.3 * far);
  }
  return col * vec3(1.0, 0.86, 0.56) * (1.5 * l) * u_power + col * vec3(0.5, 0.56, 0.66) * 0.14;
}
void main() {
  if (u_pass == 1) { o = vec4(0, 0, 0, 1); return; }
  int mat = int(v_how.x + 0.5);
  vec3 n = normalize(v_normal);
  vec3 col = v_colour;
  if (u_pass == 2) {
    // The glass: the sky in it, the more the flatter one looks along it; a faint tint of its own.
    vec3 v = normalize(u_eye - v_world);
    float c = max(dot(n, v), 0.0);
    float mirror = 0.05 + 0.95 * pow(1.0 - c, 5.0);
    vec3 r = reflect(-v, n);
    vec3 seen = sky(r) + vec3(1.0, 0.95, 0.8) * pow(max(dot(r, u_sun), 0.0), 400.0) * 3.0;
    float tint = 0.2;
    o = vec4(seen * mirror + col * tint * (1.0 - mirror), mirror + tint * (1.0 - mirror));
    return;
  }
  if (mat == ${GROUND}) {
    col *= 0.8 + 0.3 * fbm(v_at.xz * 1.4); col = mix(col, vec3(0.5, 0.42, 0.28), smoothstep(0.62, 0.75, fbm(v_at.xz * 0.6 + 4.0)) * 0.5);
    o = vec4(paint(col, n, 0.0), 1.0); return;
  }
  if (mat == ${MAT.cabin} || mat == ${MAT.seat} || mat == ${MAT.floor}) { o = vec4(pow(within(col, n), vec3(0.9)), 1.0); return; }
  if (mat == ${MAT.lamp}) { o = vec4(col * (0.22 + 0.95 * u_power), 1.0); return; }
  if (mat == ${MAT.beacon}) { o = vec4(col * (0.25 + 0.9 * u_drive), 1.0); return; }
  if (mat == ${MAT.engine}) {
    // An engine's face: panes of light behind bars.
    vec2 g = vec2((abs(v_at.x) - ${f(ENGINE.x[0])}) / ${f((ENGINE.x[1] - ENGINE.x[0]) / 2)}, (v_at.y - ${f(ENGINE.y[0])}) / ${f((ENGINE.y[1] - ENGINE.y[0]) / 3)});
    vec2 f = abs(fract(g) - 0.5);
    float pane = smoothstep(0.46, 0.4, max(f.x, f.y));
    vec3 dark = paint(vec3(0.2, 0.21, 0.2), n, 0.0);
    o = vec4(mix(dark, mix(paint(vec3(0.36, 0.4, 0.43), n, 1.0), col * 1.05, u_drive), pane), 1.0); return;
  }
  if (mat != ${MAT.gap}) col = edged(col);
  if (mat == ${MAT.bezel} && v_how.y > -0.5) {
    // The window's frame: a row of small tiles set in it all round, each its own length and lean, a few missing. Where it is on the
    // windshield's plate; how far from the window's edge, and how far along it.
    vec2 q = vec2(v_at.x, dot(v_at - ${vec(WINDSHIELD.origin)}, ${vec(WINDSHIELD.up)}));
    float off = 9.0, along = 0.0;
    for (int k = 0; k < ${PANE.n} + u_zero; k++) {
      vec3 a = PANE[k], b = PANE[(k + 1) % ${PANE.n}];
      vec2 e = b.xy - a.xy; float t = clamp(dot(q - a.xy, e) / dot(e, e), 0.0, 1.0);
      float d = length(q - a.xy - e * t);
      if (d < off) { off = d; along = a.z + length(e) * t; }
    }
    float pitch = 0.07;
    float nth = floor(along / pitch), s = h(vec2(nth, 3.7));
    float x = fract(along / pitch) + (h(vec2(nth, 9.1)) - 0.5) * 0.5 * (off - 0.048) / 0.03;
    float lo = 0.1 + 0.16 * s, hi = 0.92 - 0.2 * h(vec2(nth, 5.3));
    float inTile = min(min(x - lo, hi - x) * pitch, min(off - 0.02, 0.076 - off));
    float there = step(0.14, h(vec2(nth, 13.7)));
    float tile = smoothstep(0.0, 0.006, inTile) * there;
    col = mix(col * 0.9, col * 1.14, tile) * (1.0 - 0.3 * there * smoothstep(0.007, 0.0, abs(inTile)));
  }
  if (mat == ${MAT.hull} || mat == ${MAT.bezel}) col = worn(col);
  o = vec4(paint(col, n, mat == ${MAT.hull} || mat == ${MAT.bezel} ? 1.0 : 0.3), 1.0);
}`;

function groundCorners(): Float32Array {
  const out: number[] = [];
  const N = 96;
  for (let i = 0; i < N; i++) {
    const [a, b] = [(i / N) * Math.PI * 2, ((i + 1) / N) * Math.PI * 2];
    for (const [x, z] of [[0, 0], [Math.cos(b) * GROUND_REACH, Math.sin(b) * GROUND_REACH], [Math.cos(a) * GROUND_REACH, Math.sin(a) * GROUND_REACH]] as const) out.push(x, 0, z, 0, 1, 0, ...GRASS, 500, 500, 1000, 1000, GROUND, 0, 0);
  }
  return new Float32Array(out);
}

/** How it is shown: so far over the ground, m; its cabin's lamps lit, its engines' faces and the lamps under it lit (0 to 1). */
export type ShipLook = { lift: number; power: number; drive: number };

export class ShipRenderer {
  private readonly surface: Surface;
  private readonly gl: WebGL2RenderingContext;
  private readonly ref: ProgramRef;
  private readonly ground: Part;
  private readonly parts = new Map<Float32Array, Part>();

  static create(target: HTMLCanvasElement | Surface): ShipRenderer | null {
    // (Its own depth and stencil: the ship in depth, its shadow laid once on the grass.)
    const surface = surfaceFor(target, { ...GL_ATTRIBUTES, alpha: false, antialias: true, depth: true, stencil: true });
    return surface && new ShipRenderer(surface);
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

  private upload(data: Float32Array): Part {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    for (const [at, n, from] of [[0, 3, 0], [1, 3, 3], [2, 3, 6], [3, 4, 9], [4, 3, 13]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, n, gl.FLOAT, false, STRIDE * 4, from * 4);
    }
    gl.bindVertexArray(null);
    return { vao, buffer, count: data.length / STRIDE };
  }

  private part(data: Float32Array): Part {
    let p = this.parts.get(data);
    if (!p) this.parts.set(data, (p = this.upload(data)));
    return p;
  }

  /** Draws the ship (none: the grass alone) seen by `eye` on a stage so big (px), lit from `sun` (a way to it). */
  draw(ship: Jumper | null, eye: TreeEye, stage: { width: number; height: number }, dpr: number, sun: V3, look: ShipLook) {
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return;
    const [w, h] = [Math.round(stage.width * dpr), Math.round(stage.height * dpr)];
    this.surface.place(w, h, { x: 0, y: 0, w: stage.width, h: stage.height });
    this.surface.bind();
    const l = Math.hypot(sun[0], sun[1], sun[2]) || 1;
    const way: V3 = [sun[0] / l, sun[1] / l, sun[2] / l];
    gl.clearColor(0.72, 0.84, 0.95, 1);
    gl.clearStencil(0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.BLEND);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.useProgram(program.program);
    const u = program.u;
    gl.uniformMatrix4fv(u.u_view!, false, viewMatrix(eye, stage));
    gl.uniform3fv(u.u_sun!, way);
    gl.uniform3fv(u.u_eye!, eye.eye);
    gl.uniform1f(u.u_lift!, look.lift);
    gl.uniform1f(u.u_power!, look.power);
    gl.uniform1f(u.u_drive!, look.drive);
    gl.uniform1i(u.u_zero!, 0);
    const pass = (n: number, part: Part) => {
      gl.uniform1i(u.u_pass!, n);
      gl.bindVertexArray(part.vao);
      gl.drawArrays(gl.TRIANGLES, 0, part.count);
    };
    pass(0, this.ground);
    if (ship) {
      const solid = this.part(ship.solid);
      if (way[1] > 0.08) {
        // Its shadow, cool, each pixel of the grass darkened once.
        gl.depthMask(false);
        gl.disable(gl.DEPTH_TEST);
        gl.enable(gl.STENCIL_TEST);
        gl.stencilFunc(gl.EQUAL, 0, 0xff);
        gl.stencilOp(gl.KEEP, gl.KEEP, gl.INCR);
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ZERO, gl.CONSTANT_COLOR);
        gl.blendColor(0.42, 0.55, 0.76, 1);
        pass(1, solid);
        gl.disable(gl.BLEND);
        gl.disable(gl.STENCIL_TEST);
        gl.enable(gl.DEPTH_TEST);
        gl.depthMask(true);
      }
      // (Every face is wound to be seen from outside it: the cabin's walls from within.)
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.BACK);
      pass(0, solid);
      gl.depthMask(false);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      pass(2, this.part(ship.glass));
      gl.disable(gl.BLEND);
      gl.depthMask(true);
      gl.disable(gl.CULL_FACE);
    }
    gl.bindVertexArray(null);
  }

  dispose() {
    for (const p of [...this.parts.values(), this.ground]) {
      this.gl.deleteVertexArray(p.vao);
      this.gl.deleteBuffer(p.buffer);
    }
    this.parts.clear();
    releaseSurface(this.surface);
  }
}
