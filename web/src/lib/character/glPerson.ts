// The characters drawn by the graphics card (WebGL2 only, docs/CHARACTER_PLAN.md): a model (lib/character/rig/model.ts)
// where its joints are, seen from where the platform is seen from (lib/character/ground.ts), flat and crisp as the scene:
// each colour in a few even tones (lit, shaded, deep in a crease), crisp lines between them and between its colours; a
// clean glint on leather, metal and eyes; a thin edge of the sky's light on the side away from the sun, so that he
// stands out from what is behind him. What stands between him and the eye (the platform or the ramp, when he is beside
// it) hides him: drawn first for its depth, and for the soft shade he makes under him, which lies on whatever is there:
// the ground, a tread, the landing (his shadow under the sun is lib/character/glShadow.ts's). The gate lights him too
// (lib/gateShine.ts): the event horizon along his edges as he stands before it, the lit chevrons beside them.
// A layer of the scene's canvas (lib/glCompositor.ts), no bigger than he is, drawn again only when he moves or his
// light changes; antialiased by multisampling.
import { isBehind, scaleAt, seen, type Cover, type Eye, type Place } from './ground.ts';
import { MOST_JOINTS, STRIDE, carried, type Model } from './rig/model.ts';
import type { V3 } from './rig/math.ts';
import { sided } from './rig/skeleton.ts';
import type { Glow } from '../gateShine.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from '../gl3d.ts';
import { requestProgram, type Program, type ProgramRef } from '../glProgram.ts';
import { RING_METRES } from '../mount.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from '../glSurface.ts';

/**
 * His light: the hour's (each channel 0 to 1), where it comes from, how dark his shaded side is (a share of the lit one),
 * the air in front of him, the gate's lights on him, how deep the shade under him is (less where the sun casts a shadow).
 */
export type CharacterLight = { light: V3; from: V3; shade: V3; veil: { color: V3; amount: number } | null; glows: readonly [Glow, Glow]; under: number };

/** How dark his shade is under his soles. */
const SHADE = 0.62;

/** GLSL: a point of a model (or a way, its last 0) where its joints carry it. */
export const SKIN_GLSL = `uniform vec4 u_bones[${MOST_JOINTS * 3}];
vec3 carry(uint b, vec4 p) { int i = int(b) * 3; return vec3(dot(u_bones[i], p), dot(u_bones[i + 1], p), dot(u_bones[i + 2], p)); }
vec3 skinned(vec4 p) {
  vec3 at = carry(a_joints.x, p) * a_shares.x;
  if (a_shares.y > 0.0) at += carry(a_joints.y, p) * a_shares.y;
  if (a_shares.z > 0.0) at += carry(a_joints.z, p) * a_shares.z;
  if (a_shares.w > 0.0) at += carry(a_joints.w, p) * a_shares.w;
  return at;
}`;
/** A model's corners, as every program that draws them has them. */
export const MODEL_GLSL = `layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
layout(location = 3) in vec4 a_paint;
layout(location = 4) in vec2 a_look;
layout(location = 5) in uvec4 a_joints;
layout(location = 6) in vec4 a_shares;`;

const VS = `#version 300 es
${MODEL_GLSL}
${SKIN_GLSL}
${EYE_GLSL}
out vec3 v_out;
out vec3 v_color;
out vec4 v_paint;
out vec2 v_look;
out vec3 v_at;
void main() {
  v_at = skinned(vec4(a_at, 1.0));
  v_out = skinned(vec4(a_out, 0.0));
  v_color = a_color;
  v_paint = a_paint;
  v_look = a_look;
  gl_Position = seen(v_at);
}`;

/** GLSL: how much shows of something at (x, z): none past the gate's plane when its event horizon or its iris fills it (`u_filled`), as far as the ring goes at his feet. */
export const GATE_GLSL = `uniform float u_filled;
float before(float x, float z) {
  float edge = clamp(z / max(fwidth(z), 1e-5) + 0.5, 0.0, 1.0);
  return u_filled > 0.5 && abs(x) < ${(RING_METRES * 0.407).toFixed(2)} ? edge : 1.0;
}`;

