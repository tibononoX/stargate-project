// What the gate may stand on in the event horizon's tool's 3D view (Kawoosh.tsx): the game's platform, plain, or the SGC's ramp and its clamps (lib/sgcRamp.ts);
// and the plain colours behind it.
import type { Sources } from '../../lib/glProgram.ts';
import { PLATFORM } from '../../lib/mount.ts';
import { FACE_CORNER } from '../../lib/sgcMesh.ts';
import { rampMesh } from '../../lib/sgcRamp.ts';

type V3 = readonly [number, number, number];
/** The forest's stone (lib/mount.ts STONE), block by block a little lighter or darker. */
const STONE: V3 = [0.54, 0.53, 0.5];
const TONES = [1, 0.95, 1.04, 0.98, 1.02] as const;
/** A block's length, m. */
const BLOCK = 0.95;

/** A box, its six faces. */
function box(out: number[], x0: number, x1: number, y0: number, y1: number, z0: number, z1: number, tone: number) {
  const face = (n: V3, ...p: readonly V3[]) => {
    for (const i of [0, 1, 2, 0, 2, 3]) out.push(...p[i]!, ...n, ...STONE.map((c) => c * tone));
  };
  face([0, 1, 0], [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
  face([0, 0, 1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  face([0, 0, -1], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]);
  face([-1, 0, 0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  face([1, 0, 0], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]);
}

/** Places, ways out, colours: nine numbers a corner. */
export function standMesh(footing: 'ramp' | 'sgc'): Float32Array {
  if (footing === 'sgc') {
    const { corners, triangles, solid } = rampMesh();
    const out = new Float32Array(solid * 9);
    triangles.subarray(0, solid).forEach((t, i) => out.set(corners.subarray(t * FACE_CORNER, t * FACE_CORNER + 9), i * 9));
    return out;
  }
  const out: number[] = [];
  const { width, height, landing, stairWidth, rise, tread } = PLATFORM;
  const joint = 0.012;
  /** A course of blocks side by side, their joints moved on from the last one's. */
  const course = (half: number, y0: number, y1: number, z0: number, z1: number, n: number) => {
    const many = Math.round((2 * half) / BLOCK);
    for (let i = 0; i < many; i++) box(out, -half + (i * 2 * half) / many + joint, -half + ((i + 1) * 2 * half) / many - joint, y0, y1 - joint * (n % 2), z0, z1, TONES[(i * 3 + n * 2) % TONES.length]!);
  };
  for (let n = 0; n < 3; n++) course(width / 2 - 0.02 * n, (height * n) / 3 - (n ? 0 : 0.3), (height * (n + 1)) / 3, -landing, landing, n);
  const steps = Math.round(height / rise) - 1;
  for (let i = 0; i < steps; i++) course(stairWidth / 2, -0.3, height - rise * (i + 1), landing + tread * i, landing + tread * (i + 1), i);
  return new Float32Array(out);
}

/** The plain colours: over the horizon, along it, under it. */
export const STAND_GLSL: Sources = [
  `#version 300 es
out vec2 v_at;
void main() {
  v_at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0;
  gl_Position = vec4(v_at, 0.99999, 1.0);
}`,
  `#version 300 es
precision highp float;
in vec2 v_at;
uniform mat3 u_way;
uniform vec3 u_colors[3];
out vec4 o;
void main() {
  float up = normalize(u_way * vec3(v_at, 1.0)).y;
  o = vec4(mix(u_colors[1], up > 0.0 ? u_colors[0] : u_colors[2], smoothstep(0.0, up > 0.0 ? 0.7 : 0.35, abs(up))), 1.0);
}`,
];
