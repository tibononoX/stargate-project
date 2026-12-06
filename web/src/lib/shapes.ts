// The shapes the landscape draws (trees, rocks, grass, crystals, dunes, clouds) as SVG path data, in px.
// Shared by the biome scene (scene.ts) and the ground the gate stands on (mount.ts). The plants that the wind sways are
// marked with their foot and their height (lib/sway.ts `rooted`).
import { rooted, rootedAll } from './sway.ts';

export const f = (n: number) => Math.round(n * 10) / 10;
// Shapes are drawn clockwise: many are merged into one path, and with the nonzero fill rule two shapes
// turning opposite ways cancel where they overlap, leaving holes.
export const circle = (x: number, y: number, r: number) => `M${f(x - r)},${f(y)}a${f(r)},${f(r)} 0 1,1 ${f(2 * r)},0a${f(r)},${f(r)} 0 1,1 ${f(-2 * r)},0Z`;
export const ellipse = (x: number, y: number, rx: number, ry: number) => `M${f(x - rx)},${f(y)}a${f(rx)},${f(ry)} 0 1,1 ${f(2 * rx)},0a${f(rx)},${f(ry)} 0 1,1 ${f(-2 * rx)},0Z`;
export const poly = (points: [number, number][]) => `M${points.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}Z`;

/**
 * The way back along the foot of something standing on the ground, from its right foot (`x1`, `y1`) to its left
 * (`x0`, `y0`): the near half of where it meets the ground, seen from a little above, so curving down; never a ruled
 * line (the owner's rule, 2026-12-05). `sag`: how far down its middle comes, px. Ends a path at the left foot.
 */
export const footBack = (x0: number, y0: number, x1: number, y1: number, sag: number) => `Q${f((x0 + x1) / 2)},${f((y0 + y1) / 2 + 2 * sag)} ${f(x0)},${f(y0)}`;

/** A polygon standing on the ground: its first and last points its feet, joined by its foot's curve (`footBack`). */
export function grounded(points: [number, number][], share = 0.1): string {
  const [x0, y0] = points[0]!;
  const [x1, y1] = points[points.length - 1]!;
  return `M${points.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}${footBack(x0, y0, x1, y1, Math.abs(x1 - x0) * share)}Z`;
}

export type ShrubKind = 'round' | 'cushion' | 'sprawl' | 'twiggy';

/**
 * A shrub on the ground, `size` about its height, never twice the same: `round` a leafy bush of three to
 * six lobes of different sizes; `cushion` a low dome with a bumpy top (saltbush, heather, cushion plants);
 * `sprawl` low and wide, lobes trailing to one side (scrub); `twiggy` a dry desert shrub, thin stems
 * fanning out from its foot, sparse leaves at their tips (creosote, sagebrush).
 */
export function shrub(x: number, y: number, size: number, random: () => number, kind: ShrubKind = 'round'): string {
  const s = size * (0.7 + random() * 0.6);
  if (kind === 'cushion') {
    const w = s * (1.4 + random() * 1.2);
    const h = s * (0.45 + random() * 0.35);
    const bumps = 4 + Math.floor(random() * 5);
    let d = `M${f(x - w / 2)},${f(y + 1)}`;
    for (let i = 0; i < bumps; i++) {
      const t0 = i / bumps;
      const t1 = (i + 1) / bumps;
      const top = (t: number) => y - h * Math.pow(Math.sin(Math.PI * t), 0.7);
      const mx = x - w / 2 + w * (t0 + t1) / 2;
      d += `Q${f(mx)},${f(top((t0 + t1) / 2) - h * (0.15 + random() * 0.25))} ${f(x - w / 2 + w * t1)},${f(top(t1))}`;
    }
    return rooted('shrub', x, y, h, `${d}Z`);
  }
  if (kind === 'twiggy') {
    const stems = 5 + Math.floor(random() * 6);
    let d = '';
    for (let i = 0; i < stems; i++) {
      const a = (i / (stems - 1) - 0.5) * (1.5 + random() * 0.6) + (random() - 0.5) * 0.25;
      const len = s * (0.6 + random() * 0.6) * (1 - Math.abs(a) * 0.3);
      const ex = x + Math.sin(a) * len;
      const ey = y - Math.cos(a) * len;
      const t = Math.max(0.4, s * 0.035);
      d += poly([[x - t, y + 1], [ex - t * 0.3, ey], [ex + t * 0.3, ey], [x + t, y + 1]]);
      // A few small leaves or buds near the tip.
      if (random() < 0.7) d += ellipse(ex, ey, s * (0.06 + random() * 0.08), s * (0.04 + random() * 0.05));
    }
    return rooted('shrub', x, y, s, d);
  }
  // Round and sprawling: overlapping lobes resting on the ground, the biggest and highest near the middle
  // (or towards one side, sprawling).
  const sprawl = kind === 'sprawl';
  const lobes = (sprawl ? 4 : 3) + Math.floor(random() * 4);
  const R = s * (sprawl ? 0.3 : 0.42);
  const lean = sprawl ? (random() < 0.5 ? -1 : 1) * 0.35 : (random() - 0.5) * 0.3;
  let d = '';
  for (let i = 0; i < lobes; i++) {
    const t = (i / (lobes - 1)) * 2 - 1;
    const off = Math.min(1, Math.abs(t - lean));
    const r = R * (1 - 0.45 * off) * (0.8 + random() * 0.4);
    const lx = x + t * R * (lobes - 1) * (sprawl ? 0.5 : 0.36) + (random() - 0.5) * R * 0.2;
    const ly = y - r * (sprawl ? 0.5 : 0.62) - (1 - off) * R * (sprawl ? 0.25 : 0.55) * (0.7 + random() * 0.6);
    d += random() < 0.5 ? circle(lx, ly, r) : ellipse(lx, ly, r * (1 + random() * 0.3), r * (0.82 + random() * 0.18));
  }
  return rooted('shrub', x, y, s, d);
}

/** A conifer silhouette; `narrow` below 1 for the slender spires of boreal spruce. */
export function conifer(x: number, y: number, h: number, narrow = 1): string {
  const w = h * 0.42 * narrow;
  const d = poly([
    [x, y - h], [x + w * 0.42, y - h * 0.52], [x + w * 0.24, y - h * 0.54], [x + w * 0.62, y - h * 0.18],
    [x + w * 0.07, y - h * 0.18], [x + w * 0.07, y + 2], [x - w * 0.07, y + 2], [x - w * 0.07, y - h * 0.18],
    [x - w * 0.62, y - h * 0.18], [x - w * 0.24, y - h * 0.54], [x - w * 0.42, y - h * 0.52],
  ]);
  return rooted('conifer', x, y, h, d);
}

export function broadleaf(x: number, y: number, h: number, random: () => number): string {
  const r = h * 0.3;
  const trunk = poly([[x - h * 0.04, y + 2], [x - h * 0.03, y - h * 0.55], [x + h * 0.03, y - h * 0.55], [x + h * 0.04, y + 2]]);
  const crown = [
    circle(x, y - h + r, r),
    circle(x - r * (0.6 + random() * 0.3), y - h + r * 1.6, r * (0.7 + random() * 0.2)),
    circle(x + r * (0.6 + random() * 0.3), y - h + r * 1.5, r * (0.7 + random() * 0.2)),
  ];
  return rooted('tree', x, y, h, trunk + crown.join(''));
}

export function palm(x: number, y: number, h: number, lean: number): string {
  const tx = x + lean * h * 0.35;
  const ty = y - h;
  const trunk = `M${f(x - 3)},${f(y + 2)}Q${f(x + lean * h * 0.05)},${f(y - h * 0.5)} ${f(tx - 1.5)},${f(ty)}L${f(tx + 1.5)},${f(ty)}Q${f(x + lean * h * 0.1 + 3)},${f(y - h * 0.5)} ${f(x + 3)},${f(y + 2)}Z`;
  const fronds = [-2.6, -1.9, -1.1, -0.4, 0.4, 1.1, 1.9, 2.6].map((a) => {
    const len = h * (0.42 + 0.08 * Math.cos(a * 2));
    const ex = tx + Math.sin(a) * len;
    const ey = ty - Math.cos(a) * len * 0.45 + len * 0.18;
    const cx = tx + Math.sin(a) * len * 0.5;
    const cy = ty - len * 0.32;
    return `M${f(tx)},${f(ty)}Q${f(cx)},${f(cy - 4)} ${f(ex)},${f(ey)}Q${f(cx)},${f(cy + 3)} ${f(tx)},${f(ty)}Z`;
  });
  return rooted('palm', x, y, h, trunk + fronds.join(''));
}

/**
 * A rock or boulder. On a slope (`ground`, the ridge's height at any x), its base follows the ground under
 * its whole width and sinks a little into it, so no side hangs in the air.
 */
