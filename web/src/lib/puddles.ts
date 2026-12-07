// Puddles (the owner's request: believable, random shapes, filling as it rains, rare floods). The near ground has
// a gentle relief of its own, by seed: smooth hollows and rises of a few sizes, seen in perspective (smaller and
// flatter far away), rising towards its far edge and round the platform, where water does not stand. Rain fills it
// from the lowest hollows up: each puddle is the shape of its hollow at the water's level, irregular, changing as it
// grows, running into its neighbours. How much the ground holds in puddles depends on the planet (by seed, and
// its soil: sand drains, a swamp holds); a long downpour can go on to flood it (rare: shared weather.ts, `flood`).
// Pure, tested: the scene draws what these give (features/PlanetScene.tsx).
import { seededRandom, type Biome } from '@stargate/shared';
import type { Box } from './bounds.ts';

export type PuddleGround = {
  seed: number;
  biome: Biome;
  /** The near ground's top edge, px, left to right. */
  edge: [number, number][];
  /** Where water never lies (the platform and its stairs), or null. */
  keepOut: { cx: number; halfWidth: number; bottom: number } | null;
  /** What is on screen, px (the ground is drawn across it). */
  view: { width: number; height: number };
  /** The gate's size, px. */
  s: number;
  /** The share of it always under water, where its biome has none of its own (an ice cave's meltwater). */
  standing?: number;
};

export type PuddleField = {
  cols: number;
  rows: number;
  x0: number;
  y0: number;
  dx: number;
  dy: number;
  /** The ground's height at each point of the grid, row by row (lower fills first; Infinity: never wet). */
  height: Float32Array;
  /** The heights that can be wet, lowest first: the water level that covers a share of the ground. */
  sorted: Float32Array;
  /** The share of the near ground its puddles cover when they are full (by seed and soil, before any flood). */
  capacity: number;
  /** The share under water even in dry weather: a marsh's still water (0 elsewhere). */
  standing: number;
  /** Grid points in a fixed random order, for where rain rings the water. */
  order: Uint32Array;
  /** px across a ground unit at a height on the screen (1 at the near ground's far edge), for sizing what lies there. */
  scaleAt: (y: number) => number;
  /** How flat a circle on the ground looks at a height (its height over its width). */
  flatAt: (y: number) => number;
};

/** The share of the near ground a flood covers at its worst. */
export const FLOOD_COVER = 0.88;

/** Wet ground that keeps water in its lowest hollows even when it has not rained: marshes. */
export const STANDING_WATER: readonly Biome[] = ['swamp', 'lantern'];

/** How much more of the ground the puddles can hold than average, by soil. */
const SOIL: Partial<Record<Biome, number>> = { desert: 0.45, beach: 0.5, savanna: 0.6, rocky: 0.8, swamp: 1.7, jungle: 1.2, lantern: 1.25, fungal: 1.2 };

/** Smooth gradient noise (Perlin's), its lattice shuffled by the seed. About -0.7 to 0.7. */
function gradientNoise(seed: number): (x: number, y: number) => number {
  const random = seededRandom(seed, 91);
  const p = Array.from({ length: 256 }, (_, i) => i);
  for (let i = 255; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [p[i], p[j]] = [p[j]!, p[i]!];
  }
  const perm = new Uint8Array(512);
  for (let i = 0; i < 512; i++) perm[i] = p[i & 255]!;
  const GX = [1, -1, 0, 0, 0.7071, -0.7071, 0.7071, -0.7071];
  const GY = [0, 0, 1, -1, 0.7071, 0.7071, -0.7071, -0.7071];
  const g = (h: number, x: number, y: number) => GX[h & 7]! * x + GY[h & 7]! * y;
  const fade = (t: number) => t * t * t * (t * (t * 6 - 15) + 10);
  return (x, y) => {
    const xi = Math.floor(x);
    const yi = Math.floor(y);
    const xf = x - xi;
    const yf = y - yi;
    const X = xi & 255;
    const Y = yi & 255;
    const u = fade(xf);
    const v = fade(yf);
    const aa = perm[X + perm[Y]!]!;
    const ba = perm[X + 1 + perm[Y]!]!;
    const ab = perm[X + perm[Y + 1]!]!;
    const bb = perm[X + 1 + perm[Y + 1]!]!;
    const top = g(aa, xf, yf) + u * (g(ba, xf - 1, yf) - g(aa, xf, yf));
    const bottom = g(ab, xf, yf - 1) + u * (g(bb, xf - 1, yf - 1) - g(ab, xf, yf - 1));
    return top + v * (bottom - top);
  };
}

