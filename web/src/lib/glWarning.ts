// The SGC's warning light while a gate dials in (the owner's request, 2026-12-08): two red lamps turning in the room in front of Earth's gate, as in
// the show, their beams sweeping slowly over all of it: the wall, the gate, the ramp, whoever stands there. Drawn as what becomes of the room's light
// (the compositor multiplies by it): the white light goes down a little, the red comes and goes. One turn every four blasts of the alarm.
// Safe for photosensitive players, keep it so: only the hue moves, the brightness hardly (test/gateAlert.test.ts), and never a saturated red.
import { requestProgram, type ProgramRef } from './glProgram.ts';
import { releaseSurface, surfaceFor, type Surface } from './glSurface.ts';
import type { GateBox } from './mount.ts';

/** A lamp's turn, ms: four times the alarm's loop (assets/sounds/alarms/sgc_offworld-alarm.mp3, 875 ms). */
export const TURN = 3500;
/** What is left of the room's light out of the beams, and in the middle of one: red, green, blue. */
export const REST = [0.74, 0.6, 0.58] as const;
export const BEAM = [1, 0.5, 0.45] as const;
/** The lamps: how far to each side of the gate and in front of the wall, in gate widths. */
const LAMP = { aside: 0.75, before: 0.95 } as const;
/** How long it takes to come up and to go, ms; drawn again this often, ms. */
const FADE = 900;
const EVERY = 30;
/** The wormhole's disc, which shines by itself: its radius, in gate widths, and how soft its edge is. */
const DISC = [0.365, 0.4] as const;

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
// The gate's middle and its width, px; how strong the light is, the lamps' turn (radians), whether they turn, the wormhole shining.
uniform vec3 u_gate;
uniform vec4 u_light;
out vec4 o;
float beam(float x, float lamp, float turn) {
  float way = atan(x - lamp, ${LAMP.before.toFixed(2)});
  float c = max(0.0, cos(way - turn));
  return c * c * c * c;
}
void main() {
  vec2 p = (v_pos - u_gate.xy) / u_gate.z;
  float lit = beam(p.x, -${LAMP.aside.toFixed(2)}, u_light.y) + beam(p.x, ${LAMP.aside.toFixed(2)}, 3.14159 - u_light.y);
  lit = mix(0.4, min(1.0, lit), u_light.z);
  vec3 c = mix(vec3(${REST.join(', ')}), vec3(${BEAM.map((v) => v.toFixed(2)).join(', ')}), lit);
  // (A grain of noise, or its slow shades show as bands.)
  c += (fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - 0.5) / 100.0;
  float k = u_light.x * mix(1.0, smoothstep(${DISC[0].toFixed(3)}, ${DISC[1].toFixed(3)}, length(p)), u_light.w);
  o = vec4(c * k, k);
}`;

export class WarningRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private quad: WebGLVertexArrayObject;
  private corners: WebGLBuffer;
  private level = 0;
  private stepped = -1;
  private drawnAt = -Infinity;
  private clear = true;
  private readonly still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  static create(target: HTMLCanvasElement | Surface): WarningRenderer | null {
    const surface = surfaceFor(target);
    return surface && new WarningRenderer(surface);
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

  /** Draws it on its way to `to` (lib/gateAlert.ts `warningOf`); `shines`: the wormhole is there; `ms`, the server's time, `now`, the beat's. */
  draw(view: { width: number; height: number }, gate: GateBox, to: number, shines: boolean, ms: number, now: number) {
    const step = this.stepped < 0 ? 0 : Math.max(0, now - this.stepped) / FADE;
    this.stepped = now;
    this.level = this.level < to ? Math.min(to, this.level + step) : Math.max(to, this.level - step);
    if (this.level === 0 && this.clear) return;
    if (this.level > 0 && now - this.drawnAt < EVERY) return;
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return;
    this.drawnAt = now;
    // (Half its size: nothing in it is sharp.)
    this.surface.place(Math.round(view.width / 2), Math.round(view.height / 2), { x: 0, y: 0, w: view.width, h: view.height });
    this.surface.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    this.clear = this.level === 0;
    if (this.clear) return;
    gl.disable(gl.BLEND);
    gl.useProgram(program.program);
    gl.uniform2f(program.u.u_size!, view.width, view.height);
    gl.uniform3f(program.u.u_gate!, gate.cx, gate.top + gate.size / 2, gate.size);
    gl.uniform4f(program.u.u_light!, this.level, ((ms % TURN) / TURN) * 2 * Math.PI, this.still ? 0 : 1, shines ? 1 : 0);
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