export function rock(x: number, y: number, w: number, h: number, random: () => number, ground?: (x: number) => number): string {
  // No two alike: 4 to 8 corners, the peak off-centre, a rough outline; some are flat slabs, some pointed.
  const kind = random();
  const slab = kind < 0.25;
  const sharp = kind > 0.88;
  const width = w * (0.75 + random() * 0.55);
  const height = h * (slab ? 0.55 : sharp ? 1.35 : 0.8 + random() * 0.4);
  const skew = 0.3 + random() * 0.4;
  const n = 4 + Math.floor(random() * 5);
  const left = x - width / 2;
  const base = (px: number) => (ground ? ground(px) + Math.max(3, height * 0.25) : y + 2);
  const pts: [number, number][] = [[left, base(left)]];
  for (let i = 0; i <= n; i++) {
    const t = i / n;
    const px = left + width * t + (i > 0 && i < n ? (random() - 0.5) * (width / n) * 0.5 : 0);
    let bump = t < skew ? Math.sin((Math.PI / 2) * (t / skew)) : Math.cos((Math.PI / 2) * ((t - skew) / (1 - skew)));
    if (slab) bump = Math.min(1, bump * 1.8);
    if (sharp) bump = Math.pow(bump, 1.35);
    const floor = ground ? Math.min(y, ground(px)) : y;
    pts.push([px, floor - height * bump * (0.7 + random() * 0.45)]);
  }
  pts.push([left + width, base(left + width)]);
  if (ground) for (let i = n - 1; i > 0; i--) pts.push([left + (width * i) / n, base(left + (width * i) / n)]);
  return ground ? poly(pts) : grounded(pts, 0.08);
}

/** Two or three rocks together, or one on its own. */
export function rocks(x: number, y: number, w: number, h: number, random: () => number): string {
  const count = random() < 0.55 ? 1 : random() < 0.6 ? 2 : 3;
  let d = rock(x, y, w, h, random);
  for (let i = 1; i < count; i++) {
    const side = random() < 0.5 ? -1 : 1;
    const k = 0.35 + random() * 0.4;
    d += rock(x + side * w * (0.45 + random() * 0.35), y + h * (random() * 0.3), w * k, h * k, random);
  }
  return d;
}

/** A small stone: an irregular, turned blob. */
export function pebble(x: number, y: number, rx: number, ry: number, random: () => number): string {
  const turn = (random() - 0.5) * 0.9;
  const pts: [number, number][] = [];
  const n = 6 + Math.floor(random() * 3);
  for (let i = 0; i < n; i++) {
    const a = (i / n) * Math.PI * 2;
    const r = 0.8 + random() * 0.35;
    const px = Math.cos(a) * rx * r;
    const py = Math.sin(a) * ry * r;
    pts.push([x + px * Math.cos(turn) - py * Math.sin(turn), y + px * Math.sin(turn) + py * Math.cos(turn)]);
  }
  return poly(pts);
}

/** One to five pebbles of different sizes, scattered. */
export function pebbles(x: number, y: number, size: number, random: () => number): string {
  const count = 1 + Math.floor(random() * 5);
  let d = '';
  for (let i = 0; i < count; i++) {
    const r = size * (0.5 + random() * 1.1);
    d += pebble(x + (random() - 0.5) * size * 9, y + (random() - 0.5) * size * 2, r * (1.4 + random() * 0.8), r * (0.6 + random() * 0.4), random);
  }
  return d;
}

/** A low mound (a dune, a snowdrift) lying on the ground under its whole width. */
export function mound(x: number, w: number, h: number, ground: (x: number) => number): string {
  const steps = 8;
  const top: string[] = [];
  const bottom: string[] = [];
  for (let i = 0; i <= steps; i++) {
    const t = i / steps;
    const px = x - w / 2 + w * t;
    const g = ground(px);
    top.push(`${f(px)},${f(g + 2 - h * Math.pow(Math.sin(t * Math.PI), 1.4))}`);
    bottom.unshift(`${f(px)},${f(g + 6)}`);
  }
  return `M${top.join('L')}L${bottom.join('L')}Z`;
}

export function crystal(x: number, y: number, h: number, tilt: number): string {
  const w = h * 0.16;
  const tip: [number, number] = [x + tilt * h, y - h];
  const foot = y + 2 + w * 0.6; // sunk a little, so a slope never shows under it
  return grounded([[x - w, foot], [x - w, y - h * 0.2], [tip[0] - w * 0.35, tip[1] + h * 0.12], tip, [tip[0] + w * 0.35, tip[1] + h * 0.12], [x + w, y - h * 0.2], [x + w, foot]], 0.12);
}

export function spire(x: number, y: number, h: number, random: () => number): string {
  const w = h * (0.12 + random() * 0.1);
  const foot = y + 2 + w * 0.6; // sunk a little, so a slope never shows under it
  return grounded([[x - w, foot], [x - w * 0.4, y - h * 0.6], [x + (random() - 0.5) * w, y - h], [x + w * 0.5, y - h * 0.55], [x + w, foot]], 0.12);
}

export function deadTree(x: number, y: number, h: number, random: () => number): string {
  let d = `M${f(x)},${f(y + 2)}L${f(x + (random() - 0.5) * 4)},${f(y - h)}`;
  for (let i = 0; i < 3; i++) {
    const by = y - h * (0.35 + i * 0.2);
    const side = i % 2 ? 1 : -1;
    d += `M${f(x)},${f(by)}l${f(side * h * (0.2 + random() * 0.15))},${f(-h * (0.15 + random() * 0.15))}`;
  }
  return rooted('bare', x, y, h, d);
}

export function tuft(x: number, y: number, h: number, random: () => number, lean = 0): string {
  // 2 to 7 curved blades of uneven height; some tufts lean with the wind (`lean`: a wind of its own, -1 to 1).
  let d = '';
  const blades = 2 + Math.floor(random() * 6);
  const wind = (random() - 0.5) * h * 0.6 + lean * h * 0.5;
  const height = h * (0.6 + random() * 0.6);
  for (let i = 0; i < blades; i++) {
    const spread = i - (blades - 1) / 2;
    const bh = height * (0.55 + random() * 0.55);
    const lean = spread * h * (0.15 + random() * 0.2) + wind + (random() - 0.5) * h * 0.25;
    const bx = x + spread * (1.6 + random() * 1.4);
    const w = 1 + random() * 0.9;
    d += `M${f(bx - w)},${f(y + 1)}Q${f(bx + lean * 0.3)},${f(y - bh * 0.55)} ${f(bx + lean)},${f(y - bh)}Q${f(bx + lean * 0.3 + w)},${f(y - bh * 0.5)} ${f(bx + w)},${f(y + 1)}Z`;
  }
  return rooted('grass', x, y + 1, height, d);
}

export function reeds(x: number, y: number, h: number, random: () => number): string {
  let d = '';
  for (let i = 0; i < 4; i++) {
    const bx = x + (i - 1.5) * 3;
    const top = y - h * (0.6 + random() * 0.4);
    d += `M${f(bx)},${f(y + 1)}Q${f(bx + 2)},${f((y + top) / 2)} ${f(bx + (random() - 0.5) * 8)},${f(top)}`;
    if (random() < 0.5) d += ellipse(bx + 1, top + 6, 1.8, 5);
  }
  return rooted('reed', x, y, h, d);
}

export function fern(x: number, y: number, h: number): string {
  const fronds = [-1.2, -0.6, 0, 0.6, 1.2]
    .map((a) => {
      const ex = x + Math.sin(a) * h;
      const ey = y - Math.cos(a) * h * 0.8;
      return `M${f(x)},${f(y + 1)}Q${f(x + Math.sin(a) * h * 0.3 - 4)},${f(y - h * 0.6)} ${f(ex)},${f(ey)}Q${f(x + Math.sin(a) * h * 0.3 + 4)},${f(y - h * 0.5)} ${f(x)},${f(y + 1)}Z`;
    })
    .join('');
  return rooted('fern', x, y + 1, 0.8 * h, fronds);
}

export function cloudPath(random: () => number): string {
  const puffs = 4 + Math.floor(random() * 4);
  let d = ellipse(0, 0, 90 + random() * 50, 16);
  for (let i = 0; i < puffs; i++) {
    const x = (i / (puffs - 1) - 0.5) * 150;
    const r = 18 + random() * 26 * (1 - Math.abs(x) / 160);
    d += circle(x, -r * 0.55, r);
  }
  return d;
}

// ------------------------------------------------------------------------------------------ species
// Plants that tell biomes apart at a glance, as silhouettes for the middle distance.

/** A savanna acacia: a thin forked trunk under a flat, wide umbrella crown. */
export function acacia(x: number, y: number, h: number, random: () => number): string {
  const w = h * (0.55 + random() * 0.25);
  const top = y - h;
  const under = top + h * 0.14;
  let d = poly([[x - h * 0.025, y + 2], [x - h * 0.012, y - h * 0.45], [x + h * 0.012, y - h * 0.45], [x + h * 0.025, y + 2]]);
  for (const side of [-1, 1]) d += poly([[x - h * 0.01, y - h * 0.42], [x + side * w * 0.35, under + 1], [x + side * w * 0.3, under + h * 0.03], [x + h * 0.01, y - h * 0.38]]);
  const pts: [number, number][] = [[x - w / 2, under]];
  for (let i = 1; i < 10; i++) {
    const t = i / 10;
    pts.push([x - w / 2 + w * t, top + h * 0.04 * (1 - Math.sin(t * Math.PI)) + (random() - 0.5) * h * 0.03]);
  }
  pts.push([x + w / 2, under], [x + w * 0.3, under + h * 0.04], [x - w * 0.3, under + h * 0.04]);
  return rooted('tree', x, y, h, d + poly(pts));
}

