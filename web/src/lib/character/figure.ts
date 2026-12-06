// What the experimental character looks like (docs/CHARACTER_PLAN.md): an SG team member in olive fatigues, a dark vest
// and boots, a small pack and a cap, the code that closes the iris on his left forearm. Made by this code alone: tubes
// round his bones (lib/character/body.ts), in flat colours the renderer (lib/character/glCharacter.ts) gives a lit tone
// and a shaded one. In metres, standing straight, arms down, facing the viewer: x to his left, y up, z ahead. A man, or a
// woman (the owner's request, 2026-12-07) in the same uniform cut to her (`HER`), her hair tied behind her cap; her lengths
// in shares of her size, as her bones' are (body.ts `BUILDS`). Pure.
import type { Figure } from '@stargate/shared';
import { BUILDS, CHEST, HEAD, JOINTS, NECK, PELVIS, TAIL, WAIST, armBones, legBones } from './body.ts';

type V3 = readonly [number, number, number];
/** Which bone carries a ring, or two and the second's share. */
type Carried = number | readonly [number, number, number];
/**
 * A ring of a tube: its middle, how far it goes to each side, ahead and behind (along z; up and down for a tube lying
 * along z); `n`: 2 round, more: squarer. `dark`: how much it is kept from the light (a fold, the inside of a limb).
 */
type Ring = { at: V3; side: number; ahead: number; behind?: number; n?: number; bone: Carried; dark?: number };
type Rgb = readonly [number, number, number];

/** Numbers a corner: its place, its way out, its colour, its bones and the second's share, how dark it is. */
export const CORNER = 13;
export type Mesh = { corners: Float32Array; triangles: Uint16Array };

const hex = (c: string): Rgb => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255) as unknown as Rgb;
export const COLORS = {
  shirt: hex('#70744f'),
  trousers: hex('#64684a'),
  pocket: hex('#6b6f4f'),
  cap: hex('#5c6044'),
  brim: hex('#4c5039'),
  vest: hex('#3d4038'),
  pouch: hex('#4a4d42'),
  pack: hex('#464a38'),
  strap: hex('#30322d'),
  belt: hex('#2c2d29'),
  buckle: hex('#8d8a7c'),
  boots: hex('#2d2a26'),
  sole: hex('#1e1c1a'),
  tee: hex('#24252a'),
  skin: hex('#c8997a'),
  lips: hex('#a86f5c'),
  hair: hex('#3c2d24'),
  herHair: hex('#6d4630'),
  herBrow: hex('#4d3223'),
  herLips: hex('#ad5f54'),
  white: hex('#ddd5ca'),
  iris: hex('#2c211b'),
  device: hex('#33363a'),
  screen: hex('#7fb7a5'),
  patch: hex('#23304a'),
  gold: hex('#b79a55'),
} as const;

/** Where a part goes about its middle at each height: how far to the sides, ahead and behind, in the man's. */
type Cut = readonly (readonly [y: number, side: number, ahead: number, behind: number])[];
/** Her uniform and what is in it: narrower shoulders and waist, hips as wide as his and a little over, finer limbs, hands, boots and jaw. */
const HER = {
  trunk: [[0.84, 1.02, 0.95, 1.02], [0.905, 1.05, 0.95, 1.06], [0.955, 1.05, 0.95, 1.08], [1.005, 1, 0.94, 1.03], [1.05, 0.925, 0.92, 0.95], [1.1, 0.87, 0.89, 0.9], [1.15, 0.855, 0.885, 0.88], [1.21, 0.865, 0.92, 0.87], [1.275, 0.875, 1.01, 0.87], [1.315, 0.88, 1.045, 0.87], [1.355, 0.88, 1.01, 0.87], [1.405, 0.88, 0.92, 0.87], [1.45, 0.88, 0.88, 0.87], [1.5, 0.85, 0.85, 0.85]],
  neck: [[1.47, 0.84, 0.86, 0.86], [1.61, 0.85, 0.88, 0.88]],
  head: [[1.56, 0.8, 0.92, 0.9], [1.584, 0.835, 0.945, 0.93], [1.604, 0.87, 0.962, 0.95], [1.63, 0.915, 0.972, 0.96], [1.66, 0.95, 0.978, 0.97], [1.7, 0.965, 0.98, 0.97]],
  arm: [[0.75, 0.86, 0.84, 0.84], [0.87, 0.85, 0.85, 0.85], [1.1, 0.85, 0.85, 0.85], [1.42, 0.87, 0.87, 0.87]],
  leg: [[0.1, 0.89, 0.97, 0.97], [0.13, 0.9, 0.92, 0.92], [0.4, 0.92, 0.92, 0.93], [0.54, 0.93, 0.93, 0.93], [0.7, 0.97, 0.96, 0.97], [0.85, 1.02, 0.97, 1.03], [1, 1.02, 0.95, 1.04]],
} satisfies Record<string, Cut>;

class Builder {
  private corners: number[] = [];
  private triangles: number[] = [];
  private count = 0;
  /** Cuts what is made next to her measures (`cut`). */
  private fit: (p: V3) => V3 = (p) => p;

  /** What is made from now on is cut this way, about an upright line; as it is given: null. `short`: what is under this height is nearer it, by a share. */
  cut(how: Cut | null, x = 0, z = 0, short: { under: number; by: number } | null = null) {
    if (!how) {
      this.fit = (p) => p;
      return;
    }
    this.fit = ([px, y, pz]) => {
      let i = 1;
      while (i < how.length - 1 && how[i]![0] < y) i++;
      const [a, b] = [how[i - 1]!, how[i]!];
      const t = Math.min(1, Math.max(0, (y - a[0]) / (b[0] - a[0])));
      const s = t * t * (3 - 2 * t);
      const share = (k: 1 | 2 | 3) => a[k] + (b[k] - a[k]) * s;
      return [x + (px - x) * share(1), short && y < short.under ? y + (short.under - y) * short.by : y, z + (pz - z) * share(pz > z ? 2 : 3)];
    };
  }

