// A planet's environment: its biome, its atmosphere (pressure, gases, dust, haze, clouds), its star and
// its day. The server stores it per planet; planets made before it existed (every imported one) get one
// derived from their seed and colours, so they keep their look and gain a sky, a biome and a day.
// The clock is anchored to the server's time, so every player on a planet sees the same hour, across
// restarts too. Pure: the sky colours themselves are computed by the web app (web/src/lib/atmosphere.ts).
import { z } from 'zod';
import { seededRandom } from './random.js';
import { giantTides, sunDeclination, yearOf, yearPhase } from './calendar.js';
import { gasGiant } from './giant.js';
import { hasWater, IO_TIDES, rockPossible } from './geology.js';
import { averageColor, toHsl } from './color.js';
import { gateTime, overEarth, solarTime } from './ephemeris.js';
import { seededStars, type StarLayout, type StellarKind } from './stars.js';
import { planetBody, tidalLock } from './system.js';

export const BIOMES = [
  'desert', 'forest', 'jungle', 'plains', 'ice', 'beach', 'volcanic', 'rocky', 'crystal', 'swamp',
  'savanna', 'taiga', 'tundra', 'mediterranean', 'fungal', 'frond', 'lantern',
  'heath', 'saltflat', 'geothermal', 'floaters', 'spires', 'undersea', 'cavern', 'icecave',
] as const;
export type Biome = (typeof BIOMES)[number];

export const BIOME_LABELS: Record<Biome, string> = {
  desert: 'Desert',
  forest: 'Forest',
  jungle: 'Jungle',
  plains: 'Grassland',
  ice: 'Ice',
  beach: 'Beach',
  volcanic: 'Volcanic',
  rocky: 'Rocky',
  crystal: 'Crystal',
  swamp: 'Swamp',
  savanna: 'Savanna',
  taiga: 'Taiga (boreal forest)',
  tundra: 'Tundra',
  mediterranean: 'Mediterranean scrub',
  fungal: 'Column forest',
  frond: 'Frond forest',
  lantern: 'Lantern marsh',
  heath: 'Heath (moorland)',
  saltflat: 'Salt flat',
  geothermal: 'Geothermal basin',
  floaters: 'Floater grove',
  spires: 'Spire reef',
  undersea: 'Ocean (under the sea)',
  cavern: 'Underground (a cavern)',
  icecave: 'Underground (an ice cave)',
};

/**
  * The biomes of no Earth (the owner's alien worlds, near enough to real life): a forest of living columns (`fungal`: "Column forest" since 2026-12-13)
 * glowing in the dark as foxfire does; a forest of tall feathery fronds, like the sea pens and the first
 * life of Earth's oceans grown on land, their midribs glowing blue; a marsh whose water glows where it
 * moves, as plankton does, among stalks hung with glowing lanterns and pitcher plants.
 */
export const ALIEN_BIOMES: readonly Biome[] = ['fungal', 'frond', 'lantern', 'floaters', 'spires'];

/**
 * Each biome's variants, its classic look first (the owner's request of 2026-12-04: at least two versions of every
 * biome, for variety). A planet may choose one; one that hasn't gets one by its seed (`variantOf`).
 */
export const VARIANTS = {
  desert: ['erg', 'canyon'],
  forest: ['mixed', 'spring', 'autumn', 'winter'],
  jungle: ['lowland', 'cloud'],
  plains: ['grass', 'flowers'],
  ice: ['glacier', 'pack'],
  beach: ['tropical', 'cliffs'],
  volcanic: ['ash', 'lava'],
  rocky: ['barren', 'pillars'],
  crystal: ['shards', 'glass'],
  swamp: ['cypress', 'mangrove'],
  savanna: ['dry', 'green'],
  taiga: ['spruce', 'thaw', 'larch', 'snowbound'],
  tundra: ['summer', 'lakes', 'fall', 'polar'],
  mediterranean: ['maquis', 'pines'],
  fungal: ['columns', 'lichen'],
  frond: ['fronds', 'fans'],
  lantern: ['marsh', 'grove'],
  heath: ['moor', 'bog'],
  saltflat: ['crust', 'mirror'],
  geothermal: ['springs', 'geysers'],
  floaters: ['tethered', 'drifting'],
  spires: ['reef', 'towers'],
  // The owner's request of 2026-12-05: an ocean world whose gate stands under the sea, on its floor; a gate in a
  // cavern lit by what it holds (glowing crystals, luminous fungi, magma, a shaft of daylight, or hardly at all).
  undersea: ['coral', 'kelp', 'abyss'],
  cavern: ['crystals', 'fungi', 'magma', 'shaft', 'dark'],
  // An ice cave (the owner's request, 2026-12-05): a cave where the ground is frozen, lit blue through its ice, by a
  // moulin's shaft of daylight, by a fumarole's heat, or hardly at all.
  icecave: ['blue', 'moulin', 'fumarole', 'gloom'],
} as const satisfies Record<Biome, readonly [string, ...string[]]>;
export type Variant = (typeof VARIANTS)[Biome][number];

/**
 * The season a variant shows (the owner's rule: a biome shown in one season is shown in all of them): forests, the
 * taiga and the tundra in spring, summer, autumn and winter; the savanna in its dry and rainy seasons.
 */
export type Season = 'spring' | 'summer' | 'autumn' | 'winter' | 'dry' | 'wet';
export const VARIANT_SEASONS: Partial<Record<Variant, Season>> = {
  mixed: 'summer', spring: 'spring', autumn: 'autumn', winter: 'winter',
  spruce: 'summer', thaw: 'spring', larch: 'autumn', snowbound: 'winter',
  summer: 'summer', lakes: 'spring', fall: 'autumn', polar: 'winter',
  dry: 'dry', green: 'wet',
};
export const VARIANT_LABELS: Record<Variant, string> = {
  erg: 'Sand sea', canyon: 'Canyon country',
  mixed: 'Summer woods', spring: 'Spring woods', autumn: 'Autumn woods', winter: 'Winter woods',
  lowland: 'Lowland rainforest', cloud: 'Cloud forest',
  grass: 'Grassland', flowers: 'Wildflower meadow',
  glacier: 'Glaciers', pack: 'Frozen sea',
  tropical: 'Tropical shore', cliffs: 'Cliffed coast',
  ash: 'Ash and cinders', lava: 'Lava world',
  barren: 'Barren hills', pillars: 'Stone pillars',
  shards: 'Crystal shards', glass: 'Glass plain',
  cypress: 'Cypress swamp', mangrove: 'Mangroves',
  dry: 'Dry season', green: 'Rainy season',
  spruce: 'Summer spruce', thaw: 'Spring thaw', larch: 'Autumn larches', snowbound: 'Snowbound winter',
  summer: 'Summer heath', lakes: 'Spring thaw lakes', fall: 'Autumn colours', polar: 'Polar winter',
  maquis: 'Maquis', pines: 'Stone pine woods',
  columns: 'Living columns', lichen: 'Lichen barrens',
  fronds: 'Fronds', fans: 'Giant fans',
  marsh: 'Lantern marsh', grove: 'Lantern trees',
  moor: 'Heather moor', bog: 'Blanket bog',
  crust: 'Salt crust', mirror: 'Flooded mirror',
  springs: 'Hot springs', geysers: 'Geyser field',
  tethered: 'Tethered grove', drifting: 'Drifting swarm',
  reef: 'Spire reef', towers: 'Great towers',
  coral: 'Coral shallows', kelp: 'Kelp forest', abyss: 'The deep',
  crystals: 'Crystal grotto', fungi: 'Glowing fungi', magma: 'Magma seams', shaft: 'A shaft of daylight', dark: 'Darkness', blue: 'Blue light through the ice', moulin: "A moulin's shaft of daylight", fumarole: "A fumarole's heat", gloom: 'Darkness in the ice',
};

/**
 * The bedrock, which shapes the stones and the far landforms: granite weathers into rounded boulders, tors
 * and domes; basalt breaks into dark angular blocks and columns; sandstone into layered slabs, mesas and
 * buttes; limestone into pale pitted rock and karst towers; slate into thin flat shards and jagged crags;
 * quartz into glassy shards.
 */
export const ROCKS = ['granite', 'basalt', 'sandstone', 'limestone', 'slate', 'quartz'] as const;
export type Rock = (typeof ROCKS)[number];

export const ROCK_LABELS: Record<Rock, string> = {
  granite: 'Granite',
  basalt: 'Basalt',
  sandstone: 'Sandstone',
  limestone: 'Limestone',
  slate: 'Slate',
  quartz: 'Quartz',
};

