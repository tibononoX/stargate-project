// What the wormhole's wall is made of (glWormhole.ts): a cube of clouds that goes on over each of its faces, read by the graphics card round the tube and along
// it. Four of them, one a channel: two heaps of puffs, their large folds alone, their fine grain. Smooth noise (Perlin's), its folds never drawn out into
// lines (no marbling, the owner's rule). Pure.
import { seededRandom } from '@stargate/shared';

/** Its side, in cells. */
export const CLOUDS = 64;

/** Perlin's noise on a lattice of `cells` a side that goes on over its edges, at every cell of the cube, added to `to` so much. */
function heap(to: Float32Array, cells: number, much: number, random: () => number): void {
  // (A way at each of the lattice's points, anywhere on the ball.)
  const ways = new Float32Array(3 * cells ** 3);
  for (let i = 0; i < cells ** 3; i++) {
    const z = 2 * random() - 1;
    const turn = 2 * Math.PI * random();
    const r = Math.sqrt(1 - z * z);
    ways[3 * i] = r * Math.cos(turn);
    ways[3 * i + 1] = r * Math.sin(turn);
    ways[3 * i + 2] = z;
  }
  const N = CLOUDS;
  const step = cells / N;
  // (Along one side: the lattice's point before, the one after, how far between, eased.)
  const before = new Int32Array(N);
  const after = new Int32Array(N);
  const off = new Float32Array(N);
  const ease = new Float32Array(N);
  for (let i = 0; i < N; i++) {
    const p = (i + 0.5) * step;
    const c = Math.floor(p);
    before[i] = c % cells;
    after[i] = (c + 1) % cells;
    const f = (off[i] = p - c);
    ease[i] = f * f * f * (f * (f * 6 - 15) + 10);
  }
  let o = 0;
  for (let z = 0; z < N; z++)
    for (let y = 0; y < N; y++)
      for (let x = 0; x < N; x++, o++) {
        let sum = 0;
        for (let k = 0; k < 8; k++) {
          const [dx, dy, dz] = [k & 1, (k >> 1) & 1, k >> 2];
          const at = 3 * (((dz ? after[z]! : before[z]!) * cells + (dy ? after[y]! : before[y]!)) * cells + (dx ? after[x]! : before[x]!));
          const way = ways[at]! * (off[x]! - dx) + ways[at + 1]! * (off[y]! - dy) + ways[at + 2]! * (off[z]! - dz);
          sum += way * (dx ? ease[x]! : 1 - ease[x]!) * (dy ? ease[y]! : 1 - ease[y]!) * (dz ? ease[z]! : 1 - ease[z]!);
        }
        to[o] = to[o]! + much * sum;
      }
}

/** Each channel's lattices (cells a side), each half as strong as the last. */
const CHANNELS = [[4, 8, 16], [4, 8, 16], [2, 4], [12, 24]] as const;

/** The cube, 4 bytes a cell: each channel about its middle, as spread out as a byte holds. */
export function cloudsOf(seed: number): Uint8Array<ArrayBuffer> {
  const out = new Uint8Array(4 * CLOUDS ** 3);
  CHANNELS.forEach((lattices, c) => {
    const random = seededRandom(seed, 4110 + c);
    const sum = new Float32Array(CLOUDS ** 3);
    lattices.forEach((cells, i) => heap(sum, cells, 0.5 ** i, random));
    let spread = 0;
    for (const v of sum) spread += v * v;
    spread = Math.sqrt(spread / sum.length);
    // (Its spread a sixth of the whole range: three times it each way.)
    for (let i = 0; i < sum.length; i++) out[4 * i + c] = Math.round(255 * Math.min(1, Math.max(0, 0.5 + sum[i]! / spread / 6)));
  });
  return out;
}
