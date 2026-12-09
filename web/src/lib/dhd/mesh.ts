// The DHD as triangles (lib/dhd/layout.ts: its measures, its frame): an oval dish with a thick rounded rim, which goes
// on behind as two arms, thinner and thinner, clear of the dish and open between them; the dial's two steps, a raised key for each symbol, the
// pleated collar, the dome. Under it, upright, its base: six thick legs round a ribbed core. Its colours, the engraved arcs, the symbols and the lights are the shader's (glDhd.ts). Pure.
import { DIAL_LIP, GAP, HEAD, MAX_KEYS, OVAL, around, dialHeight, keyOutline, onOval, type DhdKey } from './layout.ts';

export type V3 = [number, number, number];

/**
 * What a triangle is part of: the dish, the rim and its arms, the dial under the keys, a key's top, its bevelled edge, the collar's
 * pleats, the dome, a leg, the core between the legs, the dish's underside, the ground (the base's shade on it alone), the toothed band
 * round the dome.
 */
export const PART = { dish: 0, rim: 1, dial: 2, key: 3, bevel: 4, collar: 5, dome: 6, leg: 7, core: 8, under: 9, floor: 10, band: 11 } as const;

/** Numbers a corner: its place, its way out, its part, its key's number (a leg's, for a leg). */
export const DHD_CORNER = 8;

/** `dial`: which of its triangles' corners are the dial's (its keys, the collar, the dome: all its lights), from and to; `solid`: how many are all but the ground's, which come last. */
export type DhdMesh = { corners: Float32Array; triangles: Uint16Array; dial: readonly [number, number]; solid: number };

const made = new WeakMap<readonly DhdKey[], DhdMesh>();

/** Where the arms end, radians round from the back. */
export const ARM_END = 0.5;
/** The rim at the front, at the side, at an arm's end: half its width, half its height, its middle's height over the dish, m. */
const RIM = [
  { across: 0.061, up: 0.061, y: -0.018 },
  { across: 0.047, up: 0.05, y: -0.008 },
  { across: 0.019, up: 0.021, y: 0.1 },
] as const;
const PLEATS = 32;

/** How far the head leans towards whoever stands at it, radians; how far over the ground the dish's middle is, m. */
export const LEAN = 0.54;
export const STANDS = 0.82;
/**
 * The legs on one side, front to back: where each leaves the dish and where it stands, radians round from the front. In pairs, as on the
 * prop: two feet together, then two tops.
 */