/** What the gate stands on: a stone platform with steps, or the ground, the ring's foot buried in it. */
export const MOUNTS = ['ramp', 'buried'] as const;
export type Mount = (typeof MOUNTS)[number];

export const GASES = ['n2', 'o2', 'ar', 'co2', 'ch4', 'h2o', 'so2'] as const;
export type Gas = (typeof GASES)[number];

export const GAS_LABELS: Record<Gas, string> = {
  n2: 'Nitrogen N₂',
  o2: 'Oxygen O₂',
  ar: 'Argon Ar',
  co2: 'Carbon dioxide CO₂',
  ch4: 'Methane CH₄',
  h2o: 'Water vapour H₂O',
  so2: 'Sulfur dioxide SO₂',
};

/** g/mol, for the column of gas a pressure holds (heavier gas: fewer molecules for the same pressure). */
export const MOLAR_MASS: Record<Gas, number> = { n2: 28, o2: 32, ar: 40, co2: 44, ch4: 16, h2o: 18, so2: 64 };

const fraction = z.number().min(0).max(1);

export const atmosphereSchema = z.strictObject({
  /** Surface pressure in bar (Earth 1, Mars 0.006, Titan 1.5, Venus 92). */
  pressure: z.number().min(0).max(100),
  /** Volume fractions; they are normalised when used, so they needn't add up to exactly 1. */
  gases: z.strictObject({ n2: fraction, o2: fraction, ar: fraction, co2: fraction, ch4: fraction, h2o: fraction, so2: fraction }),
  /** Suspended dust (Mars), 0 to 1: optical depth up to 2. */
  dust: fraction,
  /** Photochemical haze (Titan's tholins, smog), 0 to 1. */
  haze: fraction,
  /** Cloud cover, 0 clear to 1 overcast. */
  clouds: fraction,
});

/** The gas giants' kinds and ring materials (giant.ts has their labels; these are here for the schema). */
const GIANT_KIND_NAMES = ['jovian', 'saturnian', 'ice', 'neptunian'] as const;
const RING_MATERIAL_NAMES = ['icy', 'rocky', 'metallic'] as const;

/**
 * A gas giant chosen by hand (an admin's world): each part given here, the rest rolled by the seed as for any
 * giant, its path in the sky too (so it rises, sets and sways like the others).
 */
