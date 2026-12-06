// The gas giant's light on the graphics card: what features/GasGiant.tsx draws with SVG (`part="light"`) and the
// glow of its air, worked out per pixel in one draw on a canvas boxed to it, which PlanetScene screen-blends
// over the sky as it did the SVG. Its rings behind it, the black disc hiding them, its bands and storm under its
// limb darkening and its soft terminator, its rings in front, the glow of its own air (lib/limbAir.ts), the air it
// shines through, the moons in front of it. The soft terminator (the SVG's lit shape blurred by a Gaussian of 0.07 of the
// radius) is drawn once per change of phase into a small texture and blurred there: its blur is a fixed share of
// the radius, so 149 texels across hold it at any size. Firefox rasterised the SVG's blurred mask again on the
// processor at every sky tick (up to 20 a second on a short day; 90 % of a processor on the Floorp bench of
// 2026-12-05): here a tick is one draw, made on the game clock's beat. Pure helpers are tested; the shader mirrors them.
import { GIANT_COLORS, RING_COLORS, type GasGiant } from '@stargate/shared';
import { HYDROGEN } from './aurora.ts';
import { parseColor } from './glPath.ts';
import { extinctionOf, GLOW_IN, GLOW_OUT, type LimbGlow } from './limbAir.ts';
import type { Disc } from './occlusion.ts';
import { canvasOf, releaseSurface, surfaceFor, type Surface } from './glSurface.ts';

/** A colour made brighter or darker (`k` times), as GasGiant.tsx's rings: each channel rounded, at most 255. */
export function shade(hex: string, k: number): string {
  const n = parseInt(hex.slice(1), 16);
  const c = (v: number) => Math.round(Math.min(255, v * k));
  return `rgb(${c((n >> 16) & 255)}, ${c((n >> 8) & 255)}, ${c(n & 255)})`;
}

/**
 * Whether a point of the giant's disc (units of its radius, the sun's direction turned to +x) is in its lit shape
 * as GasGiant.tsx's litShape draws it: the half disc facing the sun, and the half ellipse of half-width |1 - 2 lit|
 * added (more than half lit) or taken away (less).
 */
export function inLitShape(x: number, y: number, lit: number): boolean {
  const rx = Math.max(1e-4, Math.abs(1 - 2 * lit));
  const disc = x * x + y * y <= 1;
  const ellipse = (x * x) / (rx * rx) + y * y <= 1;
  return lit > 0.5 ? (x >= 0 ? disc : ellipse) : x >= 0 && disc && !ellipse;
}

/** The rings' opacity, as GasGiant.tsx: dimmer when the giant is little lit (they are lit by the same sun). */
export const ringOpacity = (opacity: number, lit: number) => opacity * (0.45 + 0.55 * Math.min(1, lit * 2 + 0.3));

/** How much of the giant's light the air lets through at height `y` (px): the SVG mask's gradient, padded. */
export function airAt(stops: { y: number; a: number }[], y: number): number {
  const first = stops[0];
  const last = stops[stops.length - 1];
  if (!first || !last) return 1;
  if (y <= first.y) return first.a;
  if (y >= last.y) return last.a;
  for (let i = 1; i < stops.length; i++) {
    const a = stops[i - 1]!;
    const b = stops[i]!;
    if (y <= b.y) return b.y > a.y ? a.a + ((b.a - a.a) * (y - a.y)) / (b.y - a.y) : b.a;
  }
  return last.a;
}

/** What the light side of the giant is drawn from, now. */
export type GiantLight = {
  giant: GasGiant;
  /** Its centre and radius, px in the scene. */
  x: number;
  y: number;
  r: number;
  /** Its lit fraction and the sun's direction on the screen (radians). */
  lit: number;
  toward: number;
  /** How much of its lit side shows through the sky. */
  opacity: number;
  /** The air's mask (GasGiant's `giantMask`), or none. */
  air: { y: number; a: number }[] | null;
  /** The nearer bodies' discs that touch it (lib/occlusion.ts). */
  holes: Disc[];
  /** Its own air's glow round its limb (lib/limbAir.ts), or none. */
  glow: LimbGlow | null;
  /** Its own aurorae, ovals round its poles in hydrogen's pink, seen on its night side (0 to 1; none by day). */
  aurora?: number;
  /** Its lit disc's edge seen through its air (lib/limbAir.ts limbVeil: colour, how much of the edge's shading is that lit haze); none: darkened. */
  veil?: [number, number, number, number] | null;
};

