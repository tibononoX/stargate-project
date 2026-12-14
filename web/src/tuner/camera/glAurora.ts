// Play in 3D's aurora on the graphics card (docs/real-sky-plan/05 phase 5): the 2D game's ribbons (lib/glAurora.ts, copied and changed here: CLAUDE.md,
// the 2D game is separate) on the real planet. Each line of sight from the eye, wherever it is (on foot, flying, in orbit), stepped through the aurora's
// layer over the planet's ball where it crosses its ovals round the magnetic poles (aurora.ts: both, their night sides nearer the equator, brighter there):
// up to three ribbons in each, winding along the oval in sweeping S-curves, folds and kinks on them, rays along them, drifting as the 2D's do. Their light
// in the eye's units, their lines' own (aurora.ts auroraLight, by kilorayleighs): drawn into a picture at half the window's size, which the sky adds to its
// own light before the eye's curve (glSky360.ts), and which is laid over the land when the eye is above the aurora's floor (from orbit: `over`).
import { RIBBONS, type AuroraNow } from './aurora.ts';
import { TONE_GLSL } from './globeGlsl.ts';

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
type V3 = readonly [number, number, number];

/** Its picture's unit, its own in every program that reads it (the others take 6 to 31); bound again before each use: the gate's glow (lib/glBloom.ts) takes the first units for its levels. */
export const AURORA_UNIT = 5;
/** Its picture holds its light in billionths of the sky's unit (a share of the Sun's light from the Earth a steradian: a kilorayleigh of green is 1.5e-9 of it, lost in half floats as it is). */
export const AURORA_STORE = 1e9;

const VS = `#version 300 es
layout(location = 0) in vec2 a_at;
out vec2 v_at;
void main() { v_at = a_at; gl_Position = vec4(a_at, 0.99999, 1.0); }`;