const FS = `#version 300 es
precision highp float;
in vec3 v_out;
in vec3 v_color;
in vec4 v_paint;
in vec2 v_look;
in vec3 v_at;
${GATE_GLSL}
uniform vec3 u_light;
uniform vec3 u_shade;
uniform vec3 u_from;
uniform vec4 u_veil;
// Where the eye is.
uniform vec3 u_seen;
// The gate's lights on him: the way to each, how far round him it reaches; its colour.
uniform vec4 u_glowFrom[2];
uniform vec3 u_glow[2];
out vec4 o;
float tone(float lit) {
  float edge = clamp(fwidth(lit) * 0.7, 0.002, 0.5);
  return smoothstep(-edge, edge, lit);
}
void main() {
  float shown = before(v_at.x, v_at.z);
  vec3 n = normalize(v_out);
  vec3 eye = normalize(u_seen - v_at);
  vec3 own = mix(v_paint.rgb, v_color, tone(v_paint.w - 0.5));
  float dark = v_look.x;
  float facing = dot(n, u_from);
  // Four even tones: shaded, half lit, lit, and what faces the light.
  float seen_ = facing - 0.7 * dark;
  float lit = 0.5 * tone(seen_ + 0.02) + 0.5 * tone(seen_ - 0.3);
  float high = tone(seen_ - 0.8);
  // Deep in a crease, where neither the sun nor the sky comes.
  float deep = tone(dark - 0.62 - 0.2 * facing);
  float gloss = v_look.y;
  // (Skin in the shade stays warm: light comes through it.)
  vec3 shade = u_shade * (abs(gloss - 0.15) < 0.05 ? vec3(1.14, 0.98, 0.9) : vec3(1.0));
  vec3 light = mix(shade * (1.0 - 0.3 * deep), u_light * (1.0 + 0.07 * high), lit * (1.0 - 0.45 * deep));
  // The sky's edge of light on his shaded side; none from under.
  float rim = 1.0 - dot(n, eye);
  light += (u_light - u_shade) * 0.55 * (1.0 - lit) * tone(rim - 0.62 - 0.35 * dark + min(0.0, n.y * 0.5 + 0.1)) * (1.0 - deep);
  vec3 c = own * light;
  // Glints: the eye's, metal's, leather's, hair's, hardly skin's; crisp, smaller and stronger the more it shines.
  vec3 half_ = normalize(u_from + eye);
  float glint = tone(dot(n, half_) - mix(0.93, 0.972, gloss)) * smoothstep(0.1, 0.9, gloss) * (1.0 - dark) * step(0.0, facing + 0.15);
  c += (own * 0.9 + 0.12 + 0.5 * step(0.9, gloss)) * u_light * glint * 0.6;
  // (Half of it in its own colour, as on the land.)
  vec3 grey = mix(own, vec3(dot(own, vec3(0.3, 0.6, 0.1)) + 0.05), 0.5);
  c += grey * u_glow[0] * (0.2 + 1.7 * tone(dot(n, u_glowFrom[0].xyz) - 0.5 * dark + u_glowFrom[0].w));
  c += grey * u_glow[1] * (0.14 + 1.2 * tone(dot(n, u_glowFrom[1].xyz) - 0.5 * dark + u_glowFrom[1].w));
  if (shown <= 0.0) discard;
  o = vec4(mix(min(c, vec3(1.0)), u_veil.rgb, u_veil.a), 1.0) * shown;
}`;

// The shade under him on the ground and the platform: the sky he keeps from it, most right under his soles, thinner as
// a foot or he himself is higher over it; soft, with no edge, gone SHADE_REACH m from him; hardly any on what stands
// upright (the steps' risers).
const SHADE_REACH = 0.66;
const SHADE_VS = `#version 300 es
layout(location = 0) in vec4 a_at;
${EYE_GLSL}
out vec4 v_at;
void main() {
  v_at = a_at;
  gl_Position = seen(a_at.xyz);
}`;
const SHADE_FS = `#version 300 es
precision highp float;
in vec4 v_at;
// Each sole's middle; the way it points and its length's share; his middle.
uniform vec3 u_soles[2];
uniform vec2 u_ways[2];
uniform vec3 u_body;
uniform float u_strength;
${GATE_GLSL}
out vec4 o;
void main() {
  float shown = before(v_at.x, v_at.z);
  float s = 0.0;
  for (int i = 0; i < 2; i++) {
    vec2 d = v_at.xz - u_soles[i].xz;
    vec2 a = vec2(dot(d, u_ways[i]) / 0.34, dot(d, vec2(u_ways[i].y, -u_ways[i].x)) / 0.19);
    float near = max(0.0, 1.0 - dot(a, a));
    float up = max(0.0, u_soles[i].y - v_at.y);
    s += 0.9 * near * near * max(0.0, 1.0 - up * 7.0) * step(v_at.y, u_soles[i].y + 0.1);
  }
  vec2 b = (v_at.xz - u_body.xz) / ${SHADE_REACH.toFixed(2)};
  float near = max(0.0, 1.0 - dot(b, b));
  float over = max(0.0, u_body.y - v_at.y - 0.95);
  s += 0.5 * near * near * near / (1.0 + 2.2 * over);
  o = vec4(0.0, 0.0, 0.0, shown * u_strength * v_at.w * (1.0 - exp(-s)));
}`;

