// The puddle jumper's windshield (jumper.ts's face): its glass, its frame standing out of the face, the glyphs raised on that all round (drawn by glShip.ts
// as a picture whose depth the way one looks at it tells: the owner's word, 2026-12-13, "These can be just a texture, with the depth illusion with parallax
// or something", the ship kept under its triangles for its weapon bays; they were triangles of their own before). On the face's
// plane, across (m, its port side +) and up it (m). Read on the show's own pictures, the cameras solved and the pictures laid flat on that plane (outside
// the repo; docs/JUMPER_PLAN.md): its foot and its sides in a film of the set piece lit by torches, its head in a still of it in the SGC's hall. Pure.
import { COLOURS, MAT, Mesh, mul, withHole } from './mesh.ts';
import type { P2, Surface } from './relief.ts';

/** A smooth line through points (Catmull and Rom's), each stretch of it in so many pieces. */
export function smooth(pts: readonly P2[], n = 4): P2[] {
  const at = (i: number) => pts[Math.max(0, Math.min(pts.length - 1, i))]!;
  const out: P2[] = [pts[0]!];
  for (let i = 0; i + 1 < pts.length; i++)
    for (let k = 1; k <= n; k++) {
      const t = k / n;
      const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
      const on = (j: 0 | 1) => 0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t * t * t);
      out.push([on(0), on(1)]);
    }
  return out;
}

