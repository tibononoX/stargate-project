// The test planet's obstacles (course.ts) drawn in front of its gate by the graphics card: a layer of the scene's canvas
// under the characters, flat tones in the hour's light, a line every half metre up their sides. Drawn when the window or
// the light changes.
import { useRef } from 'react';
import { useGlCanvas } from '../../features/useGlCanvas.ts';
import type { Eye } from '../../lib/character/ground.ts';
import type { CharacterLight } from '../../lib/character/glPerson.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from '../../lib/gl3d.ts';
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { releaseSurface, surfaceFor, type Surface } from '../../lib/glSurface.ts';
import { COURSE, type Use } from './course.ts';

const COLORS: Record<Use, [number, number, number]> = { climb: [0.62, 0.63, 0.6], walk: [0.7, 0.68, 0.6], jump: [0.42, 0.56, 0.62], duck: [0.83, 0.5, 0.26], vault: [0.78, 0.33, 0.24] };
/** The shade at their feet reaches this far, m. */
const SHADE = 0.4;
const CORNER = 10;

/** Every face that can be seen, a corner: its place, its way out, its colour, 0; the shade at their feet first: its place, half the footprint's sizes, from its middle, 1. */
function mesh() {
  const corners: number[] = [];
  const triangles: number[] = [];
  const quad = (points: readonly (readonly number[])[]) => {
    const first = corners.length / CORNER;
    for (const p of points) corners.push(...p);
    triangles.push(first, first + 1, first + 2, first, first + 2, first + 3);
  };
  for (const o of COURSE) {
    if (o.low !== undefined || o.x1 - o.x0 < 0.2) continue;
    const [cx, cz, hx, hz] = [(o.x0 + o.x1) / 2, (o.z0 + o.z1) / 2, (o.x1 - o.x0) / 2, (o.z1 - o.z0) / 2];
    quad([[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([a, b]) => [cx + a! * (hx + SHADE), 0, cz + b! * (hz + SHADE), hx, hz, 0, a! * (hx + SHADE), b! * (hz + SHADE), 0, 1]));
  }
  for (const o of COURSE) {
    const c = COLORS[o.use];
    const y = o.low ?? 0;
    const face = (out: number[], points: number[][]) => quad(points.map((p) => [...p, ...out, ...c, 0]));
    const { x0, x1, z0, z1, top0, top1 } = o;
    face([0, 1, (top0 - top1) / (z1 - z0)], [[x0, top0, z0], [x1, top0, z0], [x1, top1, z1], [x0, top1, z1]]);
    face([0, 0, 1], [[x0, y, z1], [x1, y, z1], [x1, top1, z1], [x0, top1, z1]]);
    face([-1, 0, 0], [[x0, y, z0], [x0, y, z1], [x0, top1, z1], [x0, top0, z0]]);
    face([1, 0, 0], [[x1, y, z0], [x1, y, z1], [x1, top1, z1], [x1, top0, z0]]);
    if (y > 0) face([0, -1, 0], [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]]);
  }
  return { corners: new Float32Array(corners), triangles: new Uint16Array(triangles) };
}

const VS = `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
layout(location = 3) in float a_kind;
${EYE_GLSL}
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
flat out float v_kind;
void main() {
  v_at = a_at;
  v_out = a_out;
  v_color = a_color;
  v_kind = a_kind;
  gl_Position = seen(a_at);
}`;
const FS = `#version 300 es
precision highp float;
in vec3 v_at;
in vec3 v_out;
in vec3 v_color;
flat in float v_kind;
uniform vec3 u_light;
uniform vec3 u_shade;
uniform vec3 u_from;
uniform vec4 u_veil;
out vec4 o;
void main() {
  if (v_kind > 0.5) {
    float near = max(0.0, 1.0 - length(max(abs(v_color.xy) - v_out.xy, 0.0)) / ${SHADE.toFixed(2)});
    o = vec4(0.0, 0.0, 0.0, 0.34 * near * near);
    return;
  }
  vec3 n = normalize(v_out);
  float sun = dot(n, u_from);
  vec3 c = v_color * mix(u_shade * (0.86 + 0.14 * n.y), u_light, smoothstep(0.0, 0.5, sun));
  if (n.y < 0.5) {
    float at = v_at.y / 0.5;
    float f = max(fwidth(at), 1e-4);
    float line = abs(at - floor(at + 0.5));
    if (at > 0.4) c *= 1.0 - 0.3 * (1.0 - smoothstep(0.5 * f, 1.5 * f, line));
  }
  o = vec4(mix(c, u_veil.rgb, u_veil.a), 1.0);
}`;

class CourseRenderer {
  private gl: WebGL2RenderingContext;
  private ref: ProgramRef;
  private mesh: Buffers | null = null;
  private samples: Samples;
  private drawn = '';

  static create(target: HTMLCanvasElement | Surface): CourseRenderer | null {
    const surface = surfaceFor(target);
    return surface && new CourseRenderer(surface);
  }

  private constructor(private surface: Surface) {
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    this.ref = requestProgram(this.gl, VS, FS);
  }

  get failed() {
    return this.ref.failed;
  }

  draw(eye: Eye, view: { width: number; height: number }, dpr: number, light: CharacterLight) {
    const key = JSON.stringify([eye, view, dpr, light.light, light.from, light.veil]);
    const program = this.ref.get();
    const gl = this.gl;
    if (key === this.drawn || !program || gl.isContextLost()) return;
    this.drawn = key;
    this.mesh ??= uploadMesh(gl, mesh(), [[0, 3, 0], [1, 3, 3], [2, 3, 6], [3, 1, 9]], CORNER);
    const box = { x: 0, y: 0, w: view.width, h: view.height };
    const [w, h] = [Math.round(view.width * dpr), Math.round(view.height * dpr)];
    this.surface.place(w, h, box);
    this.samples.begin(w, h);
    gl.useProgram(program.program);
    setEye(gl, program, eye, box);
    gl.uniform3fv(program.u.u_light!, light.light as unknown as number[]);
    gl.uniform3fv(program.u.u_shade!, light.shade as unknown as number[]);
    gl.uniform3fv(program.u.u_from!, light.from as unknown as number[]);
    gl.uniform4f(program.u.u_veil!, ...(light.veil?.color ?? [0, 0, 0]), light.veil?.amount ?? 0);
    gl.bindVertexArray(this.mesh.vao);
    gl.drawElements(gl.TRIANGLES, this.mesh.count, gl.UNSIGNED_SHORT, 0);
    this.samples.end(this.surface);
    this.samples.free();
  }

  dispose() {
    freeMesh(this.gl, this.mesh);
    this.samples.free();
    releaseSurface(this.surface);
  }
}

export function CourseLayer({ eye, view, light }: { eye: Eye; view: { width: number; height: number }; light: CharacterLight }) {
  const holder = useRef<HTMLDivElement>(null);
  useGlCanvas(holder, CourseRenderer.create, (r) => r.draw(eye, view, window.devicePixelRatio || 1, light), 'test planet');
  return <div ref={holder} className="scene-layer" aria-hidden="true" />;
}
