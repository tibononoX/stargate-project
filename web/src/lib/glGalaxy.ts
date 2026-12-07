// The galaxy on the graphics card (WebGL2, in the star system map's own canvas: lib/glMap.ts `drawGalaxy`; lib/galaxyMap.ts
// says where the camera is, features/GalaxyMap.tsx drives it). Light only, added over the dark: the disc's glow (drawn once
// into a texture: smooth arms, clumped here and there, dust along their inner edge), tens of thousands of crisp stars
// where the gate system's own mass is (lib/galaxy/system.ts: so the systems lie among them), the young ones in
// clusters along the arms; near, the next stars round the camera, finer and finer as it falls, none ever twice in the picture;
// then the systems known, each a small sun. Drawn only when something moved. Five small programs, compiled aside
// (lib/glProgram.ts). The stars are worked out here, pure (tested: test/galaxyMap.test.ts).
import { seededRandom, type Vec3 } from '@stargate/shared';
import { GALAXY_RADIUS, armAngle } from './galaxy/system.ts';
import { requestProgram, resolveAll, ZERO_GLSL, type Program, type ProgramRef } from './glProgram.ts';
import type { View } from './starMap.ts';
import { heatColor, type C3 } from './starMapLooks.ts';

/** A system as it is marked: where (px), its sun's radius and the light round it (px), a ring when its gate can't be reached. */
export type Mark = { x: number; y: number; r: number; halo: number; color: C3; alpha: number; hollow: boolean };

export type GalaxyFrame = {
  /** px, and device pixels a px. */
  width: number;
  height: number;
  dpr: number;
  view: View;
  /** What the camera looks at and how far it is from it, light years. */
  target: Vec3;
  distance: number;
  /** How much of it shows (0 to 1: it fades as a system opens). */
  show: number;
  /** The systems known, the farthest first. */
  marks: Mark[];
};

const HEAD = `#version 300 es
precision highp float;
precision highp int;
`;

/** The glow's texture: so many pixels a side, over the galaxy and a little more. */
const PICTURE = 1024;
const WIDE = GALAXY_RADIUS * 1.06;

const VS_UNIT = `${HEAD}
layout(location = 0) in vec2 a_unit;
out vec2 v_unit;
void main() {
  v_unit = a_unit;
  gl_Position = vec4(a_unit * 2.0 - 1.0, 0.0, 1.0);
}`;

// The disc's glow seen from above, as the square root of its light (so its faint parts keep their steps fine).
const FS_PICTURE = `${HEAD}${ZERO_GLSL}
in vec2 v_unit;
out vec4 o;
float hash(ivec2 p) {
  uint h = uint(p.x) * 374761393u + uint(p.y) * 668265263u;
  h = (h ^ (h >> 13)) * 1274126177u;
  return float((h ^ (h >> 16)) & 0xffffu) / 65535.0;
}
float vnoise(vec2 p) {
  ivec2 i = ivec2(floor(p));
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + ivec2(1, 0)), f.x), mix(hash(i + ivec2(0, 1)), hash(i + ivec2(1, 1)), f.x), f.y);
}
float clumps(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  for (int k = 0; k < 4 + u_zero; k++) {
    v += a * vnoise(p);
    p = mat2(0.8, 0.6, -0.6, 0.8) * p * 2.07 + 17.3;
    a *= 0.5;
  }
  return v / 0.9375;
}
void main() {
  vec2 p = (v_unit * 2.0 - 1.0) * ${WIDE.toFixed(1)};
  float r = length(p);
  float a = atan(p.y, p.x);
  float arm = log(max(r, 4000.0) / 4000.0) / 0.2217;
  float big = clumps(p / 6500.0 + 3.1);
  float fine = clumps(p / 1500.0 + 41.0);
  float phase = 4.0 * (a - arm) + (big - 0.5) * 1.5;
  float ridge = 0.5 + 0.5 * cos(phase);
  // Two of the four arms are the stronger ones.
  float major = 0.72 + 0.28 * cos(2.0 * (a - arm) + 0.5);
  float disc = exp(-r / 12500.0) * smoothstep(${(GALAXY_RADIUS * 1.02).toFixed(1)}, ${(GALAXY_RADIUS * 0.6).toFixed(1)}, r);
  float within = smoothstep(2500.0, 9500.0, r);
  float light = disc * mix(0.8, (0.2 + 1.5 * ridge * ridge * major) * (0.35 + 1.25 * fine), within);
  // Dust along the arms' inner edge, broken by the same clumps.
  float lane = smoothstep(0.72, 0.97, 0.5 + 0.5 * cos(phase + 1.15)) * smoothstep(0.3, 0.6, fine) * within;
  light *= 1.0 - 0.62 * lane;
  // The bar through the middle, and the round heart of it.
  vec2 q = mat2(0.89, -0.454, 0.454, 0.89) * p;
  float bar = exp(-pow(abs(q.x) / 8200.0, 2.4) - pow(abs(q.y) / 2700.0, 2.0));
  float heart = exp(-r / 2100.0);
  vec3 c = light * mix(vec3(0.78, 0.66, 0.56), vec3(0.42, 0.55, 0.9), smoothstep(3000.0, 15000.0, r) * (0.45 + 0.55 * ridge));
  c += vec3(0.92, 0.68, 0.46) * (0.34 * bar + 0.5 * heart);
  // (Bright parts held back, so the heart stays warm and never burns out.)
  o = vec4(sqrt(1.0 - exp(-1.15 * c)), 1.0);
}`;

