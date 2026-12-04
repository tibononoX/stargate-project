// What a biome draws on a planet's hills: far features behind them (peaks, mesas, a volcano, a pyramid),
// details along the hill ridge (trees, dunes, spires, crystals...) and on the ground (grass, rocks,
// waves, lava cracks...), clouds, stars, weather. All of it from the seed, so a planet always looks the
// same, and from its own stream of random numbers, so the hills themselves don't change.
// Shapes name a palette slot rather than a colour: the scene lights the palette for the time of day.
import { alienPigment, averageColor, normalizedGases, plantColor, rockOf, seededRandom, type Biome, type Environment, type Rgb } from '@stargate/shared';

export { plantColor };
import { frontRidge, midRidge, ridgeAt, type HillPoint } from './landscape.ts';
import { buildClouds, type Cloud } from './clouds.ts';
import { fireflies, lifeFor, type Firefly } from './fireflies.ts';
import { starPole } from './skyProjection.ts';
import { glowSteps, mergeLooks } from './glowSteps.ts';
import { barrel, brackets, fan, fiddlehead, frond, lanternStalk, mergeParts, mushroom, mushroomCluster, mycelium, pitcher, prototaxites, puffball, tubes, type Parts } from './alien.ts';
import { hasCacti, stonePalette } from './mount.ts';
import {
  acacia, baobab, bigLeaves, broadleaf, cactus, circle, conifer, crystal, cypress, deadTree, ellipse, f, fern, hangingMoss, mound, olive, palm,
  pebbles as pebbleCluster, poly, reeds, rock, spire, stone, termiteMound, tuft, umbrellaPine,
} from './shapes.ts';

/** Lit by the day (multiplied by the light; the hill ones also veiled by the far air). */
export type LitSlot = 'far' | 'farSnow' | 'farShade' | 'plant' | 'snow' | 'm0' | 'm1' | 'm2' | 'f0' | 'f1' | 'f2' | 'water' | 'stone' | 'stoneTop' | 'stoneDark' | 'tree0' | 'tree1' | 'bark' | `bark${0 | 1 | 2}` | `bark${0 | 1 | 2}d` | `birch${0 | 1 | 2}` | `t${0 | 1 | 2}${'a' | 'b' | 'c'}${'s' | 'd' | 'l'}`;
/** Their own light: shown more at night. */
export const GLOW_SLOTS = ['lava', 'crystal', 'ember', 'firefly', 'spore', 'foxfire', 'abyssal', 'lantern'] as const;
export type GlowSlot = (typeof GLOW_SLOTS)[number];

export type Shape = {
  d: string;
  fill?: LitSlot | GlowSlot;
  stroke?: LitSlot | GlowSlot;
  width?: number;
  opacity?: number;
  /** A CSS class for an animation (lava pulse, wave shimmer). */
  className?: string;
  /** A path it is drawn inside of (snow on a mountain, beds in a cliff: never past its outline). */
  clip?: string;
};

export type { Cloud } from './clouds.ts';
export type Particle = {
  kind: 'snow' | 'rain' | 'ember' | 'ash' | 'dust' | 'spore' | 'firefly';
  x: number;
  y: number;
  size: number;
  duration: number;
  delay: number;
  drift: number;
  /** A firefly's species (fireflies.ts): its colour, how it flashes and how it flies. */
  firefly?: Firefly;
  /** A colour of its own (glowing spores). */
  color?: string;
};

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
  /** The colours this planet's living things glow in, where the seed changes them (alien worlds). */
  lum: Partial<Record<GlowSlot, string>>;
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

/** Where fireflies can live (on some planets only: fireflies.ts FIREFLY_ODDS). */
const FIREFLY_BIOMES: Biome[] = ['forest', 'jungle', 'swamp', 'plains', 'savanna', 'mediterranean', 'fungal', 'frond', 'lantern'];

/** What glows on the alien worlds, by seed: foxfire green or teal, blue polyps, amber or coral fruit. */
function lumOf(biome: Biome, seed: number): Partial<Record<GlowSlot, string>> {
  const random = seededRandom(seed, 32);
  const pick = (list: string[]) => list[Math.floor(random() * list.length)]!;
  if (biome === 'fungal') return { foxfire: pick(['#9dff6a', '#6affc0', '#c4ff5a', '#7ae8ff']) };
  if (biome === 'frond') return { abyssal: pick(['#5ad8ff', '#6affd8', '#8aa8ff', '#9a8aff']) };
  if (biome === 'lantern') return { lantern: pick(['#ffc46a', '#ff8a6a', '#d8ff6a', '#ffd88a']), abyssal: pick(['#4fc8ff', '#5affe0', '#6a9aff']) };
  return {};
}

const toHex = (c: Rgb) => `#${[c.r, c.g, c.b].map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, '0')).join('')}`;