/** The opening, from its starboard lower corner round by its foot: its foot stepped twice, its head too, its upper corners round. */
export const GLASS: readonly P2[] = [
  [-1.11, 1.975], [-0.985, 1.875], [-0.76, 1.88], [-0.7, 1.945], [-0.245, 1.945], [-0.065, 1.79], [0.17, 1.785], [0.27, 1.895], [0.955, 1.895], [1.1, 2.03],
  ...smooth([[1.1, 2.45], [1.085, 2.7], [1.04, 2.92], [0.96, 3.13], [0.83, 3.32], [0.69, 3.46], [0.555, 3.55]]), [0.29, 3.55], [0.237, 3.59], [-0.11, 3.59], [-0.235, 3.485],
  [-0.43, 3.485], ...smooth([[-0.55, 3.575], [-0.7, 3.485], [-0.85, 3.34], [-0.97, 3.16], [-1.06, 2.95], [-1.1, 2.73], [-1.11, 2.45]]),
];
/** Its frame's outer edge, the same way round; how far out of the face it stands. */
export const FRAME: readonly P2[] = [
  [-1.245, 1.9], [-1.03, 1.72], [-0.685, 1.725], [-0.63, 1.785], [-0.265, 1.775], [-0.04, 1.62], [0.245, 1.625], [0.34, 1.74], [0.99, 1.755], [1.245, 1.985],
  ...smooth([[1.245, 2.55], [1.23, 2.78], [1.175, 3.02], [1.07, 3.25], [0.92, 3.45], [0.72, 3.62], [0.46, 3.735]]), [-0.1, 3.735], [-0.2, 3.645], [-0.465, 3.645],
  ...smooth([[-0.55, 3.72], [-0.72, 3.65], [-0.9, 3.51], [-1.06, 3.33], [-1.18, 3.08], [-1.235, 2.82], [-1.245, 2.55]]),
];
const UP = 0.03;
/** How far the glyphs stand out of it. */
export const GLYPH_UP = 0.006;
/** The glyphs: few, each its own shape, as the set piece's: along its foot, up its port side, over its head and down its starboard side. */
export const GLYPHS: readonly (readonly P2[])[] = [
  // Its foot, from starboard.
  [[-1.102, 1.953], [-1.036, 1.892], [-1.042, 1.868], [-0.966, 1.779], [-0.978, 1.755], [-1.125, 1.883]], [[-1.021, 1.877], [-0.962, 1.828], [-0.969, 1.802], [-1.032, 1.859]],
  [[-0.872, 1.845], [-0.862, 1.865], [-0.742, 1.868], [-0.749, 1.846]], [[-0.84, 1.757], [-0.835, 1.83], [-0.757, 1.833], [-0.787, 1.762]],
  [[-0.757, 1.762], [-0.72, 1.832], [-0.65, 1.835], [-0.685, 1.762]], [[-0.713, 1.85], [-0.672, 1.932], [-0.545, 1.932], [-0.557, 1.89], [-0.594, 1.89], [-0.62, 1.848]],
  [[-0.617, 1.814], [-0.594, 1.878], [-0.542, 1.88], [-0.561, 1.814]], [[-0.466, 1.922], [-0.362, 1.927], [-0.388, 1.884], [-0.455, 1.882]],
  [[-0.37, 1.902], [-0.318, 1.912], [-0.302, 1.853], [-0.345, 1.851]], [[-0.45, 1.825], [-0.435, 1.866], [-0.372, 1.866], [-0.348, 1.838], [-0.342, 1.806], [-0.442, 1.805]],
  [[-0.282, 1.884], [-0.252, 1.915], [-0.228, 1.915], [-0.092, 1.802], [-0.108, 1.782], [-0.182, 1.84], [-0.212, 1.82]],
  [[-0.272, 1.803], [-0.245, 1.83], [-0.21, 1.803], [-0.18, 1.823], [-0.1, 1.765], [-0.163, 1.722]], [[-0.09, 1.72], [-0.078, 1.742], [-0.052, 1.764], [-0.053, 1.742]],
  [[0.013, 1.697], [0.03, 1.763], [0.126, 1.766], [0.158, 1.698]], [[-0.042, 1.654], [-0.03, 1.674], [0.09, 1.671], [0.082, 1.654]],
  [[0.167, 1.737], [0.244, 1.822], [0.296, 1.865], [0.355, 1.867], [0.285, 1.788], [0.253, 1.796], [0.183, 1.729]], [[0.213, 1.722], [0.256, 1.775], [0.312, 1.747], [0.248, 1.683]],
  [[0.383, 1.808], [0.41, 1.874], [0.49, 1.876], [0.529, 1.805]], [[0.524, 1.88], [0.669, 1.882], [0.64, 1.82], [0.55, 1.818]], [[0.546, 1.778], [0.558, 1.8], [0.628, 1.803], [0.617, 1.778]],
  [[0.643, 1.778], [0.672, 1.842], [0.754, 1.842], [0.722, 1.778]], [[0.682, 1.86], [0.691, 1.88], [0.732, 1.882], [0.724, 1.86]],
  [[0.791, 1.873], [0.802, 1.882], [0.937, 1.882], [0.904, 1.817], [0.813, 1.817]], [[0.845, 1.782], [0.858, 1.801], [0.9, 1.803], [0.891, 1.783]],
  [[0.992, 1.848], [0.995, 1.877], [1.062, 1.943], [1.064, 1.982], [1.137, 2.048], [1.145, 1.987]], [[0.986, 1.9], [1.01, 1.925], [1.058, 1.965], [1.061, 1.95], [0.998, 1.893]],
  // Up its port side.
  [[1.148, 2.12], [1.21, 2.085], [1.21, 1.995], [1.15, 2.03]], [[1.16, 2.14], [1.172, 2.178], [1.182, 2.168], [1.178, 2.14]], [[1.193, 2.142], [1.197, 2.168], [1.221, 2.15], [1.218, 2.13]],
  [[1.204, 2.443], [1.222, 2.443], [1.224, 2.243], [1.18, 2.2], [1.178, 2.261], [1.199, 2.291]], [[1.147, 2.64], [1.162, 2.62], [1.172, 2.335], [1.158, 2.335]],
  [[1.188, 2.64], [1.2, 2.64], [1.2, 2.51], [1.179, 2.465], [1.179, 2.505]], [[1.142, 2.93], [1.161, 2.935], [1.166, 2.891], [1.153, 2.878]],
  [[1.093, 3], [1.128, 3.009], [1.147, 2.943], [1.106, 2.952]], [[1.07, 3.078], [1.092, 3.109], [1.122, 3.026], [1.082, 3.019]], [[1.022, 3.178], [1.04, 3.17], [1.065, 3.09], [1.053, 3.087]],
  [[1.003, 3.19], [1.013, 3.21], [1.022, 3.19], [1.011, 3.172]],
  // Over its port shoulder and its head.
  [[0.878, 3.378], [0.892, 3.392], [0.925, 3.352], [0.91, 3.338]], [[0.842, 3.414], [0.856, 3.428], [0.884, 3.4], [0.87, 3.386]], [[0.772, 3.452], [0.79, 3.478], [0.848, 3.43], [0.83, 3.406]],
  [[0.588, 3.572], [0.59, 3.612], [0.62, 3.618], [0.632, 3.556]], [[0.39, 3.632], [0.4, 3.668], [0.47, 3.665], [0.49, 3.602], [0.413, 3.602]],
  [[0.292, 3.606], [0.302, 3.63], [0.382, 3.63], [0.402, 3.592], [0.5, 3.592], [0.505, 3.566], [0.32, 3.566]], [[0.305, 3.644], [0.316, 3.66], [0.378, 3.662], [0.378, 3.644]],
  [[0.012, 3.682], [0.02, 3.666], [0.195, 3.664], [0.2, 3.678]], [[0.03, 3.61], [0.02, 3.642], [0.105, 3.643], [0.115, 3.61]], [[0.126, 3.61], [0.117, 3.65], [0.162, 3.652], [0.178, 3.61]],
  [[0.182, 3.65], [0.2, 3.65], [0.212, 3.628], [0.188, 3.626]],
  // Its head's notch, either side of it, then its starboard shoulder.
  [[-0.248, 3.506], [-0.248, 3.562], [-0.165, 3.63], [-0.165, 3.574]], [[-0.152, 3.604], [-0.152, 3.642], [-0.088, 3.69], [-0.086, 3.656]], [[-0.15, 3.586], [-0.086, 3.638], [-0.084, 3.62], [-0.14, 3.574]],
  [[-0.39, 3.538], [-0.35, 3.588], [-0.344, 3.562], [-0.366, 3.538]], [[-0.335, 3.53], [-0.318, 3.528], [-0.313, 3.508], [-0.338, 3.504]],
  [[-0.548, 3.645], [-0.54, 3.69], [-0.492, 3.655], [-0.497, 3.61]], [[-0.552, 3.625], [-0.545, 3.602], [-0.482, 3.558], [-0.486, 3.58]], [[-0.478, 3.6], [-0.474, 3.636], [-0.416, 3.6], [-0.412, 3.524], [-0.462, 3.558]],
  [[-0.668, 3.578], [-0.645, 3.625], [-0.597, 3.63], [-0.618, 3.578]], [[-0.848, 3.478], [-0.84, 3.498], [-0.802, 3.536], [-0.79, 3.522], [-0.802, 3.488]],
  [[-0.908, 3.383], [-0.896, 3.378], [-0.806, 3.45], [-0.818, 3.462]], [[-0.91, 3.412], [-0.9, 3.44], [-0.884, 3.436], [-0.892, 3.412]], [[-0.878, 3.442], [-0.868, 3.466], [-0.852, 3.46], [-0.862, 3.44]],
  // Down its starboard side.
  [[-1.014, 3.274], [-1.001, 3.265], [-0.984, 3.296], [-0.997, 3.304]], [[-1.058, 3.196], [-1.04, 3.165], [-1.01, 3.226], [-1.023, 3.248]], [[-1.097, 3.139], [-1.071, 3.096], [-1.041, 3.158], [-1.066, 3.19]],
  [[-1.127, 3.057], [-1.101, 3.026], [-1.07, 3.082], [-1.104, 3.121]], [[-1.158, 2.97], [-1.136, 2.961], [-1.108, 3.026], [-1.132, 3.048]], [[-1.136, 2.934], [-1.119, 2.926], [-1.105, 2.978], [-1.125, 2.984]],
  [[-1.149, 2.874], [-1.129, 2.867], [-1.116, 2.92], [-1.136, 2.929]], [[-1.162, 2.83], [-1.138, 2.83], [-1.13, 2.86], [-1.154, 2.866]],
  [[-1.19, 2.57], [-1.19, 2.64], [-1.176, 2.652], [-1.176, 2.578]], [[-1.17, 2.5], [-1.166, 2.72], [-1.154, 2.735], [-1.15, 2.52]],
  [[-1.19, 2.2], [-1.13, 2.262], [-1.122, 2.15], [-1.148, 2.125], [-1.15, 2.068], [-1.18, 2.045]],
];
/** Four rings among them, six-sided, each with a blob in it: where, how big, how far turned (degrees); screws sunk in it. */
const RINGS: readonly { at: P2; r: number; turn: number }[] = [
  { at: [-1.162, 2.352], r: 0.054, turn: 90 }, { at: [1.169, 2.692], r: 0.052, turn: 90 }, { at: [-0.745, 3.552], r: 0.05, turn: 35 }, { at: [0.735, 3.502], r: 0.05, turn: -40 },
];
const RING_WIDE = 0.013;
const STEM: readonly (readonly P2[])[] = [[[-1.194, 2.4], [-1.194, 2.52], [-1.182, 2.53], [-1.182, 2.407]], [[-1.142, 2.407], [-1.142, 2.48], [-1.13, 2.47], [-1.13, 2.4]]];
const SCREWS: readonly P2[] = [[-1.02, 1.762], [-1.19, 1.915], [0.12, 1.66], [0.972, 1.775], [1.205, 1.992], [-1.215, 2.87], [1.222, 2.49]];