// The glow laid in the galaxy's plane, seen from the camera.
const VS_DISC = `${HEAD}
layout(location = 0) in vec2 a_unit;
uniform vec3 u_eye;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_back;
uniform vec4 u_lens;
uniform float u_f;
out vec2 v_unit;
void main() {
  v_unit = a_unit;
  vec3 q = vec3((a_unit * 2.0 - 1.0) * ${WIDE.toFixed(1)}, 0.0) - u_eye;
  float z = -dot(q, u_back);
  gl_Position = vec4((2.0 * u_lens.x / u_lens.z - 1.0) * z + 2.0 * dot(q, u_right) * u_f / u_lens.z, (1.0 - 2.0 * u_lens.y / u_lens.w) * z + 2.0 * dot(q, u_up) * u_f / u_lens.w, 0.0, z);
}`;
const FS_DISC = `${HEAD}
in vec2 v_unit;
uniform sampler2D u_picture;
uniform float u_show;
out vec4 o;
float grain(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))) - 0.5; }
void main() {
  vec3 c = texture(u_picture, v_unit).rgb;
  o = vec4(max(c * c * u_show + grain(gl_FragCoord.xy) / 255.0, 0.0), 0.0);
}`;

// The stars: each where it is (u_cell 0), or a box of them kept round what the camera looks at (u_cell its size, light years:
// u_from where in the box that is), fading out well within it: no star is there twice, none comes or goes at once.
const VS_STARS = `${HEAD}
layout(location = 0) in vec4 a_star;
layout(location = 1) in vec4 a_color;
uniform vec3 u_eye;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_back;
uniform vec4 u_lens;
uniform float u_f;
uniform float u_dpr;
uniform float u_show;
uniform float u_cell;
uniform vec4 u_from;
out vec4 v_color;
out float v_size;
void main() {
  vec3 at = a_star.xyz;
  float show = u_show;
  if (u_cell > 0.0) {
    at = (fract(a_star.xyz - u_from.xyz) - 0.5) * u_cell;
    show *= (1.0 - smoothstep(0.3, 0.5, length(at) / u_cell)) * exp(-abs(at.z + u_from.w) / 1100.0);
  }
  vec3 q = at - u_eye;
  float z = -dot(q, u_back);
  vec2 px = u_lens.xy + vec2(dot(q, u_right), -dot(q, u_up)) * u_f / max(z, 1e-4);
  v_color = vec4(a_color.rgb, a_color.a * show);
  v_size = a_star.w * u_dpr + 1.0;
  gl_PointSize = v_size;
  gl_Position = z > 0.0 && v_color.a > 0.004 ? vec4(px / u_lens.zw * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
}`;
const FS_STARS = `${HEAD}
in vec4 v_color;
in float v_size;
out vec4 o;
void main() {
  float d = length(gl_PointCoord - 0.5) * v_size;
  o = vec4(v_color.rgb * (v_color.a * clamp(0.5 * v_size - d, 0.0, 1.0)), 0.0);
}`;

