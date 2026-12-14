// The puddle jumper's HUD on its dashboard (the owner, 2026-12-14: "the hud should be physicalized and "mounted"/"displayed" on the dashboard's itself";
// "In front of the pilot seat, but if you pilot from the copilot, it should have its own as well"; "it needs to be physically "attached" to the dashboard,
// aka not static on the screen"): a pane of light before each pilot's seat, standing on the dash, turned up to the seated eyes; the HUD's picture drawn on it
// (hudPicture.ts, canvas 2D, onto a texture again as it changes, at most so often), glowing a little round its lines, the view seen through it. Rising
// from the dash's first step (the owner: "the hud position is right but remove this rail"), leaning forward to face its pilot. In the jumper's own frame,
// carried and turned with it; behind what of
// the cockpit is nearer (its depth read, not written). Drawn with WebGL2 once all the rest of the scene is (glTrial.ts `hudPasses`): marking no depth, it
// would be covered by what is farther, drawn after it. From outside, the same picture low in the middle of the view too (the owner: "in external view
// show the hud at the bottom of the screen"): `drawOnScreen`, over all the rest.
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { BULKHEAD, FLOOR } from '../ships/cabin.ts';
import { SEATS } from '../ships/cockpit.ts';
import { parkedMatrix, type Parked } from '../ships/glShip.ts';
import { SEAT } from '../ships/seat.ts';
import { HUD_SIZE, PLOT, drawHud, type Showing } from './hudPicture.ts';
import type { Hud } from './jumperHud.ts';

type V3 = readonly [number, number, number];
/** Its picture's texture unit (one no other program of the scene keeps: glShip.ts takes 28 and 29). */
const UNIT = 30;
/** From outside, low in the middle of the view: so wide a share of it at most, and at most so many px a px of its picture; so far up from its foot. */
export const ON_SCREEN = { share: 0.34, most: 0.5, up: 0.03 } as const;
/** From outside, how high its top stands over the foot of a view so big (CSS px, as `drawOnScreen` lays it). */
export const onScreenTop = (w: number, h: number): number => ON_SCREEN.up * h + (Math.min(ON_SCREEN.share * w, HUD_SIZE.w * ON_SCREEN.most) * HUD_SIZE.h) / HUD_SIZE.w;
/** How often its picture is drawn again while nothing comes on or goes off, s. */
const EVERY = 1 / 30;
/**
 * Each pane, in the jumper's frame (its model's: m): how wide; the middle of its foot, out from the middle, up from the floor and along from the bulkhead,
 * on the dash's first step before its seat (ships/dash.ts); the seated eyes it leans to face, over its seat (up from the floor, along). Its height the
 * picture's share of its width.
 */
export const PANE = { wide: 0.5, foot: { across: 0.56, up: 0.993, along: 2.528 }, eyes: { up: SEAT.high + 0.11 + 0.68, along: 1.93 } } as const;

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** The pilots' seats' panes' corners in its model's frame, each its top left, top right, bottom left, bottom right (as its seated pilot sees it). */
export function panes(): [V3, V3, V3, V3][] {
  const pilots = SEATS.filter((s) => s.d > 1.5);
  const tall = (PANE.wide * HUD_SIZE.h) / HUD_SIZE.w;
  return pilots.map(({ x, d }) => {
    const foot: V3 = [Math.sign(x) * PANE.foot.across, FLOOR + PANE.foot.up, BULKHEAD + PANE.foot.along];
    const eye: V3 = [foot[0], FLOOR + PANE.eyes.up, BULKHEAD + d + (PANE.eyes.along - 1.7)];
    const facing = unit(sub(eye, foot));
    // (Its right as its pilot sees it, looking towards the nose: towards starboard, -x.)
    const right: V3 = [-1, 0, 0];
    const up = cross(facing, right);
    const at = (a: number, b: number): V3 => [foot[0] + right[0] * a + up[0] * b, foot[1] + right[1] * a + up[1] * b, foot[2] + right[2] * a + up[2] * b];
    const w = PANE.wide / 2;
    return [at(-w, tall), at(w, tall), at(-w, 0), at(w, 0)] as [V3, V3, V3, V3];
  });
}

