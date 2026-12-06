// The rippling event horizon's renderer (lib/eventHorizon.ts's shaders; features/gate/EventHorizon.tsx places it):
// a layer of the scene's canvas between the wormhole's gradient and the iris (lib/glCompositor.ts, docs/GL_PLAN.md
// phase 3), or a canvas of its own (the tuning page, the benches, the previews). It also measures the light the
// surface gives off, for the ground and the air round the gate (lib/horizonGlow.ts).
import type { Veil } from './gateLight.ts';
import { FRAGMENT_SHADER, HORIZON_UNIFORMS, PHASE_SHADER, VERTEX_SHADER, horizonAlpha, waveUniforms, type HorizonParams } from './eventHorizon.ts';
import { GL_ATTRIBUTES, releaseSurface, surfaceFor, type Surface } from './glSurface.ts';
import { GlowMeter, currentFlash, discAverage, publishGlow } from './horizonGlow.ts';

/** The side of the small copy of the surface measured for its light (lib/horizonGlow.ts). */
const METER_PX = 48;

/**
 * Measures the surface's light without stalling: after each frame, the surface is drawn again into a small
 * texture, copied into a buffer the GPU fills on its own time, and read a frame or two later, once a fence
 * says it is there.
 */
function lightMeter(gl: WebGL2RenderingContext) {
  const tex = gl.createTexture();
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, METER_PX, METER_PX, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  const fbo = gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
  const bytes = METER_PX * METER_PX * 4;
  const free: WebGLBuffer[] = [0, 1, 2].map(() => {
    const b = gl.createBuffer()!;
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, b);
    gl.bufferData(gl.PIXEL_PACK_BUFFER, bytes, gl.STREAM_READ);
    return b;
  });
  gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
  const pending: { buf: WebGLBuffer; sync: WebGLSync; at: number }[] = [];
  const pixels = new Uint8Array(bytes);
  return {
    /** Draws the small copy (`draw` draws the surface into whatever is bound) and asks for it back. */
    sample(draw: () => void, at: number) {
      const buf = free.pop();
      if (!buf) return;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.viewport(0, 0, METER_PX, METER_PX);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      draw();
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, buf);
      gl.readPixels(0, 0, METER_PX, METER_PX, gl.RGBA, gl.UNSIGNED_BYTE, 0);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
      if (sync) pending.push({ buf, sync, at });
      else free.push(buf);
    },
    /** The measurements that have arrived, oldest first: when each was asked for, and the surface's average colour. */
    collect(take: (at: number, avg: [number, number, number]) => void) {
      while (pending.length) {
        const first = pending[0]!;
        const state = gl.clientWaitSync(first.sync, 0, 0);
        if (state === gl.TIMEOUT_EXPIRED) return;
        pending.shift();
        gl.deleteSync(first.sync);
        if (state !== gl.WAIT_FAILED) {
          gl.bindBuffer(gl.PIXEL_PACK_BUFFER, first.buf);
          gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, pixels);
          gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
          take(first.at, discAverage(pixels, METER_PX));
        }
        free.push(first.buf);
      }
    },
    release() {
      for (const p of pending) {
        gl.deleteSync(p.sync);
        free.push(p.buf);
      }
      for (const b of free) gl.deleteBuffer(b);
      gl.deleteFramebuffer(fbo);
      gl.deleteTexture(tex);
    },
  };
}

function program(gl: WebGL2RenderingContext, fragment: string): WebGLProgram {
  const p = gl.createProgram()!;
  for (const [type, source] of [[gl.VERTEX_SHADER, VERTEX_SHADER], [gl.FRAGMENT_SHADER, fragment]] as const) {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, source);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(`event horizon shader: ${gl.getShaderInfoLog(s)}`);
    gl.attachShader(p, s);
    gl.deleteShader(s);
  }
  gl.bindAttribLocation(p, 0, 'a_pos');
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(`event horizon program: ${gl.getProgramInfoLog(p)}`);
  return p;
}

/** What the surface shows this frame. */
export type HorizonState = {
  params: HorizonParams;
  /** The click ripples (disc coordinates, y up; `at`: performance.now() ms). */
  waves: { x: number; y: number; at: number }[];
  /** While the gate closes, ms until it goes dark, else null. */
  untilDark: number | null;
  veil: Veil | null;
  /** Its size: pixels drawn across, and CSS pixels on the page. */
  px: number;
  size: number;
};

export class HorizonRenderer {
  private gl: WebGL2RenderingContext;
  readonly surface: Surface;
  private prog: WebGLProgram;
  private phaseProg: WebGLProgram;
  private vao: WebGLVertexArrayObject;
  private phaseMap: WebGLTexture | null = null;
  private px = 0;
  private u: Record<string, WebGLUniformLocation | null> = {};
  private look: (readonly [string, WebGLUniformLocation | null])[];
  private meter: ReturnType<typeof lightMeter> | null;
  private glow = new GlowMeter();
  private measuredAt = -Infinity;
  private alpha = 0;
  private drawnAt = -Infinity;
  /** The surface's own clock, run at the look's speed (so a change of speed does not jump). */
  private clock = Math.random() * 1000;
  private readonly shown = performance.now();
  private readonly still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  private done = false;