  fitted(p: V3): V3 {
    return this.fit(p);
  }

  corner(p: V3, out: V3, c: Rgb, bone: Carried, dark: number): number {
    const [a, b, w] = typeof bone === 'number' ? [bone, bone, 0] : bone;
    this.corners.push(...p, ...out, ...c, a, b, w, dark);
    return this.count++;
  }

  triangle(a: number, b: number, c: number) {
    this.triangles.push(a, b, c);
  }

  /** A tube drawn smoothly through rings (`fine` more between each two), closed at its ends; `along`: 'y' upright, 'z' lying ahead. */
  tube(given: Ring[], color: Rgb, sides = 20, along: 'y' | 'z' = 'y', fine = 4) {
    const rings = smoothed(given, fine);
    const point = (r: Ring, j: number): V3 => {
      const a = (j / sides) * Math.PI * 2;
      const e = 2 / (r.n ?? 2);
      const c = Math.sign(Math.cos(a)) * Math.abs(Math.cos(a)) ** e;
      const s = Math.sign(Math.sin(a)) * Math.abs(Math.sin(a)) ** e;
      const depth = s * (s > 0 ? r.ahead : (r.behind ?? r.ahead));
      return this.fit(along === 'y' ? [r.at[0] + c * r.side, r.at[1], r.at[2] + depth] : [r.at[0] + c * r.side, r.at[1] + depth, r.at[2]]);
    };
    const middles = rings.map((r) => this.fit(r.at));
    const grid = rings.map((r) => Array.from({ length: sides }, (_, j) => point(r, j)));
    const ids = grid.map((ring, i) =>
      ring.map((p, j) => {
        const before = grid[Math.max(0, i - 1)]![j]!;
        const after = grid[Math.min(grid.length - 1, i + 1)]![j]!;
        const round = minus(ring[(j + 1) % sides]!, ring[(j + sides - 1) % sides]!);
        let out = unit(cross(round, minus(after, before)));
        if (dot(out, minus(p, middles[i]!)) < 0) out = [-out[0], -out[1], -out[2]];
        return this.corner(p, out, color, rings[i]!.bone, rings[i]!.dark ?? 0);
      }),
    );
    for (let i = 1; i < ids.length; i++)
      for (let j = 0; j < sides; j++) {
        const k = (j + 1) % sides;
        this.triangle(ids[i - 1]![j]!, ids[i - 1]![k]!, ids[i]![k]!);
        this.triangle(ids[i - 1]![j]!, ids[i]![k]!, ids[i]![j]!);
      }
    for (const end of [0, rings.length - 1]) {
      const r = rings[end]!;
      const out = unit(minus(middles[end]!, middles[end ? end - 1 : 1]!));
      const middle = this.corner(middles[end]!, out, color, r.bone, r.dark ?? 0);
      const rim = grid[end]!.map((p) => this.corner(p, out, color, r.bone, r.dark ?? 0));
      for (let j = 0; j < sides; j++) this.triangle(middle, rim[j]!, rim[(j + 1) % sides]!);
    }
  }

  /** A box with rounded corners: its middle, its half sizes. */
  box(at: V3, [w, h, d]: V3, color: Rgb, bone: Carried, dark = 0, round = 0.25) {
    const inset = Math.min(w, d) * round;
    const ring = (y: number, less: number): Ring => ({ at: [at[0], at[1] + y, at[2]], side: w - less, ahead: d - less, n: 7, bone, dark });
    this.tube([ring(-h, inset), ring(-h + inset, 0), ring(h - inset, 0), ring(h, inset)], color, 20, 'y', 1);
  }

  /** A flat patch facing `out`: an oval, or a band when `n` is high. */
  patch(at: V3, across: V3, up: V3, color: Rgb, bone: Carried, dark = 0, n = 2, sides = 12) {
    const out = unit(cross(across, up));
    const middle = this.corner(this.fit(at), out, color, bone, dark);
    const rim = Array.from({ length: sides }, (_, j) => {
      const a = (j / sides) * Math.PI * 2;
      const e = 2 / n;
      const c = Math.sign(Math.cos(a)) * Math.abs(Math.cos(a)) ** e;
      const s = Math.sign(Math.sin(a)) * Math.abs(Math.sin(a)) ** e;
      return this.corner(this.fit([at[0] + across[0] * c + up[0] * s, at[1] + across[1] * c + up[1] * s, at[2] + across[2] * c + up[2] * s]), out, color, bone, dark);
    });
    for (let j = 0; j < sides; j++) this.triangle(middle, rim[j]!, rim[(j + 1) % sides]!);
  }

  done(): Mesh {
    return { corners: new Float32Array(this.corners), triangles: new Uint16Array(this.triangles) };
  }
}

const minus = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (a: V3): V3 => {
  const n = Math.hypot(...a) || 1;
  return [a[0] / n, a[1] / n, a[2] / n];
};

/** A ring carried by the same two bones as its neighbour, so what lies between them can be too. */
function shared(a: Carried, b: Carried): [number, number, number, number] {
  const [a0, a1, aw] = typeof a === 'number' ? [a, a, 0] : a;
  const [b0, b1, bw] = typeof b === 'number' ? [b, b, 0] : b;
  const bones = [...new Set([a0, a1, b0, b1].filter((bone, i) => [aw < 1, aw > 0, bw < 1, bw > 0][i]))];
  const [first, second] = [bones[0]!, bones[1] ?? bones[0]!];
  const share = (x: number, y: number, w: number) => (x === second ? 1 - w : 0) + (y === second ? w : 0);
  return [first, second, first === second ? 0 : share(a0, a1, aw), first === second ? 0 : share(b0, b1, bw)];
}

