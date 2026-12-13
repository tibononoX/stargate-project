// The ground pushed up round each rock sunk in it (docs/land-up-close-plan/16, phase 3; the owner, 2026-12-13: rocks "sunk in as well, to give the feeling
// it's been there a long time", then "with parallax ... pure displacement should be avoided as it tanks framerate"): a low lip of soil round it, highest
// against it, as high as it lies deep (foot.ts SINK, its sort's mean), as wide as it is big. Seen in depth by the land's pixels (glTrial.ts GROUND_LAY), never
// moved: the nearest rocks in a block of numbers (`Mounds_`, lib/glProgram.ts binds it), binned in a grid round the eye so that a pixel looks at the few
// beside it alone. Pure but for the block's buffer; tested (test/mounds.test.ts).
import { BROKEN, WORN } from '../rocks/make.ts';
import { sunkOf } from './foot.ts';
import { ballOf, type Kind } from './things.ts';

/**
 * How many rocks at most; the grid's cells a side, the rocks a cell keeps, how far round the eye it reaches, m; the least lip that counts, m; how high a lip is
 * (of how deep its rock lies, and of its radius) and at most, m; how wide (of its radius, and a little more), m; where it starts, of the rock's radius (under it);
 * how far sideways the land's pixels may look for it, m (groundPaint.ts PARALLAX.side).
 */
export const MOUNDS = { most: 96, grid: 16, slots: 4, half: 16, least: 0.004, sunk: 0.35, by: 0.025, top: 0.1, wide: 0.45, plus: 0.03, inset: 0.8, side: 0.3 } as const;
/** The block's binding point (lib/glProgram.ts; the world's is 0, the torch's 1). */
export const MOUNDS_BINDING = 2;

/** A rock's lip: its middle on the chart, m; where it starts round it, m; how high it is, m. */
export type Mound = { x: number; z: number; r: number; h: number };
/** How wide a lip is, m, by where it starts (of the rock's radius, MOUNDS.inset). */
export const moundWide = (r: number) => (MOUNDS.wide / MOUNDS.inset) * r + MOUNDS.plus;

/** A rock's lip, of its kind and size (its scale) there; none if too low to count. */
export function moundOf(kind: Kind, size: number, x: number, z: number): Mound | null {
  const sort = (WORN as readonly Kind[]).includes(kind) ? 'worn' : (BROKEN as readonly Kind[]).includes(kind) ? 'broken' : 'stone';
  const ball = ballOf(kind);
  const radius = ball.radius * size;
  // (Its sort's mean depth: each rock's own is worked out on the card, in numbers this one doesn't have to the bit.)
  const sunk = sunkOf(sort, ball.centre[1], 0.5) * size;
  const h = Math.min(MOUNDS.top, MOUNDS.sunk * sunk + MOUNDS.by * radius);
  return h < MOUNDS.least ? null : { x, z, r: MOUNDS.inset * radius, h };
}
/** How high the ground is pushed up at (x, z) by a lip, m (MOUNDS_GLSL moundOne's). */
export function moundHere(m: Mound, x: number, z: number): number {
  const w = moundWide(m.r);
  const d = Math.max(0, Math.hypot(x - m.x, z - m.z) - m.r);
  return d > 3 * w ? 0 : m.h * Math.exp(-((d / w) ** 2));
}

