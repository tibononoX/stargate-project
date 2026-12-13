// The rippling event horizon's renderer (lib/eventHorizon.ts's shaders; features/gate/EventHorizon.tsx places it):
// a layer of the scene's canvas between the wormhole's gradient and the iris (lib/glCompositor.ts, docs/GL_PLAN.md
// phase 3), or a canvas of its own (the tuning page, the benches, the previews). It also measures the light the
// surface gives off, for the ground and the air round the gate (lib/horizonGlow.ts).
import { HORIZON_RADIUS } from './gateShine.ts';
import type { Veil } from './gateLight.ts';
import { MAX_WAVES, WAVE_SECONDS, FOAM_SHADER, FOAM_VERTEX, FRAGMENT_SHADER, HORIZON_UNIFORMS, PHASE_SHADER, VERTEX_SHADER, horizonAlpha, waveUniforms, type HorizonParams, type Wave } from './eventHorizon.ts';
import { requestProgram, resolveAll, type Program, type Sources } from './glProgram.ts';
import { Blur } from './glBlur.ts';
import { GL_ATTRIBUTES, releaseSurface, surfaceFor, type Surface } from './glSurface.ts';
import { DEFAULT_GLOW_COLOR, GlowMeter, currentFlash, discAverage, publishClock, publishGlow, type HorizonGlow } from './horizonGlow.ts';
import { SHUTS, VORTEX_DEFAULTS, WHEN, behindAt, discAt, discSmear, flecksAt, glowOf, hazeAt, ownOf, pulledAt, sided, stirAt, swellAt, whitenAt, type DiscLook, type Own, type Passage, type VortexParams } from './vortex.ts';

/** The waves the vortex makes as it sinks back into the surface's middle: from when (ms from when it is back in), how strong. */
const SINKS = [{ from: -250, strong: 1.6 }, { from: 130, strong: 1.2 }] as const;
/** How far the plain softness reaches at its most, of the disc's width. */
export const HAZE = 0.03;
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

/** Its programs: lib/glVortex.ts has them ready ahead, so that they are there as the gate opens. */
export const HORIZON_SOURCES = {
  surface: [FOAM_VERTEX, FRAGMENT_SHADER],
  phase: [VERTEX_SHADER, PHASE_SHADER],
  foam: [FOAM_VERTEX, FOAM_SHADER],
} as const satisfies Record<string, Sources>;
const horizonPrograms = (gl: WebGL2RenderingContext) => ({
  surface: requestProgram(gl, ...HORIZON_SOURCES.surface),
  phase: requestProgram(gl, ...HORIZON_SOURCES.phase),
  foam: requestProgram(gl, ...HORIZON_SOURCES.foam),
});

/** What the surface shows this frame. */
export type HorizonState = {
  params: HorizonParams;
  /** How it opens and closes (lib/vortex.ts). */
  vortex: VortexParams;
  /** The click ripples (disc coordinates, y up; `at`: performance.now() ms). */
  waves: Wave[];
  /** What the wormhole is doing (server time), and how long it has, ms. */
  passage: Passage;
  ms: number;
  veil: Veil | null;
  /** Its size: pixels drawn across, and CSS pixels on the page. */
  px: number;
  size: number;
  /** How it is bent (lib/vortex.ts bendAt, in its radius), where it is drawn so. */
  bent?: readonly [number, number, number];
};

/** The fine ripples the vortex sends over it as it sinks back in, with those already there. */
export function wavesOf(ms: number, now: number, { fineWaves, waveStart }: Pick<VortexParams, 'fineWaves' | 'waveStart'>, others: Wave[]): Wave[] {
  const sinking = fineWaves > 0 ? SINKS.map(({ from, strong }) => ({ x: 0, y: 0, at: now - (ms - (WHEN.flat + waveStart + from)), strong: strong * fineWaves })).filter((w) => w.at < now && now - w.at < WAVE_SECONDS * 1000) : [];
  return sinking.length ? [...sinking, ...others.slice(sinking.length - MAX_WAVES)] : others;
}

/** How much of the surface is its calm water: none under its froth (`froth` 0.6 and up: its flakes), its deep water, or the white it closes in. */
export function calmShown(look: DiscLook | null, kind: Passage['kind'], ms: number, vortex: VortexParams, deep: number): number {
  if (!look) return 1;
  if (!look.surface) return 0;
  if (kind === 'closing') return 1 - whitenAt(ms, vortex).pale;
  const k = (v: number) => Math.min(1, Math.max(0, v));
  return k(1 - Math.max(look.froth[0], look.froth[1]) / 0.6) * (1 - k(deep));
}

