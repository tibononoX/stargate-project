// What a planet is to the ear (docs/SOUND_PLAN.md): where its gate stands (the open air, under the sea, a cave, the
// SGC's gate room), what the rain falls on and the wind blows through, the space that echoes, and what its air does to
// sound. Pure: built once per planet and season look from its environment and seed, the same for every player.
import { normalizedGases, meanMolarMass, planetBody, planetGiant, seededRandom, starSystem, surfaceTemperature, variantOf, type Atmosphere, type Biome, type Cover as LandCoverKind, type Environment, type Gas, type StarSystem, type Variant } from '@stargate/shared';
import { caveCloseness, realmOf } from '../realms.ts';
import { PLANTS, type Plant, type PlantKind } from './plants.ts';
import { buildTerrain } from '../terrain.ts';
import { NO_LIFE, lifeOf, type Life } from './life.ts';
import { featuresOf, type Feature } from './ground.ts';

/** Where the gate stands, to the ear. */
export type SoundKind = 'open' | 'undersea' | 'cavern' | 'gateRoom';

/** What the rain falls on, as shares adding up to 1: leaves, hard ground (rock, crust, glass), water, soft ground (soil, sand, moss, mud). */
export type Ground = { leaves: number; hard: number; water: number; soft: number };

/**
 * What covers the ground, as shares adding up to 1 (broad leaves, needles, grass and reeds, open ground and rock); its
 * `plants`, what each sounds like in the wind (plants.ts); and what the land does to the wind itself (`relief`). In a
 * strong wind edges whistle: an aeolian tone at 0.2 times the wind's speed over their thickness (Strouhal), so its pitch
 * rises with the wind; `edges` two thicknesses (mm), by the seed.
 */
export type Cover = { leaves: number; needles: number; grass: number; open: number; plants: Plant[]; relief: Relief; edges: [number, number] };

/**
 * The land to the wind, each 0 to 1: how rough it is (a salt flat's wind a low smooth rush, a boulder field's a hoarse one),
 * how hollow (a canyon's walls, sea cliffs, crevasses moaning at their own `notes`, Hz), how many edges stand in it to
 * whistle.
 */
export type Relief = { rough: number; hollow: number; keen: number; notes: [number, number] };

/** The echo of the place: its reverb's length (s), how much of every sound goes to it, how bright it stays. */
/**
 * A place's own echo: how long it rings (s, to -60 dB), how much of a sound goes into it, how bright its walls send
 * it back, and how long its first reflections take (s; textures.ts impulseResponse's 12 ms when not said: a far
 * wall's longer).
 */
export type Space = { decay: number; send: number; brightness: number; predelay?: number };

/** An air to the ear: how loud it carries (1 on Earth), the highs it lets through (Hz), how fast it takes them over distance (absorbOf). */
export type Air = { level: number; cutoff: number; absorb: number };

export type SoundWorld = {
  seed: number;
  kind: SoundKind;
  biome: Biome;
  variant: Variant;
  ground: Ground;
  cover: Cover;
  space: Space;
  air: Air;
  /** The grains the wind can lift: sand and dust, or snow (where the ground is ice or snow). */
  grains: 'sand' | 'snow';
  /**
   * The sky's low cloud deck (km), as the scene draws it (lib/skyDecks.ts: 1.2 km on Earth, by the air's scale height
   * against Earth's 8.5 km, within half to two and a half times): a storm's base is near it (score.ts stormBase).
   */
  cloudBase: number;
  /** The land round the gate to the ear (landOf): the ranges that answer a thunder, and how much it closes round. */
  land: Land;
  /** What lies between the gate and the sky (shelterOf): what a thunder must come through. */
  shelter: Shelter;
  /** Its life to the ear (life.ts lifeOf): its singers, choruses and drones; none under the sea or in a cave yet. */
  life: Life;
  /** What its water and ground do (ground.ts featuresOf): its textures and events, in the open, under the sea, underground. */
  features: Feature[];
  /** Its aurora, where it has one in the open air (the scene's rule: air, and a field or a giant): its star system, a giant's moon or not. */
  auroraOf: { system: StarSystem; giant: boolean } | null;
};

