// The puddle jumper's nav in its cockpit (docs/jumper-plan/13-nav.md phase 1; the owner, 2026-12-14: "the menu needs to be integrated in the jumper like the
// Hud", its card "in a hud on the windshield's side, same styling"): two panes of light as the HUD's (glHudPane.ts), the nav's picture on them (navPicture.ts,
// one texture): its list standing in the middle of the dashboard between the two pilots' HUDs, leaning to face them both; its card at the windshield's side
// by the seat one sits in, facing its eyes. In the jumper's own frame, carried and turned with it; drawn with the HUD, once all the rest of the scene is
// (glTrial.ts `hudPasses`). And the other way: a point of the view to a point of its picture, for the mouse (`navPoint`).
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { BULKHEAD, FLOOR } from '../ships/cabin.ts';
import { parkedMatrix, type Parked } from '../ships/glShip.ts';
import { PANE } from './glHudPane.ts';
import { CARD, LIST, NAV_SIZE, drawNav, type NavShow } from './navPicture.ts';

type V3 = readonly [number, number, number];
/** A pane's corners in the jumper's model frame: its top left, top right, bottom left, bottom right, as one seated sees it. */
export type Quad = readonly [V3, V3, V3, V3];
/** Its picture's texture unit (the HUD's is 30, glShip.ts's 28 and 29). */
const UNIT = 31;

/**
 * Where each stands (m, the jumper's model frame): the list in the middle of the dash, its foot where the HUDs' are (glHudPane.ts PANE), so wide; the card
 * at the windshield's side so far out from the middle, its foot so high and so far along from the bulkhead, so wide. Each as tall as its part of the picture.
 */
export const NAV_PANE = { list: { wide: 0.44 }, card: { across: 0.98, up: 1.0, along: 2.42, wide: 0.3 } } as const;

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** A pane standing at `foot`, leaning to face `eye`, so wide and so tall. */
function standing(foot: V3, eye: V3, wide: number, tall: number): Quad {
  const facing = unit(sub(eye, foot));
  // (Its right as one seated sees it, looking towards the nose: towards starboard, -x; its up square to that and to its facing.)
  const right = unit(cross([0, 1, 0], facing));
  const up = cross(facing, right);
  const at = (a: number, b: number): V3 => [foot[0] + right[0] * a + up[0] * b, foot[1] + right[1] * a + up[1] * b, foot[2] + right[2] * a + up[2] * b];
  const w = wide / 2;
  return [at(-w, tall), at(w, tall), at(-w, 0), at(w, 0)];
}
/** The seated eyes of the pilot's seat on a side (+1 port, -1 starboard; 0 between the two). */
const eyesOf = (side: number): V3 => [side * PANE.foot.across, FLOOR + PANE.eyes.up, BULKHEAD + PANE.eyes.along];

/** The nav's two panes, the card's by the seat on `side` (+1 port, -1 starboard). */
export function navPanes(side: number): { list: Quad; card: Quad } {
  const listTall = (NAV_PANE.list.wide * LIST.h) / LIST.w;
  const cardTall = (NAV_PANE.card.wide * CARD.h) / CARD.w;
  const s = side >= 0 ? 1 : -1;
  return {
    list: standing([0, FLOOR + PANE.foot.up, BULKHEAD + PANE.foot.along], eyesOf(0), NAV_PANE.list.wide, listTall),
    card: standing([s * NAV_PANE.card.across, FLOOR + NAV_PANE.card.up, BULKHEAD + NAV_PANE.card.along], eyesOf(s), NAV_PANE.card.wide, cardTall),
  };
}
/** Where on the picture each pane's corners are, its texture's (0 to 1): its top left, its bottom right. */
const uvOf = (b: { x: number; y: number; w: number; h: number }) => [b.x / NAV_SIZE.w, b.y / NAV_SIZE.h, (b.x + b.w) / NAV_SIZE.w, (b.y + b.h) / NAV_SIZE.h] as const;

