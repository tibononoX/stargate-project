// The gate's light on the scene, worked out at each pixel (lib/gateSpill.ts says what it is made of). What is lit is already drawn: its
// colour over the light it is in is the thing's own, and the gate's light on it is added (`FS_SPILL`: a layer of land, or the ground's
// paint). So nothing is drawn twice for it. The event horizon's waves are drawn small into a texture (`Waves`), from its
// own water's noise and clock, and thrown out from there. Used by the land (lib/glLand.ts, lib/glGround.ts), the SGC's
// room (lib/glRoom.ts) and its ramp (lib/glRamp.ts).
import { HORIZON_DEFAULTS, NOISE, SLOPED } from './eventHorizon.ts';
import { HORIZON_RADIUS } from './gateShine.ts';
import { PLUME_COLOR, SHIMMER, SPILL_GAIN, SPILL_POINTS, SPILL_TINT, SPREADS, STRETCH, type Spill, type SpillOn } from './gateSpill.ts';
import { ZERO_GLSL, requestProgram, type Program, type ProgramRef } from './glProgram.ts';
import { horizonClock } from './horizonGlow.ts';
import { plumeLamp } from './vortex.ts';

/** The waves' picture: its side (px), how much of the disc's plane it holds (radii from its middle; past them it is mirrored). */
const WAVES_PX = 160;
const WAVES_HOLD = 2;
/** The broad waves thrown, against the surface's own. */
const BROAD = 0.32;
/** A gradient's colours in a row (lib/glGround.ts). */
export const RAMP = 512;
/** The most lamps. */
const LAMPS = 9;

const VS_WAVES = `#version 300 es
layout(location = 0) in vec2 a_unit;
out vec2 v_q;
void main() {
  v_q = (a_unit * 2.0 - 1.0) * ${WAVES_HOLD.toFixed(1)};
  gl_Position = vec4(a_unit * 2.0 - 1.0, 0.0, 1.0);
}`;
const FS_WAVES = `#version 300 es
precision highp float;
precision highp int;
in vec2 v_q;
uniform float u_time;
out vec4 o;
${ZERO_GLSL}
${NOISE}
${SLOPED}
// Two sizes of the surface's own waves: a crest gathers the light, a trough spreads it.
void main() {
  float h = 0.0;
  for (int i = 0; i < 2 + u_zero; i++) {
    float n = float(i);
    float a = 0.6 + 2.2 * n;
    h += sloped(vec3(mat2(cos(a), sin(a), -sin(a), cos(a)) * v_q * ${(HORIZON_DEFAULTS.water * BROAD).toFixed(2)} * (1.0 + 0.9 * n) + 9.0 * n, u_time * (0.07 + 0.05 * n) + 3.0 * n)).w * (1.0 - 0.45 * n);
  }
  o = vec4(clamp(0.5 + 0.62 * h + 0.35 * h * abs(h), 0.0, 1.0));
}`;

/** GLSL: that light on a thing. */
export const SPILLED_GLSL = `// On a thing of its own colour: most of the blue in its own hue, or a warm ground turns it grey (the owner's request, 2026-12-04); however strong, as blue.
vec3 spilled(vec3 own, vec3 blue, vec3 orange) {
  vec3 hue = mix(own, vec3(dot(own, vec3(0.2126, 0.7152, 0.0722))), 0.75);
  return 1.25 * hue * blue / (1.0 + max(blue.r, max(blue.g, blue.b))) + own * orange;
}`;

