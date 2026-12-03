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

/**
 * A tree near the viewer, in layers drawn in this order: bark, bark furrows (`barkDark`), the crown's dark
 * inside (`deep`, seen through the gaps in the foliage), foliage in shade, dark details over it (`dark`:
 * shadows under tiers, midribs), foliage in light. Both deep and dark take the darkest foliage colour.
 * `pale`: white bark (birch).
 */
export type NearTree = { bark: string; barkDark: string; deep: string; shade: string; dark: string; light: string; pale?: boolean };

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
  return `M${r(x)},${r(y)}Q${r(mx + nx)},${r(my + ny)} ${r(x + c * l)},${r(y + sn * l)}Q${r(mx - nx)},${r(my - ny)} ${r(x)},${r(y)}Z`;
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
  return { bark, barkDark, deep, shade, dark, light };
}

export type BroadleafKind = 'oak' | 'poplar' | 'birch' | 'bush';

/** A broadleaf tree up close: oak wide and round, poplar a tall column, birch slender and airy, or a bush. */
export function nearBroadleaf(x: number, y: number, h: number, random: () => number, kind?: BroadleafKind, detailed = true): NearTree {
  const type: BroadleafKind = kind ?? (['oak', 'oak', 'poplar', 'birch', 'bush'] as const)[Math.floor(random() * 5)]!;
  const tall = type === 'bush' ? h * 0.45 : h;
  const lean = (random() - 0.5) * tall * 0.07;
  const rx = tall * { oak: 0.36, poplar: 0.16, birch: 0.24, bush: 0.55 }[type] * (0.85 + random() * 0.3);
  const ry = tall * { oak: 0.3, poplar: 0.42, birch: 0.3, bush: 0.42 }[type] * (0.85 + random() * 0.3);
  const crownY = y - tall + ry * (type === 'poplar' ? 1.05 : 1.15);
  const trunkW = tall * { oak: 0.05, poplar: 0.03, birch: 0.022, bush: 0.02 }[type];
  const trunkH = y - crownY + ry * 0.2;
  let bark = type === 'bush' ? '' : taper(x, y, trunkH, trunkW, trunkW * 0.5, lean);
  let barkDark = '';
  if (type === 'birch') barkDark = birchMarks(x, y, trunkH, trunkW, trunkW * 0.5, lean, random);
  else if (type !== 'bush' && trunkW > 3) barkDark = furrows(x, y, trunkH, trunkW, trunkW * 0.5, lean, random, trunkW > 10 ? 5 : 3);
  const limbs = type === 'bush' ? 0 : type === 'poplar' ? 1 : 2 + Math.floor(random() * 3);
  for (let i = 0; i < limbs; i++) {
    const side = i % 2 ? 1 : -1;
    const sx = x + lean * 0.7;
    const sy = crownY + ry * (0.3 + random() * 0.4);
    const ex = sx + side * rx * (0.35 + random() * 0.4);
    const ey = crownY - ry * (0.05 + random() * 0.35);
    const w = trunkW * 0.35;
    bark += `M${f(sx - w)},${f(sy)}Q${f((sx + ex) / 2 - w)},${f((sy + ey) / 2 + ry * 0.1)} ${f(ex)},${f(ey)}Q${f((sx + ex) / 2 + w)},${f((sy + ey) / 2 + ry * 0.1)} ${f(sx + w)},${f(sy)}Z`;
  }
  const lobes = Math.round(({ oak: 14, poplar: 12, birch: 10, bush: 9 }[type] + Math.floor(random() * 6)) * (detailed && tall * 0.03 > 3 ? 1.4 : 1));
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
      r: Math.min(rx, ry) * (type === 'birch' ? 0.3 + random() * 0.25 : 0.38 + random() * 0.3),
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
  return { bark, barkDark, deep, shade, dark: '', light, pale: type === 'birch' };
}

const ellipseShape = (x: number, y: number, rx: number, ry: number) => `M${f(x - rx)},${f(y)}a${f(rx)},${f(ry)} 0 1,0 ${f(2 * rx)},0a${f(rx)},${f(ry)} 0 1,0 ${f(-2 * rx)},0Z`;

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
      blade += poly([[qx, qy], [px + nx * k + (px - qx) * 0.6, py + ny * k + (py - qy) * 0.6 + h * 0.01], [px, py], [px - nx * k + (px - qx) * 0.6, py - ny * k + (py - qy) * 0.6 + h * 0.01]]);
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
  return { bark, barkDark, deep: '', shade, dark, light };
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
  return { bark, barkDark: '', deep: '', shade: '', dark: '', light: '' };
}
