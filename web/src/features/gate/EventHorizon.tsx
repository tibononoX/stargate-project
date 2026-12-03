// The rippling event horizon (lib/eventHorizon.ts), a WebGL canvas over the art's wormhole disc. Without
// WebGL, or if the context is lost, it draws nothing and the art's flat gradient shows instead.
import { useEffect, useImperativeHandle, useRef, type Ref } from 'react';
import type { Veil } from '../../lib/gateLight.ts';
import { GlowMeter, currentFlash, discAverage, publishGlow } from '../../lib/horizonGlow.ts';
import { FRAGMENT_SHADER, FRAME_MS, HORIZON, HORIZON_DEFAULTS, HORIZON_UNIFORMS, MAX_WAVES, PHASE_SHADER, VERTEX_SHADER, WAVE_SECONDS, horizonAlpha, waveUniforms, type HorizonParams } from '../../lib/eventHorizon.ts';

function program(gl: WebGLRenderingContext, fragment: string): WebGLProgram | null {
  const shader = (type: number, source: string) => {
    const s = gl.createShader(type);
    if (!s) return null;
    gl.shaderSource(s, source);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
      console.warn('event horizon shader:', gl.getShaderInfoLog(s));
      return null;
    }
    return s;
  };
  const vs = shader(gl.VERTEX_SHADER, VERTEX_SHADER);
  const fs = shader(gl.FRAGMENT_SHADER, fragment);
  const p = gl.createProgram();
  if (!vs || !fs || !p) return null;
  gl.attachShader(p, vs);
  gl.attachShader(p, fs);
  gl.linkProgram(p);
  return gl.getProgramParameter(p, gl.LINK_STATUS) ? p : null;
}

/**
 * Pixels drawn per CSS pixel: at least 2 (on a screen of 1 or 1.5 the browser scales it down, which smooths the
 * fine glints: drawn at such a screen's own resolution they flickered at their edges); on a screen already that
 * dense (phones), its own resolution, up to 3: more is drawn and then thrown away.
 */
export const horizonResolution = () => Math.min(3, Math.max(2, window.devicePixelRatio || 1));

/** What the gate can do with the surface: ripple it from a point on the screen (a click). */
export type HorizonHandle = { ripple: (clientX: number, clientY: number) => void };

/** The side of the small copy of the surface measured for its light (lib/horizonGlow.ts). */
const METER_PX = 48;

/**
 * Measures the surface's light without stalling: after each frame, the surface is drawn again into a small
 * texture, copied into a buffer the GPU fills on its own time, and read a frame or two later, once a fence
 * says it is there (WebGL2 only; under WebGL1 the light stays steady).
 */
function lightMeter(gl: WebGL2RenderingContext) {
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, METER_PX, METER_PX, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  const fbo = gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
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
      gl.clear(gl.COLOR_BUFFER_BIT);
      draw();
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, buf);
      gl.readPixels(0, 0, METER_PX, METER_PX, gl.RGBA, gl.UNSIGNED_BYTE, 0);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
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

/**
 * `size`: the gate's size in CSS pixels. `untilDark`: while the gate closes, when it goes dark (a function of
 * the clock, read every frame), else null. `params`: the look (the defaults unless the tuning page sets them),
 * read every frame, so they change live. `resolution`: pixels drawn per CSS pixel (`horizonResolution` by default).
 * `ref`: `ripple(x, y)` sends a ripple out from that point of the screen, if it is on the surface.
 */
