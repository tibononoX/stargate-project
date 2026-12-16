// The 3D world's rocks (make.ts) in the 3D model viewer (models/ModelViewer.tsx), on a canvas of its own: on the trees' disc of grass, in the trees' own light
// (trees/glTrees.ts PAINT), painted as Play in 3D paints them (paint.ts), their shadows cool on the ground. What lies on them by the ground they are on.
import { ROCK_COLORS, type Rock } from '@stargate/shared';
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { GL_ATTRIBUTES, releaseSurface, surfaceFor, type Surface } from '../../lib/glSurface.ts';
import type { Cover } from '../camera/cover.ts';
import { PAINT, viewMatrix, type TreeEye } from '../trees/glTrees.ts';
import { grainBlocks, grainTextures } from './grain.ts';
import { BALLS, BED, BROKEN, CORNER, FORMS, rockMesh, WORN, type Form, type Mesh } from './make.ts';
import { BEDS, GRAINS, GROWS, ROCK_GLSL } from './paint.ts';
import { FOOT_GLSL, sunkOf } from '../camera/foot.ts';

/** How far round a rock is, m, of its size (the viewer's `u_place.w`): its forms' balls' mean (make.ts BALLS, as Play in 3D's have them). */
const FOOT_RADIUS = (Object.values(BALLS).reduce((s, b) => s + b.radius, 0) / Object.values(BALLS).length).toFixed(3);

type V3 = readonly [number, number, number];
/** A rock to draw: which form, where its foot is (x, z, m), how big, turned so far (radians). */
export type Laid = { form: Form; at: readonly [number, number]; size: number; turn: number };
/** How deep one lies sunk, of its size (foot.ts sunkOf): its own by where it lies. */
const sunkHere = (r: Laid) => {
  const own = (((Math.sin(r.at[0] * 12.9898 + r.at[1] * 78.233) * 43758.5453) % 1) + 1) % 1;
  return sunkOf((WORN as readonly Form[]).includes(r.form) ? 'worn' : (BROKEN as readonly Form[]).includes(r.form) ? 'broken' : 'stone', BALLS[r.form].high, own);
};
/** The rocks' world and ground: its bedrock, its seed, the ground they lie on, whether snow lies. */
export type RockWorld = { rock: Rock; seed: number; on: Cover; snow: boolean };

/** Each ground's colour here, and its moss's. */
const GROUNDS: Record<Cover, V3> = {
  ice: [0.86, 0.9, 0.94], 'bare rock': [0.5, 0.48, 0.45], tundra: [0.5, 0.47, 0.31], taiga: [0.36, 0.4, 0.25], woods: [0.4, 0.46, 0.25],
  meadows: [0.446, 0.529, 0.281], steppe: [0.6, 0.56, 0.33], savanna: [0.66, 0.57, 0.3], jungle: [0.3, 0.42, 0.18], desert: [0.8, 0.66, 0.44],
  // (The biomes plan's new covers, their table's colours: camera/biomeKit.ts.)
  badlands: [0.59, 0.5, 0.41], 'high ground': [0.64, 0.59, 0.53], 'lava plain': [0.29, 0.27, 0.26], 'frost-broken stone': [0.54, 0.53, 0.52],
  'dried sea bed': [0.8, 0.77, 0.7], 'sand sea': [0.87, 0.73, 0.46], beach: [0.89, 0.83, 0.69],
  'polar desert': [0.44, 0.41, 0.36], 'cold desert': [0.59, 0.55, 0.47], 'tussock moor': [0.46, 0.43, 0.27],
  // (Phase 7: the mild coasts.)
  'evergreen forest': [0.34, 0.4, 0.24], mediterranean: [0.6, 0.56, 0.4], 'heath and moor': [0.42, 0.36, 0.3], 'temperate rainforest': [0.26, 0.34, 0.2],
  // (Phase 8: wet ground, black mud and what grows out of it.)
  marsh: [0.36, 0.42, 0.24], 'swamp forest': [0.22, 0.24, 0.17], bog: [0.38, 0.31, 0.2], mangrove: [0.3, 0.28, 0.22], 'salt marsh': [0.46, 0.47, 0.34], 'green ribbon': [0.4, 0.47, 0.25],
  'fresh lava': [0.12, 0.11, 0.115], 'old lava': [0.22, 0.22, 0.19],
};
const MOSS: V3 = [0.34, 0.42, 0.17];
const GROUND_REACH = 60;