/** GLSL: the gate's light at a place (m) facing `n`. */
export const SPILL_GLSL = `
// The disc's light and its middle's height; its lowest point seen, the surface's waves' picture.
uniform vec4 u_disc;
uniform float u_low;
uniform sampler2D u_waves;
// The kawoosh: how far out its middle is, its size, its light.
uniform vec2 u_plume;
uniform vec3 u_plumeLight;
// The lit chevrons, how many, the light of one.
uniform vec3 u_lamps[${LAMPS}];
uniform int u_lampCount;
uniform vec3 u_orange;
// How far one's light goes (its square), how much the waves show: 1 as they are.
uniform vec2 u_shares;
// The event horizon's waves, thrown from it, broader the farther: about 1.
float shimmer(vec3 p) {
  float wide = 1.0 + abs(p.z) / ${SPREADS.toFixed(1)};
  // (Along the ground too: patches, not rays.)
  vec2 q = vec2(p.x, p.y - u_disc.w) / (${HORIZON_RADIUS.toFixed(3)} * wide);
  // (Less and less off to the side, where little of the light goes straight.)
  float by = u_shares.y * ${SHIMMER.toFixed(2)} * min(1.0, abs(p.z) / 1.6) / (1.0 + abs(p.z) / 22.0) * (1.0 - smoothstep(0.7, 2.1, length(q)));
  q.y += ${(SPREADS / HORIZON_RADIUS / STRETCH).toFixed(3)} * log(wide);
  return 1.0 + by * (2.0 * textureLod(u_waves, q / ${(2 * WAVES_HOLD).toFixed(1)} + 0.5, 0.0).r - 1.0);
}
// (As lib/gateSpill.ts discOn.)
float discOn(vec3 p, vec3 n) {
  float e = 0.0;
  for (int i = 0; i < ${SPILL_POINTS}; i++) {
    float r = sqrt((float(i) + 0.5) / ${SPILL_POINTS}.0) * ${HORIZON_RADIUS.toFixed(3)};
    float a = float(i) * 2.39996;
    vec3 v = vec3(cos(a) * r, u_disc.w + sin(a) * r, 0.0);
    float shows = step(u_low, v.y);
    v -= p;
    float d2 = dot(v, v) + 0.5;
    e += shows * max(0.0, dot(n, v)) * (abs(v.z) + 0.35) / (d2 * d2);
  }
  return min(1.0, e * ${((HORIZON_RADIUS * HORIZON_RADIUS) / SPILL_POINTS).toFixed(4)});
}
// The event horizon's and the kawoosh's light (times shimmer there), then the chevrons'.
void spillAt(vec3 p, vec3 n, out vec3 blue, out vec3 orange) {
  blue = u_disc.rgb * discOn(p, n);
  if (u_plume.y > 0.0) {
    vec3 v = vec3(0.0, u_disc.w, u_plume.x) - p;
    float d2 = dot(v, v);
    // (A big soft lamp: it reaches a little round what faces away. The ring and its disc hide half of it from behind them.)
    float faces = max(0.0, (dot(n, v) / sqrt(d2 + 0.01) + 0.25) / 1.25);
    blue += u_plumeLight * faces * u_plume.y * u_plume.y / (u_plume.y * u_plume.y + d2) * (p.z < 0.0 ? 0.5 : 1.0);
  }
  blue *= ${SPILL_GAIN.toFixed(1)};
  orange = vec3(0.0);
  for (int i = 0; i < u_lampCount; i++) {
    vec3 v = u_lamps[i] - p;
    float d2 = dot(v, v);
    orange += u_orange * max(0.0, 0.3 + 0.7 * dot(n, v) / sqrt(d2 + 0.01)) / (1.0 + d2 / (0.35 * u_shares.x));
  }
}
${SPILLED_GLSL}`;

/** How what is lit stands before the eye, for both halves of its program. */
const STANDS_GLSL = `
// The eye: the gate's middle and the horizon (px), px a metre at the ring times the eye's distance, its height; its distance.
uniform vec4 u_eye;
uniform float u_away;
// How it stands (SpillOn): 0 the ground, 1 things, 2 a wall; between which distances.
uniform int u_on;
uniform vec2 u_stands;
// Where a place of the screen is (m), what stands there having its foot so far under the horizon (px).
vec3 placeAt(vec2 pos, float foot) {
  float down = pos.y - u_eye.y;
  float z = u_on == 2 ? u_stands.y : clamp(u_away - u_eye.z * u_eye.w / max(foot, 0.5), u_stands.y, u_stands.x);
  float k = (u_away - z) / u_eye.z;
  return vec3((pos.x - u_eye.x) * k, u_on == 0 ? 0.0 : u_eye.w - down * k, z);
}`;

