// What a biome draws on a planet's hills: far features behind them (peaks, mesas, a volcano, a pyramid),
// details along the hill ridge (trees, dunes, spires, crystals...) and on the ground (grass, rocks,
// waves, lava cracks...), clouds, stars, weather. All of it from the seed, so a planet always looks the
// same, and from its own stream of random numbers, so the hills themselves don't change.
// Shapes name a palette slot rather than a colour: the scene lights the palette for the time of day.
import { averageColor, normalizedGases, plantColor, seededRandom, type Biome, type Environment, type Rgb } from '@stargate/shared';

export { plantColor };
import { frontRidge, midRidge, ridgeAt, type HillPoint } from './landscape.ts';
import { stonePalette } from './mount.ts';
import { broadleaf, circle, cloudPath, conifer, crystal, deadTree, ellipse, f, fern, mound, palm, pebbles as pebbleCluster, poly, reeds, rock, spire, tuft } from './shapes.ts';

/** Lit by the day (multiplied by the light; the hill ones also veiled by the far air). */
export type LitSlot = 'far' | 'farSnow' | 'm0' | 'm1' | 'm2' | 'f0' | 'f1' | 'f2' | 'water' | 'stone' | 'stoneTop' | 'stoneDark' | 'tree0' | 'tree1' | 'bark' | `bark${0 | 1 | 2}` | `bark${0 | 1 | 2}d` | `birch${0 | 1 | 2}` | `t${0 | 1 | 2}${'a' | 'b'}${'s' | 'd' | 'l'}`;
/** Their own light: shown more at night. */
export type GlowSlot = 'lava' | 'crystal' | 'ember' | 'firefly' | 'spore';

export type Shape = {
  d: string;
  fill?: LitSlot | GlowSlot;
  stroke?: LitSlot | GlowSlot;
  width?: number;
  opacity?: number;
  /** A CSS class for an animation (lava pulse, wave shimmer). */
  className?: string;
};

export type Cloud = { d: string; x: number; y: number; scale: number; duration: number; delay: number; opacity: number };
export type Particle = { kind: 'snow' | 'rain' | 'ember' | 'ash' | 'dust' | 'spore' | 'firefly'; x: number; y: number; size: number; duration: number; delay: number; drift: number };

export type SceneGeometry = {
  far: Shape[];
  details: Shape[];
  glow: Shape[];
  clouds: Cloud[];
  particles: Particle[];
  /** One path of tiny dots per brightness, around the pole. */
  stars: { dim: string; bright: string; pole: { x: number; y: number } };
  aurora: { color: string } | null;
  /** The unlit colours of the lit slots. */
  palette: Record<LitSlot, Rgb>;
  /** The y of the horizon (the far hills' mean ridge), px. */
  horizon: number;
  /** A beach's sea: flat from the horizon (y, px) down, drawn as the middle layer in place of the hills. */
  sea: { y: number } | null;
};

export type SceneInput = {
  seed: number;
  environment: Environment;
  colors: { front: string; mid: string; sky: string };
  /** The landscape box (≥ 1920 × 1080, like the old layers). */
  width: number;
  height: number;
  /** What the player sees of it (the hills scale on narrow screens). */
  viewportWidth: number;
  viewportHeight: number;
  /** Surface temperature, °C: snow or rain. */
  temperature: number;
};