// A system known: a small crisp sun, pale in its middle, its light round it; a ring when its gate can't be reached.
const VS_MARK = `${HEAD}
layout(location = 0) in vec4 a_at;
layout(location = 1) in vec4 a_color;
layout(location = 2) in float a_hollow;
uniform vec4 u_lens;
uniform float u_dpr;
out vec4 v_color;
out vec4 v_mark;
void main() {
  v_color = a_color;
  float size = 2.0 * max(a_at.w, a_at.z + 1.0);
  v_mark = vec4(a_at.zw, a_hollow, size);
  gl_PointSize = size * u_dpr;
  gl_Position = vec4(a_at.xy / u_lens.zw * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
}`;
const FS_MARK = `${HEAD}
in vec4 v_color;
in vec4 v_mark;
uniform float u_dpr;
out vec4 o;
void main() {
  float d = length(gl_PointCoord - 0.5) * v_mark.w;
  float disc = clamp((v_mark.x - d) * u_dpr + 0.5, 0.0, 1.0);
  if (v_mark.z > 0.5) disc = clamp((0.55 - abs(d - v_mark.x + 0.55)) * u_dpr + 0.5, 0.0, 1.0);
  float far = clamp(1.0 - d / v_mark.y, 0.0, 1.0);
  vec3 c = mix(v_color.rgb, vec3(1.0), v_mark.z > 0.5 ? 0.0 : 0.8 * (1.0 - smoothstep(0.2, 0.95, d / v_mark.x)));
  o = vec4(c * disc + v_color.rgb * (0.5 * far * far * far * (1.0 - disc) * (1.0 - v_mark.z)), disc) * v_color.a;
}`;

/** Its programs' sources, for making it ready ahead (lib/mapRenderers.ts). */
export const GALAXY_PROGRAMS: readonly (readonly [string, string])[] = [[VS_UNIT, FS_PICTURE], [VS_DISC, FS_DISC], [VS_STARS, FS_STARS], [VS_MARK, FS_MARK]];

// ------------------------------------------------------------------------------------------ the stars

/** How many stars the galaxy is drawn with, and each box of the next ones. */
export const CLOUD = 42_000;
const BOX = 9000;

const RINGS = 600;
/** How far out from the centre that share of the stars is (the gate system's mass: lib/galaxy/system.ts). */
function ringTable(): Float64Array {
  const within = new Float64Array(RINGS + 1);
  for (let i = 0; i < RINGS; i++) {
    const r = ((i + 0.5) / RINGS) * GALAXY_RADIUS;
    within[i + 1] = within[i]! + (Math.exp(-r / 11_000) + 2.2 * Math.exp(-((r / 3600) ** 2))) * r;
  }
  return within;
}

/**
 * The galaxy's stars, 8 numbers each: its place (light years), its size (px), its colour, how bright. In no order, so a small map
 * draws the first of them. One in five is young, in a cluster on an arm: blue, or rose by the gas it was born in.
 */
export function starCloud(many = CLOUD): Float32Array {
  const random = seededRandom(7, 960);
  const within = ringTable();
  const all = within[RINGS]!;
  const radius = () => {
    const want = random() * all;
    let [lo, hi] = [0, RINGS];
    while (hi - lo > 1) {
      const m = (lo + hi) >> 1;
      if (within[m]! <= want) lo = m;
      else hi = m;
    }
    return ((lo + random()) / RINGS) * GALAXY_RADIUS;
  };
  /** Somewhere round the centre at that distance, drawn to the arms by that much. */
  const angle = (r: number, pull: number) => {
    const arm = armAngle(r);
    for (;;) {
      const a = random() * 2 * Math.PI;
      const ridge = 0.5 + 0.5 * Math.cos(4 * (a - arm));
      if (random() < 1 - pull + pull * ridge * ridge) return a;
    }
  };
  const bell = () => Math.sqrt(-2 * Math.log(1 - random())) * Math.cos(2 * Math.PI * random());
  const height = (scale: number) => 2 * scale * Math.atanh(1.99 * random() - 0.995);
  const clusters = Array.from({ length: 330 }, () => {
    let r = 0;
    while (r < 6500) r = radius();
    const a = angle(r, 0.97);
    const rose = random() < 0.3;
    return { x: r * Math.cos(a), y: r * Math.sin(a), z: height(130), wide: 130 + 420 * random() ** 2, color: rose ? [1, 0.5 + 0.12 * random(), 0.62] : [0.62, 0.76, 1] };
  });
  const out = new Float32Array(many * 8);
  for (let i = 0; i < many; i++) {
    let place: [number, number, number];
    let color: readonly number[];
    let bright: number;
    if (random() < 0.2) {
      const c = clusters[Math.floor(random() * clusters.length)]!;
      place = [c.x + bell() * c.wide, c.y + bell() * c.wide, c.z + bell() * c.wide * 0.45];
      color = c.color;
      bright = 0.2 + 0.62 * random() ** 2.4;
    } else {
      const r = radius();
      const old = Math.exp(-((r / 5200) ** 2));
      const a = angle(r, 0.86 * Math.min(1, r / 11_000));
      place = [r * Math.cos(a), r * Math.sin(a), old > 0.2 && random() < old ? bell() * 1500 * Math.exp(-((r / 5200) ** 2)) : height(random() < 0.12 ? 900 : 300)];
      const k = heatColor(old > random() ? 3400 + 2200 * random() : 3600 + 8200 * random() ** 1.6);
      color = [0.25 + (0.75 * k.r) / 255, 0.25 + (0.75 * k.g) / 255, 0.25 + (0.75 * k.b) / 255];
      bright = (0.14 + 0.66 * random() ** 4) * (1 - 0.62 * old);
    }
    out.set([...place, bright > 0.62 ? 1.35 : 0.55 + 0.6 * random(), color[0]!, color[1]!, color[2]!, bright], i * 8);
  }
  return out;
}