function edgeAt(edge: [number, number][], x: number): number {
  for (let i = 1; i < edge.length; i++) {
    const [x1, y1] = edge[i]!;
    const [x0, y0] = edge[i - 1]!;
    if (x <= x1) return y0 + ((y1 - y0) * (x - x0)) / (x1 - x0 || 1);
  }
  return edge[edge.length - 1]![1];
}

/**
 * The near ground's relief, sampled on a grid over the screen (6 px across, 2.5 down: puddles are flat). In
 * ground units (one px at the near ground's far edge): x across, z away from the eye. Seen from eye height, as the
 * old puddles were: from its far edge to the bottom of the screen, a puddle gets about 2.2 times as wide and goes
 * from very flat (8 % as tall as wide) to 28 %.
 */
/** The ground's traits, by seed: its hollows' size and shape, how ragged, how rolling, how much it holds. */
function traitsOf(seed: number, biome: Biome) {
  const traits = seededRandom(seed, 92);
  const size = 0.15 + 0.12 * traits(); // the hollows' size, of the gate's
  const stretch = 0.65 + 0.7 * traits(); // wider than deep, or the other way
  const rough = 0.1 + 0.14 * traits(); // how ragged their shores are
  const broad = 0.35 + 0.35 * traits(); // how much the ground as a whole tilts and rolls
  const capacity = (0.025 + 0.11 * traits()) * (SOIL[biome] ?? 1);
  // A marsh's still water, the share of its ground under water in dry weather (drawn last: nothing else moves).
  const still = traits();
  const standing = STANDING_WATER.includes(biome) ? 0.035 + 0.05 * still : 0;
  return { size, stretch, rough, broad, capacity, standing };
}

/** The share of the near ground a planet's full puddles cover (by seed and soil), before any flood. */
export const puddleCapacity = (seed: number, biome: Biome) => traitsOf(seed, biome).capacity;
/** The share of a marsh's near ground under still water in dry weather (0 elsewhere). */
export const puddleStanding = (seed: number, biome: Biome) => traitsOf(seed, biome).standing;

export function puddleField(g: PuddleGround): PuddleField {
  const { view } = g;
  const t = traitsOf(g.seed, g.biome);
  const size = g.s * t.size; // ground units
  const { stretch, rough, broad, capacity, standing } = t;
  const noise = gradientNoise(g.seed);
  const f = 1 / size;
  const top = Math.min(...g.edge.map(([, y]) => y));
  const depth = Math.max(1, view.height - top);
  const near = (y: number) => Math.min(1, Math.max(0, (y - top) / depth));
  const scaleAt = (y: number) => 1 + 1.2 * near(y);
  const flatAt = (y: number) => 0.08 + 0.2 * near(y);

  const dx = 6;
  const dy = 2.5;
  const x0 = -dx;
  const y0 = top - dy;
  const cols = Math.ceil((view.width + 2 * dx) / dx) + 2;
  const rows = Math.max(3, Math.ceil((view.height - y0) / dy) + 2);
  const height = new Float32Array(cols * rows).fill(Infinity);
  const wet: number[] = [];
  const keep = g.keepOut;
  // How far away each row is, in ground units: a px down the screen is 1 / (scale × flatness) of them.
  let Z = 0;
  for (let j = 1; j < rows - 1; j++) {
    const y = y0 + j * dy;
    Z -= dy / (scaleAt(y) * flatAt(y));
    if (y > view.height) continue;
    const m = scaleAt(y);
    for (let i = 1; i < cols - 1; i++) {
      const x = x0 + i * dx;
      const e = edgeAt(g.edge, x);
      if (y <= e) continue;
      if (keep && Math.abs(x - keep.cx) < keep.halfWidth && y < keep.bottom) continue;
      const X = ((x - view.width / 2) / m) * f * stretch;
      const z = Z * f;
      let h = 0.6 * noise(X, z) + rough * noise(2.1 * X + 17.3, 2.1 * z + 5.1) + 0.35 * rough * noise(4.3 * X + 41.7, 4.3 * z + 23.9) + broad * noise(0.23 * X + 71.1, 0.23 * z + 3.7);
      // Rising towards the far edge of the near ground (its first stretch below the edge) and round the platform:
      // water stands there last, and its shores there are as irregular as anywhere.
      const band = Math.max(6, 0.08 * (view.height - e));
      if (y - e < band) h += 1.6 * (1 - (y - e) / band) ** 2;
      if (keep) {
        const margin = 0.05 * g.s * scaleAt(y);
        const out = Math.max(Math.abs(x - keep.cx) - keep.halfWidth, y - keep.bottom, 0);
        if (Math.abs(x - keep.cx) < keep.halfWidth + margin && y < keep.bottom + margin && out < margin) h += 1.6 * (1 - out / margin) ** 2;
      }
      height[j * cols + i] = h;
      wet.push(h);
    }
  }
  const sorted = Float32Array.from(wet).sort();
  // A fixed random order of the grid's points (at most a few thousand), for the rain's rings.
  const pick = seededRandom(g.seed, 93);
  const order = Uint32Array.from({ length: Math.min(4000, cols * rows) }, () => Math.floor(pick() * cols * rows));
  return { cols, rows, x0, y0, dx, dy, height, sorted, capacity, standing: Math.max(standing, g.standing ?? 0), order, scaleAt, flatAt };
}