const hex = (value: string): Rgb => {
  const n = parseInt(value.slice(1), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};
const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const shade = (a: Rgb, k: number): Rgb => ({ r: Math.min(255, a.r * k), g: Math.min(255, a.g * k), b: Math.min(255, a.b * k) });
// ------------------------------------------------------------------------------------------ biomes

type Place = { x: number; y: number };

/** Positions along a ridge, `count` of them, roughly evenly spread with jitter. */
function along(points: HillPoint[], box: { width: number; height: number; visible: number }, count: number, random: () => number, below = 0): Place[] {
  const out: Place[] = [];
  for (let i = 0; i < count; i++) {
    const x = ((i + 0.15 + random() * 0.7) / count) * box.visible;
    const y = (ridgeAt(points, (x / box.width) * 100) / 100) * box.height + below * random();
    out.push({ x, y });
  }
  return out;
}

const BIOME_COLORS: Record<Biome, { m: string[]; f: string[] }> = {
  desert: { m: ['#e3c58e', '#b48a55', '#7b6a44'], f: ['#8f6f4a', '#c9a46c', '#6f6440'] },
  forest: { m: ['#2f4a2a', '#3d5a33', '#4a3a28'], f: ['#3b5a2e', '#5a7a3a', '#6b6258'] },
  jungle: { m: ['#24502a', '#2f6a2e', '#4a3a24'], f: ['#2f6a2e', '#3f7f34', '#5a5040'] },
  plains: { m: ['#4a6a30', '#5f7f3a', '#5a4630'], f: ['#6b8a3a', '#d8c86a', '#7a6e5e'] },
  ice: { m: ['#dfeaf4', '#b9cfe2', '#f6f9fc'], f: ['#f4f8fb', '#cfe0ee', '#a9c3da'] },
  beach: { m: ['#2f5a2a', '#6b5a3a', '#e6d6a8'], f: ['#a8916a', '#f6f2e6', '#7f8a4a'] },
  volcanic: { m: ['#2a2522', '#3a302a', '#4a3e36'], f: ['#2a2522', '#4a3e36', '#615048'] },
  rocky: { m: ['#6d645a', '#857a6c', '#544c44'], f: ['#6d645a', '#8f8476', '#4c463f'] },
  crystal: { m: ['#b58cff', '#8f6ae0', '#5a4a7a'], f: ['#c9a8ff', '#7a5ac8', '#5a4a6a'] },
  swamp: { m: ['#3b3a2c', '#4c4a32', '#2c3326'], f: ['#6b6a3c', '#3e4a3a', '#4a4632'] },
};

/** Builds everything a planet's biome draws, for one box size. Deterministic. */
/**
 * Tree colours by distance and tint: far trees lighter and greyer (the air between), near ones darker and
 * richer; tint b leans towards olive, so trees side by side differ. Highlights are the shade, brighter;
 * pockets inside the foliage and bark furrows darker; birch bark white.
 */
function treePalette(leaf: Rgb, bark: Rgb): Partial<Record<LitSlot, Rgb>> {
  const air = hex('#9fb0bf');
  const out: Partial<Record<LitSlot, Rgb>> = {};
  const tints = { a: leaf, b: mix(leaf, hex('#5d6431'), 0.3) };
  const bands = [
    (c: Rgb) => shade(mix(c, air, 0.32), 1.12),
    (c: Rgb) => c,
    (c: Rgb) => shade(c, 0.72),
  ];
  bands.forEach((band, i) => {
    out[`bark${i}` as LitSlot] = band(bark);
    out[`bark${i}d` as LitSlot] = band(shade(bark, 0.55));
    out[`birch${i}` as LitSlot] = band(hex('#d9d4c6'));
    for (const [tint, c] of Object.entries(tints) as ['a' | 'b', Rgb][]) {
      const body = band(c);
      out[`t${i}${tint}s` as LitSlot] = body;
      out[`t${i}${tint}d` as LitSlot] = shade(body, 0.66);
      out[`t${i}${tint}l` as LitSlot] = shade(body, 1.32);
    }
  });
  return out;
}

export function buildScene(input: SceneInput): SceneGeometry {
  const { seed, environment: env } = input;
  const random = seededRandom(seed, 10);
  const scale = input.viewportWidth > 650 ? 1 : input.viewportWidth / 638;
  const visible = Math.min(input.width, input.viewportWidth);
  const box = { width: input.width, height: input.height, visible };
  const mid = midRidge(seed, input.viewportWidth);
  const front = frontRidge(seed, input.viewportWidth);
  const horizon = ((mid.reduce((sum, p) => sum + p.y, 0) / mid.length) / 100) * input.height;
  /** The lowest point of the far hills' ridge, px. */
  const deepest = (Math.max(...mid.map((p) => p.y)) / 100) * input.height;
  const density = env.detail;
  const perScreen = (n: number) => Math.round(n * density * (visible / 1920) * (0.5 + 0.5 * scale));

  const midColor = averageColor(input.colors.mid);
  const frontColor = averageColor(input.colors.front);
  const base = BIOME_COLORS[env.biome];
  const plants = plantColor(env.star.temperature);
  const leafy = ['forest', 'jungle', 'plains', 'swamp'].includes(env.biome);
  const slot = (c: string, layer: Rgb, k: number) => {
    const color = leafy && c.startsWith('#') && hex(c).g > hex(c).r ? mix(hex(c), plants, 0.55) : hex(c);
    return shade(mix(color, layer, 0.3), k);
  };
  const palette: Record<LitSlot, Rgb> = {
    far: shade(mix(midColor, hex('#8090a0'), 0.35), 0.9),
    farSnow: hex('#f2f6fa'),
    m0: slot(base.m[0]!, midColor, 0.9),
    m1: slot(base.m[1]!, midColor, 1),
    m2: slot(base.m[2]!, midColor, 0.85),
    f0: slot(base.f[0]!, frontColor, 0.95),
    f1: slot(base.f[1]!, frontColor, 1.05),
    f2: slot(base.f[2]!, frontColor, 0.9),
    water: mix(frontColor, hex('#ffffff'), 0.35),
    ...stonePalette(env.biome),
    // The trees near the gate: the far trees' colours, not veiled by the air.
    tree0: slot(base.m[0]!, midColor, 0.8),
    tree1: slot(base.m[1]!, midColor, 1.05),
    bark: shade(mix(hex('#4a3828'), midColor, 0.12), 1),
    ...treePalette(slot(base.m[0]!, midColor, 0.85), shade(mix(hex('#4a3828'), midColor, 0.12), 1)),
  } as Record<LitSlot, Rgb>;

  const far: Shape[] = [];
  const details: Shape[] = [];
  const glow: Shape[] = [];
  const particles: Particle[] = [];
  const k = scale;

  // Far features, standing on the horizon behind the far hills.
  const farFeature = (kind: 'peaks' | 'mesa' | 'volcano' | 'pyramid' | 'isles') => {
    const cx = visible * (0.12 + random() * 0.76);
    const baseY = horizon + 30 * k;
    // Their feet go down below the lowest point of the far hills, which hide them: nothing floats.
    const foot = deepest + 40 * k;
    if (kind === 'isles') {
      // Islands or a headland on the sea's horizon: low humps whose feet the sea hides.
      const count = 1 + Math.floor(random() * 3);
      for (let i = 0; i < count; i++) {
        const w = (90 + random() * 320) * k;
        const h = (10 + random() * 38) * k;
        const x = i === 0 ? cx : random() * visible;
        const sea = horizon + 3 * k;
        const pts: [number, number][] = [[x - w / 2, sea]];
        for (let j = 1; j < 8; j++) {
          const t = j / 8;
          pts.push([x - w / 2 + t * w, sea - h * Math.pow(Math.sin(Math.PI * t), 0.6) * (0.75 + random() * 0.25)]);
        }
        pts.push([x + w / 2, sea]);
        far.push({ d: poly(pts), fill: 'far' });
      }
      return;
    }
    if (kind === 'peaks') {
      const peaks = 3 + Math.floor(random() * 4);
      const width = visible * (0.35 + random() * 0.3);
      const left = cx - width / 2;
      const tops: [number, number][] = [];
      const snow: string[] = [];
      for (let i = 0; i < peaks; i++) {
        const px = left + ((i + 0.5) / peaks) * width;
        const ph = (90 + random() * 130) * k;
        tops.push([px, baseY - ph]);
        snow.push(poly([[px, baseY - ph], [px + ph * 0.22, baseY - ph * 0.72], [px + ph * 0.05, baseY - ph * 0.76], [px - ph * 0.1, baseY - ph * 0.7], [px - ph * 0.22, baseY - ph * 0.74]]));
      }
      // Flanks that slope down to the foot on both ends (no cut-off side), saddles between the peaks.
      const flank = 1.15;
      const first = tops[0]!;
      const last = tops[tops.length - 1]!;
      const pts: [number, number][] = [[first[0] - flank * (foot - first[1]), foot]];
      tops.forEach(([x, y], i) => {
        if (i > 0) {
          const [prevX, prevY] = tops[i - 1]!;
          pts.push([(prevX + x) / 2, Math.max(prevY, y) + (baseY - Math.max(prevY, y)) * 0.65]);
        }
        pts.push([x, y]);
      });
      pts.push([last[0] + flank * (foot - last[1]), foot]);
      far.push({ d: poly(pts), fill: 'far' }, { d: snow.join(''), fill: 'farSnow' });
    } else if (kind === 'mesa') {
      for (let i = 0; i < 2; i++) {
        const w = (120 + random() * 160) * k;
        const h = (50 + random() * 60) * k;
        const x = cx + (i - 0.5) * w * 1.4;
        far.push({ d: poly([[x - w / 2 - h * 0.5, foot], [x - w / 2, baseY - h], [x + w / 2, baseY - h * (0.95 + random() * 0.1)], [x + w / 2 + h * 0.6, foot]]), fill: 'far' });
      }
    } else if (kind === 'volcano') {
      const w = (320 + random() * 200) * k;
      const h = (150 + random() * 90) * k;
      const crater = w * 0.12;
      const spread = ((w / 2 - crater) / h) * (foot - baseY);
      far.push({ d: poly([[cx - w / 2 - spread, foot], [cx - crater, baseY - h], [cx + crater, baseY - h * 0.97], [cx + w / 2 + spread, foot]]), fill: 'far' });
      glow.push({ d: ellipse(cx, baseY - h * 0.985, crater * 0.95, 5 * k), fill: 'lava', className: 'scene-pulse' });
      glow.push({ d: poly([[cx - crater * 0.5, baseY - h], [cx - crater * 0.1, baseY - h * 0.7], [cx + crater * 0.15, baseY - h * 0.85], [cx + crater * 0.4, baseY - h]]), fill: 'lava', opacity: 0.7 });
      for (let i = 0; i < 10; i++) {
        particles.push({ kind: 'ash', x: cx + (random() - 0.5) * crater, y: baseY - h, size: (14 + random() * 22) * k, duration: 9 + random() * 8, delay: -random() * 17, drift: 40 + random() * 80 });
      }
    } else {
      const w = (190 + random() * 90) * k;
      const h = w * 0.62;
      const spread = ((w / 2) / h) * (foot - baseY);
      far.push({ d: poly([[cx - w / 2 - spread, foot], [cx, baseY - h], [cx + w / 2 + spread, foot]]), fill: 'far' });
      far.push({ d: poly([[cx, baseY - h], [cx + w / 2 + spread, foot], [cx + (w * 0.12 * (h + foot - baseY)) / h, foot]]), fill: 'farSnow', opacity: 0.18 });
    }
  };

  switch (env.biome) {
    case 'ice':
      farFeature('peaks');
      if (random() < 0.5) farFeature('peaks');
      break;
    case 'rocky':
      farFeature(random() < 0.6 ? 'mesa' : 'peaks');
      break;
    case 'volcanic':
      farFeature('volcano');
      break;
    case 'desert':
      farFeature(random() < 0.45 ? 'pyramid' : 'mesa');
      break;
    case 'forest':
    case 'plains':
      if (random() < 0.5) farFeature('peaks');
      break;
    case 'crystal':
      if (random() < 0.5) farFeature('mesa');
      break;
    case 'beach':
      if (random() < 0.6) farFeature('isles');
      break;
    default:
      break;
  }

  // Along the far hills' ridge (and the ridge's height at any x, for shapes wider than a trunk).
  const midGround = (x: number) => (ridgeAt(mid, (x / input.width) * 100) / 100) * input.height;
  const midPlaces = (n: number) => along(mid, box, perScreen(n), random);
  // On the ground, from its ridge down to the bottom of the screen.
  const groundDepth = Math.max(40, input.viewportHeight - (ridgeAt(front, 50) / 100) * input.height);
  const frontPlaces = (n: number) =>
    along(front, box, perScreen(n), random).map((p) => ({ x: p.x, y: p.y + Math.pow(random(), 1.6) * groundDepth * 0.9 }));
  const depth = (p: Place) => 1 + ((p.y - (ridgeAt(front, 50) / 100) * input.height) / groundDepth) * 1.5;

  switch (env.biome) {
    case 'forest': {
      const trees = midPlaces(60).map((p) => conifer(p.x, p.y, (38 + random() * 42) * k));
      details.push({ d: trees.filter((_, i) => i % 2 === 0).join(''), fill: 'm0' }, { d: trees.filter((_, i) => i % 2 === 1).join(''), fill: 'm1' });
      details.push({ d: frontPlaces(30).map((p) => broadleaf(p.x, p.y, 30 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(70).map((p) => tuft(p.x, p.y, 9 * k * depth(p), random)).join(''), fill: 'f0' });
      break;
    }
    case 'jungle': {
      const places = midPlaces(44);
      details.push({ d: places.filter((_, i) => i % 3 !== 0).map((p) => broadleaf(p.x, p.y, (50 + random() * 45) * k, random)).join(''), fill: 'm0' });
      details.push({ d: places.filter((_, i) => i % 3 === 0).map((p) => palm(p.x, p.y, (60 + random() * 40) * k, random() - 0.5)).join(''), fill: 'm1' });
      details.push({ d: frontPlaces(40).map((p) => fern(p.x, p.y, 22 * k * depth(p))).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(30).map((p) => palm(p.x, p.y, 45 * k * depth(p), random() - 0.5)).join(''), fill: 'f1' });
      break;
    }
    case 'plains': {
      details.push({ d: midPlaces(12).map((p) => broadleaf(p.x, p.y, (26 + random() * 24) * k, random)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(110).map((p) => tuft(p.x, p.y, 10 * k * depth(p), random)).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(40).map((p) => circle(p.x, p.y - 3 * k, 2.2 * k * depth(p))).join(''), fill: 'f1' });
      break;
    }
    case 'swamp': {
      details.push({ d: midPlaces(18).map((p) => deadTree(p.x, p.y, (34 + random() * 40) * k, random)).join(''), stroke: 'm0', width: 3 * k });
      details.push({ d: midPlaces(20).map((p) => broadleaf(p.x, p.y, (24 + random() * 16) * k, random)).join(''), fill: 'm2' });
      details.push({ d: frontPlaces(14).map((p) => ellipse(p.x, p.y, (40 + random() * 60) * k * depth(p), 5 * k * depth(p))).join(''), fill: 'water', opacity: 0.55 });
      details.push({ d: frontPlaces(40).map((p) => reeds(p.x, p.y, 22 * k * depth(p), random)).join(''), stroke: 'f0', width: 1.6 * k });
      break;
    }
    case 'desert': {
      const dunes = midPlaces(9).map((p) => mound(p.x, (160 + random() * 220) * k, (14 + random() * 22) * k * 1.2, midGround));
      details.push({ d: dunes.join(''), fill: 'm0', opacity: 0.75 });
      details.push({ d: frontPlaces(26).map((p) => `M${f(p.x - 60 * k)},${f(p.y)}q${f(30 * k)},${f(-5 * k)} ${f(60 * k)},0t${f(60 * k)},0`).join(''), stroke: 'f1', width: 2 * k, opacity: 0.6 });
      details.push({ d: frontPlaces(16).map((p) => rock(p.x, p.y, 14 * k * depth(p), 8 * k * depth(p), random)).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(10).map((p) => tuft(p.x, p.y, 7 * k * depth(p), random)).join(''), fill: 'f2' });
      break;
    }
    case 'ice': {
      details.push({ d: midPlaces(20).map((p) => spire(p.x, p.y, (30 + random() * 50) * k, random)).join(''), fill: 'm0' });
      details.push({ d: midPlaces(14).map((p) => mound(p.x, (100 + random() * 140) * k, 12 * k, midGround)).join(''), fill: 'm2' });
      details.push({ d: frontPlaces(18).map((p) => ellipse(p.x, p.y, 50 * k * depth(p), 5 * k * depth(p))).join(''), fill: 'f0', opacity: 0.85 });
      details.push({ d: frontPlaces(16).map((p) => crystal(p.x, p.y, 12 * k * depth(p), (random() - 0.5) * 0.4)).join(''), fill: 'f1' });
      break;
    }
    case 'beach': {
      // The sea: glints on the water, more and finer towards the horizon; the shore along the sand's edge,
      // wet sand darker below it and surf above, a second line of foam further out; palms on some beaches.
      const shore = (x: number) => (ridgeAt(front, (x / input.width) * 100) / 100) * input.height;
      const glints: string[] = [];
      const reach = shore(visible / 2) - horizon;
      for (let i = 0; i < perScreen(90); i++) {
        const t = Math.pow(random(), 1.5);
        const y = horizon + 2 + t * reach;
        const x = random() * visible;
        if (y > shore(x) - 3) continue;
        const w = (4 + 22 * t) * k;
        glints.push(`M${f(x - w)},${f(y)}l${f(2 * w)},0`);
      }
      details.push({ d: glints.join(''), stroke: 'water', width: 1.1 * k, opacity: 0.55, className: 'scene-shimmer' });
      const line = (dy: (x: number) => number) => {
        const pts: string[] = [];
        for (let x = 0; x <= input.width; x += 12) pts.push(`${f(x)},${f(shore(x) + dy(x))}`);
        return pts;
      };
      const p1 = random() * 6;
      const p2 = random() * 6;
      const wet = [...line(() => 1), ...line((x) => (6 + 3 * Math.sin(x / 70 + p1)) * k).reverse()];
      details.push({ d: `M${wet.join('L')}Z`, fill: 'f0', opacity: 0.55 });
      details.push({ d: `M${line((x) => (-1.5 - 1.5 * Math.sin(x / 45 + p2)) * k).join('L')}`, stroke: 'water', width: 2.4 * k, opacity: 0.9, className: 'scene-shimmer' });
      const out = Math.min(reach * 0.4, 14 * k);
      details.push({ d: `M${line((x) => -out - 2 * k * Math.sin(x / 33 + p1)).join('L')}`, stroke: 'water', width: 1.4 * k, opacity: 0.5, className: 'scene-shimmer' });
      if (random() < 0.5) details.push({ d: along(front, box, perScreen(10), random).map((p) => palm(p.x, p.y + 2 * k, (30 + random() * 30) * k, random() - 0.5)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(20).map((p) => tuft(p.x, p.y, 8 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(16).map((p) => ellipse(p.x, p.y, 2 * k * depth(p), 1.2 * k * depth(p))).join(''), fill: 'f1' });
      break;
    }
    case 'volcanic': {
      details.push({ d: midPlaces(22).map((p) => spire(p.x, p.y, (24 + random() * 40) * k, random)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(16).map((p) => rock(p.x, p.y, 22 * k * depth(p), 12 * k * depth(p), random)).join(''), fill: 'f1' });
      const cracks = frontPlaces(12).map((p) => {
        let d = `M${f(p.x)},${f(p.y)}`;
        for (let i = 0; i < 5; i++) d += `l${f((10 + random() * 26) * k)},${f((random() - 0.5) * 10 * k)}`;
        return d;
      });
      glow.push({ d: cracks.join(''), stroke: 'lava', width: 2.6 * k, className: 'scene-pulse' });
      for (let i = 0; i < perScreen(18); i++) {
        particles.push({ kind: 'ember', x: random() * visible, y: horizon + random() * groundDepth, size: (2 + random() * 2.5) * k, duration: 6 + random() * 6, delay: -random() * 12, drift: (random() - 0.5) * 60 });
      }
      break;
    }
    case 'rocky': {
      details.push({ d: midPlaces(16).map((p) => rock(p.x, p.y, (40 + random() * 50) * k, (18 + random() * 22) * k, random, midGround)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(40).map((p) => rock(p.x, p.y, 12 * k * depth(p), 6 * k * depth(p), random)).join(''), fill: 'f2' });
      break;
    }
    case 'crystal': {
      const shards = midPlaces(30).map((p) => crystal(p.x, p.y, (30 + random() * 50) * k, (random() - 0.5) * 0.5));
      details.push({ d: shards.join(''), fill: 'm0', opacity: 0.9 });
      glow.push({ d: shards.join(''), fill: 'crystal', opacity: 0.55 });
      const small = frontPlaces(26).map((p) => crystal(p.x, p.y, 14 * k * depth(p), (random() - 0.5) * 0.6));
      details.push({ d: small.join(''), fill: 'f0' });
      glow.push({ d: small.join(''), fill: 'crystal', opacity: 0.45 });
      for (let i = 0; i < perScreen(16); i++) {
        particles.push({ kind: 'spore', x: random() * visible, y: horizon + random() * groundDepth, size: (2 + random() * 3) * k, duration: 10 + random() * 10, delay: -random() * 20, drift: (random() - 0.5) * 80 });
      }
      break;
    }
  }

  // More layers between the far ridge and the near ground: the far hills' slope, then more stones and
  // grass on the near ground, nearer things bigger. Merged into one path per colour, so they stay cheap.
  const frontGround = (x: number) => (ridgeAt(front, (x / input.width) * 100) / 100) * input.height;
  const slopePlaces = (n: number) =>
    Array.from({ length: perScreen(n) }, (_, i) => {
      const x = ((i + random()) / Math.max(1, perScreen(n))) * visible;
      const r = 0.15 + random() * 0.6;
      const top = midGround(x);
      return { x, y: top + r * Math.max(0, frontGround(x) - 4 - top), r };
    });
  const near = (n: number) => frontPlaces(n);
  const pebbles = (places: Place[], size: number) => places.map((p) => pebbleCluster(p.x, p.y, 1.6 * depth(p) * size, random)).join('');
  // Far things first: shapes in the far hills' colours (m*) go before the first near-ground shape (f*).
  const isFar = (sh: Shape) => String(sh.fill ?? sh.stroke ?? '').startsWith('m');
  const layer = (shapes: Shape[]) => {
    for (const sh of shapes.filter((x) => x.d.length > 0)) {
      const at = details.findIndex((d) => !isFar(d));
      if (isFar(sh) && at !== -1) details.splice(at, 0, sh);
      else details.push(sh);
    }
  };
  switch (env.biome) {
    case 'forest':
      layer([
        { d: slopePlaces(36).map((p) => conifer(p.x, p.y, (20 + random() * 22) * k * (0.6 + p.r))).join(''), fill: 'm1' },
        { d: near(24).map((p) => rock(p.x, p.y, 10 * k * depth(p), 6 * k * depth(p), random)).join(''), fill: 'f2' },
        { d: near(40).map((p) => tuft(p.x, p.y, 7 * k * depth(p), random)).join(''), fill: 'f1' },
      ]);
      break;
    case 'jungle':
      layer([
        { d: slopePlaces(26).map((p) => broadleaf(p.x, p.y, (26 + random() * 24) * k * (0.6 + p.r), random)).join(''), fill: 'm1' },
        { d: near(30).map((p) => fern(p.x, p.y, 14 * k * depth(p))).join(''), fill: 'f2' },
        { d: near(14).map((p) => rock(p.x, p.y, 10 * k * depth(p), 6 * k * depth(p), random)).join(''), fill: 'f2' },
      ]);
      break;
    case 'plains':
      layer([
        { d: slopePlaces(50).map((p) => tuft(p.x, p.y, 6 * k * (0.6 + p.r), random)).join(''), fill: 'm1' },
        { d: slopePlaces(6).map((p) => broadleaf(p.x, p.y, (18 + random() * 12) * k * (0.6 + p.r), random)).join(''), fill: 'm0' },
        { d: near(18).map((p) => rock(p.x, p.y, 9 * k * depth(p), 5 * k * depth(p), random)).join(''), fill: 'f2' },
        { d: near(50).map((p) => circle(p.x, p.y - 2 * k, 1.6 * k * depth(p))).join(''), fill: 'f1' },
      ]);
      break;
    case 'swamp':
      layer([
        { d: slopePlaces(14).map((p) => deadTree(p.x, p.y, (18 + random() * 20) * k * (0.6 + p.r), random)).join(''), stroke: 'm2', width: 2 * k },
        { d: slopePlaces(24).map((p) => reeds(p.x, p.y, 12 * k * (0.6 + p.r), random)).join(''), stroke: 'm1', width: 1.2 * k },
        { d: near(14).map((p) => rock(p.x, p.y, 9 * k * depth(p), 5 * k * depth(p), random)).join(''), fill: 'f2' },
      ]);
      break;
    case 'desert':
      layer([
        { d: slopePlaces(16).map((p) => rock(p.x, p.y, (12 + random() * 14) * k * (0.6 + p.r), (6 + random() * 6) * k * (0.6 + p.r), random)).join(''), fill: 'm2' },
        { d: slopePlaces(10).map((p) => tuft(p.x, p.y, 5 * k * (0.6 + p.r), random)).join(''), fill: 'm2' },
        { d: pebbles(near(30), k), fill: 'f2' },
      ]);
      break;
    case 'ice':
      layer([
        { d: slopePlaces(16).map((p) => spire(p.x, p.y, (14 + random() * 18) * k * (0.6 + p.r), random)).join(''), fill: 'm1' },
        { d: slopePlaces(10).map((p) => mound(p.x, (40 + random() * 50) * k * (0.6 + p.r), 6 * k, (x) => midGround(x) + p.r * Math.max(0, frontGround(x) - 4 - midGround(x)))).join(''), fill: 'm2' },
        { d: near(16).map((p) => rock(p.x, p.y, 12 * k * depth(p), 7 * k * depth(p), random)).join(''), fill: 'f1' },
      ]);
      break;
    case 'beach':
      // The sea has no slope: a few rocks standing in the shallows.
      layer([{ d: slopePlaces(4).filter((p) => p.r > 0.5).map((p) => rock(p.x, p.y, (8 + random() * 10) * k * (0.6 + p.r), 5 * k * (0.6 + p.r), random)).join(''), fill: 'stoneDark' }]);
      break;
    case 'volcanic':
      layer([
        { d: slopePlaces(18).map((p) => rock(p.x, p.y, (12 + random() * 16) * k * (0.6 + p.r), (7 + random() * 8) * k * (0.6 + p.r), random)).join(''), fill: 'm1' },
        { d: pebbles(near(36), k), fill: 'f2' },
      ]);
      break;
    case 'rocky':
      layer([
        { d: slopePlaces(26).map((p) => rock(p.x, p.y, (14 + random() * 20) * k * (0.6 + p.r), (8 + random() * 10) * k * (0.6 + p.r), random)).join(''), fill: 'm2' },
        { d: pebbles(near(44), k), fill: 'f0' },
        { d: near(10).map((p) => tuft(p.x, p.y, 6 * k * depth(p), random)).join(''), fill: 'f1' },
      ]);
      break;
    case 'crystal':
      layer([
        { d: slopePlaces(18).map((p) => crystal(p.x, p.y, (12 + random() * 16) * k * (0.6 + p.r), (random() - 0.5) * 0.5)).join(''), fill: 'm1', opacity: 0.85 },
        { d: pebbles(near(24), k), fill: 'f2' },
      ]);
      break;
  }

  // Night life where things grow.
  if (['forest', 'jungle', 'swamp', 'plains'].includes(env.biome)) {
    for (let i = 0; i < perScreen(14); i++) {
      particles.push({ kind: 'firefly', x: random() * visible, y: horizon + random() * groundDepth * 0.8, size: 2.5 * k, duration: 5 + random() * 6, delay: -random() * 11, drift: (random() - 0.5) * 50 });
    }
  }

  // Weather.
  const air = env.atmosphere;
  const x = normalizedGases(air);
  const vh = input.viewportHeight;
  if (air.pressure > 0.01 && (env.biome === 'ice' || (input.temperature < 0 && air.clouds > 0.3 && x.h2o > 0.0005))) {
    for (let i = 0; i < 40; i++) {
      particles.push({ kind: 'snow', x: random() * visible, y: -20, size: (2 + random() * 3) * k, duration: 9 + random() * 9, delay: -random() * 18, drift: (random() - 0.5) * 120 });
    }
  } else if (input.temperature > 2 && air.clouds > 0.7 && x.h2o > 0.02 && air.pressure > 0.3) {
    for (let i = 0; i < 36; i++) {
      particles.push({ kind: 'rain', x: random() * visible, y: -40, size: (12 + random() * 10) * k, duration: 0.7 + random() * 0.5, delay: -random() * 1.2, drift: -30 });
    }
  } else if (air.dust > 0.15 && air.pressure > 0.003) {
    for (let i = 0; i < Math.round(14 + air.dust * 20); i++) {
      particles.push({ kind: 'dust', x: random() * visible, y: horizon + random() * (vh - horizon), size: (1.5 + random() * 2) * k, duration: 8 + random() * 8, delay: -random() * 16, drift: 140 + random() * 160 });
    }
  }

  // Clouds, drifting across.
  const clouds: Cloud[] = [];
  const cloudCount = air.pressure < 0.003 ? 0 : Math.round(air.clouds * 9);
  for (let i = 0; i < cloudCount; i++) {
    clouds.push({
      d: cloudPath(random),
      x: random(),
      y: horizon * (0.12 + random() * 0.55),
      scale: (0.6 + random() * 0.9) * (0.6 + 0.4 * scale),
      duration: 140 + random() * 160,
      delay: -random() * 300,
      opacity: 0.55 + random() * 0.4,
    });
  }

  // Stars around the pole (above the horizon on the side of the gate's hemisphere).
  const pole = { x: input.viewportWidth * 0.5, y: horizon * (1 - Math.abs(env.day.latitude) / 90) };
  const reach = Math.hypot(input.viewportWidth, input.viewportHeight);
  let dim = '';
  let bright = '';
  for (let i = 0; i < 260; i++) {
    const a = random() * Math.PI * 2;
    const r = Math.sqrt(random()) * reach;
    const sx = pole.x + Math.cos(a) * r;
    const sy = pole.y + Math.sin(a) * r;
    const dot = `M${f(sx)},${f(sy)}h0.01`;
    if (random() < 0.15) bright += dot;
    else dim += dot;
  }

  // Aurorae need a magnetic field (seeded) and show best from high latitudes or cold worlds.
  let aurora: SceneGeometry['aurora'] = null;
  if (air.pressure > 0.05 && random() < 0.55 && (Math.abs(env.day.latitude) > 45 || env.biome === 'ice')) {
    // Oxygen glows green (557.7 nm), nitrogen blue-violet, carbon dioxide's weak red-orange.
    const o = x.o2 / Math.max(1e-6, x.o2 + x.n2 * 0.25 + x.co2 * 0.5);
    const color = o > 0.4 ? 'rgba(90, 255, 160, 0.55)' : x.co2 > 0.5 ? 'rgba(255, 140, 90, 0.4)' : 'rgba(150, 120, 255, 0.5)';
    aurora = { color };
  }

  return { far, details, glow, clouds, particles, stars: { dim, bright, pole }, aurora, palette, horizon, sea: env.biome === 'beach' ? { y: horizon } : null };
}
