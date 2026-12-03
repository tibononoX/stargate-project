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

// ------------------------------------------------------------------------------------------ near trees
// Trees close to the viewer, drawn with more of what the eye sees at that size: a tapered trunk and its
// branches (bark), the foliage in its shade, and highlights where the light comes from (upper left).

export type NearTree = { bark: string; shade: string; light: string };

const taper = (x: number, y: number, h: number, base: number, top: number, bend = 0) =>
  `M${f(x - base)},${f(y + 2)}Q${f(x - top + bend * 0.5)},${f(y - h * 0.5)} ${f(x - top + bend)},${f(y - h)}L${f(x + top + bend)},${f(y - h)}Q${f(x + top + bend * 0.5)},${f(y - h * 0.5)} ${f(x + base)},${f(y + 2)}Z`;

export function nearConifer(x: number, y: number, h: number, random: () => number): NearTree {
  const tiers = 7 + Math.floor(random() * 4);
  const bark = taper(x, y, h * 0.32, h * 0.028, h * 0.016);
  let shade = '';
  let light = '';
  for (let i = 0; i < tiers; i++) {
    const u = (i + 1) / tiers;
    const top = y - h + (i / tiers) * h * 0.78;
    const bottom = top + h * (0.13 + 0.05 * u);
    const w = h * (0.05 + 0.27 * Math.pow(u, 0.9)) * (0.88 + random() * 0.24);
    const droop = h * 0.025 * (0.5 + u);
    // The skirt's lower edge, jagged with clumps of needles, from the left tip to the right tip.
    const teeth = 6 + Math.floor(u * 8);
    const edge: [number, number][] = [];
    for (let j = 0; j <= teeth; j++) {
      const t = j / teeth;
      const ex = x - w + 2 * w * t;
      const sag = Math.sin(t * Math.PI) * droop * 0.6;
      const tooth = j % 2 === 0 ? h * 0.012 * (0.6 + random()) : -h * 0.008;
      edge.push([ex, bottom + droop * (1 - Math.sin(t * Math.PI)) - sag + tooth]);
    }
    shade += poly([[x + (random() - 0.5) * h * 0.01, top], ...edge.reverse()]);
    // Highlight on the lit (left) half of the tier.
    const lit = edge.reverse().filter(([ex]) => ex <= x - w * 0.15);
    if (lit.length > 1) light += poly([[x, top + h * 0.01], [x - w * 0.12, bottom - droop * 0.2], ...lit.reverse()]);
  }
  return { bark, shade, light };
}

export function nearBroadleaf(x: number, y: number, h: number, random: () => number): NearTree {
  const lean = (random() - 0.5) * h * 0.06;
  const crownY = y - h * (0.6 + random() * 0.06);
  const R = h * (0.3 + random() * 0.06);
  let bark = taper(x, y, h * 0.5, h * 0.05, h * 0.026, lean);
  // Two or three limbs forking into the crown.
  const limbs = 2 + Math.floor(random() * 2);
  for (let i = 0; i < limbs; i++) {
    const side = i % 2 ? 1 : -1;
    const sx = x + lean;
    const sy = y - h * (0.42 + random() * 0.08);
    const ex = sx + side * R * (0.4 + random() * 0.35);
    const ey = crownY - R * (0.1 + random() * 0.3);
    const w = h * 0.012;
    bark += `M${f(sx - w)},${f(sy)}Q${f((sx + ex) / 2 - w)},${f((sy + ey) / 2 + h * 0.03)} ${f(ex)},${f(ey)}Q${f((sx + ex) / 2 + w)},${f((sy + ey) / 2 + h * 0.03)} ${f(sx + w)},${f(sy)}Z`;
  }
  // The crown: 10 to 16 overlapping lobes in an irregular dome, lit from the upper left.
  const lobes = 10 + Math.floor(random() * 7);
  let shade = '';
  let light = '';
  for (let i = 0; i < lobes; i++) {
    const a = (i / lobes) * Math.PI * 2 + random() * 0.5;
    const d = R * (0.35 + random() * 0.55);
    const lx = x + lean + Math.cos(a) * d * 1.15;
    const ly = crownY + Math.sin(a) * d * 0.8;
    const r = R * (0.32 + random() * 0.26);
    shade += circle(lx, ly, r);
    if (Math.cos(a) < 0.2 && Math.sin(a) < 0.3) light += circle(lx - r * 0.18, ly - r * 0.22, r * 0.72);
  }
  shade += circle(x + lean, crownY, R * 0.75);
  return { bark, shade, light };
}

export function nearPalm(x: number, y: number, h: number, random: () => number): NearTree {
  const bend = (random() - 0.5) * h * 0.45;
  const tx = x + bend;
  const ty = y - h;
  let bark = taper(x, y, h, h * 0.035, h * 0.022, bend);
  // Rings on the trunk.
  for (let i = 1; i < 14; i++) {
    const t = i / 14;
    const cx = x + bend * t * t;
    const cy = y - h * t;
    const w = h * (0.035 - 0.013 * t);
    bark += `M${f(cx - w)},${f(cy)}h${f(2 * w)}v${f(h * 0.004)}h${f(-2 * w)}Z`;
  }
  // Fronds: a curved spine with leaflets either side.
  let shade = '';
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
    let leaf = '';
    for (let j = 1; j < pts.length; j++) {
      const [px, py] = pts[j]!;
      const [qx, qy] = pts[j - 1]!;
      const nx = -(py - qy);
      const ny = px - qx;
      const k = (h * 0.05 * Math.sin((j / pts.length) * Math.PI)) / Math.max(1e-6, Math.hypot(nx, ny));
      leaf += poly([[qx, qy], [px + nx * k + (px - qx) * 0.6, py + ny * k + (py - qy) * 0.6 + h * 0.01], [px, py], [px - nx * k + (px - qx) * 0.6, py - ny * k + (py - qy) * 0.6 + h * 0.01]]);
    }
    if (Math.cos(a) < 0) light += leaf;
    else shade += leaf;
  }
  return { bark, shade, light };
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
  return { bark, shade: '', light: '' };
}
