// Where a line drawn on our own gate (lib/gate3d/mesh.ts) ends in the middle of the stone: nothing there to end at, no edge, no other line, nothing over it. For the tests (the
// owner's rule, 2026-12-08: none does, anywhere on it).
import { CORNER, LINE, LIT, type Mesh } from '../src/lib/gate3d/mesh.ts';

type Seen = { h: number; stone: number; out: readonly [number, number, number]; at: (x: number, y: number) => number };
/** A ninth of it, so many ninths round. */
export function turnedMesh(m: Mesh, ninths: number): Mesh {
  const a = (ninths * 2 * Math.PI) / 9;
  const turn = (all: Float32Array, i: number) => {
    const [x, y] = [all[i]!, all[i + 1]!];
    [all[i], all[i + 1]] = [x * Math.cos(a) + y * Math.sin(a), y * Math.cos(a) - x * Math.sin(a)];
  };
  const [corners, lines] = [m.corners.slice(), m.lines.slice()];
  for (let i = 0; i < corners.length; i += CORNER) [i, i + 3].forEach((k) => turn(corners, k));
  for (let i = 0; i < lines.length; i += LINE) [i, i + 2].forEach((k) => turn(lines, k));
  return { ...m, corners, lines };
}

/** A corner's place as it is looked at: across, up, towards the eye. */
export type View = (x: number, y: number, z: number) => [number, number, number];

/** Looks straight at some meshes: what is nearest at a place. */
function looker(meshes: readonly Mesh[], view: View) {
  const size = 0.01;
  const cells = new Map<string, { a: number[]; b: number[]; c: number[]; stone: number; out: [number, number, number] }[]>();
  for (const m of meshes)
    for (let i = 0; i < m.triangles.length; i += 3) {
      const [a, b, c] = [0, 1, 2].map((k) => {
        const o = m.triangles[i + k]! * CORNER;
        return view(m.corners[o]!, m.corners[o + 1]!, m.corners[o + 2]!);
      }) as unknown as [number[], number[], number[]];
      const o = m.triangles[i]! * CORNER;
      const face = { a, b, c, stone: m.corners[o + 6]!, out: [m.corners[o + 3]!, m.corners[o + 4]!, m.corners[o + 5]!] as [number, number, number] };
      const span = (k: number) => [Math.min(a[k]!, b[k]!, c[k]!), Math.max(a[k]!, b[k]!, c[k]!)].map((v) => Math.floor(v / size)) as [number, number];
      const [[x0, x1], [y0, y1]] = [span(0), span(1)];
      for (let x = x0; x <= x1; x++)
        for (let y = y0; y <= y1; y++) {
          const key = `${x},${y}`;
          if (!cells.has(key)) cells.set(key, []);
          cells.get(key)!.push(face);
        }
    }
  return (x: number, y: number): Seen | null => {
    let best: Seen | null = null;
    for (const { a, b, c, stone, out } of cells.get(`${Math.floor(x / size)},${Math.floor(y / size)}`) ?? []) {
      const area = (b[0]! - a[0]!) * (c[1]! - a[1]!) - (c[0]! - a[0]!) * (b[1]! - a[1]!);
      if (Math.abs(area) < 1e-12) continue;
      const at = (px: number, py: number) => {
        const v = ((px - a[0]!) * (c[1]! - a[1]!) - (c[0]! - a[0]!) * (py - a[1]!)) / area;
        const w = ((b[0]! - a[0]!) * (py - a[1]!) - (px - a[0]!) * (b[1]! - a[1]!)) / area;
        return { v, w, h: a[2]! + v * (b[2]! - a[2]!) + w * (c[2]! - a[2]!) };
      };
      const { v, w, h } = at(x, y);
      if (v < -1e-6 || w < -1e-6 || v + w > 1 + 1e-6) continue;
      if (!best || h > best.h) best = { h, stone, out, at: (px, py) => at(px, py).h };
    }
    return best;
  };
}

/** The ends of `lines`' lines that are in the open, among all these meshes (`others`: more lines they may end at), as one looks at them. `near`: how far off what they end at may be. */
export function openEnds(lines: Mesh, meshes: readonly Mesh[], view: View, others: readonly Mesh[] = [], near = 0.0009): { x: number; y: number; light: number }[] {
  const at = looker(meshes, view);
  type Piece = { p: [number, number, number]; q: [number, number, number]; half: number; light: number; own: boolean };
  const pieces: Piece[] = [];
  for (const m of [lines, ...others])
    for (let i = 0; i < m.lines.length; i += LINE) {
      const [x0, y0, x1, y1, z0, half, light, , z1] = m.lines.subarray(i, i + LINE) as unknown as [number, number, number, number, number, number, number, number, number];
      // (A slot's hollow is drawn as a line too, as broad as it is: lines may end at it.)
      if (light < LIT) pieces.push({ p: view(x0, y0, z0), q: view(x1, y1, z1), half: Math.abs(half), light, own: m === lines && Math.abs(half) < 0.0015 });
    }
  const off = ([px, py]: readonly number[], { p, q }: Piece) => {
    const [dx, dy] = [q[0] - p[0], q[1] - p[1]];
    const k = Math.min(1, Math.max(0, ((px! - p[0]) * dx + (py! - p[1]) * dy) / (dx * dx + dy * dy || 1)));
    return Math.hypot(px! - p[0] - k * dx, py! - p[1] - k * dy);
  };
  const open: { x: number; y: number; light: number }[] = [];
  for (const piece of pieces) {
    if (!piece.own) continue;
    for (const [end, from] of [[piece.p, piece.q], [piece.q, piece.p]] as const) {
      const long = Math.hypot(end[0] - from[0], end[1] - from[1]);
      if (long < 1e-6) continue;
      const [dx, dy] = [(end[0] - from[0]) / long, (end[1] - from[1]) / long];
      // (Another line there: the next piece of this one, or one it meets.)
      if (pieces.some((o) => o !== piece && off(end, o) < near + o.half)) continue;
      const under = at(end[0] - dx * 0.0002, end[1] - dy * 0.0002);
      if (!under || under.h > end[2] + 0.0006) continue;
      const before = at(end[0] - dx * 0.0006, end[1] - dy * 0.0006) ?? under;
      // (An edge there: past it other stone, one that looks another way, higher or lower.)
      const edge = [0.3, 0.6, 1].some((k) => {
        const [x, y] = [end[0] + dx * (near + piece.half) * k, end[1] + dy * (near + piece.half) * k];
        const past = at(x, y);
        return !past || past.stone !== before.stone || past.out[0] * before.out[0] + past.out[1] * before.out[1] + past.out[2] * before.out[2] < 0.9985 || Math.abs(past.h - before.at(x, y)) > 0.0004;
      });
      if (!edge) open.push({ x: end[0], y: end[1], light: piece.light });
    }
  }
  return open;
}
