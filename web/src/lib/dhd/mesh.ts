// The DHD's head as triangles (lib/dhd/layout.ts: its measures, its frame): an oval dish with a thick rounded rim, which goes
// on behind as two arms, thinner and thinner, clear of the dish and open between them; the dial's two steps, a raised key for each symbol, the
// pleated collar, the dome. Its colours, the engraved arcs, the symbols and the lights are the shader's (glDhd.ts). Pure.
import { GAP, HEAD, MAX_KEYS, OVAL, around, dialHeight, keyOutline, onOval, type DhdKey } from './layout.ts';

export type V3 = [number, number, number];

/** What a triangle is part of: the dish, the rim and its arms, the dial under the keys, a key's top, its bevelled edge, the collar, the dome. */
export const PART = { dish: 0, rim: 1, dial: 2, key: 3, bevel: 4, collar: 5, dome: 6 } as const;

/** Numbers a corner: its place, its way out, its part, its key's number. */
export const DHD_CORNER = 8;

export type DhdMesh = { corners: Float32Array; triangles: Uint16Array };

/** Where the arms end, radians round from the back. */
export const ARM_END = 0.5;
/** The rim at the front, at the side, at an arm's end: half its width, half its height, its middle's height over the dish, m. */
const RIM = [
  { across: 0.061, up: 0.061, y: -0.018 },
  { across: 0.047, up: 0.05, y: -0.008 },
  { across: 0.019, up: 0.021, y: 0.1 },
] as const;
const PLEATS = 28;

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 => {
  const n = Math.hypot(...a) || 1;
  return [a[0] / n, a[1] / n, a[2] / n];
};
const smooth = (t: number) => {
  const k = Math.min(1, Math.max(0, t));
  return k * k * (3 - 2 * k);
};

class Shell {
  corners: number[] = [];
  triangles: number[] = [];

  corner(at: V3, out: V3, part: number, key = -1): number {
    this.corners.push(...at, ...out, part, key);
    return this.corners.length / DHD_CORNER - 1;
  }

  /** A flat face, its corners in order round it, looking up (or out of the middle when upright). */
  flat(points: V3[], part: number, key = -1) {
    let out = unit(cross(sub(points[1]!, points[0]!), sub(points[2]!, points[0]!)));
    const p = points[0]!;
    if (out[1] < -1e-6 || (Math.abs(out[1]) < 0.02 && out[0] * p[0] + out[2] * p[2] < 0)) out = [-out[0], -out[1], -out[2]];
    const at = points.map((q) => this.corner(q, out, part, key));
    for (let i = 2; i < at.length; i++) this.triangles.push(at[0]!, at[i - 1]!, at[i]!);
  }

  /** A surface through rows of corners, each row as long as the next, smooth across them. */
  sheet(rows: { at: V3; out: V3 }[][], part: number) {
    const at = rows.map((row) => row.map((c) => this.corner(c.at, c.out, part)));
    for (let i = 1; i < at.length; i++)
      for (let j = 1; j < at[i]!.length; j++) {
        const [a, b, c, d] = [at[i - 1]![j - 1]!, at[i - 1]![j]!, at[i]![j - 1]!, at[i]![j]!];
        this.triangles.push(a, b, d, a, d, c);
      }
  }

  /** A profile (r, y) turned all the way round; `smoothed`: one rounded surface, else a band for each piece of it. */
  turned(profile: readonly (readonly [number, number])[], part: number, smoothed = false, segments = 72) {
    const way = (a: readonly [number, number], b: readonly [number, number]) => {
      const n = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      return [(a[1] - b[1]) / n, (b[0] - a[0]) / n] as const;
    };
    const pieces = smoothed ? [profile] : profile.slice(1).map((p, i) => [profile[i]!, p]);
    for (const piece of pieces) {
      const outs = piece.map((p, i) => {
        const before = i > 0 ? way(piece[i - 1]!, p) : way(p, piece[1]!);
        const after = i < piece.length - 1 ? way(p, piece[i + 1]!) : before;
        return [before[0] + after[0], before[1] + after[1]] as const;
      });
      this.sheet(
        Array.from({ length: segments + 1 }, (_, s) =>
          piece.map(([r, y], i) => {
            const [x, z] = around(1, (s / segments) * 2 * Math.PI);
            return { at: [x * r, y, z * r] as V3, out: unit([x * outs[i]![0], outs[i]![1], z * outs[i]![0]]) };
          }),
        ),
        part,
      );
    }
  }
}