export const giantChoiceSchema = z.strictObject({
  /** Its model: banded, ringed, pale ice or deep blue. */
  kind: z.enum(GIANT_KIND_NAMES).optional(),
  /** Its radius in the sky, px on a full-size screen; its orbit follows (far below 120, close below 280, very close). */
  size: z.number().min(45).max(620).optional(),
  /** Its colour: the bands take its hue and strength, keeping their own light and dark. */
  color: z.string().regex(/^#[0-9a-fA-F]{6}$/).optional(),
  /** The tilt of its bands and rings, degrees. */
  tilt: z.number().min(-70).max(70).optional(),
  /** A great storm in its clouds, or none. */
  storm: z.boolean().optional(),
  /** Its rings: none, or of a material, a width (in its radius) and how open they look. */
  rings: z
    .union([
      z.literal('none'),
      z.strictObject({ material: z.enum(RING_MATERIAL_NAMES).optional(), width: z.number().min(0.05).max(2).optional(), open: z.number().min(0.02).max(0.6).optional() }),
    ])
    .optional(),
});
export type GiantChoice = z.infer<typeof giantChoiceSchema>;

/** The kinds of star and the layouts a star system set by hand may have (stars.ts). */
export const STELLAR_KIND_NAMES = ['main', 'brown dwarf', 'white dwarf', 'giant', 'supergiant', 'wolf-rayet', 'neutron star', 'pulsar', 'magnetar', 'black hole'] as const satisfies readonly StellarKind[];
export const STAR_LAYOUT_NAMES = ['single', 'close pair', 'wide pair', 'triple'] as const satisfies readonly StarLayout[];

export const environmentSchema = z.strictObject({
  /** 'ocean' was the beach biome's first name: planets saved with it read as beaches. */
  biome: z.preprocess((v) => (v === 'ocean' ? 'beach' : v), z.enum(BIOMES)),
  /** The bedrock; absent: the biome's usual rock, by seed (`rockOf`). */
  rock: z.enum(ROCKS).optional(),
  /** One of the biome's variants (`VARIANTS`); absent, or not one of its biome's: by seed (`variantOf`). */
  variant: z.string().regex(/^[a-z]{2,16}$/).optional(),
  /** How much the biome draws: 0 bare hills, 1 dense. */
  detail: fraction,
  /** 'atmosphere': the sky is computed from the gases. 'painted': the planet's sky colour is the daytime sky. */
  sky: z.enum(['atmosphere', 'painted']),
  atmosphere: atmosphereSchema,
  star: z.strictObject({
    /** Kelvin: 3000 red dwarf, 5800 the Sun, 10000 blue-white. */
    temperature: z.number().min(2000).max(15000),
    /** Light received, times Earth's. */
    insolation: z.number().min(0.01).max(5),
  }),
  day: z.strictObject({
    /** One full day, in real minutes. */
    minutes: z.number().min(2).max(1440),
    /** Where in its day the planet was at the epoch, 0 to 1. */
    offset: fraction,
    /** Latitude of the gate in degrees: how high the sun climbs and how long days and nights are. */
    latitude: z.number().min(-80).max(80),
    /**
     * Tidally locked to its star (system.ts `tidalLock`): the gate's longitude from the point under the sun, degrees
     * (0 the sun overhead at the equator, ±90 the twilight band, ±180 the middle of the night side). Its sun stands
     * still there; its stars turn once a year. Absent: the planet turns.
     */
    locked: z.number().min(-180).max(180).optional(),
  }),
  moons: z.number().int().min(0).max(3),
  /** Environments saved before this existed get a ramp. */
  mount: z.enum(MOUNTS).default('ramp'),
  /**
   * 'chosen': the air, sky, star, day and moons were set by hand, in the full planet editor (only for the accounts
   * the server allows: FULL_EDITOR_ACCOUNTS), and are kept as they are. 'earth': Earth itself (solar.ts), its star system
   * and its sky the real ones (the planet info, the scene viewer; the server stores no such world). Absent or 'seed':
   * rolled by the seed.
   */
  world: z.enum(['seed', 'chosen', 'earth']).optional(),
  /** With a world set by hand: the gas giant it orbits, chosen (`giantChoiceSchema`), or 'none'. Absent: the seed's. */
  giant: z.union([z.literal('none'), giantChoiceSchema]).optional(),
  /**
   * With a world set by hand (or in the scene viewer): its year (calendar.ts): its length in real hours, its axis's
   * tilt (degrees), where in its year it was at the epoch. Absent: the seed's (or its gas giant's).
   */
  year: z.strictObject({ hours: z.number().min(1).max(2000), tilt: z.number().min(0).max(90), offset: fraction }).optional(),
  /**
   * With a world set by hand (or in the scene viewer): its body (system.ts): its radius, Earth's = 1. Absent: the seed's,
   * within what its air allows. Its mass, gravity, field and the rest follow from it.
   */
  body: z.strictObject({ radius: z.number().min(0.1).max(2.5) }).optional(),
  /**
   * With a world set by hand (an admin's star system editor, or the scene viewer): its stars (stars.ts `chosenStars`):
   * their layout, each one's kind (a main-sequence star's temperature; a black hole's disc or none), how far apart
   * (AU). The planet's light (`star.temperature`) is theirs. Absent: the seed's.
   */
  stars: z
    .strictObject({
      layout: z.enum(STAR_LAYOUT_NAMES),
      stars: z.array(z.strictObject({ kind: z.enum(STELLAR_KIND_NAMES), temperature: z.number().min(2400).max(45000).optional(), disc: z.boolean().optional(), view: z.enum(['edge', 'face']).optional() })).min(1).max(3),
      separation: z.number().min(0.01).max(5000).optional(),
    })
    .optional(),
});

export { GIANT_KIND_NAMES, RING_MATERIAL_NAMES };

export type Atmosphere = z.infer<typeof atmosphereSchema>;
export type Environment = z.infer<typeof environmentSchema>;
/** What the editor and the API accept (the mount may be left out). */
export type EnvironmentInput = z.input<typeof environmentSchema>;

// ------------------------------------------------------------------------------------------ presets

const gases = (g: Partial<Record<Gas, number>>): Atmosphere['gases'] => ({ n2: 0, o2: 0, ar: 0, co2: 0, ch4: 0, h2o: 0, so2: 0, ...g });

const EARTH_AIR = gases({ n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0.0000018, h2o: 0.01 });

export const ATMOSPHERE_PRESETS = {
  earth: { label: 'Earth-like', atmosphere: { pressure: 1, gases: EARTH_AIR, dust: 0.03, haze: 0, clouds: 0.4 } },
  mars: { label: 'Mars-like', atmosphere: { pressure: 0.006, gases: gases({ co2: 0.95, n2: 0.028, ar: 0.02, o2: 0.002 }), dust: 0.45, haze: 0, clouds: 0.05 } },
  titan: { label: 'Titan-like', atmosphere: { pressure: 1.47, gases: gases({ n2: 0.95, ch4: 0.049, ar: 0.001 }), dust: 0, haze: 0.8, clouds: 0.1 } },
  venus: { label: 'Venus-like', atmosphere: { pressure: 92, gases: gases({ co2: 0.965, n2: 0.035, so2: 0.00015 }), dust: 0, haze: 0.2, clouds: 1 } },
  archean: { label: 'Early Earth', atmosphere: { pressure: 1.2, gases: gases({ n2: 0.88, co2: 0.1, ch4: 0.01, h2o: 0.01 }), dust: 0.05, haze: 0.35, clouds: 0.35 } },
  airless: { label: 'Airless', atmosphere: { pressure: 0, gases: gases({ n2: 1 }), dust: 0, haze: 0, clouds: 0 } },
} satisfies Record<string, { label: string; atmosphere: Atmosphere }>;

export type AtmospherePreset = keyof typeof ATMOSPHERE_PRESETS;

/** Volume fractions that add up to 1 (all nitrogen if none is given). */
export function normalizedGases(atmosphere: Atmosphere): Record<Gas, number> {
  const total = GASES.reduce((sum, gas) => sum + atmosphere.gases[gas], 0);
  if (total <= 0) return { ...gases({ n2: 1 }) };
  return Object.fromEntries(GASES.map((gas) => [gas, atmosphere.gases[gas] / total])) as Record<Gas, number>;
}

/** Mean molar mass of the air, g/mol. */
export function meanMolarMass(atmosphere: Atmosphere): number {
  const x = normalizedGases(atmosphere);
  return GASES.reduce((sum, gas) => sum + x[gas] * MOLAR_MASS[gas], 0);
}

// ------------------------------------------------------------------------------------------ old planets

export { seededRandom };

/** The ground and hill colours the old signup started with: most players never changed them. */
export const OLD_DEFAULT = {
  front: 'linear-gradient(0deg, rgb(201, 168, 92) 0%, rgba(255, 209, 136, 1) 40%)',
  mid: 'linear-gradient(0deg, rgb(255, 235, 199) 0%, rgb(255, 193, 136) 50%)',
};

/** How often a planet that never chose its colours gets each biome: living worlds most. */
const SEEDED_BIOMES: [Biome, number][] = [
  ['plains', 1], ['forest', 1], ['mediterranean', 1], ['savanna', 1], ['beach', 1], ['jungle', 0.8], ['taiga', 0.8], ['desert', 0.8],
  ['swamp', 0.6], ['tundra', 0.6], ['rocky', 0.6], ['ice', 0.5], ['volcanic', 0.5], ['crystal', 0.3],
];

/**
 * How often such a planet is an alien world instead, and which: rolled on a stream of its own, so every
 * other planet keeps the biome it had.
 */
const ALIEN_ODDS = 0.16;
const SEEDED_ALIENS: [Biome, number][] = [['fungal', 1], ['frond', 1], ['lantern', 1]];

const pickWeighted = (list: [Biome, number][], roll: number): Biome => {
  let left = roll * list.reduce((sum, [, w]) => sum + w, 0);
  for (const [biome, w] of list) {
    if ((left -= w) < 0) return biome;
  }
  return list[0]![0];
};

const sameColor = (a: string, b: string) => a.replace(/\s+/g, '').toLowerCase() === b.replace(/\s+/g, '').toLowerCase();

/** Whether a planet still has the old signup's untouched ground and hill colours. */
export function hasDefaultColors(colors: { front: string; mid: string }): boolean {
  return sameColor(colors.front, OLD_DEFAULT.front) && sameColor(colors.mid, OLD_DEFAULT.mid);
}

/**
 * The biome the ground colour suggests (sand: desert, green: forest, white: ice, blue: a beach by the sea...).
 * A planet that kept the default colours chose nothing: its seed picks its biome.
 */
export function biomeForColors(colors: { front: string; mid: string }, seed: number): Biome {
  if (hasDefaultColors(colors)) {
    const alien = seededRandom(seed, 6);
    if (alien() < ALIEN_ODDS) return pickWeighted(SEEDED_ALIENS, alien());
    return pickWeighted(SEEDED_BIOMES, seededRandom(seed, 3)());
  }
  const ground = toHsl(averageColor(colors.front));
  const hills = toHsl(averageColor(colors.mid));
  const random = seededRandom(seed, 1);
  const { h, s, l } = ground;
  if (l > 0.82 && s < 0.5) return 'ice';
  if (l < 0.14) return 'volcanic';
  if (s < 0.12) return l > 0.86 ? 'ice' : 'rocky';
  if (h >= 330 || h < 15) return s > 0.45 && l < 0.42 ? 'volcanic' : 'desert';
  if (h < 50) return l < 0.28 ? 'rocky' : 'desert';
  if (h < 70) return l < 0.32 ? 'swamp' : 'plains';
  if (h < 170) {
    if (s < 0.22 || (l < 0.2 && hills.l < 0.3)) return 'swamp';
    if (l > 0.5) return 'plains';
    return random() < 0.4 && s > 0.45 ? 'jungle' : 'forest';
  }
  // Dark blue-green ground: a glowing marsh; dark violet: a fungal forest.
  if (h < 255) return l > 0.75 ? 'ice' : l < 0.25 && h < 215 ? 'lantern' : 'beach';
  return l < 0.3 && h < 320 ? 'fungal' : 'crystal';
}

export const BIOME_AIR: Record<Biome, Atmosphere> = {
  desert: { pressure: 0.9, gases: { ...EARTH_AIR, h2o: 0.002 }, dust: 0.15, haze: 0, clouds: 0.05 },
  forest: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.015 }, dust: 0.03, haze: 0.05, clouds: 0.45 },
  jungle: { pressure: 1.1, gases: { ...EARTH_AIR, h2o: 0.03 }, dust: 0.02, haze: 0.15, clouds: 0.6 },
  plains: { pressure: 1, gases: EARTH_AIR, dust: 0.06, haze: 0, clouds: 0.35 },
  ice: { pressure: 0.8, gases: { ...EARTH_AIR, h2o: 0.001 }, dust: 0.01, haze: 0, clouds: 0.25 },
  beach: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.02 }, dust: 0.02, haze: 0.05, clouds: 0.5 },
  volcanic: { pressure: 1.5, gases: gases({ n2: 0.6, co2: 0.3, h2o: 0.04, so2: 0.02, ar: 0.01, o2: 0.03 }), dust: 0.3, haze: 0.25, clouds: 0.5 },
  rocky: { pressure: 0.4, gases: gases({ n2: 0.9, ar: 0.05, co2: 0.05 }), dust: 0.2, haze: 0, clouds: 0.1 },
  crystal: { pressure: 1.2, gases: gases({ n2: 0.7, ar: 0.25, o2: 0.05 }), dust: 0.02, haze: 0.15, clouds: 0.15 },
  swamp: { pressure: 1.2, gases: gases({ n2: 0.75, o2: 0.15, co2: 0.02, ch4: 0.01, h2o: 0.04, ar: 0.01 }), dust: 0.02, haze: 0.2, clouds: 0.6 },
  // Dry-season haze and dust over the grass; cold dry air over the boreal forest and the tundra; clear
  // summer skies over Mediterranean scrub.
  savanna: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.012 }, dust: 0.12, haze: 0.06, clouds: 0.25 },
  taiga: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.006 }, dust: 0.02, haze: 0.04, clouds: 0.5 },
  tundra: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.003 }, dust: 0.02, haze: 0.02, clouds: 0.55 },
  mediterranean: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.01 }, dust: 0.08, haze: 0.04, clouds: 0.15 },
  // Spores and damp under a dim star; warm wet air over the fronds; marsh gas over the lantern marsh.
  fungal: { pressure: 1.2, gases: { ...EARTH_AIR, co2: 0.006, h2o: 0.03 }, dust: 0.03, haze: 0.22, clouds: 0.6 },
  frond: { pressure: 1.1, gases: { ...EARTH_AIR, h2o: 0.025 }, dust: 0.02, haze: 0.08, clouds: 0.45 },
  lantern: { pressure: 1.2, gases: { ...EARTH_AIR, ch4: 0.00005, h2o: 0.035 }, dust: 0.02, haze: 0.18, clouds: 0.55 },
  // Wet wind and low cloud over the moor; the dry glare of a salt pan; steam over the springs; warm still air for
  // the floaters to hang in; clear warm air over the spires.
  heath: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.012 }, dust: 0.02, haze: 0.08, clouds: 0.6 },
  saltflat: { pressure: 0.95, gases: { ...EARTH_AIR, h2o: 0.002 }, dust: 0.08, haze: 0.04, clouds: 0.08 },
  geothermal: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.012, so2: 0.00002 }, dust: 0.03, haze: 0.12, clouds: 0.45 },
  floaters: { pressure: 1.4, gases: { ...EARTH_AIR, h2o: 0.022 }, dust: 0.02, haze: 0.12, clouds: 0.35 },
  spires: { pressure: 1.1, gases: { ...EARTH_AIR, h2o: 0.014 }, dust: 0.05, haze: 0.05, clouds: 0.3 },
  // Wet sea air over an ocean world; a cave's world's own air (a cavern's world is rolled for its surface's biome).
  undersea: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.022 }, dust: 0.01, haze: 0.05, clouds: 0.55 },
  cavern: { pressure: 1, gases: { ...EARTH_AIR, h2o: 0.01 }, dust: 0.02, haze: 0.04, clouds: 0.4 },
  icecave: { pressure: 0.9, gases: { ...EARTH_AIR, h2o: 0.002 }, dust: 0.01, haze: 0.03, clouds: 0.45 },
};