/** Those of one planet lie over the land in front of the gate (`data-gl-z` 3), the nearest last; those behind it, under it (2), over the land there. */
export const orderOf = (p: Place) => (isBehind(p) ? 1 : 3.1) + (Math.round(p.z * 20) / 20 + 5) * 0.005;

/** A model on the card: one for all of a canvas. */
const bodies = new WeakMap<WebGL2RenderingContext, Map<Model, Buffers>>();
export function bodyOn(gl: WebGL2RenderingContext, model: Model): Buffers {
  const here = bodies.get(gl) ?? new Map<Model, Buffers>();
  bodies.set(gl, here);
  const had = here.get(model);
  if (had) return had;
  const vao = gl.createVertexArray()!;
  gl.bindVertexArray(vao);
  const vertices = gl.createBuffer()!;
  gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
  gl.bufferData(gl.ARRAY_BUFFER, model.corners, gl.STATIC_DRAW);
  const indices = gl.createBuffer()!;
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, indices);
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, model.triangles, gl.STATIC_DRAW);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, STRIDE, 0);
  gl.vertexAttribPointer(1, 3, gl.BYTE, true, STRIDE, 12);
  gl.vertexAttribPointer(2, 3, gl.UNSIGNED_BYTE, true, STRIDE, 16);
  gl.vertexAttribPointer(3, 4, gl.UNSIGNED_BYTE, true, STRIDE, 20);
  gl.vertexAttribPointer(4, 2, gl.UNSIGNED_BYTE, true, STRIDE, 24);
  gl.vertexAttribIPointer(5, 4, gl.UNSIGNED_BYTE, STRIDE, 28);
  gl.vertexAttribPointer(6, 4, gl.UNSIGNED_BYTE, true, STRIDE, 32);
  for (let i = 0; i < 7; i++) gl.enableVertexAttribArray(i);
  gl.bindVertexArray(null);
  const made = { vao, vertices, indices, count: model.triangles.length };
  here.set(model, made);
  return made;
}
/** What of a model is drawn, `without` some of its parts (by name): as few draws as it takes. */
const runs = new WeakMap<Model, Map<string, [number, number][]>>();
export function runsOf(model: Model, without: readonly string[] = []): [number, number][] {
  const of = runs.get(model) ?? new Map<string, [number, number][]>();
  runs.set(model, of);
  const key = without.join();
  let list = of.get(key);
  if (!list) {
    list = [];
    for (const p of model.parts) {
      if (without.includes(p.name)) continue;
      const last = list.at(-1);
      if (last && last[0] + last[1] === p.from) last[1] += p.count;
      else list.push([p.from, p.count]);
    }
    of.set(key, list);
  }
  return list;
}
export function drawModel(gl: WebGL2RenderingContext, model: Model, without?: readonly string[]) {
  gl.bindVertexArray(bodyOn(gl, model).vao);
  const wide = model.triangles.BYTES_PER_ELEMENT === 4;
  for (const [from, count] of runsOf(model, without)) gl.drawElements(gl.TRIANGLES, count, wide ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT, from * model.triangles.BYTES_PER_ELEMENT);
}

/** The layer's sizes go in steps, px, and it only shrinks when it is this many too big: made again only now and then. */
const SIZES = 128;
const SLACK = 3;

/** A layer's side, px, for what is `v` px long in it: in steps, the last one kept if it will do. */
export function stepped(v: number, dpr: number, last = 0): number {
  const steps = Math.max(1, Math.ceil((v * dpr + 2) / SIZES));
  const had = Math.round((last * dpr) / SIZES);
  return ((had >= steps && had <= steps + SLACK ? had : steps) * SIZES) / dpr;
}