/**
 * What lies between the gate and the sky, to a sound from above (the owner, 2026-12-05: a thunder under the sea or in
 * a cave): nothing (the open air); the sea, `depth` metres of it; a cave's rock, with an `opening` to the sky over the
 * gate (a shaft, a moulin) or none (the way out far along its passages), its chamber's `closeness` (realms.ts
 * caveCloseness: a chamber is deeper in, a passage on); or the mountain over the SGC's gate room, which none passes.
 */
export type Shelter =
  | { by: 'sky' }
  | { by: 'water'; depth: number }
  | { by: 'rock'; opening: boolean; closeness: number }
  | { by: 'mountain' };

/** How deep the gate stands under the sea (m), by the sea's look: a reef's shallows, a kelp forest, the abyss's floor. */
export const SEA_DEPTH: Record<'coral' | 'kelp' | 'abyss', number> = { coral: 8, kelp: 20, abyss: 1500 };

/** The speed of sound in a sea (m/s): water's, near enough whatever else is in it, over four times the air's. */
export const WATER_SPEED = 1480;

/**
 * What the water lets through to a submerged ear (Hz), steeply (the mixer takes it twice over): everything heard under the
 * sea is as through a wall of it, the more so the deeper.
 */
export const MURK = (depth: number) => (depth > 100 ? 480 : depth > 12 ? 720 : 950);

export function shelterOf(kind: SoundKind, env: Environment, variant: Variant, seed: number): Shelter {
  if (kind === 'gateRoom') return { by: 'mountain' };
  if (kind === 'undersea') return { by: 'water', depth: SEA_DEPTH[variant as keyof typeof SEA_DEPTH] ?? SEA_DEPTH.coral };
  if (kind === 'cavern') return { by: 'rock', opening: variant === 'shaft' || variant === 'moulin', closeness: caveCloseness(env, seed) };
  return { by: 'sky' };
}

/** An echo off a range of the land: the range's distance (km), and how strongly it answers (0 to 1, no wind). */
export type LandEcho = { distance: number; strength: number };
export type Land = { echoes: LandEcho[]; enclosure: number };

/** How a cover sends sound back (as an amplitude): bare rock most, snow and ice, soil, grass, a forest least (it scatters). */
const REFLECT: Record<LandCoverKind, number> = { rock: 0.9, snow: 0.7, soil: 0.5, grass: 0.35, forest: 0.25 };
/** The farthest range that answers (km): its echo after about 50 s; farther, lost under everything else. */
const ECHO_REACH = 9;

/**
 * The land round the gate to the ear, from the ranges the scene draws (lib/terrain.ts buildTerrain; the owner,
 * 2026-12-05: "can the land echo be determined by how enclosed the scene is supposed to look?"). Each range within
 * ECHO_REACH answers a thunder as a mirror would, its echo after twice its distance over the speed of sound: as strong
 * as its cover sends sound back (by the share of its face each zone covers), as much of the sky as it fills (its
 * height over its distance, full from about 11°), as steep as its faces are, and as near as the extra way (a thunder
 * about 3 km off, its image 3 + 2 × the range's distance away). `enclosure`, 0 (open sea, plains) to 1 (a valley among
 * cliffs): how much the land closes round the gate, its echoes together.
 */
