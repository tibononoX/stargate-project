// A small moon drawn as the rock it is, in the scene's own light (docs/real-sky-plan/11 phase 3): its mesh (rock.ts rockMesh, coarse far off and fine near),
// in its body's own ways turned to the chart's, its ground's colours its own world's baked ground (maps/ground.ts, phase 1) where it is, else its mean;
// lit by its sun as its dust lights (Lommel and Seeliger's, as the sky's moons are: as bright to its rim), its planet's light on its dark side (planetshine),
// through the eye's curve as the land is (light.ts LAND_SEEN_GLSL). In the scene's context, as the puddle jumper is (glTrial.ts), its state left as found.
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { LAND_SEEN_GLSL } from './light.ts';
import type { Ground } from './maps/ground.ts';
import { rockMesh, type RockShape } from './rock.ts';

type V3 = readonly [number, number, number];

/** A rock as the scene draws it: its moon's id; its shape; its middle and its body's ways (its prime meridian, east, its axis) in the chart's; how far it reaches. */
export type RockView = { id: string; shape: RockShape; at: V3; rows: readonly [V3, V3, V3]; reach: number; sun: number };
/** Its light: the way to the sun in the chart's, its light as the land's is (exposed), its planet's on it (exposed), its ground (or its mean, linear). */
export type RockLight = { from: V3; direct: V3; shine: V3; ground: Ground | null; mean: V3 };
/** Where its ground's picture is bound (free of every other's: glSky360.ts 20 to 22, 25, 28 to 31; glTrial.ts 16, 19; glTerrain.ts 13 to 18; ships 28, 29). */
const ROCK_GROUND_UNIT = 26;
/** Drawn as the rock it is from so many pixels across; under, the sky's disc of it (glSky360.ts PLANETS: its ground, round), as small as that shows nothing else. */
export const ROCK_PX = 12;
/** Its fine mesh from so many pixels across (its coarse one, 10,242 corners, under). */
export const ROCK_FINE_PX = 400;

