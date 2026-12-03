// The rippling event horizon (lib/eventHorizon.ts), a WebGL canvas over the art's wormhole disc. Without
// WebGL, or if the context is lost, it draws nothing and the art's flat gradient shows instead.
import { useEffect, useRef } from 'react';
import { FRAGMENT_SHADER, FRAME_MS, HORIZON, VERTEX_SHADER, horizonAlpha } from '../../lib/eventHorizon.ts';

function program(gl: WebGLRenderingContext): WebGLProgram | null {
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
  const fs = shader(gl.FRAGMENT_SHADER, FRAGMENT_SHADER);
  const p = gl.createProgram();
  if (!vs || !fs || !p) return null;
  gl.attachShader(p, vs);
  gl.attachShader(p, fs);
  gl.linkProgram(p);
  return gl.getProgramParameter(p, gl.LINK_STATUS) ? p : null;
}

/**
 * `size`: the gate's size in CSS pixels. `untilDark`: while the gate closes, when it goes dark (a function of
 * the clock, read every frame), else null.
 */
export function EventHorizon({ size, untilDark }: { size: number; untilDark: () => number | null }) {
  const box = useRef<HTMLDivElement>(null);
  const dark = useRef(untilDark);
  dark.current = untilDark;
  const k = size / 800;
  const diameter = HORIZON.r * 2 * k;

  useEffect(() => {
    // Each run makes its own canvas and lets go of it at the end: a canvas whose context was let go of
    // cannot draw again (React runs effects twice in development, and again when the size changes).
    const holder = box.current;
    if (!holder) return;
    const el = document.createElement('canvas');
    el.style.cssText = 'display:block;width:100%;height:100%';
    holder.append(el);
    const ratio = Math.min(window.devicePixelRatio || 1, 2);
    const px = Math.max(1, Math.round(diameter * ratio));
    el.width = px;
    el.height = px;
    const gl = el.getContext('webgl', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false, powerPreference: 'low-power' });
    const prog = gl && program(gl);
    if (!gl || !prog) {
      el.remove();
      return;
    }
    gl.useProgram(prog);
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    const pos = gl.getAttribLocation(prog, 'a_pos');
    gl.enableVertexAttribArray(pos);
    gl.vertexAttribPointer(pos, 2, gl.FLOAT, false, 0, 0);
    const uTime = gl.getUniformLocation(prog, 'u_time');
    const uAlpha = gl.getUniformLocation(prog, 'u_alpha');
    gl.uniform1f(gl.getUniformLocation(prog, 'u_px'), 2 / px);
    gl.viewport(0, 0, px, px);
    gl.clearColor(0, 0, 0, 0);

    const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const shown = performance.now();
    // Each opening starts at another moment of the loop, so two gates never ripple in step.
    const offset = Math.random() * 1000;
    let frame = 0;
    let last = -Infinity;
    let lost = false;
    const draw = (now: number) => {
      frame = requestAnimationFrame(draw);
      if (lost || now - last < FRAME_MS - 2) return;
      last = now;
      const alpha = horizonAlpha(now - shown, dark.current());
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.uniform1f(uTime, still ? offset : offset + (now - shown) / 1000);
      gl.uniform1f(uAlpha, alpha);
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
      gl.deleteProgram(prog);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      el.remove();
    };
  }, [diameter]);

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