const VS = `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec2 a_uv;
uniform mat4 u_view;
uniform float u_lift;
out vec2 v_uv;
void main() {
  v_uv = a_uv;
  gl_Position = u_view * vec4(a_at + vec3(0.0, u_lift, 0.0), 1.0);
}`;
// (Its picture as it is, and a little of its light round its lines: a glow; what is behind it a little darker where it is drawn, the rest added.)
const FS = `#version 300 es
precision mediump float;
uniform sampler2D u_hud;
uniform vec2 u_texel;
uniform float u_bright;
// (How much of it shows, its dimmer's: fading till it is gone, never darker; jumperHere.ts hudSeen.)
uniform float u_seen;
in vec2 v_uv;
out vec4 o;
void main() {
  vec4 c = texture(u_hud, v_uv);
  vec3 glow = vec3(0.0);
  for (int i = 0; i < 8; i++) {
    float a = float(i) * 0.785398;
    vec2 d = vec2(cos(a), sin(a)) * u_texel;
    glow += texture(u_hud, v_uv + d * 4.0).rgb + texture(u_hud, v_uv + d * 9.0).rgb * 0.6;
  }
  vec3 lit = (c.rgb + glow * 0.07) * u_bright;
  o = vec4(lit, c.a * 0.9) * u_seen;
}`;