/** `fine` - 1 rings more between each two, on a curve that never goes past them. */
function smoothed(rings: Ring[], fine: number): Ring[] {
  if (fine <= 1 || rings.length < 3) return rings;
  const values = (r: Ring) => [...r.at, r.side, r.ahead, r.behind ?? r.ahead, r.n ?? 2, r.dark ?? 0];
  const v = rings.map(values);
  const gap = rings.slice(1).map((r, i) => Math.max(1e-4, Math.hypot(r.at[0] - rings[i]!.at[0], r.at[1] - rings[i]!.at[1], r.at[2] - rings[i]!.at[2], r.side - rings[i]!.side)));
  const slope = (i: number, k: number) => {
    if (i === 0 || i === v.length - 1) return (v[i === 0 ? 1 : i]![k]! - v[i === 0 ? 0 : i - 1]![k]!) / gap[i === 0 ? 0 : i - 1]!;
    const [a, b] = [(v[i]![k]! - v[i - 1]![k]!) / gap[i - 1]!, (v[i + 1]![k]! - v[i]![k]!) / gap[i]!];
    return a * b <= 0 ? 0 : (2 * a * b) / (a + b);
  };
  const out: Ring[] = [rings[0]!];
  for (let i = 1; i < rings.length; i++) {
    const h = gap[i - 1]!;
    const [first, second, from, to] = shared(rings[i - 1]!.bone, rings[i]!.bone);
    for (let j = 1; j <= fine; j++) {
      const t = j / fine;
      const q = v[0]!.map((_, k) => (2 * t ** 3 - 3 * t * t + 1) * v[i - 1]![k]! + (t ** 3 - 2 * t * t + t) * h * slope(i - 1, k) + (3 * t * t - 2 * t ** 3) * v[i]![k]! + (t ** 3 - t * t) * h * slope(i, k));
      out.push({ at: [q[0]!, q[1]!, q[2]!], side: q[3]!, ahead: q[4]!, behind: q[5]!, n: q[6]!, dark: q[7]!, bone: j === fine ? rings[i]!.bone : [first, second, from + (to - from) * t] });
    }
  }
  return out;
}