export function EventHorizon({
  size,
  untilDark,
  params = HORIZON_DEFAULTS,
  resolution,
  veil = null,
  ref,
}: {
  size: number;
  untilDark: () => number | null;
  params?: HorizonParams;
  resolution?: number;
  /** The air in front of the gate (lib/gateLight.ts Veil), already reduced to what hides the surface. */
  veil?: Veil | null;
  ref?: Ref<HorizonHandle>;
}) {
  const air = useRef(veil);
  air.current = veil;
  const waves = useRef<{ x: number; y: number; at: number }[]>([]);
  const look = useRef(params);
  look.current = params;
  const box = useRef<HTMLDivElement>(null);
  const dark = useRef(untilDark);
  dark.current = untilDark;
  const k = size / 800;
  const diameter = HORIZON.r * 2 * k;

  useImperativeHandle(
    ref,
    () => ({
      ripple(clientX, clientY) {
        const rect = box.current?.getBoundingClientRect();
        if (!rect || rect.width === 0 || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
        const half = rect.width / 2;
        // Disc coordinates as the shader's, y up.
        const x = (clientX - rect.left - half) / half;
        const y = -(clientY - rect.top - half) / half;
        if (x * x + y * y > 1) return;
        const now = performance.now();
        waves.current = [...waves.current.filter((w) => now - w.at < WAVE_SECONDS * 1000), { x, y, at: now }].slice(-MAX_WAVES);
      },
    }),
    [],
  );

  useEffect(() => {
    // Each run makes its own canvas and lets go of it at the end: a canvas whose context was let go of
    // cannot draw again (React runs effects twice in development, and again when the size changes).
    const holder = box.current;
    if (!holder) return;
    const el = document.createElement('canvas');
    el.style.cssText = 'display:block;width:100%;height:100%';
    holder.append(el);
    const ratio = resolution ?? horizonResolution();
    const px = Math.max(1, Math.round(diameter * ratio));
    el.width = px;
    el.height = px;
    const attributes: WebGLContextAttributes = { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false, powerPreference: 'low-power' };
    // WebGL2 when there is one (the light meter needs it; the shaders are the same), else WebGL1.
    const gl2 = el.getContext('webgl2', attributes);
    const gl: WebGLRenderingContext | null = gl2 ?? el.getContext('webgl', attributes);
    const prog = gl && program(gl, FRAGMENT_SHADER);
    const phaseProg = gl && program(gl, PHASE_SHADER);
    if (!gl || !prog || !phaseProg) {
      el.remove();
      return;
    }
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    const quad = (pr: WebGLProgram) => {
      const pos = gl.getAttribLocation(pr, 'a_pos');
      gl.enableVertexAttribArray(pos);
      gl.vertexAttribPointer(pos, 2, gl.FLOAT, false, 0, 0);
    };
    gl.viewport(0, 0, px, px);
    // The phase of each place, drawn once into a texture the size of the canvas (PHASE_SHADER).
    const phaseMap = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, phaseMap);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, px, px, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const)
      gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, phaseMap, 0);
    gl.useProgram(phaseProg);
    quad(phaseProg);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(fbo);
    gl.deleteProgram(phaseProg);
    gl.useProgram(prog);
    quad(prog);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, phaseMap);
    gl.uniform1i(gl.getUniformLocation(prog, 'u_phaseMap'), 0);
    const uTime = gl.getUniformLocation(prog, 'u_time');
    const uLook = HORIZON_UNIFORMS.map((key) => [key, gl.getUniformLocation(prog, `u_${key}`)] as const);
    const uAlpha = gl.getUniformLocation(prog, 'u_alpha');
    const uWaves = gl.getUniformLocation(prog, 'u_waves');
    const uPx = gl.getUniformLocation(prog, 'u_px');
    const uSheen = gl.getUniformLocation(prog, 'u_sheen');
    const uVeil = gl.getUniformLocation(prog, 'u_veil');
    gl.uniform1f(uPx, 2 / px);
    gl.clearColor(0, 0, 0, 0);

    const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const shown = performance.now();
    // Each opening starts at another moment of the loop, so two gates never ripple in step.
    const offset = Math.random() * 1000;
    let frame = 0;
    let last = -Infinity;
    // The surface's own clock, run at the look's speed (so a change of speed does not jump).
    let clock = offset;
    let lost = false;
    // At most 60 frames a second on any screen (the owner's rule): a frame is drawn once a 60th of a second has
    // passed since the last one's slot, keeping the beat on 90, 120 or 144 Hz screens (never above 60).
    let drawnAt = -Infinity;
    // The light it casts (lib/horizonGlow.ts): measured from a small copy of each frame, at full strength (the
    // fade is applied to the result), so the fade in and out don't disturb the mean the flicker is taken from.
    const meter = gl2 && lightMeter(gl2);
    // Making the meter bound its own texture: the phase map goes back on the shader's unit.
    gl.bindTexture(gl.TEXTURE_2D, phaseMap);
    const glow = new GlowMeter();
    let measuredAt = -Infinity;
    let alpha = 0;
    const draw = (now: number) => {
      frame = requestAnimationFrame(draw);
      if (lost) return;
      meter?.collect((at, avg) => {
        const g = glow.add(avg, measuredAt > -Infinity ? (at - measuredAt) / 1000 : 0);
        measuredAt = at;
        publishGlow({ color: g.color, level: g.level * alpha });
      });
      if (last > -Infinity) {
        const since = now - last;
        if (since < FRAME_MS - 1) return;
        // The slot moves on by whole 60ths of a second (at most one frame per slot); after a long stall, from now.
        last += FRAME_MS * Math.max(1, Math.floor((since + 1) / FRAME_MS));
        if (now - last > FRAME_MS) last = now;
      } else last = now;
      const p = look.current;
      if (!still && drawnAt > -Infinity) clock += (Math.min(now - drawnAt, 100) / 1000) * p.speed;
      drawnAt = now;
      alpha = horizonAlpha(now - shown, dark.current());
      gl.clear(gl.COLOR_BUFFER_BIT);
      for (const [key, at] of uLook) {
        const v = p[key];
        if (Array.isArray(v)) gl.uniform3f(at, v[0], v[1], v[2]);
        else gl.uniform1f(at, v);
      }
      gl.uniform1f(uTime, clock);
      gl.uniform1f(uAlpha, alpha);
      gl.uniform4fv(uWaves, waveUniforms(waves.current, now));
      const lightning = currentFlash();
      gl.uniform2f(uSheen, still ? 0 : lightning.brightness, lightning.side);
      const v = air.current;
      gl.uniform4f(uVeil, v ? v.color.r / 255 : 0, v ? v.color.g / 255 : 0, v ? v.color.b / 255 : 0, v ? v.amount : 0);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      if (meter && !still) {
        // Its own light only: a flash it reflects, or the air in front, is not light it gives off.
        gl.uniform1f(uAlpha, 1);
        gl.uniform2f(uSheen, 0, 0);
        gl.uniform4f(uVeil, 0, 0, 0, 0);
        gl.uniform1f(uPx, 2 / METER_PX);
        meter.sample(() => gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4), now);
        gl.viewport(0, 0, px, px);
        gl.uniform1f(uPx, 2 / px);
      }
      // Nothing measured (reduced motion, or WebGL1): the default light, steady, faded with the surface.
      if (still || !meter) publishGlow({ ...glow.glow(), level: alpha });
      // With reduced motion, one frame once it has faded in (and the fade out while closing).
      if (still && alpha >= 1 && dark.current() === null) cancelAnimationFrame(frame);
    };
    const onLost = (e: Event) => {
      e.preventDefault();
      lost = true;
      gl.clear(gl.COLOR_BUFFER_BIT);
    };
    el.addEventListener('webglcontextlost', onLost);
    frame = requestAnimationFrame(draw);
    return () => {
      cancelAnimationFrame(frame);
      publishGlow(null);
      meter?.release();
      el.removeEventListener('webglcontextlost', onLost);
      gl.deleteBuffer(buffer);
      gl.deleteTexture(phaseMap);
      gl.deleteProgram(prog);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      el.remove();
    };
  }, [diameter, resolution]);

  return (
    <div
      ref={box}
      aria-hidden="true"
      style={{
        position: 'absolute',
        left: (HORIZON.cx - HORIZON.r) * k,
        top: (HORIZON.cy - HORIZON.r) * k,
        width: diameter,
        height: diameter,
        pointerEvents: 'none',
      }}
    />
  );
}