/** A 4 by 4 matrix (column by column) undone; none if it cannot be. */
export function inverse(m: readonly number[]): number[] | null {
  const [a00, a01, a02, a03, a10, a11, a12, a13, a20, a21, a22, a23, a30, a31, a32, a33] = m as [number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number];
  const b00 = a00 * a11 - a01 * a10, b01 = a00 * a12 - a02 * a10, b02 = a00 * a13 - a03 * a10, b03 = a01 * a12 - a02 * a11;
  const b04 = a01 * a13 - a03 * a11, b05 = a02 * a13 - a03 * a12, b06 = a20 * a31 - a21 * a30, b07 = a20 * a32 - a22 * a30;
  const b08 = a20 * a33 - a23 * a30, b09 = a21 * a32 - a22 * a31, b10 = a21 * a33 - a23 * a31, b11 = a22 * a33 - a23 * a32;
  const det = b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06;
  if (!det) return null;
  const k = 1 / det;
  return [
    (a11 * b11 - a12 * b10 + a13 * b09) * k, (a02 * b10 - a01 * b11 - a03 * b09) * k, (a31 * b05 - a32 * b04 + a33 * b03) * k, (a22 * b04 - a21 * b05 - a23 * b03) * k,
    (a12 * b08 - a10 * b11 - a13 * b07) * k, (a00 * b11 - a02 * b08 + a03 * b07) * k, (a32 * b02 - a30 * b05 - a33 * b01) * k, (a20 * b05 - a22 * b02 + a23 * b01) * k,
    (a10 * b10 - a11 * b08 + a13 * b06) * k, (a01 * b08 - a00 * b10 - a03 * b06) * k, (a30 * b04 - a31 * b02 + a33 * b00) * k, (a21 * b02 - a20 * b04 - a23 * b00) * k,
    (a11 * b07 - a10 * b09 - a12 * b06) * k, (a00 * b09 - a01 * b07 + a02 * b06) * k, (a31 * b01 - a30 * b03 - a32 * b00) * k, (a20 * b03 - a21 * b01 + a22 * b00) * k,
  ];
}
/** The view of the jumper's model frame: what the scene sees through (`see`) with the jumper where it is (column by column, as glHudPane.ts makes it). */
export const viewOfShip = (see: readonly number[], parked: Parked): number[] => {
  const m = parkedMatrix(parked);
  return Array.from({ length: 16 }, (_, k) => [0, 1, 2, 3].reduce((t, i) => t + see[i * 4 + (k % 4)]! * m[Math.floor(k / 4) * 4 + i]!, 0));
};

/**
 * Where on the nav's picture (px) a point of the view is (`ndc`: -1 to 1 across, and up), seen through `view` (`viewOfShip`) with the jumper so lifted: on
 * the nearer of its panes it falls on; none on neither.
 */