/** The next stars: places in a box 1 wide. */
function boxStars(): Float32Array {
  const random = seededRandom(8, 961);
  const out = new Float32Array(BOX * 8);
  for (let i = 0; i < BOX; i++) {
    const k = heatColor(2900 + 8500 * random() ** 1.9);
    const bright = random() ** 5;
    out.set([random(), random(), random(), 1 + 1.5 * bright, 0.35 + (0.65 * k.r) / 255, 0.35 + (0.65 * k.g) / 255, 0.35 + (0.65 * k.b) / 255, 0.6 + 0.4 * bright], i * 8);
  }
  return out;
}

/** The boxes of next stars drawn at a camera's distance: how wide each is (light years), how much it shows, where in the stars' list it starts its own way. */
export function boxesAt(distance: number): { cell: number; show: number; level: number }[] {
  // (Each four times as wide as the one before; from about as wide as the camera is far to hundreds of times.)
  const at = Math.log(distance) / Math.log(4);
  const near = 1 - Math.min(1, Math.max(0, (Math.log(distance) - Math.log(2500)) / Math.log(5)));
  if (near <= 0) return [];
  return [0, 1, 2, 3, 4].flatMap((k) => {
    const level = Math.floor(at) + k;
    const off = level - at;
    const show = near * Math.min(1, Math.max(0, off + 1)) * Math.min(1, Math.max(0, 4 - off));
    return show > 0.01 ? [{ cell: 2.4 * 4 ** level, show, level }] : [];
  });
}

// ------------------------------------------------------------------------------------------ the layer

type Names = 'picture' | 'disc' | 'stars' | 'mark';

/** The galaxy in a map's context (lib/glMap.ts makes it the first time it is drawn). */
export class GalaxyLayer {
  private refs: Record<Names, ProgramRef>;
  private programs: Record<Names, Program> | null = null;
  private quad: WebGLVertexArrayObject;
  private cloud: WebGLVertexArrayObject;
  private box: WebGLVertexArrayObject;
  private marks: { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; room: Float32Array };
  private glow: WebGLTexture | null = null;

