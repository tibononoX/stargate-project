// What the trial's ground is at each place, for its pixels and its blades alike (GLSL), and its grass: a field of blades round the eye, patch by patch, fewer and
// wider the farther, bending in the wind and under whoever walks there. As land.ts has its woods. In metres.
import { seededRandom } from '@stargate/shared';
import { isSeen, type Plane } from './cull.ts';
import { HERE_GLSL } from './globeGlsl.ts';
import { LOOK_GLSL, look } from './look.ts';
import { GROUND_BLOCK, groundAt, groundPatch, groundVersion, WOODS, WOODS_COVER } from './land.ts';

export const TURF_GLSL = `
${LOOK_GLSL}
uint mix_(int x, int y, int n) { uint h = (uint(x) * 374761393u) ^ (uint(y) * 668265263u) ^ (uint(n) * 1274126177u); h = (h ^ (h >> 13)) * 1103515245u; return h ^ (h >> 16); }
float one(ivec2 i, int n) { return float(mix_(i.x, i.y, n)) / 4294967296.0; }
float same(vec2 p, int n) {
  // (One floor for the cell and the place in it: globeGlsl.ts same3.)
  vec2 cell = floor(p);
  ivec2 i = ivec2(cell);
  vec2 f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(one(i, n), one(i + ivec2(1, 0), n), f.x), mix(one(i + ivec2(0, 1), n), one(i + ivec2(1, 1), n), f.x), f.y);
}
// The woods, one pattern from space to the gate (the owner, 2026-12-10: the levels' seams; before, the near land's groves, the far land's broad woods
// and the planet's were three patterns, swapped one for the next as one came down): wooded country over some hundreds of metres (broadAt: woods
// where it is over 0.4, as the far land had them), groves and glades in it (38 and 15 m, as the near land had them), each lost, as it grows too small
// to see, into how much of the land it covers (WOODS_COVER, measured). px: a pixel's width there, m; soft: how gradual a wood's edge is. land.ts
// wood: the same, nothing lost.
float fades(float px, float size) { return smoothstep(0.22, 0.8, px / size); }
// (Of q, the planet's point there as a step from the eye's: look.ts, the same wherever the chart is centred.)
float broadAt(vec3 q, float px) { return mix(${look('broad', 'q')}, 0.5, fades(px, 420.0)) * 0.6 + mix(${look('broad2', 'q')}, 0.5, fades(px, 150.0)) * 0.4; }
float woodsAt(vec3 q, float px, float soft) {
  float t = ${WOODS.at.toFixed(2)} - ${WOODS.steep.toFixed(1)} * (broadAt(q, px) - ${WOODS.over.toFixed(2)});
  float close = ${look('close', 'q')} * 0.75 + mix(${look('close2', 'q')}, 0.5, fades(px, 15.0)) * 0.25;
  float share = mix(smoothstep(t - soft, t + soft, close), 1.0 - smoothstep(${WOODS_COVER[0]}, ${WOODS_COVER[1]}, t), fades(px, 38.0));
  // (Its country lost too, from very high: the share of all of it.)
  return mix(share, ${WOODS.mean.toFixed(2)}, fades(px, 420.0));
}
// Where the gate is on the chart (globe.ts origin: its middle while the chart is the gate's; far off else).
uniform vec2 u_gateAt;
float woodAt(vec3 q, vec2 p) { return smoothstep(24.0, 62.0, length(p - u_gateAt - vec2(0.0, 4.0))) * woodsAt(q, 0.0, ${WOODS.soft}); }
// How much grass grows there, how much of it is a wood's floor, how tall the grass is, how dry (q the planet's point, p the chart's).
vec4 turfAt(vec3 q, vec2 p) {
  vec2 g = p - u_gateAt;
  float off = length(g - vec2(0.0, 4.0));
  float wood = woodAt(q, p);
  float ragged = ${look('ragged', 'q')};
  // (Worn by those who came through, out of the gate and to the DHD.)
  float way = length(vec2(g.x + 0.6 * sin(g.y * 0.35), g.y - clamp(g.y, 0.5, 15.0)));
  way = min(way, 0.6 + length(g - vec2(-3.6, 5.9)));
  float worn = 1.0 - smoothstep(0.5, 2.3, way + 1.5 * (ragged - 0.5));
  float bare = smoothstep(0.66, 0.84, ${look('bare', 'q')} * 0.62 + ragged * 0.38);
  float grass = (1.0 - max(worn * 0.85, bare * 0.8)) * (1.0 - 0.8 * wood);
  float tall = (0.45 + 0.55 * smoothstep(0.35, 0.7, ${look('tall', 'q')})) * mix(0.62, 1.0, smoothstep(6.0, 20.0, off)) * (0.55 + 0.45 * grass);
  return vec4(grass, wood, tall, ${look('dry', 'q')} * 0.7 + ${look('dry2', 'q')} * 0.3);
}
vec3 grassAt(vec3 grass, float dry) { return grass * mix(vec3(0.78, 0.93, 0.8), vec3(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, dry)); }`;