export function navPoint(view: readonly number[], lift: number, side: number, ndc: { x: number; y: number }): { x: number; y: number } | null {
  const inv = inverse(view);
  if (!inv) return null;
  const back = (z: number): V3 => {
    const v = [0, 1, 2, 3].map((r) => inv[r]! * ndc.x + inv[4 + r]! * ndc.y + inv[8 + r]! * z + inv[12 + r]!);
    return [v[0]! / v[3]!, v[1]! / v[3]! - lift, v[2]! / v[3]!];
  };
  const [from, to] = [back(-1), back(1)];
  const way = unit(sub(to, from));
  const panes = navPanes(side);
  let best: { x: number; y: number; t: number } | null = null;
  for (const [quad, box] of [[panes.list, LIST], [panes.card, CARD]] as const) {
    const [tl, tr, bl] = quad;
    const [across, down] = [sub(tr, tl), sub(bl, tl)];
    const n = cross(across, down);
    const facing = dot(way, n);
    if (Math.abs(facing) < 1e-9) continue;
    const t = dot(sub(tl, from), n) / facing;
    if (t <= 0 || (best && t >= best.t)) continue;
    const hit = sub([from[0] + way[0] * t, from[1] + way[1] * t, from[2] + way[2] * t], tl);
    const [u, v] = [dot(hit, across) / dot(across, across), dot(hit, down) / dot(down, down)];
    if (u < 0 || u > 1 || v < 0 || v > 1) continue;
    best = { x: box.x + u * box.w, y: box.y + v * box.h, t };
  }
  return best && { x: best.x, y: best.y };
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
// (As the HUD's panes: its picture and a little glow round its lines, what is behind seen through.)
const FS = `#version 300 es
precision mediump float;
uniform sampler2D u_nav;
uniform vec2 u_texel;
uniform float u_bright;
// (How much of it shows, its dimmer's, as the HUD's: glHudPane.ts.)
uniform float u_seen;
in vec2 v_uv;
out vec4 o;
void main() {
  vec4 c = texture(u_nav, v_uv);
  vec3 glow = vec3(0.0);
  for (int i = 0; i < 8; i++) {
    float a = float(i) * 0.785398;
    vec2 d = vec2(cos(a), sin(a)) * u_texel;
    glow += texture(u_nav, v_uv + d * 4.0).rgb + texture(u_nav, v_uv + d * 9.0).rgb * 0.6;
  }
  o = vec4((c.rgb + glow * 0.07) * u_bright, c.a * 0.9) * u_seen;
}`;

/** The nav's state as it was last drawn, to draw it again only as it changes. */
const keyOf = (s: NavShow, side: number) => JSON.stringify([s.scroll, s.hover, s.picked, s.target, s.here, s.card, s.rows.length, side]);

export class NavPanes {
  private readonly gl: WebGL2RenderingContext;
  private readonly ref: ProgramRef;
  private readonly canvas: OffscreenCanvas;
  private readonly ctx: OffscreenCanvasRenderingContext2D | null;
  private texture: WebGLTexture | null = null;
  private vao: WebGLVertexArrayObject | null = null;
  private buffer: WebGLBuffer | null = null;
  private drawn = '';
  private side = 1;
  /** Shown this beat; the card with it. */
  private shown = false;
  private carded = false;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.ref = requestProgram(gl, VS, FS);
    this.canvas = new OffscreenCanvas(NAV_SIZE.w, NAV_SIZE.h);
    this.ctx = this.canvas.getContext('2d');
  }

  /** Its picture now (`show`: none, off), the card by the seat on `side`: drawn again only as it changes. */
  prepare(show: NavShow | null, side: number) {
    this.shown = !!show && !!this.ctx;
    if (!show || !this.ctx) return;
    this.carded = !!show.card;
    if (side !== this.side && this.buffer) {
      this.gl.deleteBuffer(this.buffer);
      if (this.vao) this.gl.deleteVertexArray(this.vao);
      [this.vao, this.buffer] = [null, null];
    }
    this.side = side;
    const key = keyOf(show, side);
    if (key === this.drawn && this.texture) return;
    this.drawn = key;
    drawNav(this.ctx, show);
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
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.activeTexture(gl.TEXTURE0);
  }

  /** Its panes where the jumper is (`parked`, lifted so far), seen through `see`; as bright as `bright` (0 to 1). */
  draw(see: readonly number[], parked: Parked, lift: number, bright: number, seen = 1) {
    if (seen <= 0) return;
    const gl = this.gl;
    const program = this.ref.get();
    if (!this.shown || !program || !this.texture || gl.isContextLost()) return;
    if (!this.vao) {
      const { list, card } = navPanes(this.side);
      const quad = ([tl, tr, bl, br]: Quad, [u0, v0, u1, v1]: readonly [number, number, number, number]) =>
        ([[tl, u0, v0], [bl, u0, v1], [tr, u1, v0], [tr, u1, v0], [bl, u0, v1], [br, u1, v1]] as const).flatMap(([p, u, v]) => [p[0], p[1], p[2], u, v]);
      const data = new Float32Array([...quad(list, uvOf(LIST)), ...quad(card, uvOf(CARD))]);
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
    const [blend, cull, depth] = [gl.isEnabled(gl.BLEND), gl.isEnabled(gl.CULL_FACE), gl.isEnabled(gl.DEPTH_TEST)];
    const test = gl.getParameter(gl.DEPTH_FUNC) as number;
    gl.useProgram(program.program);
    gl.activeTexture(gl.TEXTURE0 + UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.uniform1i(program.u.u_nav!, UNIT);
    gl.uniform2f(program.u.u_texel!, 1 / NAV_SIZE.w, 1 / NAV_SIZE.h);
    gl.uniform1f(program.u.u_bright!, bright);
    gl.uniform1f(program.u.u_seen!, seen);
    gl.uniform1f(program.u.u_lift!, lift);
    gl.uniformMatrix4fv(program.u.u_view!, false, viewOfShip(see, parked));
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.disable(gl.CULL_FACE);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    gl.bindVertexArray(this.vao);
    // (The list always; the card only while a body is picked.)
    gl.drawArrays(gl.TRIANGLES, 0, this.carded ? 12 : 6);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.activeTexture(gl.TEXTURE0);
    if (!blend) gl.disable(gl.BLEND);
    if (cull) gl.enable(gl.CULL_FACE);
    if (!depth) gl.disable(gl.DEPTH_TEST);
    gl.depthFunc(test);
  }

  dispose() {
    const gl = this.gl;
    if (this.texture) gl.deleteTexture(this.texture);
    if (this.buffer) gl.deleteBuffer(this.buffer);
    if (this.vao) gl.deleteVertexArray(this.vao);
  }
}
