// What the trial's ground is at each place, for its pixels and its blades alike (GLSL), and its grass: a field of blades round the eye, patch by patch, fewer and
// wider the farther, bending in the wind and under whoever walks there. As land.ts has its woods. In metres.
import { seededRandom } from '@stargate/shared';
import { isSeen, type Plane } from './cull.ts';
import { HERE_GLSL } from './globeGlsl.ts';
import { groundAt } from './land.ts';

export const TURF_GLSL = `
uint mix_(int x, int y, int n) { uint h = (uint(x) * 374761393u) ^ (uint(y) * 668265263u) ^ (uint(n) * 1274126177u); h = (h ^ (h >> 13)) * 1103515245u; return h ^ (h >> 16); }
float one(ivec2 i, int n) { return float(mix_(i.x, i.y, n)) / 4294967296.0; }
float same(vec2 p, int n) {
  ivec2 i = ivec2(floor(p));
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(one(i, n), one(i + ivec2(1, 0), n), f.x), mix(one(i + ivec2(0, 1), n), one(i + ivec2(1, 1), n), f.x), f.y);
}
float woodAt(vec2 p) { return smoothstep(24.0, 62.0, length(p - vec2(0.0, 4.0))) * smoothstep(0.3, 0.52, same(p / 38.0, 5) * 0.75 + same(p / 15.0, 6) * 0.25); }
// How much grass grows there, how much of it is a wood's floor, how tall the grass is, how dry.
vec4 turfAt(vec2 p) {
  float off = length(p - vec2(0.0, 4.0));
  float wood = woodAt(p);
  float ragged = same(p / 1.9, 33);
  // (Worn by those who came through, out of the gate and to the DHD.)
  float way = length(vec2(p.x + 0.6 * sin(p.y * 0.35), p.y - clamp(p.y, 0.5, 15.0)));
  way = min(way, 0.6 + length(p - vec2(-3.6, 5.9)));
  float worn = 1.0 - smoothstep(0.5, 2.3, way + 1.5 * (ragged - 0.5));
  float bare = smoothstep(0.66, 0.84, same(p / 6.3, 32) * 0.62 + ragged * 0.38);
  float grass = (1.0 - max(worn * 0.85, bare * 0.8)) * (1.0 - 0.8 * wood);
  float tall = (0.45 + 0.55 * smoothstep(0.35, 0.7, same(p / 7.0, 34))) * mix(0.62, 1.0, smoothstep(6.0, 20.0, off)) * (0.55 + 0.45 * grass);
  return vec4(grass, wood, tall, same(p / 13.0, 31) * 0.7 + same(p / 3.7, 35) * 0.3);
}
vec3 grassAt(vec3 grass, float dry) { return grass * mix(vec3(0.78, 0.93, 0.8), vec3(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, dry)); }`;

/** A patch's side, m: two of the ground's triangles' (land.ts). */
export const PATCH = 4;
/** How far blades are drawn, m. */
const REACH = 56;
const TUFTS = 24 * PATCH * PATCH;
const BLADES = 4;
/** How much of the grass is there so far off (as the shader has it). */
const share = (off: number) => Math.max(0.1, Math.min(1, 1.25 - off / 22) * 0.9 + 0.1);