/** A baobab: a huge bottle trunk and a small flat crown of stubby branches. */
export function baobab(x: number, y: number, h: number, random: () => number): string {
  const b = h * 0.17;
  const top = y - h * 0.72;
  let d = `M${f(x - b)},${f(y + 2)}Q${f(x - b * 1.25)},${f(y - h * 0.4)} ${f(x - b * 0.55)},${f(top)}L${f(x + b * 0.55)},${f(top)}Q${f(x + b * 1.25)},${f(y - h * 0.4)} ${f(x + b)},${f(y + 2)}Z`;
  for (let i = 0; i < 6; i++) {
    const a = -Math.PI / 2 + (i / 5 - 0.5) * 2.2;
    const ex = x + Math.cos(a) * h * 0.32;
    const ey = top + Math.sin(a) * h * 0.28;
    d += poly([[x - b * 0.15, top + 2], [ex, ey], [ex + h * 0.02, ey + h * 0.02], [x + b * 0.15, top + 2]]);
    d += ellipse(ex, ey, h * (0.06 + random() * 0.04), h * 0.035);
  }
  return d;
}

/** An Italian cypress: a dark, narrow flame. */
export function cypress(x: number, y: number, h: number, random: () => number): string {
  const w = h * (0.09 + random() * 0.04);
  return rooted('conifer', x, y, h, poly([[x, y - h], [x + w * 0.55, y - h * 0.75], [x + w, y - h * 0.4], [x + w * 0.8, y - h * 0.08], [x + w * 0.2, y + 2], [x - w * 0.2, y + 2], [x - w * 0.85, y - h * 0.1], [x - w, y - h * 0.42], [x - w * 0.5, y - h * 0.78]]));
}

/** A stone pine: a tall bare trunk and a wide, domed crown. */
export function umbrellaPine(x: number, y: number, h: number, random: () => number): string {
  const w = h * (0.5 + random() * 0.15);
  const crown = y - h + h * 0.12;
  return rooted('tree', x, y, h, poly([[x - h * 0.02, y + 2], [x - h * 0.01, crown], [x + h * 0.01, crown], [x + h * 0.02, y + 2]]) + ellipse(x, crown, w / 2, h * 0.12) + ellipse(x - w * 0.18, crown - h * 0.05, w * 0.28, h * 0.08));
}

/** An olive tree: a short, twisted trunk and a wide, ragged, silvery crown. */
export function olive(x: number, y: number, h: number, random: () => number): string {
  const lean = (random() - 0.5) * h * 0.2;
  let d = poly([[x - h * 0.07, y + 2], [x + lean - h * 0.03, y - h * 0.45], [x + lean + h * 0.04, y - h * 0.45], [x + h * 0.06, y + 2]]);
  for (let i = 0; i < 6; i++) d += circle(x + lean + (random() - 0.5) * h * 0.7, y - h * (0.62 + random() * 0.25), h * (0.14 + random() * 0.1));
  return rooted('tree', x, y, h, d);
}

/** A saguaro-like column cactus with up to three arms. */
export function cactus(x: number, y: number, h: number, random: () => number): string {
  const w = h * 0.09;
  const column = (cx: number, from: number, to: number, ww: number) => `M${f(cx - ww)},${f(from)}L${f(cx - ww)},${f(to + ww)}Q${f(cx - ww)},${f(to)} ${f(cx)},${f(to)}Q${f(cx + ww)},${f(to)} ${f(cx + ww)},${f(to + ww)}L${f(cx + ww)},${f(from)}Z`;
  let d = column(x, y + 2, y - h, w);
  const arms = Math.floor(random() * 4);
  for (let i = 0; i < arms; i++) {
    const side = i % 2 ? 1 : -1;
    const at = y - h * (0.3 + random() * 0.3);
    const out = x + side * w * (2.2 + random());
    d += poly([[x, at + w * 0.6], [out, at + w * 0.6], [out, at - w * 0.6], [x, at - w * 0.6]]);
    d += column(out, at + w * 0.6, at - h * (0.2 + random() * 0.2), w * 0.75);
  }
  return d;
}

/** A termite mound: a tall, lumpy earth spire. */
export function termiteMound(x: number, y: number, h: number, random: () => number): string {
  const w = h * (0.35 + random() * 0.2);
  const pts: [number, number][] = [[x - w / 2, y + 2]];
  for (let i = 1; i < 8; i++) {
    const t = i / 8;
    const side = t < 0.5 ? -1 : 1;
    const u = Math.abs(t - 0.5) * 2;
    pts.push([x + side * u * (w / 2) * (0.9 + random() * 0.2), y - h * (1 - Math.pow(u, 1.6)) * (0.9 + random() * 0.1)]);
  }
  pts.push([x + w / 2, y + 2]);
  return grounded(pts, 0.12);
}

/** A banana or elephant-ear plant: big leaves on stalks. */
export function bigLeaves(x: number, y: number, h: number, random: () => number): string {
  let d = '';
  const n = 3 + Math.floor(random() * 3);
  for (let i = 0; i < n; i++) {
    const a = -Math.PI / 2 + (i / (n - 1) - 0.5) * 2.2 + (random() - 0.5) * 0.3;
    const len = h * (0.6 + random() * 0.4);
    const ex = x + Math.cos(a) * len * 0.5;
    const ey = y + Math.sin(a) * len * 0.75;
    d += `M${f(x)},${f(y + 1)}L${f(ex)},${f(ey)}` + leaf(ex, ey, len * 0.6, a + (random() - 0.5) * 0.4, 0.42);
  }
  return rooted('leaves', x, y + 1, h, d);
}

/** A cattail: a thin stem and its brown head. */
export function cattail(x: number, y: number, h: number, random: () => number): string {
  const lean = (random() - 0.5) * h * 0.15;
  const w = Math.max(0.7, h * 0.012);
  return rooted('reed', x, y + 1, h, poly([[x - w, y + 1], [x + lean - w * 0.6, y - h], [x + lean + w * 0.6, y - h], [x + w, y + 1]]) + ellipse(x + lean * 0.85, y - h * 0.78, w * 3, h * 0.1));
}

/** A water-lily pad with its notch. */
export function lilyPad(x: number, y: number, r: number, random: () => number): string {
  const a = random() * Math.PI * 2;
  const pts: [number, number][] = [[x, y]];
  for (let i = 0; i <= 10; i++) {
    const t = a + 0.35 + (i / 10) * (Math.PI * 2 - 0.7);
    pts.push([x + Math.cos(t) * r, y + Math.sin(t) * r * 0.35]);
  }
  return poly(pts);
}

/** Spanish moss hanging from a branch: thin wavering strands. */
export function hangingMoss(x: number, y: number, w: number, h: number, random: () => number): string {
  let d = '';
  for (let i = 0; i < 5; i++) {
    const sx = x + (i / 4 - 0.5) * w;
    const len = h * (0.5 + random() * 0.5);
    d += poly([[sx - 1.2, y], [sx + 1.2, y], [sx + (random() - 0.5) * 4 + 0.4, y + len], [sx + (random() - 0.5) * 4 - 0.4, y + len * 0.95]]);
  }
  return d;
}

/** A fallen log lying on the ground, its cut end showing. */
/**
 * A patch on the ground seen low (moss, silt, a pool), about 2 rx by 2 ry: an uneven outline of its own, drawn out at its
 * ends, never an ellipse (the owner's request). Its shape comes from its place: nothing taken from a random stream.
 */
export function blot(x: number, y: number, rx: number, ry: number): string {
  const own = (k: number) => {
    const v = Math.sin(x * 7.13 + y * 41.37 + k * 19.19) * 24634.6345;
    return v - Math.floor(v);
  };
  const n = 11;
  const points = Array.from({ length: n }, (_, i): [number, number] => {
    const a = ((i + 0.5 * (own(i) - 0.5)) / n) * Math.PI * 2;
    const r = 0.62 + 0.55 * own(i + 20) + 0.16 * Math.sin(2 * a + 6.3 * own(50));
    return [x + Math.cos(a) * rx * r * (1 + 0.25 * Math.abs(Math.cos(a))), y + Math.sin(a) * ry * r];
  });
  const mid = (a: [number, number], b: [number, number]) => `${f((a[0] + b[0]) / 2)},${f((a[1] + b[1]) / 2)}`;
  let d = `M${mid(points[n - 1]!, points[0]!)}`;
  points.forEach((p, i) => (d += `Q${f(p[0])},${f(p[1])} ${mid(p, points[(i + 1) % n]!)}`));
  return `${d}Z`;
}