const FS = `#version 300 es
precision highp float;
in vec2 v_at;
// The window's ways (as the sky's: right, up, ahead), the eye's frame on the planet, the eye from the planet's middle (km).
uniform mat3 u_way;
uniform mat3 u_frame;
uniform vec3 u_eye;
// The magnetic pole, the way away from the sun (the planet's frame).
uniform vec3 u_pole;
uniform vec3 u_night;
// Its oval's edges on its night side (radians of latitude), how far its day side is nearer the pole (radians); the planet's radius (km).
uniform vec4 u_oval;
// Its floor, its lower edge, its tops (km), its heights' scale beside the Earth's.
uniform vec4 u_heights;
// Its strength, its breakup, the green's kilorayleighs at its brightest along a curtain's field, its seed.
uniform vec4 u_state;
// Its time and its flow (seconds; the flow faster in a breakup).
uniform vec2 u_time;
// Its parts' light per kilorayleigh (aurora.ts auroraLight, in billionths of the sky's unit: AURORA_STORE): its green and blue low down, its red, its pink lower border.
uniform vec3 u_main;
uniform vec3 u_top;
uniform vec3 u_low;
// The most steps along a line of sight (a loop of a length known only when drawing: a fixed one is unrolled into a compile of seconds, lib/glAurora.ts).
uniform int u_steps;
out vec4 o;

float hash(float n) { return fract(sin(n) * 43758.5453); }
float vnoise(float x) {
  float i = floor(x);
  float f = fract(x);
  float u = f * f * (3.0 - 2.0 * f);
  return mix(hash(i + u_state.w), hash(i + 1.0 + u_state.w), u);
}
float turb(float x) { return (vnoise(x) * 0.65 + vnoise(x * 2.3 + 7.7) * 0.35) * 2.0 - 1.0; }
// How far a ribbon strays from its ring along the oval (km), as the 2D's (lib/glAurora.ts path).
float path(float along, float k, float act, float t, float f, float dance) {
  float a1 = 300.0 + 250.0 * act;
  float a2 = 70.0 + 50.0 * act;
  float m = a1 * sin(along / 1100.0 + t * 0.003 + k * 2.4 + u_state.w) + a2 * sin(along / 360.0 - f * 0.004 + k * 4.1) + 10.0 * sin(along / 92.0 + f * 0.02 + k * 2.3);
  float rough = smoothstep(0.15, 0.75, vnoise(along / 850.0 + t * 0.004 + k * 19.0)) * (0.6 + 0.6 * dance);
  // (Each kink no taller than a fifth of its length: no marbled contour lines, the owner's no-go.)
  m += rough * ((70.0 + 70.0 * act) * turb(along / 650.0 + f * 0.004 + k * 9.0) + (30.0 + 25.0 * act) * turb(along / 280.0 + f * 0.008 + k * 6.0) + (4.0 + 4.0 * act) * turb(along / 80.0 - f * 0.03 + k * 3.0));
  return m;
}
// Where a way from o meets a ball about the middle: its two distances along it (none: x > y).
vec2 ball(vec3 o, vec3 d, float r) {
  float b = dot(o, d);
  float disc = b * b - (dot(o, o) - r * r);
  if (disc < 0.0) return vec2(1.0, -1.0);
  float q = sqrt(disc);
  return vec2(-b - q, -b + q);
}
// The oval's latitude at a way from the middle: its magnetic latitude, less on its day side (its night side's edges there nearer the pole); and round
// it from midnight (radians: 0 at midnight, ±pi at noon).
vec2 ovalAt(vec3 w, vec3 east) {
  float z = dot(w, u_pole);
  vec3 flat_ = w - u_pole * z;
  float round_ = atan(dot(flat_, east), dot(flat_, u_night));
  return vec2(asin(min(1.0, abs(z))) - (0.5 - 0.5 * cos(round_)) * u_oval.z, round_);
}
void main() {
  vec3 seen = normalize(u_way * vec3(v_at, 1.0));
  vec3 d = normalize(u_frame * vec3(seen.x, seen.y, -seen.z));
  float R = u_oval.w;
  float act = u_state.x;
  float dance = u_state.y;
  float k_ = u_heights.w;
  float top = u_heights.z;
  // The layer between its floor and over its tops, less what lies past the ground.
  vec2 outer = ball(u_eye, d, R + top + 80.0 * k_);
  if (outer.x > outer.y || outer.y <= 0.0) discard;
  vec2 inner = ball(u_eye, d, R + u_heights.x);
  vec2 ground = ball(u_eye, d, R);
  vec2 s1 = vec2(max(outer.x, 0.0), outer.y);
  vec2 s2 = vec2(1.0, -1.0);
  if (inner.x <= inner.y && inner.y > s1.x) {
    if (inner.x > s1.x) {
      s2 = ground.x <= ground.y && ground.x > 0.0 ? vec2(1.0, -1.0) : vec2(inner.y, s1.y);
      s1 = vec2(s1.x, inner.x);
    } else {
      // (The eye under its floor: from where the way leaves it; nothing if it meets the ground first.)
      s1 = ground.x <= ground.y && ground.y > 0.0 && ground.x < inner.y && ground.x > 0.0 ? vec2(1.0, -1.0) : vec2(inner.y, s1.y);
    }
  }
  // Where along them it comes near its ovals at all (a coarse look: so few of the ways that cross the layer pass by them).
  vec3 east = cross(u_pole, u_night);
  float reach = (700.0 + 300.0 * act) / R;
  float from = 1e9;
  float to = -1e9;
  for (int j = 0; j < 2; j++) {
    vec2 s = j == 0 ? s1 : s2;
    if (s.x >= s.y) continue;
    for (int i = 0; i <= 16; i++) {
      float t = mix(s.x, s.y, float(i) / 16.0);
      float lat = ovalAt(normalize(u_eye + d * t), east).x;
      if (lat > u_oval.x - reach && lat < u_oval.y + reach) {
        float half_ = (s.y - s.x) / 16.0;
        from = min(from, max(s.x, t - half_));
        to = max(to, min(s.y, t + half_));
      }
    }
  }
  if (to <= from) discard;
  float t = u_time.x;
  float f = u_time.y;
  float rayRun = f * (0.4 + 0.6 * act);
  float span = min(to - from, 5000.0);
  int steps = clamp(int(span / 10.0) + 16, 16, u_steps);
  float du = span / float(steps);
  float jitter = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
  // (Its green per km along a curtain at its brightest: kilorayleighs over its green's thickness, its rays' mean.)
  float greenThick = (45.0 + 65.0 * act) * k_;
  float redThick = (65.0 + 110.0 + 170.0 * act) * k_;
  float ringKm = R * cos(u_oval.x);
  vec3 light = vec3(0.0);
  for (int i = 0; i < steps; i++) {
    float u = from + (float(i) + jitter) * du;
    vec3 p = u_eye + d * u;
    float r = length(p);
    vec3 w = p / r;
    float h = r - R;
    vec2 ov = ovalAt(w, east);
    // (Brighter on its night side, little at noon, where its ring is cut: the discrete arcs are the night's.)
    float side = (0.15 + 0.85 * (0.5 + 0.5 * cos(ov.y))) * (1.0 - smoothstep(2.6, 3.1, abs(ov.y)));
    if (side <= 0.0) continue;
    float along = ov.y * ringKm;
    // From the oval's edge towards the pole (km), and the way across the oval there (for how thick a sheet a step sees).
    float rho = (ov.x - u_oval.x) * R;
    vec3 poleward = normalize(u_pole * sign(dot(w, u_pole)) - w * abs(dot(w, u_pole)) + 1e-6);
    float thick = 5.0 + 0.8 * du * abs(dot(d, poleward)) + 0.25 * du;
    vec3 here = vec3(0.0);
    for (int k = 0; k < ${RIBBONS.length}; k++) {
      float kf = float(k);
      float r0 = (k == 0 ? ${RIBBONS[0]}.0 : k == 1 ? ${RIBBONS[1]}.0 : ${RIBBONS[2]}.0) + 40.0 * sin(t * 0.0025 + kf * 2.0);
      float sweep = (300.0 + 250.0 * act) * sin(along / 1100.0 + t * 0.003 + kf * 2.4 + u_state.w);
      if (abs(rho - r0 - sweep) > 560.0) continue;
      float m = path(along, kf, act, t, f, dance);
      float slope = (path(along + 2.0, kf, act, t, f, dance) - m) / 2.0;
      float dist = (rho - r0 - m) / sqrt(1.0 + slope * slope);
      float sheet = exp(-(dist * dist) / (thick * thick));
      float glow = exp(-(dist * dist) / (120.0 * 120.0)) * 0.006;
      if (sheet + glow < 0.002) continue;
      float base = (100.0 + 9.0 * sin(along / 70.0 + f * 0.02 + kf * 3.0) + 7.0 * turb(along / 30.0 + f * 0.06 + kf * 5.0)) * k_;
      float above = h - base;
      float ray = along + above * (0.05 + 0.04 * dance) * turb(along / 400.0 + f * 0.015 + kf * 23.0);
      float feet = smoothstep(-4.0 * k_, 2.5 * k_, above);
      float ceiling = 1.0 - smoothstep(top - 80.0 * k_, top + 60.0 * k_, h);
      // (Each part per km of its own column: the green's over its thickness, the red's, the pink border's; how much of each the lines say: u_main, u_top, u_low.)
      float green = feet * exp(-max(0.0, above) / greenThick) / greenThick;
      float red = feet * smoothstep(130.0 * k_, 240.0 * k_, h) * exp(-max(0.0, h - 250.0 * k_) / ((110.0 + 170.0 * act) * k_)) * (0.25 + 0.75 * act) / (0.625 * redThick);
      float fringe = feet * exp(-max(0.0, above) / (7.0 * k_)) * smoothstep(0.3, 0.8, act) / (7.0 * k_);
      float rays = 0.3 + 0.7 * smoothstep(0.2, 0.9, vnoise(ray / 9.0 + rayRun * 0.3 + kf * 13.0) * 0.65 + vnoise(ray / 3.2 - rayRun * 0.7 + kf * 7.0) * 0.35);
      rays *= 1.0 + 1.4 * pow(vnoise(ray / 34.0 - rayRun * 0.06 + kf * 5.0), 3.0);
      float stretch = 0.3 + 1.0 * vnoise(along / 380.0 - f * 0.012 + kf * 11.0);
      float cell = along / 160.0 + kf * 31.0;
      float id0 = floor(cell);
      float blend = smoothstep(0.25, 0.75, fract(cell));
      float on0 = smoothstep(-0.7, 0.7, sin(6.2832 * t / (5.0 + 10.0 * hash(id0 * 1.7)) + 6.2832 * hash(id0 * 3.1)));
      float on1 = smoothstep(-0.7, 0.7, sin(6.2832 * t / (5.0 + 10.0 * hash((id0 + 1.0) * 1.7)) + 6.2832 * hash((id0 + 1.0) * 3.1)));
      stretch *= mix(1.0, 0.3 + 0.9 * mix(on0, on1, blend), smoothstep(0.35, 0.7, act) * (1.0 - dance) * 0.55);
      float weight = 1.0 / (1.0 + 0.6 * kf);
      vec3 emit = u_main * green + u_top * red + u_low * fringe;
      here += emit * ceiling * stretch * weight * (sheet * rays + glow);
    }
    light += here * side * du;
  }
  // (Its green along a curtain's field at its brightest is u_state.z kilorayleighs: its rays' mean, 0.65, and its stretches', 0.8, taken out.)
  light *= u_state.z / (0.65 * 0.8);
  if (max(light.r, max(light.g, light.b)) <= 0.0) discard;
  o = vec4(light, 1.0);
}`;