function head(b: Builder, her: boolean) {
  // The neck, then the head: the jaw and the chin, the cheeks, the brow, the skull.
  b.cut(her ? HER.neck : null, 0, -0.015);
  b.tube(
    [
      { at: [0, 1.47, -0.03], side: 0.06, ahead: 0.054, behind: 0.058, bone: CHEST },
      { at: [0, 1.51, -0.022], side: 0.055, ahead: 0.052, behind: 0.054, bone: NECK, dark: 0.15 },
      { at: [0, 1.56, -0.012], side: 0.053, ahead: 0.05, behind: 0.056, bone: [NECK, HEAD, 0.5], dark: 0.35 },
      { at: [0, 1.61, -0.012], side: 0.052, ahead: 0.048, behind: 0.06, bone: HEAD, dark: 0.35 },
    ],
    COLORS.skin,
  );
  b.cut(her ? HER.head : null, 0, 0, { under: 1.66, by: 0.09 });
  b.tube(
    [
      { at: [0, 1.563, 0.05], side: 0.018, ahead: 0.026, behind: 0.022, bone: HEAD, dark: 0.3 },
      { at: [0, 1.569, 0.042], side: 0.033, ahead: 0.042, behind: 0.04, bone: HEAD, dark: 0.12 },
      { at: [0, 1.584, 0.028], side: 0.046, ahead: 0.061, behind: 0.052, bone: HEAD },
      { at: [0, 1.604, 0.014], side: 0.056, ahead: 0.077, behind: 0.074, n: 2.15, bone: HEAD },
      { at: [0, 1.63, 0.004], side: 0.0635, ahead: 0.0875, behind: 0.088, n: 2.15, bone: HEAD },
      { at: [0, 1.658, 0], side: 0.069, ahead: 0.0905, behind: 0.0945, n: 2.1, bone: HEAD },
      { at: [0, 1.684, 0], side: 0.0715, ahead: 0.0885, behind: 0.098, n: 2.1, bone: HEAD, dark: 0.1 },
      { at: [0, 1.706, 0], side: 0.0735, ahead: 0.0935, behind: 0.0995, bone: HEAD },
      { at: [0, 1.74, 0], side: 0.0735, ahead: 0.091, behind: 0.098, bone: HEAD },
      { at: [0, 1.768, 0], side: 0.062, ahead: 0.076, behind: 0.083, bone: HEAD },
      { at: [0, 1.786, 0], side: 0.03, ahead: 0.036, behind: 0.04, bone: HEAD },
    ],
    COLORS.skin,
    36,
  );
  // The hair under the cap: round the back and down to the nape, short over his ears, hers further forward over them.
  b.tube(
    [
      { at: [0, 1.618, -0.038], side: 0.05, ahead: 0.03, behind: 0.05, bone: HEAD, dark: 0.2 },
      { at: [0, 1.64, -0.032], side: 0.064, ahead: 0.034, behind: 0.0655, bone: HEAD },
      { at: [0, 1.675, -0.024], side: 0.0745, ahead: her ? 0.055 : 0.045, behind: 0.079, bone: HEAD },
      ...(her ? [{ at: [0, 1.694, -0.02] as const, side: 0.0775, ahead: 0.083, behind: 0.084, n: 2.5, bone: HEAD }] : []),
      { at: [0, her ? 1.704 : 1.72, -0.018], side: 0.0775, ahead: her ? 0.086 : 0.065, behind: 0.086, n: her ? 2.5 : 2, bone: HEAD },
    ],
    her ? COLORS.herHair : COLORS.hair,
    36,
  );
  if (her) {
    // Hers is drawn back under the cap's edge and tied there; a lock of it loose before each ear.
    const round = (z: number, r: number): Ring => ({ at: [0, 1.684, z], side: r, ahead: r, bone: HEAD });
    b.tube([round(-0.085, 0.034), round(-0.098, 0.025), round(-0.112, 0.0155), round(-0.118, 0.0145)], COLORS.herHair, 20, 'z');
    b.tube([round(-0.111, 0.0165), round(-0.113, 0.0185), round(-0.121, 0.0185), round(-0.123, 0.0165)], COLORS.strap, 20, 'z', 1);
    for (const s of [1, -1])
      b.tube(
        [
          { at: [s * 0.0635, 1.71, 0.036], side: 0.0055, ahead: 0.016, bone: HEAD },
          { at: [s * 0.0665, 1.688, 0.032], side: 0.006, ahead: 0.015, bone: HEAD },
          { at: [s * 0.0662, 1.664, 0.03], side: 0.0052, ahead: 0.0115, bone: HEAD },
          { at: [s * 0.0622, 1.64, 0.031], side: 0.0042, ahead: 0.0075, bone: HEAD },
          { at: [s * 0.0572, 1.618, 0.033], side: 0.0018, ahead: 0.0028, bone: HEAD },
        ],
        COLORS.herHair,
        14,
      );
  }
  for (const s of [1, -1]) {
    b.tube(
      [
        { at: [s * 0.0745, 1.643, -0.006], side: 0.004, ahead: 0.006, bone: HEAD },
        { at: [s * 0.078, 1.654, -0.006], side: 0.008, ahead: 0.0125, bone: HEAD },
        { at: [s * 0.0805, 1.676, -0.009], side: 0.009, ahead: 0.0165, bone: HEAD },
        { at: [s * 0.081, 1.69, -0.011], side: 0.008, ahead: 0.0145, bone: HEAD },
        { at: [s * 0.079, 1.698, -0.011], side: 0.004, ahead: 0.007, bone: HEAD },
      ],
      COLORS.skin,
      10,
    );
    // An eye: its white, its iris, the brow over it.
    const look = (x: number, z: number): V3 => [s * x, 1.6845, z];
    const big = her ? 1.16 : 1;
    b.patch(look(0.0305, 0.0845), [0.0135 * big, 0, -0.0048 * s * big], [0, 0.0056 * big, 0.0008], COLORS.white, HEAD, 0.1, 1.7);
    b.patch(look(0.0298, 0.0865), [0.0054 * big, 0, -0.0018 * s * big], [0, 0.0056 * big, 0.0008], COLORS.iris, HEAD, 0.1);
    // (Her lashes; her brows finer and higher.)
    if (her) b.patch([s * 0.0318, 1.6903, 0.0878], [0.0165, 0.0011 * s, -0.0062 * s], [0, 0.0017, 0], COLORS.iris, HEAD, 0, 2.4);
    b.patch([s * 0.031, her ? 1.6995 : 1.6975, 0.0885], [her ? 0.0152 : 0.0165, 0.0012 * s, -0.0062 * s], [0, her ? 0.0019 : 0.0029, 0], her ? COLORS.herBrow : COLORS.hair, HEAD, 0, 3);
  }
  // The nose, the mouth.
  const fine = her ? 0.8 : 1;
  b.tube(
    [
      { at: [0, 1.6385, 0.0915], side: 0.0115 * fine, ahead: 0.0105 * fine, behind: 0.01, bone: HEAD, dark: 0.35 },
      { at: [0, 1.6445, 0.094], side: 0.0145 * fine, ahead: 0.0175 * fine, behind: 0.012, n: 2.4, bone: HEAD },
      { at: [0, 1.656, 0.092], side: 0.0105 * fine, ahead: 0.0155 * fine, behind: 0.012, bone: HEAD },
      { at: [0, 1.674, 0.0885], side: 0.0075 * fine, ahead: 0.0085 * fine, behind: 0.01, bone: HEAD },
      { at: [0, 1.694, 0.088], side: 0.007 * fine, ahead: 0.0045 * fine, behind: 0.01, bone: HEAD },
    ],
    COLORS.skin,
    12,
  );
  const lips = her ? COLORS.herLips : COLORS.lips;
  // (The upper lip, then the lower, each standing out of the face by a hair, as round as it is there.)
  for (const [y, wide, high, dark] of [[1.6135, 0.0215, her ? 0.0034 : 0.0024, 0.3], [her ? 1.6075 : 1.609, 0.0165, her ? 0.0042 : 0.003, -0.1]] as const)
    b.tube([-1, -0.5, 0, 0.5, 1].map((t): Ring => ({ at: [0, y + t * high, 0.0825], side: wide * Math.sqrt(1.04 - t * t), ahead: 0.0085 + 0.0016 * (1 - t * t), behind: 0.004, bone: HEAD, dark })), lips, 20, 'y', 1);
  // The cap: its crown, its band, its brim.
  b.tube(
    [
      { at: [0, 1.7025, -0.004], side: 0.0815, ahead: 0.1005, behind: 0.101, bone: HEAD, dark: 0.1 },
      { at: [0, 1.723, -0.004], side: 0.083, ahead: 0.103, behind: 0.1035, bone: HEAD },
      { at: [0, 1.748, -0.004], side: 0.0825, ahead: 0.1025, behind: 0.102, bone: HEAD },
      { at: [0, 1.772, -0.004], side: 0.0745, ahead: 0.0925, behind: 0.0905, bone: HEAD },
      { at: [0, 1.789, -0.004], side: 0.0545, ahead: 0.066, behind: 0.066, bone: HEAD },
      { at: [0, 1.7985, -0.004], side: 0.024, ahead: 0.029, behind: 0.029, bone: HEAD },
      { at: [0, 1.8, -0.004], side: 0.006, ahead: 0.007, behind: 0.007, bone: HEAD },
    ],
    COLORS.cap,
    40,
  );
  const brim = (top: boolean) => {
    const points: [V3, V3][] = [];
    for (let i = 0; i <= 14; i++) {
      const a = ((i / 14) * 2 - 1) * 1.16;
      const inner: V3 = [Math.sin(a) * 0.082, 1.7085, Math.cos(a) * 0.1005 - 0.004];
      const out = 0.074 * Math.cos((a / 1.16) * (Math.PI / 2)) ** 0.62;
      const drop = 0.016 + 0.018 * Math.sin(a) ** 2;
      points.push([inner, [Math.sin(a) * 0.084, 1.7085 - drop * (out / 0.074), inner[2] + out]]);
    }
    const up: V3 = top ? [0, 0.97, 0.24] : [0, -1, 0];
    const lift = top ? 0.0022 : -0.0022;
    const ids = points.map((pair) => pair.map((p) => b.corner(b.fitted([p[0], p[1] + lift, p[2]]), up, top ? COLORS.cap : COLORS.brim, HEAD, top ? 0 : 0.6)));
    for (let i = 1; i < ids.length; i++) {
      b.triangle(ids[i - 1]![0]!, ids[i - 1]![1]!, ids[i]![1]!);
      b.triangle(ids[i - 1]![0]!, ids[i]![1]!, ids[i]![0]!);
    }
    return points;
  };
  brim(true);
  brim(false);
}