export function landOf(env: Environment, seed: number): Land {
  const terrain = buildTerrain({ seed, environment: env, width: 1920, height: 1080, viewportWidth: 1920, temperature: surfaceTemperature(env), gravity: planetBody(env, seed).gravity });
  const echoes: LandEcho[] = [];
  for (const range of terrain.ranges) {
    if (range.distance > ECHO_REACH) continue;
    const top = Math.max(range.elevation, 0.001);
    let reflect = 0;
    range.zones.forEach((zone, i) => {
      const to = Math.min(top, range.zones[i + 1]?.from ?? top);
      reflect += REFLECT[zone.cover] * Math.max(0, to - Math.max(0, zone.from));
    });
    reflect /= top;
    const cover = Math.min(1, (5 * range.elevation) / range.distance);
    const steep = 0.4 + 0.6 * Math.sin((Math.min(90, range.steep) * Math.PI) / 180);
    const strength = reflect * cover * steep * (3 / (3 + 2 * range.distance));
    if (strength > 0.002) echoes.push({ distance: range.distance, strength });
  }
  const enclosure = Math.min(1, 6 * echoes.reduce((a, e) => a + e.strength, 0));
  return { echoes, enclosure };
}

/** No air worth the name (bar): no sound carried at all. */
export const AIRLESS = 0.0005;

/**
 * What an air does to sound. A source of the same power sounds about as loud as the square root of the pressure (on
 * a Mars, about 20 dB down, as measured there); a thin air takes the highs (more so in carbon dioxide, which absorbs
 * them strongly at low pressure); a thick one carries a little louder, up to a point. None under AIRLESS.
 */
export function airOf(atmosphere: Atmosphere): Air {
  const p = atmosphere.pressure;
  if (p < AIRLESS) return { level: 0, cutoff: 0, absorb: absorbOf(atmosphere) };
  const co2 = normalizedGases(atmosphere).co2;
  const thin = Math.min(1, p) ** 0.55;
  const cutoff = Math.max(300, Math.round(20000 * thin * (p < 0.1 && co2 > 0.5 ? 0.6 : 1)));
  return { level: Math.min(1.3, Math.sqrt(p)), cutoff, absorb: absorbOf(atmosphere) };
}

/**
 * How fast an air takes the highs over distance, against Earth's (thunder.ts airAbsorption): as the inverse of the
 * pressure (a little less steeply), much more in a thin carbon dioxide air, which absorbs strongly at low pressure.
 */
export function absorbOf(atmosphere: Atmosphere): number {
  const p = Math.max(1e-4, atmosphere.pressure);
  const total = Object.values(atmosphere.gases).reduce((a, b) => a + b, 0) || 1;
  const co2 = atmosphere.gases.co2 / total;
  return Math.min(30, Math.max(0.3, p ** -0.7 * (p < 0.1 && co2 > 0.5 ? 3 : 1)));
}

const GAMMA: Record<Gas, number> = { n2: 1.4, o2: 1.4, ar: 1.67, co2: 1.29, ch4: 1.31, h2o: 1.33, so2: 1.29 };

/** The speed of sound in the air at the gate (m/s): from its warmth and its gases (343 m/s on Earth at 20 °C, about 200 on a Titan). */
export function speedOfSound(atmosphere: Atmosphere, celsius: number): number {
  const x = normalizedGases(atmosphere);
  const gamma = (Object.keys(GAMMA) as Gas[]).reduce((sum, gas) => sum + x[gas] * GAMMA[gas], 0) || 1.4;
  const kelvin = Math.max(30, celsius + 273.15);
  const molar = meanMolarMass(atmosphere) / 1000 || 0.029;
  return Math.sqrt((gamma * 8.314 * kelvin) / molar);
}

const g = (leaves: number, hard: number, water: number, soft: number): Ground => ({ leaves, hard, water, soft });