const VS = `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_n;
uniform mat4 u_see;
uniform mat3 u_turn;
uniform vec3 u_rel;
uniform float u_radius;
out vec3 v_n;
out vec3 v_body;
out vec3 v_toEye;
void main() {
  v_n = u_turn * a_n;
  v_body = a_at;
  v_toEye = -(u_rel + u_radius * (u_turn * a_at));
  gl_Position = u_see * vec4(a_at, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
${LAND_SEEN_GLSL}
uniform vec3 u_sun;
uniform vec3 u_direct;
uniform vec3 u_shine;
uniform vec3 u_mean;
uniform mat3 u_frame;
uniform float u_hasGround;
uniform float u_radius;
uniform mat3 u_turn;
uniform float u_fill[5];
uniform float u_young[5];
uniform float u_wear[5];
uniform float u_soft;
uniform mediump sampler2DArray u_ground;
in vec3 v_n;
in vec3 v_body;
in vec3 v_toEye;
out vec4 o;
// Which face of a cube a way is on and where (glSky360.ts cubeAt, globeMap.ts wayFace).
vec3 cubeAt(vec3 d) {
  vec3 a = abs(d);
  if (a.x >= a.y && a.x >= a.z) return d.x > 0.0 ? vec3(-d.z / a.x, -d.y / a.x, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 0.0) : vec3(d.z / a.x, -d.y / a.x, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 1.0);
  if (a.y >= a.z) return d.y > 0.0 ? vec3(d.x / a.y, d.z / a.y, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 2.0) : vec3(d.x / a.y, -d.z / a.y, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 3.0);
  return d.z > 0.0 ? vec3(d.x / a.z, -d.y / a.z, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 4.0) : vec3(-d.x / a.z, -d.y / a.z, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 5.0);
}
vec3 hash3(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return fract((p.xxy + p.yxx) * p.zyx);
}
// Its craters smaller than its mesh shows (rule 2.9, docs/terrain/2-geology.md), on its own ground (\`p\`: where it is, its radii: round there, not by their
// angle from its middle), in so many cells a radius (\`f\`): in a share of the cells (\`fill\`, as many as its surface's age makes) one, its middle anywhere
// in it, its size as small ones are many; a bowl a fifth of its diameter deep as made, a rim 0.036 of it, worn shallower by those that fell on it since
// (as many as are older than rays last: \`wear\`), flatter on ice (\`u_soft\`). How its ground slopes there (its height's gradient).
vec3 craters(vec3 p, float f, float fill, float wear) {
  vec3 x = p * f;
  vec3 cell = floor(x);
  vec3 slope = vec3(0.0);
  for (int i = -1; i <= 1; i++)
    for (int j = -1; j <= 1; j++)
      for (int k = -1; k <= 1; k++) {
        vec3 c = cell + vec3(i, j, k);
        vec3 h = hash3(c);
        if (h.z >= fill) continue;
        // (Within a cell of its middle all of it, rim and all: never cut where the cells meet.)
        vec3 mid = c + hash3(c + 17.0);
        float r = 0.1 + 0.39 * pow(h.x, 3.0);
        vec3 off = x - mid;
        float s = length(off) / r;
        if (s >= 2.0) continue;
        float worn = mix(1.0, 0.3 + 0.7 * pow(1.0 - hash3(c + 41.0).x, 2.0), wear);
        float deep = 0.4 * r * worn * u_soft, rim = 0.18 * deep;
        float dh = s < 1.0 ? 2.0 * deep * s + 6.0 * rim * pow(s, 5.0) : -18.0 * rim * (s - 1.0) * exp(-9.0 * (s - 1.0) * (s - 1.0));
        slope += dh / max(1e-4, length(off)) * off / r;
      }
  return slope;
}
// Its young craters of the same sizes (\`share\` of the cells, as many as made in the last billion years: rule 2.9, 2.11), on a lattice four times
// coarser, their rays reaching far: a bowl as made; its ejecta round it and a few thin rays out along seeded ways, to some three to nine of its radii,
// all brighter than the ground space has darkened (\`bright\`), the younger the more; each within a coarse cell of its middle, never cut where they meet.
vec3 young(vec3 p, float f, float share, out float bright) {
  vec3 x = p * f * 0.25;
  vec3 cell = floor(x);
  vec3 slope = vec3(0.0);
  bright = 0.0;
  for (int i = -1; i <= 1; i++)
    for (int j = -1; j <= 1; j++)
      for (int k = -1; k <= 1; k++) {
        vec3 c = cell + vec3(i, j, k);
        vec3 h = hash3(c + 7.0);
        if (h.z >= share) continue;
        vec3 mid = c + hash3(c + 29.0);
        float r = (0.1 + 0.39 * pow(h.x, 3.0)) * 0.25;
        vec3 off = x - mid;
        float d = length(off) / r;
        if (d * r >= 1.0) continue;
        float youth = h.y;
        if (d < 2.0) {
          float deep = 0.4 * r * u_soft, rim = 0.18 * deep;
          float dh = d < 1.0 ? 2.0 * deep * d + 6.0 * rim * pow(d, 5.0) : -18.0 * rim * (d - 1.0) * exp(-9.0 * (d - 1.0) * (d - 1.0));
          slope += dh / max(1e-4, length(off)) * off / r;
        }
        bright = max(bright, youth * (1.0 - smoothstep(0.8, 2.2, d)));
        // (Its rays, in the ground's own plane round it.)
        vec3 up = normalize(mid);
        vec3 t1 = normalize(cross(up, hash3(c + 3.0) - 0.5));
        vec3 t2 = cross(up, t1);
        float a = atan(dot(off, t2), dot(off, t1));
        float rays = 0.0;
        for (int q = 0; q < 7; q++) {
          vec3 hr = hash3(c + float(q) * 13.0 + 101.0);
          float da = a - 6.2831853 * hr.x;
          da -= 6.2831853 * floor(da / 6.2831853 + 0.5);
          if (abs(da) > 1.5) continue;
          float side = d * sin(abs(da));
          float far = min(3.0 + 6.0 * hr.y, 0.98 / r);
          rays = max(rays, exp(-side * side / (0.06 + 0.03 * d)) * (1.0 - smoothstep(0.3 * far, far, d)) * smoothstep(1.0, 1.8, d));
        }
        bright = max(bright, 0.8 * youth * rays);
      }
  return slope;
}
void main() {
  vec3 n = normalize(v_n);
  vec3 p = normalize(v_body);
  // (Its ground where it is, its own world's, else its mean: what it reflects, linear.)
  vec3 g = u_hasGround > 0.5 ? texture(u_ground, cubeAt(normalize(u_frame * p))).rgb : u_mean;
  // (Its relief finer than its mesh, by the light alone, never by moving it (docs/LOOK_RULES.md): its craters in five sizes, from twelve cells to its
  // radius, each next four times finer, each gone as its cells come under a few pixels across.)
  float foot = length(fwidth(v_body));
  vec3 slope = vec3(0.0);
  float bright = 0.0;
  for (int o = 0; o < 5; o++) {
    float f = 12.0 * pow(4.0, float(o));
    float shows = 1.0 - smoothstep(0.08, 0.25, foot * f);
    if (shows <= 0.0) break;
    float b;
    slope += shows * (craters(v_body, f, u_fill[o], u_wear[o]) + young(v_body, f, u_young[o], b));
    bright = max(bright, shows * b);
  }
  // (Only what slopes across its ground there: its own way out of it, in its body's ways, tilted so.)
  vec3 nb = transpose(u_turn) * n;
  vec3 across = slope - dot(slope, nb) * nb;
  vec3 lit_n = normalize(n - u_turn * across);
  g *= 1.0 + 0.6 * bright;
  float mu0 = dot(lit_n, u_sun);
  float mu = max(dot(lit_n, normalize(v_toEye)), 0.05);
  // (Its dust as the Moon's: as bright to its rim, Lommel and Seeliger's; no light where its shape turns from the sun, whatever its craters' slopes.)
  float lit = mu0 > 0.0 && dot(n, u_sun) > -0.05 ? 2.0 * mu0 / (mu0 + mu) : 0.0;
  o = vec4(asSeen(g * (u_direct * lit + u_shine)), 1.0);
}`;