/** Her hair from where it is tied: over it and down, to a point. */
function tail(b: Builder) {
  b.cut(null);
  const at = (y: number, z: number, side: number, deep: number): Ring => ({ at: [0, y, z], side, ahead: deep, bone: TAIL });
  b.tube([at(1.7085, -0.131, 0.004, 0.005), at(1.706, -0.132, 0.0105, 0.0115), at(1.699, -0.134, 0.0165, 0.0165), at(1.684, -0.138, 0.0205, 0.0195), at(1.655, -0.1425, 0.0235, 0.021), at(1.62, -0.144, 0.0245, 0.0205), at(1.585, -0.1415, 0.0225, 0.0185), at(1.552, -0.1365, 0.0175, 0.0145), at(1.524, -0.1305, 0.011, 0.0095), at(1.503, -0.1255, 0.0045, 0.004), at(1.496, -0.124, 0.001, 0.001)], COLORS.herHair, 24);
}

function trunk(b: Builder, her: boolean) {
  b.cut(her ? HER.trunk : null, 0, -0.01);
  // The trousers' seat and waist, the belt.
  b.tube(
    [
      { at: [0, 0.845, 0.004], side: 0.05, ahead: 0.058, behind: 0.066, bone: PELVIS, dark: 0.5 },
      { at: [0, 0.865, 0.002], side: 0.105, ahead: 0.082, behind: 0.094, n: 2.3, bone: PELVIS, dark: 0.35 },
      { at: [0, 0.905, -0.002], side: 0.158, ahead: 0.1, behind: 0.118, n: 2.4, bone: PELVIS, dark: 0.1 },
      { at: [0, 0.955, -0.004], side: 0.176, ahead: 0.107, behind: 0.126, n: 2.4, bone: PELVIS },
      { at: [0, 1.005, -0.003], side: 0.168, ahead: 0.11, behind: 0.115, n: 2.3, bone: PELVIS },
      { at: [0, 1.05, 0], side: 0.156, ahead: 0.111, behind: 0.104, n: 2.3, bone: PELVIS },
    ],
    COLORS.trousers,
    36,
  );
  b.tube(
    [
      { at: [0, 1.022, 0], side: 0.1655, ahead: 0.1165, behind: 0.114, n: 2.3, bone: PELVIS, dark: 0.1 },
      { at: [0, 1.064, 0], side: 0.16, ahead: 0.1165, behind: 0.109, n: 2.3, bone: PELVIS },
    ],
    COLORS.belt,
    36,
  );
  b.box([0, 1.043, 0.116], [0.026, 0.017, 0.006], COLORS.buckle, PELVIS);
  // The shirt: waist, ribs, chest, shoulders, collar.
  const back: Carried = [WAIST, CHEST, 0.5];
  b.tube(
    [
      { at: [0, 1.035, 0], side: 0.15, ahead: 0.107, behind: 0.1, n: 2.3, bone: PELVIS },
      { at: [0, 1.075, 0], side: 0.156, ahead: 0.114, behind: 0.105, n: 2.3, bone: [PELVIS, WAIST, 0.6], dark: 0.15 },
      { at: [0, 1.13, -0.002], side: 0.156, ahead: 0.114, behind: 0.105, n: 2.3, bone: WAIST },
      { at: [0, 1.2, -0.004], side: 0.161, ahead: 0.117, behind: 0.111, n: 2.3, bone: back },
      { at: [0, 1.28, -0.007], side: 0.17, ahead: 0.124, behind: 0.119, n: 2.35, bone: CHEST },
      { at: [0, 1.35, -0.011], side: 0.177, ahead: 0.124, behind: 0.122, n: 2.4, bone: CHEST },
      { at: [0, 1.405, -0.015], side: 0.176, ahead: 0.11, behind: 0.116, n: 2.4, bone: CHEST },
      { at: [0, 1.445, -0.019], side: 0.158, ahead: 0.09, behind: 0.103, n: 2.3, bone: CHEST },
      { at: [0, 1.475, -0.023], side: 0.118, ahead: 0.072, behind: 0.086, n: 2.1, bone: CHEST },
      { at: [0, 1.5, -0.026], side: 0.076, ahead: 0.06, behind: 0.068, bone: CHEST },
    ],
    COLORS.shirt,
    64,
    'y',
    6,
  );
  b.tube(
    [
      { at: [0, 1.478, -0.024], side: 0.075, ahead: 0.072, behind: 0.066, bone: CHEST },
      { at: [0, 1.503, -0.026], side: 0.069, ahead: 0.063, behind: 0.064, bone: CHEST },
      { at: [0, 1.527, -0.029], side: 0.0665, ahead: 0.053, behind: 0.0625, bone: [CHEST, NECK, 0.3] },
      { at: [0, 1.52, -0.027], side: 0.058, ahead: 0.05, behind: 0.054, bone: [CHEST, NECK, 0.3], dark: 0.6 },
    ],
    COLORS.shirt,
    30,
  );
  b.patch([0, 1.492, 0.0415], [0.021, 0, 0], [0, 0.021, -0.012], COLORS.tee, CHEST, 0, 1.6);
  // The vest over it, its pouches, its straps over the shoulders.
  b.tube(
    [
      { at: [0, 1.112, -0.002], side: 0.161, ahead: 0.119, behind: 0.111, n: 2.4, bone: WAIST, dark: 0.2 },
      { at: [0, 1.122, -0.002], side: 0.1665, ahead: 0.1285, behind: 0.117, n: 2.4, bone: WAIST },
      { at: [0, 1.2, -0.004], side: 0.1705, ahead: 0.1315, behind: 0.122, n: 2.4, bone: back },
      { at: [0, 1.28, -0.007], side: 0.1735, ahead: 0.137, behind: 0.131, n: 2.5, bone: CHEST },
      { at: [0, 1.335, -0.011], side: 0.161, ahead: 0.1375, behind: 0.134, n: 2.7, bone: CHEST },
      { at: [0, 1.385, -0.015], side: 0.139, ahead: 0.127, behind: 0.131, n: 3, bone: CHEST },
      { at: [0, 1.425, -0.019], side: 0.128, ahead: 0.107, behind: 0.119, n: 3, bone: CHEST },
      { at: [0, 1.458, -0.022], side: 0.117, ahead: 0.084, behind: 0.101, n: 2.7, bone: CHEST },
      { at: [0, 1.4835, -0.025], side: 0.101, ahead: 0.063, behind: 0.079, n: 2.4, bone: CHEST, dark: 0.1 },
    ],
    COLORS.vest,
    64,
    'y',
    6,
  );
  for (const x of [-0.099, -0.034, 0.034, 0.099]) b.box([x, 1.188, 0.1335 - 0.9 * x * x], [0.0285, 0.052, 0.018], COLORS.pouch, back);
  b.box([0.082, 1.335, 0.122], [0.029, 0.042, 0.014], COLORS.pouch, CHEST);
  b.box([-0.08, 1.35, 0.1225], [0.032, 0.022, 0.009], COLORS.pouch, CHEST);
  b.tube(
    [
      { at: [0.082, 1.375, 0.122], side: 0.006, ahead: 0.006, bone: CHEST },
      { at: [0.082, 1.44, 0.108], side: 0.0035, ahead: 0.0035, bone: CHEST },
    ],
    COLORS.belt,
    8,
  );
  // The pack.
  b.tube(
    [
      { at: [0, 1.135, -0.145], side: 0.105, ahead: 0.035, behind: 0.032, n: 4, bone: back, dark: 0.3 },
      { at: [0, 1.15, -0.15], side: 0.122, ahead: 0.045, behind: 0.048, n: 4.5, bone: back },
      { at: [0, 1.28, -0.158], side: 0.128, ahead: 0.045, behind: 0.058, n: 4.5, bone: CHEST },
      { at: [0, 1.4, -0.158], side: 0.12, ahead: 0.045, behind: 0.05, n: 4, bone: CHEST },
      { at: [0, 1.44, -0.15], side: 0.102, ahead: 0.036, behind: 0.034, n: 3.2, bone: CHEST },
      { at: [0, 1.452, -0.145], side: 0.07, ahead: 0.02, behind: 0.018, n: 3, bone: CHEST },
    ],
    COLORS.pack,
    36,
  );
  b.box([0, 1.225, -0.213], [0.083, 0.06, 0.016], COLORS.pouch, CHEST);
  for (const x of [-0.07, 0.07]) b.box([x, 1.335, -0.2125], [0.0085, 0.095, 0.0035], COLORS.strap, CHEST);
}

