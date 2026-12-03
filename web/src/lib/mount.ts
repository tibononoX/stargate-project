// What the gate stands on, so it doesn't float over the landscape: a stone platform with steps down to
// the ground (a ramp), or the planet's ground itself, the bottom of the ring buried in it. Both rest on
// a stretch of near ground, the planet's ground colour from the gate's foot to the bottom of the screen.
// Drawn around the gate's real position on the page (`GateBox`), in the scene's pixels.
import { seededRandom, type Biome, type Environment, type Rgb } from '@stargate/shared';
import { frontRidge, ridgeAt } from './landscape.ts';
import { broadleaf, circle, conifer, crystal, deadTree, ellipse, f, nearBroadleaf, nearConifer, nearDeadTree, nearPalm, palm, pebbles as pebbleCluster, poly, reeds, rock, rocks, spire, tuft, type NearTree } from './shapes.ts';
import type { LitSlot, Shape } from './scene.ts';

type LitSlotName = LitSlot;

export type GateBox = {
  /** Centre of the gate, px. */
  cx: number;
  /** Top of the gate art (800 × 800 viewBox), px. */
  top: number;
  /** Its width and height, px. */
  size: number;
};

export type MountGeometry = {
  /** The near ground, as a clip-path polygon (filled with the planet's ground colour). */
  ground: string;
  /** Platform, steps, rims, tufts, drawn in front of the gate's foot. */
  shapes: Shape[];
  /** What lies behind the ring's plane (the platform's top behind it), drawn behind the gate. */
  behind: Shape[];
  /** Drawn in front of the gate (both mounts hide the ring's foot). */
  inFront: boolean;
  /** The level where the ring meets it, px. */
  cut: number;
};

/** The bottom of the ring in the gate art: its outer radius is 378 of 800, centred at 398. */
export const RING_BOTTOM = 776 / 800;
/**
 * Where the ground or the platform's top cuts the gate, from its top, in gate sizes: 58 % of the
 * ring's radius below its centre (the owner's ruler, 2026-12-03), hiding the bottom fifth of the ring.
 */
export const GROUND_LINE = (398 + 0.58 * 378) / 800;

/** The ring's outer diameter, metres (the show's gate). */
export const RING_METRES = 6.7;

/**
 * The platform, in metres: a landing deep enough to step out of the gate, stairs at a comfortable rise and
 * going (about 17 cm by 30 cm), wide enough for a team abreast, and cheek walls along them.
 */
export const PLATFORM = { width: 7.6, height: 1.02, landing: 1.6, stairWidth: 4, rise: 0.17, tread: 0.3, wall: 0.35 };

/** Where the platform is seen from: a person's eyes (1.7 m above the ground), 12 m in front of the gate. */
export const VIEW = { eye: 1.7, distance: 12 };

/** Stone that suits the ground: sandstone on deserts, basalt on volcanic worlds... */
export const STONE: Record<Biome, string> = {
  desert: '#b59a6e',
  forest: '#8a877f',
  jungle: '#7f7f72',
  plains: '#8d8a82',
  ice: '#a9b4bf',
  beach: '#9a958a',
  volcanic: '#4a4440',
  rocky: '#857c70',
  crystal: '#857a92',
  swamp: '#6f6e62',
};