/** What the rain falls on, biome by biome (a variant's own where it differs). */
function groundOf(biome: Biome, variant: Variant): Ground {
  switch (biome) {
    case 'desert':
      return variant === 'canyon' ? g(0, 0.6, 0, 0.4) : g(0, 0.05, 0, 0.95);
    case 'forest':
      return variant === 'winter' ? g(0.15, 0.1, 0, 0.75) : g(0.7, 0.05, 0, 0.25);
    case 'jungle':
      return g(0.85, 0, 0.1, 0.05);
    case 'plains':
    case 'savanna':
      return g(0.15, 0.05, 0, 0.8);
    case 'ice':
      return variant === 'pack' ? g(0, 0.7, 0.1, 0.2) : g(0, 0.8, 0, 0.2);
    case 'beach':
      return variant === 'cliffs' ? g(0, 0.5, 0.3, 0.2) : g(0.1, 0, 0.35, 0.55);
    case 'volcanic':
      return variant === 'lava' ? g(0, 0.9, 0, 0.1) : g(0, 0.4, 0, 0.6);
    case 'rocky':
      return g(0, 0.85, 0, 0.15);
    case 'crystal':
      return g(0, 0.9, 0, 0.1);
    case 'swamp':
      return g(0.35, 0, 0.55, 0.1);
    case 'taiga':
      return g(0.45, 0.05, 0, 0.5);
    case 'tundra':
      return variant === 'lakes' ? g(0.05, 0.25, 0.35, 0.35) : g(0.05, 0.35, 0.05, 0.55);
    case 'mediterranean':
      return g(0.45, 0.25, 0, 0.3);
    case 'heath':
      return variant === 'bog' ? g(0.2, 0, 0.4, 0.4) : g(0.3, 0.1, 0, 0.6);
    case 'saltflat':
      return variant === 'mirror' ? g(0, 0, 1, 0) : g(0, 0.8, 0, 0.2);
    case 'geothermal':
      return g(0.1, 0.4, 0.35, 0.15);
    case 'fungal':
      return variant === 'lichen' ? g(0.1, 0.5, 0, 0.4) : g(0.35, 0.05, 0, 0.6);
    case 'frond':
      return g(0.75, 0, 0, 0.25);
    case 'lantern':
      return g(0.35, 0, 0.55, 0.1);
    case 'floaters':
      return g(0.3, 0.1, 0, 0.6);
    case 'spires':
      return g(0, 0.75, 0, 0.25);
    case 'undersea':
    case 'cavern':
    case 'icecave':
      return g(0, 1, 0, 0);
  }
}

type Covered = Pick<Cover, 'leaves' | 'needles' | 'grass' | 'open'>;
const c = (leaves: number, needles: number, grass: number, open: number): Covered => ({ leaves, needles, grass, open });

/** What covers the ground, biome by biome. */
function coverOf(biome: Biome, variant: Variant): Covered {
  switch (biome) {
    case 'forest':
      return variant === 'winter' ? c(0.05, 0, 0, 0.95) : variant === 'autumn' ? c(0.75, 0, 0.05, 0.2) : c(0.85, 0, 0.05, 0.1);
    case 'jungle':
      return c(0.9, 0, 0.05, 0.05);
    case 'plains':
      return c(0.05, 0, 0.8, 0.15);
    case 'savanna':
      return variant === 'dry' ? c(0.1, 0, 0.7, 0.2) : c(0.15, 0, 0.7, 0.15);
    case 'taiga':
      return variant === 'larch' ? c(0.3, 0.5, 0.05, 0.15) : c(0.05, 0.8, 0.05, 0.1);
    case 'tundra':
      return variant === 'polar' ? c(0, 0, 0.05, 0.95) : c(0, 0, 0.5, 0.5);
    case 'mediterranean':
      return variant === 'pines' ? c(0.25, 0.6, 0.05, 0.1) : c(0.6, 0.1, 0.1, 0.2);
    case 'heath':
      return c(0, 0, 0.65, 0.35);
    case 'swamp':
      return c(0.5, 0, 0.35, 0.15);
    case 'beach':
      return variant === 'tropical' ? c(0.4, 0, 0.2, 0.4) : c(0, 0, 0.3, 0.7);
    case 'geothermal':
      return c(0.1, 0, 0.35, 0.55);
    case 'frond':
      return c(0.8, 0, 0, 0.2);
    case 'lantern':
      return c(0.4, 0, 0.35, 0.25);
    case 'fungal':
      return variant === 'lichen' ? c(0, 0, 0.1, 0.9) : c(0.15, 0, 0, 0.85);
    case 'floaters':
      return c(0.2, 0, 0.1, 0.7);
    default:
      // Desert, ice, volcanic, rocky, crystal, salt flat, spires, and what the open air never reaches.
      return c(0, 0, 0, 1);
  }
}

