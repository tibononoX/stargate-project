// What a biome draws: the land behind the gate (lib/terrain.ts: ranges from the far land to the near hills),
// details along the near hills (trees, dunes, spires, crystals...) and on the ground (grass, rocks, waves, lava
// cracks...), stars, weather. All of it from the seed, so a planet always looks the same.
// Shapes name a palette slot rather than a colour: the scene lights the palette for the time of day.
import { auroraColors, type AuroraLook } from './aurora.ts';
import { alienPigment, averageColor, inPigment, normalizedGases, planetBody, planetGiant, plantColor, rockOf, seededRandom, surfaceTemperature, variantOf, type Biome, type Environment, type Rgb, type Variant } from '@stargate/shared';
import { bandedSpire, flowers, floater, hoodoo, iceRidge, mangrove } from './flora.ts';
import { plumeHeight } from './plumes.ts';
import type { SpringSite } from './springs.ts';

export { plantColor };
import { ridgeAt, type HillPoint } from './landscape.ts';
import { buildTerrain, groundEdge, type PlumeSource, type Range, type RangeSlot } from './terrain.ts';
import { SEA_REACH, type Coast } from './sea.ts';
import { groundLava, lavaShapes, onLava } from './lava.ts';
import { fireflies, lifeFor, type Firefly } from './fireflies.ts';
import { starPole } from './skyProjection.ts';
import { glowSteps, mergeLooks } from './glowSteps.ts';
import { barrel, brackets, fan, fiddlehead, frond, lanternStalk, mergeParts, mushroom, mushroomCluster, mycelium, pitcher, prototaxites, puffball, tubes, type Parts } from './alien.ts';
import { hasCacti, stonePalette } from './mount.ts';
import { caveCloseness, realmOf } from './realms.ts';
import { rooted } from './sway.ts';
import {
  acacia, baobab, bigLeaves, brainCoral, branchCoral, blot, broadleaf, cactus, caveBackWall, caveColumn, caveVault, circle, conifer, crystal, cypress, deadTree, ellipse, f, fern, hangingMoss, mound, olive, palm,
  kelp, pebbles as pebbleCluster, poly, reeds, rock, shrub, spire, stalagmite, stone, tableCoral, termiteMound, tuft, umbrellaPine,
} from './shapes.ts';

/** Lit by the day (multiplied by the light; the hill ones also veiled by the far air; the ranges' by their own). */
export type LitSlot = RangeSlot | 'plant' | 'bloom0' | 'bloom1' | 'snow' | 'm0' | 'm1' | 'm2' | 'f0' | 'f1' | 'f2' | 'water' | 'stone' | 'stoneTop' | 'stoneDark' | 'tree0' | 'tree1' | 'bark' | `bark${0 | 1 | 2}` | `bark${0 | 1 | 2}d` | `birch${0 | 1 | 2}` | `t${0 | 1 | 2}${'a' | 'b' | 'c'}${'s' | 'd' | 'l'}`;
/** Their own light: shown more at night. */
export const GLOW_SLOTS = ['lava', 'crystal', 'ember', 'firefly', 'spore', 'foxfire', 'abyssal', 'lantern'] as const;
export type GlowSlot = (typeof GLOW_SLOTS)[number];

/** A slot's colour, or the air's (`haze`: the horizon's colour in the light, for mist; `sky`: the sky at the
 * horizon, as still water reflects it), or the piled snow's (`cap`, `capShade` its own shade: lib/snowCaps.ts). */
export type Paint = LitSlot | GlowSlot | 'haze' | 'sky' | 'cap' | 'capShade';

export type Shape = {
  d: string;
  fill?: Paint;
  stroke?: Paint;
  width?: number;
  opacity?: number;
  /** A CSS class for an animation (lava pulse, wave shimmer). */
  className?: string;
  /** A path it is drawn inside of (snow on a mountain, beds in a cliff: never past its outline). */
  clip?: string;
  /** Filled from nothing at y = fade[0] to its full colour at y = fade[1] (mist in a valley). */
  fade?: [number, number];
  /** Filled from its full colour at its centre to nothing at its edge (a glow in the air). */
  halo?: boolean;
  /** Its own light: shown more at night (a fifth of it by day), as the glow layer is. */
  night?: boolean;
  /** Filled with a tile repeated (a canopy, bushes, cracks, ripples: lib/terrain.ts), drawn once by the browser. */
  texture?: { d: string; w: number; h: number; fill: Paint };
  /** Something solid snow piles up on, this many px at the most (lib/snowCaps.ts): drawn by the graphics card only. */
  cap?: number;
  /** It lies flat on the near ground (pebbles, flowers, cracks): under its water and its snow (lib/mount.ts). */
  flat?: boolean;
};

export type Particle = {
  kind: 'snow' | 'rain' | 'ember' | 'ash' | 'dust' | 'spore' | 'firefly' | 'mote';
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
  /** The land behind the near hills (lib/terrain.ts), then the near hills with what stands on them. */
  far: Shape[];
  hills: Shape[];
  /** What stands on the near ground. */
  details: Shape[];
  glow: Shape[];
  particles: Particle[];
  /** One path of tiny dots per brightness, around the pole. */
  stars: { dim: string; bright: string; pole: { x: number; y: number } };
  /** The aurora, where the planet has one: its colour for the CSS fallback, its look (lib/aurora.ts), a gas giant's moon. */
  aurora: { color: string; look: AuroraLook; giant: boolean } | null;
  /** The unlit colours of the lit slots. */
  palette: Record<LitSlot, Rgb>;
  /** The y of the horizon (eye level), px. */
  horizon: number;
  /** The near ground's outline, a CSS clip path (polygon, % of the box). */
  ground: string;
  /**
   * Each range, by slot number, far to near: its air (0 to 1: how much its distance veils it), how steep its faces are
   * (degrees), where it stands, how far and how high (km), its skyline (px); `end`: how many of the far land's shapes are
   * drawn once it is (null: the near hills).
   */
  ranges: (Pick<Range, 'air' | 'steep' | 'place' | 'distance' | 'elevation' | 'skyline'> & { end: number | null })[];
  /**
   * A beach's sea, from the horizon (y, px) to its sand: where the still water's edge runs (px under the horizon, across
   * what shows: lib/sea.ts); how high the land on its horizon stands over it (px). `surf`: its glints and its foam as the browser draws them, where the graphics card doesn't.
   */
  sea: { y: number; coast: Coast; land: number; surf: Shape[] } | null;
  /**
   * A cavern's opening to the sky (its vault's hole, px), where the sky shows through: a shaft of daylight, which
   * falls (lib/realms.ts shaftBeam) as the sun stands, onto the floor about `floor` (y, px), `depth` its depth.
   */
  opening: { x: number; y: number; rx: number; ry: number; floor: number; depth: number; outline: [number, number][] } | null;
  /** The colours this planet's living things glow in, where the seed changes them (alien worlds). */
  lum: Partial<Record<GlowSlot, string>>;
  /**
   * Smoke and steam rising from the land (lib/terrain.ts PlumeSource, made by lib/plumes.ts; the graphics card's
   * alone): drawn after `at` shapes of its land layer (the far land, the near hills: its range's last; or what
   * stands on the near ground: a geyser's, a hot pool's).
   */
  plumes: { source: PlumeSource; layer: 'far' | 'hills' | 'details'; at: number }[];
  /**
   * Hot springs on the near ground (lib/springs.ts; the graphics card's alone): drawn after `at` of its details;
   * `life` whether something lives in them (their mats) or only minerals colour them.
   */
  springs: { site: SpringSite; life: boolean; at: number }[];
};

/** In how many places a sea's edge is known across the view. */
const COAST = 128;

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
  /** Surface temperature in the planet's season, °C (`seasonalTemperature`): what can live. */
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

/** A flower or seed head of radius `r`, `up` px over the ground, on a stalk too fine to draw: it sways as grass `h` px high does. */
const headAt = (x: number, y: number, up: number, r: number, h: number) => rooted('grass', x, y, Math.max(h, up + r), circle(x, y - up, r));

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
const FIREFLY_BIOMES: Biome[] = ['forest', 'jungle', 'swamp', 'plains', 'savanna', 'mediterranean', 'fungal', 'frond', 'lantern', 'heath', 'floaters'];

/** What glows on the alien worlds, by seed: foxfire green or teal, blue polyps, amber or coral fruit. */
function lumOf(biome: Biome, seed: number): Partial<Record<GlowSlot, string>> {
  const random = seededRandom(seed, 32);
  const pick = (list: string[]) => list[Math.floor(random() * list.length)]!;
  if (biome === 'fungal') return { foxfire: pick(['#9dff6a', '#6affc0', '#c4ff5a', '#7ae8ff']) };
  if (biome === 'frond') return { abyssal: pick(['#5ad8ff', '#6affd8', '#8aa8ff', '#9a8aff']) };
  if (biome === 'lantern') return { lantern: pick(['#ffc46a', '#ff8a6a', '#d8ff6a', '#ffd88a']), abyssal: pick(['#4fc8ff', '#5affe0', '#6a9aff']) };
  // The floaters' bladders glow softly inside; the spires' tips burn like lamps.
  if (biome === 'floaters') return { abyssal: pick(['#ffc8f0', '#c0f0ff', '#e0ffc0', '#ffe0b0']) };
  if (biome === 'spires') return { lantern: pick(['#ffb05a', '#ff7a8a', '#b0ff8a', '#8ad8ff']) };
  return {};
}