const round = (n: number, step: number) => Math.round(n / step) * step;

/** How often each biome's gates are sunk in the ground rather than on a platform. */
const BURIED: Record<Biome, number> = {
  desert: 0.3, forest: 0.55, jungle: 0.6, plains: 0.45, ice: 0.6, beach: 0.2, volcanic: 0.5, rocky: 0.5, crystal: 0.5, swamp: 0.7,
  savanna: 0.5, taiga: 0.5, tundra: 0.55, mediterranean: 0.4, fungal: 0.65, frond: 0.5, lantern: 0.7,
  heath: 0.6, saltflat: 0.3, geothermal: 0.5, floaters: 0.55, spires: 0.4, undersea: 0.5, cavern: 0.6, icecave: 0.6,
};

// ------------------------------------------------------------------------------------------ seeded worlds
// Everything about a world but its biome, bedrock, mount and detail comes from its seed, chosen to be
// realistic for the biome: its air (pressure, gases, dust, haze, clouds), its star (colour, and the light
// it gets, solved so the air brings the surface to a temperature that suits the biome), the gate's latitude,
// the length of its day and its moons. The sky is always computed from that air.

type Range = [number, number];

/** How warm each biome's world is at the surface (°C), its kind of star (K), how far the gate is from the
 * equator (degrees), and how much water vapour its air holds. */
const WORLDS: Record<Biome, { temperature: Range; star: Range; latitude: Range; humidity: Range }> = {
  jungle: { temperature: [24, 30], star: [5200, 6600], latitude: [0, 15], humidity: [0.025, 0.04] },
  savanna: { temperature: [22, 30], star: [5000, 6600], latitude: [5, 22], humidity: [0.008, 0.015] },
  desert: { temperature: [26, 42], star: [5000, 7000], latitude: [15, 32], humidity: [0.001, 0.004] },
  beach: { temperature: [20, 28], star: [4800, 6400], latitude: [0, 30], humidity: [0.015, 0.025] },
  swamp: { temperature: [16, 26], star: [4600, 6400], latitude: [20, 40], humidity: [0.02, 0.035] },
  mediterranean: { temperature: [15, 21], star: [5000, 6400], latitude: [32, 44], humidity: [0.006, 0.012] },
  forest: { temperature: [8, 15], star: [4600, 6200], latitude: [38, 55], humidity: [0.01, 0.018] },
  plains: { temperature: [10, 18], star: [4600, 6400], latitude: [30, 50], humidity: [0.006, 0.012] },
  taiga: { temperature: [-4, 3], star: [3800, 6000], latitude: [50, 64], humidity: [0.004, 0.008] },
  tundra: { temperature: [-12, -5], star: [3400, 6000], latitude: [58, 70], humidity: [0.002, 0.004] },
  // Ice under white and blue-white stars (snow lit orange by a red dwarf read as sand: the owner, 2026-12-04).
  ice: { temperature: [-38, -14], star: [5400, 8400], latitude: [55, 72], humidity: [0.0005, 0.002] },
  volcanic: { temperature: [35, 90], star: [3000, 9000], latitude: [0, 60], humidity: [0.02, 0.05] },
  rocky: { temperature: [-60, 15], star: [3000, 9500], latitude: [0, 60], humidity: [0, 0.001] },
  crystal: { temperature: [-10, 28], star: [3200, 11000], latitude: [0, 60], humidity: [0.001, 0.006] },
  // Fungi need no light: their forests grow under dim red and orange dwarfs too.
  fungal: { temperature: [10, 22], star: [3000, 5400], latitude: [10, 50], humidity: [0.02, 0.035] },
  frond: { temperature: [18, 28], star: [4200, 7600], latitude: [0, 30], humidity: [0.018, 0.03] },
  lantern: { temperature: [14, 26], star: [3200, 6200], latitude: [10, 45], humidity: [0.025, 0.04] },
  heath: { temperature: [5, 12], star: [4600, 6200], latitude: [45, 60], humidity: [0.008, 0.015] },
  saltflat: { temperature: [18, 36], star: [5000, 7000], latitude: [15, 35], humidity: [0.001, 0.004] },
  geothermal: { temperature: [2, 14], star: [4600, 6400], latitude: [35, 66], humidity: [0.006, 0.014] },
  // Floaters need thick air to hang in; the spires' builders like it warm.
  floaters: { temperature: [16, 26], star: [4400, 7000], latitude: [5, 40], humidity: [0.015, 0.03] },
  spires: { temperature: [20, 31], star: [4800, 8000], latitude: [0, 30], humidity: [0.008, 0.02] },
  // An ocean world: liquid seas, so mild; a cavern under any world that could hold one.
  undersea: { temperature: [6, 26], star: [4200, 7200], latitude: [0, 50], humidity: [0.012, 0.025] },
  cavern: { temperature: [-20, 30], star: [3000, 9000], latitude: [0, 60], humidity: [0.004, 0.015] },
  icecave: { temperature: [-40, -4], star: [3000, 9000], latitude: [40, 80], humidity: [0.0005, 0.004] },
};

/**
 * How often a biome's world is hostile (by its own seed, `seededWorld` alone): a Martian desert or salt flat, a Titan,
 * an airless or thin-aired rock, a volcanic world's carbon dioxide, a crystal world's argon. The others never are.
 */
const HOSTILE: Partial<Record<Biome, number>> = { desert: 0.3, saltflat: 0.3, ice: 0.1, rocky: 1, volcanic: 1, crystal: 1, cavern: 0.5, icecave: 0.3 };

const LIVING: Biome[] = ['forest', 'jungle', 'plains', 'swamp', 'beach', 'savanna', 'taiga', 'tundra', 'mediterranean', 'fungal', 'frond', 'lantern', 'heath', 'geothermal', 'floaters', 'spires', 'undersea'];

/** The light received (× Earth's) that brings this air to `target` °C, found by bisection. */
function solveInsolation(env: Environment, target: number): number {
  let lo = Math.log(0.01);
  let hi = Math.log(5);
  for (let i = 0; i < 36; i++) {
    const mid = (lo + hi) / 2;
    const t = surfaceTemperature({ ...env, star: { ...env.star, insolation: Math.exp(mid) } });
    if (t < target) lo = mid;
    else hi = mid;
  }
  return Math.min(5, Math.max(0.01, round(Math.exp((lo + hi) / 2), 0.001)));
}

/**
 * A world's air, star, day and moons from its seed, realistic for its biome. Living worlds breathe an
 * oxygen-rich air (16 to 28 % O₂, 0.6 to 1.8 bar) as wet as their biome; some deserts are thin, dusty,
 * Martian worlds; some ice worlds Titans of nitrogen and methane; volcanic worlds thick with CO₂ and sulphur;
 * rocky worlds airless, Martian or thin nitrogen; crystal worlds argon-rich.
 */