/** The grid the light on the ground and the walls is worked out on, px: it changes smoothly (things by each pixel). */
const CELL = 20;
export const spillCells = (w: number, h: number): [number, number] => [Math.max(1, Math.ceil(w / CELL)), Math.max(1, Math.ceil(h / CELL))];
export const VS_SPILL = `#version 300 es
precision highp float;
precision highp int;
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
uniform vec4 u_rect;
uniform vec2 u_cells;
${SPILL_GLSL}
${STANDS_GLSL}
out vec2 v_pos;
out vec3 v_blue;
out vec3 v_orange;
void main() {
  int wide = int(u_cells.x);
  v_pos = u_rect.xy + (vec2(float(gl_InstanceID % wide), float(gl_InstanceID / wide)) + a_unit) / u_cells * u_rect.zw;
  v_blue = vec3(0.0);
  v_orange = vec3(0.0);
  if (u_on != 1) spillAt(placeAt(v_pos, v_pos.y - u_eye.y), u_on == 0 ? vec3(0.0, 1.0, 0.0) : vec3(0.0, 0.0, 1.0), v_blue, v_orange);
  vec2 p = (v_pos - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(p.x, -p.y, 0.0, 1.0);
}`;

export const FS_SPILL = `#version 300 es
precision highp float;
precision highp int;
in vec2 v_pos;
in vec3 v_blue;
in vec3 v_orange;
// What is lit: a layer of land as drawn (times u_own: its own colour), or a paint, in a clip.
uniform int u_paint;
uniform sampler2D u_tex;
uniform vec4 u_texBox;
uniform vec3 u_own;
uniform vec4 u_color;
uniform vec4 u_lin;
uniform vec3 u_rad;
uniform int u_clip;
uniform sampler2D u_clipTex;
uniform vec4 u_clipBox;
// How much of it shows.
uniform float u_opacity;
// Where the foot of each thing is (px down, two bytes; none: where it is seen), drawn with the layer.
uniform int u_footed;
uniform sampler2D u_feet;
uniform vec2 u_from;
${SPILL_GLSL}
${STANDS_GLSL}
out vec4 o;
void main() {
  vec4 c;
  if (u_paint < 0) c = texture(u_tex, vec2((v_pos.x - u_texBox.x) / u_texBox.z, 1.0 - (v_pos.y - u_texBox.y) / u_texBox.w));
  else if (u_paint == 0) c = u_color;
  else c = texture(u_tex, vec2((clamp(u_paint == 1 ? dot(v_pos - u_lin.xy, u_lin.zw) : length(v_pos - u_rad.xy) / max(u_rad.z, 0.001), 0.0, 1.0) * ${RAMP - 1}.0 + 0.5) / ${RAMP}.0, 0.5));
  float m = u_opacity;
  if (u_clip == 1) {
    vec2 uv = vec2((v_pos.x - u_clipBox.x) / u_clipBox.z, 1.0 - (v_pos.y - u_clipBox.y) / u_clipBox.w);
    m *= (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0) ? 0.0 : texture(u_clipTex, uv).r;
  }
  if (c.a * m < 0.004) discard;
  // How far from the ring's plane it is: the ground seen there, or as far as it stands.
  float foot = v_pos.y - u_eye.y;
  if (u_footed == 1) {
    vec4 f = texelFetch(u_feet, ivec2(gl_FragCoord.xy - u_from), 0);
    if (f.a > 0.5) foot = (f.r * 255.0 + f.g) * 16.0 - 8.0 - u_eye.y;
  }
  vec3 p = placeAt(v_pos, foot);
  vec3 blue = v_blue;
  vec3 orange = v_orange;
  // Things in front of the gate turn their dark side to us (what comes through and round them shows); those behind it, their lit one.
  if (u_on == 1) spillAt(p, p.z > 0.0 ? vec3(0.0, 0.5, -0.45) : vec3(0.0, 0.35, 0.94), blue, orange);
  blue *= shimmer(p);
  o = vec4(spilled(min(c.rgb * u_own, vec3(1.0)), blue, orange) * m, 0.0);
}`;