/** Its picture laid over what is drawn (the land seen from above its floor), through the eye's curve, as the sky's glare is (a screen: 1 - (1 - a)(1 - b)). */
const OVER_FS = `#version 300 es
precision highp float;
in vec2 v_at;
uniform sampler2D u_aurora;
// Its light to the eye's units: from its picture's (AURORA_STORE) to the sky's, times the eye's exposure.
uniform float u_toEye;
${TONE_GLSL}
out vec4 o;
void main() {
  vec3 a = textureLod(u_aurora, v_at * 0.5 + 0.5, 0.0).rgb * u_toEye;
  if (max(a.r, max(a.g, a.b)) <= 0.0) discard;
  o = vec4(asSeen(a), 1.0);
}`;

/** Where the eye is and how it looks, for the aurora's picture: as the sky has them (glSky360.ts draw, setGlobe). */
export type AuroraView = { way: readonly number[]; frame: readonly number[]; eye: V3; pole: V3; night: V3; radiusKm: number };

export class AuroraPass {
  private gl: WebGL2RenderingContext;
  private made: Made;
  private over: Made;
  private vao: WebGLVertexArrayObject;
  private fbo: WebGLFramebuffer;
  /** Its picture (half the window's size); none drawn this beat: `shown` false. */
  readonly tex: WebGLTexture;
  private size = [0, 0];
  shown = false;
  private start = performance.now();
  private flow = 0;
  private last = 0;
  readonly still: boolean;
  /** Whether the card draws in floats (else no aurora: a faint one is lost in eight bits). */
  readonly works: boolean;