export class HudPanes {
  private readonly gl: WebGL2RenderingContext;
  private readonly ref: ProgramRef;
  private readonly canvas: OffscreenCanvas;
  private readonly ctx: OffscreenCanvasRenderingContext2D | null;
  private texture: WebGLTexture | null = null;
  private vao: WebGLVertexArrayObject | null = null;
  private buffer: WebGLBuffer | null = null;
  private screen: { vao: WebGLVertexArrayObject; buffer: WebGLBuffer } | null = null;
  /** When its picture was last drawn (ms); its speed's last moments, when the last was taken (s on its clock). */
  private drawn = -Infinity;
  private plot: number[] = [];
  private taken = -Infinity;
  /** Shown this beat. */
  private shown = false;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.ref = requestProgram(gl, VS, FS);
    this.canvas = new OffscreenCanvas(HUD_SIZE.w, HUD_SIZE.h);
    this.ctx = this.canvas.getContext('2d');
  }

  /**
   * Its picture now (`hud` its numbers; `show` how far it has come on or gone off: none, not there), drawn again so often, or every beat while it comes on
   * or goes off; its speed's plot taken.
   */
  prepare(hud: Hud | null, show: Showing | null, now: number) {
    this.shown = !!hud && !!show && (show.off === null || show.off < 0.3);
    if (!hud || !show || !this.ctx || !this.shown) return;
    const clock = show.since;
    if (clock - this.taken >= PLOT.every || clock < this.taken) {
      this.plot = [...this.plot, hud.speed].slice(-PLOT.bars);
      this.taken = clock;
    }
    const busy = show.since < 1.2 || show.off !== null;
    if (!busy && now - this.drawn < EVERY * 1000) return;
    this.drawn = now;
    drawHud(this.ctx, hud, this.plot, show);
    const gl = this.gl;
    if (!this.texture) {
      this.texture = gl.createTexture();
      gl.activeTexture(gl.TEXTURE0 + UNIT);
      gl.bindTexture(gl.TEXTURE_2D, this.texture);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    }
    gl.activeTexture(gl.TEXTURE0 + UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, this.canvas);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    // (Its levels, its lines and figures kept clean seen smaller: from outside through the windshield, or low in the view.)
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.activeTexture(gl.TEXTURE0);
  }

  /** Its panes, where the jumper is (`parked`, lifted so far: its frame's foot), seen through `see`; as bright as `bright` (0 to 1), as much of it seen as `seen` (none: not drawn). */
  draw(see: readonly number[], parked: Parked, lift: number, bright: number, seen = 1) {
    const gl = this.gl;
    const program = this.ref.get();
    if (seen <= 0 || !this.shown || !program || !this.texture || gl.isContextLost()) return;
    if (!this.vao) {
      const data = new Float32Array(
        panes().flatMap(([tl, tr, bl, br]) =>
          ([[tl, 0, 0], [bl, 0, 1], [tr, 1, 0], [tr, 1, 0], [bl, 0, 1], [br, 1, 1]] as const).flatMap(([p, u, v]) => [p[0], p[1], p[2], u, v]),
        ),
      );
      this.vao = gl.createVertexArray();
      this.buffer = gl.createBuffer();
      gl.bindVertexArray(this.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 20, 0);
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 2, gl.FLOAT, false, 20, 12);
    }
    const m = parkedMatrix(parked);
    const view = Array.from({ length: 16 }, (_, k) => [0, 1, 2, 3].reduce((t, i) => t + see[i * 4 + (k % 4)]! * m[Math.floor(k / 4) * 4 + i]!, 0));
    const [blend, cull, depth] = [gl.isEnabled(gl.BLEND), gl.isEnabled(gl.CULL_FACE), gl.isEnabled(gl.DEPTH_TEST)];
    const test = gl.getParameter(gl.DEPTH_FUNC) as number;
    gl.useProgram(program.program);
    gl.activeTexture(gl.TEXTURE0 + UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.uniform1i(program.u.u_hud!, UNIT);
    gl.uniform2f(program.u.u_texel!, 1 / HUD_SIZE.w, 1 / HUD_SIZE.h);
    gl.uniform1f(program.u.u_bright!, bright);
    gl.uniform1f(program.u.u_seen!, seen);
    gl.uniform1f(program.u.u_lift!, lift);
    gl.uniformMatrix4fv(program.u.u_view!, false, view);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.disable(gl.CULL_FACE);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLES, 0, 12);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.activeTexture(gl.TEXTURE0);
    if (!blend) gl.disable(gl.BLEND);
    if (cull) gl.enable(gl.CULL_FACE);
    if (!depth) gl.disable(gl.DEPTH_TEST);
    gl.depthFunc(test);
  }

  /** From outside: its picture low in the middle of a view so big (px), over all the rest; as bright as `bright` (0 to 1), as much of it seen as `seen`. */
  drawOnScreen(w: number, h: number, dpr: number, bright: number, seen = 1) {
    const gl = this.gl;
    const program = this.ref.get();
    if (seen <= 0) return;
    if (!this.shown || !program || !this.texture || gl.isContextLost()) return;
    const wide = Math.min(ON_SCREEN.share * w, HUD_SIZE.w * ON_SCREEN.most * dpr);
    const [x, y0] = [wide / w, -1 + 2 * ON_SCREEN.up];
    const y1 = y0 + (2 * wide * HUD_SIZE.h) / (HUD_SIZE.w * h);
    const data = new Float32Array([-x, y1, 0, 0, 0, -x, y0, 0, 0, 1, x, y1, 0, 1, 0, x, y1, 0, 1, 0, -x, y0, 0, 0, 1, x, y0, 0, 1, 1]);
    if (!this.screen) {
      const vao = gl.createVertexArray()!;
      const buffer = gl.createBuffer()!;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 20, 0);
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 2, gl.FLOAT, false, 20, 12);
      this.screen = { vao, buffer };
    } else {
      gl.bindBuffer(gl.ARRAY_BUFFER, this.screen.buffer);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, data);
    }
    const [blend, cull, depth] = [gl.isEnabled(gl.BLEND), gl.isEnabled(gl.CULL_FACE), gl.isEnabled(gl.DEPTH_TEST)];
    gl.useProgram(program.program);
    gl.activeTexture(gl.TEXTURE0 + UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.uniform1i(program.u.u_hud!, UNIT);
    gl.uniform2f(program.u.u_texel!, 1 / HUD_SIZE.w, 1 / HUD_SIZE.h);
    gl.uniform1f(program.u.u_bright!, bright);
    gl.uniform1f(program.u.u_seen!, seen);
    gl.uniform1f(program.u.u_lift!, 0);
    gl.uniformMatrix4fv(program.u.u_view!, false, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.DEPTH_TEST);
    gl.depthMask(false);
    gl.bindVertexArray(this.screen.vao);
    gl.drawArrays(gl.TRIANGLES, 0, 6);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.activeTexture(gl.TEXTURE0);
    if (!blend) gl.disable(gl.BLEND);
    if (cull) gl.enable(gl.CULL_FACE);
    if (depth) gl.enable(gl.DEPTH_TEST);
  }

  dispose() {
    const gl = this.gl;
    if (this.screen) {
      gl.deleteBuffer(this.screen.buffer);
      gl.deleteVertexArray(this.screen.vao);
    }
    if (this.texture) gl.deleteTexture(this.texture);
    if (this.buffer) gl.deleteBuffer(this.buffer);
    if (this.vao) gl.deleteVertexArray(this.vao);
  }
}