/**
 * What grows round the gate, as the scene draws it (lib/scene.ts), in its season's look: a summer wood of broad leaves and
 * some conifers, its leaves young in spring, dry in autumn, its branches bare in winter; a rainforest's hard leaves and
 * palms; a swamp's feathery cypresses and reeds. How much there is of each (0 to 1), the trees by the biome's detail (the
 * editor's: 0 bare hills). Under the snow, the low plants are silent (score.ts).
 */
export function plantsOf(biome: Biome, variant: Variant, detail: number, seed: number): Plant[] {
  const grown = ((): Partial<Record<PlantKind, number>> => {
    switch (biome) {
      case 'forest':
        return variant === 'winter' ? { bareBranches: 0.9, needles: 0.3, dryLeaves: 0.06 } : variant === 'autumn' ? { dryLeaves: 0.85, needles: 0.3 } : variant === 'spring' ? { youngLeaves: 0.9, needles: 0.3 } : { broadleaf: 1, needles: 0.3 };
      case 'jungle':
        return variant === 'cloud' ? { hardLeaves: 0.9, films: 0.3 } : { hardLeaves: 1, palms: 0.6 };
      case 'plains':
        return { grass: variant === 'flowers' ? 0.8 : 1 };
      case 'savanna':
        return variant === 'dry' ? { dryGrass: 1, bareBranches: 0.25 } : { grass: 0.9, youngLeaves: 0.3 };
      case 'taiga':
        return variant === 'larch' ? { softNeedles: 0.8, needles: 0.5 } : variant === 'snowbound' ? { needles: 0.9, bareBranches: 0.3 } : { needles: 1 };
      case 'tundra':
        return variant === 'polar' ? { dryGrass: 0.1 } : variant === 'fall' ? { heather: 0.6, dryGrass: 0.4 } : { heather: 0.6, grass: 0.4 };
      case 'mediterranean':
        return variant === 'pines' ? { needles: 0.9, dryGrass: 0.3 } : { hardLeaves: 0.6, needles: 0.4, dryGrass: 0.3 };
      case 'heath':
        return variant === 'bog' ? { heather: 0.6, reeds: 0.5 } : { heather: 1, dryGrass: 0.4 };
      case 'swamp':
        return variant === 'mangrove' ? { hardLeaves: 0.8 } : { softNeedles: 0.6, reeds: 0.8 };
      case 'beach':
        return variant === 'tropical' ? { palms: 0.8 } : { dryGrass: 0.5 };
      case 'geothermal':
        return { dryGrass: 0.4, bareBranches: 0.3 };
      case 'frond':
        return { fans: 1 };
      case 'lantern':
        return variant === 'grove' ? { films: 0.8, reeds: 0.5 } : { reeds: 0.9, films: 0.3 };
      case 'fungal':
        return variant === 'lichen' ? { heather: 0.3 } : {};
      case 'floaters':
        return { streamers: 0.8 };
      default:
        return {};
    }
  })();
  return (Object.entries(grown) as [PlantKind, number][]).map(([kind, amount], i) => ({
    kind,
    amount: amount * Math.min(1, PLANTS[kind].low ? 0.5 + detail / 1.2 : detail / 0.6),
    seed: (Math.imul(seed, 0x9e3779b1) ^ Math.imul(i + 1, 0x85ebca6b)) >>> 0,
  }));
}

