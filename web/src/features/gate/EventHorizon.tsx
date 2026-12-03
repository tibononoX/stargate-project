// The rippling event horizon (lib/eventHorizon.ts), a WebGL canvas over the art's wormhole disc. Without
// WebGL, or if the context is lost, it draws nothing and the art's flat gradient shows instead.
import { useEffect, useImperativeHandle, useRef, type Ref } from 'react';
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
  ref,
}: {
  size: number;
  untilDark: () => number | null;
  params?: HorizonParams;
  resolution?: number;
  ref?: Ref<HorizonHandle>;
}) {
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
    const gl = el.getContext('webgl', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false, powerPreference: 'low-power' });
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
    gl.uniform1f(gl.getUniformLocation(prog, 'u_px'), 2 / px);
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
    const draw = (now: number) => {
      frame = requestAnimationFrame(draw);
      if (lost) return;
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
      const alpha = horizonAlpha(now - shown, dark.current());
      gl.clear(gl.COLOR_BUFFER_BIT);
      for (const [key, at] of uLook) {
        const v = p[key];
        if (Array.isArray(v)) gl.uniform3f(at, v[0], v[1], v[2]);
        else gl.uniform1f(at, v);
      }
      gl.uniform1f(uTime, clock);
      gl.uniform1f(uAlpha, alpha);
      gl.uniform4fv(uWaves, waveUniforms(waves.current, now));
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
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