/** `round`: GLSL that has `round_` (glTrial.ts); null: only where it is. */
export const grassVs = (round: string | null) => `
// A corner of a blade: its tuft's place in the patch, its own turn; its side, how far up it, how late it thins out, its chance.
layout(location = 0) in vec3 a_root;
layout(location = 1) in vec4 a_blade;
layout(location = 2) in vec2 a_patch;
layout(location = 3) in vec4 a_h0;
layout(location = 4) in vec4 a_h1;
layout(location = 5) in float a_h2;
uniform vec3 u_grass;
uniform vec3 u_eyeAt;
uniform vec3 u_whoAt;
uniform vec4 u_wind;
${HERE_GLSL}
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out float v_thin;
${TURF_GLSL}
${round ?? ''}
void main() {
  // (The ground under it, as its triangles lie.)
  vec2 g = a_root.xy / 2.0;
  ivec2 c = ivec2(min(floor(g), 1.0));
  vec2 f = g - vec2(c);
  float h[9] = float[9](a_h0.x, a_h0.y, a_h0.z, a_h0.w, a_h1.x, a_h1.y, a_h1.z, a_h1.w, a_h2);
  int k = c.y * 3 + c.x;
  float right = h[k + 1];
  float down = h[k + 3];
  float y = f.x + f.y < 1.0 ? h[k] + (right - h[k]) * f.x + (down - h[k]) * f.y : h[k + 4] + (down - h[k + 4]) * (1.0 - f.x) + (right - h[k + 4]) * (1.0 - f.y);
  vec3 n = normalize(vec3((h[k] + down - right - h[k + 4]) / 4.0, 1.0, (h[k] + right - down - h[k + 4]) / 4.0));
  vec2 p = a_patch + a_root.xy;
  vec4 turf = turfAt(p);
  float off = length(vec3(p.x, y, p.y) - u_eyeAt);
  float there = clamp(min(1.0, 1.25 - off / 22.0) * 0.9 + 0.1, 0.1, 1.0);
  // (As much grass as the gate's climate grows so high: land.ts grassyAt.)
  float shown = smoothstep(0.0, 0.12, there * 1.12 - a_blade.z) * (1.0 - smoothstep(${REACH - 16}.0, ${REACH - 3}.0, off)) * smoothstep(0.0, 0.25, turf.x * grassyHere(y) * 1.2 - 0.12 - 0.85 * a_blade.w);
  float tall = (0.09 + 0.25 * turf.z) * (0.65 + 0.7 * fract(a_blade.w * 7.3)) * shown;
  float wide = (0.011 + 0.007 * fract(a_blade.w * 3.1)) / sqrt(there) * min(1.0, shown * 2.0);
  vec2 to = vec2(cos(a_root.z), sin(a_root.z));
  float up = a_blade.y;
  // (Gusts cross it: quick to bend, slow to let go.)
  float front = fract(dot(p, u_wind.xy) * 0.045 - u_wind.w * 0.16 + 0.35 * same(p / 9.0, 36));
  float gust = smoothstep(1.0, 0.86, front) * smoothstep(0.0, 0.86, front);
  vec2 lean = to * (0.25 + 0.5 * fract(a_blade.w * 11.7)) + u_wind.xy * u_wind.z * (0.25 + gust + 0.08 * sin(u_wind.w * 5.0 + a_blade.w * 40.0));
  // (Trodden down where someone stands.)
  vec2 from = p - u_whoAt.xz;
  float near = (1.0 - smoothstep(0.12, 0.5, length(from))) * step(abs(y - u_whoAt.y), 0.4);
  lean += normalize(from + 1e-3) * near * 1.6;
  float bend = up * up * tall;
  v_at = vec3(p.x, y - 0.01, p.y) + vec3(-to.y, 0.0, to.x) * a_blade.x * wide * (1.0 - up * 0.45) + vec3(lean.x * bend, up * tall * (1.0 - 0.22 * min(1.6, dot(lean, lean)) * up) * (1.0 - 0.5 * near), lean.y * bend);
  v_out = normalize(n + 0.25 * vec3(to.x, 0.0, to.y));
  vec3 own = grassAt(u_grass, turf.w + 0.5 * (fract(a_blade.w * 5.7) - 0.5));
  v_color = own * mix(0.74, 1.26, up);
  // (Afar, as the ground under it.)
  v_color = mix(v_color, grassAt(u_grass, turf.w), smoothstep(20.0, ${REACH - 6}.0, off) * 0.8);
  v_thin = up;
${round === null ? '' : `  round_(v_at);
  // (Blades stand: they turn a side to the gate.)
  gateOn(v_at, normalize(v_out - 0.5 * vec3(v_at.x, 0.0, v_at.z) / max(length(v_at.xz), 0.5)), v_blue, v_orange);`}
  gl_Position = u_see * vec4(v_at, 1.0);
}`;

/** A patch's blades, those that stay the farthest first: bent ones (`fine`) or plain. */
function blades(fine: boolean): Float32Array {
  const random = seededRandom(5151, 3);
  const out: number[] = [];
  for (let t = 0; t < TUFTS; t++) {
    const [x, z] = [random() * PATCH, random() * PATCH];
    for (let b = 0; b < BLADES; b++) {
      const [bx, bz, turn, chance] = [(x + 0.11 * (random() - 0.5) + PATCH) % PATCH, (z + 0.11 * (random() - 0.5) + PATCH) % PATCH, random() * 6.283, random()];
      const corner = (side: number, up: number) => out.push(bx, bz, turn, side, up, t / TUFTS, chance);
      if (fine) for (const [s, u] of [[-1, 0], [1, 0], [-1, 0.55], [1, 0], [1, 0.55], [-1, 0.55], [-1, 0.55], [1, 0.55], [0, 1]] as const) corner(s, u);
      else for (const [s, u] of [[-1.15, 0], [1.15, 0], [0, 1]] as const) corner(s, u);
    }
  }
  return new Float32Array(out);
}