/**
 * The share of the near ground under water: a marsh's still water, the puddles over it (0 to 1: of the
 * planet's capacity), then a flood (0 to 1).
 */
export function puddleCover(field: PuddleField, puddles: number, flood: number): number {
  const p = field.standing + Math.min(1, Math.max(0, puddles)) * field.capacity;
  return Math.min(FLOOD_COVER, p + Math.min(1, Math.max(0, flood)) * Math.max(0, FLOOD_COVER - p));
}

/** The water's level that covers that share of the ground (lowest first), or -Infinity for none. */
export function levelFor(field: PuddleField, cover: number): number {
  const n = field.sorted.length;
  if (cover <= 0 || n === 0) return -Infinity;
  return field.sorted[Math.min(n - 1, Math.floor(cover * n))]!;
}

/** Whether water at that level covers the ground at a place of the screen, px. */
export function underWater(field: PuddleField, level: number, x: number, y: number): boolean {
  const i = Math.round((x - field.x0) / field.dx);
  const j = Math.round((y - field.y0) / field.dy);
  return i >= 0 && j >= 0 && i < field.cols && j < field.rows && field.height[j * field.cols + i]! < level;
}

/** Closed outlines of the ground below `level`, as flat lists of points (marching squares on the grid). */
export function outlines(field: PuddleField, level: number): number[][] {
  const { cols, rows, height, x0, y0, dx, dy } = field;
  const at = (i: number, j: number) => height[j * cols + i]!;
  const points = new Map<number, [number, number]>();
  const links = new Map<number, number[]>();
  // An edge of the grid: from point (i, j) right (0) or down (1); its crossing, where the level falls on it.
  const edge = (i: number, j: number, down: 0 | 1) => {
    const id = (j * cols + i) * 2 + down;
    if (!points.has(id)) {
      const a = at(i, j);
      const b = down ? at(i, j + 1) : at(i + 1, j);
      const t = Number.isFinite(a) && Number.isFinite(b) ? Math.min(1, Math.max(0, (level - a) / (b - a || 1e-9))) : 0.5;
      points.set(id, down ? [x0 + i * dx, y0 + (j + t) * dy] : [x0 + (i + t) * dx, y0 + j * dy]);
    }
    return id;
  };
  const link = (a: number, b: number) => {
    (links.get(a) ?? links.set(a, []).get(a)!).push(b);
    (links.get(b) ?? links.set(b, []).get(b)!).push(a);
  };
  for (let j = 0; j < rows - 1; j++) {
    for (let i = 0; i < cols - 1; i++) {
      const tl = at(i, j) < level;
      const tr = at(i + 1, j) < level;
      const br = at(i + 1, j + 1) < level;
      const bl = at(i, j + 1) < level;
      const code = (tl ? 8 : 0) | (tr ? 4 : 0) | (br ? 2 : 0) | (bl ? 1 : 0);
      if (code === 0 || code === 15) continue;
      const T = () => edge(i, j, 0);
      const R = () => edge(i + 1, j, 1);
      const B = () => edge(i, j + 1, 0);
      const L = () => edge(i, j, 1);
      const centre = () => {
        const vs = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)].filter(Number.isFinite);
        return vs.reduce((a, b) => a + b, 0) / (vs.length || 1) < level;
      };
      switch (code) {
        case 1: case 14: link(L(), B()); break;
        case 2: case 13: link(B(), R()); break;
        case 3: case 12: link(L(), R()); break;
        case 4: case 11: link(T(), R()); break;
        case 6: case 9: link(T(), B()); break;
        case 7: case 8: link(L(), T()); break;
        case 5:
          if (centre()) { link(L(), T()); link(B(), R()); } else { link(T(), R()); link(L(), B()); }
          break;
        case 10:
          if (centre()) { link(T(), R()); link(L(), B()); } else { link(L(), T()); link(B(), R()); }
          break;
      }
    }
  }
  const loops: number[][] = [];
  const seen = new Set<number>();
  for (const start of links.keys()) {
    if (seen.has(start)) continue;
    const loop: number[] = [];
    let prev = -1;
    let cur = start;
    while (!seen.has(cur)) {
      seen.add(cur);
      const [x, y] = points.get(cur)!;
      loop.push(x, y);
      const next = links.get(cur)!.find((n) => n !== prev && !seen.has(n));
      if (next === undefined) break;
      prev = cur;
      cur = next;
    }
    // Too small to read as water (or as an island in it): left out.
    if (loop.length < 8) continue;
    let minX = Infinity;
    let maxX = -Infinity;
    let minY = Infinity;
    let maxY = -Infinity;
    for (let k = 0; k < loop.length; k += 2) {
      minX = Math.min(minX, loop[k]!);
      maxX = Math.max(maxX, loop[k]!);
      minY = Math.min(minY, loop[k + 1]!);
      maxY = Math.max(maxY, loop[k + 1]!);
    }
    if (maxX - minX >= 16 && maxY - minY >= 3) loops.push(loop);
  }
  return loops;
}