  constructor(
    private readonly gl: WebGL2RenderingContext,
    stars = starCloud(),
  ) {
    this.refs = {
      picture: requestProgram(gl, VS_UNIT, FS_PICTURE),
      disc: requestProgram(gl, VS_DISC, FS_DISC),
      stars: requestProgram(gl, VS_STARS, FS_STARS),
      mark: requestProgram(gl, VS_MARK, FS_MARK),
    };
    const list = (data: Float32Array | null, parts: readonly number[]) => {
      const vao = gl.createVertexArray()!;
      const buffer = gl.createBuffer()!;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      if (data) gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
      const wide = parts.reduce((a, b) => a + b, 0) * 4;
      let from = 0;
      parts.forEach((size, at) => {
        gl.enableVertexAttribArray(at);
        gl.vertexAttribPointer(at, size, gl.FLOAT, false, wide, from);
        from += size * 4;
      });
      gl.bindVertexArray(null);
      return { vao, buffer };
    };
    this.quad = list(new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), [2]).vao;
    this.cloud = list(stars, [4, 4]).vao;
    this.box = list(boxStars(), [4, 4]).vao;
    this.marks = { ...list(null, [4, 4, 1]), room: new Float32Array(0) };
  }

  get failed(): boolean {
    return Object.values(this.refs).some((r) => r.failed);
  }

  get ready(): boolean {
    this.programs ??= resolveAll(this.refs).programs;
    return this.programs !== null;
  }

  /** The disc's glow, drawn once. */
  private picture(p: Program): WebGLTexture {
    const gl = this.gl;
    const texture = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texStorage2D(gl.TEXTURE_2D, 1 + Math.log2(PICTURE), gl.RGBA8, PICTURE, PICTURE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const target = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, target);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    gl.viewport(0, 0, PICTURE, PICTURE);
    gl.disable(gl.BLEND);
    gl.disable(gl.DEPTH_TEST);
    gl.useProgram(p.program);
    gl.bindVertexArray(this.quad);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(target);
    gl.generateMipmap(gl.TEXTURE_2D);
    return texture;
  }

  /** What has to be made once before it is drawn (it leaves the canvas to be set up after). */
  prepare(): boolean {
    if (!this.ready) return false;
    this.glow ??= this.picture(this.programs!.picture);
    return true;
  }

  /** The galaxy, over what the canvas holds; the systems' marks after `between` (the ways between them). */
  draw(frame: GalaxyFrame, between: () => void) {
    if (!this.prepare()) return;
    const gl = this.gl;
    const { disc, stars, mark } = this.programs!;
    const { view, width, height, dpr, distance, target, show } = frame;
    const set = (p: Program, eye: Vec3) => {
      gl.useProgram(p.program);
      gl.uniform3fv(p.u.u_eye!, eye);
      gl.uniform3fv(p.u.u_right!, view.right);
      gl.uniform3fv(p.u.u_up!, view.up);
      gl.uniform3fv(p.u.u_back!, view.back);
      gl.uniform4f(p.u.u_lens!, view.cx, view.cy, width, height);
      gl.uniform1f(p.u.u_f!, view.f);
    };
    gl.disable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    if (show > 0.004) {
      // (From within it, the glow is only the stars' own.)
      const glow = show * Math.min(1, Math.max(0, Math.log(distance / 900) / Math.log(22)));
      if (glow > 0.004) {
        set(disc, view.eye);
        gl.uniform1f(disc.u.u_show!, 0.82 * glow);
        gl.bindTexture(gl.TEXTURE_2D, this.glow);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      }
      // Fewer stars on a small map, or they would run together.
      const room = (width * height) / 900_000;
      set(stars, view.eye);
      gl.uniform1f(stars.u.u_dpr!, dpr);
      gl.uniform1f(stars.u.u_cell!, 0);
      gl.uniform1f(stars.u.u_show!, show * Math.min(1, 0.62 + 0.38 * room));
      gl.bindVertexArray(this.cloud);
      gl.drawArrays(gl.POINTS, 0, Math.round(CLOUD * Math.min(1, Math.max(0.3, room * (distance < 60_000 ? 60_000 / distance : 1)))));
      const eye: Vec3 = [view.eye[0] - target[0], view.eye[1] - target[1], view.eye[2] - target[2]];
      // As many of the next stars as there are there: few at the rim.
      const thick = Math.min(1, Math.max(0.3, 1.9 * Math.exp(-Math.hypot(target[0], target[1]) / 34_000)));
      gl.bindVertexArray(this.box);
      for (const b of boxesAt(distance)) {
        set(stars, eye);
        gl.uniform1f(stars.u.u_cell!, b.cell);
        gl.uniform1f(stars.u.u_show!, show * b.show * thick);
        // (Each box starts elsewhere in the list of stars: no two alike.)
        const from = target.map((v, i) => {
          const at = v / b.cell + ((b.level * (i + 1) * 0.381966) % 1);
          return at - Math.floor(at);
        });
        gl.uniform4f(stars.u.u_from!, from[0]!, from[1]!, from[2]!, target[2]);
        gl.drawArrays(gl.POINTS, 0, BOX);
      }
    }
    between();
    if (frame.marks.length === 0) return;
    const { marks } = this;
    if (marks.room.length < frame.marks.length * 9) marks.room = new Float32Array(frame.marks.length * 12);
    frame.marks.forEach((m, i) => marks.room.set([m.x, m.y, m.r, m.halo, m.color[0], m.color[1], m.color[2], m.alpha, m.hollow ? 1 : 0], i * 9));
    gl.bindVertexArray(marks.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, marks.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, marks.room.subarray(0, frame.marks.length * 9), gl.DYNAMIC_DRAW);
    gl.useProgram(mark.program);
    gl.uniform4f(mark.u.u_lens!, view.cx, view.cy, width, height);
    gl.uniform1f(mark.u.u_dpr!, dpr);
    gl.drawArrays(gl.POINTS, 0, frame.marks.length);
    gl.bindVertexArray(null);
  }
}