/**
 * A fallen trunk lying on y: thicker at its sawn end (its pale face a shape of its own), broken at the other, a stub or
 * two of its branches, furrows along it; its shape its own (by its place: nothing taken from a random stream). Sunk a
 * little in the ground, no ruled edges.
 */
export function log(x: number, y: number, w: number, r: number, tilt: number): { body: string; furrows: string; face: string } {
  const own = (k: number) => {
    const v = Math.sin(x * 12.9898 + y * 78.233 + k * 37.719) * 43758.5453;
    return v - Math.floor(v);
  };
  const way = own(1) < 0.5 ? -1 : 1;
  const thick = (t: number) => r * (0.62 + 0.38 * t);
  // Along it, from its broken end (0) to its sawn one (1).
  const at = (t: number, side: number, k: number): [number, number] => [x + way * w * (t - 0.5), y - thick(t) * (1 - side) - way * tilt * (2 * t - 1) + (own(k) - 0.5) * r * 0.22];
  const steps = 6;
  const top = Array.from({ length: steps + 1 }, (_, i) => at(i / steps, 1 - 2, i + 2));
  const under = Array.from({ length: steps + 1 }, (_, i) => at(i / steps, 1.1, i + 12));
  const [tx, ty] = top[0]!;
  const [ux, uy] = under[0]!;
  const broken: [number, number][] = [[ux - way * r * (0.5 + own(21)), uy - r * 0.35], [tx + way * r * 0.4, (ty + uy) / 2], [tx - way * r * (0.4 + 1.2 * own(22)), ty + r * 0.5]];
  let body = poly([...top, ...under.reverse(), ...broken]);
  for (const k of [23, 24]) {
    if (own(k) < 0.45) continue;
    const t = 0.15 + 0.6 * own(k + 4);
    const [sx, sy] = at(t, -1, 40);
    const len = r * (1.2 + 1.6 * own(k + 6));
    body += poly([[sx - r * 0.35, sy + r * 0.4], [sx - way * len * 0.5, sy - len * 0.8], [sx - way * len * 0.5 + r * 0.22, sy - len * 0.72], [sx + r * 0.4, sy + r * 0.4]]);
  }
  let furrows = '';
  for (const [k, side] of [[30, -0.45], [31, 0.1], [32, 0.55]] as const) {
    const from = 0.08 + 0.3 * own(k);
    const [ax, ay] = at(from, side, 50 + k);
    const [bx, by] = at(from + 0.3 + 0.3 * own(k + 5), side, 60 + k);
    furrows += `M${f(ax)},${f(ay)}L${f(bx)},${f(by)}`;
  }
  const end = at(1, 0, 70);
  return { body, furrows, face: ellipse(end[0], end[1], r * 0.42, r * 0.98) };
}

// ------------------------------------------------------------------------------------------ stones by rock
// The bedrock decides how loose stones look: granite rounded, basalt angular prisms, sandstone flat layered
// slabs, limestone rough and pitted, slate thin tilted shards, quartz glassy points.

export type RockKind = 'granite' | 'basalt' | 'sandstone' | 'limestone' | 'slate' | 'quartz';

/** A loose stone `w` wide and about `h` high, standing on y, in the shape its rock breaks into. */
export function stone(rockKind: RockKind, x: number, y: number, w: number, h: number, random: () => number): string {
  switch (rockKind) {
    case 'granite': {
      // Rounded by weathering, never a perfect dome: two shoulders, one higher, a flatter side.
      const ww = w * (0.8 + random() * 0.4);
      const hh = h * (0.7 + random() * 0.4);
      const peak = (random() - 0.5) * ww * 0.3;
      const other = 0.65 + random() * 0.25;
      const l = x - ww / 2;
      const r = x + ww / 2;
      return `M${f(l)},${f(y + 2)}C${f(l - ww * 0.02)},${f(y - hh * 0.6)} ${f(x + peak - ww * 0.3)},${f(y - hh * 1.02)} ${f(x + peak)},${f(y - hh)}C${f(x + peak + ww * 0.18)},${f(y - hh * 0.98)} ${f(r - ww * 0.12)},${f(y - hh * other * 1.05)} ${f(r - ww * 0.04)},${f(y - hh * other * 0.6)}C${f(r)},${f(y - hh * 0.25)} ${f(r + ww * 0.02)},${f(y)} ${f(r)},${f(y + 2)}${footBack(l, y + 2, r, y + 2, ww * 0.09)}Z`;
    }
    case 'basalt': {
      // Split along its joints: flat faces meeting at angles, a top of two or three facets.
      const ww = w * (0.8 + random() * 0.4);
      const hh = h * (0.6 + random() * 0.4);
      const facets = 2 + Math.floor(random() * 2);
      const pts: [number, number][] = [[x - ww / 2, y + 2], [x - ww / 2 + ww * 0.05 * random(), y - hh * (0.45 + random() * 0.25)]];
      for (let i = 0; i < facets; i++) pts.push([x - ww / 2 + (ww * (i + 0.5 + (random() - 0.5) * 0.4)) / facets, y - hh * (0.8 + random() * 0.25)]);
      pts.push([x + ww / 2 - ww * 0.05 * random(), y - hh * (0.35 + random() * 0.3)], [x + ww / 2, y + 2]);
      return grounded(pts, 0.08);
    }
    case 'sandstone': {
      // A flat slab in two or three layers, each a little narrower.
      const ww = w * (1 + random() * 0.4);
      const hh = h * (0.45 + random() * 0.25);
      let d = '';
      const layers = 2 + Math.floor(random() * 2);
      for (let i = 0; i < layers; i++) {
        const lw = ww * (1 - i * 0.22) * (0.9 + random() * 0.1);
        const cx = x + (random() - 0.5) * ww * 0.15;
        const b = y + 2 - (i * hh) / layers;
        const slab: [number, number][] = [[cx - lw / 2, b], [cx - lw / 2 + hh * 0.1, b - hh / layers - 0.5], [cx + lw / 2 - hh * 0.08, b - hh / layers - 0.5], [cx + lw / 2, b]];
        d += i === 0 ? grounded(slab, 0.06) : poly(slab);
      }
      return d;
    }
    case 'slate': {
      // A thin flat plate, lying tilted on the ground, its broken edge sharp.
      const ww = w * (0.9 + random() * 0.5);
      const hh = h * (0.35 + random() * 0.3);
      const up = random() < 0.5 ? -1 : 1; // which end is raised
      return grounded([[x - ww / 2, y + 2], [x - ww / 2 + ww * 0.1, y - hh * (up < 0 ? 1 : 0.35)], [x + ww * 0.1, y - hh * 0.75], [x + ww / 2 - ww * 0.05, y - hh * (up > 0 ? 1 : 0.3)], [x + ww / 2, y + 2]], 0.07);
    }
    case 'quartz':
      return crystal(x, y, h * 1.4, (random() - 0.5) * 0.5) + crystal(x + w * 0.25, y, h * 0.8, 0.2 + random() * 0.2);
    default:
      return rock(x, y, w, h, random);
  }
}

// ------------------------------------------------------------------------------------------ near trees
// Trees close to the viewer, drawn with more of what the eye sees at that size: a tapered trunk and its
// branches (bark), the foliage in its shade, and highlights where the light comes from (upper left).

/**
 * A tree near the viewer, in layers drawn in this order: bark, bark furrows (`barkDark`), the crown's dark
 * inside (`deep`, seen through the gaps in the foliage), foliage in shade, dark details over it (`dark`:
 * shadows under tiers, midribs), foliage in light. Both deep and dark take the darkest foliage colour.
 * `pale`: white bark (birch); `tint`: the tint its leaves always take (olive: c, silvery grey-green).
 */
export type NearTree = { bark: string; barkDark: string; deep: string; shade: string; dark: string; light: string; pale?: boolean; tint?: 'a' | 'b' | 'c' };

/** A leaf from its stalk at (x, y): a pointed oval `l` long at angle `a`, `w` its width over its length. */
export function leaf(x: number, y: number, l: number, a: number, w = 0.38): string {
  const c = Math.cos(a);
  const sn = Math.sin(a);
  const mx = x + c * l * 0.5;
  const my = y + sn * l * 0.5;
  const nx = -sn * l * w;
  const ny = c * l * w;
  // Whole pixels: leaves come by the thousand, and a tenth of a pixel shows on none of them.
  const r = Math.round;
  return `M${r(x)},${r(y)}Q${r(mx - nx)},${r(my - ny)} ${r(x + c * l)},${r(y + sn * l)}Q${r(mx + nx)},${r(my + ny)} ${r(x)},${r(y)}Z`;
}