const f1 = (n: number) => Math.round(n * 10) / 10;

/** Outlines as one SVG path, softened (quadratic curves through the edges' midpoints); drawn even-odd. */
export function outlinePath(loops: number[][]): string {
  let d = '';
  for (const p of loops) {
    const n = p.length / 2;
    const mid = (a: number, b: number) => `${f1((p[2 * a]! + p[2 * b]!) / 2)},${f1((p[2 * a + 1]! + p[2 * b + 1]!) / 2)}`;
    d += `M${mid(n - 1, 0)}`;
    for (let k = 0; k < n; k++) d += `Q${f1(p[2 * k]!)},${f1(p[2 * k + 1]!)} ${mid(k, (k + 1) % n)}`;
    d += 'Z';
  }
  return d;
}

/** Where rain rings the water: up to `count` points well inside it, apart, sized by how near they are (px). */
export function ringSpots(field: PuddleField, level: number, count: number): { x: number; y: number; rx: number; ry: number }[] {
  const out: { x: number; y: number; rx: number; ry: number }[] = [];
  if (!Number.isFinite(level)) return out;
  // Well inside: below the level by a little (not on the shore).
  const inside = level - 0.04;
  for (const k of field.order) {
    if (out.length >= count) break;
    if (!(field.height[k]! < inside)) continue;
    const x = field.x0 + (k % field.cols) * field.dx;
    const y = field.y0 + Math.floor(k / field.cols) * field.dy;
    const m = field.scaleAt(y);
    if (out.some((r) => Math.abs(r.x - x) < 40 * m && Math.abs(r.y - y) < 12 * m)) continue;
    const rx = Math.min(22, Math.max(4, 10 * m));
    out.push({ x, y, rx, ry: Math.max(1.5, rx * field.flatAt(y) * 1.6) });
  }
  return out;
}

/** The box the outlines lie in (null for none), grown by `by` px. */
export function outlineBox(loops: number[][], by = 2): Box | null {
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const p of loops)
    for (let k = 0; k < p.length; k += 2) {
      minX = Math.min(minX, p[k]!);
      maxX = Math.max(maxX, p[k]!);
      minY = Math.min(minY, p[k + 1]!);
      maxY = Math.max(maxY, p[k + 1]!);
    }
  if (minX > maxX) return null;
  const x = Math.floor(minX - by);
  const y = Math.floor(minY - by);
  return { x, y, w: Math.ceil(maxX + by) - x, h: Math.ceil(maxY + by) - y };
}
