// The jumper's target on its windshield (docs/jumper-plan/13-nav.md phase 2; navMark.ts where): its mark, a diamond in amber as Elite Dangerous's, its words
// beside it (its name, how far, how long), laid on the pane where the way to it from the pilot's eye crosses it, as big to the eye wherever that is; off
// the glass, an arrow by its edge the way to turn. Drawn only on the glass (its outline tested for each pixel), behind what of the cockpit is nearer (its
// depth read, not written), with the HUD once all the rest of the scene is (glTrial.ts `hudPasses`). Its picture drawn with canvas 2D, again only as its
// words or its arrow change.
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import type { Parked } from '../ships/glShip.ts';
import { GLASS } from '../ships/windshield.ts';
import { AMBER, FONT, say, type Ctx } from './hudPicture.ts';
import { PLATE, plateAt, type Mark } from './navMark.ts';
import { targetMark } from './navPicture.ts';
import { viewOfShip } from './glNavPane.ts';

type V3 = readonly [number, number, number];
/** Its picture, px: the mark in a square at its left, its words beside it. */
const SIZE = { w: 512, h: 128 } as const;
/** Its texture unit: the HUD's (glHudPane.ts), each of them binding its own before it draws. */
const UNIT = 30;
/** So far in front of the pane, towards the eye, m: drawn on it, never under it. */
const OFF = 0.004;

const VS = `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec2 a_uv;
layout(location = 2) in vec2 a_plate;
uniform mat4 u_view;
uniform float u_lift;
out vec2 v_uv;
out vec2 v_plate;
void main() {
  v_uv = a_uv;
  v_plate = a_plate;
  gl_Position = u_view * vec4(a_at + vec3(0.0, u_lift, 0.0), 1.0);
}`;
// (Only on the glass: its outline tested, even-odd, at each pixel.)
const FS = `#version 300 es
precision highp float;
uniform sampler2D u_mark;
uniform vec2 u_glass[${GLASS.length}];
uniform float u_bright;
// (How much of it shows, its dimmer's, as the HUD's and the nav's: glHudPane.ts.)
uniform float u_seen;
in vec2 v_uv;
in vec2 v_plate;
out vec4 o;
void main() {
  bool inside = false;
  for (int i = 0, j = ${GLASS.length - 1}; i < ${GLASS.length}; j = i++) {
    vec2 a = u_glass[i];
    vec2 b = u_glass[j];
    if ((a.y > v_plate.y) != (b.y > v_plate.y) && v_plate.x < (b.x - a.x) * (v_plate.y - a.y) / (b.y - a.y) + a.x) inside = !inside;
  }
  if (!inside) discard;
  vec4 c = texture(u_mark, v_uv);
  o = vec4(c.rgb * u_bright, c.a) * u_seen;
}`;

/** The mark now: where on the pane and which way its arrow, its words, the pilot's eye (the model's frame); how wide it is to the eye, ticks and all, radians. */
export type MarkShow = { mark: Mark; words: readonly [string, string]; eye: V3; wide: number };

/** Its picture: the diamond, or the arrow turned its way, and its words. */
function drawMark(c: Ctx, show: MarkShow) {
  c.clearRect(0, 0, SIZE.w, SIZE.h);
  c.save();
  c.lineJoin = 'round';
  const [x, y] = [SIZE.h / 2, SIZE.h / 2];
  if (show.mark.arrow === null) targetMark(c, x, y, 26, false);
  else {
    // (On the pane its up is the picture's up and its across, the jumper's port, the picture's left as one sees it from inside: the arrow turned as its
    // way is, the picture's x against across, its y down.)
    c.save();
    c.translate(x, y);
    c.rotate(Math.PI + show.mark.arrow);
    c.beginPath();
    c.moveTo(34, 0);
    c.lineTo(-14, -26);
    c.lineTo(-4, 0);
    c.lineTo(-14, 26);
    c.closePath();
    c.fillStyle = AMBER;
    c.globalAlpha *= 0.85;
    c.fill();
    c.restore();
  }
  // (Its name above, how far and how long under it; each made smaller as it must to fit.)
  c.textAlign = 'left';
  c.textBaseline = 'middle';
  c.fillStyle = AMBER;
  const room = SIZE.w - SIZE.h - 12;
  for (const [k, line] of show.words.entries()) {
    let px = k === 0 ? 30 : 26;
    c.font = `700 ${px}px ${FONT}`;
    const wide = c.measureText(line).width;
    if (wide > room) c.font = `700 ${(px = Math.max(12, Math.floor((px * room) / wide)))}px ${FONT}`;
    say(c, line, SIZE.h + 4, y + (k === 0 ? -18 : 18));
  }
  c.restore();
}