export function seededWorld(
  seed: number,
  biome: Biome,
  options: { star?: number; hostile?: boolean } = {},
): Pick<Environment, 'sky' | 'atmosphere' | 'star' | 'day' | 'moons'> {
  const random = seededRandom(seed, 70);
  const pick = ([lo, hi]: Range) => lo + random() * (hi - lo);
  const logPick = ([lo, hi]: Range) => Math.exp(Math.log(lo) + random() * (Math.log(hi) - Math.log(lo)));
  const world = WORLDS[biome];
  const base = BIOME_AIR[biome];
  let temperature = world.temperature;
  let star = world.star;
  let g: Partial<Record<Gas, number>>;
  let pressure: number;
  let dust = base.dust * pick([0.6, 1.4]);
  let haze = Math.min(0.3, base.haze * pick([0.5, 1.5]));
  let clouds = Math.min(1, base.clouds * pick([0.7, 1.3]));
  const variant = random();
  // A hostile world (a thin Martian air, a Titan, an airless rock, a volcanic world's carbon dioxide, a crystal
  // world's argon), as the seed says, or as asked (the star system's generator: `seededPlanet`).
  const hostile = options.hostile ?? variant < (HOSTILE[biome] ?? 0);
  const breathable = (o2: Range, co2: Range, extra: Partial<Record<Gas, number>> = {}) => {
    const o = pick(o2);
    const c = logPick(co2);
    const ar = pick([0.005, 0.02]) + (extra.ar ?? 0);
    const h2o = pick(world.humidity);
    const rest = Object.values(extra).reduce((sum, v) => sum + v, 0) - (extra.ar ?? 0);
    g = { ...extra, o2: o, co2: c, ar, h2o, n2: 1 - o - c - ar - h2o - rest };
  };
  const martian = () => {
    pressure = logPick([0.004, 0.08]);
    const ar = pick([0.01, 0.03]);
    const co2 = pick([0.9, 0.97]);
    g = { co2, ar, n2: 1 - co2 - ar, h2o: pick([0.0001, 0.0005]) };
    dust = pick([0.3, 0.6]);
    haze = 0;
    clouds = pick([0.02, 0.08]);
    temperature = [-70, -30];
  };
  if (!hostile && biome === 'rocky') {
    // A barren world people can breathe on: dry, dusty, thin cloud.
    pressure = logPick([0.5, 1.2]);
    breathable([0.16, 0.24], [0.0003, 0.005]);
    dust = pick([0.08, 0.2]);
    haze = pick([0, 0.08]);
    clouds = pick([0.05, 0.2]);
  } else if (!hostile && biome === 'volcanic') {
    // Fire and ash, but an air to breathe: carbon dioxide and sulphur up but bearable, hot but survivable.
    pressure = logPick([0.8, 1.6]);
    breathable([0.16, 0.22], [0.005, 0.015], { so2: pick([2e-6, 1.2e-5]) });
    dust = pick([0.15, 0.3]);
    haze = pick([0.1, 0.25]);
    clouds = pick([0.3, 0.6]);
    temperature = [32, 48];
  } else if (!hostile && biome === 'crystal') {
    // Crystal fields under an argon-rich air with oxygen enough.
    pressure = logPick([0.7, 1.5]);
    breathable([0.16, 0.24], [0.0003, 0.004], { ar: pick([0.05, 0.15]) });
    dust = pick([0.01, 0.04]);
    haze = pick([0.05, 0.2]);
    clouds = pick([0.1, 0.25]);
  } else if (LIVING.includes(biome) || ((biome === 'desert' || biome === 'saltflat' || biome === 'ice') && !hostile)) {
    pressure = logPick([0.6, 1.8]);
    const o2 = pick([0.16, 0.28]);
    const ar = pick([0.005, 0.02]);
    // Fungi breathe out what they feed on: more CO₂ in their forests; marsh gas over swamps and marshes.
    const co2 = logPick(biome === 'fungal' ? [0.002, 0.012] : [0.0002, 0.004]);
    const ch4 = logPick(biome === 'swamp' || biome === 'lantern' ? [1e-5, 1e-4] : [1e-6, 4e-6]);
    const h2o = pick(world.humidity);
    g = { o2, ar, co2, ch4, h2o, n2: 1 - o2 - ar - co2 - ch4 - h2o };
  } else if (biome === 'desert' || biome === 'saltflat') {
    martian();
  } else if (biome === 'ice') {
    // A Titan: thick nitrogen, methane, orange haze, around −180 °C under any star.
    pressure = pick([1, 1.6]);
    const ch4 = pick([0.02, 0.06]);
    g = { ch4, ar: 0.001, n2: 1 - ch4 - 0.001 };
    haze = pick([0.5, 0.85]);
    clouds = pick([0.1, 0.3]);
    dust = 0;
    temperature = [-185, -170];
  } else if (biome === 'volcanic') {
    pressure = logPick([1, 6]);
    const co2 = pick([0.4, 0.9]);
    const so2 = pick([0.005, 0.03]);
    const h2o = pick(world.humidity);
    const o2 = pick([0.001, 0.01]);
    g = { co2, so2, h2o, o2, n2: 1 - co2 - so2 - h2o - o2 };
    dust = pick([0.2, 0.4]);
    haze = pick([0.1, 0.3]);
    clouds = pick([0.35, 0.7]);
  } else if (biome === 'rocky') {
    if (variant < 0.35) {
      pressure = 0;
      g = { n2: 1 };
      dust = 0;
      haze = 0;
      clouds = 0;
    } else if (variant < 0.65) martian();
    else {
      pressure = logPick([0.05, 0.5]);
      const ar = pick([0.03, 0.1]);
      const co2 = pick([0.001, 0.03]);
      g = { ar, co2, n2: 1 - ar - co2 };
      dust = pick([0.1, 0.25]);
      clouds = pick([0.05, 0.15]);
    }
  } else {
    // Crystal: argon-rich, a little oxygen.
    pressure = logPick([0.7, 1.6]);
    const ar = pick([0.15, 0.35]);
    const o2 = pick([0.02, 0.08]);
    const h2o = pick(world.humidity);
    g = { ar, o2, h2o, n2: 1 - ar - o2 - h2o };
    dust = pick([0.01, 0.04]);
    haze = pick([0.05, 0.2]);
    clouds = pick([0.1, 0.25]);
  }
  const all = gases(Object.fromEntries(Object.entries(g!).map(([k, v]) => [k, Number(Math.max(0, v).toPrecision(3))])));
  const atmosphere: Atmosphere = { pressure: Number(pressure!.toPrecision(3)), gases: all, dust: round(dust, 0.01), haze: round(haze, 0.01), clouds: round(clouds, 0.01) };
  const drawn = round(pick(star), 10);
  const starTemperature = options.star ?? drawn;
  const target = pick(temperature);
  const sign = random() < 0.5 ? -1 : 1;
  const day = { minutes: round(12 + random() * 48, 1), offset: round(random(), 0.001), latitude: round(sign * pick(world.latitude), 0.1) };
  const moons = [0, 1, 1, 1, 2, 2, 3][Math.floor(random() * 7)]!;
  const draft: Environment = { biome, detail: 0.6, sky: 'atmosphere', atmosphere, star: { temperature: starTemperature, insolation: 1 }, day, moons, mount: 'ramp' };
  return { sky: 'atmosphere', atmosphere, star: { temperature: starTemperature, insolation: solveInsolation(draft, target) }, day, moons };
}

// ------------------------------------------------------------------------------------------ the gate's world
// The pyramid (docs/PLANET_PLAN.md, phase 2): the seed's stars first (stars.ts), then the gate's world round them:
// hostile now and then (as often as its star makes it: rarely round a quiet star, mostly round a pulsar), its
// biome one its star's light suits (the biomes' own ranges, WORLDS), then its world for that biome (`seededWorld`:
// its air, its warmth and so its distance from the star, its day and moons); its look, bedrock, mount and detail by
// seed. Every planet whose world is rolled by its seed is wholly this (the owner's decision, 2026-12-05).

/** How often each biome is the gate's world (a living one most often); the alien ones on their own share. */
const GATE_BIOMES: [Biome, number][] = [
  ['plains', 1], ['forest', 1], ['mediterranean', 1], ['savanna', 1], ['beach', 1], ['jungle', 0.8], ['taiga', 0.8], ['desert', 0.8],
  ['swamp', 0.6], ['tundra', 0.6], ['heath', 0.6], ['rocky', 0.5], ['ice', 0.5], ['volcanic', 0.35], ['saltflat', 0.35], ['geothermal', 0.35], ['crystal', 0.3],
];
const GATE_ALIENS: [Biome, number][] = [['fungal', 1], ['frond', 1], ['lantern', 1], ['floaters', 0.7], ['spires', 0.7]];
/** A hostile gate world: a Martian desert or salt flat, a Titan, a dead rock, a volcanic hell, an argon crystal field. */
const HOSTILE_BIOMES: [Biome, number][] = [['rocky', 1.5], ['desert', 1], ['volcanic', 0.8], ['ice', 0.6], ['saltflat', 0.5], ['crystal', 0.5]];