export function stonePalette(biome: Biome): { stone: Rgb; stoneTop: Rgb; stoneDark: Rgb } {
  const n = parseInt(STONE[biome].slice(1), 16);
  const stone = { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
  const k = (f: number): Rgb => ({ r: Math.min(255, stone.r * f), g: Math.min(255, stone.g * f), b: Math.min(255, stone.b * f) });
  return { stone, stoneTop: k(1.22), stoneDark: k(0.62) };
}

/** The near ground's edge at `x`, between its points. */
function edgeAt(edge: [number, number][], x: number): number {
  for (let i = 1; i < edge.length; i++) {
    const [x1, y1] = edge[i]!;
    const [x0, y0] = edge[i - 1]!;
    if (x <= x1) return y0 + ((y1 - y0) * (x - x0)) / (x1 - x0 || 1);
  }
  return edge[edge.length - 1]![1];
}

/**
 * The near ground's top edge: level at `crest` within `flat` of the gate (under the ring or the
 * platform), easing to `far` by `spread`, and rolling gently beyond, in the seed's own way.
 */
function groundEdge(width: number, gate: GateBox, far: number, crest: number, flat: number, spread: number, random: () => number, seed: number) {
  const roll = seededRandom(seed, 21);
  const [p1, p2, p3] = [roll() * 6.28, roll() * 6.28, roll() * 6.28];
  const amp = gate.size * (0.02 + roll() * 0.03);
  const points: [number, number][] = [];
  const step = Math.max(8, width / 80);
  for (let x = 0; x <= width + step; x += step) {
    const off = Math.max(0, Math.abs(x - gate.cx) - flat);
    const t = Math.min(1, off / (spread - flat));
    const bell = (Math.cos(Math.PI * t) + 1) / 2;
    const away = Math.min(1, off / (0.4 * gate.size));
    const rolling = amp * away * (0.55 * Math.sin(x / (0.9 * gate.size) + p1) + 0.3 * Math.sin(x / (0.41 * gate.size) + p2) + 0.15 * Math.sin(x / (0.17 * gate.size) + p3));
    points.push([Math.min(x, width), far - (far - crest) * bell + rolling + (random() - 0.5) * gate.size * 0.004]);
  }
  return points;
}

/**
 * What lies on the ground the gate stands on, from its edge to the bottom of the screen, nearer things
 * bigger: grass, flowers and bushes where plants grow, stones and pebbles, snow and ice, crystals, reeds
 * and puddles, shells and driftwood on a beach. `keepOut`: the platform's footprint (nothing grows on the stairs).
 */
function groundDetails(
  biome: Biome,
  edge: [number, number][],
  view: { width: number; height: number },
  s: number,
  density: number,
  random: () => number,
  keepOut: (x: number, y: number) => boolean,
): Shape[] {
  const k = s / 650;
  const places = (n: number) => {
    const out: { x: number; y: number; d: number }[] = [];
    for (let i = 0; i < Math.round(n * 1.8 * density * (view.width / 1920 + 0.4)); i++) {
      const x = random() * view.width;
      const top = edgeAt(edge, x);
      const t = Math.pow(random(), 1.3);
      const y = top + 4 + t * Math.max(0, view.height - top - 4);
      if (!keepOut(x, y)) out.push({ x, y, d: (0.7 + 2.3 * t) * k });
    }
    return out;
  };
  // Each kind is split between tones, so no two neighbours look alike.
  const tones = (items: string[], fills: LitSlotName[]) => fills.map((fill, t) => ({ d: items.filter((_, i) => i % fills.length === t).join(''), fill }));
  const stoneTones: LitSlotName[] = ['stone', 'stoneDark', 'f2'];
  const stones = (n: number, fill: LitSlotName) => tones(places(n).map((p) => rocks(p.x, p.y, 16 * p.d, 9 * p.d, random)), fill === 'stone' ? stoneTones : [fill, 'stoneDark']);
  const pebbles = (n: number, fill: LitSlotName) => tones(places(n).map((p) => pebbleCluster(p.x, p.y, 2.2 * p.d, random)), [fill, 'stone', 'stoneDark']);
  const grass = (n: number, fill: LitSlotName, h = 12) => tones(places(n).map((p) => tuft(p.x, p.y, h * p.d, random)), [fill, fill === 'f1' ? 'f0' : 'f1']);
  const clumps = (n: number, fill: LitSlotName) => ({
    d: places(n).map((p) => tuft(p.x - 6 * p.d, p.y, 10 * p.d, random) + tuft(p.x, p.y + p.d, 15 * p.d, random) + tuft(p.x + 6 * p.d, p.y, 9 * p.d, random)).join(''),
    fill,
  });
  const bushes = (n: number, fill: LitSlotName) => ({
    d: places(n).map((p) => circle(p.x - 6 * p.d, p.y - 5 * p.d, 7 * p.d) + circle(p.x + 5 * p.d, p.y - 6 * p.d, 8 * p.d) + circle(p.x, p.y - 11 * p.d, 8 * p.d)).join(''),
    fill,
  });
  const flowers = (n: number) => ({ d: places(n).map((p) => circle(p.x, p.y - 3 * p.d, 1.6 * p.d)).join(''), fill: 'f1' as const });
  const all = (...groups: (Shape | Shape[])[]): Shape[] => groups.flat().filter((sh) => sh.d.length > 0);
  switch (biome) {
    case 'forest':
      return all(bushes(8, 'f2'), stones(10, 'stone'), clumps(30, 'f0'), grass(60, 'f1'), flowers(14));
    case 'jungle':
      return all(bushes(14, 'f2'), clumps(36, 'f0'), grass(40, 'f1', 16), stones(6, 'stone'));
    case 'plains':
      return all(stones(8, 'stone'), clumps(26, 'f0'), grass(90, 'f1'), flowers(50));
    case 'swamp':
      return all(
        { d: places(10).map((p) => ellipse(p.x, p.y, 34 * p.d, 4 * p.d)).join(''), fill: 'water', opacity: 0.55 },
        { d: places(24).map((p) => reeds(p.x, p.y, 18 * p.d, random)).join(''), stroke: 'f0', width: 1.4 * k },
        grass(30, 'f1'),
      );
    case 'desert':
      return all(stones(12, 'stone'), pebbles(30, 'f2'), grass(10, 'f2', 9));
    case 'beach': {
      // Dry sand: shells, pebbles, dune grass in clumps, driftwood and dried seaweed left by the tide.
      const driftwood = places(3).map((p) => {
        const w = (40 + random() * 50) * p.d;
        const tilt = (random() - 0.5) * 6 * p.d;
        return `M${f(p.x - w / 2)},${f(p.y - tilt)}Q${f(p.x)},${f(p.y - 4 * p.d)} ${f(p.x + w / 2)},${f(p.y + tilt)}`;
      });
      const weed = places(8).map((p) => {
        const w = (12 + random() * 16) * p.d;
        return `M${f(p.x - w)},${f(p.y)}q${f(w / 2)},${f(-2 * p.d)} ${f(w)},0t${f(w)},0`;
      });
      return all(
        { d: driftwood.join(''), stroke: 'bark', width: 3.2 * k, opacity: 0.9 },
        { d: weed.join(''), stroke: 'f0', width: 1.4 * k, opacity: 0.7 },
        pebbles(14, 'f0'),
        clumps(18, 'f2'),
        grass(14, 'f2', 14),
        tones(places(30).map((p) => ellipse(p.x, p.y, 2.2 * p.d, 1.4 * p.d)), ['f1', 'stoneTop']),
      );
    }
    case 'ice':
      return all(
        { d: places(10).map((p) => ellipse(p.x, p.y, 30 * p.d, 4 * p.d)).join(''), fill: 'f1', opacity: 0.8 },
        { d: places(12).map((p) => rock(p.x, p.y, 14 * p.d, 9 * p.d, random)).join(''), fill: 'f2' },
        pebbles(14, 'f2'),
      );
    case 'volcanic':
      return all(stones(14, 'stone'), pebbles(40, 'stoneDark'));
    case 'rocky':
      return all(stones(18, 'stone'), pebbles(40, 'f2'), grass(14, 'f1', 9));
    case 'crystal':
      return all({ d: places(16).map((p) => crystal(p.x, p.y, 16 * p.d, (random() - 0.5) * 0.6)).join(''), fill: 'f0' }, pebbles(24, 'f2'));
  }
}

/**
 * How each biome surrounds its gate, by seed: the odds of a wall (tall trees all round, blocking the view
 * beyond), of a dense ring, of a few, and what stands there. The rest of the seeds leave the gate alone.
 */
const SURROUND: Record<Biome, { wall: number; dense: number; some: number; kind: 'conifer' | 'broadleaf' | 'jungle' | 'dead' | 'palm' | 'rock' | 'spire' | 'crystal' }> = {
  forest: { wall: 0.25, dense: 0.3, some: 0.25, kind: 'conifer' },
  jungle: { wall: 0.35, dense: 0.35, some: 0.2, kind: 'jungle' },
  plains: { wall: 0, dense: 0.12, some: 0.35, kind: 'broadleaf' },
  swamp: { wall: 0.15, dense: 0.3, some: 0.3, kind: 'dead' },
  beach: { wall: 0, dense: 0.25, some: 0.4, kind: 'palm' },
  rocky: { wall: 0.1, dense: 0.3, some: 0.3, kind: 'rock' },
  desert: { wall: 0, dense: 0.12, some: 0.3, kind: 'rock' },
  volcanic: { wall: 0.1, dense: 0.25, some: 0.3, kind: 'rock' },
  ice: { wall: 0.1, dense: 0.25, some: 0.3, kind: 'spire' },
  crystal: { wall: 0.2, dense: 0.3, some: 0.3, kind: 'crystal' },
};

export type Surround = 'wall' | 'dense' | 'some' | 'none';

/** What the seed puts around the gate. */
export function surroundOf(seed: number, biome: Biome): Surround {
  const rule = SURROUND[biome];
  const roll = seededRandom(seed, 40)();
  if (roll < rule.wall) return 'wall';
  if (roll < rule.wall + rule.dense) return 'dense';
  if (roll < rule.wall + rule.dense + rule.some) return 'some';
  return 'none';
}

/** How close a drawn path comes to a vertical line at `x` (its points are absolute "x,y" pairs). */
function nearestTo(d: string, x: number): number {
  let nearest = Infinity;
  for (const m of d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)) nearest = Math.min(nearest, Math.abs(Number(m[1]) - x));
  return nearest;
}