/** From how bright its air's glow blooms (lib/glBloom.ts): a halo round the brightest of it, by the sun behind it. */
const RIM_BLOOM_FROM = 0.15;
/** How many points of its air's glow each pixel averages: its rim can be thinner than one. */
const RIM_SAMPLES = 6;

/** At most this many bands, ringlets and moons in front: more are not drawn (a giant rolls 11, 8 and 3 at most). */
export const MAX_BANDS = 16;
export const MAX_RINGLETS = 16;
export const MAX_HOLES = 4;
/** The mask's texture: [-1.3, 1.3] of the radius (the SVG mask's region) in 149 texels, the blur 4 of them. */
export const MASK_SIZE = 149;
const MASK_SIGMA = (0.07 * MASK_SIZE) / 2.6;

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
out vec2 v_pos;
void main() {
  v_pos = u_box.xy + a_unit * u_box.zw;
  gl_Position = vec4(a_unit.x * 2.0 - 1.0, 1.0 - a_unit.y * 2.0, 0.0, 1.0);
}`;

// The lit shape (inLitShape) into the mask's texture, 4 x 4 samples a texel.
const FS_SHAPE = `#version 300 es
precision highp float;
uniform float u_lit;
uniform float u_sun;
out vec4 o;
float inside(vec2 p) {
  float c = cos(u_sun);
  float s = sin(u_sun);
  vec2 q = vec2(c * p.x + s * p.y, -s * p.x + c * p.y);
  float rx = max(1e-4, abs(1.0 - 2.0 * u_lit));
  bool disc = dot(q, q) <= 1.0;
  bool ellipse = q.x * q.x / (rx * rx) + q.y * q.y <= 1.0;
  if (u_lit > 0.5) return (q.x >= 0.0 ? disc : ellipse) ? 1.0 : 0.0;
  return (q.x >= 0.0 && disc && !ellipse) ? 1.0 : 0.0;
}
void main() {
  float sum = 0.0;
  for (int i = 0; i < 4; i++)
    for (int j = 0; j < 4; j++) {
      vec2 t = (floor(gl_FragCoord.xy) + (vec2(float(i), float(j)) + 0.5) / 4.0) / ${MASK_SIZE.toFixed(1)};
      sum += inside(t * 2.6 - 1.3);
    }
  o = vec4(sum / 16.0);
}`;

// One pass of the Gaussian blur (three deviations each way), along u_step.
const FS_BLUR = `#version 300 es
precision highp float;
uniform sampler2D u_src;
uniform vec2 u_step;
out vec4 o;
void main() {
  vec2 uv = gl_FragCoord.xy / ${MASK_SIZE.toFixed(1)};
  float sum = 0.0;
  float total = 0.0;
  for (int i = -12; i <= 12; i++) {
    float w = exp(-float(i * i) / ${(2 * MASK_SIGMA * MASK_SIGMA).toFixed(4)});
    sum += texture(u_src, uv + u_step * float(i)).r * w;
    total += w;
  }
  o = vec4(sum / total);
}`;

const FS = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform sampler2D u_mask;
uniform vec4 u_giant;     // centre x, y, radius (px), tilt (radians)
uniform vec3 u_body;      // opacity, the rings' opacity, has a storm
uniform vec2 u_body2;     // the sun's direction on the screen (radians)
uniform int u_bands;
uniform float u_bandFrom[${MAX_BANDS}];
uniform vec3 u_bandColor[${MAX_BANDS}];
uniform vec4 u_spot;      // x, y, half-width, half-height (in its turned frame)
uniform vec3 u_spotColor;
uniform vec4 u_rings;     // inner, outer, open, has rings
uniform int u_ringlets;
uniform vec4 u_ringlet[${MAX_RINGLETS}];      // middle radius, half-width, opacity
uniform vec3 u_ringletColor[${MAX_RINGLETS}];
uniform vec4 u_sheen;     // colour, has a sheen
uniform vec4 u_sheenLine; // its gradient from (x, y) to (z, w), in the rings' circle space
uniform float u_air[9];   // the air's nine stops (opacities), from its top to its bottom
uniform vec3 u_airY;      // top, bottom, has air
uniform int u_holes;
uniform vec3 u_hole[${MAX_HOLES}];
uniform vec4 u_glow;      // has a glow, its scale height (radii), the tangent column, the Chapman factor
uniform vec4 u_lampSun;   // what its light is made of (limbAir.ts rimLight): its sun's colour, how bright
uniform vec4 u_lampAir;   // its gas's share of its scattering, its haze's g, its depth, 0
uniform vec3 u_lampHaze;  // its haze's colour
uniform vec3 u_lampBeta;  // its extinction of red, green and blue
uniform vec3 u_lampAbsorb; // its gas's swallowing of them, a scale height up
uniform vec4 u_shade;     // where its air is in its shadow (limbAir.ts LimbShadow): sinA, cosA, radius, spread
uniform float u_rimOnly;  // 1: only its air's glow, as a light for the bloom (lib/glBloom.ts), brighter than white
uniform vec4 u_veil;      // the lit edge's haze: colour, how much of its shading it is
uniform vec4 u_layer;     // a floating haze layer: strength, height, thickness (scale heights); none: 0
uniform vec3 u_layerTint; // its colour times the glow's
uniform vec4 u_polar;     // its aurorae: their colour times how strong they are, how much its axis leans towards us (a sine)
out vec4 o;

vec4 over(vec4 top, vec4 under) { return top + under * (1.0 - top.a); }
// How much of a pixel is inside, for d px inside an edge (negative outside), d's change across a pixel fw.
float cover(float d, float fw) { return clamp(0.5 + d / max(fw, 1e-6), 0.0, 1.0); }

float airAt(float y) {
  if (u_airY.z < 0.5) return 1.0;
  float t = clamp((y - u_airY.x) / max(u_airY.y - u_airY.x, 1e-3), 0.0, 1.0) * 8.0;
  int i = int(min(floor(t), 7.0));
  return mix(u_air[i], u_air[i + 1], t - float(i));
}

// The rings: every ringlet in its colour, then the metallic sheen over them, as the SVG draws them. (Derivatives
// are taken by the caller, outside any branch that differs from pixel to pixel, where GLSL leaves them undefined.)
vec4 rings(vec2 w, float rho, float fw) {
  vec4 acc = vec4(0.0);
  for (int i = 0; i < ${MAX_RINGLETS}; i++) {
    if (i >= u_ringlets) break;
    float a = u_ringlet[i].z * cover(u_ringlet[i].y - abs(rho - u_ringlet[i].x), fw);
    acc = over(vec4(u_ringletColor[i] * a, a), acc);
  }
  if (u_sheen.a > 0.5) {
    vec2 d = u_sheenLine.zw - u_sheenLine.xy;
    float t = dot(w - u_sheenLine.xy, d) / dot(d, d);
    float g = t <= 0.45 ? 0.0 : t >= 1.0 ? 0.85 : (t - 0.45) / 0.55 * 0.85;
    for (int i = 0; i < ${MAX_RINGLETS}; i++) {
      if (i >= u_ringlets) break;
      float a = u_ringlet[i].z * 0.9 * g * cover(u_ringlet[i].y - abs(rho - u_ringlet[i].x), fw);
      acc = over(vec4(u_sheen.rgb * a, a), acc);
    }
  }
  return acc;
}

// How much of the glow shows at rho radii (limbAir.ts glowProfile, the same numbers).
float glowProfile(float rho) {
  float h = u_glow.y;
  float z = rho - 1.0;
  if (z >= 0.0) {
    if (z >= ${GLOW_OUT.toFixed(1)} * h) return 0.0;
    float fade = 1.0 - smoothstep(${(GLOW_OUT - 2).toFixed(1)} * h, ${GLOW_OUT.toFixed(1)} * h, z);
    return (1.0 - exp(-u_glow.z * exp(-z / h))) * fade;
  }
  if (z <= -${GLOW_IN.toFixed(1)} * h) return 0.0;
  float mu = sqrt(max(0.0, 1.0 - rho * rho));
  return (1.0 - exp(-u_glow.z * min(1.0, 1.0 / max(2.0 * u_glow.w * mu, 1e-4)))) * exp(z / (2.0 * h));
}

// The complementary error function (limbAir.ts erfc, the same numbers).
float erfc(float x) {
  float z = abs(x);
  float t = 1.0 / (1.0 + 0.3275911 * z);
  float y = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429)))) * exp(-z * z);
  return x >= 0.0 ? y : 2.0 - y;
}

// The sun's height over the air the eye meets rho radii out, c along the limb, and its light's turn to come to us
// (limbAir.ts sunOver, the same numbers).
vec2 sunOver(float c, float rho) {
  float r = clamp(rho, 0.0, 1.0);
  float beta = u_shade.z * r;
  float sinI = u_shade.z < 1e-4 ? r : min(1.0, sin(beta) / sin(u_shade.z));
  float psi = asin(sinI) - beta;
  return vec2(sin(psi) * c * u_shade.x + cos(psi) * u_shade.y, sin(beta) * c * u_shade.x - cos(beta) * u_shade.y);
}

// The light the air k scale heights over the limb sends us, e its sun's height and its light's turn there (sunOver),
// as much of it as is sunlit: the air a line of sight grazing it crosses past where the sun shows over the giant
// (limbAir.ts rimLight times shadowShare, the same numbers).
vec3 rimLight(vec2 e, float k) {
  float w = max(0.05, 1.0 + e.y);
  bool low = e.x < 0.0;
  float lo = low ? max(1e-4, -e.x / (w * u_shade.w)) : 0.0;
  float share = low ? 0.5 * erfc(lo - k / (2.0 * lo * w)) : 1.0;
  if (share <= 0.0) return vec3(0.0);
  float pr = 0.75 * (1.0 + e.y * e.y);
  float g = u_lampAir.y;
  float ph = (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * e.y, 1.5);
  float mass = low ? u_glow.w * (2.0 - exp(-lo * lo)) : min(u_glow.w, 1.0 / max(e.x, 1.0 / u_glow.w));
  float depthToSun = u_lampAir.z * exp(-k) * mass;
  float gasPath = exp(1.0 - k) * (0.36787944 * mass + u_glow.w);
  vec3 light = u_lampSun.rgb * exp(-depthToSun * u_lampBeta - u_lampAbsorb * gasPath);
  return light * (u_lampAir.x * pr * vec3(0.3, 0.55, 1.0) + (1.0 - u_lampAir.x) * ph * u_lampHaze) * (u_lampSun.a * share);
}

void main() {
  vec2 u = (v_pos - u_giant.xy) / u_giant.z;
  float len = length(u);
  float disc = cover((1.0 - len) * u_giant.z, fwidth(len) * u_giant.z);
  float ct = cos(u_giant.w);
  float st = sin(u_giant.w);
  // Into the bands' and rings' frame, turned by the tilt.
  vec2 f = vec2(ct * u.x + st * u.y, -st * u.x + ct * u.y);
  vec4 g = vec4(0.0);
  vec2 w = vec2(f.x, f.y / max(u_rings.z, 1e-3));
  float rho = length(w);
  float fwRho = fwidth(rho);
  float fwy = fwidth(f.y);
  vec2 e = (f - u_spot.xy) / max(u_spot.zw, vec2(1e-3));
  float spot = dot(e, e) - 1.0;
  float fwSpot = fwidth(spot);
  // The rings' far half, behind the body; their near half goes over it and its air's glow, below.
  if (u_rings.w > 0.5 && f.y < 0.0) g = rings(w, rho, fwRho) * u_body.y;
  // The black disc: it adds no light, it only hides the rings behind the body.
  g = over(vec4(0.0, 0.0, 0.0, disc), g);
  if (disc > 0.0) {
    // The bands, each over the one above it, a hundredth of the radius under the next.
    vec4 body = vec4(0.0);
    for (int i = 0; i < ${MAX_BANDS}; i++) {
      if (i >= u_bands) break;
      float to = (i + 1 < u_bands ? u_bandFrom[i + 1] : 1.2) + 0.01;
      float a = cover(f.y - u_bandFrom[i], fwy) * cover(to - f.y, fwy);
      body = over(vec4(u_bandColor[i] * a, a), body);
    }
    if (u_body.z > 0.5) {
      float a = 0.85 * cover(-spot, fwSpot);
      body = over(vec4(u_spotColor * a, a), body);
    }
    // The limb, darker: through more of its air, veiled in its haze's lit colour as much as its air is hazy.
    float limb = 0.45 * clamp((len - 0.55) / 0.45, 0.0, 1.0) * disc;
    body = over(vec4(u_veil.rgb * u_veil.a * limb, limb), body);
    float lit = texture(u_mask, (u + 1.3) / 2.6).r;
    g = over(body * (lit * u_body.x * disc), g);
    // Its aurorae: an oval round each pole, some 15 degrees out, a fainter glow within, lost in its daylight.
    if (u_polar.r > 0.0) {
      float s = abs(-f.y * sqrt(1.0 - u_polar.w * u_polar.w) + sqrt(max(0.0, 1.0 - len * len)) * u_polar.w);
      float oval = exp(-pow((s - 0.962) / 0.011, 2.0)) + 0.16 * smoothstep(0.955, 0.985, s);
      g.rgb += u_polar.rgb * oval * disc * (1.0 - 0.9 * lit);
    }
  }
  // Its own air's glow round the limb, over the disc's edge and above it (limbAir.ts), and a haze layer floating
  // above it (limbAir.ts layerProfile).
  vec3 shine = vec3(0.0);
  float fwLen = max(fwidth(len), 1e-6);
  if (u_glow.x > 0.5 && len + 0.5 * fwLen > 1.0 - ${GLOW_IN.toFixed(1)} * u_glow.y && len - 0.5 * fwLen < 1.0 + ${GLOW_OUT.toFixed(1)} * u_glow.y) {
    vec2 n = len > 1e-4 ? u / len : vec2(0.0);
    float along = dot(n, vec2(cos(u_body2.x), sin(u_body2.x)));
    // Averaged over the pixel: its rim can be thinner than one.
    for (int i = 0; i < ${RIM_SAMPLES}; i++) {
      float rho = len + fwLen * ((float(i) + 0.5) / ${RIM_SAMPLES.toFixed(1)} - 0.5);
      float z = (rho - 1.0) / u_glow.y;
      float p = glowProfile(rho);
      float q = 0.0;
      if (u_layer.x > 0.0 && z > 0.0 && z < ${GLOW_OUT.toFixed(1)}) {
        float d = (z - u_layer.y) / u_layer.z;
        q = u_layer.x * exp(-0.5 * d * d) * (1.0 - smoothstep(${(GLOW_OUT - 1).toFixed(1)}, ${GLOW_OUT.toFixed(1)}, z));
      }
      // (Over the disc, the air down onto it.)
      if (p > 0.0 || q > 0.0) shine += rimLight(sunOver(along, rho), max(z, 0.0)) * (p + q * u_layerTint);
    }
    shine /= ${RIM_SAMPLES.toFixed(1)};
  }
  vec4 rim = vec4(min(shine, vec3(1.0)), min(1.0, max(shine.r, max(shine.g, shine.b))));
  g = over(rim, g);
  // The rings' near half, in front of the body and of its air.
  vec4 ringNear = u_rings.w > 0.5 && f.y >= 0.0 ? rings(w, rho, fwRho) * u_body.y : vec4(0.0);
  g = over(ringNear, g);
  // For the bloom: the glow alone, brighter than white where it is (its brightest parts, by the sun behind it), behind
  // the near rings.
  if (u_rimOnly > 0.5) g = vec4(min(max(shine - 0.25, vec3(0.0)), vec3(4.0)) * 0.75, rim.a) * (1.0 - ringNear.a);
  // The air it shines through, and the moons in front of it (an even-odd clip: where two overlap, it shows again).
  float hole = 0.0;
  for (int i = 0; i < ${MAX_HOLES}; i++) {
    if (i >= u_holes) break;
    float d = length(v_pos - u_hole[i].xy);
    float h = 1.0 - cover(d - u_hole[i].z, fwidth(d));
    hole = hole + h - 2.0 * hole * h;
  }
  g *= airAt(v_pos.y) * (1.0 - hole);
  o = g;
}`;