/**
 * A biome its star's light suits, weighted: the biomes' star ranges (WORLDS) are where they are likeliest, less likely
 * the farther the light is from them (plants take their star's light: violet under a red dwarf, palette.ts), but ice
 * only under white and blue-white stars (snow lit orange by a red dwarf read as sand: the owner, 2026-12-04).
 */
function biomeUnder(light: number, list: [Biome, number][], roll: number): Biome {
  const off = (b: Biome) => Math.max(0, WORLDS[b].star[0] - light, light - WORLDS[b].star[1]);
  const weighted = list
    .filter(([b]) => b !== 'ice' || off(b) <= 150)
    .map(([b, w]): [Biome, number] => [b, w * Math.exp(-((off(b) / 1300) ** 2))])
    .filter(([, w]) => w > 1e-3);
  if (weighted.length) return pickWeighted(weighted, roll);
  return [...list].sort(([a], [b]) => off(a) - off(b))[0]![0];
}

/**
 * The gate's world of a seed, wholly from it: its stars, then the world round them, its biome and its landscape.
 * (The canon worlds, Abydos's sands among them, come from seeds chosen to fit their lore: loreSeeds.ts.)
 */
export function seededPlanet(seed: number): Environment {
  const stars = seededStars(seed);
  const random = seededRandom(seed, 125);
  const light = stars.light.temperature;
  // A moon its giant kneads as hard as Io is a volcanic hell, lava all over it (docs/TERRAIN_RULES.md 2.2), never a living world.
  const io = giantTides(gasGiant(seed), seed) >= IO_TIDES;
  const hostile = random() < stars.hostile || io;
  const alien = random() < ALIEN_ODDS;
  const roll = random();
  const surface: Biome = io ? 'volcanic' : hostile ? biomeUnder(light, HOSTILE_BIOMES, roll) : biomeUnder(light, alien ? GATE_ALIENS : GATE_BIOMES, roll);
  // Now and then the gate stands under the sea of an ocean world, or in a cavern under its world's surface: rolled on
  // a stream of their own, so every other planet keeps the world it had. A cave's world is its surface's.
  const realm = seededRandom(seed, 160)();
  const biome: Biome = !hostile && realm < UNDERSEA_ODDS ? 'undersea' : realm >= UNDERSEA_ODDS && realm < UNDERSEA_ODDS + CAVERN_ODDS ? 'cavern' : surface;
  const world = seededWorld(seed, biome === 'cavern' ? surface : biome, { star: light, hostile });
  const env: Environment = {
    biome,
    detail: 0.6,
    mount: seededRandom(seed, 4)() < BURIED[biome] ? 'buried' : 'ramp',
    ...world,
    ...(biome === 'cavern' ? { variant: caveLight(seed, surface, hostile) } : {}),
  };
  // Close to its star long enough, its spin stopped: the gate somewhere on its one face, or its edge, or its night.
  const placed = tidalLock(env, seed).locked ? { ...env, day: { ...env.day, locked: lockedPlace(seed, biome, env.day.latitude) } } : env;
  // A cave where the ground is frozen and there is water to freeze is an ice cave (the owner's request, 2026-12-05):
  // by the world's warmth, the gate's latitude, its place towards a locked world's sun.
  if (biome === 'cavern' && iceBound(placed, surface, seed)) return withGeology({ ...placed, biome: 'icecave', variant: iceCaveLight(seed, surface, hostile) }, seed);
  return withGeology(placed, seed);
}

/** No stone pillars where no wind or water carved them (docs/TERRAIN_RULES.md 2.11): an airless world's rocks are barren. */
function withGeology(env: Environment, seed: number): Environment {
  const airless = env.atmosphere.pressure < 0.003;
  return env.biome === 'rocky' && airless && variantOf(env, seed) === 'pillars' ? { ...env, variant: 'barren' } : env;
}

/** Whether a cave under this world, where its gate stands, is frozen through: cold enough there, and water to freeze. */
function iceBound(env: Environment, surface: Biome, seed: number): boolean {
  const water = surface === 'ice' || surface === 'tundra' || surface === 'taiga' || env.atmosphere.gases.h2o > 0.0005;
  return water && gateTemperature(env, yearOf(env, seed).tilt) < -3;
}

/**
 * What lights an ice cave (its variant): mostly the daylight coming blue through its ice, a moulin's shaft of
 * daylight, a fumarole's heat where the ground is hot (as in the ice caves on volcanoes), or hardly anything.
 */
function iceCaveLight(seed: number, surface: Biome, hostile: boolean): Variant {
  const hot = surface === 'volcanic' || surface === 'geothermal' || hostile;
  const weights: [Variant, number][] = [['blue', 2.5], ['moulin', 1], ['fumarole', hot ? 1.5 : 0.3], ['gloom', 0.6]];
  let left = seededRandom(seed, 161)() * weights.reduce((sum, [, w]) => sum + w, 0);
  for (const [variant, w] of weights) if ((left -= w) < 0) return variant;
  return 'gloom';
}

/**
 * How often a world's gate stands under the sea, or underground (of every seed: a share of the worlds). Very rare, the
 * owner's rule (2026-12-05): about one world in 500 each.
 */
export const UNDERSEA_ODDS = 0.002;
export const CAVERN_ODDS = 0.002;

/**
 * What lights a cavern (its variant), by its world above: luminous fungi only where life can be, magma most where the
 * ground is hot, glowing crystals, a shaft of daylight, or hardly anything.
 */
function caveLight(seed: number, surface: Biome, hostile: boolean): Variant {
  const living = !hostile && LIVING.includes(surface);
  const hot = surface === 'volcanic' || surface === 'geothermal';
  const weights: [Variant, number][] = [['crystals', 1], ['fungi', living ? 1.4 : 0], ['magma', hot ? 2 : 0.4], ['shaft', 1], ['dark', 0.6]];
  let left = seededRandom(seed, 161)() * weights.reduce((sum, [, w]) => sum + w, 0);
  for (const [variant, w] of weights) if ((left -= w) < 0) return variant;
  return 'dark';
}

/** The biomes whose plants live by the sun's light: never deep in a locked world's night. */
const SUNLIT: readonly Biome[] = ['forest', 'jungle', 'plains', 'beach', 'swamp', 'savanna', 'taiga', 'tundra', 'mediterranean', 'heath', 'geothermal', 'frond', 'floaters', 'spires'];

/**
 * Where on a locked world the gate stands (its longitude from the point under the sun, degrees), by seed: mostly in
 * the twilight band (a sun forever low, or just set), sometimes on the day side (high forever), now and then deep in
 * the night (endless; never where plants need the sun: they keep to the twilight's edge).
 */
export function lockedPlace(seed: number, biome: Biome, latitude: number): number {
  const random = seededRandom(seed, 140);
  const roll = random();
  const pick = (lo: number, hi: number) => lo + random() * (hi - lo);
  const plants = SUNLIT.includes(biome);
  const altitude = plants ? (roll < 0.7 ? pick(-6, 18) : pick(18, 70)) : roll < 0.6 ? pick(-10, 15) : roll < 0.8 ? pick(15, 70) : pick(-75, -10);
  // The sun's height at the gate is asin(cos(latitude) cos(longitude)) (declination 0: no seasons on a locked world).
  const c = Math.sin(altitude * RAD) / Math.max(1e-6, Math.cos(latitude * RAD));
  const longitude = (Math.acos(Math.max(-1, Math.min(1, c))) / RAD) * (random() < 0.5 ? -1 : 1);
  return round(longitude, 0.1);
}

/**
 * A planet's environment: a world set by hand in the full editor (`world: 'chosen'`) as it is; any other wholly
 * from its seed (`seededPlanet`: its stars, its world, its biome and landscape).
 */
export function resolveEnvironment(environment: Environment, seed: number): Environment {
  // A seasonal biome's look is its season's (calendar.ts): never kept as a pick.
  const own = seasonalLook(environment.biome) && environment.variant !== undefined ? (({ variant: _variant, ...rest }) => rest)(environment) : environment;
  if (own.world === 'chosen' || own.world === 'earth') return own;
  return seededPlanet(seed);
}