/** A clump of foliage seen from further: no single leaves, a scalloped edge of leaf-sized bumps. */
function scallopedClump(x: number, y: number, r: number, size: number, random: () => number): string {
  const n = Math.max(6, Math.min(14, Math.round((2 * Math.PI * r) / size)));
  const rd = Math.round;
  const dip = (i: number) => {
    const b = ((i + 0.5) / n) * Math.PI * 2;
    return `${rd(x + Math.cos(b) * r * 0.86)},${rd(y + Math.sin(b) * r * 0.86)}`;
  };
  // Round bumps: a curve from dip to dip, pulled out past the edge.
  let d = `M${dip(n - 1)}`;
  for (let i = 0; i < n; i++) {
    const a = ((i + (random() - 0.5) * 0.3) / n) * Math.PI * 2;
    const out = r * (1.08 + random() * 0.12);
    d += `Q${rd(x + Math.cos(a) * out)},${rd(y + Math.sin(a) * out)} ${dip(i)}`;
  }
  return `${d}Z`;
}

/** A clump of foliage: a bumpy body and leaves standing out all along its edge, as many as its size allows. */
function leafCluster(x: number, y: number, r: number, size: number, random: () => number, from = 0, to = Math.PI * 2): { body: string; leaves: string } {
  const around = Math.max(7, Math.min(22, Math.round((2 * Math.PI * r) / size)));
  const pts: [number, number][] = [];
  const outline = Math.max(7, Math.round(around / 2)); // the leaves hide the body's edge
  for (let i = 0; i < outline; i++) {
    const a = (i / outline) * Math.PI * 2;
    const rr = r * (0.86 + random() * 0.14);
    pts.push([x + Math.cos(a) * rr, y + Math.sin(a) * rr]);
  }
  let leaves = '';
  const span = to - from;
  const n = Math.round((around * span) / (Math.PI * 2));
  for (let i = 0; i < n; i++) {
    const a = from + ((i + random() * 0.6) / n) * span;
    const out = a + (random() - 0.5) * 1.1;
    leaves += leaf(x + Math.cos(a) * r * 0.78, y + Math.sin(a) * r * 0.78, size * (0.75 + random() * 0.55), out, 0.3 + random() * 0.15);
  }
  return { body: poly(pts), leaves };
}

/** Furrows up a trunk: thin dark lines, wavering, between its edges. */
function furrows(x: number, y: number, h: number, base: number, top: number, bend: number, random: () => number, count: number): string {
  let d = '';
  for (let i = 0; i < count; i++) {
    const u = (i + 0.5) / count - 0.5;
    const from = random() * 0.25;
    const to = from + 0.3 + random() * 0.45;
    const pts: [number, number][] = [];
    for (let j = 0; j <= 6; j++) {
      const t = from + ((to - from) * j) / 6;
      const w = base + (top - base) * t;
      pts.push([x + bend * t + u * w * 1.6 + (random() - 0.5) * w * 0.12, y - h * t]);
    }
    const thick = Math.max(0.6, base * 0.07);
    d += poly([...pts.map(([px, py]) => [px - thick, py] as [number, number]), ...pts.reverse().map(([px, py]) => [px + thick, py] as [number, number])]);
  }
  return d;
}

/** Birch bark: short dark horizontal marks on white. */
function birchMarks(x: number, y: number, h: number, base: number, top: number, bend: number, random: () => number): string {
  let d = '';
  for (let i = 0; i < 18; i++) {
    const t = random() * 0.95;
    const w = base + (top - base) * t;
    const cx = x + bend * t + (random() - 0.5) * w;
    const len = w * (0.4 + random() * 0.9);
    const cy = y - h * t;
    d += poly([[cx - len / 2, cy], [cx, cy - w * 0.08 - random() * w * 0.1], [cx + len / 2, cy], [cx, cy + w * 0.06]]);
  }
  return d;
}

const taper = (x: number, y: number, h: number, base: number, top: number, bend = 0) =>
  `M${f(x - base)},${f(y + 2)}Q${f(x - top + bend * 0.5)},${f(y - h * 0.5)} ${f(x - top + bend)},${f(y - h)}L${f(x + top + bend)},${f(y - h)}Q${f(x + top + bend * 0.5)},${f(y - h * 0.5)} ${f(x + base)},${f(y + 2)}Z`;

export type ConiferKind = 'spruce' | 'fir' | 'pine' | 'young';

/**
 * A conifer up close. No two alike: spruces narrow and dense, firs wide, pines a tall bare trunk under a
 * high crown, young ones small and sparse; and each varies its tiers, width, droop, lean and tip.
 */
export function nearConifer(x: number, y: number, tall: number, random: () => number, kind?: ConiferKind, detailed = true): NearTree {
  const type: ConiferKind = kind ?? (['spruce', 'spruce', 'fir', 'pine', 'young'] as const)[Math.floor(random() * 5)]!;
  const h = type === 'young' ? tall * (0.35 + random() * 0.2) : tall; // young trees are short
  const width = { spruce: 0.75, fir: 1.2, pine: 0.95, young: 0.9 }[type] * (0.85 + random() * 0.3);
  const crownFrom = type === 'pine' ? 0.4 + random() * 0.15 : 0; // pines: no branches on the lower trunk
  const tiers = { spruce: 9, fir: 8, pine: 6, young: 5 }[type] + Math.floor(random() * 4);
  const droopK = { spruce: 1.1, fir: 0.8, pine: 0.5, young: 0.9 }[type] * (0.7 + random() * 0.6);
  const lean = (random() - 0.5) * h * 0.05;
  const crownH = h * (1 - crownFrom) * 0.86;
  const trunkTop = type === 'pine' ? h * (crownFrom + 0.05) : h * (0.18 + random() * 0.12);
  const trunkBase = h * (type === 'pine' ? 0.022 : 0.028);
  const bark = taper(x, y, trunkTop + h * 0.05, trunkBase, h * 0.015, lean * 0.5);
  const barkDark = trunkBase > 3 ? furrows(x, y, trunkTop + h * 0.05, trunkBase, h * 0.015, lean * 0.5, random, trunkBase > 8 ? 4 : 2) : '';
  let deep = '';
  let shade = '';
  let dark = '';
  let light = '';
  // Needle sprigs along each tier's edge once the tree is big enough on screen to show them.
  const sprig = h * 0.014;
  const fine = detailed && sprig > 2.2;
  const tipBend = (random() - 0.5) * h * 0.03;
  for (let i = 0; i < tiers; i++) {
    if (type === 'young' && i > 1 && random() < 0.2) continue; // sparse
    const u = (i + 1) / tiers;
    const top = y - h + (i / tiers) * crownH + (i === 0 ? 0 : (random() - 0.5) * h * 0.01);
    const bottom = top + crownH / tiers * (1.5 + 0.6 * u);
    const cx = x + lean * (1 - u) + (i === 0 ? tipBend : (random() - 0.5) * h * 0.015);
    const w = h * width * (0.04 + 0.26 * Math.pow(u, type === 'pine' ? 0.6 : 0.9)) * (0.82 + random() * 0.36);
    const skew = (random() - 0.5) * 0.3; // one side longer than the other
    const droop = h * 0.025 * droopK * (0.5 + u);
    const teeth = 5 + Math.floor(u * 9 + random() * 3) + (fine ? Math.min(24, Math.floor((w * 2) / (sprig * 3))) : 0);
    const edge: [number, number][] = [];
    for (let j = 0; j <= teeth; j++) {
      const t = j / teeth;
      const ex = cx - w * (1 + skew) + 2 * w * t + (random() - 0.5) * (w / teeth);
      const sag = Math.sin(t * Math.PI) * droop * 0.6;
      const tooth = j % 2 === 0 ? h * 0.013 * (0.4 + random()) : -h * 0.006 * random();
      edge.push([ex, bottom + droop * (1 - Math.sin(t * Math.PI)) - sag + tooth]);
    }
    if (fine) {
      // Up close a tier is a branch on each side with sprays of needles hanging from it, over the dark
      // inside of the tree, which shows between them.
      deep += poly([[cx, top], ...[...edge].reverse()]);
      const tierH = bottom - top;
      for (const side of [-1, 1]) {
        const [tipX, tipY] = side < 0 ? edge[0]! : edge[edge.length - 1]!;
        const count = Math.max(4, Math.min(11, Math.round(Math.abs(tipX - cx) / (sprig * 2.4))));
        for (let j = 0; j < count; j++) {
          const t = (j + 0.5 + (random() - 0.5) * 0.5) / count;
          const bx = cx + (tipX - cx) * t;
          const by = top + (tipY - top) * t - tierH * (0.25 * (1 - t) + 0.1 * Math.sin(t * Math.PI));
          const a = Math.PI / 2 - side * (0.45 + 0.65 * t + (random() - 0.5) * 0.3); // down and outwards
          const len = tierH * (0.5 + 0.45 * t) * (0.8 + random() * 0.4);
          const spray = leaf(bx, by, len, a, 0.22 + random() * 0.08);
          if (side < 0 && random() > 0.3) light += spray;
          else shade += spray;
          if (random() < 0.55) shade += leaf(bx + side * len * 0.12, by + tierH * 0.18, len * 0.7, a + side * 0.12, 0.2);
        }
      }
      continue;
    }
    shade += poly([[cx, top], ...[...edge].reverse()]);
    // The shadow the tier above casts near the trunk.
    if (i > 0) dark += poly([[cx, top], [cx - w * (0.25 + random() * 0.15), top + (bottom - top) * 0.5], [cx + w * (0.4 + random() * 0.2), top + (bottom - top) * 0.62]]);
    const lit = edge.filter(([ex]) => ex <= cx - w * (0.1 + random() * 0.15));
    if (lit.length > 1 && random() > 0.15) light += poly([[cx, top + h * 0.01], [cx - w * 0.1, bottom - droop * 0.3], ...[...lit].reverse()]);
  }
  return rootedAll('conifer', x, y, h, { bark, barkDark, deep, shade, dark, light });
}

