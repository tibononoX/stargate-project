// The cut sheet the puddle jumper's lit panels have before their light (cockpit.ts), the same in all of them, as the owner's video of the set's inside shows
// it (2026-12-12; three panels laid flat through the cameras that filmed them, down both sides): pairs of six-sided holes, bent bars round them, broad
// channels in steps between; one tile of it, half of that the other half turned round. In metres, along and up. Pure.
import { MAT, mul, type Mesh } from './mesh.ts';
import { area2, inset, keepSide, type P2, type Surface, type V3 } from './relief.ts';

/** So long is one unit of what follows, m: along, down from the tile's middle, where it is turned about. */
const UNIT = 0.000207;
const MIDDLE: P2 = [1277, 408];
/** From one tile to the next, two ways. */
const STEPS: readonly [P2, P2] = [[815, 203], [172, -589]];
const six = (x: number, y: number): P2[] => Array.from({ length: 6 }, (_, k): P2 => [x + 65 * Math.cos((k * Math.PI) / 3), y + 65 * Math.sin((k * Math.PI) / 3)]);
/** Half a tile's holes: a pair, a bent bar behind it, one over and one under where the two meet, two outside those, a channel. */
const HALF: readonly (readonly P2[])[] = [
  six(742, 434), six(990, 434),
  [[606, 370], [646, 370], [606, 434], [646, 498], [606, 498], [560, 434]],
  [[757, 328], [888, 328], [912, 356], [880, 392], [852, 352], [743, 352]],
  [[872, 476], [898, 512], [880, 538], [742, 538], [728, 514], [842, 514]],
  [[482, 304], [647, 304], [667, 336], [542, 340], [472, 409], [394, 409]],
  [[385, 442], [460, 445], [515, 519], [595, 532], [570, 559], [455, 557]],
  [[1155, 428], [1395, 430], [1425, 472], [1240, 478], [1112, 622], [900, 622], [862, 645], [610, 640], [625, 590], [670, 588], [710, 558], [920, 558], [970, 515], [1070, 512]],
];
/** A whole tile's, about its middle, up. */
const TILE: readonly (readonly P2[])[] = HALF.flatMap((p) => [1, -1].map((way) => p.map(([x, y]): P2 => [way * (x - MIDDLE[0]) * UNIT, -way * (y - MIDDLE[1]) * UNIT])));
const BY = STEPS.map(([x, y]): P2 => [x * UNIT, -y * UNIT]) as [P2, P2];

/** A shape's part in a field without hollows. */
export function within(shape: readonly P2[], field: readonly P2[]): P2[] {
  const mid = field.reduce<P2>((m, p) => [m[0] + p[0] / field.length, m[1] + p[1] / field.length], [0, 0]);
  return field.reduce<P2[]>((left, a, i) => {
    const b = field[(i + 1) % field.length]!;
    const off = (p: P2) => (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    const way = Math.sign(off(mid));
    return left.length < 3 ? [] : keepSide(left, (p) => way * off(p));
  }, [...shape]);
}
/** Its holes where a field of it lies, the tile's middle at `at`: each in the field, no slivers. */
export function holes(field: readonly P2[], at: P2): P2[][] {
  const [lo, hi] = [Math.min, Math.max].map((f): P2 => [f(...field.map((p) => p[0])), f(...field.map((p) => p[1]))]) as [P2, P2];
  // (How far any hole goes from its tile's middle.)
  const far = Math.max(...TILE.flat().map((p) => Math.hypot(...p)));
  const out: P2[][] = [];
  for (let i = -6; i <= 6; i++)
    for (let j = -6; j <= 6; j++) {
      const o: P2 = [at[0] + i * BY[0][0] + j * BY[1][0], at[1] + i * BY[0][1] + j * BY[1][1]];
      if (o[0] < lo[0] - far || o[0] > hi[0] + far || o[1] < lo[1] - far || o[1] > hi[1] + far) continue;
      for (const p of TILE) {
        const piece = within(p.map(([x, y]): P2 => [x + o[0], y + o[1]]), field);
        const area = Math.abs(piece.reduce((m, a, k) => m + a[0] * piece[(k + 1) % piece.length]![1] - a[1] * piece[(k + 1) % piece.length]![0], 0)) / 2;
        if (piece.length > 2 && area > 1.2e-5) out.push(piece);
      }
    }
  return out;
}
/** The sheet in a panel's opening, its light behind it, some of it on the sheet's own cut edges. */
export function sheet(mesh: Mesh, surf: Surface, field: readonly P2[], at: P2, o: number, light: V3) {
  mesh.laid(surf, field, o, [light[0] * 0.3, light[1] * 0.24, light[2] * 0.2], MAT.lamp);
  const inner = inset(field, 0.003);
  // (An opening with a hollow corner: what is over that and what is under it.)
  const turn = Math.sign(area2(inner));
  const hollow = inner.find((p, i) => {
    const [a, b] = [inner[(i + inner.length - 1) % inner.length]!, inner[(i + 1) % inner.length]!];
    return turn * ((p[0] - a[0]) * (b[1] - p[1]) - (p[1] - a[1]) * (b[0] - p[0])) < -1e-7;
  });
  const parts = hollow ? [1, -1].map((way) => keepSide(inner, (p) => way * (p[1] - hollow[1]))) : [inner];
  for (const part of parts) for (const hole of holes(part, at)) mesh.laid(surf, hole, o + 0.0015, light, MAT.lamp);
}
