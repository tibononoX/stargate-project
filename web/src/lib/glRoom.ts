// The gate's light on the SGC's gate room (lib/gateSpill.ts): the wall behind Earth's gate, which is the page's own plain colour (the
// live app's: no room is drawn), lit by the event horizon, the kawoosh and the chevrons. Drawn only while something is lit; what it
// doesn't light is that same colour, so it has no edge. In the show the gate's blue is then most of the light there is: the rest dims a little, as the eye gets used to it.
import { SPILL_GLSL, setSpill, spillMoves, wavesOf } from './glSpill.ts';
import type { Spill } from './gateSpill.ts';
import { requestProgram, type ProgramRef } from './glProgram.ts';
import { releaseSurface, surfaceFor, type Surface } from './glSurface.ts';

/** The page's colour there (app.css, body), and how far behind the ring the wall is, m. */
export const WALL = [121 / 255, 110 / 255, 103 / 255] as const;
const BEHIND = 3.2;
/** How much the room dims while the event horizon lights it. */
const DIMS = 0.6;
/** How much more of the gate's light it takes than open ground: the walls throw it back at one another. */
const CLOSED_IN = 3.2;
/** The wall is still drawn this long after the warning light is put out, as that fades (lib/glWarning.ts), ms. */
const FADES = 1500;
/** Drawn again this often as its light moves, ms. */
const EVERY = 30;

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec2 u_size;
out vec2 v_pos;
void main() {
  v_pos = a_unit * u_size;
  gl_Position = vec4(a_unit.x * 2.0 - 1.0, 1.0 - 2.0 * a_unit.y, 0.0, 1.0);
}`;
const FS = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform vec4 u_eye;
uniform float u_away;
uniform float u_dims;
${SPILL_GLSL}
out vec4 o;
void main() {
  float k = (u_away + ${BEHIND.toFixed(1)}) / u_eye.z;
  vec3 blue;
  vec3 orange;
  vec3 p = vec3((v_pos.x - u_eye.x) * k, u_eye.w - (v_pos.y - u_eye.y) * k, -${BEHIND.toFixed(1)});
  spillAt(p, vec3(0.0, 0.0, 1.0), blue, orange);
  blue *= shimmer(p);
  vec3 wall = vec3(${WALL.map((c) => c.toFixed(5)).join(', ')});
  vec3 c = wall * (1.0 - u_dims);
  vec3 lit = spilled(wall, blue * ${CLOSED_IN.toFixed(1)}, orange);
  o = vec4(c + lit * (1.0 - c), 1.0);
}`;

export class RoomRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private quad: WebGLVertexArrayObject;
  private corners: WebGLBuffer;
  private drawnAt = -Infinity;
  private drawn = '';
  private warnedAt = -Infinity;

  static create(target: HTMLCanvasElement | Surface): RoomRenderer | null {
    const surface = surfaceFor(target);
    return surface && new RoomRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    const gl = (this.gl = surface.gl);
    this.ref = requestProgram(gl, VS, FS);
    this.quad = gl.createVertexArray()!;
    this.corners = gl.createBuffer()!;
    gl.bindVertexArray(this.quad);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.corners);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  get failed() {
    return this.ref.failed;
  }

  /** Draws the room as the gate lights it, or plain for the warning light to fall on (`warned`): `level`, the event horizon's (0 to 1), `ms`, the server's time, `now`, the beat's. */
  draw(view: { width: number; height: number }, spill: Spill | null, warned: boolean, level: number, ms: number, now: number) {
    const gl = this.gl;
    if (warned) this.warnedAt = now;
    const wall = now - this.warnedAt < FADES;
    const moves = !!spill && spillMoves(spill, level);
    const key = spill ? [view.width, view.height, spill.eye.cx, spill.eye.horizon, spill.eye.focal, spill.shine.chevrons.length, ...spill.shine.orange, spill.shine.reach, moves].join() : wall ? [view.width, view.height].join() : '';
    if (key === this.drawn && (!moves || now - this.drawnAt < EVERY)) return;
    const program = this.ref.get();
    const waves = wavesOf(gl).now(this.quad);
    if (!program || !waves || gl.isContextLost()) return;
    this.drawn = key;
    this.drawnAt = now;
    // (Half its size: nothing in it is sharp.)
    this.surface.place(Math.round(view.width / 2), Math.round(view.height / 2), { x: 0, y: 0, w: view.width, h: view.height });
    this.surface.bind();
    if (wall) gl.clearColor(...WALL, 1);
    else gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (!spill) return;
    gl.disable(gl.BLEND);
    gl.useProgram(program.program);
    gl.uniform2f(program.u.u_size!, view.width, view.height);
    gl.uniform4f(program.u.u_eye!, spill.eye.cx, spill.eye.horizon, spill.eye.focal, spill.eye.eye);
    gl.uniform1f(program.u.u_away!, spill.eye.distance);
    gl.uniform1f(program.u.u_dims!, spill.shine.horizon ? DIMS * Math.min(1, 1.6 * level) : 0);
    setSpill(gl, program, spill, level, ms, waves, 0);
    gl.bindVertexArray(this.quad);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
  }

  dispose() {
    this.gl.deleteVertexArray(this.quad);
    this.gl.deleteBuffer(this.corners);
    releaseSurface(this.surface);
  }
}