function arm(b: Builder, side: 0 | 1, who: Figure) {
  const s = side ? -1 : 1;
  const bones = armBones(side);
  const x = s * BUILDS[who].joints.shoulder[0];
  const z = JOINTS.shoulder[2];
  b.cut(who === 'woman' ? HER.arm : null, x, z);
  const r = (y: number, wide: number, ahead: number, bone: Carried, more: Partial<Ring> = {}, dx = 0): Ring => ({ at: [x + s * dx, y, z], side: wide, ahead, bone, ...more });
  b.tube(
    [
      r(1.467, 0.012, 0.016, [CHEST, bones.arm, 0.5], {}, -0.042),
      r(1.4625, 0.032, 0.037, [CHEST, bones.arm, 0.55], {}, -0.032),
      r(1.447, 0.0465, 0.053, [CHEST, bones.arm, 0.65], {}, -0.02),
      r(1.418, 0.054, 0.061, [CHEST, bones.arm, 0.8], {}, -0.01),
      r(1.37, 0.0545, 0.0615, [CHEST, bones.arm, 0.95], {}, -0.003),
      r(1.3, 0.0515, 0.0575, bones.arm),
      r(1.215, 0.049, 0.0535, bones.arm),
      r(1.16, 0.0495, 0.053, [bones.arm, bones.elbow, 0.5]),
      r(JOINTS.elbow[1], 0.049, 0.0515, bones.elbow),
      r(1.07, 0.0495, 0.0525, [bones.elbow, bones.forearm, 0.5]),
      r(1.02, 0.0485, 0.052, bones.forearm),
      r(0.95, 0.0435, 0.047, bones.forearm),
      r(0.892, 0.0385, 0.0415, bones.forearm),
      r(0.868, 0.0385, 0.0415, bones.forearm),
      r(0.866, 0.028, 0.03, bones.forearm, { dark: 0.5 }),
    ],
    COLORS.shirt,
    24,
  );
  // His hand, half closed: the palm, the fingers curling ahead, the thumb.
  const h = JOINTS.wrist[1];
  b.tube(
    [
      r(h + 0.03, 0.0215, 0.028, bones.forearm),
      r(h - 0.005, 0.0205, 0.029, [bones.forearm, bones.hand, 0.6]),
      { at: [x, h - 0.035, z + 0.004], side: 0.0185, ahead: 0.037, n: 2.6, bone: bones.hand },
      { at: [x, h - 0.08, z + 0.007], side: 0.0175, ahead: 0.041, n: 2.8, bone: bones.hand },
      { at: [x - s * 0.002, h - 0.1, z + 0.009], side: 0.0165, ahead: 0.0385, n: 2.6, bone: [bones.hand, bones.fingers, 0.7] },
      { at: [x - s * 0.005, h - 0.12, z + 0.01], side: 0.0145, ahead: 0.0365, n: 2.5, bone: bones.fingers },
      { at: [x - s * 0.012, h - 0.145, z + 0.012], side: 0.013, ahead: 0.0325, n: 2.4, bone: bones.fingers },
      { at: [x - s * 0.021, h - 0.164, z + 0.013], side: 0.0105, ahead: 0.027, n: 2.2, bone: bones.fingers, dark: 0.12 },
      { at: [x - s * 0.026, h - 0.173, z + 0.013], side: 0.005, ahead: 0.015, bone: bones.fingers, dark: 0.2 },
    ],
    COLORS.skin,
    14,
  );
  b.tube(
    [
      { at: [x - s * 0.004, h - 0.028, z + 0.03], side: 0.01, ahead: 0.011, bone: bones.hand },
      { at: [x - s * 0.01, h - 0.06, z + 0.046], side: 0.0105, ahead: 0.0115, bone: bones.hand },
      { at: [x - s * 0.016, h - 0.088, z + 0.05], side: 0.009, ahead: 0.0095, bone: bones.hand },
      { at: [x - s * 0.02, h - 0.106, z + 0.049], side: 0.005, ahead: 0.0055, bone: bones.hand },
    ],
    COLORS.skin,
    9,
  );
  // His team's patch on the sleeve.
  b.patch([x + s * 0.0545, 1.352, z], [0, 0, -0.0245 * s], [0.0003 * s, 0.0245, 0], COLORS.gold, bones.arm);
  b.patch([x + s * 0.0555, 1.352, z], [0, 0, -0.0195 * s], [0.0003 * s, 0.0195, 0], COLORS.patch, bones.arm);
  // On the left forearm, the iris code's transmitter.
  if (!side) {
    b.box([x + 0.0455, 0.965, z], [0.0115, 0.042, 0.0265], COLORS.device, bones.forearm);
    b.patch([x + 0.0577, 0.979, z], [0, 0, -0.0155], [0, 0.0125, 0], COLORS.screen, bones.forearm, -0.2, 6);
    for (const y of [0.94, 0.995]) b.tube([r(y - 0.0055, 0.0485 + (y - 0.94) * 0.06, 0.052 + (y - 0.94) * 0.06, bones.forearm), r(y + 0.0055, 0.0485 + (y - 0.94) * 0.06, 0.052 + (y - 0.94) * 0.06, bones.forearm)], COLORS.strap, 24);
  }
}