/** The grid's side, m a cell, and where it lies round the eye (its corner, on whole cells: the same cells while the eye moves within one). */
export const cellSide = () => (2 * MOUNDS.half) / MOUNDS.grid;
export function gridAt(eyeX: number, eyeZ: number): [number, number] {
  const c = cellSide();
  return [Math.floor(eyeX / c) * c - MOUNDS.half, Math.floor(eyeZ / c) * c - MOUNDS.half];
}
/** The block's numbers (std140, as MOUNDS_GLSL lays it): the grid's corner, its cell's side, how many; each lip; each cell's lips (their numbers + 1, 0: none). */
export const BLOCK_FLOATS = 4 + 4 * MOUNDS.most + 4 * MOUNDS.grid * MOUNDS.grid;
export function moundsBlock(mounds: readonly Mound[], eyeX: number, eyeZ: number, out: ArrayBuffer = new ArrayBuffer(4 * BLOCK_FLOATS)): ArrayBuffer {
  const floats = new Float32Array(out);
  const ints = new Int32Array(out);
  floats.fill(0);
  const [x0, z0] = gridAt(eyeX, eyeZ);
  const c = cellSide();
  // (The nearest first, as many as it holds.)
  const kept = mounds
    .map((m) => ({ m, off: Math.hypot(m.x - eyeX, m.z - eyeZ) - m.r }))
    .filter(({ off }) => off < MOUNDS.half)
    .sort((a, b) => a.off - b.off)
    .slice(0, MOUNDS.most)
    .map(({ m }) => m);
  floats.set([x0, z0, c, kept.length], 0);
  const cells = 4 + 4 * MOUNDS.most;
  kept.forEach((m, k) => {
    floats.set([m.x, m.z, m.r, m.h], 4 + 4 * k);
    // (Each cell its reach touches, the land's pixels looking so far sideways: in each, over its lowest if the cell is full.)
    const reach = m.r + 3 * moundWide(m.r) + MOUNDS.side;
    const [i0, i1] = [Math.max(0, Math.floor((m.x - reach - x0) / c)), Math.min(MOUNDS.grid - 1, Math.floor((m.x + reach - x0) / c))];
    const [j0, j1] = [Math.max(0, Math.floor((m.z - reach - z0) / c)), Math.min(MOUNDS.grid - 1, Math.floor((m.z + reach - z0) / c))];
    for (let j = j0; j <= j1; j++)
      for (let i = i0; i <= i1; i++) {
        const at = cells + 4 * (j * MOUNDS.grid + i);
        let low = -1;
        for (let s = 0; s < MOUNDS.slots; s++) {
          if (ints[at + s] === 0) {
            low = s;
            break;
          }
          if (low < 0 || kept[ints[at + s]! - 1]!.h < kept[ints[at + low]! - 1]!.h) low = s;
        }
        if (ints[at + low] === 0 || kept[ints[at + low]! - 1]!.h < m.h) ints[at + low] = k + 1;
      }
  });
  return out;
}

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(+n.toFixed(6)));
/** GLSL: the block, and how high the lips push the ground up at a place of the chart (`moundAt`), those of its cell (`moundsNear`). */
export const MOUNDS_GLSL = `
layout(std140) uniform Mounds_ {
  vec4 moundsAt_;
  vec4 mound_[${MOUNDS.most}];
  ivec4 moundCell_[${MOUNDS.grid * MOUNDS.grid}];
};
ivec4 moundsNear(vec2 p) {
  vec2 g = (p - moundsAt_.xy) / moundsAt_.z;
  if (moundsAt_.w < 0.5 || g.x < 0.0 || g.y < 0.0 || g.x >= ${f(MOUNDS.grid)} || g.y >= ${f(MOUNDS.grid)}) return ivec4(0);
  ivec2 c = ivec2(g);
  return moundCell_[c.y * ${MOUNDS.grid} + c.x];
}
float moundOne(int k, vec2 p) {
  if (k == 0) return 0.0;
  vec4 m = mound_[k - 1];
  float w = ${f(MOUNDS.wide / MOUNDS.inset)} * m.z + ${f(MOUNDS.plus)};
  float d = max(0.0, length(p - m.xy) - m.z);
  return d > 3.0 * w ? 0.0 : m.w * exp(-(d / w) * (d / w));
}
float moundAt(vec2 p, ivec4 near) { return max(max(moundOne(near.x, p), moundOne(near.y, p)), max(moundOne(near.z, p), moundOne(near.w, p))); }`;

/** The block's buffer: made once, written when the rocks round the eye or its cell change. */
export class MoundBlock {
  private readonly buffer: WebGLBuffer;
  private readonly numbers = new ArrayBuffer(4 * BLOCK_FLOATS);
  private key = '';
  constructor(private readonly gl: WebGL2RenderingContext) {
    this.buffer = gl.createBuffer()!;
    gl.bindBufferBase(gl.UNIFORM_BUFFER, MOUNDS_BINDING, this.buffer);
    gl.bufferData(gl.UNIFORM_BUFFER, this.numbers, gl.DYNAMIC_DRAW);
  }
  /** `version`: the near rocks' (glThings.ts), so that they are gathered again only when they change. */
  set(version: number, eyeX: number, eyeZ: number, gather: () => Mound[]) {
    const [x0, z0] = gridAt(eyeX, eyeZ);
    const key = `${version},${x0},${z0}`;
    if (key === this.key) return;
    this.key = key;
    moundsBlock(gather(), eyeX, eyeZ, this.numbers);
    const gl = this.gl;
    gl.bindBuffer(gl.UNIFORM_BUFFER, this.buffer);
    gl.bufferSubData(gl.UNIFORM_BUFFER, 0, this.numbers);
    gl.bindBufferBase(gl.UNIFORM_BUFFER, MOUNDS_BINDING, this.buffer);
  }
  dispose() {
    this.gl.deleteBuffer(this.buffer);
  }
}