/** The slots of a tree at a distance (0 far, 1, 2 near) in one of two tints. */
const treeSlots = (band: number, tint: 'a' | 'b', pale = false) => ({
  bark: (pale ? `birch${band}` : `bark${band}`) as LitSlot,
  barkDark: `bark${band}d` as LitSlot,
  shade: `t${band}${tint}s` as LitSlot,
  dark: `t${band}${tint}d` as LitSlot,
  light: `t${band}${tint}l` as LitSlot,
});

/**
 * Trees (or boulders, spires, crystals) close to the gate, by seed: a wall of tall trees closing the view,
 * a dense ring, a few, or none. Behind the gate on the ground between the far hills and the ring; beside it
 * and in the foreground corners, never in front of the ring or on the platform. Nearer things are bigger,
 * darker and richer; farther ones lighter and hazier; two tints at each distance, so neighbours differ.
 * Everything is drawn far to near.
 */
function surroundings(
  input: { seed: number; environment: Environment; gate: GateBox; width: number; height: number; viewportWidth?: number },
  edge: [number, number][],
  view: { width: number; height: number },
  keepOut: (x: number, y: number) => boolean,
): { behind: Shape[]; front: Shape[] } {
  const { gate } = input;
  const s = gate.size;
  const rule = SURROUND[input.environment.biome];
  const mode = surroundOf(input.seed, input.environment.biome);
  if (mode === 'none') return { behind: [], front: [] };
  const wall = mode === 'wall';
  const amount = mode === 'some' ? 0.35 : 1;
  const random = seededRandom(input.seed, 41);
  // As many per gate width on every screen: a phone shows about one gate width, a wide screen three.
  const across = Math.min(1.3, Math.max(0.4, view.width / (3 * s)));
  const n = (count: number) => Math.round(count * amount * across * (0.5 + input.environment.detail));
  const ring = 0.52 * s; // keep the ring's width clear in front of it
  const horizon = (ridgeAt(frontRidge(input.seed, input.viewportWidth ?? input.width), 50) / 100) * input.height;
  const cut = gate.top + ((398 + 0.58 * 378) / 800) * s;

  const thing = (x: number, y: number, h: number): string => {
    switch (rule.kind) {
      case 'conifer':
        return random() < 0.8 ? conifer(x, y, h) : broadleaf(x, y, h * 0.8, random);
      case 'broadleaf':
        return broadleaf(x, y, h * 0.8, random);
      case 'jungle':
        return random() < 0.6 ? broadleaf(x, y, h, random) : palm(x, y, h, random() - 0.5);
      case 'dead':
        return deadTree(x, y, h, random);
      case 'palm':
        return palm(x, y, h * 0.9, random() - 0.5);
      case 'rock':
        return rock(x, y, h * 0.9, h * 0.45, random);
      case 'spire':
        return spire(x, y, h * 0.8, random);
      case 'crystal':
        return crystal(x, y, h * 0.7, (random() - 0.5) * 0.5);
    }
  };
  /** A tree big enough on screen to show its trunk, its shade and its light. */
  const nearTree = (x: number, y: number, h: number, fine: boolean): NearTree | null => {
    switch (rule.kind) {
      case 'conifer':
        return random() < 0.82 ? nearConifer(x, y, h, random, undefined, fine) : nearBroadleaf(x, y, h * 0.85, random, undefined, fine);
      case 'broadleaf':
        return nearBroadleaf(x, y, h * 0.85, random, undefined, fine);
      case 'jungle':
        return random() < 0.6 ? nearBroadleaf(x, y, h, random, random() < 0.5 ? 'oak' : 'bush', fine) : nearPalm(x, y, h, random);
      case 'dead':
        return nearDeadTree(x, y, h, random);
      case 'palm':
        return nearPalm(x, y, h * 0.9, random);
      default:
        return null;
    }
  };
  const BIG = 0.14 * s;
  const stroke = rule.kind === 'dead';
  const tall = ['conifer', 'broadleaf', 'jungle', 'dead', 'palm'].includes(rule.kind);
  const sized = (base: number) => (tall ? base : base * 0.35);
  const style = (slot: LitSlot): Partial<Shape> => (stroke ? { stroke: slot, width: Math.max(2, s * 0.008) } : { fill: slot });
  const palette: LitSlot[] = tall ? ['tree0', 'tree1'] : ['stone', 'stoneDark'];

  type Item = { y: number; depth: number; d: string; tree: NearTree | null; tint: 'a' | 'b' };
  type Spot = { x: number; y: number; h: number; depth: number };
  const place = ({ x, y, h, depth }: Spot, fine: boolean): Item => {
    const tree = h > BIG ? nearTree(x, y, h, fine) : null;
    return { y, depth, tree, tint: random() < 0.5 ? 'a' : 'b', d: tree ? '' : thing(x, y, h) };
  };

  // Behind the gate: from the near ground's horizon down to the ring's foot, bigger as they come nearer.
  // A wall fills it with tall trees, right behind the ring too.
  const behindSpots: Spot[] = [];
  for (let i = 0; i < n(wall ? 48 : 18); i++) {
    const x = random() * view.width;
    const t = wall ? Math.sqrt(random()) : random();
    const y = horizon + t * Math.max(0, cut - horizon - 4);
    if (!wall && Math.abs(x - gate.cx) < ring + 0.15 * s && (t > 0.4 || random() < 0.6)) continue; // the view through stays open
    const h = sized(s * (wall ? 0.6 + 1.3 * t : 0.25 + 0.45 * t) * (0.8 + random() * 0.4));
    behindSpots.push({ x, y, h, depth: 0.5 * t });
  }
  // Beside the gate and in the foreground: on the near ground, outside the ring's width, off the platform.
  const wanted = n(wall ? 22 : 14);
  const frontSpots: Spot[] = [];
  for (let i = 0; i < wanted * 3; i++) {
    const side = random() < 0.5 ? -1 : 1;
    const t = Math.pow(random(), 1.4);
    const h = sized(s * (wall ? 0.9 + 1.7 * t : 0.55 + 1.1 * t) * (0.8 + random() * 0.4));
    // Far enough from the centre that even its crown leaves the ring clear.
    const x = gate.cx + side * (ring + 0.06 * s + 0.32 * h * (tall ? 1 : 0.5) + random() * Math.max(0.15 * s, view.width / 2 - ring - 0.32 * h));
    if (x < -0.25 * s || x > view.width + 0.25 * s) continue;
    const top = edgeAt(edge, x);
    const y = top + 6 + t * Math.max(0, view.height - top - 6) * 0.9;
    if (keepOut(x, y)) continue;
    frontSpots.push({ x, y, h, depth: 0.5 + 0.5 * t });
  }
  // Leaf by leaf only for the biggest on screen, wherever they stand: drawing every tree that finely
  // would cost a lot, for leaves too small to see.
  // The biggest few in the foreground and behind the gate (fewer on a phone).
  // Seen through the ring counts double: it is where the eye goes.
  const seen = (p: Spot) => p.h * (Math.abs(p.x - gate.cx) < ring + 0.2 * p.h ? 2 : 1);
  const behindSizes = behindSpots.map(seen).sort((p, q) => q - p);
  const fineBehind = Math.max(0.6 * s, behindSizes[view.width < 700 ? 3 : 7] ?? 0);
  const fineFrom = Math.max(0.6 * s, frontSpots.slice(0, wanted * 2).map((p) => p.h).sort((p, q) => q - p)[view.width < 700 ? 4 : 8] ?? 0);
  const behind = behindSpots.map((p) => place(p, seen(p) >= fineBehind));
  const front: Item[] = [];
  for (const spot of frontSpots) {
    if (front.length >= wanted) break;
    const item = place(spot, spot.h >= fineFrom);
    // However wide its crown grew, it must leave the ring clear.
    const drawn = item.tree ? item.tree.bark + item.tree.deep + item.tree.shade + item.tree.light : item.d;
    if (nearestTo(drawn, gate.cx) < ring - 0.04 * s) continue;
    front.push(item);
  }
  const byDepth = (a: Item, b: Item) => a.y - b.y;
  behind.sort(byDepth);
  front.sort(byDepth);
  // A tree drawn as bark and its furrows, then foliage in shade, its shadowed pockets, then the lit leaves,
  // in its distance's colours.
  const layers = (item: Item): Shape[] => {
    if (!item.tree) return [{ d: item.d, ...style(palette[item.tint === 'a' ? 0 : 1]!) } as Shape];
    const band = item.depth < 0.34 ? 0 : item.depth < 0.67 ? 1 : 2;
    const slots = treeSlots(band, item.tint, item.tree.pale);
    return [
      { d: item.tree.bark, fill: slots.bark },
      { d: item.tree.barkDark, fill: slots.barkDark },
      { d: item.tree.deep, fill: slots.dark },
      { d: item.tree.shade, fill: slots.shade },
      { d: item.tree.dark, fill: slots.dark },
      { d: item.tree.light, fill: slots.light },
    ].filter((sh) => sh.d);
  };
  return { behind: behind.flatMap(layers), front: front.flatMap(layers) };
}

