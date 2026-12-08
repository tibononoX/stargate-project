// Where our own gate hides the sun: what its shadow is made of (glCast.ts), and what falls in it already, where the characters' and the DHD's are no darker. Pure.
import { BAND, RADIUS } from './layout.ts';

type V3 = readonly [number, number, number];
/** The ring as it hides the sun, m: its outer edge (a little of the chevrons with it), its opening, half its depth. */
export const SLAB = { outer: 1.012 * RADIUS, inner: BAND.opening * RADIUS, half: 0.2 } as const;
/** It fades from so far along the light, m, to there. */
export const FADES = [14, 30] as const;

/** How much of the ring (0 or 1) is between a place and the sun; `centre`: how high the gate's middle is. (As the shader does, for the tests.) */
export function hides([x, y, z]: V3, [sx, sy, sz]: V3, centre: number, filled: boolean): boolean {
  const way = Math.abs(sz) < 1e-3 ? 1e-3 : sz;
  const ends = [(-SLAB.half - z) / way, (SLAB.half - z) / way];
  const [t0, t1] = [Math.max(0, Math.min(...ends)), Math.max(...ends)];
  if (t1 <= 0) return false;
  const at = (t: number) => [x + sx * t, y + sy * t - centre] as const;
  const [a, b] = [at(t0), at(t1)];
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const k = Math.min(1, Math.max(0, -(a[0] * dx + a[1] * dy) / (dx * dx + dy * dy || 1)));
  return Math.hypot(a[0] + k * dx, a[1] + k * dy) < SLAB.outer && (filled || Math.max(Math.hypot(...a), Math.hypot(...b)) > SLAB.inner);
}

const f = (v: number) => v.toFixed(4);
/** How much of the sun `s` (the way to it, half its width) the ring hides at `p`; `gate`: how high its middle is, how much of its opening is filled. */
export const RING_GLSL = `float ring(vec3 p, vec4 s, vec2 gate) {
  float way = abs(s.z) < 0.001 ? 0.001 : s.z;
  float a0 = (-${f(SLAB.half)} - p.z) / way;
  float b0 = (${f(SLAB.half)} - p.z) / way;
  float t0 = max(0.0, min(a0, b0));
  float t1 = max(a0, b0);
  if (t1 <= 0.0) return 0.0;
  vec2 a = p.xy + s.xy * t0 - vec2(0.0, gate.x);
  vec2 b = p.xy + s.xy * t1 - vec2(0.0, gate.x);
  vec2 d = b - a;
  float near = length(a + clamp(-dot(a, d) / max(dot(d, d), 1e-6), 0.0, 1.0) * d);
  float far = max(length(a), length(b));
  // (Softer the farther it falls; never finer than a pixel.)
  float soft = 0.012 + t0 * s.w;
  float outer = 1.0 - smoothstep(-1.0, 1.0, (near - ${f(SLAB.outer)}) / (soft + fwidth(near)));
  float inner = max(gate.y, smoothstep(-1.0, 1.0, (far - ${f(SLAB.inner)}) / (soft + fwidth(far))));
  return outer * inner * (1.0 - smoothstep(${FADES[0].toFixed(1)}, ${FADES[1].toFixed(1)}, t0));
}`;