export class HorizonRenderer {
  private gl: WebGL2RenderingContext;
  readonly surface: Surface;
  private refs: ReturnType<typeof horizonPrograms>;
  private programs: Record<'surface' | 'phase' | 'foam', Program> | null = null;
  private vao: WebGLVertexArrayObject;
  private phaseMap: WebGLTexture | null = null;
  private px = 0;
  private meter: ReturnType<typeof lightMeter> | null;
  private blur: Blur;
  private measured = false;
  private glow = new GlowMeter();
  private measuredAt = -Infinity;
  private alpha = 0;
  private drawnAt = -Infinity;
  /** The surface's own clock, run at the look's speed (so a change of speed does not jump). */
  private clock = Math.random() * 1000;
  /** How much of it is its calm water, as last drawn: none under its froth, its deep water or its white (its sheet in 3D stands in waves only there). */
  calm = 1;
  /** Since when it is drawn, and whether it was found open then. */
  private shown: { at: number; open: boolean } | null = null;
  private readonly still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  private done = false;
  /** Says nothing of its light where the land listens (horizonGlow.ts): one drawn only to have its programs ready, the gate's light left to the real one. */
  private readonly quiet: boolean;

  /** A renderer on `target` (`measure`: its light measured for the ground; `quiet`: its light never published), or null without WebGL2. */
  static create(target: HTMLCanvasElement | Surface, measure = true, power?: WebGLPowerPreference, quiet = false): HorizonRenderer | null {
    const surface = surfaceFor(target, power ? { ...GL_ATTRIBUTES, powerPreference: power } : GL_ATTRIBUTES);
    if (!surface) return null;
    try {
      return new HorizonRenderer(surface, measure, quiet);
    } catch (e) {
      console.warn(e);
      return null;
    }
  }

  /** Its light told to the land, unless it is a quiet one. */
  private say(glow: HorizonGlow | null) {
    if (!this.quiet) publishGlow(glow);
  }

  private constructor(surface: Surface, measure: boolean, quiet: boolean) {
    this.quiet = quiet;
    this.surface = surface;
    const gl = (this.gl = surface.gl);
    this.refs = horizonPrograms(gl);
    this.blur = new Blur(gl);
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    this.meter = measure ? lightMeter(gl) : null;
    // (No light on the land until it shines.)
    this.say({ color: DEFAULT_GLOW_COLOR, level: 0 });
  }

  /** Its clock as last drawn, the time its calm water was drawn at (CALM_WATER's t). */
  get time() {
    return this.clock;
  }

  /** Its programs would not compile: the art's gradient shows instead. */
  get failed() {
    return Object.values(this.refs).some((r) => r.failed);
  }