export class NavMark {
  private readonly gl: WebGL2RenderingContext;
  private readonly ref: ProgramRef;
  private readonly canvas: OffscreenCanvas;
  private readonly ctx: OffscreenCanvasRenderingContext2D | null;
  private texture: WebGLTexture | null = null;
  private vao: WebGLVertexArrayObject | null = null;
  private buffer: WebGLBuffer | null = null;
  private drawn = '';
  private shown = false;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.ref = requestProgram(gl, VS, FS);
    this.canvas = new OffscreenCanvas(SIZE.w, SIZE.h);
    this.ctx = this.canvas.getContext('2d');
  }

  /** Where it is now and what it says (none: no target, or not seen from the pilot's eyes). */
  prepare(show: MarkShow | null) {
    this.shown = !!show && !!this.ctx;
    if (!show || !this.ctx) return;
    const gl = this.gl;
    // (Its picture, as its words and its arrow's way, some two degrees at a time, change.)
    const key = `${show.words.join('|')}|${show.mark.arrow === null ? '' : Math.round(show.mark.arrow / 0.035)}`;
    if (key !== this.drawn || !this.texture) {
      this.drawn = key;
      drawMark(this.ctx, show);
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
    // (As big to the eye wherever it is on the pane: so wide there for its distance from the eye.)
    const [x, v] = show.mark.at;
    const centre = plateAt([x, v]);
    const toEye = Math.hypot(centre[0] - show.eye[0], centre[1] - show.eye[1], centre[2] - show.eye[2]);
    // (Its diamond, ticks and all, some 86 px of its 128: that so wide.)
    const s = 2 * toEye * Math.tan(show.wide / 2) * (SIZE.h / 86);
    // (Towards the eye off the pane: its way out, or against it.)
    const side = Math.sign((show.eye[0] - centre[0]) * PLATE.out[0] + (show.eye[1] - centre[1]) * PLATE.out[1] + (show.eye[2] - centre[2]) * PLATE.out[2]) || 1;
    // (Its picture's left at the pane's greater across, the jumper's port being on his left as he looks out: read, not mirrored.)
    const [x0, x1, v0, v1] = [x + s / 2, x + s / 2 - (s * SIZE.w) / SIZE.h, v - s / 2, v + s / 2];
    const corner = (px: number, pv: number, u: number, w: number) => [...plateAt([px, pv], side * OFF), u, w, px, pv];
    const data = new Float32Array([...corner(x0, v1, 0, 0), ...corner(x0, v0, 0, 1), ...corner(x1, v1, 1, 0), ...corner(x1, v1, 1, 0), ...corner(x0, v0, 0, 1), ...corner(x1, v0, 1, 1)]);
    if (!this.vao) {
      this.vao = gl.createVertexArray();
      this.buffer = gl.createBuffer();
      gl.bindVertexArray(this.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 28, 0);
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 2, gl.FLOAT, false, 28, 12);
      gl.enableVertexAttribArray(2);
      gl.vertexAttribPointer(2, 2, gl.FLOAT, false, 28, 20);
      gl.bindVertexArray(null);
    } else {
      gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, data);
    }
  }

  /** On the pane where the jumper is (`parked`, lifted so far), seen through `see`; as bright as `bright` (0 to 1), as much of it seen as `seen` (none: not drawn). */
  draw(see: readonly number[], parked: Parked, lift: number, bright: number, seen = 1) {
    const gl = this.gl;
    const program = this.ref.get();
    if (seen <= 0 || !this.shown || !program || !this.texture || !this.vao || gl.isContextLost()) return;
    const [blend, cull, depth] = [gl.isEnabled(gl.BLEND), gl.isEnabled(gl.CULL_FACE), gl.isEnabled(gl.DEPTH_TEST)];
    const test = gl.getParameter(gl.DEPTH_FUNC) as number;
    gl.useProgram(program.program);
    gl.activeTexture(gl.TEXTURE0 + UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.uniform1i(program.u.u_mark!, UNIT);
    gl.uniform2fv(program.u.u_glass!, new Float32Array(GLASS.flatMap((p) => [p[0], p[1]])));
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
    gl.drawArrays(gl.TRIANGLES, 0, 6);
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