  constructor(gl: WebGL2RenderingContext, program: (vs: string, fs: string) => Made, still: boolean) {
    this.gl = gl;
    this.still = still;
    this.works = !!gl.getExtension('EXT_color_buffer_float');
    this.made = program(VS, FS);
    this.over = program(VS, OVER_FS);
    this.tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0 + AURORA_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, this.works ? gl.RGBA16F : gl.RGBA8, 1, 1, 0, gl.RGBA, this.works ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    gl.activeTexture(gl.TEXTURE0);
    this.fbo = gl.createFramebuffer()!;
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  /**
   * Its picture for this beat (`w`, `h`: the window's), or none: `aurora` none (no field, no air), not worked out yet, or too faint for the eye as it is open
   * now (`seen`: its brightest in the eye's units, glTrial.ts; nothing the eye cannot see is drawn). Leaves no framebuffer bound.
   */
  draw(w: number, h: number, view: AuroraView | null, aurora: AuroraNow | null, seen: number) {
    const gl = this.gl;
    const { p, u } = this.made;
    this.shown = false;
    if (!aurora || !view || !p || !this.works || seen < 3e-4) return;
    const [sw, sh] = [Math.max(1, Math.round(w / 2)), Math.max(1, Math.round(h / 2))];
    if (sw !== this.size[0] || sh !== this.size[1]) {
      this.size = [sw, sh];
      gl.activeTexture(gl.TEXTURE0 + AURORA_UNIT);
      gl.bindTexture(gl.TEXTURE_2D, this.tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, sw, sh, 0, gl.RGBA, gl.HALF_FLOAT, null);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.tex, 0);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.viewport(0, 0, sw, sh);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(p);
    const t = this.still ? 0 : (performance.now() - this.start) / 1000;
    // (Its flow up to three times as fast in a breakup, summed: nothing jumps as one starts or ends.)
    this.flow += Math.max(0, Math.min(0.25, t - this.last)) * (1 + 2 * aurora.dance);
    this.last = t;
    const RAD = Math.PI / 180;
    gl.uniformMatrix3fv(u.u_way!, false, view.way);
    gl.uniformMatrix3fv(u.u_frame!, false, view.frame);
    gl.uniform3fv(u.u_eye!, view.eye);
    gl.uniform3fv(u.u_pole!, view.pole);
    gl.uniform3fv(u.u_night!, view.night);
    gl.uniform4f(u.u_oval!, aurora.equatorward * RAD, aurora.poleward * RAD, aurora.shift * RAD, view.radiusKm);
    const { floor, base, top, k } = aurora.heights;
    gl.uniform4f(u.u_heights!, floor, base, top, k);
    gl.uniform4f(u.u_state!, aurora.activity, aurora.dance, aurora.kr, (aurora.seed % 997) * 1.37);
    gl.uniform2f(u.u_time!, t, this.flow);
    for (const key of ['main', 'top', 'low'] as const) gl.uniform3fv(u[`u_${key}`]!, aurora.light[key].map((c) => c * AURORA_STORE));
    gl.uniform1i(u.u_steps!, 72);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    this.shown = true;
  }

  /**
   * Laid over the land when the eye is above the aurora's floor (all the land then lies under it: from orbit), screened through the eye's curve (`toEye`:
   * its picture's units to the eye's, `adapted`: the eye's adaptation and its cd/m² a unit, glSky360.ts): only where something nearer than the sky was
   * drawn (the sky added it itself, before its curve).
   */
  overLand(toEye: number, adapted: [number, number]) {
    const gl = this.gl;
    const { p, u } = this.over;
    if (!this.shown || !p) return;
    gl.useProgram(p);
    gl.activeTexture(gl.TEXTURE0 + AURORA_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.tex);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_aurora!, AURORA_UNIT);
    gl.uniform1f(u.u_toEye!, toEye);
    if (u.u_adapted) gl.uniform2f(u.u_adapted, adapted[0], adapted[1]);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(false);
    gl.depthFunc(gl.GREATER);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_COLOR);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    gl.disable(gl.BLEND);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(true);
  }
}