  /** Its size: `px` pixels across, `size` CSS pixels on the page. The phase of each place drawn again at that size. */
  private place(px: number, size: number, phase: Program) {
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
    gl.useProgram(phase.program);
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
    this.programs ??= resolveAll(this.refs).programs;
    if (!this.programs) return;
    this.place(state.px, state.size, this.programs.phase);
    const { kind } = state.passage;
    const { ms } = state;
    const settled = kind === 'opening' && ms >= WHEN.calm;
    this.shown ??= { at: now, open: settled };
    const own = ownOf(state.passage.at, state.vortex);
    const look = this.still ? null : discAt(kind, ms, state.vortex);
    // Its light: the surface's own, measured; while it opens or closes, the foam's too.
    const calm = this.glow.glow();
    this.meter?.collect((at, avg) => {
      const g = this.glow.add(avg, this.measuredAt > -Infinity ? (at - this.measuredAt) / 1000 : 0);
      this.measuredAt = at;
      if (settled && !this.still) this.say({ color: g.color, level: g.level * this.alpha });
    });
    // With reduced motion, still once it has faded in (and the fade out while closing).
    if (this.done && settled) return;
    const p = state.params;
    if (!this.still && this.drawnAt > -Infinity) this.clock += (Math.min(now - this.drawnAt, 100) / 1000) * p.speed;
    this.drawnAt = now;
    if (this.meter) publishClock(this.clock);
    if (this.still) this.alpha = horizonAlpha(settled ? now - this.shown.at : kind === 'opening' ? ms - WHEN.white : Infinity, kind === 'closing' ? SHUTS.gone - ms : null);
    // (Found open, a player arriving: it fades in.)
    else this.alpha = this.shown.open ? horizonAlpha(now - this.shown.at, null) : 1;
    // As it opens, blurred as it moves (lib/glBlur.ts).
    const opens = kind === 'opening' && look !== null && ms < WHEN.clear;
    const smear = opens ? { soft: HAZE * state.vortex.haze * hazeAt(ms) * this.px, disc: discSmear(ms, own.shape, state.vortex.motion) } : null;
    const blurred = smear && (smear.soft > 0.3 || Math.abs(smear.disc[0]) > 0.004 || Math.abs(smear.disc[1]) > 0.004) ? this.blur.target(this.px, this.px) : null;
    if (!opens) this.blur.free();
    (blurred ?? this.surface).bind();
    gl.disable(gl.BLEND);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.bindVertexArray(this.vao);
    const v = state.veil;
    const veil = [v ? v.color.r / 255 : 0, v ? v.color.g / 255 : 0, v ? v.color.b / 255 : 0, v ? v.amount : 0] as const;
    // (Its own glow swells as it closes, and as it settles.)
    const swollen = look && look.swell > 0 ? { ...p, glow: p.glow + 0.4 * look.swell } : p;
    // The vortex sinking back into it sends waves over it, as whoever steps in does, stronger.
    const waves = kind === 'opening' && !this.still ? wavesOf(ms, now, state.vortex, state.waves) : state.waves;
    const [run, high] = swellAt(ms, state.vortex);
    const behind = kind === 'opening' && !this.still ? behindAt(ms, own.shape, HORIZON_RADIUS, state.vortex) : null;
    this.calm = calmShown(look, kind, ms, state.vortex, behind?.water ?? 0);
    if (!look || look.surface) this.drawSurface(this.programs.surface, swollen, { ...state, waves }, now, veil, look ? [look.froth[0], look.froth[1], own.seed, look.froth[2]] : [0, 0, 0, 0], kind === 'opening' && !this.still ? [run, high * state.vortex.waves, ...pulledAt(ms, own.shape, state.vortex)] : [0, 0, 0, 1], look?.loose ?? 0, behind);
    if (look?.foam) this.drawFoam(this.programs.foam, look, ms, own, state.vortex, veil);
    gl.bindVertexArray(null);
    if (blurred) this.blur.lay(this.surface, smear!);
    // Nothing measured (reduced motion): the default light, steady, faded with the surface.
    if (this.still || (settled && !this.meter)) this.say({ ...calm, level: this.alpha });
    else if (look && !settled) {
      const g = glowOf(look, calm.color);
      this.say({ color: g.color, level: g.level * this.alpha });
    }
    if (this.still && this.alpha >= 1 && settled) this.done = true;
  }

