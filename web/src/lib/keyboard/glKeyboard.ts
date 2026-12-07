// The SGC's keyboard drawn by the graphics card (docs/DHD_PLAN.md; WebGL2 only): a layer of the scene's canvas, in flat, crisp tones, on a dark
// desk. A symbol pressed lights on its key, and the key's edge with it, in orange, the next one to press in blue, as on the DHD; the rest of
// the key stays as it is. They bloom with the scene's lights (lib/glBloom.ts). Drawn again only when something of it changes.
import { DhdLights } from '../dhd/glDhd.ts';
import type { DhdLight } from '../dhd/look.ts';
import { eyeOfPose, poseMatrix, type Pose } from '../dhd/pose.ts';
import { Samples, freeMesh, uploadMesh, type Buffers } from '../gl3d.ts';
import { requestProgram, type ProgramRef } from '../glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from '../glSurface.ts';
import type { DhdButton } from '../state.ts';
import { BOARD_KEYS, KEY_M, type Board } from './layout.ts';
import { BOARD_CORNER, PART, boardMesh } from './mesh.ts';
import { PRINTS, boardPrints } from './prints.ts';

/** What it shows: each key that lights (Board.keys), the one held down and the one the keyboard is on; whether this player works the iris, and it is shut; its three lamps; the light on it. */
export type BoardLook = { keys: readonly DhdButton[]; down: number | null; over: number | null; iris: boolean; shut: boolean; lamps: readonly [boolean, boolean, boolean]; light: DhdLight };

/** How much its lights give off for the bloom; how far a key goes down, key widths. */
const BLOOM = 0.4;
const PRESS = 0.17;
/** The keys have at least this much light, the rest the place's alone: one dials by night too. */
const READ = 0.26;