/** The rim so far round from the front (radians, up to the arms' ends on either side): its middle, how thick it is. */
export function rimAt(turn: number): { x: number; y: number; z: number; across: number; up: number } {
  const side = Math.abs(turn);
  const quarter = Math.PI / 2;
  const behind = side > quarter;
  const t = behind ? (side - quarter) / (quarter - ARM_END) : smooth(side / quarter);
  const [a, b] = behind ? [RIM[1], RIM[2]] : [RIM[0], RIM[1]];
  const [x, z] = onOval(OVAL.rim, turn);
  return { x, z, y: a.y + (b.y - a.y) * t, across: a.across + (b.across - a.across) * t, up: a.up + (b.up - a.up) * t };
}

function rim(shell: Shell) {
  const sides = 16;
  const steps = 112;
  // From one arm's end, round the front, to the other's.
  const rows = Array.from({ length: steps + 1 }, (_, i) => {
    const at = rimAt((Math.PI - ARM_END) * ((2 * i) / steps - 1));
    // Out of the oval, level.
    const out = unit([at.x / OVAL.rim.across ** 2, 0, at.z / (at.z > 0 ? OVAL.rim.front : OVAL.rim.back) ** 2]);
    return Array.from({ length: sides + 1 }, (_, j) => {
      const a = (j / sides) * 2 * Math.PI;
      const [c, s] = [Math.cos(a), Math.sin(a)];
      // A little squarer than an ellipse.
      const [u, v] = [Math.sign(c) * Math.abs(c) ** 0.8 * at.across, Math.sign(s) * Math.abs(s) ** 0.8 * at.up];
      return { at: [at.x + out[0] * u, at.y + v, at.z + out[2] * u] as V3, out: unit([(out[0] * c) / at.across, s / at.up, (out[2] * c) / at.across]) };
    });
  });
  shell.sheet(rows, PART.rim);
  // The arms' ends, cut flat.
  const middle = (row: { at: V3 }[]) => row.slice(1).reduce<V3>((m, c) => [m[0] + c.at[0] / sides, m[1] + c.at[1] / sides, m[2] + c.at[2] / sides], [0, 0, 0]);
  for (const [end, next] of [[rows[0]!, rows[1]!], [rows[steps]!, rows[steps - 1]!]] as const) {
    const out = unit(sub(middle(end), middle(next)));
    const centre = shell.corner(middle(end), out, PART.rim);
    const at = end.map((c) => shell.corner(c.at, out, PART.rim));
    for (let i = 1; i < at.length; i++) shell.triangles.push(centre, at[i - 1]!, at[i]!);
  }
}

/** The dish: from under the dial out to its oval lip, a shallow hollow, then down under it. */
function dish(shell: Shell) {
  const round = 120;
  const foot = 0.4;
  // How far out (0 under the dial's edge, 1 the lip), how high.
  const profile: readonly (readonly [number, number])[] = [[0, -0.004], [0.35, -0.006], [0.7, -0.002], [0.9, 0.003], [1, -0.004], [1.03, -0.02], [1, -0.05]];
  const rows = Array.from({ length: round + 1 }, (_, i) => {
    const [ox, oz] = onOval(OVAL.dish, (i / round) * 2 * Math.PI);
    const far = Math.hypot(ox, oz);
    const way = [ox / far, oz / far] as const;
    const wide = far - foot;
    return profile.map(([t, y], j) => {
      const [p, n] = [profile[Math.max(0, j - 1)]!, profile[Math.min(profile.length - 1, j + 1)]!];
      const [run, rise] = [(n[0] - p[0]) * wide, n[1] - p[1]];
      return { at: [way[0] * (foot + wide * t), y, way[1] * (foot + wide * t)] as V3, out: unit([-way[0] * rise, run, -way[1] * rise]) };
    });
  });
  shell.sheet(rows, PART.dish);
}