const toHex = (c: Rgb) => `#${[c.r, c.g, c.b].map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, '0')).join('')}`;

/** An alien world's things to draw in, from its own pigment (palette.ts `alienPigment`). */
function alienColors(biome: Biome, seed: number): { m: string[]; f: string[] } {
  const p = alienPigment(biome, seed);
  // Fungal: the columns in the fungus's colour and a paler one, lichen and moss darker; on the ground humus, pale caps.
  if (biome === 'fungal') return { m: [toHex(p), toHex(mix(p, hex('#d8ccb4'), 0.35)), toHex(mix(shade(p, 0.55), hex('#4a5a3a'), 0.4))], f: ['#4a3c40', toHex(mix(p, hex('#d8cab0'), 0.6)), '#2c2426'] };
  if (biome === 'frond') return { m: [toHex(p), toHex(shade(p, 1.25)), toHex(shade(p, 0.55))], f: [toHex(shade(p, 0.9)), toHex(mix(p, hex('#c8b898'), 0.45)), '#3a3430'] };
  // Floaters: the bladders' skin, its lit patch, their tethers; moss below. Spires: their shells, paler bands.
  if (biome === 'floaters') return { m: [toHex(p), toHex(mix(p, hex('#ffffff'), 0.45)), toHex(shade(p, 0.55))], f: ['#4a6a3e', toHex(mix(p, hex('#6a8a5a'), 0.6)), '#3a4a30'] };
  if (biome === 'spires') return { m: [toHex(p), toHex(mix(p, hex('#f0e8d8'), 0.5)), toHex(shade(p, 0.6))], f: [toHex(mix(p, hex('#d8c4a0'), 0.4)), toHex(shade(p, 0.85)), '#8a7a64'] };
  return { m: ['#1c2a28', '#c8b07a', toHex(shade(p, 0.8))], f: ['#2c3c34', toHex(mix(p, hex('#7a3a4a'), 0.55)), '#1a2220'] };
}

const ALIEN: Biome[] = ['fungal', 'frond', 'lantern', 'floaters', 'spires'];

/** The colours of what each biome draws (the alien worlds' come from their seed: `alienColors`). */
type EarthBiome = Exclude<Biome, 'fungal' | 'frond' | 'lantern' | 'floaters' | 'spires'>;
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
  heath: { m: ['#5a4a52', '#6a5a3a', '#7a756e'], f: ['#7a4a6a', '#5a5a3a', '#4a3a2a'] },
  saltflat: { m: ['#c8b08a', '#a89070', '#8a7a64'], f: ['#e8e4dc', '#d8d2c8', '#a8a298'] },
  geothermal: { m: ['#2e4a2e', '#6a7a4a', '#c8bca0'], f: ['#d89040', '#c8c0a8', '#5a7a4a'] },
  // The sea floor's kelp and growth over sand; a cave's rock, its flowstone paler.
  undersea: { m: ['#5a5a32', '#7a6a3a', '#3a4436'], f: ['#c8bca0', '#a89a80', '#6a6458'] },
  cavern: { m: ['#4a443c', '#6a6258', '#2e2a26'], f: ['#4a443e', '#6a6258', '#2e2a26'] },
  // An ice cave's ice: dense blue, airy white, grit-darkened.
  icecave: { m: ['#6aa4c4', '#a8d0e4', '#3e6a84'], f: ['#8ab8d0', '#c8e2ee', '#5a7a8a'] },
};