  private drawSurface({ program, u }: Program, params: HorizonParams, state: HorizonState, now: number, veil: readonly [number, number, number, number], froth: readonly [number, number, number, number], swell: readonly [number, number, number, number], loose: number, behind: ReturnType<typeof behindAt> | null) {
    const gl = this.gl;
    gl.useProgram(program);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.phaseMap);
    gl.uniform1i(u.u_phaseMap!, 0);
    for (const key of HORIZON_UNIFORMS) {
      const v = params[key as keyof HorizonParams];
      const at = u[`u_${key}`] ?? null;
      if (Array.isArray(v)) gl.uniform3f(at, v[0]!, v[1]!, v[2]!);
      else gl.uniform1f(at, v as number);
    }
    gl.uniform1f(u.u_time!, this.clock);
    gl.uniform1f(u.u_alpha!, this.alpha);
    gl.uniform1f(u.u_px!, 2 / this.px);
    gl.uniform4fv(u.u_waves!, waveUniforms(state.waves, now));
    gl.uniform4f(u.u_froth!, ...froth);
    gl.uniform4f(u.u_swell!, ...swell);
    const { waveWidth, waveRings, waveRough, waveBack } = state.vortex;
    gl.uniform4f(u.u_ring!, 1 / waveWidth, 1 / (waveRings * waveWidth), waveRough, waveBack);
    const { vortex } = state;
    const closing = state.passage.kind === 'closing';
    const ms = this.still ? 0 : state.ms;
    const { stir, flecked } = stirAt(closing ? 0 : ms, vortex);
    gl.uniform3f(u.u_stir!, ...stir);
    gl.uniform4f(u.u_specks!, 0.65 * vortex.behindFlecks, vortex.behindDense, vortex.behindRim, vortex.behindFlecks > 0 ? flecked : 0);
    gl.uniform3f(u.u_speck!, vortex.behindFleckSize, 1.8 * vortex.behindTwinkle * stir[2], vortex.behindBlend);
    const { gather, edge, pale, crinkled, uneven, clock } = whitenAt(closing ? ms : 0, vortex);
    gl.uniform4f(u.u_behind!, behind?.water ?? 0, behind?.base ?? 0, state.vortex.behindMist, state.vortex.behindSpread);
    gl.uniform1f(u.u_behindClock!, behind?.clock ?? 0);
    gl.uniform3f(u.u_bent!, ...(state.bent ?? ([0, 0, 1] as const)));
    gl.uniform2f(u.u_over!, ...(behind?.over ?? ([1, 0] as const)));
    gl.uniform3f(u.u_gather!, ...gather, clock);
    gl.uniform4f(u.u_whiten!, ...edge, pale, crinkled);
    gl.uniform2f(u.u_spill!, vortex.shutBloom, uneven);
    gl.uniform1f(u.u_white!, closing ? vortex.shutWhite : vortex.white);
    // (Its edges as set once it is no longer all white: soft ones would let the blue through.)
    gl.uniform4f(u.u_flakes!, state.vortex.flakes, VORTEX_DEFAULTS.flakeEdge + loose * (state.vortex.flakeEdge - VORTEX_DEFAULTS.flakeEdge), state.vortex.milk, state.vortex.boil);
    const lightning = currentFlash();
    gl.uniform2f(u.u_sheen!, this.still ? 0 : lightning.brightness, lightning.side);
    gl.uniform4f(u.u_veil!, ...veil);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    if (this.meter && !this.still && froth[0] + froth[1] + swell[1] === 0) {
      // Its own light only: a flash it reflects, or the air in front, is not light it gives off.
      gl.uniform1f(u.u_alpha!, 1);
      gl.uniform2f(u.u_sheen!, 0, 0);
      gl.uniform4f(u.u_veil!, 0, 0, 0, 0);
      gl.uniform1f(u.u_px!, 2 / METER_PX);
      this.meter.sample(() => gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4), now);
      this.surface.bind();
    }
  }

  /** The foam over it, or alone. */
  private drawFoam({ program, u }: Program, look: DiscLook, ms: number, own: Own, p: VortexParams, veil: readonly [number, number, number, number]) {
    const gl = this.gl;
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(program);
    gl.uniform1f(u.u_time!, (ms / 1000) * 1.1);
    gl.uniform1f(u.u_px!, 2 / this.px);
    gl.uniform1f(u.u_alpha!, this.alpha);
    // (The closing has its own look.)
    const forms = look.azure === 0;
    const come = forms ? flecksAt(ms, p) : 1;
    gl.uniform3f(u.u_form!, ...(forms ? ([p.glow * come, p.softEdge, p.white] as const) : ([p.shutHalo, p.shutEdge, p.shutWhite] as const)));
    gl.uniform1f(u.u_churn!, forms ? 1 : p.shutChurn);
    // (As small whatever the pieces of the white are.)
    gl.uniform4f(u.u_fleck!, ...(forms ? ([p.fleckSize / p.pieces, p.fleckFront, p.twinkle, come] as const) : ([p.shutFleckSize / p.shutPieces, p.shutReach, p.shutTwinkle, 1] as const)));
    gl.uniform1f(u.u_patch!, own.patch * (forms ? p.pieces : p.shutPieces));
    gl.uniform1f(u.u_seed!, own.seed);
    gl.uniform2f(u.u_side!, Math.cos(own.side), Math.sin(own.side));
    gl.uniform2f(u.u_middle!, ...own.middle);
    gl.uniform1f(u.u_long!, sided(own.long, forms ? p.sides : p.shutSides));
    gl.uniform1f(u.u_azure!, forms ? 0 : Math.max(0.01, p.shutBlue));
    gl.uniform1f(u.u_flecks!, forms ? p.flecks : p.shutFlecks);
    gl.uniform1f(u.u_fleckLong!, sided(own.long, p.fleckSides));
    gl.uniform4f(u.u_mask!, ...look.mask);
    gl.uniform2f(u.u_white!, ...look.white);
    gl.uniform4f(u.u_veil!, ...veil);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.disable(gl.BLEND);
  }

  dispose() {
    this.say(null);
    const gl = this.gl;
    if (!gl.isContextLost()) {
      this.meter?.release();
      gl.deleteTexture(this.phaseMap);
      this.blur.dispose();
      gl.deleteVertexArray(this.vao);
    }
    releaseSurface(this.surface);
  }
}
