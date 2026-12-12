// The camera match's drawing (CameraMatch.tsx): the model over the picture, see-through and lit from the eye, its edges over it (its
// creases, its outline as seen from the camera, where nothing of it is in front), and, faint, the edges hidden behind it if asked for. A canvas of its own, on top
// of the picture; drawn only when something changed.
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { basis, clipMatrix, type MatchCamera, type V3 } from './camera.ts';

/** How strongly it is drawn, 0 to 1: the model, its edges, the edges hidden behind it. */
export type Look = { fill: number; lines: number; hidden: number };
/** The stage, px: its size, and where the picture's pixel (x, y) is on it: (ox + sx·x, oy + sy·y). */
export type Placed = { W: number; H: number; ox: number; oy: number; sx: number; sy: number; dpr: number };

const VS = `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
uniform mat4 u_clip;
out vec3 v_normal;
void main() { v_normal = a_normal; gl_Position = u_clip * vec4(a_at, 1.0); }`;
const FS = `#version 300 es
precision mediump float;
in vec3 v_normal;
uniform vec3 u_way;
uniform vec4 u_colour;
uniform int u_lit;
out vec4 o;
void main() {
  float k = u_lit == 1 ? 0.3 + 0.7 * abs(dot(normalize(v_normal), u_way)) : 1.0;
  o = vec4(u_colour.rgb * k * u_colour.a, u_colour.a);
}`;

const FILL: V3 = [0.35, 0.85, 1];
const LINE: V3 = [1, 0.25, 0.85];
const OUTLINE: V3 = [1, 0.95, 0.2];

/**
 * A mesh's edges (triangles, `stride` floats a corner, its place first, then its normal): those where it folds by more than `crease`
 * degrees or that border one triangle only, as lines; and every edge between two triangles, with their ways out and middles, for its
 * outline as seen from an eye.
 */
export function edgesOf(data: Float32Array, stride: number, crease = 20) {
  const key = (i: number) => `${Math.round(data[i]! * 1e4)},${Math.round(data[i + 1]! * 1e4)},${Math.round(data[i + 2]! * 1e4)}`;
  const n = data.length / stride / 3;
  const normals: V3[] = [];
  const middles: V3[] = [];
  const by = new Map<string, { a: number; b: number; faces: number[] }>();
  for (let t = 0; t < n; t++) {
    const at = (k: number) => (t * 3 + k) * stride;
    const p = [0, 1, 2].map((k): V3 => [data[at(k)]!, data[at(k) + 1]!, data[at(k) + 2]!]);
    const u: V3 = [p[1]![0] - p[0]![0], p[1]![1] - p[0]![1], p[1]![2] - p[0]![2]];
    const v: V3 = [p[2]![0] - p[0]![0], p[2]![1] - p[0]![1], p[2]![2] - p[0]![2]];
    let g: V3 = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    const l = Math.hypot(g[0], g[1], g[2]) || 1;
    g = [g[0] / l, g[1] / l, g[2] / l];
    // (Its way out as its corners say it.)
    const said = data[at(0) + 3]! * g[0] + data[at(0) + 4]! * g[1] + data[at(0) + 5]! * g[2];
    if (said < 0) g = [-g[0], -g[1], -g[2]];
    normals.push(g);
    middles.push([(p[0]![0] + p[1]![0] + p[2]![0]) / 3, (p[0]![1] + p[1]![1] + p[2]![1]) / 3, (p[0]![2] + p[1]![2] + p[2]![2]) / 3]);
    for (const [i, j] of [[0, 1], [1, 2], [2, 0]] as const) {
      const [ka, kb] = [key(at(i)), key(at(j))];
      const k = ka < kb ? `${ka}|${kb}` : `${kb}|${ka}`;
      const e = by.get(k);
      if (e) e.faces.push(t);
      else by.set(k, { a: at(i), b: at(j), faces: [t] });
    }
  }
  const cos = Math.cos((crease * Math.PI) / 180);
  const folds: number[] = [];
  const pairs: { a: V3; b: V3; f: number; g: number }[] = [];
  for (const e of by.values()) {
    const a: V3 = [data[e.a]!, data[e.a + 1]!, data[e.a + 2]!];
    const b: V3 = [data[e.b]!, data[e.b + 1]!, data[e.b + 2]!];
    let fold = e.faces.length === 1;
    for (let i = 1; i < e.faces.length && !fold; i++) {
      const [p, q] = [normals[e.faces[0]!]!, normals[e.faces[i]!]!];
      if (p[0] * q[0] + p[1] * q[1] + p[2] * q[2] < cos) fold = true;
    }
    if (fold) folds.push(...a, ...b);
    else if (e.faces.length === 2) pairs.push({ a, b, f: e.faces[0]!, g: e.faces[1]! });
  }
  return { folds: new Float32Array(folds), pairs, normals, middles };
}