/** An alien world's things to draw in, from its own pigment (palette.ts `alienPigment`). */
function alienColors(biome: Biome, seed: number): { m: string[]; f: string[] } {
  const p = alienPigment(biome, seed);
  // Fungal: the columns in the fungus's colour and a paler one, lichen and moss darker; on the ground humus, pale caps.
  if (biome === 'fungal') return { m: [toHex(p), toHex(mix(p, hex('#d8ccb4'), 0.35)), toHex(mix(shade(p, 0.55), hex('#4a5a3a'), 0.4))], f: ['#4a3c40', toHex(mix(p, hex('#d8cab0'), 0.6)), '#2c2426'] };
  if (biome === 'frond') return { m: [toHex(p), toHex(shade(p, 1.25)), toHex(shade(p, 0.55))], f: [toHex(shade(p, 0.9)), toHex(mix(p, hex('#c8b898'), 0.45)), '#3a3430'] };
  return { m: ['#1c2a28', '#c8b07a', toHex(shade(p, 0.8))], f: ['#2c3c34', toHex(mix(p, hex('#7a3a4a'), 0.55)), '#1a2220'] };
}

const ALIEN: Biome[] = ['fungal', 'frond', 'lantern'];

/** The colours of what each biome draws (the alien worlds' come from their seed: `alienColors`). */
type EarthBiome = Exclude<Biome, 'fungal' | 'frond' | 'lantern'>;
const BIOME_COLORS: Record<EarthBiome, { m: string[]; f: string[] }> = {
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
  savanna: { m: ['#5a6a34', '#7a6a3a', '#b89a5a'], f: ['#a8873e', '#d8bf6a', '#8a4e32'] },
  taiga: { m: ['#1f3a26', '#2a4a2e', '#5a5a4a'], f: ['#4a5a32', '#6b7a3a', '#9a9a88'] },
  tundra: { m: ['#6a6a50', '#8a8a70', '#e8ecef'], f: ['#7a6a44', '#c8c4a8', '#8a4a3a'] },
  mediterranean: { m: ['#2f4428', '#5a6a44', '#c9c0aa'], f: ['#6a7048', '#9a80b8', '#d8cfb8'] },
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
  // c: the silvery grey-green of olive leaves.
  const tints = { a: leaf, b: mix(leaf, hex('#5d6431'), 0.3), c: mix(leaf, hex('#9aa38c'), 0.55) };
  const bands = [
    (c: Rgb) => shade(mix(c, air, 0.32), 1.12),
    (c: Rgb) => c,
    (c: Rgb) => shade(c, 0.72),
  ];
  bands.forEach((band, i) => {
    out[`bark${i}` as LitSlot] = band(bark);
    out[`bark${i}d` as LitSlot] = band(shade(bark, 0.55));
    out[`birch${i}` as LitSlot] = band(hex('#d9d4c6'));
    for (const [tint, c] of Object.entries(tints) as ['a' | 'b' | 'c', Rgb][]) {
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
  const base = ALIEN.includes(env.biome) ? alienColors(env.biome, seed) : BIOME_COLORS[env.biome as EarthBiome];
  const plants = plantColor(env.star.temperature);
  const leafy = ['forest', 'jungle', 'plains', 'swamp', 'savanna', 'taiga', 'tundra', 'mediterranean'].includes(env.biome);
  const bedrock = rockOf(env, seed);
  const slot = (c: string, layer: Rgb, k: number) => {
    const color = leafy && c.startsWith('#') && hex(c).g > hex(c).r ? mix(hex(c), plants, 0.55) : hex(c);
    return shade(mix(color, layer, 0.3), k);
  };
  const palette: Record<LitSlot, Rgb> = {
    far: shade(mix(midColor, hex('#8090a0'), 0.35), 0.9),
    farSnow: hex('#f2f6fa'),
    farShade: shade(mix(midColor, hex('#8090a0'), 0.35), 0.72),
    // Green things on any ground (cacti, shrubs, ferns on lava), the colour plants take under this star.
    plant: shade(mix(mix(hex('#4f6a3a'), plants, 0.55), frontColor, 0.15), 1),
    snow: hex('#eef3f7'),
    m0: slot(base.m[0]!, midColor, 0.9),
    m1: slot(base.m[1]!, midColor, 1),
    m2: slot(base.m[2]!, midColor, 0.85),
    f0: slot(base.f[0]!, frontColor, 0.95),
    f1: slot(base.f[1]!, frontColor, 1.05),
    f2: slot(base.f[2]!, frontColor, 0.9),
    water: mix(frontColor, hex('#ffffff'), 0.35),
    ...stonePalette(env.biome, bedrock),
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

  // A fixed ragged pattern, -1 to 1 (not drawn from `random`, so the rest of the scene stays as it was).
  const jag = (n: number) => Math.sin(n * 12.9898 + seed * 0.001) * 0.7 + Math.sin(n * 4.1414) * 0.3;
  // Far features, standing on the horizon behind the far hills.
  const farFeature = (kind: 'peaks' | 'crags' | 'mesa' | 'volcano' | 'pyramid' | 'isles' | 'domes' | 'karst' | 'columns') => {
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
    if (kind === 'domes') {
      // Granite domes and inselbergs: smooth, steep-sided, rounded by sheets peeling off them.
      const count = 1 + Math.floor(random() * 3);
      for (let i = 0; i < count; i++) {
        const w = (140 + random() * 220) * k;
        const h = (50 + random() * 90) * k;
        const x = cx + (i - (count - 1) / 2) * w * (0.8 + random() * 0.5);
        const pts: [number, number][] = [];
        for (let j = 0; j <= 14; j++) {
          const t = j / 14;
          const u = Math.abs(t - 0.5) * 2;
          pts.push([x - w / 2 + w * t, baseY - h * Math.pow(1 - Math.pow(u, 2.6), 0.55)]);
        }
        far.push({ d: poly([[x - w / 2 - 10 * k, foot], ...pts, [x + w / 2 + 10 * k, foot]]), fill: 'far' });
        far.push({ d: pts.slice(3, 11).map(([px, py], j) => `M${f(px)},${f(py + 4 * k)}l${f(w * 0.05)},${f(h * 0.12 * (j < 4 ? 1 : -1) + 6 * k)}`).join(''), stroke: 'farShade', width: 1.5 * k, opacity: 0.6 });
      }
      return;
    }
    if (kind === 'karst') {
      // Limestone towers: steep, round-topped, standing close together, green where things grow on them.
      const count = 4 + Math.floor(random() * 6);
      const spread = visible * (0.3 + random() * 0.35);
      for (let i = 0; i < count; i++) {
        const x = cx + (random() - 0.5) * spread;
        const w = (36 + random() * 60) * k;
        const h = (80 + random() * 140) * k;
        const lean = (random() - 0.5) * w * 0.3;
        far.push({
          d: `M${f(x - w / 2)},${f(foot)}C${f(x - w * 0.62)},${f(baseY - h * 0.6)} ${f(x - w * 0.4 + lean)},${f(baseY - h * 1.05)} ${f(x + lean)},${f(baseY - h)}C${f(x + w * 0.4 + lean)},${f(baseY - h * 1.02)} ${f(x + w * 0.62)},${f(baseY - h * 0.5)} ${f(x + w / 2)},${f(foot)}Z`,
          fill: i % 2 ? 'far' : 'farShade',
        });
      }
      return;
    }
    if (kind === 'columns') {
      // A basalt escarpment: a flat-topped cliff of vertical columns, scree at its foot.
      const w = visible * (0.25 + random() * 0.25);
      const h = (60 + random() * 70) * k;
      const left = cx - w / 2;
      const top: [number, number][] = [];
      const cols = Math.round(w / (9 * k));
      for (let i = 0; i <= cols; i++) top.push([left + (i / cols) * w, baseY - h + (random() - 0.5) * 6 * k]);
      far.push({ d: poly([[left - h * 0.6, foot], ...top, [left + w + h * 0.6, foot]]), fill: 'far' });
      far.push({ d: top.filter((_, i) => i % 2).map(([px, py]) => `M${f(px)},${f(py + 3 * k)}L${f(px + (random() - 0.5) * 2 * k)},${f(baseY - h * 0.15)}`).join(''), stroke: 'farShade', width: 1.6 * k, opacity: 0.7 });
      return;
    }
    if (kind === 'peaks' || kind === 'crags') {
      const crags = kind === 'crags';
      const peaks = 3 + Math.floor(random() * 4);
      const width = visible * (0.35 + random() * 0.3);
      const left = cx - width / 2;
      const tops: [number, number][] = [];
      const snow: string[] = [];
      for (let i = 0; i < peaks; i++) {
        const px = left + ((i + 0.5) / peaks) * width;
        const ph = (crags ? 70 + random() * 100 : 90 + random() * 130) * k;
        tops.push([px, baseY - ph]);
        // Slate and schist break into jagged teeth along the ridge.
        if (crags) tops.push([px + (width / peaks) * 0.22, baseY - ph * (0.7 + random() * 0.15)], [px + (width / peaks) * 0.33, baseY - ph * (0.82 + random() * 0.12)]);
        // Its snow: everything of the range above a ragged snow line about a quarter of the way down, across the
        // peak's own stretch of the range (clipped to the range below, so it follows the flanks exactly, whatever
        // their slope). The stretch ends at the saddles, far below the snow line.
        const reach = width / peaks / 2;
        const from = i === 0 ? px - width : px - reach;
        const to = i === peaks - 1 ? px + width : px + reach;
        const line = baseY - ph * 0.72;
        const ragged: [number, number][] = [];
        for (let j = 0; j <= 8; j++) ragged.push([to - ((to - from) * j) / 8, line + ph * 0.05 * jag(i * 9 + j)]);
        snow.push(poly([[from, baseY - ph - 2], [to, baseY - ph - 2], ...ragged]));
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
      // The caps are drawn inside the range's outline: with the peaks close together (a narrow screen), its
      // flanks are steeper than a cap, whose corners would stick out past them.
      const range = poly(pts);
      far.push({ d: range, fill: 'far' }, { d: snow.join(''), fill: 'farSnow', clip: range });
    } else if (kind === 'mesa') {
      for (let i = 0; i < 2; i++) {
        const w = (120 + random() * 160) * k;
        const h = (50 + random() * 60) * k;
        const x = cx + (i - 0.5) * w * 1.4;
        const mesa = poly([[x - w / 2 - h * 0.5, foot], [x - w / 2, baseY - h], [x + w / 2, baseY - h * (0.95 + random() * 0.1)], [x + w / 2 + h * 0.6, foot]]);
        far.push({ d: mesa, fill: 'far' });
        // Sandstone lies in beds: the cliff shows them as bands.
        let strata = '';
        for (let j = 1; j < 5; j++) {
          const yy = baseY - h + (h * j) / 5;
          const inset = ((h * j) / 5) * 0.5 * (0.9 + random() * 0.2);
          strata += `M${f(x - w / 2 - inset)},${f(yy)}L${f(x + w / 2 + inset * 1.2)},${f(yy + (random() - 0.5) * 2 * k)}`;
        }
        far.push({ d: strata, stroke: 'farShade', width: 1.4 * k, opacity: 0.55, clip: mesa });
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

  // The landform the bedrock makes, where the biome lets the far land show.
  const landform = ({ granite: 'domes', basalt: 'columns', sandstone: 'mesa', limestone: 'karst', slate: 'crags', quartz: 'mesa' } as const)[bedrock];
  switch (env.biome) {
    case 'ice':
      farFeature(bedrock === 'slate' ? 'crags' : 'peaks');
      if (random() < 0.5) farFeature('peaks');
      break;
    case 'rocky':
      farFeature(random() < 0.7 ? landform : 'peaks');
      break;
    case 'volcanic':
      farFeature('volcano');
      if (random() < 0.4) farFeature('columns');
      break;
    case 'desert':
      farFeature(random() < 0.4 ? 'pyramid' : bedrock === 'granite' ? 'domes' : 'mesa');
      break;
    case 'forest':
    case 'plains':
      if (random() < 0.5) farFeature(bedrock === 'limestone' && random() < 0.4 ? 'karst' : bedrock === 'slate' ? 'crags' : 'peaks');
      break;
    case 'taiga':
      if (random() < 0.6) farFeature(bedrock === 'slate' ? 'crags' : 'peaks');
      break;
    case 'tundra':
      if (random() < 0.6) farFeature('peaks');
      break;
    case 'savanna':
      // Kopjes and inselbergs rising from the grass, or a table mountain.
      if (random() < 0.7) farFeature(bedrock === 'sandstone' ? 'mesa' : 'domes');
      break;
    case 'mediterranean':
      if (random() < 0.6) farFeature(bedrock === 'limestone' ? (random() < 0.5 ? 'karst' : 'crags') : landform);
      break;
    case 'jungle':
      // Tropical limestone weathers into towers (karst) rising out of the forest.
      if (bedrock === 'limestone' && random() < 0.55) farFeature('karst');
      break;
    case 'crystal':
      if (random() < 0.5) farFeature('mesa');
      break;
    case 'beach':
      if (random() < 0.6) farFeature('isles');
      break;
    case 'frond':
      if (random() < 0.5) farFeature(landform);
      break;
    case 'lantern':
      if (random() < 0.3) farFeature(bedrock === 'slate' ? 'crags' : 'domes');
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

  // What glows of its own: drawn over everything the biome draws, each plant lighting up at a step of its own
  // as night falls (glowSteps.ts, app.css .scene-lum), from a random stream of its own.
  const lum: Shape[] = [];
  const lumRandom = seededRandom(seed, 16);
  /** Alien plants in the far hills' colours (`m`) or the ground's (`f`): bodies in two tones, their
   * darker side, their glow. */
  const alienDraw = (items: Parts[], layer: 'm' | 'f', o: { body?: LitSlot; glow?: GlowSlot; opacity?: number; shadeStroke?: number; shadeOpacity?: number } = {}) => {
    const tone = (i: number) => (o.body ?? (`${layer}${i % 2}` as LitSlot));
    for (const t of [0, 1]) details.push({ d: items.filter((_, i) => i % 2 === t).map((p) => p.body).join(''), fill: tone(t) });
    const shadeSlot = `${layer}2` as LitSlot;
    details.push(o.shadeStroke ? { d: mergeParts(items).shade, stroke: shadeSlot, width: o.shadeStroke, opacity: 0.7 } : { d: mergeParts(items).shade, fill: shadeSlot, opacity: o.shadeOpacity ?? 0.85 });
    if (o.glow) lum.push(...glowSteps(items.map((p) => p.glow), { fill: o.glow, opacity: o.opacity }, lumRandom));
  };
  /** Fronds: blades in two tones, their branches and midribs, the glowing polyps. */
  const frondDraw = (items: ReturnType<typeof frond>[], layer: 'm' | 'f', width: number) => {
    for (const t of [0, 1]) details.push({ d: items.filter((_, i) => i % 2 === t).map((p) => p.body).join(''), fill: `${layer}${t}` as LitSlot });
    details.push({ d: items.map((p) => p.ribs).join(''), stroke: `${layer}2` as LitSlot, width: width * 0.8, opacity: 0.75 });
    lum.push(...glowSteps(items.map((p) => p.polyps), { fill: 'abyssal' }, lumRandom));
  };

  switch (env.biome) {
    case 'forest': {
      // Temperate mixed woodland: round broadleaf crowns with conifers among them.
      const trees = midPlaces(60).map((p) => (random() < 0.55 ? broadleaf(p.x, p.y, (34 + random() * 30) * k, random) : conifer(p.x, p.y, (38 + random() * 42) * k)));
      details.push({ d: trees.filter((_, i) => i % 2 === 0).join(''), fill: 'm0' }, { d: trees.filter((_, i) => i % 2 === 1).join(''), fill: 'm1' });
      details.push({ d: frontPlaces(30).map((p) => broadleaf(p.x, p.y, 30 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(70).map((p) => tuft(p.x, p.y, 9 * k * depth(p), random)).join(''), fill: 'f0' });
      break;
    }
    case 'jungle': {
      const places = midPlaces(44);
      details.push({ d: places.filter((_, i) => i % 3 !== 0).map((p) => broadleaf(p.x, p.y, (50 + random() * 45) * k, random)).join(''), fill: 'm0' });
      details.push({ d: places.filter((_, i) => i % 3 === 0).map((p) => palm(p.x, p.y, (60 + random() * 40) * k, random() - 0.5)).join(''), fill: 'm1' });
      // Emergents: the few giants standing well above the canopy.
      details.push({ d: midPlaces(5).map((p) => broadleaf(p.x, p.y, (110 + random() * 50) * k, random)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(14).map((p) => bigLeaves(p.x, p.y, 28 * k * depth(p), random)).join(''), fill: 'f1' });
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
      // Bald cypress and dead snags hung with moss.
      const snags = midPlaces(18).map((p) => ({ p, h: (34 + random() * 40) * k }));
      details.push({ d: snags.map(({ p, h }) => deadTree(p.x, p.y, h, random)).join(''), stroke: 'm0', width: 3 * k });
      details.push({ d: snags.filter(() => random() < 0.6).map(({ p, h }) => hangingMoss(p.x + (random() - 0.5) * h * 0.3, p.y - h * (0.55 + random() * 0.3), h * 0.25, h * 0.3, random)).join(''), fill: 'm2', opacity: 0.85 });
      details.push({ d: midPlaces(20).map((p) => broadleaf(p.x, p.y, (24 + random() * 16) * k, random)).join(''), fill: 'm2' });
      details.push({ d: frontPlaces(14).map((p) => ellipse(p.x, p.y, (40 + random() * 60) * k * depth(p), 5 * k * depth(p))).join(''), fill: 'water', opacity: 0.55 });
      details.push({ d: frontPlaces(40).map((p) => reeds(p.x, p.y, 22 * k * depth(p), random)).join(''), stroke: 'f0', width: 1.6 * k });
      break;
    }
    case 'desert': {
      if (hasCacti(seed)) details.push({ d: midPlaces(10).map((p) => cactus(p.x, p.y, (20 + random() * 18) * k, random)).join(''), fill: 'plant' });
      const dunes = midPlaces(9).map((p) => mound(p.x, (160 + random() * 220) * k, (14 + random() * 22) * k * 1.2, midGround));
      // Dunes are solid ground: opaque (see-through, the hills' line showed through them).
      details.push({ d: dunes.join(''), fill: 'm0' });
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
      details.push({ d: frontPlaces(16).map((p) => stone(bedrock, p.x, p.y, 22 * k * depth(p), 12 * k * depth(p), random)).join(''), fill: 'f1' });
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
      details.push({ d: frontPlaces(40).map((p) => stone(bedrock, p.x, p.y, 12 * k * depth(p), 6 * k * depth(p), random)).join(''), fill: 'f2' });
      break;
    }
    case 'savanna': {
      // Scattered flat-topped acacias, the odd baobab, termite mounds in the golden grass.
      details.push({ d: midPlaces(14).map((p) => (random() < 0.88 ? acacia(p.x, p.y, (30 + random() * 22) * k, random) : baobab(p.x, p.y, (34 + random() * 16) * k, random))).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(8).map((p) => termiteMound(p.x, p.y, 16 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(120).map((p) => tuft(p.x, p.y, 13 * k * depth(p), random)).join(''), fill: 'f1' });
      details.push({ d: frontPlaces(5).map((p) => acacia(p.x, p.y, 40 * k * depth(p), random)).join(''), fill: 'plant' });
      for (let i = 0; i < perScreen(14); i++) {
        particles.push({ kind: 'dust', x: random() * visible, y: horizon + random() * groundDepth, size: (1.5 + random() * 1.5) * k, duration: 10 + random() * 8, delay: -random() * 18, drift: 100 + random() * 120 });
      }
      break;
    }
    case 'taiga': {
      // Endless spruce: narrow dark spires shoulder to shoulder on the hills.
      const trees = midPlaces(90).map((p) => conifer(p.x, p.y, (34 + random() * 46) * k, 0.55 + random() * 0.2));
      details.push({ d: trees.filter((_, i) => i % 2 === 0).join(''), fill: 'm0' }, { d: trees.filter((_, i) => i % 2 === 1).join(''), fill: 'm1' });
      details.push({ d: frontPlaces(20).map((p) => conifer(p.x, p.y, 34 * k * depth(p), 0.6)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(14).map((p) => stone(bedrock, p.x, p.y, 16 * k * depth(p), 9 * k * depth(p), random)).join(''), fill: 'stone' });
      details.push({ d: frontPlaces(40).map((p) => ellipse(p.x, p.y, 22 * k * depth(p), 3 * k * depth(p))).join(''), fill: 'f1', opacity: 0.6 });
      break;
    }
    case 'tundra': {
      // Treeless: snow left in the hollows of the hills, erratic boulders, lichen and sedge.
      details.push({ d: midPlaces(14).map((p) => mound(p.x, (60 + random() * 120) * k, (4 + random() * 6) * k, midGround)).join(''), fill: 'snow' });
      details.push({ d: midPlaces(8).map((p) => stone(bedrock, p.x, p.y, (14 + random() * 10) * k, (9 + random() * 6) * k, random)).join(''), fill: 'm1' });
      details.push({ d: frontPlaces(30).map((p) => ellipse(p.x, p.y, 26 * k * depth(p), 3.5 * k * depth(p))).join(''), fill: 'f2', opacity: 0.6 });
      details.push({ d: frontPlaces(12).map((p) => stone(bedrock, p.x, p.y, 18 * k * depth(p), 11 * k * depth(p), random)).join(''), fill: 'stone' });
      details.push({ d: frontPlaces(70).map((p) => tuft(p.x, p.y, 7 * k * depth(p), random)).join(''), fill: 'f0' });
      break;
    }
    case 'mediterranean': {
      // Cypresses standing dark against the hills, stone pines, olive groves, maquis.
      const r = () => random();
      details.push({
        d: midPlaces(26).map((p) => { const t = r(); return t < 0.4 ? cypress(p.x, p.y, (60 + r() * 40) * k, random) : t < 0.65 ? umbrellaPine(p.x, p.y, (44 + r() * 22) * k, random) : olive(p.x, p.y, (24 + r() * 12) * k, random); }).join(''),
        fill: 'm0',
      });
      details.push({ d: frontPlaces(26).map((p) => broadleaf(p.x, p.y, 12 * k * depth(p), random)).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(16).map((p) => stone(bedrock, p.x, p.y, 14 * k * depth(p), 8 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(40).map((p) => circle(p.x, p.y - 4 * k, 1.5 * k * depth(p))).join(''), fill: 'f1' });
      break;
    }
    case 'fungal': {
      // A forest of fungi as Earth's land had before trees: columns of Prototaxites standing over the hills,
      // bracket fungi on them, cushions of lichen and moss between; mushrooms of their real size on the
      // ground, puffballs, threads of mycelium, all of it glowing faintly at night (foxfire on the rotting
      // columns, the brackets' undersides, gills and caps), spores rising.
      details.push({ d: midPlaces(16).map((p) => mound(p.x, (40 + random() * 70) * k, (5 + random() * 7) * k, midGround)).join(''), fill: 'm2' });
      const columns = midPlaces(40).map((p) => prototaxites(p.x, p.y, (26 + random() * 70) * k, random));
      alienDraw(columns, 'm', { glow: 'foxfire', opacity: 0.75, shadeOpacity: 0.4 });
      alienDraw(frontPlaces(6).map((p) => mushroom(p.x, p.y, 14 * k * depth(p), random, 'dome')), 'f', { glow: 'foxfire' });
      alienDraw(frontPlaces(18).map((p) => mushroomCluster(p.x, p.y, 16 * k * depth(p), random)), 'f', { glow: 'foxfire' });
      alienDraw(frontPlaces(14).map((p) => puffball(p.x, p.y, 4.5 * k * depth(p), random)), 'f', { body: 'f1' });
      details.push({ d: frontPlaces(26).map((p) => ellipse(p.x, p.y, 24 * k * depth(p), 3 * k * depth(p))).join(''), fill: 'f0', opacity: 0.6 });
      lum.push(...glowSteps(frontPlaces(12).map((p) => mycelium(p.x, p.y, 26 * k * depth(p), random)), { stroke: 'foxfire', width: 0.9 * k, opacity: 0.4 }, lumRandom));
      // Spores drift up, glowing faintly.
      const spore = lumOf(env.biome, seed).foxfire;
      for (let i = 0; i < perScreen(22); i++) {
        particles.push({ kind: 'spore', x: random() * visible, y: horizon + random() * groundDepth, size: (1.5 + random() * 2) * k, duration: 12 + random() * 12, delay: -random() * 24, drift: (random() - 0.5) * 60, color: spore });
      }
      break;
    }
    case 'frond': {
      // A forest of fronds like sea pens, feathered blades on bare stalks swaying over the hills, their
      // polyps glowing blue at night; sea fans, barrel sponges and clumps of tubes below.
      const fronds = [...midPlaces(60), ...midPlaces(6)].map((p, i) => frond(p.x, p.y, (i >= 60 ? 130 + random() * 60 : 55 + random() * 80) * k, random, (random() - 0.5) * 0.7));
      frondDraw(fronds, 'm', 0.8 * k);
      details.push({ d: midPlaces(10).map((p) => fan(p.x, p.y, (24 + random() * 20) * k, random)).join(''), stroke: 'm1', width: 1.4 * k, opacity: 0.85 });
      alienDraw(frontPlaces(7).map((p) => barrel(p.x, p.y, 20 * k * depth(p), random)), 'f', { body: 'f1', shadeStroke: 1.2 * k });
      alienDraw(frontPlaces(12).map((p) => tubes(p.x, p.y, 22 * k * depth(p), random)), 'f', { glow: 'abyssal' });
      details.push({ d: frontPlaces(8).map((p) => fan(p.x, p.y, 26 * k * depth(p), random)).join(''), stroke: 'f0', width: 1.6 * k });
      frondDraw(frontPlaces(16).map((p) => frond(p.x, p.y, (30 + random() * 30) * k * depth(p), random, (random() - 0.5) * 0.6)), 'f', 1 * k);
      break;
    }
    case 'lantern': {
      // A marsh at night lit by its own life: lantern stalks hung with glowing fruit, pitcher plants with
      // glowing lips, fiddleheads uncurling, and the water glowing blue at its edges where it moves.
      const stalks = midPlaces(26).map((p) => lanternStalk(p.x, p.y, (40 + random() * 50) * k, random));
      details.push({ d: midPlaces(22).map((p) => reeds(p.x, p.y, (14 + random() * 12) * k, random)).join(''), stroke: 'm2', width: 1.4 * k });
      details.push({ d: stalks.map((p) => p.body).join(''), stroke: 'm0', width: 1.6 * k, opacity: 0.95 });
      details.push({ d: stalks.map((p) => p.shade).join(''), fill: 'm1' });
      lum.push(...glowSteps(stalks.map((p) => p.glow), { fill: 'lantern' }, lumRandom));
      alienDraw(midPlaces(8).map((p) => pitcher(p.x, p.y, (18 + random() * 16) * k, random)), 'm', { body: 'm2', glow: 'abyssal' });
      const pools = frontPlaces(14).map((p) => ({ x: p.x, y: p.y, rx: (40 + random() * 60) * k * depth(p), ry: 5 * k * depth(p) }));
      details.push({ d: pools.map((p) => ellipse(p.x, p.y, p.rx, p.ry)).join(''), fill: 'water', opacity: 0.5 });
      // The near edge of each pool glows, broken where the water is still.
      lum.push(
        ...glowSteps(
          pools.map((p) => `M${f(p.x - p.rx * 0.9)},${f(p.y + p.ry * 0.3)}Q${f(p.x - p.rx * 0.3)},${f(p.y + p.ry * 1.25)} ${f(p.x + (random() - 0.2) * p.rx * 0.6)},${f(p.y + p.ry * 0.95)}`),
          { stroke: 'abyssal', width: 1.4 * k, opacity: 0.75 },
          lumRandom,
        ),
      );
      details.push({ d: frontPlaces(30).map((p) => reeds(p.x, p.y, 20 * k * depth(p), random)).join(''), stroke: 'f0', width: 1.5 * k });
      details.push({ d: frontPlaces(14).map((p) => fiddlehead(p.x, p.y, 16 * k * depth(p), random)).join(''), stroke: 'f0', width: 1.4 * k });
      alienDraw(frontPlaces(10).map((p) => pitcher(p.x, p.y, 22 * k * depth(p), random)), 'f', { body: 'f1', glow: 'abyssal' });
      const near = frontPlaces(8).map((p) => lanternStalk(p.x, p.y, 46 * k * depth(p), random));
      details.push({ d: near.map((p) => p.body).join(''), stroke: 'f2', width: 1.8 * k });
      details.push({ d: near.map((p) => p.shade).join(''), fill: 'm1' });
      lum.push(...glowSteps(near.map((p) => p.glow), { fill: 'lantern' }, lumRandom));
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
        { d: slopePlaces(26).map((p) => stone(bedrock, p.x, p.y, (14 + random() * 20) * k * (0.6 + p.r), (8 + random() * 10) * k * (0.6 + p.r), random)).join(''), fill: 'm2' },
        { d: pebbles(near(44), k), fill: 'f0' },
        { d: near(10).map((p) => tuft(p.x, p.y, 6 * k * depth(p), random)).join(''), fill: 'f1' },
      ]);
      break;
    case 'savanna':
      layer([
        { d: slopePlaces(40).map((p) => tuft(p.x, p.y, 7 * k * (0.6 + p.r), random)).join(''), fill: 'm2' },
        { d: slopePlaces(5).map((p) => acacia(p.x, p.y, (18 + random() * 12) * k * (0.6 + p.r), random)).join(''), fill: 'm0' },
        { d: near(10).map((p) => stone(bedrock, p.x, p.y, 12 * k * depth(p), 8 * k * depth(p), random)).join(''), fill: 'stone' },
      ]);
      break;
    case 'taiga':
      layer([
        { d: slopePlaces(44).map((p) => conifer(p.x, p.y, (22 + random() * 22) * k * (0.6 + p.r), 0.6)).join(''), fill: 'm1' },
        { d: near(16).map((p) => tuft(p.x, p.y, 6 * k * depth(p), random)).join(''), fill: 'f1' },
      ]);
      break;
    case 'tundra':
      layer([
        { d: slopePlaces(12).map((p) => stone(bedrock, p.x, p.y, (10 + random() * 10) * k * (0.6 + p.r), (6 + random() * 6) * k * (0.6 + p.r), random)).join(''), fill: 'm1' },
        { d: slopePlaces(30).map((p) => tuft(p.x, p.y, 5 * k * (0.6 + p.r), random)).join(''), fill: 'm0' },
        { d: near(30).map((p) => circle(p.x, p.y - 6 * k, 1.4 * k * depth(p))).join(''), fill: 'snow' },
      ]);
      break;
    case 'mediterranean':
      layer([
        { d: slopePlaces(20).map((p) => broadleaf(p.x, p.y, (10 + random() * 8) * k * (0.6 + p.r), random)).join(''), fill: 'm1' },
        { d: slopePlaces(6).map((p) => cypress(p.x, p.y, (22 + random() * 14) * k * (0.6 + p.r), random)).join(''), fill: 'm0' },
        { d: pebbles(near(20), k), fill: 'f2' },
      ]);
      break;
    case 'fungal': {
      const small = slopePlaces(26).map((p) => prototaxites(p.x, p.y, (14 + random() * 26) * k * (0.6 + p.r), random));
      layer([{ d: small.map((p) => p.body).join(''), fill: 'm1' }, { d: small.map((p) => p.shade).join(''), fill: 'm2', opacity: 0.4 }]);
      lum.push(...glowSteps(small.map((p) => p.glow), { fill: 'foxfire', opacity: 0.8 }, lumRandom));
      layer([{ d: near(6).map((p) => brackets(p.x, p.y, 12 * k * depth(p), random).body).join(''), fill: 'f1' }]);
      break;
    }
    case 'frond': {
      const small = slopePlaces(40).map((p) => frond(p.x, p.y, (22 + random() * 30) * k * (0.6 + p.r), random, (random() - 0.5) * 0.6));
      layer([{ d: small.map((p) => p.body).join(''), fill: 'm1' }, { d: slopePlaces(10).map((p) => tubes(p.x, p.y, 10 * k * (0.6 + p.r), random).body).join(''), fill: 'm0' }]);
      lum.push(...glowSteps(small.map((p) => p.polyps), { fill: 'abyssal', opacity: 0.7 }, lumRandom));
      layer([{ d: pebbles(near(16), k), fill: 'f2' }]);
      break;
    }
    case 'lantern': {
      const small = slopePlaces(16).map((p) => lanternStalk(p.x, p.y, (16 + random() * 16) * k * (0.6 + p.r), random));
      layer([
        { d: slopePlaces(30).map((p) => reeds(p.x, p.y, 10 * k * (0.6 + p.r), random)).join(''), stroke: 'm2', width: 1.1 * k },
        { d: small.map((p) => p.body).join(''), stroke: 'm0', width: 1.2 * k },
        { d: small.map((p) => p.shade).join(''), fill: 'm1' },
      ]);
      lum.push(...glowSteps(small.map((p) => p.glow), { fill: 'lantern', opacity: 0.85 }, lumRandom));
      break;
    }
    case 'crystal':
      layer([
        { d: slopePlaces(18).map((p) => crystal(p.x, p.y, (12 + random() * 16) * k * (0.6 + p.r), (random() - 0.5) * 0.5)).join(''), fill: 'm1', opacity: 0.85 },
        { d: pebbles(near(24), k), fill: 'f2' },
      ]);
      break;
  }

  // Night life where things grow: the planet's own species of fireflies (fireflies.ts), each flashing in its
  // own way. Placed from the scene's stream as they always were; their species from a stream of their own.
  if (FIREFLY_BIOMES.includes(env.biome)) {
    const flies: Particle[] = [];
    for (let i = 0; i < perScreen(14); i++) {
      flies.push({ kind: 'firefly', x: random() * visible, y: horizon + random() * groundDepth * 0.8, size: 2.5 * k, duration: 5 + random() * 6, delay: -random() * 11, drift: (random() - 0.5) * 50 });
    }
    // Only where the air and the climate would let them live.
    particles.push(...fireflies(seed, env.biome, flies, { horizon, groundDepth, visible, k, extra: perScreen(10) }, lifeFor(env, input.temperature)));
  }

  // Weather.
  const air = env.atmosphere;
  const x = normalizedGases(air);
  const vh = input.viewportHeight;
  // Rain, snow, storms and fog come and go with the weather (weather.ts); the dust always in the air stays.
  if (air.dust > 0.15 && air.pressure > 0.003) {
    for (let i = 0; i < Math.round(14 + air.dust * 20); i++) {
      particles.push({ kind: 'dust', x: random() * visible, y: horizon + random() * (vh - horizon), size: (1.5 + random() * 2) * k, duration: 8 + random() * 8, delay: -random() * 16, drift: 140 + random() * 160 });
    }
  }

  // Clouds of the kinds the biome's sky holds (clouds.ts); the weather decides which show.
  const clouds: Cloud[] = buildClouds({ env, random: seededRandom(seed, 80), horizon, visible, scale, perScreen });

  // Stars around the pole they turn about: the one in front of the view, below the horizon (skyProjection.ts).
  const pole = starPole(input.viewportWidth, horizon, env.day.latitude);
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

  details.push(...mergeLooks(lum));
  return { far, details, glow, clouds, particles, stars: { dim, bright, pole }, aurora, palette, horizon, sea: env.biome === 'beach' ? { y: horizon } : null, lum: lumOf(env.biome, seed) };
}
