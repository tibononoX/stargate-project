// The aurora on the graphics card (weather plan, phase 3: aurorae redone, then reworked after the owner's reference
// photographs; lib/aurora.ts has its colours, its strength and where its oval lies). Drawn as light in a volume: each
// line of sight is stepped through the aurora's layer (90 km up to its tops, over the curved planet) where it crosses
// the oval's band, gathering the light of up to three thin ribbons. Each ribbon winds round the magnetic pole in
// sweeping S-curves, smaller folds on them and turbulent kinks and curls on rough stretches, drifting and changing
// (its rays leaning and swaying as they rise, its lower edge rippling); its sheet's edges are soft, so where it folds and
// is seen edge-on the line of sight crosses more of it and it blazes, and face-on it is a veil. It moves as a real one
// does, slowly (the owner's note): quiet arcs nearly still, drifting over minutes; folds and brightness gliding along a
// curtain, its rays a little quicker; in a breakup (lib/aurora.ts auroraDance) all of it brighter and racing, then pulsing patches. Its light is brightest
// and greenest at its sharp lower edge, fading upward into red, with a violet fringe below in a storm; soft vertical
// streaks along it, brighter stretches drifting; a broad faint glow round it. Tone-mapped, so the brightest folds glow
// rather than clip. Far off it lies low along the horizon (the planet's curve hides its feet, then all but its tops);
// overhead its rays meet at the zenith. One fragment shader over the sky, at half resolution, on the game clock's beat.
import { parseColor } from './glPath.ts';
import { auroraCurtains, type AuroraOval } from './aurora.ts';
import { ACROSS, UP } from './skyProjection.ts';

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
out vec2 v_pos;
void main() {
  v_pos = u_box.xy + a_unit * u_box.zw;
  gl_Position = vec4(a_unit.x * 2.0 - 1.0, 1.0 - a_unit.y * 2.0, 0.0, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform vec4 u_view;
uniform float u_time;
// Its flow (seconds, running faster in a breakup: lib/aurora.ts auroraDance) and how hard it dances now.
uniform float u_flow;
uniform float u_dance;
// The oval: its nearest curtain's distance in front (km), the band's width (km), the ring's radius (km), the tops' height.
uniform vec4 u_oval;
// Its activity (0-1) and opacity.
uniform vec2 u_state;
uniform vec3 u_low;
uniform vec3 u_main;
uniform vec3 u_top;
uniform float u_seed;
uniform float u_planet;
// The ribbons' distances in front of the gate (km; lib/aurora.ts auroraCurtains), how many (at most three are drawn).
uniform float u_curtains[5];
uniform int u_count;
// The most steps along a line of sight. (Loops of a length known only when drawing: a fixed one is unrolled by some
// shader compilers, Windows' among them, into hundreds of copies of its body, a compile of seconds that froze the
// page while the aurora came up.)
uniform int u_steps;
out vec4 o;

float hash(float n) { return fract(sin(n) * 43758.5453); }
float vnoise(float x) {
  float i = floor(x);
  float f = fract(x);
  float u = f * f * (3.0 - 2.0 * f);
  return mix(hash(i + u_seed), hash(i + 1.0 + u_seed), u);
}

// Where the horizontal line from the gate (unit d) is at distance r from c: the two distances along it (or none).
vec2 ring(vec2 d, vec2 c, float r) {
  float b = dot(d, c);
  float disc = b * b - (dot(c, c) - r * r);
  if (disc < 0.0) return vec2(1e9, -1e9);
  float q = sqrt(disc);
  return vec2(b - q, b + q);
}

// A smooth noise between -1 and 1, two octaves.
float turb(float x) {
  return (vnoise(x) * 0.65 + vnoise(x * 2.3 + 7.7) * 0.35) * 2.0 - 1.0;
}

// How far a ribbon's path strays from its ring at a distance along it (km).
float path(float along, float k, float act, float t, float f) {
  // Big sweeps (the ribbon swinging towards the gate and away: across the sky in perspective), folds on them.
  float a1 = 300.0 + 250.0 * act;
  float a2 = 70.0 + 50.0 * act;
  // The sweeps change over minutes; the folds on them travel along it (a few km/s, faster in a breakup).
  float m = a1 * sin(along / 1100.0 + t * 0.003 + k * 2.4 + u_seed) + a2 * sin(along / 360.0 - f * 0.004 + k * 4.1) + 10.0 * sin(along / 92.0 + f * 0.02 + k * 2.3);
  // Turbulence: kinks and curls, strong on some stretches of it and calm on others, the rough parts drifting along.
  float rough = smoothstep(0.15, 0.75, vnoise(along / 850.0 + t * 0.004 + k * 19.0)) * (0.6 + 0.6 * u_dance);
  // (Each kink no taller than about a fifth of its length: a line of sight must not cross the same ribbon over and
  // over, whose lower edges then stack into marbled contour lines; the owner's no-go, 2026-12-05.)
  m += rough * ((70.0 + 70.0 * act) * turb(along / 650.0 + f * 0.004 + k * 9.0) + (30.0 + 25.0 * act) * turb(along / 280.0 + f * 0.008 + k * 6.0) + (4.0 + 4.0 * act) * turb(along / 80.0 - f * 0.03 + k * 3.0));
  return m;
}

// The path's offset and its slope (km per km along it), the slope by a short step along.
vec2 meander(float along, float k, float act, float t, float f) {
  float m = path(along, k, act, t, f);
  return vec2(m, (path(along + 2.0, k, act, t, f) - m) / 2.0);
}

void main() {
  float vw = u_view.x;
  float horizon = u_view.y;
  float X = (v_pos.x - vw * 0.5) / (vw * u_view.z);
  float Y = (horizon - v_pos.y) / (horizon * u_view.w);
  float r2 = X * X + Y * Y;
  vec3 dir = vec3(2.0 * X, 2.0 * Y, 1.0 - r2) / (1.0 + r2);
  if (dir.y <= -0.01) discard;
  float horiz = max(length(dir.xz), 1e-4);
  vec2 d = dir.xz / horiz;
  float slopeUp = dir.y / horiz;
  float act = u_state.x;
  float near = u_oval.x;
  float radius = u_oval.z;
  float top = u_oval.w;
  vec2 c = vec2(0.0, near + radius);
  float t = u_time;
  float f = u_flow;
  // Rays run along a curtain faster the more active it is.
  float rayRun = f * (0.4 + 0.6 * act);
  int count = min(u_count, 3);
  // The band the ribbons wander in: from the nearest ring's outside to the farthest's inside, with their meanders.
  float reach = 700.0 + 300.0 * act;
  float rOut = radius + reach;
  float rIn = radius - (u_curtains[count - 1] - near) - reach;
  vec2 outer = ring(d, c, rOut);
  if (outer.y < 0.0) discard;
  vec2 inner = ring(d, c, max(10.0, rIn));
  float u0 = max(0.0, outer.x);
  float u1 = inner.x > u0 && inner.x < outer.y ? inner.x : outer.y;
  // The layer's heights along the line of sight (its slope, and the planet curving away under it).
  float a = 1.0 / (2.0 * u_planet);
  float hLow = 88.0;
  float hHigh = top + 80.0;
  float uLow = (-slopeUp + sqrt(slopeUp * slopeUp + 4.0 * a * hLow)) / (2.0 * a);
  float uHigh = (-slopeUp + sqrt(slopeUp * slopeUp + 4.0 * a * hHigh)) / (2.0 * a);
  u0 = max(u0, uLow);
  u1 = min(min(u1, uHigh), u0 + 4500.0);
  if (u1 <= u0) discard;
  // Stepped through it, each pixel starting at its own fraction of a step (no banding): a step per 10 km of its path
  // through the layer, at most u_steps (as fine as the fixed 72 were: fewer showed as grain where the path is short,
  // overhead).
  float span = u1 - u0;
  int steps = clamp(int(span / 10.0) + 16, 16, u_steps);
  float du = span / float(steps);
  float jitter = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
  float slantPerU = 1.0 / horiz;
  vec3 light = vec3(0.0);
  for (int i = 0; i < steps; i++) {
    float u = u0 + (float(i) + jitter) * du;
    float h = slopeUp * u + a * u * u;
    vec2 p = d * u;
    vec2 rel = p - c;
    float rho = length(rel);
    float along = atan(rel.x, -rel.y) * radius;
    // The sheet's soft half-thickness: a few km, more where a step is long (so no ribbon falls between two steps).
    float thick = 5.0 + 0.8 * du * abs(dot(d, rel / rho)) + 0.25 * du;
    vec3 here = vec3(0.0);
    for (int k = 0; k < count; k++) {
      float kf = float(k);
      // Each curtain drifting slowly towards the equator and back over tens of minutes.
      float r0 = radius - (u_curtains[k] - near) + 40.0 * sin(t * 0.0025 + kf * 2.0);
      // Its big sweep alone first: a step farther from it than its folds, kinks and glow can reach (560 km) costs
      // nothing more (most steps of most lines of sight are far from every ribbon).
      float sweep = (300.0 + 250.0 * act) * sin(along / 1100.0 + t * 0.003 + kf * 2.4 + u_seed);
      if (abs(rho - r0 - sweep) > 560.0) continue;
      vec2 m = meander(along, kf, act, t, f);
      float dist = (rho - r0 - m.x) / sqrt(1.0 + m.y * m.y);
      float sheet = exp(-(dist * dist) / (thick * thick));
      float glow = exp(-(dist * dist) / (120.0 * 120.0)) * 0.006;
      if (sheet + glow < 0.002) continue;
      // Its lower edge, about 100 km up and waving; green over the first tens of km, red above, violet below.
      // Its lower edge rippling (and waving more slowly).
      float base = 100.0 + 9.0 * sin(along / 70.0 + f * 0.02 + kf * 3.0) + 7.0 * turb(along / 30.0 + f * 0.06 + kf * 5.0);
      float above = h - base;
      // Its rays lean a little and sway: the place along it they are drawn from shifts slightly as they rise. (Rays follow
      // the magnetic field: nearly straight. Leaning them more bent their pattern into marbled waves: a no-go.)
      float ray = along + above * (0.05 + 0.04 * u_dance) * turb(along / 400.0 + f * 0.015 + kf * 23.0);
      float feet = smoothstep(-4.0, 2.5, above);
      float ceiling = 1.0 - smoothstep(top - 80.0, top + 60.0, h);
      float green = feet * exp(-max(0.0, above) / (45.0 + 65.0 * act));
      float red = feet * smoothstep(130.0, 240.0, h) * exp(-max(0.0, h - 250.0) / (110.0 + 170.0 * act)) * (0.25 + 0.75 * act) * 0.45;
      float fringe = feet * exp(-max(0.0, above) / 7.0) * smoothstep(0.3, 0.8, act) * 0.9;
      // Soft streaks along it (its rays), brighter bundles, stretches brighter and dimmer drifting along.
      float rays = 0.3 + 0.7 * smoothstep(0.2, 0.9, vnoise(ray / 9.0 + rayRun * 0.3 + kf * 13.0) * 0.65 + vnoise(ray / 3.2 - rayRun * 0.7 + kf * 7.0) * 0.35);
      rays *= 1.0 + 1.4 * pow(vnoise(ray / 34.0 - rayRun * 0.06 + kf * 5.0), 3.0);
      // Brightness surging along it (tens of km/s).
      float stretch = 0.3 + 1.0 * vnoise(along / 380.0 - f * 0.012 + kf * 11.0);
      // After a breakup, patches pulsing on and off every 5 to 15 seconds.
      // Each patch blends into the next over half its width: a hard boundary between two patches in different
      // phases drew a straight seam down the sky (one falls where the ribbon crosses the screen's middle).
      float cell = along / 160.0 + kf * 31.0;
      float id0 = floor(cell);
      float blend = smoothstep(0.25, 0.75, fract(cell));
      float on0 = smoothstep(-0.7, 0.7, sin(6.2832 * t / (5.0 + 10.0 * hash(id0 * 1.7)) + 6.2832 * hash(id0 * 3.1)));
      float on1 = smoothstep(-0.7, 0.7, sin(6.2832 * t / (5.0 + 10.0 * hash((id0 + 1.0) * 1.7)) + 6.2832 * hash((id0 + 1.0) * 3.1)));
      float on = mix(on0, on1, blend);
      stretch *= mix(1.0, 0.3 + 0.9 * on, smoothstep(0.35, 0.7, act) * (1.0 - u_dance) * 0.55);
      float weight = 1.0 / (1.0 + 0.6 * kf);
      vec3 emit = u_main * green + u_top * red + u_low * fringe;
      here += emit * ceiling * stretch * weight * (sheet * rays + glow);
    }
    // Light from far along the line of sight is dimmed by the low air it crosses.
    light += here * du * slantPerU * exp(-u / 2200.0);
  }
  // Exposed (brighter in a storm), tone-mapped: the brightest folds glow instead of clipping.
  // A breakup brightens it within seconds.
  vec3 col = light * 0.045 * (0.8 + 1.4 * act) * (1.0 + 1.2 * u_dance) * u_state.y;
  col = vec3(1.0) - exp(-col);
  float alpha = max(col.r, max(col.g, col.b));
  if (alpha < 0.003) discard;
  o = vec4(col, alpha);
}`;

/** The aurora on its canvas over the sky: `place` when the scene's size changes, `draw` on each beat. */
export class AuroraRenderer {
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private program: WebGLProgram;
  private u: Record<string, WebGLUniformLocation | null> = {};
  private vao: WebGLVertexArrayObject;
  private box = { w: 1, h: 1, vw: 1, horizon: 1 };
  private start = performance.now();
  private flow = 0;
  private last = 0;
  /** Its shader compiled and linked (in the background where the browser can: KHR_parallel_shader_compile). */
  private ready = false;
  private parallel: { COMPLETION_STATUS_KHR: number } | null;
  /** Its shader would not compile: the scene falls back to the browser's drawing. */
  failed = false;
  private drawn = -Infinity;
  private blank = true;
  still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  static create(canvas: HTMLCanvasElement): AuroraRenderer | null {
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false });
    if (!gl || gl.isContextLost()) return null;
    try {
      return new AuroraRenderer(canvas, gl);
    } catch {
      return null;
    }
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    // Compiled without waiting: asking whether it compiled at once would hold the page until it has (seconds on some
    // machines); with KHR_parallel_shader_compile the browser compiles it aside, and it is drawn once it is ready.
    this.parallel = gl.getExtension('KHR_parallel_shader_compile') as { COMPLETION_STATUS_KHR: number } | null;
    const program = gl.createProgram()!;
    for (const [type, src] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, src);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    this.program = program;
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    const buffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  /** The sky's box: the scene `width` wide, down to the horizon; the view `vw` wide (the projection's). */
  place(width: number, horizon: number, vw: number, dpr: number) {
    this.box = { w: width, h: Math.ceil(horizon) + 2, vw, horizon };
    const scale = Math.max(0.5, dpr * 0.5);
    this.canvas.width = Math.max(1, Math.round(width * scale));
    this.canvas.height = Math.max(1, Math.round(this.box.h * scale));
    Object.assign(this.canvas.style, { left: '0px', top: '0px', width: `${width}px`, height: `${this.box.h}px` });
  }

  /** Whether its shader is ready to draw with (its uniforms then looked up); `failed` if it never will be. */
  private check(): boolean {
    if (this.ready) return true;
    if (this.failed) return false;
    const gl = this.gl;
    if (this.parallel && !gl.getProgramParameter(this.program, this.parallel.COMPLETION_STATUS_KHR)) return false;
    if (!gl.getProgramParameter(this.program, gl.LINK_STATUS)) {
      this.failed = true;
      return false;
    }
    const count = gl.getProgramParameter(this.program, gl.ACTIVE_UNIFORMS) as number;
    for (let i = 0; i < count; i++) {
      const name = gl.getActiveUniform(this.program, i)!.name;
      this.u[name] = gl.getUniformLocation(this.program, name);
    }
    this.ready = true;
    return true;
  }

  /**
   * Draws it at `now` (ms): its colours, its oval (lib/aurora.ts auroraOval), its activity and opacity. Hidden
   * (opacity 0), cleared once and then nothing; shown, redrawn as often as it visibly moves: twenty times a second,
   * thirty in a breakup (it drifts over minutes), never above the frame rate limit (the beat calls it).
   */
  draw(now: number, colors: { low: string; main: string; top: string }, oval: AuroraOval, activity: number, opacity: number, seed: number, dance = 0) {
    const gl = this.gl;
    if (gl.isContextLost()) return;
    const hidden = opacity <= 0.01 || !this.check();
    if (hidden) {
      if (!this.blank) {
        gl.viewport(0, 0, this.canvas.width, this.canvas.height);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        this.blank = true;
      }
      return;
    }
    if (now - this.drawn < (dance > 0.2 ? 33 : 50)) return;
    this.drawn = now;
    this.blank = false;
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(this.program);
    gl.uniform1i(this.u.u_steps!, 72);
    gl.uniform4f(this.u.u_box!, 0, 0, this.box.w, this.box.h);
    gl.uniform4f(this.u.u_view!, this.box.vw, this.box.horizon, ACROSS, UP);
    const t = this.still ? 0 : (now - this.start) / 1000;
    // The flow runs up to three times as fast in a breakup, accumulated (so nothing jumps when it starts or ends).
    this.flow += Math.max(0, Math.min(0.25, t - this.last)) * (1 + 2 * dance);
    this.last = t;
    gl.uniform1f(this.u.u_time!, t);
    gl.uniform1f(this.u.u_flow!, this.flow);
    gl.uniform1f(this.u.u_dance!, dance);
    gl.uniform4f(this.u.u_oval!, oval.near, oval.width, oval.radius, oval.top);
    gl.uniform2f(this.u.u_state!, activity, opacity);
    for (const key of ['low', 'main', 'top'] as const) gl.uniform3fv(this.u[`u_${key}`]!, parseColor(colors[key]).slice(0, 3));
    gl.uniform1f(this.u.u_seed!, (seed % 997) * 1.37);
    gl.uniform1f(this.u.u_planet!, oval.planet);
    const curtains = auroraCurtains(oval);
    gl.uniform1fv(this.u['u_curtains[0]'] ?? this.u.u_curtains!, [...curtains, 0, 0, 0, 0, 0].slice(0, 5));
    gl.uniform1i(this.u.u_count!, curtains.length);
    gl.disable(gl.BLEND);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
  }

  dispose() {
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