/** What the land does to the wind: how rough, how hollow, how many edges. */
function reliefOf(biome: Biome, variant: Variant): [rough: number, hollow: number, keen: number] {
  switch (biome) {
    case 'desert':
      return variant === 'canyon' ? [0.5, 1, 0.6] : [0.1, 0, 0.1];
    case 'ice':
      return variant === 'pack' ? [0.2, 0.15, 0.7] : [0.3, 0.5, 0.9];
    case 'volcanic':
      return [0.9, 0.25, 0.5];
    case 'rocky':
      return variant === 'pillars' ? [0.7, 0.3, 0.8] : [0.8, 0.2, 0.5];
    case 'crystal':
      return variant === 'glass' ? [0.05, 0, 0.5] : [0.4, 0.1, 1];
    case 'saltflat':
      return [0, 0, 0.1];
    case 'spires':
      return [0.5, 0.4, 0.7];
    case 'fungal':
      return variant === 'lichen' ? [0.6, 0.1, 0.4] : [0.3, 0.3, 0.2];
    case 'beach':
      return variant === 'cliffs' ? [0.5, 0.7, 0.6] : [0.2, 0, 0.2];
    case 'tundra':
      return variant === 'polar' ? [0.1, 0, 0.7] : [0.35, 0, 0.4];
    case 'heath':
      return [0.4, 0.2, 0.5];
    case 'forest':
      return [0.3, 0, variant === 'winter' ? 0.6 : 0.35];
    case 'taiga':
      return [0.3, 0, 0.35];
    case 'geothermal':
      return [0.4, 0.1, 0.4];
    case 'floaters':
      return [0.4, 0, 0.5];
    default:
      return [0.2, 0, 0.2];
  }
}

/** The echo of the place: the open air's faint one, more among trees and between a canyon's walls, the gate room's. */
/**
 * A cave's walls by its look (the owner, 2026-12-05: "the caves should have echo/reverb, depending on their sub
 * biomes"), as a wide hall of it rings (s) and how bright they send a sound back: smooth ice longest and brightest, a
 * crystal cave's hard facets nearly as much, bare rock long and darker, a magma cave's hot shimmering air scattering
 * the highs, steam's damp in a fumarole's, soft growth over a fungal cave's walls taking much of it. One open to the
 * sky (a shaft, a moulin) lets part of it out above: shorter.
 */
export const CAVE_SPACES: Record<string, { decay: number; brightness: number }> = {
  blue: { decay: 3.8, brightness: 0.8 },
  crystals: { decay: 3.5, brightness: 0.75 },
  gloom: { decay: 3.4, brightness: 0.6 },
  dark: { decay: 3.2, brightness: 0.45 },
  magma: { decay: 2.6, brightness: 0.35 },
  shaft: { decay: 2.4, brightness: 0.45 },
  fumarole: { decay: 2.2, brightness: 0.4 },
  moulin: { decay: 2.2, brightness: 0.7 },
  fungi: { decay: 1.8, brightness: 0.25 },
};

