// How much of the sun's disc is seen from the eye (docs/backlog: the owner, 2026-12-13, its glow drawn over the gate's stone as if the stone were not there, and
// through the leaves as if they were not): a few points spread over its disc, each tested against the frame's depth once all that stands in it is drawn, an
// occlusion query each, read a frame or two later; their share seen is what its glare in the eye and its light round its disc are held to (glSky360.ts
// u_glare). Out of the view (its points clipped), as it was last seen.
import type { V3 } from './globeMap.ts';

/** How many points over its disc; how far out on it they go, in its radius; how many frames' worth may be out at once; how much of each new reading is taken. */
export const SUN_SEEN = { points: 16, out: 0.85, sets: 3, take: 0.6 } as const;

/** The points' places over the disc, in its radius: a sunflower's, even and in no rows. */
export const SUN_SPOTS: readonly (readonly [number, number])[] = Array.from({ length: SUN_SEEN.points }, (_, i) => {
  const r = SUN_SEEN.out * Math.sqrt((i + 0.5) / SUN_SEEN.points);
  const a = i * 2.399963229728653;
  return [r * Math.cos(a), r * Math.sin(a)] as const;
});

/** The ways to the points over a disc `radius` (radians) round the way to the sun `sun` (a unit way). */
export function spotsOf(sun: V3, radius: number): V3[] {
  const side: V3 = Math.abs(sun[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
  const u = unit(cross(sun, side));
  const v = cross(u, sun);
  return SUN_SPOTS.map(([a, b]) => unit([sun[0] + radius * (a * u[0] + b * v[0]), sun[1] + radius * (a * u[1] + b * v[1]), sun[2] + radius * (a * u[2] + b * v[2])]));
}
/** Whether a way is within the window of `see` (a column-major view and projection: a way, its fourth 0, the eye's place left out). */
export function inWindow(see: readonly number[], way: V3): boolean {
  const c = [0, 1, 3].map((r) => see[r]! * way[0] + see[4 + r]! * way[1] + see[8 + r]! * way[2]);
  const w = c[2]!;
  return w > 0 && Math.abs(c[0]! / w) < 1 && Math.abs(c[1]! / w) < 1;
}

const VS = `#version 300 es
uniform mat4 u_see;
uniform vec3 u_way;
void main() {
  // (A point just before the sky (drawn at 0.99999: glSky360.ts VS): what is drawn nearer hides it, the sky does not.)
  vec4 c = u_see * vec4(u_way, 0.0);
  gl_Position = vec4(c.xy, 0.99998 * c.w, c.w);
  gl_PointSize = 1.0;
}`;
const FS = `#version 300 es
precision mediump float;
out vec4 o;
void main() { o = vec4(0.0); }`;

type Made = { p: WebGLProgram | null; u: Record<string, WebGLUniformLocation> };

export class SunSeen {
  /** How much of the disc was seen when last read, 0 to 1. */
  seen = 1;
  private readonly gl: WebGL2RenderingContext;
  private readonly made: Made;
  private readonly free: WebGLQuery[][] = [];
  private readonly out: WebGLQuery[][] = [];
  constructor(gl: WebGL2RenderingContext, program: (vs: string, fs: string) => Made) {
    this.gl = gl;
    this.made = program(VS, FS);
  }
  /** Reads what is back, then asks again: after all that stands is drawn, before what is seen through (`see` as for the land, `sun` the way to it, `radius` its disc's). */
  measure(see: readonly number[], sun: V3, radius: number) {
    const gl = this.gl;
    while (this.out.length && gl.getQueryParameter(this.out[0]![SUN_SEEN.points - 1]!, gl.QUERY_RESULT_AVAILABLE)) {
      const set = this.out.shift()!;
      const passed = set.reduce((n: number, q) => n + (gl.getQueryParameter(q, gl.QUERY_RESULT) ? 1 : 0), 0);
      this.seen += SUN_SEEN.take * (passed / SUN_SEEN.points - this.seen);
      this.free.push(set);
    }
    const { p, u } = this.made;
    if (!p || this.out.length >= SUN_SEEN.sets || sun[1] < -2 * radius - 0.02 || !inWindow(see, sun)) return;
    const set = this.free.pop() ?? Array.from({ length: SUN_SEEN.points }, () => gl.createQuery()!);
    gl.useProgram(p);
    gl.uniformMatrix4fv(u.u_see!, false, see);
    gl.colorMask(false, false, false, false);
    gl.depthMask(false);
    const was = gl.getParameter(gl.DEPTH_FUNC) as number;
    gl.depthFunc(gl.LEQUAL);
    gl.depthRange(0, 1);
    gl.bindVertexArray(null);
    spotsOf(sun, radius).forEach((way, i) => {
      gl.uniform3fv(u.u_way!, way);
      gl.beginQuery(gl.ANY_SAMPLES_PASSED, set[i]!);
      gl.drawArrays(gl.POINTS, 0, 1);
      gl.endQuery(gl.ANY_SAMPLES_PASSED);
    });
    gl.depthFunc(was);
    gl.depthMask(true);
    gl.colorMask(true, true, true, true);
    this.out.push(set);
  }
  dispose() {
    for (const set of [...this.free, ...this.out]) for (const q of set) this.gl.deleteQuery(q);
    this.free.length = this.out.length = 0;
  }
}

function cross(a: V3, b: V3): V3 {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}
function unit(a: V3): V3 {
  const l = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
}