export function buildMount(input: { seed: number; environment: Environment; gate: GateBox; width: number; height: number; viewportWidth?: number; viewportHeight?: number }): MountGeometry {
  const { gate, width, height } = input;
  const view = { width: Math.min(width, input.viewportWidth ?? width), height: Math.min(height, input.viewportHeight ?? height) };
  const random = seededRandom(input.seed, 20);
  const s = gate.size;
  // Where the ground (or the platform's top) cuts the ring: the owner's ruler, the bottom fifth of the ring hidden.
  const cut = gate.top + GROUND_LINE * s;
  const shapes: Shape[] = [];
  const tufts = (points: [number, number][], every: number, h: number) =>
    points.filter((_, i) => i % every === 0).map(([x, y]) => tuft(x + (random() - 0.5) * 10, y + 1, h * (0.7 + random() * 0.6), random)).join('');
  const lush = !['volcanic', 'ice', 'crystal'].includes(input.environment.biome);

  if (input.environment.mount === 'buried') {
    // Level ground across the whole ring, easing down a little away from it.
    const edge = groundEdge(width, gate, cut + 0.06 * s, cut, 0.58 * s, 1.25 * s, random, input.seed);
    const ground = [...edge, [width, height], [0, height]] as [number, number][];
    // A darker rim of disturbed earth where the ring goes in, and grass or stones along it.
    const rim = edge.filter(([x]) => Math.abs(x - gate.cx) < 0.5 * s);
    shapes.push({ d: `M${rim.map(([x, y]) => `${f(x)},${f(y + 2)}`).join('L')}`, stroke: 'f2', width: Math.max(2, s * 0.006), opacity: 0.8 });
    const near = edge.filter(([x]) => Math.abs(x - gate.cx) < 0.9 * s);
    if (lush) shapes.push({ d: tufts(near, 1, s * 0.022), fill: 'f0' });
    else shapes.push({ d: near.filter((_, i) => i % 2 === 0).map(([x, y]) => poly([[x - 6, y + 3], [x - 3, y - 4], [x + 4, y - 3], [x + 7, y + 3]])).join(''), fill: 'f2' });
    // The ground itself: grass, stones, snow... from the edge down, under the rim and the crest's grass.
    shapes.unshift(...groundDetails(input.environment.biome, edge, view, s, input.environment.detail + 0.2, random, () => false));
    const around = surroundings(input, edge, view, () => false);
    return { ground: clip(ground), shapes: [...shapes, ...around.front], behind: around.behind, inFront: true, cut };
  }

  // A stone platform the ring is set into, built to human measures and seen as a person standing in front
  // of it would: true perspective from eye height. x across, h above the ground, z towards the viewer, metres.
  const m = (0.945 * s) / RING_METRES; // px per metre in the ring's plane
  const H = PLATFORM.height;
  const { eye, distance: D } = VIEW;
  const P = (x: number, h: number, z: number): [number, number] => {
    const k = D / (D - z);
    return [gate.cx + x * m * k, cut + m * D * ((eye - h) / (D - z) - (eye - H) / D)];
  };
  const quad = (a: [number, number], b: [number, number], c: [number, number], d: [number, number]) => poly([a, b, c, d]);
  const line = (a: [number, number], b: [number, number]) => `M${f(a[0])},${f(a[1])}L${f(b[0])},${f(b[1])}`;
  const { width: W, landing: L, stairWidth: Ws, rise: R, tread: T, wall: Wc } = PLATFORM;
  const steps = Math.round(H / R);
  const behind: Shape[] = [];

  // The top behind the ring (drawn behind the gate), then the landing in front of the event horizon.
  behind.push({ d: quad(P(-W / 2, H, -1.4), P(W / 2, H, -1.4), P(W / 2, H, 0), P(-W / 2, H, 0)), fill: 'stoneTop' });
  behind.push({ d: line(P(-W / 2, H, -1.4), P(W / 2, H, -1.4)), stroke: 'stoneDark', width: 1, opacity: 0.5 });
  shapes.push({ d: quad(P(-W / 2, H, 0), P(W / 2, H, 0), P(W / 2, H, L), P(-W / 2, H, L)), fill: 'stoneTop' });
  // Flagstones on the landing.
  let flags = line(P(-W / 2, H, L / 2), P(W / 2, H, L / 2));
  for (let x = -W / 2 + 0.95; x < W / 2; x += 0.95) flags += line(P(x, H, 0), P(x, H, L));
  shapes.push({ d: flags, stroke: 'stoneDark', width: 1, opacity: 0.35 });
  // A shadow line where the ring goes into the platform.
  shapes.push({ d: `M${f(gate.cx - 0.47 * s)},${f(cut + 1)}H${f(gate.cx + 0.47 * s)}`, stroke: 'stoneDark', width: Math.max(1.5, s * 0.004), opacity: 0.7 });

  // The front face, solid from the landing's edge down to the ground, in courses of blocks.
  shapes.push({ d: quad(P(-W / 2, H, L), P(W / 2, H, L), P(W / 2, 0, L), P(-W / 2, 0, L)), fill: 'stone' });
  const courses = 3;
  let joints = '';
  for (let c = 1; c < courses; c++) {
    const h = H - (H / courses) * c;
    joints += line(P(-W / 2, h, L), P(W / 2, h, L));
  }
  for (let c = 0; c < courses; c++) {
    const top = H - (H / courses) * c;
    for (let x = -W / 2 + (c % 2 ? 0.45 : 0.9); x < W / 2; x += 0.9) joints += line(P(x, top, L), P(x, top - H / courses, L));
  }
  shapes.push({ d: joints, stroke: 'stoneDark', width: 1, opacity: 0.45 });
  shapes.push({ d: line(P(-W / 2, H, L), P(W / 2, H, L)), stroke: 'stoneTop', width: Math.max(1.5, s * 0.003) });
  // A little shade along the foot of the face.
  shapes.push({ d: quad(P(-W / 2, 0.12, L), P(W / 2, 0.12, L), P(W / 2, 0, L), P(-W / 2, 0, L)), fill: 'stoneDark', opacity: 0.35 });

  // The stairs: risers and treads, from the landing down to the ground, nearest drawn last.
  const stairsFrom = shapes.length;
  for (let i = 0; i < steps; i++) {
    const z = L + i * T;
    const h = H - i * R;
    shapes.push({ d: quad(P(-Ws / 2, h, z), P(Ws / 2, h, z), P(Ws / 2, h - R, z), P(-Ws / 2, h - R, z)), fill: 'stone' });
    shapes.push({ d: line(P(-Ws / 2, h - 0.01, z), P(Ws / 2, h - 0.01, z)), stroke: 'stoneDark', width: 1.5, opacity: 0.55 });
    if (i < steps - 1) shapes.push({ d: quad(P(-Ws / 2, h - R, z), P(Ws / 2, h - R, z), P(Ws / 2, h - R, z + T), P(-Ws / 2, h - R, z + T)), fill: 'stoneTop' });
  }
  const end = L + steps * T;

  // Cheek walls on each side, sloping with the stairs, solid down to the ground. Their inner faces show
  // above the stairs (in perspective, from the middle), so they are drawn first, stepped like the stairs.
  for (const side of [-1, 1]) {
    const inner = (side * Ws) / 2;
    const outer = side * (Ws / 2 + Wc);
    const top0 = H + 0.12;
    const top1 = 0.3;
    const profile: [number, number][] = [P(inner, H, L)];
    for (let i = 0; i < steps; i++) profile.push(P(inner, H - (i + 1) * R, L + i * T), P(inner, H - (i + 1) * R, L + (i + 1) * T));
    shapes.splice(stairsFrom, 0, { d: poly([P(inner, top0, L), P(inner, top1, end), P(inner, 0, end), ...profile.reverse()]), fill: 'stoneDark' });
    shapes.push({ d: quad(P(inner, top0, L), P(outer, top0, L), P(outer, top1, end), P(inner, top1, end)), fill: 'stoneTop' });
    shapes.push({ d: quad(P(inner, top1, end), P(outer, top1, end), P(outer, 0, end), P(inner, 0, end)), fill: 'stone' });
    shapes.push({ d: line(P(inner, top0, L), P(inner, top1, end)), stroke: 'stoneDark', width: 1.2, opacity: 0.5 });
  }

  // The ground meets the platform's foot; the stairs come forward over it.
  const foot = P(0, 0, L)[1];
  const edge = groundEdge(width, gate, foot + 0.02 * s, foot, (W / 2) * m, (W / 2) * m + 0.5 * s, random, input.seed);
  const ground = [...edge, [width, height], [0, height]] as [number, number][];
  if (lush) {
    const besides = edge.filter(([x]) => Math.abs(x - gate.cx) > (W / 2) * m * 0.97 && Math.abs(x - gate.cx) < (W / 2) * m + 0.4 * s);
    shapes.push({ d: tufts(besides, 1, s * 0.026), fill: 'f0' });
    shapes.push({ d: tufts([-1, 1].map((side) => P(side * (Ws / 2 + Wc + 0.15), 0, end)), 1, s * 0.022), fill: 'f0' });
  }
  // The ground around and in front of the platform, but nothing on the platform or the stairs.
  const stairsBottom = P(0, 0, end)[1];
  const reach = (W / 2) * m * 1.03;
  shapes.push(...groundDetails(input.environment.biome, edge, view, s, input.environment.detail + 0.2, random, (x, y) => (Math.abs(x - gate.cx) < reach && y < stairsBottom + 4)));
  const around = surroundings(input, edge, view, (x, y) => Math.abs(x - gate.cx) < reach + 0.04 * s && y < stairsBottom + 0.05 * s);
  return { ground: clip(ground), shapes: [...shapes, ...around.front], behind: [...behind, ...around.behind], inFront: true, cut };
}

function clip(points: [number, number][]): string {
  return `polygon(${points.map(([x, y]) => `${f(x)}px ${f(y)}px`).join(', ')})`;
}