/** The joint of a model a bone turns. */
export const nodeOf = (model: Model, bone: number) => model.nodes.findIndex((n) => n.by === bone);
/** Where his hips are. */
export const middleOf = (model: Model, skin: Float32Array) => carried(skin, nodeOf(model, 0), model.nodes[nodeOf(model, 0)]!.at);

/** The layer's box round him, scene px on the screen's pixels, what of him is in the view; `was`: its last size, kept if it will do. */
export function boxOf(model: Model, skin: Float32Array, ground: Place, eye: Eye, view: { width: number; height: number }, dpr: number, was?: { w: number; h: number }): Rect {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const { node, at: point, r } of model.rounds) {
    const [x, y, z] = carried(skin, node, point);
    const k = scaleAt(eye, Math.min(eye.distance - 0.5, z + r / 2));
    const at = seen(eye, { x, y, z });
    x0 = Math.min(x0, at.x - r * k);
    x1 = Math.max(x1, at.x + r * k);
    y0 = Math.min(y0, at.y - r * k);
    y1 = Math.max(y1, at.y + r * k);
  }
  // His shade, on the ground round him.
  const [hx, , hz] = middleOf(model, skin);
  for (const dz of [-SHADE_REACH, SHADE_REACH]) {
    const z = Math.min(eye.distance - 0.5, hz + dz);
    for (const dx of [-SHADE_REACH, SHADE_REACH]) {
      const at = seen(eye, { x: hx + dx, y: ground.y, z });
      x0 = Math.min(x0, at.x);
      x1 = Math.max(x1, at.x);
      y1 = Math.max(y1, at.y);
    }
  }
  x0 = Math.max(0, x0);
  y0 = Math.max(0, y0);
  x1 = Math.min(view.width, x1);
  y1 = Math.min(view.height, y1);
  const snap = (v: number) => Math.floor(v * dpr) / dpr;
  return { x: snap(x0), y: snap(y0), w: stepped(x1 - x0, dpr, was?.w), h: stepped(y1 - y0, dpr, was?.h) };
}

/** A piece of ground about him, level, as far as his shade goes. */
function groundPiece(at: Place): Float32Array {
  const y = at.y - 0.012;
  const r = SHADE_REACH + 0.3;
  return new Float32Array([at.x - r, y, at.z - r, 1, at.x + r, y, at.z - r, 1, at.x - r, y, at.z + r, 1, at.x + r, y, at.z + r, 1]);
}

/** Each sole: its heel's end, its toes', on the ground when he stands on it. */
export function solesOf(model: Model, skin: Float32Array): [V3, V3][] {
  return ([0, 1] as const).map((side) => {
    const node = nodeOf(model, sided('Foot', side));
    const [x, , z] = model.nodes[node]!.at;
    return [carried(skin, node, [x, 0, z - 0.07 * model.size]), carried(skin, node, [x, 0, z + 0.2 * model.size])];
  });
}

export type Drawn = { model: Model; skin: Float32Array; without?: readonly string[]; /** Nobody in it (boots): only its soles shade the ground. */ bare?: boolean; ground: Place; eye: Eye; view: { width: number; height: number }; dpr: number; cover: Cover | null; light: CharacterLight; filled: boolean };