/** From near to far: how far each goes, m; whether its blades bend. */
const BANDS = [{ to: 11, fine: true }, { to: 20, fine: false }, { to: 32, fine: false }, { to: REACH, fine: false }] as const;
const INSTANCE = 11;

export class Turf {
  private gl: WebGL2RenderingContext;
  private bands: { vao: WebGLVertexArrayObject; places: WebGLBuffer; corners: number; count: number }[];
  private patches = new Map<string, Float32Array>();
  private scratch = new Float32Array(INSTANCE * (2 * Math.ceil(REACH / PATCH) + 2) ** 2);

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    const meshes = [true, false].map((fine) => {
      const buffer = gl.createBuffer()!;
      const data = blades(fine);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
      return { buffer, corners: data.length / 7 };
    });
    this.bands = BANDS.map(({ fine }, i) => {
      const vao = gl.createVertexArray()!;
      const places = gl.createBuffer()!;
      const mesh = meshes[fine ? 0 : 1]!;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, mesh.buffer);
      for (const [at, n, from] of [[0, 3, 0], [1, 4, 3]] as const) {
        gl.enableVertexAttribArray(at);
        gl.vertexAttribPointer(at, n, gl.FLOAT, false, 28, from * 4);
      }
      gl.bindBuffer(gl.ARRAY_BUFFER, places);
      for (const [at, n, from] of [[2, 2, 0], [3, 4, 2], [4, 4, 6], [5, 1, 10]] as const) {
        gl.enableVertexAttribArray(at);
        gl.vertexAttribPointer(at, n, gl.FLOAT, false, INSTANCE * 4, from * 4);
        gl.vertexAttribDivisor(at, 1);
      }
      gl.bindVertexArray(null);
      const each = mesh.corners / TUFTS;
      // (Those that have thinned out by where the band begins aren't drawn at all.)
      const begins = i ? Math.max(0, BANDS[i - 1]!.to - PATCH) : 0;
      return { vao, places, corners: Math.min(TUFTS, Math.ceil(share(begins) * 1.12 * TUFTS)) * each, count: 0 };
    });
  }

  private patch(i: number, j: number): Float32Array {
    const key = `${i},${j}`;
    let p = this.patches.get(key);
    if (!p) {
      if (this.patches.size > 4000) this.patches.clear();
      const [x, z] = [i * PATCH, j * PATCH];
      p = new Float32Array([x, z, ...Array.from({ length: 9 }, (_, k) => groundAt(x + 2 * (k % 3), z + 2 * Math.floor(k / 3)))]);
      this.patches.set(key, p);
    }
    return p;
  }

  /** The patches the eye sees, by band; `planes`: its sides. */
  prepare(eye: { x: number; y: number; z: number }, planes: readonly Plane[]) {
    const gl = this.gl;
    const lists: Float32Array[][] = BANDS.map(() => []);
    const high = eye.y - groundAt(eye.x, eye.z);
    if (high < REACH)
      for (let i = Math.floor((eye.x - REACH) / PATCH); i <= (eye.x + REACH) / PATCH; i++)
        for (let j = Math.floor((eye.z - REACH) / PATCH); j <= (eye.z + REACH) / PATCH; j++) {
          const [dx, dz] = [(i + 0.5) * PATCH - eye.x, (j + 0.5) * PATCH - eye.z];
          const off = Math.hypot(dx, dz);
          if (off > REACH) continue;
          const p = this.patch(i, j);
          if (isSeen(planes, (i + 0.5) * PATCH, p[6]!, (j + 0.5) * PATCH, 4.2)) lists[BANDS.findIndex((b) => off - 0.7 * PATCH <= b.to)]?.push(p);
        }
    this.bands.forEach((b, k) => {
      b.count = lists[k]!.length;
      if (b.count === 0) return;
      const all = this.scratch.subarray(0, b.count * INSTANCE);
      lists[k]!.forEach((p, i) => all.set(p, i * INSTANCE));
      gl.bindBuffer(gl.ARRAY_BUFFER, b.places);
      gl.bufferData(gl.ARRAY_BUFFER, all, gl.DYNAMIC_DRAW);
    });
  }

  /** `within`, `beyond`: only the bands that have some so near, or farther, m. */
  draw(within = Infinity, beyond = 0) {
    this.bands.forEach((b, i) => {
      if (b.count === 0 || (i && BANDS[i - 1]!.to > within) || BANDS[i]!.to + PATCH < beyond) return;
      this.gl.bindVertexArray(b.vao);
      this.gl.drawArraysInstanced(this.gl.TRIANGLES, 0, b.corners, b.count);
    });
  }
}