  /** A renderer on `target` (`measure`: its light measured for the ground), or null without WebGL2. */
  static create(target: HTMLCanvasElement | Surface, measure = true, power?: WebGLPowerPreference): HorizonRenderer | null {
    const surface = surfaceFor(target, power ? { ...GL_ATTRIBUTES, powerPreference: power } : GL_ATTRIBUTES);
    if (!surface) return null;
    try {
      return new HorizonRenderer(surface, measure);
    } catch (e) {
      console.warn(e);
      return null;
    }
  }

  private constructor(surface: Surface, measure: boolean) {
    this.surface = surface;
    const gl = (this.gl = surface.gl);
    this.prog = program(gl, FRAGMENT_SHADER);
    this.phaseProg = program(gl, PHASE_SHADER);
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    for (const name of ['u_time', 'u_alpha', 'u_waves', 'u_px', 'u_sheen', 'u_veil', 'u_phaseMap']) this.u[name] = gl.getUniformLocation(this.prog, name);
    this.look = HORIZON_UNIFORMS.map((key) => [key, gl.getUniformLocation(this.prog, `u_${key}`)] as const);
    this.meter = measure ? lightMeter(gl) : null;
  }

  /** Its size: `px` pixels across, `size` CSS pixels on the page. The phase of each place drawn again at that size. */
  private place(px: number, size: number) {
    this.surface.place(px, px, { x: 0, y: 0, w: size, h: size });
    if (px === this.px && this.phaseMap) return;
    this.px = px;
    const gl = this.gl;
    if (this.phaseMap) gl.deleteTexture(this.phaseMap);
    const map = (this.phaseMap = gl.createTexture());
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, map);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, px, px, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const)
      gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, map, 0);
    gl.viewport(0, 0, px, px);
    gl.disable(gl.BLEND);
    gl.useProgram(this.phaseProg);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    gl.deleteFramebuffer(fbo);
    this.done = false;
  }

  /** Draws a frame at `now` (the beat's time, ms). */
  draw(now: number, state: HorizonState) {
    const gl = this.gl;
    if (gl.isContextLost()) return;
    this.place(state.px, state.size);
    this.meter?.collect((at, avg) => {
      const g = this.glow.add(avg, this.measuredAt > -Infinity ? (at - this.measuredAt) / 1000 : 0);
      this.measuredAt = at;
      publishGlow({ color: g.color, level: g.level * this.alpha });
    });
    // With reduced motion, still once it has faded in (and the fade out while closing).
    if (this.done && state.untilDark === null) return;
    const p = state.params;
    if (!this.still && this.drawnAt > -Infinity) this.clock += (Math.min(now - this.drawnAt, 100) / 1000) * p.speed;
    this.drawnAt = now;
    this.alpha = horizonAlpha(now - this.shown, state.untilDark);
    this.surface.bind();
    gl.disable(gl.BLEND);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(this.prog);
    gl.bindVertexArray(this.vao);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.phaseMap);
    gl.uniform1i(this.u.u_phaseMap!, 0);
    for (const [key, at] of this.look) {
      const v = p[key as keyof HorizonParams];
      if (Array.isArray(v)) gl.uniform3f(at, v[0]!, v[1]!, v[2]!);
      else gl.uniform1f(at, v as number);
    }
    gl.uniform1f(this.u.u_time!, this.clock);
    gl.uniform1f(this.u.u_alpha!, this.alpha);
    gl.uniform1f(this.u.u_px!, 2 / this.px);
    gl.uniform4fv(this.u.u_waves!, waveUniforms(state.waves, now));
    const lightning = currentFlash();
    gl.uniform2f(this.u.u_sheen!, this.still ? 0 : lightning.brightness, lightning.side);
    const v = state.veil;
    gl.uniform4f(this.u.u_veil!, v ? v.color.r / 255 : 0, v ? v.color.g / 255 : 0, v ? v.color.b / 255 : 0, v ? v.amount : 0);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    if (this.meter && !this.still) {
      // Its own light only: a flash it reflects, or the air in front, is not light it gives off.
      gl.uniform1f(this.u.u_alpha!, 1);
      gl.uniform2f(this.u.u_sheen!, 0, 0);
      gl.uniform4f(this.u.u_veil!, 0, 0, 0, 0);
      gl.uniform1f(this.u.u_px!, 2 / METER_PX);
      this.meter.sample(() => gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4), now);
      this.surface.bind();
    }
    gl.bindVertexArray(null);
    // Nothing measured (reduced motion): the default light, steady, faded with the surface.
    if (this.still || !this.meter) publishGlow({ ...this.glow.glow(), level: this.alpha });
    if (this.still && this.alpha >= 1 && state.untilDark === null) this.done = true;
  }

  dispose() {
    publishGlow(null);
    const gl = this.gl;
    if (!gl.isContextLost()) {
      this.meter?.release();
      gl.deleteTexture(this.phaseMap);
      gl.deleteVertexArray(this.vao);
      gl.deleteProgram(this.prog);
      gl.deleteProgram(this.phaseProg);
    }
    releaseSurface(this.surface);
  }
}