export class PersonRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private shade: ProgramRef;
  private ground: { vao: WebGLVertexArrayObject; vertices: WebGLBuffer } | null = null;
  private around: Buffers | null = null;
  private cover: Cover | null = null;
  private samples: Samples;
  private hidden = false;

  static create(target: HTMLCanvasElement | Surface): PersonRenderer | null {
    const surface = surfaceFor(target);
    return surface && new PersonRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    this.ref = requestProgram(this.gl, VS, FS);
    this.shade = requestProgram(this.gl, SHADE_VS, SHADE_FS);
  }

  get failed() {
    return this.ref.failed || this.shade.failed;
  }

  /** Draws him, and his shade on the ground (at `ground`, under him), `filled` the gate hiding what of him is past it; false while his programs are still compiling. */
  draw(frame: Drawn): boolean {
    const gl = this.gl;
    const program = this.ref.get();
    const shade = this.shade.get();
    if (!program || !shade || gl.isContextLost()) return false;
    if (this.cover !== frame.cover) {
      freeMesh(gl, this.around);
      this.around = frame.cover && uploadMesh(gl, frame.cover, [[0, 4, 0]], 4);
      this.cover = frame.cover;
    }
    const { eye, light } = frame;
    const box = boxOf(frame.model, frame.skin, frame.ground, eye, frame.view, frame.dpr, this.surface.box);
    const w = Math.max(1, Math.round(box.w * frame.dpr));
    const h = Math.max(1, Math.round(box.h * frame.dpr));
    this.hidden = false;
    this.surface.place(w, h, box);
    this.surface.order?.(orderOf(frame.ground));
    // (Behind the gate it is the gate's own layer that hides him.)
    const filled = frame.filled && !isBehind(frame.ground);
    this.samples.begin(w, h);
    // (The air in front of it veils it, as it does him.)
    this.drawShade(frame, shade, box, light.under * SHADE * (1 - (light.veil?.amount ?? 0)), filled);
    gl.useProgram(program.program);
    const u = program.u;
    gl.uniform4fv(u.u_bones!, frame.skin);
    setEye(gl, program, eye, box);
    gl.uniform3f(u.u_seen!, 0, eye.eye, eye.distance);
    gl.uniform1f(u.u_filled!, filled ? 1 : 0);
    gl.uniform3fv(u.u_light!, light.light as unknown as number[]);
    gl.uniform3fv(u.u_shade!, light.shade as unknown as number[]);
    gl.uniform3fv(u.u_from!, light.from as unknown as number[]);
    gl.uniform4fv(u.u_glowFrom!, light.glows.flatMap((l) => [...l.from, l.round]));
    gl.uniform3fv(u.u_glow!, light.glows.flatMap((l) => l.color));
    const veil = light.veil;
    gl.uniform4f(u.u_veil!, veil?.color[0] ?? 0, veil?.color[1] ?? 0, veil?.color[2] ?? 0, veil?.amount ?? 0);
    drawModel(gl, frame.model, frame.without);
    this.samples.end(this.surface);
    return true;
  }

  /** His shade on what is under him; the depth of what can hide him with it (the ground's is left out: nothing of him is under it). */
  private drawShade({ model, skin, bare, ground, eye }: Drawn, program: Program, box: Rect, strength: number, filled: boolean) {
    const gl = this.gl;
    const u = program.u;
    gl.useProgram(program.program);
    setEye(gl, program, eye, box);
    const soles = solesOf(model, skin);
    gl.uniform3fv(u.u_soles!, soles.flatMap(([a, b]) => [(a[0] + b[0]) / 2, Math.min(a[1], b[1]), (a[2] + b[2]) / 2]));
    gl.uniform2fv(u.u_ways!, soles.flatMap(([a, b]) => {
      const n = Math.hypot(b[0] - a[0], b[2] - a[2]) || 1;
      return [(b[0] - a[0]) / n, (b[2] - a[2]) / n];
    }));
    const [x, y, z] = middleOf(model, skin);
    gl.uniform3f(u.u_body!, x, bare ? 1000 : y, z);
    gl.uniform1f(u.u_strength!, strength);
    gl.uniform1f(u.u_filled!, filled ? 1 : 0);
    if (this.around) {
      gl.bindVertexArray(this.around.vao);
      gl.drawElements(gl.TRIANGLES, this.around.count, gl.UNSIGNED_SHORT, 0);
    }
    if (!this.ground) {
      const vao = gl.createVertexArray()!;
      const vertices = gl.createBuffer()!;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 0, 0);
      this.ground = { vao, vertices };
    }
    gl.bindVertexArray(this.ground.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.ground.vertices);
    gl.bufferData(gl.ARRAY_BUFFER, groundPiece(ground), gl.DYNAMIC_DRAW);
    gl.depthMask(false);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.depthMask(true);
  }

  /** How much of it shows, 0 to 1 (in the scene's one canvas). */
  fade(k: number) {
    this.surface.gain?.(k);
  }

  /** Nothing of him: he is through the gate. */
  hide() {
    // (Never drawn yet: nothing to clear, and no texture of its own to clear it in.)
    if (!this.surface.width || this.hidden) return;
    this.hidden = true;
    const gl = this.gl;
    this.surface.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
  }

  dispose() {
    if (this.ground) {
      this.gl.deleteVertexArray(this.ground.vao);
      this.gl.deleteBuffer(this.ground.vertices);
    }
    freeMesh(this.gl, this.around);
    this.samples.free();
    releaseSurface(this.surface);
  }
}