const VS = `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec2 a_part;
layout(location = 3) in vec4 a_print;
uniform mat4 u_view;
// Each key: its orange light, its blue one, how far down it is, whether the keyboard is on it.
uniform vec4 u_keys[${BOARD_KEYS}];
out vec3 v_at;
out vec2 v_uv;
flat out vec3 v_out;
flat out int v_part;
flat out int v_key;
flat out int v_cell;
flat out float v_grey;
void main() {
  vec3 at = a_at;
  v_part = int(a_part.x + 0.5);
  v_key = int(a_part.y + (a_part.y < 0.0 ? -0.5 : 0.5));
  if (v_key >= 0 && v_part >= ${PART.side} && v_part <= ${PART.top}) at.y -= ${(PRESS * KEY_M).toFixed(5)} * u_keys[v_key].z;
  v_at = at;
  v_out = a_out;
  v_uv = a_print.xy;
  v_cell = int(a_print.z + (a_print.z < 0.0 ? -0.5 : 0.5));
  v_grey = a_print.w;
  gl_Position = u_view * vec4(at, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
in vec3 v_at;
in vec2 v_uv;
flat in vec3 v_out;
flat in int v_part;
flat in int v_key;
flat in int v_cell;
flat in float v_grey;
uniform vec4 u_keys[${BOARD_KEYS}];
uniform sampler2D u_prints;
uniform vec3 u_eye;
uniform vec3 u_from;
uniform vec3 u_light;
uniform vec3 u_shade;
uniform vec3 u_horizon;
uniform vec3 u_shine;
// Its lamps; the iris's key: its number, whether it works it, whether it is shut.
uniform vec3 u_lamps;
uniform vec3 u_iris;
uniform float u_lights;
out vec4 o;

const vec3 ORANGE = vec3(1.0, 0.4, 0.08);
const vec3 BLUE = vec3(0.12, 0.55, 1.0);
const vec3 GREEN = vec3(0.16, 0.85, 0.28);

void main() {
  float lit = dot(v_out, u_from);
  // Flat faces: each its own tone, by how it faces the light.
  float tone = 0.5 + 0.6 * max(0.0, lit);
  vec3 c;
  vec3 glow = vec3(0.0);
  vec3 halo = vec3(0.0);
  float least = 0.0;
  if (v_part == ${PART.desk}) {
    c = vec3(0.2, 0.205, 0.215);
    // Its far edge, caught by the light.
    c = mix(vec3(0.42, 0.43, 0.45), c, smoothstep(0.0, fwidth(v_uv.y), v_uv.y - 0.003));
    tone = 1.0;
  } else if (v_part == ${PART.shadow}) {
    c = vec3(0.105, 0.107, 0.114);
    tone = 1.0;
  } else if (v_part == ${PART.case}) {
    c = vec3(0.86, 0.865, 0.87);
    // (Its ridges' slopes: the light alone hardly tells them from its top.)
    tone *= 1.0 - 0.09 * smoothstep(0.2, 0.4, v_out.z) * step(0.3, v_out.y);
  } else if (v_part == ${PART.cable}) {
    c = vec3(0.6, 0.61, 0.62);
  } else if (v_part == ${PART.well}) {
    c = vec3(0.23, 0.235, 0.25);
    tone = 1.0;
  } else if (v_part == ${PART.plate}) {
    vec2 in_ = min(v_uv, vec2(4.0, 1.0) - v_uv);
    c = mix(vec3(0.7, 0.71, 0.72), vec3(0.82, 0.825, 0.83), step(0.035, min(in_.x, in_.y)));
  } else if (v_part == ${PART.label}) {
    vec2 uv = v_uv / 0.82 + 0.5;
    vec2 cell = vec2(float(v_cell % ${PRINTS.across}), float(v_cell / ${PRINTS.across}));
    c = mix(vec3(0.82, 0.825, 0.83), vec3(0.4, 0.405, 0.42), texture(u_prints, (cell + uv) / vec2(${PRINTS.across}.0, ${PRINTS.down}.0)).r);
  } else if (v_part == ${PART.lamp}) {
    float on = v_key == 0 ? u_lamps.x : v_key == 1 ? u_lamps.y : u_lamps.z;
    c = vec3(0.24, 0.3, 0.25) * (1.0 - on);
    glow = GREEN * on;
    halo = glow;
    tone = 1.0;
  } else {
    vec4 k = v_key >= 0 ? u_keys[v_key] : vec4(0.0);
    vec3 cap = mix(vec3(0.94, 0.94, 0.925), vec3(0.69, 0.7, 0.71), v_grey);
    cap = mix(cap, vec3(1.0, 0.98, 0.9), 0.5 * k.w);
    bool iris = v_key == int(u_iris.x + 0.5) && u_iris.y > 0.5;
    vec3 color = ORANGE * k.x + BLUE * k.y;
    float on = max(k.x, k.y);
    if (iris && u_iris.z > 0.5) {
      color = GREEN;
      on = 1.0;
    }
    least = v_key >= 0 ? ${READ.toFixed(2)} : 0.0;
    c = cap;
    if (v_part == ${PART.side}) {
      tone *= 0.82;
    } else if (v_part == ${PART.edge}) {
      // A light line round its top; lit, the light's.
      tone = 1.04;
      c = mix(min(cap * 1.04, vec3(1.0)), vec3(0.0), on);
      glow = color * on;
      halo = glow;
    } else {
      // Its top, hollowed a little: a crisp second tone down its right.
      c *= 1.0 - 0.055 * smoothstep(0.0, 0.012, v_uv.x - 0.2 - 0.35 * v_uv.y * v_uv.y);
      vec2 uv = v_uv / ${PRINTS.wide.toFixed(2)} + 0.5;
      vec2 cell = vec2(float(v_cell % ${PRINTS.across}), float(v_cell / ${PRINTS.across}));
      bool inside = uv.x > 0.0 && uv.x < 1.0 && uv.y > 0.0 && uv.y < 1.0;
      float ink = texture(u_prints, (cell + clamp(uv, 0.01, 0.99)) / vec2(${PRINTS.across}.0, ${PRINTS.down}.0)).r;
      ink = inside ? smoothstep(0.22, 0.72, ink) : 0.0;
      vec3 print = v_key >= 0 && !(v_key == int(u_iris.x + 0.5)) ? vec3(0.055, 0.055, 0.07) : vec3(0.36, 0.365, 0.38);
      c = mix(c, mix(print, vec3(0.0), on), ink);
      glow = color * 0.94 * on * ink;
      halo = glow;
      tone = 1.0;
    }
  }
  if (u_lights > 0.5) {
    o = vec4(halo, 1.0);
    return;
  }
  vec3 by = max(mix(u_shade, u_light, clamp(tone, 0.0, 1.0)) * tone, vec3(least * tone));
  vec3 seen = c * by;
  // The open gate's light, from over the desk.
  vec3 eye = normalize(u_eye - v_at);
  seen += u_horizon * (2.0 * c * smoothstep(-0.3, 1.0, dot(v_out, u_shine)) + 0.35 * smoothstep(0.7, 0.98, dot(reflect(-eye, v_out), u_shine)));
  o = vec4(min(seen + glow, vec3(1.0)), 1.0);
}`;