function leg(b: Builder, side: 0 | 1, her: boolean) {
  const s = side ? -1 : 1;
  const bones = legBones(side);
  const x = s * JOINTS.hip[0];
  b.cut(her ? HER.leg : null, x);
  const r = (y: number, wide: number, ahead: number, behind: number, bone: Carried, more: Partial<Ring> = {}, dx = 0, dz = 0): Ring => ({ at: [x + s * dx, y, dz], side: wide, ahead, behind, bone, ...more });
  b.tube(
    [
      r(1.015, 0.035, 0.04, 0.045, [bones.hip, bones.thigh, 0.3], {}, 0.02),
      r(0.995, 0.062, 0.073, 0.082, [bones.hip, bones.thigh, 0.35], {}, 0.014),
      r(0.95, 0.083, 0.096, 0.108, [bones.hip, bones.thigh, 0.5], { n: 2.1 }, 0.006),
      r(0.89, 0.0885, 0.0985, 0.108, [bones.hip, bones.thigh, 0.8], { n: 2.1 }, 0.003),
      r(0.82, 0.0865, 0.0965, 0.1, bones.thigh, { n: 2.1 }),
      r(0.73, 0.081, 0.0905, 0.0905, bones.thigh, { n: 2.1 }),
      r(0.64, 0.0745, 0.083, 0.08, bones.thigh, { n: 2.1 }),
      r(0.575, 0.0695, 0.077, 0.0725, [bones.thigh, bones.knee, 0.5], { n: 2.1 }),
      r(JOINTS.knee[1], 0.067, 0.074, 0.07, bones.knee, { n: 2.1 }),
      r(0.465, 0.067, 0.0705, 0.0725, [bones.knee, bones.shin, 0.5], { n: 2.1 }),
      r(0.39, 0.0665, 0.066, 0.0795, bones.shin, { n: 2.1 }),
      r(0.315, 0.0645, 0.064, 0.0755, bones.shin, { n: 2.1 }),
      r(0.265, 0.0665, 0.0675, 0.0735, bones.shin, { n: 2.1 }),
      r(0.238, 0.0665, 0.068, 0.0725, bones.shin, { n: 2.1, dark: 0.1 }),
      r(0.221, 0.058, 0.06, 0.064, bones.shin, { dark: 0.45 }),
      r(0.214, 0.046, 0.048, 0.052, bones.shin, { dark: 0.6 }),
    ],
    COLORS.trousers,
    26,
  );
  // The cloth bunched behind the knee when it is bent (inside the leg when it is straight).
  b.tube(
    [-0.044, -0.034, -0.015, 0.015, 0.034, 0.044].map((y): Ring => ({ at: [x, JOINTS.knee[1] + y, -0.026], side: Math.sqrt(Math.max(0.00002, 0.044 ** 2 - y * y)) * 1.15, ahead: Math.sqrt(Math.max(0.00002, 0.044 ** 2 - y * y)), bone: bones.knee, dark: 0.25 })),
    COLORS.trousers,
    16,
    'y',
    2,
  );
  // The pocket on the thigh.
  b.tube(
    [
      { at: [x + s * 0.066, 0.632, 0.002], side: 0.014, ahead: 0.05, n: 5, bone: bones.thigh, dark: 0.25 },
      { at: [x + s * 0.07, 0.64, 0.002], side: 0.0215, ahead: 0.061, n: 5, bone: bones.thigh },
      { at: [x + s * 0.075, 0.755, 0], side: 0.0235, ahead: 0.065, n: 5, bone: bones.thigh },
      { at: [x + s * 0.076, 0.757, 0], side: 0.0265, ahead: 0.0675, n: 5, bone: bones.thigh, dark: 0.2 },
      { at: [x + s * 0.0775, 0.79, 0], side: 0.0265, ahead: 0.0675, n: 5, bone: bones.thigh },
      { at: [x + s * 0.0765, 0.798, 0], side: 0.016, ahead: 0.058, n: 5, bone: bones.thigh },
    ],
    COLORS.pocket,
    18,
  );
  // The boot: its shaft, its foot, its sole.
  const heel: Carried = [bones.shin, bones.foot, 0.55];
  b.tube(
    [
      r(0.25, 0.046, 0.047, 0.052, bones.shin, {}, 0, -0.003),
      r(0.2, 0.0505, 0.0515, 0.056, bones.shin, {}, 0, -0.003),
      r(0.15, 0.0475, 0.0505, 0.054, bones.shin, {}, 0, -0.005),
      r(0.11, 0.045, 0.055, 0.054, heel, { n: 2.1 }, 0, -0.007),
      r(0.07, 0.042, 0.062, 0.056, bones.foot, { n: 2.2 }, 0, -0.008),
      r(0.03, 0.04, 0.06, 0.056, bones.foot, { n: 2.3 }, 0, -0.008),
    ],
    COLORS.boots,
    24,
  );
  const toes = bones.toes;
  const f = (at: number, wide: number, up: number, down: number, middle: number, bone: Carried, n = 2.5): Ring => ({ at: [x, middle, at], side: wide, ahead: up - middle, behind: middle - down, n, bone });
  b.tube(
    [
      f(-0.066, 0.02, 0.066, 0.02, 0.044, bones.foot),
      f(-0.056, 0.034, 0.088, 0.01, 0.046, bones.foot),
      f(-0.02, 0.0395, 0.108, 0.008, 0.05, bones.foot),
      f(0.03, 0.041, 0.112, 0.008, 0.05, bones.foot),
      f(0.075, 0.044, 0.094, 0.008, 0.044, bones.foot),
      f(0.115, 0.0485, 0.076, 0.008, 0.038, bones.foot),
      f(0.15, 0.0515, 0.067, 0.008, 0.034, [bones.foot, toes, 0.5]),
      f(0.185, 0.049, 0.061, 0.009, 0.032, toes),
      f(0.208, 0.0395, 0.054, 0.012, 0.031, toes),
      f(0.222, 0.0225, 0.042, 0.018, 0.029, toes),
    ],
    COLORS.boots,
    24,
    'z',
  );
  b.tube(
    [
      f(-0.072, 0.022, 0.024, 0.004, 0.013, bones.foot, 4),
      f(-0.06, 0.0375, 0.026, 0, 0.013, bones.foot, 5),
      f(-0.01, 0.041, 0.026, 0, 0.013, bones.foot, 5),
      f(0.05, 0.0395, 0.024, 0.002, 0.013, bones.foot, 5),
      f(0.11, 0.0505, 0.022, 0, 0.011, bones.foot, 5),
      f(0.15, 0.0545, 0.022, 0, 0.011, [bones.foot, toes, 0.5], 5),
      f(0.19, 0.0515, 0.022, 0, 0.011, toes, 5),
      f(0.215, 0.039, 0.023, 0.002, 0.013, toes, 4),
      f(0.23, 0.0195, 0.024, 0.007, 0.0155, toes, 3),
    ],
    COLORS.sole,
    24,
    'z',
    3,
  );
}

const made: Partial<Record<Figure, Mesh>> = {};
/** The man's mesh, or the woman's (each made once). */
export function figure(who: Figure = 'man'): Mesh {
  const had = made[who];
  if (had) return had;
  const her = who === 'woman';
  const b = new Builder();
  trunk(b, her);
  head(b, her);
  if (her) tail(b);
  for (const side of [0, 1] as const) {
    arm(b, side, who);
    leg(b, side, her);
  }
  return (made[who] = b.done());
}