function program(gl: WebGL2RenderingContext, vs: string, fs: string): WebGLProgram {
  const p = gl.createProgram()!;
  for (const [type, src] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]] as const) {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, src);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader');
    gl.attachShader(p, shader);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) ?? 'program');
  return p;
}

const rgb = (css: string): [number, number, number] => {
  const c = parseColor(css);
  return [c[0], c[1], c[2]];
};

/** The giant's light on its canvas: `set` at each change, `draw` each beat (it draws only after a change). */
export class GiantRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private vao: WebGLVertexArrayObject;
  private main: WebGLProgram;
  private shape: WebGLProgram;
  private blur: WebGLProgram;
  private u = new Map<string, WebGLUniformLocation | null>();
  private masks: [WebGLTexture, WebGLTexture];
  private frames: [WebGLFramebuffer, WebGLFramebuffer];
  private light: GiantLight | null = null;
  private box = { x: 0, y: 0, w: 1, h: 1 };
  private dpr = 1;
  private phase = '';
  private dirty = false;

  static create(target: HTMLCanvasElement | Surface): GiantRenderer | null {
    const surface = surfaceFor(target);
    if (!surface) return null;
    try {
      return new GiantRenderer(surface);
    } catch {
      return null;
    }
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    const gl = surface.gl;
    this.gl = gl;
    this.main = program(gl, VS, FS);
    this.shape = program(gl, VS, FS_SHAPE);
    this.blur = program(gl, VS, FS_BLUR);
    const vao = gl.createVertexArray()!;
    this.vao = vao;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const texture = () => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, MASK_SIZE, MASK_SIZE, 0, gl.RED, gl.UNSIGNED_BYTE, null);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      return t;
    };
    this.masks = [texture(), texture()];
    this.frames = this.masks.map((t) => {
      const f = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, f);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
      return f;
    }) as [WebGLFramebuffer, WebGLFramebuffer];
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  private at(p: WebGLProgram, name: string) {
    const key = `${p === this.main ? 'm' : p === this.shape ? 's' : 'b'}:${name}`;
    if (!this.u.has(key)) this.u.set(key, this.gl.getUniformLocation(p, name));
    return this.u.get(key)!;
  }

  /** Its canvas's box in the scene (px), and what to draw now. */
  set(box: { x: number; y: number; w: number; h: number }, light: GiantLight, dpr: number) {
    // Sized again only when its size changes: setting a canvas's size wipes what it shows, and a giant moving across
    // the sky (every sky tick) flickered blank until the next beat drew it again (Floorp, 2026-12-05).
    const resized = box.w !== this.box.w || box.h !== this.box.h || dpr !== this.dpr;
    if (resized || box.x !== this.box.x || box.y !== this.box.y) {
      this.box = { ...box };
      this.dpr = dpr;
      this.surface.place(Math.max(1, Math.round(box.w * dpr)), Math.max(1, Math.round(box.h * dpr)), box);
    }
    this.light = light;
    this.dirty = true;
  }

  /** The lit shape blurred into the mask (when the phase changed). */
  private maskFor(lit: number, toward: number) {
    const key = `${lit},${toward}`;
    if (key === this.phase) return;
    this.phase = key;
    const gl = this.gl;
    gl.bindVertexArray(this.vao);
    gl.viewport(0, 0, MASK_SIZE, MASK_SIZE);
    gl.disable(gl.BLEND);
    gl.useProgram(this.shape);
    gl.uniform4f(this.at(this.shape, 'u_box'), 0, 0, 1, 1);
    gl.uniform1f(this.at(this.shape, 'u_lit'), lit);
    gl.uniform1f(this.at(this.shape, 'u_sun'), toward);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.frames[0]);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.useProgram(this.blur);
    gl.uniform4f(this.at(this.blur, 'u_box'), 0, 0, 1, 1);
    gl.uniform1i(this.at(this.blur, 'u_src'), 0);
    gl.activeTexture(gl.TEXTURE0);
    for (const [from, to, step] of [[0, 1, [1 / MASK_SIZE, 0]], [1, 0, [0, 1 / MASK_SIZE]]] as const) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.frames[to]);
      gl.bindTexture(gl.TEXTURE_2D, this.masks[from]);
      gl.uniform2f(this.at(this.blur, 'u_step'), step[0], step[1]);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  /** Draws it if it changed since it was last drawn. */
  draw() {
    const gl = this.gl;
    const l = this.light;
    if (!this.dirty || !l || gl.isContextLost()) return;
    this.dirty = false;
    this.maskFor(l.lit, l.toward);
    // (Before the mask is bound: made at first asking, its texture would take the mask's place.)
    const lights = this.surface.lights?.();
    const p = this.main;
    const u = (name: string) => this.at(p, name);
    gl.useProgram(p);
    this.surface.bind();
    gl.bindVertexArray(this.vao);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.masks[0]);
    gl.uniform1i(u('u_mask'), 0);
    gl.uniform4f(u('u_box'), this.box.x, this.box.y, this.box.w, this.box.h);
    const giant = l.giant;
    gl.uniform4f(u('u_giant'), l.x, l.y, l.r, (giant.tilt * Math.PI) / 180);
    // (An SVG ellipse with no fill is black: a storm whose colour is nowhere is drawn so there too.)
    const spotColor = giant.spot ? (giant.spotColor ?? GIANT_COLORS[giant.kind].spot ?? '#000000') : null;
    gl.uniform3f(u('u_body'), l.opacity, ringOpacity(l.opacity, l.lit), giant.spot && spotColor ? 1 : 0);
    const bands = giant.bands.slice(0, MAX_BANDS);
    gl.uniform1i(u('u_bands'), bands.length);
    if (bands.length) {
      gl.uniform1fv(u('u_bandFrom'), bands.map((b) => b.from));
      gl.uniform3fv(u('u_bandColor'), bands.flatMap((b) => rgb(b.color)));
    }
    if (giant.spot && spotColor) {
      gl.uniform4f(u('u_spot'), giant.spot.x, giant.spot.y, giant.spot.w, giant.spot.h);
      gl.uniform3fv(u('u_spotColor'), rgb(spotColor));
    }
    const rings = giant.rings;
    gl.uniform4f(u('u_rings'), rings?.inner ?? 0, rings?.outer ?? 0, rings?.open ?? 1, rings ? 1 : 0);
    if (rings) {
      const look = RING_COLORS[rings.material];
      const span = rings.outer - rings.inner;
      const ringlets = rings.ringlets.slice(0, MAX_RINGLETS);
      gl.uniform1i(u('u_ringlets'), ringlets.length);
      if (ringlets.length) {
        gl.uniform4fv(u('u_ringlet'), ringlets.flatMap((r) => [rings.inner + (span * (r.from + r.to)) / 2, (span * (r.to - r.from)) / 2, r.opacity, 0]));
        gl.uniform3fv(u('u_ringletColor'), ringlets.flatMap((r) => rgb(shade(look.color, r.shade))));
      }
      const sheen = look.sheen ? rgb(look.sheen) : [0, 0, 0];
      gl.uniform4f(u('u_sheen'), sheen[0]!, sheen[1]!, sheen[2]!, look.sheen ? 1 : 0);
      // In the rings' own turned and squashed frame, towards the sun (GasGiant.tsx's sheen gradient).
      const towardRings = l.toward - (giant.tilt * Math.PI) / 180;
      const cx = Math.cos(towardRings) * rings.outer;
      const cy = (Math.sin(towardRings) * rings.outer) / rings.open;
      gl.uniform4f(u('u_sheenLine'), -cx, -cy, cx, cy);
    } else gl.uniform1i(u('u_ringlets'), 0);
    const air = l.air;
    if (air && air.length === 9) {
      gl.uniform1fv(u('u_air'), air.map((s) => s.a));
      gl.uniform3f(u('u_airY'), air[0]!.y, Math.max(air[8]!.y, air[0]!.y + 1), 1);
    } else gl.uniform3f(u('u_airY'), 0, 1, 0);
    const holes = l.holes.slice(0, MAX_HOLES);
    gl.uniform1i(u('u_holes'), holes.length);
    if (holes.length) gl.uniform3fv(u('u_hole'), holes.flatMap((h) => [+h.x.toFixed(2), +h.y.toFixed(2), +h.r.toFixed(2)]));
    const glow = l.glow;
    gl.uniform4f(u('u_glow'), glow ? 1 : 0, glow?.height ?? 0.01, glow?.tangent ?? 0, glow?.chapman ?? 1);
    gl.uniform2f(u('u_body2'), l.toward, 0);
    if (glow) {
      const { sun, gain, air } = glow.lamp;
      const beta = extinctionOf(air);
      gl.uniform4f(u('u_lampSun'), sun[0], sun[1], sun[2], gain);
      gl.uniform4f(u('u_lampAir'), air.rayleigh, air.g, air.depth, 0);
      gl.uniform3f(u('u_lampHaze'), air.haze.r / 255, air.haze.g / 255, air.haze.b / 255);
      gl.uniform3f(u('u_lampBeta'), beta[0], beta[1], beta[2]);
      const absorb = air.absorb ?? [0, 0, 0];
      gl.uniform3f(u('u_lampAbsorb'), absorb[0], absorb[1], absorb[2]);
      const sh = glow.shadow;
      gl.uniform4f(u('u_shade'), sh.sinA, sh.cosA, sh.radius, sh.spread);
    }
    const veil = l.veil;
    gl.uniform4f(u('u_veil'), veil?.[0] ?? 0, veil?.[1] ?? 0, veil?.[2] ?? 0, veil?.[3] ?? 0);
    const layer = glow?.layer;
    gl.uniform4f(u('u_layer'), layer?.strength ?? 0, layer?.at ?? 0, Math.max(0.05, layer?.width ?? 1), 0);
    gl.uniform3f(u('u_layerTint'), layer?.tint[0] ?? 1, layer?.tint[1] ?? 1, layer?.tint[2] ?? 1);
    // (Seen as its rings are: tilted as open as they are; without any, a little.)
    const polar = l.aurora ?? 0;
    gl.uniform4f(u('u_polar'), (polar * HYDROGEN.r) / 255, (polar * HYDROGEN.g) / 255, (polar * HYDROGEN.b) / 255, Math.min(0.6, rings?.open ?? 0.14));
    gl.uniform1f(u('u_rimOnly'), 0);
    gl.disable(gl.BLEND);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    // In the scene's one canvas its air lit from behind is a light (the bloom, lib/glBloom.ts): a halo round its
    // brightest part, by the sun, spilling a little over the dark disc.
    if (lights && glow && glow.peak >= RIM_BLOOM_FROM) {
      lights.bind();
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.uniform1f(u('u_rimOnly'), 1);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      lights.lit = true;
      this.surface.bind();
    } else if (lights?.lit) {
      lights.bind();
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      lights.lit = false;
      this.surface.bind();
    }
  }

  dispose() {
    const gl = this.gl;
    if (!gl.isContextLost()) {
      for (const t of this.masks) gl.deleteTexture(t);
      for (const f of this.frames) gl.deleteFramebuffer(f);
      gl.deleteVertexArray(this.vao);
      for (const p of [this.main, this.shape, this.blur]) gl.deleteProgram(p);
    }
    releaseSurface(this.surface);
  }
}