export class KeyboardRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private samples: Samples;
  private mesh: Buffers | null = null;
  private prints: WebGLTexture | null = null;
  private lights = new DhdLights(BOARD_KEYS);
  private made = { board: null as Board | null, back: 0, iris: false };
  private drawn = '';
  private gone = false;
  private hidden = false;
  /** It has been drawn, its symbols with it. */
  shown = false;

  static create(target: HTMLCanvasElement | Surface): KeyboardRenderer | null {
    const surface = surfaceFor(target);
    return surface && new KeyboardRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    this.ref = requestProgram(this.gl, VS, FS);
  }

  get failed() {
    return this.ref.failed;
  }

  /** The keyboard it is, on a desk that ends there, the iris's key worked or not: its shape and its prints made again when they change. */
  prepare(board: Board, back: number, iris: boolean) {
    const { made } = this;
    if (made.board !== board || made.back !== back) {
      freeMesh(this.gl, this.mesh);
      this.mesh = uploadMesh(this.gl, boardMesh(board, back), [[0, 3, 0], [1, 3, 3], [2, 2, 6], [3, 4, 8]], BOARD_CORNER);
      this.drawn = '';
    }
    if (made.board !== board || made.iris !== iris) {
      if (made.board !== board) this.lights = new DhdLights(BOARD_KEYS);
      void boardPrints(board, iris).then((picture) => {
        if (this.gone || this.made.board !== board || this.made.iris !== iris || this.gl.isContextLost()) return;
        const gl = this.gl;
        if (this.prints) gl.deleteTexture(this.prints);
        this.prints = gl.createTexture()!;
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, this.prints);
        const flipped = gl.getParameter(gl.UNPACK_FLIP_Y_WEBGL) as boolean;
        gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, gl.RED, gl.UNSIGNED_BYTE, picture);
        gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, flipped);
        gl.generateMipmap(gl.TEXTURE_2D);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        const sharp = gl.getExtension('EXT_texture_filter_anisotropic');
        if (sharp) gl.texParameterf(gl.TEXTURE_2D, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 4);
        this.drawn = '';
      });
    }
    this.made = { board, back, iris };
  }

  /** Not shown (it is drawn again when it is). */
  hide() {
    if (this.hidden) return;
    this.hidden = true;
    this.drawn = '';
    this.surface.gain?.(0);
    this.samples.free();
  }

  /** Draws it in this pose, in this box (px), if that, its light or its lamps changed (once its program and its prints are there). */
  draw(board: Board, back: number, { pose, box }: { pose: Pose; box: Rect }, dpr: number, look: BoardLook, now: number) {
    this.prepare(board, back, look.iris);
    const moving = this.lights.step({ keys: look.keys, down: look.down, over: look.over, dome: 'dark', domeNext: false, light: look.light }, now);
    const { light } = look;
    const key = [...pose.at, pose.focal, box.x, box.y, box.w, box.h, dpr, look.shut, ...look.lamps, ...Object.values(light).flat()].join();
    if (!moving && key === this.drawn) {
      this.samples.free();
      return;
    }
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || !this.prints || !this.mesh || gl.isContextLost()) return;
    this.drawn = key;
    const w = Math.max(1, Math.round(box.w * dpr));
    const h = Math.max(1, Math.round(box.h * dpr));
    this.surface.place(w, h, box);
    this.samples.begin(w, h);
    gl.useProgram(program.program);
    const u = program.u;
    gl.uniformMatrix4fv(u.u_view!, false, poseMatrix(pose, box));
    gl.uniform3fv(u.u_eye!, [...eyeOfPose(pose)]);
    gl.uniform4fv(u.u_keys!, this.lights.keys);
    gl.uniform3fv(u.u_from!, light.from);
    gl.uniform3fv(u.u_light!, light.light);
    gl.uniform3fv(u.u_shade!, light.shade);
    gl.uniform3fv(u.u_horizon!, light.horizon);
    gl.uniform3fv(u.u_shine!, light.shine);
    gl.uniform3f(u.u_lamps!, ...(look.lamps.map(Number) as [number, number, number]));
    gl.uniform3f(u.u_iris!, board.keys.findIndex((k) => k.does === 'iris'), look.iris ? 1 : 0, look.shut ? 1 : 0);
    gl.uniform1f(u.u_lights!, 0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.prints);
    gl.uniform1i(u.u_prints!, 0);
    gl.bindVertexArray(this.mesh.vao);
    const all = () => gl.drawElements(gl.TRIANGLES, this.mesh!.count, gl.UNSIGNED_SHORT, 0);
    all();
    this.samples.end(this.surface);
    this.shown = true;
    if (this.hidden) this.surface.gain?.(1);
    this.hidden = false;
    const lights = this.surface.lights?.();
    if (!lights) return;
    // Its lights alone (drawn back to front, each key hides those behind it).
    const lit = this.lights.keys.some((v, i) => i % 4 < 2 && v > 0) || look.lamps.some(Boolean) || (look.iris && look.shut);
    lights.lit = lit;
    lights.weight = BLOOM;
    if (!lit) return;
    lights.bind();
    gl.disable(gl.BLEND);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(program.program);
    gl.uniform1f(u.u_lights!, 1);
    gl.bindTexture(gl.TEXTURE_2D, this.prints);
    gl.bindVertexArray(this.mesh.vao);
    all();
    gl.bindVertexArray(null);
  }

  dispose() {
    this.gone = true;
    freeMesh(this.gl, this.mesh);
    if (this.prints) this.gl.deleteTexture(this.prints);
    this.samples.free();
    releaseSurface(this.surface);
  }
}