/** A key: its top a little inside its edge, the bevel down to the dial round it. */
function key(shell: Shell, k: DhdKey, index: number) {
  const segments = 6;
  const top = keyOutline(k, GAP / 2 + 0.003, segments);
  const foot = keyOutline(k, GAP / 2, segments, 0);
  const n = top.length;
  // (In strips from arc to arc: the top is a piece of a cone.)
  const half = n / 2;
  for (let i = 1; i < half; i++) shell.flat([top[i - 1]!, top[i]!, top[n - 1 - i]!, top[n - i]!], PART.key, index);
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n;
    shell.flat([top[i]!, foot[i]!, foot[j]!, top[j]!], PART.bevel, index);
  }
}

/** The pleats round the dome: ridges from its edge down to the keys, folded like a fan. */
function collar(shell: Shell) {
  const y = HEAD.inner.y0;
  const ring = (r: number, up: number, i: number): V3 => {
    const [x, z] = around(r, (i / (2 * PLEATS)) * 2 * Math.PI);
    return [x, y + up, z];
  };
  const inside = (i: number) => ring(HEAD.dome - 0.004, 0.036, i);
  const crest = (i: number) => (i % 2 ? ring(0.127, 0.024, i) : ring(0.133, 0.043, i));
  const foot = (i: number) => (i % 2 ? ring(0.142, -0.002, i) : ring(HEAD.collar, 0.004, i));
  for (let i = 0; i < 2 * PLEATS; i++) {
    shell.flat([inside(i), crest(i), crest(i + 1)], PART.collar);
    shell.flat([inside(i), crest(i + 1), inside(i + 1)], PART.collar);
    shell.flat([crest(i), foot(i), crest(i + 1)], PART.collar);
    shell.flat([crest(i + 1), foot(i), foot(i + 1)], PART.collar);
  }
}

/** The head of a DHD with these keys. */
export function headMesh(keys: readonly DhdKey[]): DhdMesh {
  if (keys.length > MAX_KEYS) throw new Error(`a DHD has ${MAX_KEYS} keys at most`);
  const shell = new Shell();
  const { outer, inner } = HEAD;
  dish(shell);
  const step = (ring: 'outer' | 'inner', from: number) => {
    const { r0, r1 } = HEAD[ring];
    shell.turned([[r0 - 0.012, dialHeight(ring, r0 - 0.012)], [r1 + 0.004, dialHeight(ring, r1 + 0.004) + 0.004], [r1 + 0.012, dialHeight(ring, r1) - 0.004], [r1 + 0.016, from]], PART.dial, false, 96);
  };
  step('outer', -0.01);
  step('inner', outer.y0 - 0.004);
  keys.forEach((k, i) => key(shell, k, i));
  shell.turned([[0.1, inner.y0], [inner.r0, inner.y0]], PART.dial);
  collar(shell);
  // The dome: a low cap.
  const rise = 0.052;
  const base = inner.y0 + 0.034;
  shell.turned(Array.from({ length: 13 }, (_, i) => [Math.sin((i / 12) * (Math.PI / 2)) * HEAD.dome, base + Math.cos((i / 12) * (Math.PI / 2)) * rise] as const), PART.dome, true);
  rim(shell);
  return { corners: new Float32Array(shell.corners), triangles: new Uint16Array(shell.triangles) };
}