/** What a variant changes in what its biome draws. */
const VARIANT_COLORS: Partial<Record<Variant, { m: string[]; f: string[] }>> = {
  spring: { m: ['#5a8a3a', '#7aa84a', '#4a3a28'], f: ['#6a9a3a', '#8ab84a', '#6b6258'] },
  autumn: { m: ['#b8602a', '#c89a3a', '#8a3a24'], f: ['#a8602a', '#c88a3a', '#6a4a30'] },
  winter: { m: ['#5a504a', '#2e3e2e', '#7a6e64'], f: ['#cfd8e0', '#e8eef4', '#8a8a86'] },
  thaw: { m: ['#2a3e2a', '#7a9a4a', '#5a5a4a'], f: ['#6a6a4a', '#d8dce0', '#7a6a54'] },
  snowbound: { m: ['#3a4a40', '#d8e0e8', '#5a5a5a'], f: ['#dfe6ee', '#f2f6fa', '#9aa0a8'] },
  fall: { m: ['#a84a2e', '#c8783a', '#7a5a3a'], f: ['#a8502e', '#d89a4a', '#7a4a32'] },
  polar: { m: ['#dfe8f0', '#b8c8d8', '#f4f8fb'], f: ['#eef3f8', '#d8e4ee', '#a8b8c8'] },
  lakes: { m: ['#5a6a40', '#7a7a50', '#5a4a3a'], f: ['#6a6a44', '#c8c4a8', '#8a4a3a'] },
  larch: { m: ['#c89a3a', '#2a4a2e', '#5a5a4a'], f: ['#8a7a3a', '#b89a4a', '#9a9a88'] },
  green: { m: ['#3e6a2e', '#6a8a3a', '#8a7a4a'], f: ['#6a8a3a', '#8aa848', '#7a5a3a'] },
  canyon: { m: ['#a85a34', '#c88a5a', '#6a4a34'], f: ['#8a4a30', '#c87a4a', '#5a4a3a'] },
  glass: { m: ['#3a3448', '#6a5a8a', '#24202c'], f: ['#2a2630', '#5a4a7a', '#1a1820'] },
  cliffs: { m: ['#3a4a3a', '#6a6a5e', '#8a8680'], f: ['#6a6862', '#a8a49a', '#4a4844'] },
  lava: { m: ['#1e1a1a', '#2e2624', '#3a302c'], f: ['#1a1616', '#2e2624', '#4a3a34'] },
  mangrove: { m: ['#2a4a2a', '#3a5a32', '#4a3a28'], f: ['#4a5a32', '#3a4a3a', '#5a4a32'] },
  // Corals in their colours (pink, orange, purple); the deep's grey silt and dark rock.
  coral: { m: ['#d8607a', '#f0a048', '#9a6ac8'], f: ['#e0d4b4', '#c8b898', '#8a7a68'] },
  abyss: { m: ['#2a3440', '#3a4450', '#1a2028'], f: ['#5a5a58', '#6a6a66', '#3a3a38'] },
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
  let random = seededRandom(seed, 10);
  const scale = input.viewportWidth > 650 ? 1 : input.viewportWidth / 638;
  const visible = Math.min(input.width, input.viewportWidth);
  const box = { width: input.width, height: input.height, visible };
  const terrain = buildTerrain({ seed, environment: env, width: input.width, height: input.height, viewportWidth: input.viewportWidth, temperature: surfaceTemperature(env), gravity: planetBody(env, seed).gravity });
  // What stands on the near hills stands on their skyline (a beach's: the sea's horizon); the rest on the ground.
  const mid = terrain.nearRidge;
  const ground = groundEdge(seed, input.viewportWidth, env.biome, input.height);
  const front = ground;
  const horizon = terrain.horizon;
  const density = env.detail;
  const perScreen = (n: number) => Math.round(n * density * (visible / 1920) * (0.5 + 0.5 * scale));

  // The near hills' own colour (what covers them), for the trees on them to be drawn in its family.
  const nearest = terrain.ranges.find((r) => r.place === 'near');
  const midColor = terrain.cover[nearest ? nearest.zones[0]!.cover : terrain.cover.cover];
  const frontColor = averageColor(input.colors.front);
  const variant = variantOf(env, seed);
  const base = VARIANT_COLORS[variant] ?? (ALIEN.includes(env.biome) ? alienColors(env.biome, seed) : BIOME_COLORS[env.biome as EarthBiome]);
  // Flowers of a meadow (and of any grass): two colours by seed.
  const bloom = seededRandom(seed, 37);
  const BLOOMS = ['#e8d84a', '#e86a8a', '#f2f0ea', '#8a6ae8', '#e8783a', '#5a8ae8', '#d84a4a'];
  const bloomA = BLOOMS[Math.floor(bloom() * BLOOMS.length)]!;
  const bloomB = BLOOMS[Math.floor(bloom() * BLOOMS.length)]!;
  const plants = plantColor(env.star.temperature, env.star.insolation);
  const leafy = ['forest', 'jungle', 'plains', 'swamp', 'savanna', 'taiga', 'tundra', 'mediterranean'].includes(env.biome);
  const bedrock = rockOf(env, seed);
  // A green drawn for the Sun's light, carried over to this planet's plants (shared `inPigment`: a darker or a paler
  // green keeps its place among the others), then half towards them.
  const pigment = (c: Rgb) => mix(inPigment(c, plants), plants, 0.55);
  const slot = (c: string, layer: Rgb, k: number) => {
    const color = leafy && c.startsWith('#') && hex(c).g > hex(c).r ? pigment(hex(c)) : hex(c);
    return shade(mix(color, layer, 0.3), k);
  };
  const palette: Record<LitSlot, Rgb> = {
    ...terrain.palette,
    // Green things on any ground (cacti, shrubs, ferns on lava), the colour plants take under this star.
    plant: shade(mix(pigment(hex('#4f6a3a')), frontColor, 0.15), 1),
    snow: hex('#eef3f7'),
    m0: slot(base.m[0]!, midColor, 0.9),
    m1: slot(base.m[1]!, midColor, 1),
    m2: slot(base.m[2]!, midColor, 0.85),
    f0: slot(base.f[0]!, frontColor, 0.95),
    f1: slot(base.f[1]!, frontColor, 1.05),
    f2: slot(base.f[2]!, frontColor, 0.9),
    water: mix(frontColor, hex('#ffffff'), 0.35),
    bloom0: hex(bloomA),
    bloom1: hex(bloomB),
    ...stonePalette(env.biome, bedrock),
    // The trees near the gate: the far trees' colours, not veiled by the air.
    tree0: slot(base.m[0]!, midColor, 0.8),
    tree1: slot(base.m[1]!, midColor, 1.05),
    bark: shade(mix(hex('#4a3828'), midColor, 0.12), 1),
    ...treePalette(slot(base.m[0]!, midColor, 0.85), shade(mix(hex('#4a3828'), midColor, 0.12), 1)),
  } as Record<LitSlot, Rgb>;

  const far: Shape[] = [...terrain.far];
  const hills: Shape[] = [...terrain.near];
  const details: Shape[] = [];
  const surf: Shape[] = [];
  const glow: Shape[] = [];
  const particles: Particle[] = [];
  const k = scale;
  // A cavern's opening to the sky, where daylight comes in (its 'shaft' look): high in its vault.
  const opening =
    realmOf(env) === 'cavern' && (variant === 'shaft' || variant === 'moulin')
      ? (() => {
          const o = seededRandom(seed, 162);
          const depth = Math.max(40, input.viewportHeight - (ridgeAt(ground, 50) / 100) * input.height);
          return { x: visible * (0.25 + 0.5 * o()), y: horizon * (0.06 + 0.05 * o()), rx: visible * (0.05 + 0.04 * o()), ry: horizon * (0.05 + 0.03 * o()), floor: horizon + depth * 0.55, depth, outline: [] as [number, number][] };
        })()
      : null;

  // Smoke and steam over the land: each drawn after its range's shapes (the far land's, or the near hills' own, before
  // what stands on them), so that the nearer ranges hide it.
  const nearRange = terrain.ranges.length > 0 && terrain.ranges[terrain.ranges.length - 1]!.place === 'near' ? terrain.ranges.length - 1 : -1;
  // How many of the far land's shapes are drawn once that range is.
  const endOf = (range: number) => terrain.ranges.slice(0, range + 1).reduce((n, r, i) => (i === nearRange ? n : n + r.shapes.length), 0);
  const springs: SceneGeometry['springs'] = [];
  const plumes: SceneGeometry['plumes'] = terrain.plumes.map((source) =>
    source.range === nearRange
      ? { source, layer: 'hills', at: terrain.near.length }
      : { source, layer: 'far', at: endOf(source.range) },
  );

  // Along the far hills' ridge (and the ridge's height at any x, for shapes wider than a trunk).
  const midGround = (x: number) => (ridgeAt(mid, (x / input.width) * 100) / 100) * input.height;
  const midPlaces = (n: number) => along(mid, box, perScreen(n), random);
  // On the ground, from its ridge down to the bottom of the screen.
  const groundDepth = Math.max(40, input.viewportHeight - (ridgeAt(front, 50) / 100) * input.height);
  // `reach`: a solid thing's spread at the ground's top (px; bigger nearer): it keeps clear of the others already there
  // (the owner's rule, 2026-12-05: nothing put on top of another, nor half behind it). None: flat or slight things
  // (grass, patches, pools, reeds), which lie anywhere.
  const taken: { x: number; y: number; r: number }[] = [];
  // (A beach's begins where its waves don't come.)
  const dry = env.biome === 'beach' ? (SEA_REACH - 8) * k : 0;
  const frontPlaces = (n: number, reach?: number) =>
    along(front, box, perScreen(n), random)
      .map((p) => ({ x: p.x, y: p.y + dry + Math.pow(random(), 1.6) * (groundDepth * 0.9 - dry) }))
      .filter((p) => {
        if (reach === undefined) return true;
        const r = reach * k * depth(p);
        if (!taken.every((o) => Math.abs(o.x - p.x) > (o.r + r) * 0.85 || Math.abs(o.y - p.y) > (o.r + r) * 0.3)) return false;
        taken.push({ x: p.x, y: p.y, r });
        return true;
      });
  const depth = (p: Place) => 1 + ((p.y - (ridgeAt(front, 50) / 100) * input.height) / groundDepth) * 1.5;

  // What glows of its own: drawn over everything the biome draws, each plant lighting up at a step of its own
  // as night falls (glowSteps.ts, app.css .scene-lum), from a random stream of its own.
  const lum: Shape[] = [];
  const lumHills: Shape[] = [];
  const lumRandom = seededRandom(seed, 16);
  /** Alien plants in the far hills' colours (`m`) or the ground's (`f`): bodies in two tones, their
   * darker side, their glow. */
  const alienDraw = (items: Parts[], layer: 'm' | 'f', o: { body?: LitSlot; glow?: GlowSlot; opacity?: number; shadeStroke?: number; shadeOpacity?: number } = {}) => {
    const tone = (i: number) => (o.body ?? (`${layer}${i % 2}` as LitSlot));
    const into = layer === 'm' ? hills : details;
    for (const t of [0, 1]) into.push({ d: items.filter((_, i) => i % 2 === t).map((p) => p.body).join(''), fill: tone(t) });
    const shadeSlot = `${layer}2` as LitSlot;
    into.push(o.shadeStroke ? { d: mergeParts(items).shade, stroke: shadeSlot, width: o.shadeStroke, opacity: 0.7 } : { d: mergeParts(items).shade, fill: shadeSlot, opacity: o.shadeOpacity ?? 0.85 });
    if (o.glow) (layer === 'm' ? lumHills : lum).push(...glowSteps(items.map((p) => p.glow), { fill: o.glow, opacity: o.opacity }, lumRandom));
  };
  /** Fronds: blades in two tones, their branches and midribs, the glowing polyps. */
  const frondDraw = (items: ReturnType<typeof frond>[], layer: 'm' | 'f', width: number) => {
    const into = layer === 'm' ? hills : details;
    for (const t of [0, 1]) into.push({ d: items.filter((_, i) => i % 2 === t).map((p) => p.body).join(''), fill: `${layer}${t}` as LitSlot });
    into.push({ d: items.map((p) => p.ribs).join(''), stroke: `${layer}2` as LitSlot, width: width * 0.8, opacity: 0.75 });
    (layer === 'm' ? lumHills : lum).push(...glowSteps(items.map((p) => p.polyps), { fill: 'abyssal' }, lumRandom));
  };

  switch (env.biome) {
    case 'forest': {
      // Temperate mixed woodland: round broadleaf crowns with conifers among them.
      const trees = midPlaces(60).map((p) => (random() < 0.55 ? broadleaf(p.x, p.y, (34 + random() * 30) * k, random) : conifer(p.x, p.y, (38 + random() * 42) * k)));
      hills.push({ d: trees.filter((_, i) => i % 2 === 0).join(''), fill: 'm0' }, { d: trees.filter((_, i) => i % 2 === 1).join(''), fill: 'm1' });
      details.push({ d: frontPlaces(30, 14).map((p) => broadleaf(p.x, p.y, 30 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(70).map((p) => tuft(p.x, p.y, 9 * k * depth(p), random)).join(''), fill: 'f0' });
      break;
    }
    case 'jungle': {
      const places = midPlaces(44);
      hills.push({ d: places.filter((_, i) => i % 3 !== 0).map((p) => broadleaf(p.x, p.y, (50 + random() * 45) * k, random)).join(''), fill: 'm0' });
      hills.push({ d: places.filter((_, i) => i % 3 === 0).map((p) => palm(p.x, p.y, (60 + random() * 40) * k, random() - 0.5)).join(''), fill: 'm1' });
      // Emergents: the few giants standing well above the canopy.
      hills.push({ d: midPlaces(5).map((p) => broadleaf(p.x, p.y, (110 + random() * 50) * k, random)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(14, 14).map((p) => bigLeaves(p.x, p.y, 28 * k * depth(p), random)).join(''), fill: 'f1' });
      details.push({ d: frontPlaces(40, 8).map((p) => fern(p.x, p.y, 22 * k * depth(p))).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(30, 12).map((p) => palm(p.x, p.y, 45 * k * depth(p), random() - 0.5)).join(''), fill: 'f1' });
      break;
    }
    case 'plains': {
      hills.push({ d: midPlaces(12).map((p) => broadleaf(p.x, p.y, (26 + random() * 24) * k, random)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(110).map((p) => tuft(p.x, p.y, 10 * k * depth(p), random)).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(40).map((p) => headAt(p.x, p.y, 3 * k, 2.2 * k * depth(p), 8 * k * depth(p))).join(''), fill: 'f1' });
      break;
    }
    case 'swamp': {
      if (variant === 'mangrove') {
        // Mangroves on their stilt roots, standing in the water; young ones near the gate.
        const trees = midPlaces(34).map((p) => mangrove(p.x, p.y, (26 + random() * 26) * k, random));
        hills.push({ d: trees.map((t) => t.roots).join(''), stroke: 'm2', width: 1.6 * k }, { d: trees.map((t) => t.crown).join(''), fill: 'm0' });
        details.push({ d: frontPlaces(14).map((p) => blot(p.x, p.y, (40 + random() * 60) * k * depth(p), 5 * k * depth(p))).join(''), fill: 'water', opacity: 0.55 });
        const young = frontPlaces(12, 20).map((p) => mangrove(p.x, p.y, 26 * k * depth(p), random));
        details.push({ d: young.map((t) => t.roots).join(''), stroke: 'f2', width: 1.4 * k }, { d: young.map((t) => t.crown).join(''), fill: 'tree0' });
        break;
      }
      // Bald cypress and dead snags hung with moss.
      const snags = midPlaces(18).map((p) => ({ p, h: (34 + random() * 40) * k }));
      hills.push({ d: snags.map(({ p, h }) => deadTree(p.x, p.y, h, random)).join(''), stroke: 'm0', width: 3 * k });
      hills.push({ d: snags.filter(() => random() < 0.6).map(({ p, h }) => rooted('bare', p.x, p.y, h, hangingMoss(p.x + (random() - 0.5) * h * 0.3, p.y - h * (0.55 + random() * 0.3), h * 0.25, h * 0.3, random))).join(''), fill: 'm2', opacity: 0.85 });
      hills.push({ d: midPlaces(20).map((p) => broadleaf(p.x, p.y, (24 + random() * 16) * k, random)).join(''), fill: 'm2' });
      details.push({ d: frontPlaces(14).map((p) => blot(p.x, p.y, (40 + random() * 60) * k * depth(p), 5 * k * depth(p))).join(''), fill: 'water', opacity: 0.55 });
      details.push({ d: frontPlaces(40).map((p) => reeds(p.x, p.y, 22 * k * depth(p), random)).join(''), stroke: 'f0', width: 1.6 * k });
      break;
    }
    case 'desert': {
      if (hasCacti(seed)) hills.push({ d: midPlaces(10).map((p) => cactus(p.x, p.y, (20 + random() * 18) * k, random)).join(''), fill: 'plant' });
      details.push({ d: frontPlaces(26).map((p) => `M${f(p.x - 60 * k)},${f(p.y)}q${f(30 * k)},${f(-5 * k)} ${f(60 * k)},0t${f(60 * k)},0`).join(''), stroke: 'f1', width: 2 * k, opacity: 0.6 });
      details.push({ d: frontPlaces(16, 9).map((p) => rock(p.x, p.y, 14 * k * depth(p), 8 * k * depth(p), random)).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(10).map((p) => tuft(p.x, p.y, 7 * k * depth(p), random)).join(''), fill: 'f2' });
      break;
    }
    case 'ice': {
      if (variant === 'pack') {
        // A frozen sea: pressure ridges of ice blocks across the floes, the floes' edges.
        hills.push({ d: midPlaces(18).map((p) => iceRidge(p.x, p.y + 2 * k, (40 + random() * 70) * k, random)).join(''), fill: 'm0' });
        details.push({ d: frontPlaces(16).map((p) => blot(p.x, p.y, 60 * k * depth(p), 4 * k * depth(p))).join(''), fill: 'f0', opacity: 0.8 });
        details.push({ d: frontPlaces(9, 26).map((p) => iceRidge(p.x, p.y, 50 * k * depth(p), random)).join(''), fill: 'f1' });
        break;
      }
      hills.push({ d: midPlaces(20).map((p) => spire(p.x, p.y, (30 + random() * 50) * k, random)).join(''), fill: 'm0' });
      hills.push({ d: midPlaces(14).map((p) => mound(p.x, (100 + random() * 140) * k, 12 * k, midGround)).join(''), fill: 'm2' });
      details.push({ d: frontPlaces(18).map((p) => blot(p.x, p.y, 50 * k * depth(p), 5 * k * depth(p))).join(''), fill: 'f0', opacity: 0.85 });
      details.push({ d: frontPlaces(16, 6).map((p) => crystal(p.x, p.y, 12 * k * depth(p), (random() - 0.5) * 0.4)).join(''), fill: 'f1' });
      break;
    }
    case 'beach': {
      // The sea as the browser draws it (the graphics card has its own, lib/sea.ts): glints on the water, more and finer
      // towards the horizon; the shore along the sand's edge, wet sand darker below it and surf above, a second line of
      // foam further out. (Its palms stand round the gate: lib/mount.ts.)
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
      surf.push({ d: glints.join(''), stroke: 'water', width: 1.1 * k, opacity: 0.55, className: 'scene-shimmer' });
      const line = (dy: (x: number) => number) => {
        const pts: string[] = [];
        for (let x = 0; x <= input.width; x += 12) pts.push(`${f(x)},${f(shore(x) + dy(x))}`);
        return pts;
      };
      const p1 = random() * 6;
      const p2 = random() * 6;
      const wet = [...line(() => 1), ...line((x) => (6 + 3 * Math.sin(x / 70 + p1)) * k).reverse()];
      surf.push({ d: `M${wet.join('L')}Z`, fill: 'f0', opacity: 0.55 });
      surf.push({ d: `M${line((x) => (-1.5 - 1.5 * Math.sin(x / 45 + p2)) * k).join('L')}`, stroke: 'water', width: 2.4 * k, opacity: 0.9, className: 'scene-shimmer' });
      const out = Math.min(reach * 0.4, 14 * k);
      surf.push({ d: `M${line((x) => -out - 2 * k * Math.sin(x / 33 + p1)).join('L')}`, stroke: 'water', width: 1.4 * k, opacity: 0.5, className: 'scene-shimmer' });
      if (variant === 'cliffs') details.push({ d: frontPlaces(16, 12).map((p) => stone(bedrock, p.x, p.y, 16 * k * depth(p), 9 * k * depth(p), random)).join(''), fill: 'stone' });
      details.push({ d: frontPlaces(20).map((p) => tuft(p.x, p.y, 8 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(16).map((p) => ellipse(p.x, p.y, 2 * k * depth(p), 1.2 * k * depth(p))).join(''), fill: 'f1' });
      break;
    }
    case 'volcanic': {
      hills.push({ d: midPlaces(22).map((p) => spire(p.x, p.y, (24 + random() * 40) * k, random)).join(''), fill: 'm0' });
      // A lava world's channels and lakes (lib/lava.ts), under everything else on the ground: nothing stands in them.
      const lava = variant === 'lava' ? groundLava(seed, input.width, input.height, input.viewportWidth) : null;
      if (lava) {
        const edge = front.map((p) => `${f((p.x / 100) * input.width)},${f((p.y / 100) * input.height)}`);
        details.push(...lavaShapes(lava, { crust: 'f0', bank: 'f1', random: seededRandom(seed, 45), clip: `M${edge.join('L')}L${f(input.width)},${f(input.height)}L0,${f(input.height)}Z` }));
      }
      const dry = (p: Place, reach: number) => !onLava(lava, p.x, p.y, reach);
      details.push({ d: frontPlaces(16).filter((p) => dry(p, 16 * k * depth(p))).map((p) => stone(bedrock, p.x, p.y, 22 * k * depth(p), 12 * k * depth(p), random)).join(''), fill: 'f1' });
      const cracks = frontPlaces(12).filter((p) => dry(p, 80 * k)).map((p) => {
        let d = `M${f(p.x)},${f(p.y)}`;
        for (let i = 0; i < 5; i++) d += `l${f((10 + random() * 26) * k)},${f((random() - 0.5) * 10 * k)}`;
        return d;
      });
      glow.push({ d: cracks.join(''), stroke: 'lava', width: 2.6 * k, className: 'scene-pulse' });
      if (lava) {
        // Glowing cracks in the black crust between the flows.
        glow.push({ d: frontPlaces(16).filter((p) => dry(p, 50 * k * depth(p))).map((p) => { let d = `M${f(p.x)},${f(p.y)}`; for (let i = 0; i < 4; i++) d += `l${f((8 + random() * 20) * k * depth(p))},${f((random() - 0.5) * 8 * k)}`; return d; }).join(''), stroke: 'lava', width: 2 * k, className: 'scene-pulse' });
      }
      for (let i = 0; i < perScreen(variant === 'lava' ? 40 : 18); i++) {
        particles.push({ kind: 'ember', x: random() * visible, y: horizon + random() * groundDepth, size: (2 + random() * 2.5) * k, duration: 6 + random() * 6, delay: -random() * 12, drift: (random() - 0.5) * 60 });
      }
      break;
    }
    case 'rocky': {
      hills.push({ d: midPlaces(16).map((p) => rock(p.x, p.y, (40 + random() * 50) * k, (18 + random() * 22) * k, random, midGround)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(40, 12).map((p) => stone(bedrock, p.x, p.y, 12 * k * depth(p), 6 * k * depth(p), random)).join(''), fill: 'f2' });
      break;
    }
    case 'savanna': {
      // Scattered flat-topped acacias, the odd baobab, termite mounds in the golden grass.
      hills.push({ d: midPlaces(14).map((p) => (random() < 0.88 ? acacia(p.x, p.y, (30 + random() * 22) * k, random) : baobab(p.x, p.y, (34 + random() * 16) * k, random))).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(8, 10).map((p) => termiteMound(p.x, p.y, 16 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(120).map((p) => tuft(p.x, p.y, 13 * k * depth(p), random)).join(''), fill: 'f1' });
      details.push({ d: frontPlaces(5, 16).map((p) => acacia(p.x, p.y, 40 * k * depth(p), random)).join(''), fill: 'plant' });
      for (let i = 0; i < perScreen(14); i++) {
        particles.push({ kind: 'dust', x: random() * visible, y: horizon + random() * groundDepth, size: (1.5 + random() * 1.5) * k, duration: 10 + random() * 8, delay: -random() * 18, drift: 100 + random() * 120 });
      }
      break;
    }
    case 'taiga': {
      // Endless spruce: narrow dark spires shoulder to shoulder on the hills.
      const trees = midPlaces(90).map((p) => conifer(p.x, p.y, (34 + random() * 46) * k, 0.55 + random() * 0.2));
      hills.push({ d: trees.filter((_, i) => i % 2 === 0).join(''), fill: 'm0' }, { d: trees.filter((_, i) => i % 2 === 1).join(''), fill: 'm1' });
      details.push({ d: frontPlaces(20, 10).map((p) => conifer(p.x, p.y, 34 * k * depth(p), 0.6)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(14, 12).map((p) => stone(bedrock, p.x, p.y, 16 * k * depth(p), 9 * k * depth(p), random)).join(''), fill: 'stone' });
      details.push({ d: frontPlaces(40).map((p) => blot(p.x, p.y, 22 * k * depth(p), 3 * k * depth(p))).join(''), fill: 'f1', opacity: 0.6 });
      break;
    }
    case 'tundra': {
      // Treeless: snow left in the hollows of the hills, erratic boulders, lichen and sedge.
      hills.push({ d: midPlaces(8).map((p) => stone(bedrock, p.x, p.y, (14 + random() * 10) * k, (9 + random() * 6) * k, random)).join(''), fill: 'm1' });
      details.push({ d: frontPlaces(30).map((p) => blot(p.x, p.y, 26 * k * depth(p), 3.5 * k * depth(p))).join(''), fill: 'f2', opacity: 0.6 });
      details.push({ d: frontPlaces(12, 12).map((p) => stone(bedrock, p.x, p.y, 18 * k * depth(p), 11 * k * depth(p), random)).join(''), fill: 'stone' });
      details.push({ d: frontPlaces(70).map((p) => tuft(p.x, p.y, 7 * k * depth(p), random)).join(''), fill: 'f0' });
      break;
    }
    case 'mediterranean': {
      // Cypresses standing dark against the hills, stone pines, olive groves, maquis.
      const r = () => random();
      hills.push({
        d: midPlaces(26).map((p) => { const t = r(); return t < 0.4 ? cypress(p.x, p.y, (60 + r() * 40) * k, random) : t < 0.65 ? umbrellaPine(p.x, p.y, (44 + r() * 22) * k, random) : olive(p.x, p.y, (24 + r() * 12) * k, random); }).join(''),
        fill: 'm0',
      });
      details.push({ d: frontPlaces(26, 14).map((p) => broadleaf(p.x, p.y, 12 * k * depth(p), random)).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(16, 12).map((p) => stone(bedrock, p.x, p.y, 14 * k * depth(p), 8 * k * depth(p), random)).join(''), fill: 'f2' });
      details.push({ d: frontPlaces(40).map((p) => headAt(p.x, p.y, 4 * k, 1.5 * k * depth(p), 8 * k * depth(p))).join(''), fill: 'f1' });
      break;
    }
    case 'fungal': {
      // A forest of fungi as Earth's land had before trees: columns of Prototaxites standing over the hills,
      // bracket fungi on them, cushions of lichen and moss between; mushrooms of their real size on the
      // ground, puffballs, threads of mycelium, all of it glowing faintly at night (foxfire on the rotting
      // columns, the brackets' undersides, gills and caps), spores rising.
      hills.push({ d: midPlaces(16).map((p) => mound(p.x, (40 + random() * 70) * k, (5 + random() * 7) * k, midGround)).join(''), fill: 'm2' });
      if (variant === 'lichen') {
        // Lichen barrens: bright crusts and cushions of moss on bare ground, a few stands of columns.
        hills.push({ d: midPlaces(30).map((p) => mound(p.x, (30 + random() * 60) * k, (3 + random() * 5) * k, midGround)).join(''), fill: 'm1' });
        alienDraw(midPlaces(12).map((p) => prototaxites(p.x, p.y, (20 + random() * 50) * k, random)), 'm', { glow: 'foxfire', opacity: 0.75, shadeOpacity: 0.4 });
      } else {
        const columns = midPlaces(40).map((p) => prototaxites(p.x, p.y, (26 + random() * 70) * k, random));
        alienDraw(columns, 'm', { glow: 'foxfire', opacity: 0.75, shadeOpacity: 0.4 });
      }
      alienDraw(frontPlaces(6, 8).map((p) => mushroom(p.x, p.y, 14 * k * depth(p), random, 'dome')), 'f', { glow: 'foxfire' });
      alienDraw(frontPlaces(18, 10).map((p) => mushroomCluster(p.x, p.y, 16 * k * depth(p), random)), 'f', { glow: 'foxfire' });
      alienDraw(frontPlaces(14, 6).map((p) => puffball(p.x, p.y, 4.5 * k * depth(p), random)), 'f', { body: 'f1' });
      details.push({ d: frontPlaces(26).map((p) => blot(p.x, p.y, 24 * k * depth(p), 3 * k * depth(p))).join(''), fill: 'f0', opacity: 0.6 });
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
      if (variant === 'fans') {
        // Giant fans spread across the wind, a few fronds between.
        const fans = midPlaces(34).map((p) => fan(p.x, p.y, (50 + random() * 90) * k, random));
        hills.push({ d: fans.filter((_, i) => i % 2 === 0).join(''), stroke: 'm0', width: 2.2 * k }, { d: fans.filter((_, i) => i % 2 === 1).join(''), stroke: 'm1', width: 2 * k });
        frondDraw(midPlaces(14).map((p) => frond(p.x, p.y, (55 + random() * 60) * k, random, (random() - 0.5) * 0.7)), 'm', 0.8 * k);
      } else {
        const fronds = [...midPlaces(60), ...midPlaces(6)].map((p, i) => frond(p.x, p.y, (i >= 60 ? 130 + random() * 60 : 55 + random() * 80) * k, random, (random() - 0.5) * 0.7));
        frondDraw(fronds, 'm', 0.8 * k);
      }
      hills.push({ d: midPlaces(10).map((p) => fan(p.x, p.y, (24 + random() * 20) * k, random)).join(''), stroke: 'm1', width: 1.4 * k, opacity: 0.85 });
      alienDraw(frontPlaces(7, 10).map((p) => barrel(p.x, p.y, 20 * k * depth(p), random)), 'f', { body: 'f1', shadeStroke: 1.2 * k });
      alienDraw(frontPlaces(12, 10).map((p) => tubes(p.x, p.y, 22 * k * depth(p), random)), 'f', { glow: 'abyssal' });
      details.push({ d: frontPlaces(8).map((p) => fan(p.x, p.y, 26 * k * depth(p), random)).join(''), stroke: 'f0', width: 1.6 * k });
      frondDraw(frontPlaces(16, 10).map((p) => frond(p.x, p.y, (30 + random() * 30) * k * depth(p), random, (random() - 0.5) * 0.6)), 'f', 1 * k);
      break;
    }
    case 'lantern': {
      // A marsh at night lit by its own life: lantern stalks hung with glowing fruit, pitcher plants with
      // glowing lips, fiddleheads uncurling, and the water glowing blue at its edges where it moves.
      const stalks = variant === 'grove' ? midPlaces(38).map((p) => lanternStalk(p.x, p.y, (90 + random() * 90) * k, random)) : midPlaces(26).map((p) => lanternStalk(p.x, p.y, (40 + random() * 50) * k, random));
      hills.push({ d: midPlaces(22).map((p) => reeds(p.x, p.y, (14 + random() * 12) * k, random)).join(''), stroke: 'm2', width: 1.4 * k });
      hills.push({ d: stalks.map((p) => p.body).join(''), stroke: 'm0', width: 1.6 * k, opacity: 0.95 });
      hills.push({ d: stalks.map((p) => p.shade).join(''), fill: 'm1' });
      lumHills.push(...glowSteps(stalks.map((p) => p.glow), { fill: 'lantern' }, lumRandom));
      alienDraw(midPlaces(8).map((p) => pitcher(p.x, p.y, (18 + random() * 16) * k, random)), 'm', { body: 'm2', glow: 'abyssal' });
      const pools = frontPlaces(14).map((p) => ({ x: p.x, y: p.y, rx: (40 + random() * 60) * k * depth(p), ry: 5 * k * depth(p) }));
      details.push({ d: pools.map((p) => blot(p.x, p.y, p.rx, p.ry)).join(''), fill: 'water', opacity: 0.5 });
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
      alienDraw(frontPlaces(10, 10).map((p) => pitcher(p.x, p.y, 22 * k * depth(p), random)), 'f', { body: 'f1', glow: 'abyssal' });
      const near = frontPlaces(8, 10).map((p) => lanternStalk(p.x, p.y, 46 * k * depth(p), random));
      details.push({ d: near.map((p) => p.body).join(''), stroke: 'f2', width: 1.8 * k });
      details.push({ d: near.map((p) => p.shade).join(''), fill: 'm1' });
      lum.push(...glowSteps(near.map((p) => p.glow), { fill: 'lantern' }, lumRandom));
      break;
    }
    case 'heath': {
      // Moorland: granite tors on the skyline, heather and tough grass, peat; a bog's pools.
      hills.push({ d: midPlaces(5).map((p) => stone('granite', p.x, p.y + 3 * k, (34 + random() * 40) * k, (18 + random() * 20) * k, random)).join(''), fill: 'm2' });
      hills.push({ d: midPlaces(50).map((p) => shrub(p.x, p.y + 2 * k, (6 + random() * 6) * k, random, 'cushion')).join(''), fill: 'm0' });
      if (variant === 'bog') details.push({ d: frontPlaces(12).map((p) => blot(p.x, p.y, (30 + random() * 50) * k * depth(p), 4 * k * depth(p))).join(''), fill: 'water', opacity: 0.6 });
      details.push({ d: frontPlaces(60, 10).map((p) => shrub(p.x, p.y, 12 * k * depth(p), random, 'cushion')).join(''), fill: 'f0' });
      details.push({ d: frontPlaces(40).map((p) => tuft(p.x, p.y, 9 * k * depth(p), random)).join(''), fill: 'f1' });
      details.push({ d: frontPlaces(8, 12).map((p) => stone('granite', p.x, p.y, 16 * k * depth(p), 9 * k * depth(p), random)).join(''), fill: 'stone' });
      break;
    }
    case 'saltflat': {
      // A salt pan: the crust's polygons, larger nearer; a sheet of water over it, the sky in it (the mirror).
      const groundTop = (ridgeAt(front, 50) / 100) * input.height;
      const cells: string[] = [];
      for (let row = 0; row < 14; row++) {
        const t = (row + 0.5) / 14;
        const y = groundTop + 2 + t * t * groundDepth;
        const size = (8 + 90 * t * t) * k;
        for (let x = -size + random() * size; x < visible + size; x += size * (0.8 + random() * 0.5)) {
          cells.push(`M${f(x)},${f(y)}l${f(size * 0.45)},${f(-size * 0.06)}l${f(size * 0.45)},${f(size * 0.07)}`);
        }
      }
      details.push({ d: cells.join(''), stroke: 'f2', width: 1.2 * k, opacity: variant === 'mirror' ? 0.35 : 0.6 });
      if (variant === 'mirror') details.push({ d: frontPlaces(10).map((p) => blot(p.x, p.y, (80 + random() * 120) * k * depth(p), 3 * k * depth(p))).join(''), fill: 'water', opacity: 0.35 });
      details.push({ d: frontPlaces(6, 9).map((p) => rock(p.x, p.y, 8 * k * depth(p), 5 * k * depth(p), random)).join(''), fill: 'stoneDark' });
      break;
    }
    case 'geothermal': {
      // Hot springs: blue pools ringed with orange and yellow mats on pale sinter, cones of geysers, a few trees.
      hills.push({ d: midPlaces(18).map((p) => conifer(p.x, p.y, (20 + random() * 26) * k, 0.6)).join(''), fill: 'm0' });
      hills.push({ d: midPlaces(6).map((p) => mound(p.x, (40 + random() * 50) * k, (6 + random() * 6) * k, midGround)).join(''), fill: 'm2' });
      // The pools: hot springs of their own (lib/springs.ts), their mats where life can live, else their minerals.
      const pools = frontPlaces(variant === 'geysers' ? 6 : 10).map((p) => ({ x: p.x, y: p.y, rx: (30 + random() * 50) * k * depth(p), ry: 4 * k * depth(p), seed: Math.floor(random() * 1e6) }));
      const living = planetBody(env, seed).habitability > 0.1;
      for (const site of pools) springs.push({ site, life: living, at: details.length });
      details.push({ d: frontPlaces(30).map((p) => tuft(p.x, p.y, 9 * k * depth(p), random)).join(''), fill: 'f2' });
      // Steam over the hottest pools, and the geysers' columns (plumes of their own, lib/plumes.ts): as high as their
      // place on the ground makes them.
      const steamFrom = (x: number, y: number, w: number, high: number, power: number) =>
        plumes.push({ source: { kind: 'steam', x, y, w, range: -1, distance: 0, perKm: high / plumeHeight('steam', power), power, seed: Math.floor(random() * 1e6) }, layer: 'details', at: details.length });
      for (const p of pools.filter((_, i) => i % 3 === 0)) steamFrom(p.x, p.y, p.rx * 0.8, (25 + random() * 35) * k * (p.ry / (4 * k)), 0.1 + random() * 0.25);
      if (variant === 'geysers') {
        const vents = frontPlaces(3);
        details.push({ d: vents.map((p) => mound(p.x, 26 * k * depth(p), 6 * k * depth(p), () => p.y)).join(''), fill: 'f1' });
        for (const p of vents) steamFrom(p.x, p.y - 4 * k * depth(p), 7 * k * depth(p), (70 + random() * 90) * k * depth(p), 0.7 + random() * 0.3);
      }
      break;
    }
    case 'floaters': {
      // Gas bladders hanging in the thick air over the hills, tied to the ground or drifting free, glowing softly
      // inside at night; moss and young floaters below.
      const free = variant === 'drifting';
      const items = (free ? midPlaces(30) : midPlaces(18)).map((p) => {
        const lift = (free ? 60 + random() * 260 : 30 + random() * 120) * k;
        return floater(p.x, p.y - lift, (8 + random() * 16) * k, random, free ? undefined : lift);
      });
      hills.push({ d: items.map((i) => i.lines).join(''), stroke: 'm2', width: 1 * k, opacity: 0.8 });
      hills.push({ d: items.map((i) => i.body).join(''), fill: 'm0', opacity: 0.92 });
      hills.push({ d: items.map((i) => i.light).join(''), fill: 'm1', opacity: 0.85 });
      lumHills.push(...glowSteps(items.map((i) => i.glow), { fill: 'abyssal', opacity: 0.55 }, lumRandom));
      const young = frontPlaces(8).map((p) => floater(p.x, p.y - 30 * k * depth(p), 5 * k * depth(p), random, 30 * k * depth(p)));
      details.push({ d: young.map((i) => i.lines).join(''), stroke: 'f2', width: 1 * k }, { d: young.map((i) => i.body).join(''), fill: 'tree1' });
      lum.push(...glowSteps(young.map((i) => i.glow), { fill: 'abyssal', opacity: 0.6 }, lumRandom));
      details.push({ d: frontPlaces(50).map((p) => tuft(p.x, p.y, 9 * k * depth(p), random)).join(''), fill: 'f1' });
      details.push({ d: frontPlaces(26).map((p) => blot(p.x, p.y, 24 * k * depth(p), 3 * k * depth(p))).join(''), fill: 'f0', opacity: 0.6 });
      break;
    }
    case 'spires': {
      // Banded spires their builders raise over the land, their tips lit at night; great ones on the towers' worlds.
      const tall = variant === 'towers';
      const items = midPlaces(tall ? 9 : 26).map((p) => bandedSpire(p.x, p.y + 2 * k, (tall ? 160 + random() * 220 : 50 + random() * 110) * k, random));
      hills.push({ d: items.map((i) => i.body).join(''), fill: 'm0' });
      hills.push({ d: items.map((i) => i.bands).join(''), stroke: 'm1', width: 1.4 * k, opacity: 0.8 });
      lumHills.push(...glowSteps(items.map((i) => i.tip), { fill: 'lantern' }, lumRandom));
      const small = frontPlaces(12, 8).map((p) => bandedSpire(p.x, p.y, 30 * k * depth(p), random));
      details.push({ d: small.map((i) => i.body).join(''), fill: 'f1' }, { d: small.map((i) => i.bands).join(''), stroke: 'f0', width: 1 * k, opacity: 0.8 });
      lum.push(...glowSteps(small.map((i) => i.tip), { fill: 'lantern' }, lumRandom));
      details.push({ d: frontPlaces(24).map((p) => ellipse(p.x, p.y, 2.2 * k * depth(p), 1.3 * k * depth(p))).join(''), fill: 'f2' });
      break;
    }
    case 'undersea': {
      // The sea floor (the owner's request, 2026-12-05: the gate wholly under the sea): kelp forests swaying on the
      // rises and towering near the gate, coral and sea fans on the shallows, the deep's tube worms glowing; marine
      // snow sinking through it all.
      if (variant === 'kelp') {
        const far = midPlaces(60).map((p) => kelp(p.x, p.y, (60 + random() * 120) * k, random));
        hills.push({ d: far.map((c) => c.stipe).join(''), stroke: 'm2', width: 1.6 * k }, { d: far.map((c) => c.blades).join(''), fill: 'm1' });
        const near = frontPlaces(14, 8).map((p) => kelp(p.x, p.y, (180 + random() * 380) * k * depth(p), random));
        details.push({ d: near.map((c) => c.stipe).join(''), stroke: 'm2', width: 3 * k }, { d: near.map((c) => c.blades).join(''), fill: 'm0' });
      } else if (variant === 'coral') {
        // A reef: on the rises beyond the gate, heads, staghorn thickets and table corals packed close, sea fans among
        // them; nearer, bigger heads, thickets and tables on the sand.
        const heads = midPlaces(60).map((p) => brainCoral(p.x, p.y, (16 + random() * 22) * k, random));
        const tables = midPlaces(14).map((p) => tableCoral(p.x, p.y, (26 + random() * 22) * k, random));
        hills.push(
          { d: midPlaces(34).map((p) => branchCoral(p.x, p.y, (18 + random() * 22) * k, random)).join(''), fill: 'm2' },
          { d: heads.map((c) => c.body).join(''), fill: 'm0' },
          { d: tables.map((c) => c.body).join(''), fill: 'm1' },
          { d: midPlaces(24).map((p) => fan(p.x, p.y, (18 + random() * 18) * k, random)).join(''), stroke: 'm1', width: 1.2 * k },
        );
        // Near, out of the water's veil: in the reef's own colours and the seed's two brighter ones, lit from above.
        const near = frontPlaces(16, 14).map((p) => brainCoral(p.x, p.y, (20 + random() * 24) * k * depth(p), random));
        details.push({ d: frontPlaces(14, 12).map((p) => branchCoral(p.x, p.y, (26 + random() * 26) * k * depth(p), random)).join(''), fill: 'bloom0' });
        details.push({ d: near.map((c) => c.body).join(''), fill: 'tree1' }, { d: near.map((c) => c.light).join(''), fill: 'snow', opacity: 0.18 });
        details.push({ d: frontPlaces(12).map((p) => fan(p.x, p.y, (24 + random() * 16) * k * depth(p), random)).join(''), stroke: 'bloom1', width: 1.4 * k });
      } else {
        hills.push({ d: midPlaces(20).map((p) => stone(bedrock, p.x, p.y, (14 + random() * 20) * k, (8 + random() * 10) * k, random)).join(''), fill: 'm2' });
        alienDraw(frontPlaces(16, 10).map((p) => tubes(p.x, p.y, 20 * k * depth(p), random)), 'f', { glow: 'abyssal' });
      }
      for (let i = 0; i < perScreen(70); i++) {
        particles.push({ kind: 'mote', x: random() * visible, y: random() * input.viewportHeight * 0.9, size: (1.2 + random() * 1.8) * k, duration: 16 + random() * 16, delay: -random() * 32, drift: (random() - 0.5) * 60 });
      }
      break;
    }
    case 'cavern':
    case 'icecave': {
      // A hall in the rock (or in the ice) (the owner's request, 2026-12-05): its vault overhead with stalactites, columns beyond,
      // stalagmites on its floor; lit by what it holds: glowing crystals, luminous fungi, magma in its cracks, a shaft
      // of daylight through an opening in the vault, or hardly at all.
      // A wide hall, its depths open beyond; or a chamber (lib/realms.ts caveCloseness): its vault lower, a back wall
      // close behind the gate with a passage going on into the dark (the walls at its sides are the mount's).
      const close = caveCloseness(env, seed);
      const vault = caveVault(input.width, horizon, random, opening, close);
      if (opening) opening.outline = vault.hole;
      if (close > 0) {
        const side = random() < 0.5 ? -1 : 1;
        const passage = random() < 0.8 ? { x: visible * (0.5 + side * (0.22 + random() * 0.2)), w: visible * (0.05 + random() * 0.06), h: horizon * (0.2 + random() * 0.15) } : null;
        // Behind the land beyond the gate: before its ranges.
        hills.unshift({ d: caveBackWall(input.width, vault.edge, horizon, passage, random), fill: 'm2' });
      }
      // Columns from the floor beyond up into the vault, a few (fewer in a chamber); then the vault over them.
      const columns = midPlaces(close > 0 ? 2 : 5).map((p) => caveColumn(p.x, vault.edge(p.x), p.y + 2 * k, (18 + random() * 26) * k, random));
      hills.push({ d: columns.join(''), fill: 'm2' }, { d: vault.body, fill: 'm2' }, { d: vault.underside, fill: 'stoneDark', opacity: 0.45 }, { d: vault.drips, fill: 'm2' });
      if (env.biome === 'icecave' && !opening) {
        // The glacier's yearly layers across its vault: straight bands, a little tilted, paler and darker.
        const tilt = (random() - 0.5) * 0.06;
        let pale = '';
        let dark = '';
        for (let i = 0; i < 7; i++) {
          const y = horizon * (0.04 + 0.03 * i + random() * 0.015);
          const band = `M-20,${f(y)}L${f(input.width + 20)},${f(y + tilt * input.width)}`;
          if (i % 2) dark += band;
          else pale += band;
        }
        hills.push({ d: pale, stroke: 'm1', width: 5 * k, opacity: 0.25 }, { d: dark, stroke: 'stoneDark', width: 2 * k, opacity: 0.3 });
      }
      details.push({ d: frontPlaces(20, 8).map((p) => stalagmite(p.x, p.y, (20 + random() * 50) * k * depth(p), random)).join(''), fill: 'f1' });
      if (variant === 'crystals') {
        const shards = midPlaces(26).map((p) => crystal(p.x, p.y, (24 + random() * 40) * k, (random() - 0.5) * 0.5));
        hills.push({ d: shards.join(''), fill: 'crystal', opacity: 0.75, night: true });
        const small = frontPlaces(22, 6).map((p) => crystal(p.x, p.y, 16 * k * depth(p), (random() - 0.5) * 0.6));
        details.push({ d: small.join(''), fill: 'f0' });
        glow.push({ d: small.join(''), fill: 'crystal', opacity: 0.6 });
      } else if (variant === 'fungi') {
        alienDraw(frontPlaces(8, 8).map((p) => mushroom(p.x, p.y, 16 * k * depth(p), random, 'dome')), 'f', { glow: 'foxfire' });
        alienDraw(frontPlaces(20, 10).map((p) => mushroomCluster(p.x, p.y, 16 * k * depth(p), random)), 'f', { glow: 'foxfire' });
        lum.push(...glowSteps(frontPlaces(12).map((p) => mycelium(p.x, p.y, 26 * k * depth(p), random)), { stroke: 'foxfire', width: 0.9 * k, opacity: 0.4 }, lumRandom));
        for (let i = 0; i < perScreen(26); i++) {
          particles.push({ kind: 'spore', x: random() * visible, y: horizon + random() * groundDepth, size: (1.5 + random() * 2) * k, duration: 12 + random() * 12, delay: -random() * 24, drift: (random() - 0.5) * 60 });
        }
      } else if (variant === 'magma' || variant === 'fumarole') {
        // Cracks across the floor beyond, lying flat on it as the near ones do.
        const seams = midPlaces(18).map((p) => {
          const way = random() < 0.5 ? -1 : 1;
          let d = `M${f(p.x)},${f(p.y + 2 * k)}`;
          for (let i = 0; i < 4; i++) d += `l${f((8 + random() * 18) * k * way)},${f((random() - 0.5) * 3 * k)}`;
          return d;
        });
        glow.push({ d: seams.join(''), stroke: 'lava', width: 2.4 * k, opacity: 0.9 });
        glow.push({ d: frontPlaces(16).map((p) => { let d = `M${f(p.x)},${f(p.y)}`; for (let i = 0; i < 4; i++) d += `l${f((8 + random() * 22) * k * depth(p))},${f((random() - 0.5) * 6 * k)}`; return d; }).join(''), stroke: 'lava', width: 2 * k, opacity: 0.9 });
        for (let i = 0; i < perScreen(16); i++) {
          particles.push({ kind: 'ember', x: random() * visible, y: horizon + random() * groundDepth, size: (1.5 + random() * 2) * k, duration: 6 + random() * 6, delay: -random() * 12, drift: (random() - 0.5) * 50 });
        }
      } else if (opening) {
        // The daylight's beam is the sun's to place (lib/realms.ts shaftBeam, drawn by PlanetScene): only the dust
        // turning in the air under the opening here, wherever the beam falls through it.
        for (let i = 0; i < perScreen(40); i++) {
          const t = random();
          particles.push({ kind: 'mote', x: opening.x + (random() - 0.5) * opening.rx * (2 + 6 * t), y: opening.y + (opening.floor - opening.y) * t, size: (1 + random() * 1.5) * k, duration: 18 + random() * 14, delay: -random() * 32, drift: (random() - 0.5) * 40 });
        }
      }
      break;
    }
    case 'crystal': {
      const shards = midPlaces(30).map((p) => crystal(p.x, p.y, (30 + random() * 50) * k, (random() - 0.5) * 0.5));
      hills.push({ d: shards.join(''), fill: 'm0', opacity: 0.9 });
      hills.push({ d: shards.join(''), fill: 'crystal', opacity: 0.55, night: true });
      const small = frontPlaces(26, 6).map((p) => crystal(p.x, p.y, 14 * k * depth(p), (random() - 0.5) * 0.6));
      details.push({ d: small.join(''), fill: 'f0' });
      glow.push({ d: small.join(''), fill: 'crystal', opacity: 0.45 });
      for (let i = 0; i < perScreen(16); i++) {
        particles.push({ kind: 'spore', x: random() * visible, y: horizon + random() * groundDepth, size: (2 + random() * 3) * k, duration: 10 + random() * 10, delay: -random() * 20, drift: (random() - 0.5) * 80 });
      }
      break;
    }
  }

  // What a variant adds to its biome.
  switch (variant) {
    case 'cloud':
      // Tree ferns standing out of the canopy.
      hills.push({ d: midPlaces(16).map((p) => palm(p.x, p.y, (34 + random() * 30) * k, (random() - 0.5) * 0.4)).join(''), fill: 'm1' });
      break;
    case 'flowers':
      hills.push({ d: midPlaces(70).map((p) => flowers(p.x, p.y, 1.4 * k, random)).join(''), fill: 'bloom0' });
      details.push({ d: frontPlaces(90).map((p) => flowers(p.x, p.y, 2.2 * k * depth(p), random)).join(''), fill: 'bloom0' });
      details.push({ d: frontPlaces(70).map((p) => flowers(p.x, p.y, 2 * k * depth(p), random)).join(''), fill: 'bloom1' });
      break;
    case 'canyon':
      details.push({ d: frontPlaces(6, 10).map((p) => hoodoo(p.x, p.y, 30 * k * depth(p), random)).join(''), fill: 'f0' });
      break;
    case 'pillars':
      hills.push({ d: midPlaces(20).map((p) => hoodoo(p.x, p.y + 2 * k, (40 + random() * 60) * k, random)).join(''), fill: 'm0' });
      break;
    case 'glass':
      // Light running along the glass.
      details.push({ d: frontPlaces(24).map((p) => `M${f(p.x - 40 * k * depth(p))},${f(p.y)}l${f(80 * k * depth(p))},${f(-2 * k)}`).join(''), stroke: 'water', width: 1.4 * k, opacity: 0.45 });
      break;
    case 'pines':
      hills.push({ d: midPlaces(22).map((p) => umbrellaPine(p.x, p.y, (40 + random() * 26) * k, random)).join(''), fill: 'm0' });
      details.push({ d: frontPlaces(6, 16).map((p) => umbrellaPine(p.x, p.y, 34 * k * depth(p), random)).join(''), fill: 'tree0' });
      break;
    default:
      break;
  }

  // More layers between the near hills' skyline and the near ground: the hills' slope, then more stones and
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
  // Shapes in the hills' colours (m*) stand on the near hills (drawn with them, behind the near ground).
  const isFar = (sh: Shape) => String(sh.fill ?? sh.stroke ?? '').startsWith('m') || sh.fill === 'stoneDark';
  const layer = (shapes: Shape[]) => {
    for (const sh of shapes.filter((x) => x.d.length > 0)) (isFar(sh) ? hills : details).push(sh);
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
        { d: near(50).map((p) => headAt(p.x, p.y, 2 * k, 1.6 * k * depth(p), 7 * k * depth(p))).join(''), fill: 'f1' },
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
        { d: near(30).map((p) => headAt(p.x, p.y, 6 * k, 1.4 * k * depth(p), 8 * k * depth(p))).join(''), fill: 'snow' },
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
      lumHills.push(...glowSteps(small.map((p) => p.glow), { fill: 'foxfire', opacity: 0.8 }, lumRandom));
      layer([{ d: near(6).map((p) => brackets(p.x, p.y, 12 * k * depth(p), random).body).join(''), fill: 'f1' }]);
      break;
    }
    case 'frond': {
      const small = slopePlaces(40).map((p) => frond(p.x, p.y, (22 + random() * 30) * k * (0.6 + p.r), random, (random() - 0.5) * 0.6));
      layer([{ d: small.map((p) => p.body).join(''), fill: 'm1' }, { d: slopePlaces(10).map((p) => tubes(p.x, p.y, 10 * k * (0.6 + p.r), random).body).join(''), fill: 'm0' }]);
      lumHills.push(...glowSteps(small.map((p) => p.polyps), { fill: 'abyssal', opacity: 0.7 }, lumRandom));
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
      lumHills.push(...glowSteps(small.map((p) => p.glow), { fill: 'lantern', opacity: 0.85 }, lumRandom));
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

  // Aurorae need a magnetic field: the planet's own (shared system.ts: a molten core, iron, mass, spin), its oval
  // where it reaches; how far it shows from the gate is the scene's (by the oval's place and the night's storm). A gas
  // giant's moon sits in its giant's magnetosphere, whose particles rain on it at any latitude (Ganymede's, Io's).
  let aurora: SceneGeometry['aurora'] = null;
  const moonOfGiant = planetGiant(seed, env) !== null;
  // (The roll is drawn whenever there is air, as it always was: what the seed draws after it stays the same.)
  if (air.pressure > 0.05 && (random() < 0.85 || !moonOfGiant) && (moonOfGiant || planetBody(env, seed).oval !== null)) {
    // Oxygen glows green (557.7 nm), nitrogen blue-violet, carbon dioxide's weak red-orange.
    const o = x.o2 / Math.max(1e-6, x.o2 + x.n2 * 0.25 + x.co2 * 0.5);
    const color = o > 0.4 ? 'rgba(90, 255, 160, 0.55)' : x.co2 > 0.5 ? 'rgba(255, 140, 90, 0.4)' : 'rgba(150, 120, 255, 0.5)';
    aurora = { color, look: auroraColors(env, moonOfGiant), giant: moonOfGiant };
  }

  // What a season adds (blossom, fallen leaves, the rains' flowers, thaw pools), over what stands there all year: from
  // a stream of its own, so the same trees and stones stand where they did as the seasons turn (PlanetScene fades one
  // season's land into the next's).
  const allYear = random;
  random = seededRandom(seed, 38);
  switch (variant) {
    case 'spring':
      // Blossom on the trees, flowers on the woodland floor.
      hills.push({ d: midPlaces(70).map((p) => rooted('tree', p.x, p.y, 45 * k, flowers(p.x, p.y - (14 + random() * 26) * k, 2.2 * k, random))).join(''), fill: 'bloom0', opacity: 0.9 });
      details.push({ d: frontPlaces(60).map((p) => flowers(p.x, p.y, 1.8 * k * depth(p), random)).join(''), fill: 'bloom1' });
      break;
    case 'fall':
      details.push({ d: frontPlaces(60, 10).map((p) => shrub(p.x, p.y, 9 * k * depth(p), random, 'cushion')).join(''), fill: 'f0' });
      break;
    case 'autumn':
      // Fallen leaves on the ground.
      details.push({ d: frontPlaces(90).map((p) => ellipse(p.x, p.y, 2.4 * k * depth(p), 1.1 * k * depth(p))).join(''), fill: 'f1' });
      break;
    case 'green':
      // Flowers in the grass the rains bring (the acacias stand there all year).
      details.push({ d: frontPlaces(45).map((p) => flowers(p.x, p.y, 1.8 * k * depth(p), random)).join(''), fill: 'bloom0' });
      break;
    case 'lakes':
      details.push({ d: frontPlaces(9).map((p) => blot(p.x, p.y, (50 + random() * 80) * k * depth(p), 4 * k * depth(p))).join(''), fill: 'water', opacity: 0.7 });
      break;
    default:
      break;
  }
  random = allYear;

  details.push(...mergeLooks(lum));
  hills.push(...mergeLooks(lumHills));
  const groundClip = `polygon(${[...ground, { x: 100, y: 100 }, { x: 0, y: 100 }].map((p) => `${+p.x.toFixed(3)}% ${+p.y.toFixed(3)}%`).join(', ')})`;
  return {
    far,
    hills,
    details,
    glow,
    particles,
    stars: { dim, bright, pole },
    aurora,
    palette,
    horizon,
    ground: groundClip,
    ranges: terrain.ranges.map((r, i) => ({ air: r.air, steep: r.steep, place: r.place, distance: r.distance, elevation: r.elevation, skyline: r.skyline, end: i === nearRange ? null : endOf(i) })),
    sea: env.biome === 'beach' ? { y: horizon, coast: Array.from({ length: COAST }, (_, i) => (ridgeAt(ground, (((i + 0.5) / COAST) * visible * 100) / input.width) / 100) * input.height - horizon), land: Math.ceil(Math.max(0, ...terrain.ranges.flatMap((r) => r.skyline.map(([, y]) => horizon - y)))), surf } : null,
    opening,
    lum: lumOf(env.biome, seed),
    plumes,
    springs,
  };
}