export type BroadleafKind = 'oak' | 'poplar' | 'birch' | 'bush' | 'acacia' | 'umbrella' | 'olive' | 'cypress' | 'baobab';

/**
 * Each kind's build, as fractions of its height: crown half-width and half-height, trunk width at the
 * foot, how many limbs, where they leave the trunk (0 at the crown, 1 at the ground), how many clumps.
 */
const BROADLEAF: Record<BroadleafKind, { tall: number; rx: number; ry: number; trunk: number; top: number; limbs: [number, number]; from: number; lobes: number; lean: number }> = {
  oak: { tall: 1, rx: 0.36, ry: 0.3, trunk: 0.05, top: 0.5, limbs: [2, 4], from: 0, lobes: 14, lean: 0.07 },
  poplar: { tall: 1, rx: 0.16, ry: 0.42, trunk: 0.03, top: 0.5, limbs: [1, 1], from: 0, lobes: 12, lean: 0.07 },
  birch: { tall: 1, rx: 0.24, ry: 0.3, trunk: 0.022, top: 0.5, limbs: [2, 4], from: 0, lobes: 10, lean: 0.07 },
  bush: { tall: 0.45, rx: 0.55, ry: 0.42, trunk: 0.02, top: 0.5, limbs: [0, 0], from: 0, lobes: 9, lean: 0.07 },
  // Savanna acacia: a flat umbrella crown on limbs that fork from halfway up.
  acacia: { tall: 1, rx: 0.55, ry: 0.1, trunk: 0.028, top: 0.6, limbs: [4, 6], from: 0.55, lobes: 24, lean: 0.06 },
  // Stone pine: a tall bare trunk and a wide domed crown.
  umbrella: { tall: 1, rx: 0.46, ry: 0.15, trunk: 0.032, top: 0.55, limbs: [3, 4], from: 0.35, lobes: 22, lean: 0.08 },
  // Olive: short, wide, a thick twisted trunk.
  olive: { tall: 0.6, rx: 0.48, ry: 0.32, trunk: 0.09, top: 0.45, limbs: [3, 4], from: 0.2, lobes: 16, lean: 0.3 },
  // Italian cypress: a dense narrow column with a pointed top, down to the ground.
  cypress: { tall: 1, rx: 0.085, ry: 0.47, trunk: 0.014, top: 0.5, limbs: [0, 0], from: 0, lobes: 16, lean: 0.02 },
  // Baobab: a bottle trunk and a small flat crown of stubby branches.
  baobab: { tall: 0.85, rx: 0.36, ry: 0.1, trunk: 0.17, top: 0.55, limbs: [6, 7], from: 0, lobes: 12, lean: 0.02 },
};

/**
 * A broadleaf tree up close: oak wide and round, poplar a tall column, birch slender and airy, a bush; the
 * savanna's acacia and baobab, the Mediterranean's stone pine, olive and cypress.
 */
export function nearBroadleaf(x: number, y: number, h: number, random: () => number, kind?: BroadleafKind, detailed = true): NearTree {
  const type: BroadleafKind = kind ?? (['oak', 'oak', 'poplar', 'birch', 'bush'] as const)[Math.floor(random() * 5)]!;
  const build = BROADLEAF[type];
  const tall = h * build.tall;
  const lean = (random() - 0.5) * tall * build.lean;
  const rx = tall * build.rx * (0.85 + random() * 0.3);
  const ry = tall * build.ry * (0.85 + random() * 0.3);
  const crownY = y - tall + ry * (type === 'poplar' || type === 'cypress' ? 1.05 : 1.15);
  const trunkW = tall * build.trunk;
  const trunkH = y - crownY + ry * 0.2;
  let bark = type === 'bush' || type === 'cypress' ? '' : taper(x, y, trunkH, trunkW, trunkW * build.top, lean);
  let barkDark = '';
  if (type === 'birch') barkDark = birchMarks(x, y, trunkH, trunkW, trunkW * 0.5, lean, random);
  else if (bark && trunkW > 3) barkDark = furrows(x, y, trunkH, trunkW, trunkW * build.top, lean, random, trunkW > 10 ? 5 : 3);
  const [fewest, most] = build.limbs;
  const limbs = fewest + Math.floor(random() * (most - fewest + 1));
  for (let i = 0; i < limbs; i++) {
    const side = i % 2 ? 1 : -1;
    const sx = x + lean * 0.7;
    const sy = build.from > 0 ? crownY + (y - crownY) * build.from * (0.8 + random() * 0.3) : crownY + ry * (0.3 + random() * 0.4);
    const spread = type === 'acacia' || type === 'umbrella' || type === 'baobab' ? 0.45 + random() * 0.45 : 0.35 + random() * 0.4;
    const ex = sx + side * rx * spread;
    const ey = crownY - ry * (0.05 + random() * 0.35);
    const w = trunkW * (type === 'baobab' ? 0.18 : 0.35);
    bark += `M${f(sx - w)},${f(sy)}Q${f((sx + ex) / 2 - w)},${f((sy + ey) / 2 + ry * 0.1)} ${f(ex)},${f(ey)}Q${f((sx + ex) / 2 + w)},${f((sy + ey) / 2 + ry * 0.1)} ${f(sx + w)},${f(sy)}Z`;
  }
  const lobes = Math.round((build.lobes + Math.floor(random() * 6)) * (detailed && tall * 0.03 > 3 ? 1.4 : 1));
  // Leaves big enough to see once the tree is big on screen; birch leaves small and airy.
  // Leaf by leaf when detailed, in bigger, fewer leaves otherwise: never a plain blob once it is big enough
  // on screen to tell.
  const size = Math.max(2.5, tall * (type === 'birch' ? 0.022 : 0.03) * (detailed ? 1 : 2.6));
  const fine = tall * 0.03 > 3;
  let deep = '';
  let shade = '';
  let light = '';
  const clumps: { lx: number; ly: number; r: number; a: number; d: number }[] = [];
  for (let i = 0; i < lobes; i++) {
    const a = random() * Math.PI * 2;
    const d = Math.sqrt(random());
    clumps.push({
      a,
      d,
      lx: x + lean + Math.cos(a) * d * rx * 0.85,
      ly: crownY + Math.sin(a) * d * ry * 0.85,
      r: Math.min(rx, ry) * (type === 'birch' ? 0.3 + random() * 0.25 : type === 'acacia' || type === 'baobab' ? 0.7 + random() * 0.5 : 0.38 + random() * 0.3),
    });
  }
  if (fine) {
    // The crown's dark inside, and its inner clumps, in shadow; the outer clumps over it, leaves all round
    // their edge, leaving gaps that show the dark; the clumps facing the light on top.
    if (type !== 'birch') deep += ellipseShape(x + lean, crownY + ry * 0.05, rx * 0.62, ry * 0.58);
    for (const { lx, ly, r, d } of clumps) {
      const k = d < 0.45 ? 0.9 : 0.8;
      let clump: string;
      if (detailed) {
        const c = leafCluster(lx, ly, r * k, size, random);
        clump = c.body + c.leaves;
      } else clump = scallopedClump(lx, ly, r * (k + 0.1), size, random);
      if (d < 0.45) deep += clump;
      else shade += clump;
    }
  } else {
    if (type !== 'birch') shade += ellipseShape(x + lean, crownY + ry * 0.1, rx * 0.7, ry * 0.65);
    for (const { lx, ly, r } of clumps) shade += circle(lx, ly, r);
  }
  for (const { lx, ly, r, a } of clumps) {
    if (Math.cos(a) < 0.3 && Math.sin(a) < 0.2 && random() > 0.2) {
      const lr = r * (0.55 + random() * 0.2);
      if (fine && detailed) {
        // Lit from the upper left: leaves catching the light on the clump's top.
        const c = leafCluster(lx - r * 0.2, ly - r * 0.25, lr, size * 0.9, random, Math.PI * 0.9, Math.PI * 1.75);
        light += c.body + c.leaves;
      } else if (fine) light += scallopedClump(lx - r * 0.2, ly - r * 0.25, lr, size * 0.9, random);
      else light += circle(lx - r * 0.2, ly - r * 0.25, lr);
    }
  }
  if (fine && detailed) {
    // Single leaves glinting in the light here and there over the sunny half.
    const glints = Math.min(40, Math.round((rx * ry) / (size * size * 8)));
    for (let i = 0; i < glints; i++) {
      const a = Math.PI * (0.85 + random() * 0.95);
      const d = Math.sqrt(random()) * 0.9;
      light += leaf(x + lean + Math.cos(a) * d * rx, crownY + Math.sin(a) * d * ry, size * (0.7 + random() * 0.5), random() * Math.PI * 2, 0.35);
    }
  }
  // A cypress ends in a point.
  if (type === 'cypress') shade += poly([[x + lean - rx * 0.6, crownY - ry * 0.7], [x + lean + rx * 0.1, y - tall - ry * 0.12], [x + lean + rx * 0.6, crownY - ry * 0.7]]);
  // (A baobab's great trunk doesn't stir; a bush bends as one.)
  const tree: NearTree = { bark, barkDark, deep, shade, dark: '', light, pale: type === 'birch', tint: type === 'olive' ? 'c' : undefined };
  return type === 'baobab' ? tree : rootedAll(type === 'bush' ? 'shrub' : type === 'cypress' ? 'conifer' : 'tree', x, y, tall, tree);
}

