// The aurora drawn by the graphics card (the owner's request of 2026-12-05: the scene on WebGL where it fits), as
// app.css draws .scene-aurora: two gradients (curtains: a repeating band at 100deg; a glow: to the bottom), masked
// from transparent to full (35 %) and back (60 %), swaying (translateX ±3 %, skewX ±6deg, eased in and out over 18 s,
// back and forth), faded by the night. CSS blurred the curtains (6 px) on a layer it re-composited every frame; the
// gradients ramp over about 90 px, so the blur only rounds their corners: the shader evaluates them directly.
// The maths is pure (tested); the renderer is a quad with one shader, drawn on the game clock's beat.
import { cubicBezier } from './glLand.ts';
import { parseColor } from './glPath.ts';

/** The sway at `t` s after it appeared: the shift (a share of its width) and the skew (degrees); none when still. */
export function auroraSway(t: number, still: boolean): { shift: number; skew: number } {
  if (still) return { shift: 0, skew: 0 };
  const u = (t / 18) % 2;
  const e = cubicBezier(0.42, 0, 0.58, 1, u < 1 ? u : 2 - u);
  return { shift: -0.03 + 0.06 * e, skew: -6 + 12 * e };
}

/**
 * The curtains' and glow's alpha (0-1) at a point of the aurora's box (x, y in px, the box w × h), in a colour of
 * alpha `a`, before its mask.
 */
export function auroraAlpha(x: number, y: number, w: number, h: number, a = 1): number {
  // repeating-linear-gradient(100deg, transparent 0 6%, c 9%, transparent 14% 22%): along the gradient line.
  const angle = (100 * Math.PI) / 180;
  const dx = Math.sin(angle);
  const dy = -Math.cos(angle);
  const length = Math.abs(w * dx) + Math.abs(h * dy);
  const along = ((x - w / 2) * dx + (y - h / 2) * dy + length / 2) / length;
  const f = ((along % 0.22) + 0.22) % 0.22;
  const curtain = f < 0.06 ? 0 : f < 0.09 ? (f - 0.06) / 0.03 : f < 0.14 ? 1 - (f - 0.09) / 0.05 : 0;
  // linear-gradient(to bottom, transparent, c 45%, transparent).
  const t = y / h;
  const glow = t < 0.45 ? t / 0.45 : (1 - t) / 0.55;
  // The curtains over the glow, both the same colour (each with its alpha).
  return curtain * a + glow * a * (1 - curtain * a);
}

/** The mask (linear-gradient to bottom: transparent, #000 35%, #000 60%, transparent) at y of h. */
export function auroraMask(y: number, h: number): number {
  const t = y / h;
  return t < 0.35 ? t / 0.35 : t <= 0.6 ? 1 : (1 - t) / 0.4;
}

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
out vec2 v_pos;
void main() {
  v_pos = u_box.xy + a_unit * u_box.zw;
  gl_Position = vec4(a_unit.x * 2.0 - 1.0, 1.0 - a_unit.y * 2.0, 0.0, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
in vec2 v_pos;
// The element's box (x, y, w, h) in the scene, its sway (shift px, tan(skew)), its colour and opacity.
uniform vec4 u_el;
uniform vec2 u_sway;
uniform vec4 u_color;
uniform float u_opacity;
out vec4 o;
void main() {
  vec2 c = u_el.xy + u_el.zw * 0.5;
  // Back from the sway (translateX after skewX, about the box's centre) to the box's own coordinates.
  float uy = v_pos.y - c.y;
  float ux = v_pos.x - c.x - u_sway.x - u_sway.y * uy;
  vec2 l = vec2(ux, uy) + u_el.zw * 0.5;
  if (l.x < 0.0 || l.x > u_el.z || l.y < 0.0 || l.y > u_el.w) discard;
  float w = u_el.z;
  float h = u_el.w;
  vec2 d = vec2(sin(radians(100.0)), -cos(radians(100.0)));
  float len = abs(w * d.x) + abs(h * d.y);
  float along = (dot(l - u_el.zw * 0.5, d) + len * 0.5) / len;
  float f = mod(along, 0.22);
  float curtain = f < 0.06 ? 0.0 : f < 0.09 ? (f - 0.06) / 0.03 : f < 0.14 ? 1.0 - (f - 0.09) / 0.05 : 0.0;
  float t = l.y / h;
  float glow = t < 0.45 ? t / 0.45 : (1.0 - t) / 0.55;
  float a = curtain * u_color.a + glow * u_color.a * (1.0 - curtain * u_color.a);
  float mask = t < 0.35 ? t / 0.35 : t <= 0.6 ? 1.0 : (1.0 - t) / 0.4;
  float alpha = a * mask * u_opacity;
  o = vec4(u_color.rgb * alpha, alpha);
}`;

/** The aurora on its canvas: `draw` each beat while it shows. */
export class AuroraRenderer {
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private u: Record<string, WebGLUniformLocation | null> = {};
  private start = performance.now();
  private box = { x: 0, y: 0, w: 1, h: 1 };
  private el = { x: 0, y: 0, w: 1, h: 1 };
  private dpr = 1;
  still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  static create(canvas: HTMLCanvasElement): AuroraRenderer | null {
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false });
    if (!gl || gl.isContextLost()) return null;
    try {
      return new AuroraRenderer(canvas, gl);
    } catch {
      return null;
    }
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    const program = gl.createProgram()!;
    for (const [type, src] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, src);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader');
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? 'program');
    gl.useProgram(program);
    for (const name of ['u_box', 'u_el', 'u_sway', 'u_color', 'u_opacity']) this.u[name] = gl.getUniformLocation(program, name);
    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  }

  /** The scene's width, and the aurora's band (top and height, px), as app.css places it (120 % wide, from -10 %). */
  place(width: number, top: number, height: number, dpr: number) {
    this.dpr = dpr;
    this.el = { x: -0.1 * width, y: top, w: 1.2 * width, h: height };
    this.box = { x: 0, y: top, w: width, h: height };
    this.canvas.width = Math.max(1, Math.round(width * dpr));
    this.canvas.height = Math.max(1, Math.round(height * dpr));
    Object.assign(this.canvas.style, { left: '0px', top: `${top}px`, width: `${width}px`, height: `${height}px` });
    const gl = this.gl;
    gl.uniform4f(this.u.u_box!, this.box.x, this.box.y, this.box.w, this.box.h);
    gl.uniform4f(this.u.u_el!, this.el.x, this.el.y, this.el.w, this.el.h);
  }

  /** Draws it at `now` (ms), in `color` at `opacity`. */
  draw(now: number, color: string, opacity: number) {
    const gl = this.gl;
    if (gl.isContextLost()) return;
    const sway = auroraSway((now - this.start) / 1000, this.still);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.uniform2f(this.u.u_sway!, sway.shift * this.el.w, Math.tan((sway.skew * Math.PI) / 180));
    const c = parseColor(color);
    gl.uniform4f(this.u.u_color!, c[0], c[1], c[2], c[3]);
    gl.uniform1f(this.u.u_opacity!, opacity);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  dispose() {
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