type Mesh = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };

export class RockRenderer {
  private readonly ref: ProgramRef;
  /** Each rock's meshes, coarse and fine, by its moon's id and their level; its ground's picture, the last drawn's. */
  private meshes = new Map<string, Mesh>();
  private ground: { of: Ground; tex: WebGLTexture } | null = null;

  constructor(private readonly gl: WebGL2RenderingContext) {
    this.ref = requestProgram(gl, VS, FS);
  }

  /** Its mesh at so fine a level, made the first time it is asked for. */
  private mesh(r: RockView, level: number): Mesh {
    const key = `${r.id}:${level}`;
    let m = this.meshes.get(key);
    if (m) return m;
    const gl = this.gl;
    const { at, normal, index } = rockMesh(r.shape, level);
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    const buffers = [at, normal].map((data, k) => {
      const b = gl.createBuffer()!;
      gl.bindBuffer(gl.ARRAY_BUFFER, b);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, 3, gl.FLOAT, false, 0, 0);
      return b;
    });
    const ib = gl.createBuffer()!;
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, index, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    m = { vao, buffers: [...buffers, ib], count: index.length };
    this.meshes.set(key, m);
    return m;
  }

  /** Its ground's six faces on the card (its largest level down), the last asked for kept. */
  private groundTex(g: Ground): WebGLTexture {
    const gl = this.gl;
    if (this.ground?.of === g) return this.ground.tex;
    if (this.ground) gl.deleteTexture(this.ground.tex);
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0 + ROCK_GROUND_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex);
    const levels = g.faces[0]!.length;
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, levels, gl.SRGB8_ALPHA8, g.side, g.side, 6);
    g.faces.forEach((mips, f) => mips.forEach((texels, level) => gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, level, 0, 0, f, g.side >> level, g.side >> level, 1, gl.RGBA, gl.UNSIGNED_BYTE, texels)));
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.activeTexture(gl.TEXTURE0);
    this.ground = { of: g, tex };
    return tex;
  }

  /**
   * It drawn by `see` (the chart's to the window, column by column, doubles), seen from `eye` (the chart's), so many pixels across (`px`: its fine mesh
   * from ROCK_FINE_PX), in `light`. The scene's depth as it is set (its range the caller's).
   */
  draw(see: readonly number[], r: RockView, eye: V3, px: number, light: RockLight): void {
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return;
    const mesh = this.mesh(r, px >= ROCK_FINE_PX ? 6 : 5);
    const R = r.shape.radius;
    // (Its body's ways and radii to the chart's, then the chart's to the window: worked out in doubles, sent as singles.)
    const model = [...r.rows[0].map((c) => c * R), 0, ...r.rows[1].map((c) => c * R), 0, ...r.rows[2].map((c) => c * R), 0, ...r.at, 1];
    const m = new Float32Array(16);
    for (let c = 0; c < 4; c++) for (let row = 0; row < 4; row++) m[c * 4 + row] = [0, 1, 2, 3].reduce((s, k) => s + see[k * 4 + row]! * model[c * 4 + k]!, 0);
    const u = program.u;
    gl.useProgram(program.program);
    gl.uniformMatrix4fv(u.u_see!, false, m);
    gl.uniformMatrix3fv(u.u_turn!, false, [...r.rows[0], ...r.rows[1], ...r.rows[2]]);
    gl.uniform3f(u.u_rel!, r.at[0] - eye[0], r.at[1] - eye[1], r.at[2] - eye[2]);
    gl.uniform1f(u.u_radius!, R);
    // (Its finer craters by its surface, rock.ts rockShape `fine`.)
    gl.uniform1fv(u.u_fill!, r.shape.fine.fill);
    gl.uniform1fv(u.u_young!, r.shape.fine.young);
    gl.uniform1fv(u.u_wear!, r.shape.fine.wear);
    gl.uniform1f(u.u_soft!, r.shape.surface.ice ? 0.7 : 1);
    gl.uniform3fv(u.u_sun!, light.from);
    gl.uniform3fv(u.u_direct!, light.direct.map((c) => c * r.sun));
    gl.uniform3fv(u.u_shine!, light.shine);
    gl.uniform3fv(u.u_mean!, light.mean);
    const g = light.ground;
    gl.uniform1f(u.u_hasGround!, g ? 1 : 0);
    gl.uniformMatrix3fv(u.u_frame!, false, g ? g.frame.slice(0, 9) : [1, 0, 0, 0, 1, 0, 0, 0, 1]);
    gl.activeTexture(gl.TEXTURE0 + ROCK_GROUND_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, g ? this.groundTex(g) : null);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_ground!, ROCK_GROUND_UNIT);
    const [cull, blend] = [gl.isEnabled(gl.CULL_FACE), gl.isEnabled(gl.BLEND)];
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.BLEND);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.bindVertexArray(mesh.vao);
    gl.drawElements(gl.TRIANGLES, mesh.count, gl.UNSIGNED_INT, 0);
    gl.bindVertexArray(null);
    if (cull) gl.enable(gl.CULL_FACE);
    if (blend) gl.enable(gl.BLEND);
  }

  /** Every rock's mesh let go but those still drawn (`keep`: their ids). */
  keepOnly(keep: ReadonlySet<string>): void {
    for (const [key, m] of this.meshes) {
      if (keep.has(key.slice(0, key.lastIndexOf(':')))) continue;
      this.gl.deleteVertexArray(m.vao);
      for (const b of m.buffers) this.gl.deleteBuffer(b);
      this.meshes.delete(key);
    }
  }
}