const LEGS = [
  { top: 0.6, foot: 0.33 },
  { top: 1.2, foot: 1.62 },
  { top: 2.72, foot: 2.3 },
] as const;
/** The ovals their middles are on: under the dish, on the ground (half its width, half its depth, m). */
const STANCE = { top: { across: 0.35, front: 0.23, back: 0.25 }, foot: { across: 0.39, front: 0.25, back: 0.26 } } as const;
/** An upright place or way (y up, z level towards whoever stands at it), in the head's own frame. */
export const upright = ([x, y, z]: readonly [number, number, number]): V3 => [x, y * Math.cos(LEAN) + z * Math.sin(LEAN), z * Math.cos(LEAN) - y * Math.sin(LEAN)];
/** The line round its feet on the ground. */
export const feetAt = (turn: number): V3 => {
  const { across, front, back } = STANCE.foot;
  const [x, z] = onOval({ across: across + 0.1, front: front + 0.1, back: back + 0.1 }, turn);
  return upright([x, -STANDS, z]);
};
/** Down a leg (0 its top, 1 the ground): half its width, half its depth, m. */
const LEG = [[0, 0.1, 0.09], [0.35, 0.1, 0.092], [0.7, 0.112, 0.1], [0.95, 0.128, 0.112], [0.985, 0.127, 0.111], [1, 0.12, 0.104]] as const;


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
  sheet(rows: { at: V3; out: V3 }[][], part: number, key = -1) {
    const at = rows.map((row) => row.map((c) => this.corner(c.at, c.out, part, key)));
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
    const turn = (Math.PI - ARM_END) * ((2 * i) / steps - 1);
    const at = rimAt(turn);
    const lifts = smooth((Math.abs(turn) - 1.3) / 0.6);
    // Out of the oval, level.
    const out = unit([at.x / OVAL.rim.across ** 2, 0, at.z / (at.z > 0 ? OVAL.rim.front : OVAL.rim.back) ** 2]);
    return Array.from({ length: sides + 1 }, (_, j) => {
      const a = (j / sides) * 2 * Math.PI;
      const [c, s] = [Math.cos(a), Math.sin(a)];
      // A little squarer than an ellipse; an arm is round underneath.
      const square = s < 0 ? 0.8 + 0.2 * lifts : 0.8;
      const [u, v] = [Math.sign(c) * Math.abs(c) ** square * at.across, Math.sign(s) * Math.abs(s) ** square * at.up];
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

/**
 * The dish's edge, so far round from the front (radians): in front inside the rim, thin; behind, where the rim lifts off it as the arms, as thick and as round as the rim
 * is there (the owner's request, 2026-12-09, after their photographs: one cast piece, not a thin plate). How deep it goes, m.
 */
const edgeAt = (turn: number) => {
  const side = Math.abs(Math.atan2(Math.sin(turn), Math.cos(turn)));
  return 0.05 + 0.034 * smooth((side - 1.15) / 0.75);
};
const DISH_FOOT = 0.4;
/** How far out (of the dish's width past the dial, 1 its lip), how high: a shallow hollow, the lip, a half round, under it. */
const EDGE = 9;
const dishProfile = (deep: number): (readonly [number, number])[] => [
  [0, -0.004], [0.35, -0.006], [0.7, -0.002], [0.9, 0.003],
  ...Array.from({ length: EDGE }, (_, i) => {
    const a = (i / (EDGE - 1)) * Math.PI;
    return [0.97 + 0.06 * Math.sin(a), -(deep + 0.001) / 2 + ((deep - 0.001) / 2) * Math.cos(a)] as const;
  }),
];
/** The dish: from under the dial out to its oval lip, then round its edge and under it. */
function dish(shell: Shell) {
  const round = 160;
  const foot = DISH_FOOT;
  const rows = Array.from({ length: round + 1 }, (_, i) => {
    const turn = (i / round) * 2 * Math.PI;
    const [ox, oz] = onOval(OVAL.dish, turn);
    const far = Math.hypot(ox, oz);
    const way = [ox / far, oz / far] as const;
    const wide = far - foot;
    const profile = dishProfile(edgeAt(turn));
    return profile.map(([t, y], j) => {
      const [p, n] = [profile[Math.max(0, j - 1)]!, profile[Math.min(profile.length - 1, j + 1)]!];
      const [run, rise] = [(n[0] - p[0]) * wide, n[1] - p[1]];
      return { at: [way[0] * (foot + wide * t), y, way[1] * (foot + wide * t)] as V3, out: unit([-way[0] * rise, run, -way[1] * rise]) };
    });
  });
  shell.sheet(rows, PART.dish);
}

/**
 * Where an arm leaves the dish: its round underside goes over into the dish's edge in a soft hollow, which closes to a notch as the arm lifts off (the owner's
 * photographs: there is no seam).
 */
const WEB = { from: 1.0, to: 1.98, steps: 28, across: 7 } as const;
function webs(shell: Shell) {
  for (const side of [1, -1])
    shell.sheet(
      Array.from({ length: WEB.steps + 1 }, (_, i) => {
        const k = i / WEB.steps;
        const turn = side * (WEB.from + (WEB.to - WEB.from) * k);
        const at = rimAt(turn);
        const n = Math.hypot(at.x / OVAL.rim.across ** 2, at.z / (at.z > 0 ? OVAL.rim.front : OVAL.rim.back) ** 2);
        const out = [at.x / OVAL.rim.across ** 2 / n, at.z / (at.z > 0 ? OVAL.rim.front : OVAL.rim.back) ** 2 / n] as const;
        // From low on the arm's outer side (under it, where it lifts off), to the middle of the dish's edge (its lip there).
        const a = -0.75 - 0.75 * smooth(k);
        const top = [at.across * Math.cos(a) ** 0.8, at.y + at.up * -(Math.abs(Math.sin(a)) ** 0.8)] as const;
        const [dx, dz] = onOval(OVAL.dish, turn);
        const far = Math.hypot(dx, dz);
        const lip = (far + 0.028 * (far - DISH_FOOT)) / far;
        const foot = (dx * lip - at.x) * out[0] + (dz * lip - at.z) * out[1];
        const low = [foot, -edgeAt(turn) * (0.8 - 0.75 * smooth(k))] as const;
        // (Hollow: bent in towards both.)
        const bend = [Math.min(top[0], low[0]), (top[1] + low[1]) / 2] as const;
        const on = (t: number) => [0, 1].map((j) => (1 - t) ** 2 * top[j]! + 2 * t * (1 - t) * bend[j]! + t * t * low[j]!) as [number, number];
        return Array.from({ length: WEB.across + 1 }, (_, j) => {
          const t = j / WEB.across;
          const [u, y] = on(t);
          const [p, q] = [on(Math.max(0, t - 0.1)), on(Math.min(1, t + 0.1))];
          const [du, dy] = [q[0] - p[0], q[1] - p[1]];
          return { at: [at.x + out[0] * u, y, at.z + out[1] * u] as V3, out: unit([-dy * out[0], du - 1e-6, -dy * out[1]]) };
        });
      }),
      PART.rim,
    );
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

/**
 * Round the dome: a flat band with small teeth pointing out, and under them a steep pleated skirt down to the keys, a ridge under each
 * tooth's point (the owner's photographs, close up). Radii and heights, m.
 */
const BAND = { inside: 0.111, between: 0.1195, point: 0.1305, top: 0.151 } as const;
const SKIRT = { ridge: [[0.1305, 0.149], [0.1515, 0.111]], valley: [[0.1195, 0.147], [0.1405, 0.109]] } as const;

/** The dome: how high over where it goes into the band, and that place's height, m. */
export const DOME = { rise: 0.053, base: BAND.top - 0.004 } as const;

function collar(shell: Shell) {
  const ring = (r: number, y: number, i: number): V3 => {
    const [x, z] = around(r, (i / (2 * PLEATS)) * 2 * Math.PI);
    return [x, y, z];
  };
  // A ridge at each even step, a valley at each odd one.
  for (let i = 0; i < 2 * PLEATS; i += 2) {
    const [before, after] = [i - 1, i + 1];
    const { inside, between, point, top } = BAND;
    shell.flat([ring(inside, top, before), ring(between, top, before), ring(between, top, after), ring(inside, top, after)], PART.band);
    shell.flat([ring(between, top, before), ring(point, top - 0.002, i), ring(between, top, after)], PART.band);
    const { ridge, valley } = SKIRT;
    for (const side of [before, after]) shell.flat([ring(...ridge[0], i), ring(...ridge[1], i), ring(...valley[1], side), ring(...valley[0], side)], PART.collar);
  }
}

/** How far round the ground its shade reaches past its feet, m. */
export const SHADE = 0.22;

/** The base: what closes the dish underneath, the legs, the core they stand round. */
function pedestal(shell: Shell) {
  // Just inside the dish's underside, which leans.
  const under = (z: number) => -z * Math.tan(LEAN) - 0.1;
  const ring = <T>(n: number, of: (turn: number) => T) => Array.from({ length: n + 1 }, (_, i) => of((i / n) * 2 * Math.PI));
  shell.sheet(
    ring(64, (turn) => {
      const [ex, ez] = onOval(OVAL.dish, turn);
      const far = Math.hypot(ex, ez);
      const [x, z] = [ex, ez].map((v) => v * (1 - (0.04 * (far - DISH_FOOT)) / far)) as [number, number];
      const [ux, uz] = onOval({ across: 0.42, front: 0.34, back: 0.34 }, turn);
      const out = unit([x, -0.5, z]);
      return [{ at: [x, 0.003 - edgeAt(turn), z] as V3, out }, { at: [ux, -0.12, uz] as V3, out }, { at: [0, -0.13, 0] as V3, out: [0, -1, 0] as V3 }];
    }),
    PART.under,
  );
  LEGS.flatMap((l) => [{ ...l, side: 1 }, { ...l, side: -1 }]).forEach(({ top, foot, side }, number) => {
    const [tx, tz] = onOval(STANCE.top, side * top);
    const [fx, fz] = onOval(STANCE.foot, side * foot);
    const ty = under(tz);
    shell.sheet(
      LEG.flatMap((row, i) => (i < LEG.length - 1 && LEG[i + 1]![0] - row[0] > 0.2 ? [0, 1, 2, 3].map((k) => row.map((v, j) => v + ((LEG[i + 1]![j]! - v) * k) / 4)) : [[...row]])).map(([t, wide, deep]) => {
        const s = 0.35 * t! + 0.65 * smooth(t!);
        const [x, y, z] = [tx + (fx - tx) * s, ty + (-STANDS - ty) * t!, tz + (fz - tz) * s];
        const n = Math.hypot(x, z) || 1;
        const [ox, oz] = [x / n, z / n];
        return ring(28, (a) => {
          const [c, w] = [Math.cos(a), Math.sin(a)];
          return {
            at: upright([x + ox * c * deep! - oz * w * wide!, y, z + oz * c * deep! + ox * w * wide!]),
            out: upright(unit([(ox * c) / deep! - (oz * w) / wide!, t! > 0.97 ? -2 : 0.6, (oz * c) / deep! + (ox * w) / wide!])),
          };
        });
      }),
      PART.leg,
      number,
    );
  });
  shell.sheet([0, 1].map((foot) => ring(40, (turn) => {
    const [x, z] = onOval({ across: 0.3, front: 0.18, back: 0.2 }, turn);
    return { at: upright([x, foot ? -STANDS : under(z), z]), out: upright(unit([x, 0, z])) };
  })), PART.core);
}

/** The ground round its feet, for its shade. */
function floor(shell: Shell) {
  const [w, d] = [STANCE.foot.across + 0.11 + SHADE, STANCE.foot.front + 0.11 + SHADE];
  shell.sheet([-1, 1].map((z) => [-1, 1].map((x) => ({ at: upright([x * w, -STANDS, z * d]), out: upright([x, 0, z]) }))), PART.floor);
}

/** The foot of the dial's outer wall, just under the dish: its radius, its height, m. */
export const DIAL_FOOT = { r: HEAD.outer.r1 + 0.016, y: -0.01 } as const;

/** The whole DHD with these keys: its head, then its base. */
export function dhdMesh(keys: readonly DhdKey[]): DhdMesh {
  const had = made.get(keys);
  if (had) return had;
  if (keys.length > MAX_KEYS) throw new Error(`a DHD has ${MAX_KEYS} keys at most`);
  const shell = new Shell();
  const { outer, inner } = HEAD;
  dish(shell);
  const from = shell.triangles.length;
  const step = (ring: 'outer' | 'inner', foot: number) => {
    const { r0, r1 } = HEAD[ring];
    shell.turned([[r0 - 0.012, dialHeight(ring, r0 - 0.012)], [r1 + 0.004, dialHeight(ring, r1 + 0.004) + DIAL_LIP], [r1 + 0.012, dialHeight(ring, r1) - 0.004], [r1 + 0.016, foot]], PART.dial, false, 96);
  };
  step('outer', DIAL_FOOT.y);
  step('inner', outer.y0 - 0.004);
  keys.forEach((k, i) => key(shell, k, i));
  shell.turned([[0.1, inner.y0], [inner.r0, inner.y0]], PART.dial);
  collar(shell);
  // The dome: a low cap.
  const { rise, base } = DOME;
  shell.turned(Array.from({ length: 13 }, (_, i) => [Math.sin((i / 12) * (Math.PI / 2)) * HEAD.dome, base + Math.cos((i / 12) * (Math.PI / 2)) * rise] as const), PART.dome, true);
  const dial = [from, shell.triangles.length] as const;
  rim(shell);
  webs(shell);
  pedestal(shell);
  const solid = shell.triangles.length;
  floor(shell);
  const mesh = { corners: new Float32Array(shell.corners), triangles: new Uint16Array(shell.triangles), dial, solid };
  made.set(keys, mesh);
  return mesh;
}