function spaceOf(kind: SoundKind, biome: Biome, variant: Variant, shelter: Shelter): Space {
  if (kind === 'gateRoom') return { decay: 1.6, send: 0.35, brightness: 0.55 };
  // Under the sea: the surface and the floor sending a sound back and forth, dull (the water and the sand take the
  // highs), shorter in the shallows among the reef and the kelp, long over the abyss's floor. At water's speed: back from
  // the surface 11 ms on from 8 m, where in air it would take 47.
  if (shelter.by === 'water') return { decay: shelter.depth > 100 ? 2 : 0.8, send: 0.4, brightness: 0.15, predelay: Math.min(0.05, (2 * shelter.depth) / WATER_SPEED) };
  // A cave: its walls by its look (CAVE_SPACES), its size by how close it is (realms.ts caveCloseness). A wide hall
  // rings longest, its far walls' first reflections a tenth of a second on; a chamber shorter as it closes in (three
  // quarters of a hall's to under a third), its walls near (30 ms to 8), more of what is heard its echo.
  if (shelter.by === 'rock') {
    const walls = CAVE_SPACES[variant] ?? CAVE_SPACES.dark!;
    const close = shelter.closeness > 0 ? (shelter.closeness - 0.3) / 0.7 : -1;
    if (close < 0) return { decay: walls.decay, send: 0.35, brightness: walls.brightness, predelay: 0.09 };
    return { decay: walls.decay * (0.75 - 0.45 * close), send: 0.3 + 0.15 * close, brightness: walls.brightness, predelay: 0.03 - 0.022 * close };
  }
  if (variant === 'canyon' || variant === 'cliffs' || variant === 'pillars' || variant === 'towers') return { decay: 2.2, send: 0.22, brightness: 0.6 };
  if (['forest', 'jungle', 'taiga', 'frond', 'fungal'].includes(biome)) return { decay: 1.2, send: 0.16, brightness: 0.45 };
  return { decay: 0.8, send: 0.08, brightness: 0.5 };
}

/**
 * A planet to the ear, from its environment in its season's look (as the scene shows it) and its seed. `earth`: the
 * SGC's gate room, deep in Cheyenne Mountain (shared `planet.alarm`): none of the planet's own reaches it.
 */
export function soundWorld(env: Environment, seed: number, earth = false): SoundWorld {
  const variant = variantOf(env, seed);
  const realm = realmOf(env);
  const kind: SoundKind = earth ? 'gateRoom' : realm === 'undersea' ? 'undersea' : realm === 'cavern' ? 'cavern' : 'open';
  const random = seededRandom(seed, 211);
  const [rough, hollow, keen] = reliefOf(env.biome, variant);
  const low = 70 + 90 * seededRandom(seed, 213)();
  const icy = env.biome === 'ice' || env.biome === 'icecave' || variant === 'polar' || variant === 'snowbound';
  const shelter = shelterOf(kind, env, variant, seed);
  const features = kind === 'gateRoom' ? [] : featuresOf(env, seed, variant);
  return {
    seed,
    kind,
    biome: env.biome,
    variant,
    ground: groundOf(env.biome, variant),
    cover: {
      ...coverOf(env.biome, variant),
      plants: kind === 'open' ? plantsOf(env.biome, variant, env.detail, seed) : [],
      // (A crystal's edges are far thinner than a rock's.)
      edges: [4 + 6 * random(), 10 + 15 * random()].map((mm) => Math.round(mm * (env.biome === 'crystal' ? 0.4 : 1) * 10) / 10) as [number, number],
      relief: { rough, hollow, keen, notes: [Math.round(low), Math.round(low * (1.3 + 0.5 * random()))] },
    },
    space: spaceOf(kind, env.biome, variant, shelter),
    // The gate room's air is the mountain's (Earth's); under the sea, water carries it (as loud, muffled as heard through
    // it: MURK, hardly taking the highs over distance: a fiftieth of air's); the planet's own elsewhere.
    air: earth ? { level: 1, cutoff: 20000, absorb: 1 } : shelter.by === 'water' ? { level: 1, cutoff: MURK(shelter.depth), absorb: 0.02 } : airOf(env.atmosphere),
    grains: icy ? 'snow' : 'sand',
    cloudBase: 1.2 * Math.min(2.5, Math.max(0.5, (starSystem(env, seed).planet.scaleHeight || 8.5) / 8.5)),
    land: kind === 'open' ? landOf(env, seed) : { echoes: [], enclosure: 0 },
    shelter,
    life: kind === 'gateRoom' ? NO_LIFE : lifeOf(env, seed, variant),
    features,
    auroraOf: kind === 'open' && features.some((f) => f.kind === 'aurora') ? { system: starSystem(env, seed), giant: planetGiant(seed, env) !== null } : null,
  };
}
