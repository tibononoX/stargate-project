// Steam and smoke drawn (steam.ts says where): soft round puffs turned to the eye, the farthest first, lit by the sun through them, the sky and the place's lamps, through the air
// as all else (glsl.ts). A few hundred at most, only round live volcanoes, those out of view left out.
import type { Made } from './gateWorld.ts';
import { AIR_SEEN_GLSL, OPEN_GLSL, WORLD_CORNER_GLSL } from './glsl.ts';
import { GATE_LAMPS_GLSL, LAVA_CD, SUN_LUX } from './lamps.ts';
import { LAND_SEEN_GLSL } from './light.ts';
import type { Puff } from './steam.ts';

const MOST = 320;
const EACH = 8;
export const STEAM_VS = `layout(location = 0) in vec4 a_at;
layout(location = 1) in vec4 a_look;
uniform vec3 u_right;
uniform vec3 u_upward;
out vec2 v_in;
flat out vec4 v_look;
out vec3 v_world;
${WORLD_CORNER_GLSL}
void main() {
  vec2 c = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1)) * 2.0 - 1.0;
  v_in = c;
  v_look = a_look;
  v_world = a_at.xyz + a_at.w * (c.x * u_right + c.y * u_upward);
  gl_Position = u_see * vec4(v_world, 1.0);
  round_(v_world);
}`;
export const STEAM_FS = `in vec4 v_air;
in vec4 v_shine;
in vec3 v_world;
in vec2 v_in;
// How thick, its own turn, how dark, how much what is molten under it lights it.
flat in vec4 v_look;
uniform vec3 u_eyeAt;
uniform vec3 u_right;
uniform vec3 u_upward;
uniform vec3 u_direct;
uniform vec3 u_ambient;
uniform vec3 u_sunTo;
${AIR_SEEN_GLSL}
${OPEN_GLSL}
${LAND_SEEN_GLSL}
${GATE_LAMPS_GLSL}
out vec4 o;
void main() {
  float turn = 6.2832 * v_look.y;
  vec2 p = mat2(cos(turn), -sin(turn), sin(turn), cos(turn)) * v_in;
  // (Its edge in a few soft lumps, never a ring.)
  float lumps = 0.5 * sin(3.1 * p.x + 1.7 * sin(2.6 * p.y + turn) + turn) + 0.5 * sin(3.7 * p.y + 1.5 * sin(2.9 * p.x - turn));
  float r = length(v_in) * (1.12 + 0.2 * lumps);
  float k = v_look.x * (1.0 - smoothstep(0.15, 1.0, r));
  if (k < 0.004) discard;
  vec3 way = normalize(v_world - u_eyeAt);
  vec3 n = normalize(v_in.x * u_right + v_in.y * u_upward + 0.15 * lumps * u_right - way * sqrt(max(0.05, 1.0 - min(1.0, dot(v_in, v_in)))));
  vec3 paint = reflects(mix(vec3(0.94, 0.95, 0.96), vec3(0.56, 0.54, 0.54), v_look.z));
  float open_ = openAt(v_world, n) * v_shine.w;
  // (The light goes into it: what faces away has a good share still, what stands against the sun shines at its edge.)
  float lit = 0.35 + 0.65 * smoothstep(-0.6, 0.9, dot(n, u_sunTo)) + 0.35 * pow(max(dot(way, u_sunTo), 0.0), 6.0);
  vec3 light = u_ambient * (0.8 + 0.2 * n.y) + u_direct * 0.6 * lit * open_;
  vec3 c = paint * (light + lampsOn(v_world, v_world - u_eyeAt, n, 0.6));
  c += vec3(1.0, 0.36, 0.08) * (v_look.w * (0.6 - 0.4 * n.y) * min(1.2, ${(0.35 * LAVA_CD / SUN_LUX).toFixed(6)} * lavaOn_.y));
  o = vec4(asSeen(c * v_shine.rgb + v_air.rgb), 1.0) * k;
}`;

export class GlSteam {
  private readonly vao: WebGLVertexArrayObject;
  private readonly buffer: WebGLBuffer;
  private readonly data = new Float32Array(MOST * EACH);
  private count = 0;
  constructor(private readonly gl: WebGL2RenderingContext, readonly made: Made & { failed?: boolean }) {
    this.vao = gl.createVertexArray()!;
    this.buffer = gl.createBuffer()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
    for (const i of [0, 1]) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 4, gl.FLOAT, false, EACH * 4, i * 16);
      gl.vertexAttribDivisor(i, 1);
    }
    gl.bindVertexArray(null);
  }
  /** Whether any is in view this beat. */
  get any() {
    return this.count > 0;
  }
  /** This beat's puffs, those in view (`seen`), the farthest first. */
  set(puffs: readonly Puff[], eye: { x: number; y: number; z: number }, seen: (x: number, y: number, z: number, r: number) => boolean) {
    const far = (p: Puff) => Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z);
    const shown = puffs.filter((p) => p.thick > 0.01 && seen(p.x, p.y, p.z, p.r)).map((p) => ({ p, d: far(p) })).sort((a, b) => b.d - a.d).slice(-MOST);
    this.count = shown.length;
    if (!shown.length) return;
    // (One the eye is in thins out: a screen of white else.)
    shown.forEach(({ p, d }, i) => this.data.set([p.x, p.y, p.z, p.r, p.thick * Math.min(1, Math.max(0, (d / p.r - 0.35) / 0.9)), p.own, p.dark, p.lit], i * EACH));
    const { gl } = this;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.data, 0, shown.length * EACH);
  }
  /** Over all that stands, seen through, marking no depth: once in each of the depth's ranges. */
  draw(see: readonly number[], right: readonly number[], up: readonly number[]) {
    const { gl, made } = this;
    if (!this.count || !made.p || made.failed) return;
    const { p, u } = made;
    gl.useProgram(p);
    gl.uniformMatrix4fv(u.u_see!, false, see);
    gl.uniform3f(u.u_right!, right[0]!, right[1]!, right[2]!);
    gl.uniform3f(u.u_upward!, up[0]!, up[1]!, up[2]!);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.bindVertexArray(this.vao);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.count);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
  dispose() {
    this.gl.deleteVertexArray(this.vao);
    this.gl.deleteBuffer(this.buffer);
  }
}