/** Whether a biome's looks are all its seasons (forest, taiga, tundra, savanna): the year chooses them. */
const seasonalLook = (biome: Biome) => VARIANTS[biome].every((v) => VARIANT_SEASONS[v as Variant] !== undefined);

/** The same environment with its world rolled by the seed again (`world` and a chosen `giant` dropped). */
export function seededEnvironment(environment: Environment, seed: number): Environment {
  const { world: _world, giant: _giant, year: _year, body: _body, stars: _stars, ...rest } = environment;
  return resolveEnvironment(rest, seed);
}

/**
 * The environment of a planet that has none stored: wholly from its seed (`seededPlanet`; its old colours no longer
 * choose its biome: the owner's decision, 2026-12-05).
 */
export function deriveEnvironment(seed: number, _colors?: { front: string; mid: string; sky: string }): Environment {
  return seededPlanet(seed);
}

/** The rocks each biome usually stands on, the first the likeliest. */
const BIOME_ROCKS: Record<Biome, Rock[]> = {
  desert: ['sandstone', 'sandstone', 'granite', 'limestone'],
  forest: ['granite', 'slate', 'limestone', 'sandstone'],
  jungle: ['limestone', 'granite', 'basalt'],
  plains: ['limestone', 'granite', 'sandstone'],
  ice: ['granite', 'slate', 'basalt'],
  beach: ['limestone', 'granite', 'basalt', 'sandstone'],
  volcanic: ['basalt'],
  rocky: ['granite', 'sandstone', 'slate', 'limestone', 'basalt'],
  crystal: ['quartz'],
  swamp: ['limestone', 'slate'],
  savanna: ['granite', 'sandstone', 'granite'],
  taiga: ['granite', 'granite', 'slate'],
  tundra: ['granite', 'slate', 'basalt'],
  mediterranean: ['limestone', 'limestone', 'sandstone', 'slate'],
  fungal: ['limestone', 'basalt', 'slate'],
  frond: ['sandstone', 'limestone', 'basalt'],
  lantern: ['slate', 'basalt', 'limestone'],
  heath: ['granite', 'granite', 'sandstone', 'slate'],
  saltflat: ['limestone', 'sandstone', 'basalt'],
  undersea: ['basalt', 'limestone', 'sandstone'],
  // Caves are mostly dissolved out of limestone; lava tubes in basalt; a few in granite.
  cavern: ['limestone', 'limestone', 'basalt', 'granite'],
  // An ice cave's floor and walls are ice; the rock under it, the glacier's bed.
  icecave: ['granite', 'basalt', 'slate'],
  geothermal: ['basalt', 'basalt', 'granite'],
  floaters: ['limestone', 'sandstone', 'basalt'],
  spires: ['limestone', 'sandstone', 'quartz'],
};

/** The planet's variant of its biome: the chosen one if it is one of its biome's, otherwise picked by the seed (its classic look a little more often). */
export function variantOf(environment: Pick<Environment, 'biome' | 'variant'>, seed: number): Variant {
  const list: readonly Variant[] = VARIANTS[environment.biome];
  if (environment.variant && list.includes(environment.variant as Variant)) return environment.variant as Variant;
  const roll = seededRandom(seed, 8)();
  return roll < 0.55 ? list[0]! : list[1 + Math.floor(((roll - 0.55) / 0.45) * (list.length - 1))]!;
}

/** The season the planet is shown in, if its variant is a season. */
export function seasonOf(environment: Pick<Environment, 'biome' | 'variant'>, seed: number): Season | null {
  return VARIANT_SEASONS[variantOf(environment, seed)] ?? null;
}

/**
 * The planet's bedrock: the chosen one, or by the seed among its biome's usual rocks those its crust can make
 * (docs/TERRAIN_RULES.md 2.10, the owner's request of 2026-12-09: no granite or slate without plates, no water no granite;
 * no limestone where no sea ever stood; no sandstone without wind or water; basalt else).
 */
export function rockOf(environment: Environment, seed: number): Rock {
  if (environment.rock) return environment.rock;
  const regime = planetBody(environment, seed).regime;
  const wet = hasWater(environment);
  const possible = BIOME_ROCKS[environment.biome].filter((r) => rockPossible(r, regime, wet, environment.atmosphere.pressure, environment.biome));
  const rocks: Rock[] = possible.length ? possible : ['basalt'];
  return rocks[Math.floor(seededRandom(seed, 5)() * rocks.length)]!;
}

/** The stored choices if there are any, otherwise the derived ones; the world itself from the seed. */
export function planetEnvironment(planet: { seed: number; colors: { front: string; mid: string; sky: string }; environment?: Environment | null }): Environment {
  return planet.environment ? resolveEnvironment(planet.environment, planet.seed) : deriveEnvironment(planet.seed, planet.colors);
}

/** The environment a new planet starts with: the derived one. */
export function newPlanetEnvironment(seed: number, colors: { front: string; mid: string; sky: string }): Environment {
  return deriveEnvironment(seed, colors);
}

// ------------------------------------------------------------------------------------------ the clock

export type Body = {
  /** Degrees above the horizon (negative: below). */
  altitude: number;
  /**
   * Where it is across the sky as the gate's view sees it (the view faces the equator: south in the north,
   * north in the south): the share of its direction that points to the right, -1 left to 1 right. With the
   * height on the screen from the sine of the altitude, this projects the sky onto the plane the view faces
   * (orthographic), so a body's daily circle is drawn as the ellipse it really looks like. East is on the left
   * in the north and on the right in the south: the sun goes left to right in the north, right to left in
   * the south.
   */
  across: number;
  /** The share of its direction ahead of the view (negative: behind it), so the sky's projection knows. */
  ahead: number;
};

export type MoonView = Body & {
  /** Lit fraction of the disc, 0 new to 1 full. */
  illumination: number;
  /** Waxing (lit on the right, as seen from the north) or waning. */
  waxing: boolean;
  /** Apparent size, times the Sun's. */
  size: number;
  /** Surface tint, 0 grey to 1 ochre. */
  tint: number;
};

export type SkyClock = {
  /** 0 midnight, 0.5 noon. */
  phase: number;
  /** Local time, 0 to 24. */
  hour: number;
  sun: Body;
  moons: MoonView[];
  /** Rotation of the star field, degrees (clockwise in the north, as the view sees it; the other way in the south). */
  starRotation: number;
};

const RAD = Math.PI / 180;

/** To the right of the gate's view is west in the north (facing south), east in the south (facing north). */
export const westIsRight = (latitude: number) => (latitude >= 0 ? 1 : -1);

/** Where a body is in the gate's sky, from its hour angle (radians, growing westwards), declination and the gate's latitude (degrees). */
export function bodyAt(hourAngle: number, declination: number, latitude: number): Body {
  const phi = latitude * RAD;
  const delta = declination * RAD;
  const sinAlt = Math.sin(phi) * Math.sin(delta) + Math.cos(phi) * Math.cos(delta) * Math.cos(hourAngle);
  // Its direction's westward part (the hour angle grows westwards), turned to the view's right; its part
  // towards the equator, which the view faces.
  const west = Math.cos(delta) * Math.sin(hourAngle);
  const north = Math.cos(phi) * Math.sin(delta) - Math.sin(phi) * Math.cos(delta) * Math.cos(hourAngle);
  return { altitude: Math.asin(Math.max(-1, Math.min(1, sinAlt))) / RAD, across: west * westIsRight(latitude), ahead: latitude >= 0 ? -north : north };
}

/** The seeded details of a planet's sky that the editor doesn't expose: its moons. (The sun's declination is the year's: calendar.ts.) */
export function skyTraits(seed: number, moons: number) {
  const random = seededRandom(seed, 3);
  // Drawn as before (the sun's old fixed declination), so the moons stay as they were.
  random();
  const list = Array.from({ length: moons }, () => ({
    /** Synodic period, in planet days. */
    period: 2 + random() * 10,
    offset: random(),
    declination: random() * 50 - 25,
    size: 0.5 + random() * 1.6,
    tint: random(),
  }));
  return { moons: list };
}

/** Where a planet is in its day at `now` (server time, ms). Everyone on the planet gets the same answer. */
/**
 * The day's `offset` that makes it `hour` (0-24) on the planet at `now`: the full editor's local time. The day goes
 * on turning from there, at its own length.
 */
export function offsetForHour(minutes: number, hour: number, now: number): number {
  const x = hour / 24 - now / (minutes * 60_000);
  return Math.round((x - Math.floor(x)) * 1e6) / 1e6;
}