/** The event horizon's waves as it throws them: drawn small, at most every 30 ms. */
export class Waves {
  private gl: WebGL2RenderingContext;
  private ref: ProgramRef;
  private tex: WebGLTexture | null = null;
  private fbo: WebGLFramebuffer | null = null;
  private at = NaN;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.ref = requestProgram(gl, VS_WAVES, FS_WAVES);
  }

  get failed() {
    return this.ref.failed;
  }

  /** The waves now (`quad`: a unit square's corners), or null until its program is ready; leaves another target bound. */
  now(quad: WebGLVertexArrayObject): WebGLTexture | null {
    const gl = this.gl;
    const program = this.ref.get();
    if (!program) return null;
    if (!this.tex) {
      this.tex = gl.createTexture();
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.tex);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.R8, WAVES_PX, WAVES_PX);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.MIRRORED_REPEAT], [gl.TEXTURE_WRAP_T, gl.MIRRORED_REPEAT]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
      this.fbo = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.tex, 0);
    }
    const clock = horizonClock();
    if (clock === this.at) return this.tex;
    this.at = clock;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.viewport(0, 0, WAVES_PX, WAVES_PX);
    gl.disable(gl.BLEND);
    gl.disable(gl.SCISSOR_TEST);
    gl.useProgram(program.program);
    gl.uniform1f(program.u.u_time!, clock);
    gl.bindVertexArray(quad);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    return this.tex;
  }

  dispose() {
    this.gl.deleteTexture(this.tex);
    this.gl.deleteFramebuffer(this.fbo);
    this.tex = null;
    this.at = NaN;
  }
}

const WAVES = new WeakMap<WebGL2RenderingContext, Waves>();
/** The waves of a context: its layers share them. */
export function wavesOf(gl: WebGL2RenderingContext): Waves {
  let w = WAVES.get(gl);
  if (!w) WAVES.set(gl, (w = new Waves(gl)));
  return w;
}

/** Whether the light changes from frame to frame (the event horizon's, the kawoosh's), not the chevrons' alone. */
export const spillMoves = (s: Spill, level: number) => !!s.shine.horizon && level > 0.002;

/** Gives a program (with SPILL_GLSL) the gate's light now: `level`, the event horizon's (0 to 1), `ms`, the server's time; the waves on texture unit `unit`. */
export function setSpill(gl: WebGL2RenderingContext, { u }: Program, s: Pick<Spill, 'shine' | 'vortex' | 'low'>, level: number, ms: number, waves: WebGLTexture | null, unit: number) {
  const { horizon, centre, chevrons, orange } = s.shine;
  const on = horizon ? level : 0;
  const [r, g, b] = SPILL_TINT.map((t, i) => t * (horizon?.[i] ?? 0) * on);
  gl.uniform4f(u.u_disc!, r!, g!, b!, centre);
  gl.uniform1f(u.u_low!, s.low);
  const plume = horizon ? plumeLamp(s.vortex, ms - (s.vortex?.at ?? 0)) : null;
  gl.uniform2f(u.u_plume!, plume?.z ?? 0, plume?.r ?? 0);
  gl.uniform3f(u.u_plumeLight!, ...(PLUME_COLOR.map((c) => c * s.shine.plume * (plume?.power ?? 0)) as [number, number, number]));
  const lamps = chevrons.slice(0, LAMPS);
  gl.uniform1i(u.u_lampCount!, lamps.length);
  if (lamps.length > 0) gl.uniform3fv(u.u_lamps!, lamps.flat());
  gl.uniform3f(u.u_orange!, orange[0], orange[1], orange[2]);
  gl.uniform2f(u.u_shares!, Math.max(0.05, s.shine.reach) ** 2, s.shine.waves);
  // (None for what is against it: our own gate's stone.)
  if (!waves) return;
  gl.activeTexture(gl.TEXTURE0 + unit);
  gl.bindTexture(gl.TEXTURE_2D, waves);
  gl.uniform1i(u.u_waves!, unit);
}

/** And how what is lit stands before the eye. */
export function setStands(gl: WebGL2RenderingContext, { u }: Program, s: Spill, on: SpillOn) {
  gl.uniform4f(u.u_eye!, s.eye.cx, s.eye.horizon, s.eye.focal, s.eye.eye);
  gl.uniform1f(u.u_away!, s.eye.distance);
  gl.uniform1i(u.u_on!, on.on === 'ground' ? 0 : on.on === 'things' ? 1 : 2);
  gl.uniform2f(u.u_stands!, on.near, on.far);
}