type Part = { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; count: number };

export class MatchRenderer {
  private readonly gl: WebGL2RenderingContext;
  private readonly ref: ProgramRef;
  private readonly mesh: Part;
  private readonly folds: Part;
  private readonly outline: Part;
  private readonly edges: ReturnType<typeof edgesOf>;

  static create(canvas: HTMLCanvasElement, solid: Float32Array, stride: number): MatchRenderer | null {
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: true, depth: true });
    return gl && new MatchRenderer(gl, solid, stride);
  }

  private constructor(gl: WebGL2RenderingContext, solid: Float32Array, stride: number) {
    this.gl = gl;
    this.ref = requestProgram(gl, VS, FS);
    this.mesh = this.part(solid, stride, true);
    this.edges = edgesOf(solid, stride);
    this.folds = this.part(this.edges.folds, 3, false);
    this.outline = this.part(new Float32Array(0), 3, false);
  }

  get failed() {
    return this.ref.failed;
  }

  private part(data: Float32Array, stride: number, normals: boolean): Part {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, normals ? gl.STATIC_DRAW : gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, stride * 4, 0);
    if (normals) {
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 3, gl.FLOAT, false, stride * 4, 12);
    } else gl.vertexAttrib3f(1, 0, 0, 1);
    gl.bindVertexArray(null);
    return { vao, buffer, count: data.length / stride };
  }

  /** Draws it seen by `cam`, its picture placed on the stage so; false while its program is not ready yet. */
  draw(cam: MatchCamera, at: Placed, look: Look): boolean {
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return false;
    const [w, h] = [Math.round(at.W * at.dpr), Math.round(at.H * at.dpr)];
    if (gl.canvas.width !== w || gl.canvas.height !== h) [gl.canvas.width, gl.canvas.height] = [w, h];
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.useProgram(program.program);
    const u = program.u;
    gl.uniformMatrix4fv(u.u_clip!, false, clipMatrix(cam, at.W, at.H, at.ox, at.oy, at.sx, at.sy));
    gl.uniform3fv(u.u_way!, basis(cam).d);
    // Its outline from here: the edges between a triangle that faces the eye and one that does not.
    const out: number[] = [];
    const { pairs, normals, middles } = this.edges;
    const faces = (t: number) => {
      const [n, m] = [normals[t]!, middles[t]!];
      return n[0] * (m[0] - cam.e[0]) + n[1] * (m[1] - cam.e[1]) + n[2] * (m[2] - cam.e[2]) < 0;
    };
    for (const p of pairs) if (faces(p.f) !== faces(p.g)) out.push(...p.a, ...p.b);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.outline.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(out), gl.DYNAMIC_DRAW);
    this.outline.count = out.length / 3;
    const run = (part: Part, mode: number, colour: V3, alpha: number, lit: boolean) => {
      if (alpha <= 0 || part.count === 0) return;
      gl.uniform4f(u.u_colour!, colour[0], colour[1], colour[2], alpha);
      gl.uniform1i(u.u_lit!, lit ? 1 : 0);
      gl.bindVertexArray(part.vao);
      gl.drawArrays(mode, 0, part.count);
    };
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.CULL_FACE);
    // Its depth first, pushed back a little so its edges lie on it; then its nearest face, see-through.
    gl.colorMask(false, false, false, false);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(1, 2);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
    gl.uniform4f(u.u_colour!, 0, 0, 0, 1);
    gl.uniform1i(u.u_lit!, 0);
    gl.bindVertexArray(this.mesh.vao);
    gl.drawArrays(gl.TRIANGLES, 0, this.mesh.count);
    gl.colorMask(true, true, true, true);
    gl.depthMask(false);
    gl.depthFunc(gl.LEQUAL);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    run(this.mesh, gl.TRIANGLES, FILL, look.fill, true);
    gl.disable(gl.POLYGON_OFFSET_FILL);
    gl.depthFunc(gl.GREATER);
    run(this.folds, gl.LINES, LINE, look.hidden * look.lines, false);
    gl.depthFunc(gl.LEQUAL);
    run(this.folds, gl.LINES, LINE, look.lines, false);
    run(this.outline, gl.LINES, OUTLINE, look.lines, false);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.bindVertexArray(null);
    return true;
  }

  dispose() {
    for (const p of [this.mesh, this.folds, this.outline]) {
      this.gl.deleteVertexArray(p.vao);
      this.gl.deleteBuffer(p.buffer);
    }
  }
}