const ellipseShape = (x: number, y: number, rx: number, ry: number) => `M${f(x - rx)},${f(y)}a${f(rx)},${f(ry)} 0 1,1 ${f(2 * rx)},0a${f(rx)},${f(ry)} 0 1,1 ${f(-2 * rx)},0Z`;

export function nearPalm(x: number, y: number, h: number, random: () => number): NearTree {
  const bend = (random() - 0.5) * h * 0.45;
  const tx = x + bend;
  const ty = y - h;
  const bark = taper(x, y, h, h * 0.035, h * 0.022, bend);
  // Rings on the trunk.
  let barkDark = '';
  for (let i = 1; i < 14; i++) {
    const t = i / 14;
    const cx = x + bend * t; // the trunk's centre line (its edges are quadratic curves, its middle straight)
    const cy = y - h * t;
    const w = h * (0.035 - 0.013 * t);
    barkDark += `M${f(cx - w)},${f(cy)}h${f(2 * w)}v${f(h * 0.004)}h${f(-2 * w)}Z`;
  }
  // Fronds: a curved spine with leaflets either side.
  let shade = '';
  let dark = '';
  let light = '';
  const fronds = 9 + Math.floor(random() * 4);
  for (let i = 0; i < fronds; i++) {
    const a = -Math.PI / 2 + (i / (fronds - 1) - 0.5) * Math.PI * 1.7 + (random() - 0.5) * 0.2;
    const len = h * (0.42 + random() * 0.14);
    const pts: [number, number][] = [];
    for (let j = 0; j <= 10; j++) {
      const t = j / 10;
      const droop = t * t * len * 0.55;
      pts.push([tx + Math.cos(a) * len * t, ty + Math.sin(a) * len * t + droop]);
    }
    let blade = '';
    for (let j = 1; j < pts.length; j++) {
      const [px, py] = pts[j]!;
      const [qx, qy] = pts[j - 1]!;
      const nx = -(py - qy);
      const ny = px - qx;
      const k = (h * 0.05 * Math.sin((j / pts.length) * Math.PI)) / Math.max(1e-6, Math.hypot(nx, ny));
      blade += poly([[qx, qy], [px - nx * k + (px - qx) * 0.6, py - ny * k + (py - qy) * 0.6 + h * 0.01], [px, py], [px + nx * k + (px - qx) * 0.6, py + ny * k + (py - qy) * 0.6 + h * 0.01]]);
    }
    if (Math.cos(a) < 0) light += blade;
    else shade += blade;
    // The frond's midrib.
    dark += `M${pts.map(([px, py]) => `${f(px)},${f(py)}`).join('L')}${[...pts].reverse().map(([px, py]) => `L${f(px)},${f(py + Math.max(0.8, h * 0.004))}`).join('')}Z`;
  }
  // Old fronds hanging dry under the crown.
  for (let i = 0; i < 3; i++) {
    const a = Math.PI / 2 + (random() - 0.5) * 1.4;
    dark += leaf(tx, ty + h * 0.02, h * (0.14 + random() * 0.08), a, 0.12);
  }
  return rootedAll('palm', x, y, h, { bark, barkDark, deep: '', shade, dark, light });
}

export function nearDeadTree(x: number, y: number, h: number, random: () => number): NearTree {
  let bark = taper(x, y, h * 0.7, h * 0.035, h * 0.012, (random() - 0.5) * h * 0.08);
  const branch = (sx: number, sy: number, a: number, len: number, w: number, depth: number) => {
    if (depth === 0 || len < h * 0.04) return;
    const ex = sx + Math.cos(a) * len;
    const ey = sy + Math.sin(a) * len;
    bark += poly([[sx - w, sy], [ex, ey], [sx + w, sy]]);
    branch(ex, ey, a - 0.4 - random() * 0.4, len * 0.65, w * 0.6, depth - 1);
    branch(ex, ey, a + 0.3 + random() * 0.4, len * 0.6, w * 0.6, depth - 1);
  };
  for (let i = 0; i < 3; i++) branch(x, y - h * (0.45 + i * 0.12), -Math.PI / 2 + (i - 1) * 0.7 + (random() - 0.5) * 0.3, h * 0.28, h * 0.012, 3);
  return rootedAll('bare', x, y, h, { bark, barkDark: '', deep: '', shade: '', dark: '', light: '' });
}

// ------------------------------------------------------------------------------------------ under the sea, underground
// (the owner's request of 2026-12-05: ocean worlds whose gate stands on the sea floor, caverns)

/**
 * A kelp stalk rising from its holdfast, `h` tall, leaning a little with the current: a thin stipe of straight
 * segments, long blades off it on alternate sides, a float at its top. Its stipe and blades as two paths.
 */
export function kelp(x: number, y: number, h: number, random: () => number): { stipe: string; blades: string } {
  const lean = (random() - 0.5) * 0.35;
  const steps = 7;
  let stipe = `M${f(x)},${f(y)}`;
  let blades = '';
  let px = x;
  let py = y;
  for (let i = 1; i <= steps; i++) {
    const t = i / steps;
    const nx = x + Math.sin(lean * t * 3) * h * 0.18;
    const ny = y - h * t;
    stipe += `L${f(nx)},${f(ny)}`;
    if (i < steps) {
      const side = i % 2 ? 1 : -1;
      const len = h * (0.16 + random() * 0.12) * (1 - t * 0.35);
      blades += leaf(nx, ny, len, -Math.PI / 2 + side * (0.5 + random() * 0.35) + lean, 0.22);
    }
    px = nx;
    py = ny;
  }
  blades += circle(px, py - h * 0.02, h * 0.025);
  return rootedAll('kelp', x, y, h, { stipe, blades });
}

/**
 * A boulder or brain coral, `w` across: a mound of a few domes grown together (the biggest in the middle), and their
 * lit caps (drawn paler over them).
 */
export function brainCoral(x: number, y: number, w: number, random: () => number): { body: string; light: string } {
  const dome = (cx: number, dw: number, dh: number) =>
    `M${f(cx - dw / 2)},${f(y)}C${f(cx - dw / 2)},${f(y - dh * 1.3)} ${f(cx + dw / 2)},${f(y - dh * 1.3)} ${f(cx + dw / 2)},${f(y)}${footBack(cx - dw / 2, y, cx + dw / 2, y, dw * 0.1)}Z`;
  const cap = (cx: number, dw: number, dh: number) =>
    `M${f(cx - dw * 0.32)},${f(y - dh * 0.5)}C${f(cx - dw * 0.3)},${f(y - dh * 1.12)} ${f(cx + dw * 0.3)},${f(y - dh * 1.12)} ${f(cx + dw * 0.32)},${f(y - dh * 0.5)}C${f(cx + dw * 0.12)},${f(y - dh * 0.62)} ${f(cx - dw * 0.12)},${f(y - dh * 0.62)} ${f(cx - dw * 0.32)},${f(y - dh * 0.5)}Z`;
  const main = w * (0.55 + random() * 0.15);
  const parts: [number, number, number][] = [[x, main, main * (0.5 + random() * 0.2)]];
  const extra = 1 + Math.floor(random() * 3);
  for (let i = 0; i < extra; i++) {
    const side = i % 2 ? 1 : -1;
    const dw = w * (0.3 + random() * 0.2);
    parts.push([x + side * (w / 2 - dw / 2) * (0.7 + random() * 0.3), dw, dw * (0.45 + random() * 0.25)]);
  }
  // Smaller ones first, so the main dome's cap shows over them.
  parts.reverse();
  return { body: parts.map(([cx, dw, dh]) => dome(cx, dw, dh)).join(''), light: parts.map(([cx, dw, dh]) => cap(cx, dw, dh)).join('') };
}

/**
 * A branching coral (staghorn), `h` tall: fine, straight, tapering branches from its base, forking two or three
 * times, their living tips a little swollen. One path.
 */