/** How far behind the plate its pane is; how far back its opening goes in the plate, inside of which it is the cabin's (cabin.ts). */
export const PANE = 0.05;
export const BEHIND = PANE + 0.012;
/** A six-sided ring's outline, about a place, so big, so far turned (degrees), squashed across so much. */
function six([x, v]: P2, r: number, turn: number, flat = 1): P2[] {
  const [c, s] = [Math.cos((turn * Math.PI) / 180), Math.sin((turn * Math.PI) / 180)];
  return Array.from({ length: 6 }, (_, k): P2 => {
    const [a, b] = [r * Math.cos((k * Math.PI) / 3), r * flat * Math.sin((k * Math.PI) / 3)];
    return [x + a * c - b * s, v + a * s + b * c];
  });
}
/** Every glyph raised on the frame, its outline (and the hole in it, for a ring): the shapes, the stems, the rings and the blobs in them. */
export function glyphOutlines(): { outline: readonly P2[]; hole?: readonly P2[] }[] {
  return [
    ...[...GLYPHS, ...STEM].map((outline) => ({ outline })),
    ...RINGS.flatMap(({ at, r, turn }) => {
      const [c, s] = [Math.cos((turn * Math.PI) / 180), Math.sin((turn * Math.PI) / 180)];
      return [{ outline: six(at, r, turn), hole: six(at, r - RING_WIDE, turn) }, { outline: six([at[0] - 0.02 * c, at[1] - 0.02 * s], 0.013, turn + 90, 0.5) }];
    }),
  ];
}
/** The windshield on the face, set back `sunk` from the nose's plane; its frame's face says where each place of it is on the face (for its glyphs). */
export function windshield(solid: Mesh, glass: Mesh, surf: Surface, sunk: number) {
  const PLATE = COLOURS[MAT.bezel]!;
  const top = UP - sunk;
  solid.laid(surf, withHole(FRAME, GLASS), top, PLATE, MAT.bezel, false, (x, v) => [x, v]);
  solid.worn(surf, FRAME, top, PLATE);
  solid.worn(surf, GLASS, top, PLATE, { hole: true });
  solid.wall(surf, FRAME, -sunk, top, mul(PLATE, 0.86), MAT.bezel);
  solid.wall(surf, GLASS, -sunk - BEHIND, top, mul(PLATE, 0.7), MAT.bezel, true);
  glass.laid(surf, GLASS, -sunk - PANE, COLOURS[MAT.glass]!, MAT.glass);
  for (const [x, v] of SCREWS) solid.laid(surf, Array.from({ length: 8 }, (_, k): P2 => [x + 0.007 * Math.cos((k * Math.PI) / 4), v + 0.007 * Math.sin((k * Math.PI) / 4)]), top + 0.002, COLOURS[MAT.gap]!, MAT.gap);
}
