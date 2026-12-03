// The shapes the landscape draws (trees, rocks, grass, crystals, dunes, clouds) as SVG path data, in px.
// Shared by the biome scene (scene.ts) and the ground the gate stands on (mount.ts).

export const f = (n: number) => Math.round(n * 10) / 10;
export const circle = (x: number, y: number, r: number) => `M${f(x - r)},${f(y)}a${f(r)},${f(r)} 0 1,0 ${f(2 * r)},0a${f(r)},${f(r)} 0 1,0 ${f(-2 * r)},0Z`;
export const ellipse = (x: number, y: number, rx: number, ry: number) => `M${f(x - rx)},${f(y)}a${f(rx)},${f(ry)} 0 1,0 ${f(2 * rx)},0a${f(rx)},${f(ry)} 0 1,0 ${f(-2 * rx)},0Z`;
export const poly = (points: [number, number][]) => `M${points.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}Z`;

export function conifer(x: number, y: number, h: number): string {
  const w = h * 0.42;
  return poly([
    [x, y - h], [x + w * 0.42, y - h * 0.52], [x + w * 0.24, y - h * 0.54], [x + w * 0.62, y - h * 0.18],
    [x + w * 0.07, y - h * 0.18], [x + w * 0.07, y + 2], [x - w * 0.07, y + 2], [x - w * 0.07, y - h * 0.18],
    [x - w * 0.62, y - h * 0.18], [x - w * 0.24, y - h * 0.54], [x - w * 0.42, y - h * 0.52],
  ]);
}

export function broadleaf(x: number, y: number, h: number, random: () => number): string {
  const r = h * 0.3;
  const trunk = poly([[x - h * 0.04, y + 2], [x - h * 0.03, y - h * 0.55], [x + h * 0.03, y - h * 0.55], [x + h * 0.04, y + 2]]);
  const crown = [
    circle(x, y - h + r, r),
    circle(x - r * (0.6 + random() * 0.3), y - h + r * 1.6, r * (0.7 + random() * 0.2)),
    circle(x + r * (0.6 + random() * 0.3), y - h + r * 1.5, r * (0.7 + random() * 0.2)),
  ];
  return trunk + crown.join('');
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
  return trunk + fronds.join('');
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
  return poly(pts);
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
  return poly([[x - w, foot], [x - w, y - h * 0.2], [tip[0] - w * 0.35, tip[1] + h * 0.12], tip, [tip[0] + w * 0.35, tip[1] + h * 0.12], [x + w, y - h * 0.2], [x + w, foot]]);
}

export function spire(x: number, y: number, h: number, random: () => number): string {
  const w = h * (0.12 + random() * 0.1);
  const foot = y + 2 + w * 0.6; // sunk a little, so a slope never shows under it
  return poly([[x - w, foot], [x - w * 0.4, y - h * 0.6], [x + (random() - 0.5) * w, y - h], [x + w * 0.5, y - h * 0.55], [x + w, foot]]);
}

export function deadTree(x: number, y: number, h: number, random: () => number): string {
  let d = `M${f(x)},${f(y + 2)}L${f(x + (random() - 0.5) * 4)},${f(y - h)}`;
  for (let i = 0; i < 3; i++) {
    const by = y - h * (0.35 + i * 0.2);
    const side = i % 2 ? 1 : -1;
    d += `M${f(x)},${f(by)}l${f(side * h * (0.2 + random() * 0.15))},${f(-h * (0.15 + random() * 0.15))}`;
  }
  return d;
}

export function tuft(x: number, y: number, h: number, random: () => number): string {
  // 2 to 7 curved blades of uneven height; some tufts lean with the wind.
  let d = '';
  const blades = 2 + Math.floor(random() * 6);
  const wind = (random() - 0.5) * h * 0.6;
  const height = h * (0.6 + random() * 0.6);
  for (let i = 0; i < blades; i++) {
    const spread = i - (blades - 1) / 2;
    const bh = height * (0.55 + random() * 0.55);
    const lean = spread * h * (0.15 + random() * 0.2) + wind + (random() - 0.5) * h * 0.25;
    const bx = x + spread * (1.6 + random() * 1.4);
    const w = 1 + random() * 0.9;
    d += `M${f(bx - w)},${f(y + 1)}Q${f(bx + lean * 0.3)},${f(y - bh * 0.55)} ${f(bx + lean)},${f(y - bh)}Q${f(bx + lean * 0.3 + w)},${f(y - bh * 0.5)} ${f(bx + w)},${f(y + 1)}Z`;
  }
  return d;
}

export function reeds(x: number, y: number, h: number, random: () => number): string {
  let d = '';
  for (let i = 0; i < 4; i++) {
    const bx = x + (i - 1.5) * 3;
    const top = y - h * (0.6 + random() * 0.4);
    d += `M${f(bx)},${f(y + 1)}Q${f(bx + 2)},${f((y + top) / 2)} ${f(bx + (random() - 0.5) * 8)},${f(top)}`;
    if (random() < 0.5) d += ellipse(bx + 1, top + 6, 1.8, 5);
  }
  return d;
}

export function fern(x: number, y: number, h: number): string {
  return [-1.2, -0.6, 0, 0.6, 1.2]
    .map((a) => {
      const ex = x + Math.sin(a) * h;
      const ey = y - Math.cos(a) * h * 0.8;
      return `M${f(x)},${f(y + 1)}Q${f(x + Math.sin(a) * h * 0.3 - 4)},${f(y - h * 0.6)} ${f(ex)},${f(ey)}Q${f(x + Math.sin(a) * h * 0.3 + 4)},${f(y - h * 0.5)} ${f(x)},${f(y + 1)}Z`;
    })
    .join('');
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