export function branchCoral(x: number, y: number, h: number, random: () => number): string {
  let d = '';
  const branch = (sx: number, sy: number, a: number, len: number, w: number, depth: number) => {
    const ex = sx + Math.cos(a) * len;
    const ey = sy + Math.sin(a) * len;
    const nx = Math.cos(a + Math.PI / 2);
    const ny = Math.sin(a + Math.PI / 2);
    const tw = w * 0.72;
    d += poly([[sx - nx * w, sy - ny * w], [ex - nx * tw, ey - ny * tw], [ex + nx * tw, ey + ny * tw], [sx + nx * w, sy + ny * w]]);
    if (depth > 0) {
      branch(ex, ey, a - 0.3 - random() * 0.3, len * (0.62 + random() * 0.15), tw, depth - 1);
      branch(ex, ey, a + 0.3 + random() * 0.3, len * (0.62 + random() * 0.15), tw, depth - 1);
    } else d += circle(ex, ey, tw * 1.15);
  };
  const n = 3 + Math.floor(random() * 3);
  for (let i = 0; i < n; i++) branch(x + (random() - 0.5) * h * 0.15, y, -Math.PI / 2 + ((i + 0.5) / n - 0.5) * 1.4 + (random() - 0.5) * 0.25, h * (0.3 + random() * 0.1), h * 0.026, 2 + Math.floor(random() * 2));
  return d;
}

/** A table coral, `w` across: a thin plate held up on a short stalk, and its lit upper face. */
export function tableCoral(x: number, y: number, w: number, random: () => number): { body: string; top: string } {
  const h = w * (0.18 + random() * 0.12);
  const top = y - h;
  const t = w * (0.035 + random() * 0.02);
  const plate = `M${f(x - w / 2)},${f(top)}C${f(x - w * 0.4)},${f(top - t * 1.4)} ${f(x + w * 0.4)},${f(top - t * 1.4)} ${f(x + w / 2)},${f(top)}C${f(x + w * 0.3)},${f(top + t)} ${f(x - w * 0.3)},${f(top + t)} ${f(x - w / 2)},${f(top)}Z`;
  const face = `M${f(x - w * 0.47)},${f(top - t * 0.1)}C${f(x - w * 0.38)},${f(top - t * 1.35)} ${f(x + w * 0.38)},${f(top - t * 1.35)} ${f(x + w * 0.47)},${f(top - t * 0.1)}C${f(x + w * 0.3)},${f(top - t * 0.45)} ${f(x - w * 0.3)},${f(top - t * 0.45)} ${f(x - w * 0.47)},${f(top - t * 0.1)}Z`;
  return { body: plate + poly([[x - w * 0.05, y], [x - w * 0.03, top], [x + w * 0.03, top], [x + w * 0.05, y]]), top: face };
}

/** A stalagmite rising from the floor (or, `hang`ing, a stalactite from the vault): a slender cone with soft flanks. */
export function stalagmite(x: number, y: number, h: number, random: () => number, hang = false): string {
  const w = h * (0.18 + random() * 0.16);
  const s = hang ? 1 : -1;
  const tip = x + (random() - 0.5) * w * 0.4;
  return `M${f(x - w / 2)},${f(y)}C${f(x - w * 0.3)},${f(y + s * h * 0.45)} ${f(tip - w * 0.06)},${f(y + s * h * 0.8)} ${f(tip)},${f(y + s * h)}C${f(tip + w * 0.06)},${f(y + s * h * 0.8)} ${f(x + w * 0.3)},${f(y + s * h * 0.45)} ${f(x + w / 2)},${f(y)}${hang ? '' : footBack(x - w / 2, y, x + w / 2, y, w * 0.12)}Z`;
}

/**
 * A cavern's vault over the gate: rock from the top of the view down to a ragged edge, stalactites hanging from it,
 * and, where daylight comes in (`opening`), a hole through it. Its body (with the opening cut out: even-odd), its
 * stalactites, its underside's shadow band, where its edge is at any x (for the columns that reach it), the hole's
 * outline.
 */
export function caveVault(width: number, horizon: number, random: () => number, opening: { x: number; y: number; rx: number; ry: number } | null, low = 0): { body: string; drips: string; underside: string; edge: (x: number) => number; hole: [number, number][] } {
  const phase = random() * 6.3;
  // `low` (0-1): how far down a chamber's vault comes (a hall's, 0, at about two fifths of the way to the horizon).
  const edge = (x: number) => horizon * (0.4 + 0.24 * low + 0.08 * Math.sin(x / 260 + phase) + 0.04 * Math.sin(x / 97 + 1.3));
  const n = Math.ceil(width / 40);
  const pts: [number, number][] = Array.from({ length: n + 1 }, (_, i) => {
    const x = (i / n) * width;
    return [x, edge(x) + (random() - 0.5) * horizon * 0.05];
  });
  let body = `M-20,-20L${f(width + 20)},-20L${f(width + 20)},${f(pts[n]![1])}`;
  for (let i = n; i >= 0; i--) body += `L${f(pts[i]![0])},${f(pts[i]![1])}`;
  body += `L-20,${f(pts[0]![1])}Z`;
  // The opening, ragged (its outline also the shape its light glows in: lib/glBeam.ts): drawn the other way round,
  // so it cuts the vault whatever the fill rule; closed on its first point.
  const hole: [number, number][] = [];
  if (opening) {
    const k = 14;
    for (let i = 0; i < k; i++) {
      const a = -(i / k) * 2 * Math.PI;
      const r = 0.85 + random() * 0.3;
      hole.push([opening.x + Math.cos(a) * opening.rx * r, opening.y + Math.sin(a) * opening.ry * r]);
    }
    body += poly(hole);
  }
  let drips = '';
  for (let i = 0; i < n * 1.6; i++) {
    const x = random() * width;
    const y = edge(x) - 4;
    drips += stalagmite(x, y, horizon * (0.03 + Math.pow(random(), 2) * 0.22), random, true);
  }
  let underside = `M-20,${f(pts[0]![1] - horizon * 0.06)}`;
  for (const [x, y] of pts) underside += `L${f(x)},${f(y - horizon * 0.06)}`;
  for (let i = n; i >= 0; i--) underside += `L${f(pts[i]![0])},${f(pts[i]![1] + 1)}`;
  underside += 'Z';
  return { body, drips, underside, edge, hole };
}

/**
 * A chamber's back wall, close behind the gate: rock from the vault's edge (`top`) down to the floor beyond
 * (`floor`), across the view, where a passage goes on into the dark (an arch cut through it, the other way round, so
 * it cuts whatever the fill rule). One path.
 */
export function caveBackWall(width: number, top: (x: number) => number, floor: number, passage: { x: number; w: number; h: number } | null, random: () => number): string {
  const n = Math.ceil(width / 60);
  let d = `M-20,${f(top(-20) - 12)}`;
  for (let i = 0; i <= n; i++) {
    const x = (i / n) * (width + 40) - 20;
    d += `L${f(x)},${f(top(x) - 12)}`;
  }
  d += `L${f(width + 20)},${f(floor + 6)}L-20,${f(floor + 6)}Z`;
  if (passage) {
    // The arch: up one side, round its top, down the other, ragged.
    const k = 12;
    let hole = `M${f(passage.x + passage.w / 2)},${f(floor + 6)}`;
    for (let i = 0; i <= k; i++) {
      const a = (i / k) * Math.PI;
      const r = 0.9 + random() * 0.15;
      hole += `L${f(passage.x + (Math.cos(a) * passage.w) / 2 * r)},${f(floor - passage.h * 0.45 - Math.sin(a) * passage.h * 0.55 * r)}`;
    }
    hole += `L${f(passage.x - passage.w / 2)},${f(floor + 6)}Z`;
    d += hole;
  }
  return d;
}

/**
 * A cave's column, where a stalactite met the stalagmite under it: from the vault (`top`) down to the floor
 * (`bottom`), wide at both ends, waisted where they joined. One path.
 */
export function caveColumn(x: number, top: number, bottom: number, w: number, random: () => number): string {
  const waist = top + (bottom - top) * (0.4 + random() * 0.3);
  const n = w * (0.22 + random() * 0.18);
  const lean = (random() - 0.5) * w * 0.3;
  return `M${f(x - w)},${f(top - 4)}C${f(x - w * 0.4)},${f(top + (waist - top) * 0.3)} ${f(x - n + lean)},${f(waist - (waist - top) * 0.2)} ${f(x - n + lean)},${f(waist)}C${f(x - n + lean)},${f(waist + (bottom - waist) * 0.3)} ${f(x - w * 0.5)},${f(bottom - (bottom - waist) * 0.25)} ${f(x - w * 1.1)},${f(bottom + 2)}L${f(x + w * 1.1)},${f(bottom + 2)}C${f(x + w * 0.5)},${f(bottom - (bottom - waist) * 0.25)} ${f(x + n + lean)},${f(waist + (bottom - waist) * 0.3)} ${f(x + n + lean)},${f(waist)}C${f(x + n + lean)},${f(waist - (waist - top) * 0.2)} ${f(x + w * 0.4)},${f(top + (waist - top) * 0.3)} ${f(x + w)},${f(top - 4)}Z`;
}