const VS = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_own;
uniform mat4 u_view;
uniform int u_pass;
uniform vec3 u_sun;
uniform vec4 u_place;
uniform float u_turn;
out vec3 v_at; out vec3 v_out; out vec3 v_own; out vec3 v_world;
// (a_own: where it lies across its beds (make.ts BED), how light it is, how much of an edge.)
void main() {
  float c = cos(u_turn), s = sin(u_turn);
  mat3 spin = mat3(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
  v_at = a_at * u_place.w; v_out = a_out; v_own = vec3(a_own.x / ${BED} * u_place.w, a_own.yz);
  vec3 q = spin * v_at + u_place.xyz;
  v_world = q;
  if (u_pass == 1) { q.y = max(q.y, 0.0); q = vec3(q.x - u_sun.x / u_sun.y * q.y, 0.002, q.z - u_sun.z / u_sun.y * q.y); }
  gl_Position = u_view * vec4(q, 1.0);
}`;
const FS = `#version 300 es
precision highp float; precision highp int;
in vec3 v_at; in vec3 v_out; in vec3 v_own; in vec3 v_world;
uniform int u_pass; uniform vec3 u_sun; uniform vec4 u_place; uniform float u_turn; uniform vec3 u_stone; uniform vec3 u_moss; uniform vec3 u_ground; uniform vec3 u_grows; uniform float u_own; uniform float u_snow; uniform vec3 u_eye;
out vec4 o;
${PAINT}
${ROCK_GLSL}
${FOOT_GLSL}
// The ground here at a place of it (m): as the ground is painted (u_pass 2).
vec3 groundHere(vec3 p) { return mix(u_ground, vec3(0.92, 0.94, 0.96), u_snow) * (0.86 + 0.18 * rockRelief(p, 1.4).x + 0.1 * rockRelief(p, 6.0).x); }
void main() {
  // (Its shadow: what is over its ground alone casts one, what lies sunk under it none.)
  if (u_pass == 1) {
    if (v_world.y < 0.0) discard;
    o = vec4(0, 0, 0, 1);
    return;
  }
  if (u_pass == 2) {
    rockPx_ = length(fwidth(v_world)) * 0.7;
    vec3 g = groundHere(v_world);
    o = vec4(paint(g, vec3(0, 1, 0), 0.0, 1.0), 1.0);
    return;
  }
  float c = cos(u_turn), s = sin(u_turn);
  mat3 spin = mat3(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
  vec3 n = normalize(v_out);
  vec3 up = spin * n;
  vec3 col = rockPaint(v_at, n, v_own.x, u_stone, u_moss, vec4(u_grows, v_own.z), v_own.y, u_own, length(fwidth(v_at)) * 0.7, up.y, -up.z, v_at.y / u_place.w, rockCut(v_own.x, v_at));
  col = mix(col, vec3(0.93, 0.95, 0.97), u_snow * smoothstep(0.34, 0.6, up.y + 0.3 * (rockRelief(v_at, 7.0).x - 0.5)));
  // Its foot in its ground, as Play in 3D's (foot.ts): the ground's grain read where it is on the ground, under that place of it.
  rockPx_ = length(fwidth(v_world)) * 0.7;
  vec3 flat_ = vec3(v_world.x, 0.0, v_world.z);
  float foot = footShare(v_world.y, ${FOOT_RADIUS} * u_place.w, up.y, 0.6 * rockRelief(flat_, 9.0).x + 0.4 * rockRelief(flat_, 23.0).x - 0.5);
  col = mix(col, groundHere(flat_) / max(v_own.y, 0.4), foot);
  o = vec4(paint(col * v_own.y, spin * n, 0.0, v_own.y), 1.0);
}`;

type Part = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };

/** Its two shaders, for the test that each declares every uniform it reads (test/rocks.test.ts). */
export const ROCK_SHADERS = { vs: VS, fs: FS } as const;

export class RockRenderer {
  private readonly gl: WebGL2RenderingContext;
  private readonly ref: ProgramRef;
  private readonly ground: Part;
  private readonly parts = new Map<string, Part>();
  private readonly grain: readonly WebGLTexture[];

  static create(target: HTMLCanvasElement | Surface): RockRenderer | null {
    const surface = surfaceFor(target, { ...GL_ATTRIBUTES, alpha: false, antialias: true, depth: true, stencil: true });
    return surface && new RockRenderer(surface);
  }
  private constructor(private readonly surface: Surface) {
    this.gl = surface.gl;
    this.ref = requestProgram(this.gl, VS, FS);
    this.grain = grainTextures(this.gl, grainBlocks());
    const disc: number[] = [];
    for (let i = 0; i < 64; i++) for (const a of [null, i + 1, i]) disc.push(...(a === null ? [0, 0, 0] : [Math.cos((a / 64) * 2 * Math.PI) * GROUND_REACH, 0, Math.sin((a / 64) * 2 * Math.PI) * GROUND_REACH]), 0, 1, 0, 0, 1, 0);
    this.ground = this.upload({ corners: new Float32Array(disc), triangles: Uint16Array.from({ length: disc.length / CORNER }, (_, i) => i) });
  }
  get failed() {
    return this.ref.failed;
  }
  private upload({ corners, triangles }: Mesh): Part {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffers = [gl.createBuffer()!, gl.createBuffer()!];
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffers[0]!);
    gl.bufferData(gl.ARRAY_BUFFER, corners, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffers[1]!);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    for (let k = 0; k < 3; k++) {
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, 3, gl.FLOAT, false, CORNER * 4, k * 12);
    }
    gl.bindVertexArray(null);
    return { vao, buffers, count: triangles.length };
  }
  /** A form of that world, made the first time it is asked for. */
  private part({ rock, seed }: RockWorld, form: Form): Part {
    const key = `${rock} ${seed} ${form}`;
    let p = this.parts.get(key);
    if (!p) this.parts.set(key, (p = this.upload(rockMesh(rock, form, seed, 0))));
    return p;
  }
  /** How many triangles the forms of a world have, one by one. */
  trianglesOf = (world: RockWorld) => FORMS.map((f) => this.part(world, f).count / 3);

  /** Draws the rocks seen by `eye` on a stage so big (px), lit from `sun` (a way to it). */
  draw(rocks: readonly Laid[], world: RockWorld, eye: TreeEye, stage: { width: number; height: number }, dpr: number, sun: V3) {
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return;
    const { u } = program;
    const meshes = rocks.map((r) => this.part(world, r.form));
    this.surface.place(Math.round(stage.width * dpr), Math.round(stage.height * dpr), { x: 0, y: 0, w: stage.width, h: stage.height });
    this.surface.bind();
    const long = Math.hypot(...sun) || 1;
    const way: V3 = [sun[0] / long, sun[1] / long, sun[2] / long];
    gl.clearColor(0.72, 0.84, 0.95, 1);
    gl.clearStencil(0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.BLEND);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.useProgram(program.program);
    gl.uniformMatrix4fv(u.u_view!, false, viewMatrix(eye, stage));
    this.grain.forEach((t, k) => {
      gl.activeTexture(gl.TEXTURE0 + k);
      gl.bindTexture(gl.TEXTURE_3D, t);
    });
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_relief!, 0);
    gl.uniform1i(u.u_marks!, 1);
    gl.uniform3fv(u.u_sun!, way);
    gl.uniform3fv(u.u_eye!, eye.eye);
    const colour = ROCK_COLORS[world.rock];
    // (As the land has it, greyed by its weather, shared palette.ts; a little darker: the trees' light here is strong.)
    gl.uniform3fv(u.u_stone!, [1, 3, 5].map((i, k) => 0.88 * (0.35 * [0.546, 0.492, 0.435][k]! + (0.65 * parseInt(colour.slice(i, i + 2), 16)) / 255)));
    gl.uniform3fv(u.u_moss!, MOSS);
    gl.uniform3fv(u.u_ground!, GROUNDS[world.on]);
    const { moss, lichen, varnish } = GROWS[world.on];
    gl.uniform3f(u.u_grows!, moss, lichen, varnish);
    gl.uniform4fv(u.u_grain!, GRAINS[world.rock]);
    gl.uniform3fv(u.u_beds!, BEDS[world.rock]);
    gl.uniform1f(u.u_snow!, world.snow || world.on === 'ice' ? 1 : 0);
    const one = (part: Part, pass: number, r: Laid | null, own: number) => {
      gl.uniform1i(u.u_pass!, pass);
      // (Sunk in its ground as long lain there, as in Play in 3D: foot.ts SINK.)
      gl.uniform4f(u.u_place!, r ? r.at[0] : 0, r ? -sunkHere(r) * r.size : 0, r ? r.at[1] : 0, r ? r.size : 1);
      gl.uniform1f(u.u_turn!, r ? r.turn : 0);
      gl.uniform1f(u.u_own!, own);
      gl.bindVertexArray(part.vao);
      gl.drawElements(gl.TRIANGLES, part.count, gl.UNSIGNED_SHORT, 0);
    };
    one(this.ground, 2, null, 0);
    if (way[1] > 0.08) {
      gl.depthMask(false);
      gl.disable(gl.DEPTH_TEST);
      gl.enable(gl.STENCIL_TEST);
      gl.stencilFunc(gl.EQUAL, 0, 0xff);
      gl.stencilOp(gl.KEEP, gl.KEEP, gl.INCR);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ZERO, gl.CONSTANT_COLOR);
      gl.blendColor(0.45, 0.58, 0.78, 1);
      rocks.forEach((r, i) => one(meshes[i]!, 1, r, 0));
      gl.disable(gl.BLEND);
      gl.disable(gl.STENCIL_TEST);
      gl.enable(gl.DEPTH_TEST);
      gl.depthMask(true);
    }
    rocks.forEach((r, i) => one(meshes[i]!, 0, r, ((i * 0.618034) % 1) * 0.98 + 0.01));
    gl.bindVertexArray(null);
  }

  dispose() {
    for (const p of [this.ground, ...this.parts.values()]) [this.gl.deleteVertexArray(p.vao), ...p.buffers.map((b) => this.gl.deleteBuffer(b))];
    this.grain.forEach((t) => this.gl.deleteTexture(t));
    this.parts.clear();
    releaseSurface(this.surface);
  }
}