/** A patch's side, m: two of the ground's triangles' (land.ts). */
export const PATCH = 4;
/** How far blades are drawn patch by patch, m, at most: farther, the far rings (`ringOf`) (detail.ts `grass`: never under `BANDS`' third and its patch). */
export const REACH = 56;
const TUFTS = 24 * PATCH * PATCH;
const BLADES = 4;
/** How much of the grass is there so far off (as the shader has it). */
const share = (off: number) => Math.max(0.1, Math.min(1, 1.25 - off / 22) * 0.9 + 0.1);

/** `round`: GLSL that has `round_` (glTrial.ts); null: only where it is. */
export const grassVs = (round: string | null) => `
// A corner of a blade: its tuft's place in the patch, its own turn; its side, how far up it, how late it thins out, its chance.
layout(location = 0) in vec3 a_root;
layout(location = 1) in vec4 a_blade;
// Its patch: where it is (x, z), how much wider its blades are (1 near, more in the far rings), how high its middle; the ground under it as
// land.ts groundPatch has it: from the patch's places to its triangles' grid (a matrix's columns), its corner's place on that grid, the grid's
// corners' heights round it, ${GROUND_BLOCK} by ${GROUND_BLOCK} (from a_g0.z on; a_g9.zw spare).
layout(location = 2) in vec4 a_patch;
layout(location = 3) in vec4 a_toGrid;
layout(location = 4) in vec4 a_g0;
layout(location = 5) in vec4 a_g1;
layout(location = 6) in vec4 a_g2;
layout(location = 7) in vec4 a_g3;
layout(location = 8) in vec4 a_g4;
layout(location = 9) in vec4 a_g5;
layout(location = 10) in vec4 a_g6;
layout(location = 11) in vec4 a_g7;
layout(location = 12) in vec4 a_g8;
layout(location = 13) in vec4 a_g9;
uniform vec3 u_grass;
uniform vec3 u_eyeAt;
uniform vec3 u_whoAt;
uniform vec4 u_wind;
// How far blades are drawn, m (detail.ts grass).
uniform float u_grassReach;
${HERE_GLSL}
// How much colder than its summer it is now at the chart's origin, °C (glTrial.ts seasonDrop).
uniform float u_drop;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out float v_thin;
${TURF_GLSL}
${round ?? ''}
void main() {
  // (A far ring's tufts are all one tuft of the mesh: each its own chance and turn, by where it is.)
  float far_ = step(1.01, a_patch.z);
  float w_ = mix(a_blade.w, fract(a_blade.w + one(ivec2(floor(a_patch.xy * 3.0)), 77)), far_);
  // (The ground under it, as its triangles lie: land.ts groundAt, each square of their grid cut along its main diagonal.)
  mat2 toGrid = mat2(a_toGrid);
  vec2 g = a_g0.xy + toGrid * a_root.xy;
  ivec2 c = clamp(ivec2(floor(g)), ivec2(0), ivec2(${GROUND_BLOCK - 2}));
  vec2 f = g - vec2(c);
  float h[38] = float[38](a_g0.z, a_g0.w, a_g1.x, a_g1.y, a_g1.z, a_g1.w, a_g2.x, a_g2.y, a_g2.z, a_g2.w, a_g3.x, a_g3.y, a_g3.z, a_g3.w, a_g4.x, a_g4.y, a_g4.z, a_g4.w, a_g5.x, a_g5.y, a_g5.z, a_g5.w, a_g6.x, a_g6.y, a_g6.z, a_g6.w, a_g7.x, a_g7.y, a_g7.z, a_g7.w, a_g8.x, a_g8.y, a_g8.z, a_g8.w, a_g9.x, a_g9.y, a_g9.z, a_g9.w);
  int k = c.y * ${GROUND_BLOCK} + c.x;
  float h00 = h[k];
  float h10 = h[k + 1];
  float h01 = h[k + ${GROUND_BLOCK}];
  float h11 = h[k + ${GROUND_BLOCK + 1}];
  vec2 rise = f.x >= f.y ? vec2(h10 - h00, h11 - h10) : vec2(h11 - h01, h01 - h00);
  float y = h00 + rise.x * f.x + rise.y * f.y;
  vec2 slope = transpose(toGrid) * rise;
  vec3 n = normalize(vec3(-slope.x, 1.0, -slope.y));
  vec2 p = a_patch.xy + a_root.xy;
  vec3 q_ = qAt(p);
  vec4 turf = turfAt(q_, p);
  float off = length(vec3(p.x, y, p.y) - u_eyeAt);
  float there = clamp(min(1.0, 1.25 - off / 22.0) * 0.9 + 0.1, 0.1, 1.0);
  // (As much grass as the gate's climate grows so high: land.ts grassyAt.)
  float shown = smoothstep(0.0, 0.12, there * 1.12 - a_blade.z) * (1.0 - smoothstep(u_grassReach - 16.0, u_grassReach - 3.0, off)) * smoothstep(0.0, 0.25, turf.x * grassyHere(y) * 1.2 - 0.12 - 0.85 * w_);
  // (None on bare rock or snow: the ground's own lines there, glTrial.ts linesAt; docs/LAND_UP_CLOSE_PLAN.md phase 1.)
  float rough_ = 260.0 * (${look('rough', 'q_')} - 0.5) + 120.0 * (${look('rough2', 'q_')} - 0.5);
  float bare_ = max(smoothstep(-12.0 * u_here.z, 12.0 * u_here.z, 4.0 - summerHere(y + rough_)), smoothstep(-0.01, 0.01, steepOver(n.y, y)));
  shown *= (1.0 - bare_) * (1.0 - smoothstep(-14.0 * u_here.z, 14.0 * u_here.z, -1.0 - summerHere(y + 0.7 * rough_ - 900.0 * max(0.0, 0.78 - n.y))));
  // (Nor under the season's snow: its summer less how much colder it is now, glTrial.ts seasonDrop, as the ground's, cover.ts.)
  shown *= 1.0 - smoothstep(-0.3, 0.3, -1.0 - (summerHere(y) - u_drop));
  float tall = (0.09 + 0.25 * turf.z) * (0.65 + 0.7 * fract(w_ * 7.3)) * shown;
  float wide = (0.011 + 0.007 * fract(w_ * 3.1)) / sqrt(there) * min(1.0, shown * 2.0) * a_patch.z;
  vec2 to = vec2(cos(a_root.z + 6.283 * w_ * far_), sin(a_root.z + 6.283 * w_ * far_));
  float up = a_blade.y;
  // (Gusts cross it: quick to bend, slow to let go.)
  float front = fract(dot(p + u_unrolled, u_wind.xy) * 0.045 - u_wind.w * 0.16 + 0.35 * ${look('gust', 'q_')});
  float gust = smoothstep(1.0, 0.86, front) * smoothstep(0.0, 0.86, front);
  vec2 lean = to * (0.25 + 0.5 * fract(w_ * 11.7)) + u_wind.xy * u_wind.z * (0.25 + gust + 0.08 * sin(u_wind.w * 5.0 + w_ * 40.0));
  // (Trodden down where someone stands.)
  vec2 from = p - u_whoAt.xz;
  float near = (1.0 - smoothstep(0.12, 0.5, length(from))) * step(abs(y - u_whoAt.y), 0.4);
  lean += normalize(from + 1e-3) * near * 1.6;
  float bend = up * up * tall;
  v_at = vec3(p.x, y - 0.01, p.y) + vec3(-to.y, 0.0, to.x) * a_blade.x * wide * (1.0 - up * 0.45) + vec3(lean.x * bend, up * tall * (1.0 - 0.22 * min(1.6, dot(lean, lean)) * up) * (1.0 - 0.5 * near), lean.y * bend);
  v_out = normalize(n + 0.25 * vec3(to.x, 0.0, to.y));
  vec3 own = grassAt(u_grass, turf.w + 0.5 * (fract(w_ * 5.7) - 0.5));
  v_color = own * mix(0.74, 1.26, up);
  // (Afar, as the ground under it.)
  v_color = mix(v_color, grassAt(u_grass, turf.w), smoothstep(20.0, u_grassReach - 6.0, off) * 0.8);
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

/** From near to far: how far each goes, m (the last as far as they are drawn: `reach`); whether its blades bend. */
const BANDS = [{ to: 11, fine: true }, { to: 20, fine: false }, { to: 32, fine: false }, { to: REACH, fine: false }] as const;
const bandTo = (i: number, reach: number) => (i === BANDS.length - 1 ? Math.max(BANDS[i - 1]!.to + PATCH, reach) : BANDS[i]!.to);
/** Each patch's numbers (grassVs: a_patch to a_g9). */
const INSTANCE = 48;
/** Its instance's attributes: location, size, where in it. */
const PLACES = [[2, 4, 0], [3, 4, 4], ...Array.from({ length: 10 }, (_, k) => [4 + k, 4, 8 + 4 * k] as const)] as const;
/**
 * Past the near grass (`REACH`), rings each twice as far out as the last, of cells twice as big (the owner, 2026-12-10: grass to 1 km): so many tufts a
 * cell, each where it is on the ground (`groundAt`), its blades wider by how much farther it is, as many cells to a ring, the same cost each. A cell's
 * tufts made once, a few cells a beat; a ring sent to the graphics card only as its cells change.
 */
const FAR_TUFTS = 40;
export const ringOf = (r: number) => ({ inner: REACH * 2 ** r, outer: REACH * 2 ** (r + 1), cell: 2 * PATCH * 2 ** r, wider: 1.5 * 2 ** r });
/** Cells made a beat, at most, ms. */
const FAR_MS = 3;

export class Turf {
  private gl: WebGL2RenderingContext;
  private bands: { vao: WebGLVertexArrayObject; places: WebGLBuffer; corners: number; count: number }[];
  private patches = new Map<string, Float32Array>();
  /** Patches read before the map's finest tiles under them came, and the version of its levels then. */
  private coarse = new Map<string, number>();
  private scratch = new Float32Array(INSTANCE * (2 * Math.ceil(REACH / PATCH) + 2) ** 2);
  /** How far they were drawn at the last `prepare`, m. */
  private reach = REACH;
  /** The far rings (`ringOf`): each its own instances; the cells' tufts made; which tuft of the plain mesh stands for them, its corners. */
  private rings: { vao: WebGLVertexArrayObject; places: WebGLBuffer; count: number; stamp: string }[] = [];
  private cells = new Map<string, Float32Array>();
  /**
   * How far the chart has moved along its own axes since it was the gate's (globe.ts origin.unrolled), m: its patches and cells are keyed by the
   * chart's places plus this, so that, as it moves, the grass stays where it is (the same grass all along one's way; anonymous, not the same for
   * whoever comes another way, as what stands is: cells.ts).
   */
  unrolled: readonly [number, number] = [0, 0];
  /** The chart moved (globe.ts recentre): what it holds moved as far (dx, dz, m), or, `fresh`, all of it made again (it went back to the gate's own). */
  moved(dx: number, dz: number, fresh: boolean) {
    if (fresh) [this.patches, this.coarse, this.cells].forEach((m) => m.clear());
    else {
      for (const p of this.patches.values()) [p[0], p[1]] = [p[0]! + dx, p[1]! + dz];
      for (const c of this.cells.values()) for (let t = 0; t < c.length; t += INSTANCE) [c[t], c[t + 1]] = [c[t]! + dx, c[t + 1]! + dz];
    }
    for (const ring of this.rings) ring.stamp = '';
  }
  private tuft = { first: 0, corners: 0, root: [0, 0] as [number, number], mesh: null as WebGLBuffer | null };

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    const meshes = [true, false].map((fine) => {
      const buffer = gl.createBuffer()!;
      const data = blades(fine);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
      // (A far tuft: the first of the plain mesh within its first ground cell, 2 m: its heights all its own.)
      if (!fine) {
        const each = data.length / 7 / TUFTS;
        const t = Array.from({ length: TUFTS }, (_, k) => k).find((k) => data[k * each * 7]! < 1.8 && data[k * each * 7 + 1]! < 1.8 && data[k * each * 7]! > 0.2 && data[k * each * 7 + 1]! > 0.2) ?? 0;
        this.tuft = { first: t * each, corners: each, root: [data[t * each * 7]!, data[t * each * 7 + 1]!], mesh: buffer };
      }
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
      for (const [at, n, from] of PLACES) {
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
    // (One read before the map's finest tile there came: read again once its levels have changed, land.ts groundPatch.)
    const coarse = this.coarse.get(key);
    if (coarse !== undefined && coarse !== groundVersion()) p = undefined;
    if (!p) {
      if (this.patches.size > 4000) [this.patches.clear(), this.coarse.clear()];
      const [x, z] = [i * PATCH - this.unrolled[0], j * PATCH - this.unrolled[1]];
      p = new Float32Array(INSTANCE);
      p.set([x, z, 1, groundAt(x + PATCH / 2, z + PATCH / 2)]);
      if (groundPatch(x, z, PATCH, p, 4)) this.coarse.delete(key);
      else this.coarse.set(key, groundVersion());
      this.patches.set(key, p);
    }
    return p;
  }

  /** A far ring's cell: its tufts, as instances (where the tuft's root lands, its heights all the ground's there, how much wider). */
  private cell(r: number, i: number, j: number): Float32Array {
    const key = `${r}:${i}:${j}`;
    let c = this.cells.get(key);
    if (c) return c;
    const { cell, wider } = ringOf(r);
    const random = seededRandom(Math.abs(Math.imul(i, 73856093) ^ Math.imul(j, 19349663) ^ Math.imul(r + 1, 83492791)) % 2147483647, 4);
    c = new Float32Array(FAR_TUFTS * INSTANCE);
    const [rx, rz] = this.tuft.root;
    for (let t = 0; t < FAR_TUFTS; t++) {
      const [x, z] = [(i + random()) * cell - this.unrolled[0], (j + random()) * cell - this.unrolled[1]];
      const y = groundAt(x, z);
      // (Its ground flat, all of it the ground's there: its grid nothing but its first corner.)
      c.set([x - rx, z - rz, wider * (0.8 + 0.4 * random()), y, 0, 0, 0, 0, 0, 0], t * INSTANCE);
      c.fill(y, t * INSTANCE + 10, (t + 1) * INSTANCE);
    }
    this.cells.set(key, c);
    return c;
  }

  /** The far rings round the eye, as far as `reach`: their cells made, a few a beat, the nearest first; each ring sent again as its cells change. */
  private prepareFar(eye: { x: number; z: number }, reach: number, on: boolean) {
    const gl = this.gl;
    const until = performance.now() + FAR_MS;
    for (let r = 0; ; r++) {
      const ring = ringOf(r);
      const shown = on && ring.inner < reach;
      if (!shown && r >= this.rings.length) break;
      if (r >= this.rings.length) {
        const vao = gl.createVertexArray()!;
        const places = gl.createBuffer()!;
        gl.bindVertexArray(vao);
        gl.bindBuffer(gl.ARRAY_BUFFER, this.tuft.mesh);
        for (const [at, n, from] of [[0, 3, 0], [1, 4, 3]] as const) {
          gl.enableVertexAttribArray(at);
          gl.vertexAttribPointer(at, n, gl.FLOAT, false, 28, from * 4);
        }
        gl.bindBuffer(gl.ARRAY_BUFFER, places);
        for (const [at, n, from] of PLACES) {
          gl.enableVertexAttribArray(at);
          gl.vertexAttribPointer(at, n, gl.FLOAT, false, INSTANCE * 4, from * 4);
          gl.vertexAttribDivisor(at, 1);
        }
        gl.bindVertexArray(null);
        this.rings.push({ vao, places, count: 0, stamp: '' });
      }
      const held = this.rings[r]!;
      if (!shown) {
        held.count = 0;
        held.stamp = '';
        continue;
      }
      const outer = Math.min(ring.outer, reach);
      const wanted: [number, number, number][] = [];
      const [ux, uz] = this.unrolled;
      for (let i = Math.floor((eye.x + ux - outer) / ring.cell); i <= (eye.x + ux + outer) / ring.cell; i++)
        for (let j = Math.floor((eye.z + uz - outer) / ring.cell); j <= (eye.z + uz + outer) / ring.cell; j++) {
          const off = Math.hypot((i + 0.5) * ring.cell - ux - eye.x, (j + 0.5) * ring.cell - uz - eye.z);
          // (Its cells' middles within the ring, or the ring's edge within them.)
          if (off + ring.cell * 0.71 >= ring.inner && off - ring.cell * 0.71 <= outer) wanted.push([i, j, off]);
        }
      wanted.sort((a, b) => a[2] - b[2]);
      const made = wanted.filter(([i, j]) => this.cells.has(`${r}:${i}:${j}`) || performance.now() < until).map(([i, j]) => this.cell(r, i, j));
      const stamp = `${Math.floor((eye.x + ux) / ring.cell)},${Math.floor((eye.z + uz) / ring.cell)},${made.length},${outer}`;
      if (stamp === held.stamp) continue;
      held.stamp = stamp;
      const all = new Float32Array(made.length * FAR_TUFTS * INSTANCE);
      made.forEach((c, k) => all.set(c, k * FAR_TUFTS * INSTANCE));
      gl.bindBuffer(gl.ARRAY_BUFFER, held.places);
      gl.bufferData(gl.ARRAY_BUFFER, all, gl.DYNAMIC_DRAW);
      held.count = made.length * FAR_TUFTS;
    }
    // (Let go once too many: those far behind are made again if one comes back.)
    if (this.cells.size > 40_000) this.cells.clear();
  }

  /** The patches the eye sees, by band; `planes`: its sides. */
  prepare(eye: { x: number; y: number; z: number }, planes: readonly Plane[], reach = REACH) {
    const gl = this.gl;
    this.reach = reach;
    const lists: Float32Array[][] = BANDS.map(() => []);
    const high = eye.y - groundAt(eye.x, eye.z);
    // (Room for every patch so far round: grown as it is set farther.)
    // (Patch by patch to `REACH` at most; past it, the far rings.)
    const near = Math.min(reach, REACH);
    const room = INSTANCE * (2 * Math.ceil(near / PATCH) + 2) ** 2;
    if (this.scratch.length < room) this.scratch = new Float32Array(room);
    this.prepareFar(eye, reach, high < reach && reach > REACH);
    const [ux, uz] = this.unrolled;
    if (high < reach)
      for (let i = Math.floor((eye.x + ux - near) / PATCH); i <= (eye.x + ux + near) / PATCH; i++)
        for (let j = Math.floor((eye.z + uz - near) / PATCH); j <= (eye.z + uz + near) / PATCH; j++) {
          const [dx, dz] = [(i + 0.5) * PATCH - ux - eye.x, (j + 0.5) * PATCH - uz - eye.z];
          const off = Math.hypot(dx, dz);
          if (off > near) continue;
          const p = this.patch(i, j);
          if (isSeen(planes, (i + 0.5) * PATCH - ux, p[3]!, (j + 0.5) * PATCH - uz, 4.2)) lists[BANDS.findIndex((_, b) => off - 0.7 * PATCH <= bandTo(b, near))]?.push(p);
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
      if (b.count === 0 || (i && BANDS[i - 1]!.to > within) || bandTo(i, Math.min(this.reach, REACH)) + PATCH < beyond) return;
      this.gl.bindVertexArray(b.vao);
      this.gl.drawArraysInstanced(this.gl.TRIANGLES, 0, b.corners, b.count);
    });
    this.rings.forEach((ring, r) => {
      const { inner, outer, cell } = ringOf(r);
      if (ring.count === 0 || inner - cell > within || Math.min(outer, this.reach) + cell < beyond) return;
      this.gl.bindVertexArray(ring.vao);
      this.gl.drawArraysInstanced(this.gl.TRIANGLES, this.tuft.first, this.tuft.corners, ring.count);
    });
  }
}