export function skyClock(environment: Environment, seed: number, now: number): SkyClock {
  if (environment.world === 'earth') return earthClock(environment.day, now);
  const dayMs = environment.day.minutes * 60_000;
  const days = now / dayMs + environment.day.offset;
  const locked = environment.day.locked;
  // A locked world's hour stands still where the gate is (its longitude from the point under the sun); its moons
  // still go round (their periods in its old days' length).
  const phase = locked !== undefined ? 0.5 + locked / 360 : days - Math.floor(days);
  const traits = skyTraits(seed, environment.moons);
  const latitude = environment.day.latitude;
  const sunHour = (phase - 0.5) * 2 * Math.PI;
  const moons = traits.moons.map((moon) => {
    const orbit = days / moon.period + moon.offset;
    const elongation = (orbit - Math.floor(orbit)) * 2 * Math.PI;
    return {
      ...bodyAt(sunHour - elongation, moon.declination, latitude),
      illumination: (1 - Math.cos(elongation)) / 2,
      waxing: elongation < Math.PI,
      size: moon.size,
      tint: moon.tint,
    };
  });
  // The sun's declination through the year (calendar.ts): how high it climbs at the gate today. A locked world's
  // stars turn once a year (its day is its year), its sun on its equator for good.
  if (locked !== undefined) return { phase, hour: phase * 24, sun: bodyAt(sunHour, 0, latitude), moons, starRotation: yearPhase(environment, seed, now) * 360 * westIsRight(latitude) };
  return { phase, hour: phase * 24, sun: bodyAt(sunHour, sunDeclination(environment, seed, now), latitude), moons, starRotation: phase * 360 * westIsRight(latitude) };
}

/**
 * Earth's sky over its gate: the Sun and the Moon on their real paths (ephemeris.ts). Its hour is a clock's, as on every
 * planet; the Sun runs up to a quarter of an hour ahead of it or behind through the year, as it really does.
 */
function earthClock({ minutes, offset, latitude }: Environment['day'], now: number): SkyClock {
  const date = solarTime(now);
  const sun = overEarth('sun', date);
  const moon = overEarth('moon', date);
  const days = now / (minutes * 60_000) + offset;
  const phase = days - Math.floor(days);
  return {
    phase,
    hour: phase * 24,
    sun: bodyAt(sun.hour, sun.declination, latitude),
    // (Its apparent size, the Sun's = 1; a pale grey.)
    moons: [{ ...bodyAt(moon.hour, moon.declination, latitude), illumination: moon.lit, waxing: moon.east > 0, size: 1737.4 / (moon.distance * 149_597_870.7) / 0.00465, tint: 0.05 }],
    starRotation: (((gateTime(date) % 360) + 360) % 360) * westIsRight(latitude),
  };
}

// ------------------------------------------------------------------------------------------ climate

/**
 * A rough surface temperature (°C): equilibrium temperature from the starlight and the cloud albedo,
 * warmed by a grey greenhouse whose infrared optical depth grows with pressure, CO₂, CH₄ and water.
 * Earth ≈ 10 °C, Mars ≈ −60 °C, Venus ≈ 450 °C, Titan ≈ −180 °C at their own insolation.
 */
export function surfaceTemperature(environment: Environment): number {
  const { atmosphere, star } = environment;
  const x = normalizedGases(atmosphere);
  const p = atmosphere.pressure;
  const albedo = 0.08 + 0.7 * Math.pow(atmosphere.clouds * Math.min(1, p * 2), 1.2) + 0.1 * atmosphere.haze;
  const equilibrium = 278 * Math.pow(star.insolation, 0.25) * Math.pow(1 - Math.min(0.9, albedo), 0.25);
  const tau = p * (1.5 * Math.sqrt(x.co2) + 2 * Math.sqrt(x.ch4) + 60 * x.h2o + 0.25 * x.n2 * p) - 0.5 * atmosphere.haze * Math.min(1, p);
  return equilibrium * Math.pow(1 + 0.75 * Math.max(0, tau), 0.25) - 273.15;
}

/** Earth's axial tilt, degrees: the warmth's spread from the equator to the poles is measured against it. */
const EARTH_TILT = 23.44;
/** The second Legendre polynomial. */
const p2 = (x: number) => (3 * x * x - 1) / 2;

/**
 * The mean warmth where the gate stands (°C): the world's own (`surfaceTemperature`), warmer at the equator and colder
 * towards the poles (the thicker the air, the more evenly it spreads the heat) as much as its axis's `tilt` makes it
 * (docs/TERRAIN_RULES.md 4.1: the year's sunlight by latitude goes as P2(cos tilt); at some 54° every latitude gets the
 * same, beyond the poles get more); on a tidally locked world, by how high its sun stands there for good: hottest under
 * it, coldest deep in its night.
 */
export function gateTemperature(env: Environment, tilt = env.year?.tilt ?? EARTH_TILT): number {
  const mean = surfaceTemperature(env);
  const contrast = 60 / (1 + 0.35 * Math.max(0, env.atmosphere.pressure));
  const RAD = Math.PI / 180;
  if (env.day.locked !== undefined) {
    const sun = Math.max(0, Math.cos(env.day.latitude * RAD) * Math.cos(env.day.locked * RAD));
    return mean + 1.6 * contrast * (sun - 0.25);
  }
  const s = Math.sin(env.day.latitude * RAD);
  const spread = p2(Math.cos(tilt * RAD)) / p2(Math.cos(EARTH_TILT * RAD));
  return mean + contrast * spread * (1 / 3 - s * s);
}

export type RealismNote =
  | 'too_cold_for_water'
  | 'too_hot_for_water'
  | 'too_thin_for_water'
  | 'life_without_oxygen'
  | 'too_warm_for_ice'
  | 'wet_desert'
  | 'too_warm_for_tundra'
  | 'too_cold_for_trees'
  | 'lava_needs_heat'
  | 'clouds_without_air';

/** Where the chosen biome and the atmosphere disagree (the editor shows these as hints, nothing is refused). */
export function realismNotes(environment: Environment): RealismNote[] {
  const notes: RealismNote[] = [];
  const t = surfaceTemperature(environment);
  const { biome, atmosphere } = environment;
  const x = normalizedGases(atmosphere);
  const wet = ['forest', 'jungle', 'plains', 'beach', 'swamp', 'savanna', 'taiga', 'mediterranean', 'fungal', 'frond', 'lantern', 'heath', 'geothermal', 'floaters', 'spires'].includes(biome);
  if (wet && t < -5) notes.push('too_cold_for_water');
  if (wet && t > 70) notes.push('too_hot_for_water');
  if (wet && atmosphere.pressure < 0.03) notes.push('too_thin_for_water');
  if (['forest', 'jungle', 'plains', 'swamp', 'savanna', 'taiga', 'tundra', 'mediterranean', 'frond', 'lantern', 'heath', 'floaters', 'spires'].includes(biome) && x.o2 < 0.01 && atmosphere.pressure > 0) notes.push('life_without_oxygen');
  if (biome === 'ice' && t > 5) notes.push('too_warm_for_ice');
  if (biome === 'tundra' && t > 12) notes.push('too_warm_for_tundra');
  if (['forest', 'jungle', 'savanna', 'mediterranean', 'fungal', 'frond'].includes(biome) && t < -2) notes.push('too_cold_for_trees');
  if ((biome === 'desert' || biome === 'saltflat') && x.h2o > 0.02 && atmosphere.clouds > 0.6) notes.push('wet_desert');
  if (biome === 'volcanic' && t < -100) notes.push('lava_needs_heat');
  if (atmosphere.clouds > 0.1 && atmosphere.pressure < 0.003) notes.push('clouds_without_air');
  return notes;
}

export const REALISM_MESSAGES: Record<RealismNote, string> = {
  too_cold_for_water: 'Too cold for liquid water: plants, seas and swamps would freeze.',
  too_hot_for_water: 'Hot enough to boil seas away under this pressure.',
  too_thin_for_water: 'Air this thin can\'t hold liquid water: it would boil off.',
  life_without_oxygen: 'Plant life like this fills the air with oxygen over time.',
  too_warm_for_ice: 'Warm enough for the ice to melt.',
  wet_desert: 'A desert under humid, cloudy skies would not stay a desert.',
  too_warm_for_tundra: 'Warm enough for the permafrost to thaw and trees to move in.',
  too_cold_for_trees: 'Too cold for these trees: the treeline would leave taiga or tundra.',
  lava_needs_heat: 'Surface lava would freeze over at this temperature.',
  clouds_without_air: 'Clouds need an atmosphere to float in.',
};
