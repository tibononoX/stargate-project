// A planet's hills and ground colours, from its biome (and its star, for what grows): sand for deserts,
// snow for ice, basalt for volcanic worlds, sand and sea for beaches, golden grass for savannas, moss for
// taiga, lichen for tundra, dry earth and maquis for Mediterranean scrub, the bedrock for rocky worlds, plants for forests, jungles, grassland and
// swamps, coloured by the light they grow under. The seed varies them a little, so two deserts differ.
// The colours are the two-stop gradients the landscape layers have always used.
import type { Rgb } from './color.js';
import { rockOf, seededRandom, surfaceTemperature, variantOf, type Biome, type Environment, type Rock, type Variant } from './environment.js';

const hex = (value: string): Rgb => {
  const n = parseInt(value.slice(1), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};
const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const shade = (a: Rgb, k: number): Rgb => ({ r: Math.min(255, a.r * k), g: Math.min(255, a.g * k), b: Math.min(255, a.b * k) });
const css = (c: Rgb) => `rgb(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)})`;

/**
 * The photons plants can use (400 to 700 nm) in a star's light, per unit of its energy, against the Sun's: a red
 * dwarf gives most of its light as infrared, so the same warmth brings far less of it (a black body, Planck's law).
 */
function usableShare(temperature: number): number {
  const photons = (t: number) => {
    // ∫ λ·B(λ, T) dλ over 400-700 nm, against σT⁴ (the units cancel in the ratio to the Sun's).
    let sum = 0;
    for (let i = 0; i < 24; i++) {
      const lambda = (400 + (i + 0.5) * 12.5) * 1e-9;
      sum += (lambda / lambda ** 5) / Math.expm1(0.014388 / (lambda * t));
    }
    return sum / t ** 4;
  };
  return photons(Math.max(1500, temperature)) / photons(5778);
}

/**
 * The light plants can use on a planet, against Earth's: its star's light reaching it (`insolation`, Earth's = 1)
 * times the share of it they can use. A red dwarf's planet as warm as Earth gets about a third of it.
 */
export function usableLight(temperature: number, insolation = 1): number {
  return insolation * usableShare(temperature);
}

/**
 * The colour plants take on a planet (the owner's rule, 2026-12-05: by the light on it). Their pigments follow the
 * star's light, as photosynthesis would: violet under the red dwarfs (M), red and wine under the orange ones (K),
 * olive then green towards the Sun (G), yellow-olive and brown under hotter, bluer stars (F, A). Then the amount of
 * light: where it is scarce they absorb all they can and go dark, near black; where it is plentiful they shield
 * themselves (as reddened leaves in strong sun) and go paler, warmer.
 */
export function plantColor(temperature: number, insolation = 1): Rgb {
  const stops: [number, string][] = [
    [2600, '#2c1030'],
    [3200, '#4a1a46'],
    [3800, '#5c1e3a'],
    [4500, '#682a28'],
    [5200, '#46482a'],
    [5800, '#2f5128'],
    [6600, '#4f5426'],
    [8000, '#6e4a24'],
  ];
  let pigment = hex(stops[stops.length - 1]![1]);
  if (temperature <= stops[0]![0]) pigment = hex(stops[0]![1]);
  else
    for (let i = 1; i < stops.length; i++) {
      const [t1, c1] = stops[i]!;
      const [t0, c0] = stops[i - 1]!;
      if (temperature <= t1) {
        pigment = mix(hex(c0), hex(c1), (temperature - t0) / (t1 - t0));
        break;
      }
    }
  const light = usableLight(temperature, insolation);
  // Earth's light leaves Earth's plants as they are; less, darker (towards black); more, paler and warmer.
  if (light < 1) return shade(pigment, 0.35 + 0.65 * Math.sqrt(Math.max(0, light)));
  const more = Math.min(1, Math.log2(light) / 2);
  return shade(mix(pigment, hex('#8a4a2a'), 0.3 * more), 1 + 0.15 * more);
}

/**
 * A green drawn for the Sun's light, carried over to plants of another colour (`plants`, `plantColor`): each
 * channel by as much as those plants differ from the Sun's, so a fresh pale green stays fresh and pale in their
 * own pigment (a red dwarf's spring a pale violet), and the Sun's plants keep it as it is.
 */
export function inPigment(green: Rgb, plants: Rgb): Rgb {
  const sun = plantColor(5778, 1);
  return { r: Math.min(255, (green.r * plants.r) / sun.r), g: Math.min(255, (green.g * plants.g) / sun.g), b: Math.min(255, (green.b * plants.b) / sun.b) };
}

/** The colour of each rock, freshly broken (weathered surfaces are mixed towards the soil and the air). */
export const ROCK_COLORS: Record<Rock, string> = {
  granite: '#9b958d',
  basalt: '#45423f',
  sandstone: '#b07a52',
  limestone: '#cdc6b5',
  slate: '#5d6267',
  quartz: '#c9c3d8',
};

/**
 * The colour of an alien world's living things, by seed: the caps of a fungal forest (mauve, rust, cream or
 * slate blue: fungi have no chlorophyll, their colours are their own), the fronds of a frond forest (rose,
 * teal, ochre or violet pigments, as red and brown algae have, not green), the sedge of a lantern marsh.
 */
export function alienPigment(biome: Biome, seed: number): Rgb {
  const random = seededRandom(seed, 31);
  const pick = (list: string[]) => hex(list[Math.floor(random() * list.length)]!);
  switch (biome) {
    case 'fungal':
      return mix(pick(['#8a5a6e', '#a2683e', '#c2ad86', '#5e6a8a', '#7a4a3a']), hex('#6a5a5a'), random() * 0.25);
    case 'frond':
      return mix(pick(['#9a3e52', '#2e7470', '#a8602e', '#6a4a8a', '#8a3a2e']), hex('#5a5a4a'), random() * 0.2);
    case 'floaters':
      // The gas bladders' skins: pale, translucent pastels.
      return mix(pick(['#c8a0d8', '#9ad0c8', '#e0b890', '#a8b8e8', '#d89aa8']), hex('#d8d0c8'), random() * 0.3);
    case 'spires':
      // The spires' mineral shells, banded by what their builders lay down.
      return mix(pick(['#c86a4a', '#d8b878', '#8a9ac8', '#b87aa8', '#e0d0b0']), hex('#a89888'), random() * 0.25);
    default:
      return mix(pick(['#24403e', '#2a3a48', '#34442e']), hex('#2a3434'), random() * 0.3);
  }
}

type Pair = { ground: [Rgb, Rgb]; hills: [Rgb, Rgb] };

/** Each biome's ground and hills, bottom and top of the gradient, before the seed's variation. */
function basePalette(biome: Biome, plants: Rgb, random: () => number, rock: Rock, alien: Rgb): Pair {
  const soil = hex('#6b5a44');
  const straw = hex('#c9b36a');
  switch (biome) {
    case 'desert': {
      // Mostly golden sand; one desert in four is red, iron-rich sand.
      const sand = random() < 0.25 ? hex('#c27a4e') : mix(hex('#d9b77a'), hex('#e6c995'), random());
      return { ground: [shade(sand, 0.86), shade(sand, 1.06)], hills: [shade(sand, 1.08), shade(sand, 0.96)] };
    }
    case 'forest': {
      const floor = mix(plants, soil, 0.35);
      return { ground: [shade(floor, 0.95), shade(floor, 1.45)], hills: [shade(plants, 0.9), shade(plants, 1.2)] };
    }
    case 'jungle':
      return { ground: [shade(plants, 1.05), shade(plants, 1.6)], hills: [shade(plants, 0.85), shade(plants, 1.15)] };
    case 'plains': {
      const grass = mix(plants, straw, 0.4 + random() * 0.2);
      return { ground: [shade(grass, 1.05), shade(grass, 1.35)], hills: [shade(mix(plants, straw, 0.25), 1.15), shade(mix(plants, straw, 0.25), 1.4)] };
    }
    case 'ice':
      // Snow, a little blue; bluer ice and shadow on the far slopes.
      return { ground: [hex('#d4e2ef'), hex('#eef5fb')], hills: [hex('#b8cfe4'), hex('#dce8f4')] };
    case 'beach': {
      // The near ground is the sand, the middle layer the sea: turquoise over pale coral sand, deeper blue
      // over golden sand, dark over black volcanic sand on one seed in six.
      const kind = random();
      const sand = kind < 0.17 ? hex('#4a4440') : kind < 0.5 ? hex('#ece1c4') : mix(hex('#d8be86'), hex('#e3cc98'), random());
      const sea = kind < 0.17 ? hex('#1c4a66') : kind < 0.5 ? mix(hex('#1c8a9a'), hex('#2a9aa8'), random()) : mix(hex('#1d5a80'), hex('#1f6d88'), random());
      return { ground: [shade(sand, 0.88), shade(sand, 1.05)], hills: [shade(sea, 0.8), shade(sea, 1.2)] };
    }
    case 'volcanic':
      return { ground: [hex('#2a2523'), hex('#3d3531')], hills: [hex('#4a403a'), hex('#5a4d45')] };
    case 'rocky': {
      // Bare rock: the bedrock's colour, weathered a little towards brown.
      const stone = mix(mix(hex('#8a8178'), hex('#8c7a66'), random()), hex(ROCK_COLORS[rock]), 0.55);
      return { ground: [shade(stone, 0.8), shade(stone, 1.1)], hills: [shade(stone, 0.95), shade(stone, 1.15)] };
    }
    case 'undersea': {
      // The sea floor: pale shell sand or grey silt, dark sand round volcanic seamounts; its far reefs and rises the
      // bedrock under a fur of growth (the water colours them all: the scene's).
      const kind = random();
      const sand = kind < 0.2 ? hex('#5a5650') : kind < 0.6 ? mix(hex('#d8ccae'), hex('#e6dcc0'), random()) : mix(hex('#a89e88'), hex('#bcb29a'), random());
      const reef = mix(hex(ROCK_COLORS[rock]), mix(plants, hex('#8a7a5a'), 0.5), 0.35);
      return { ground: [shade(sand, 0.86), shade(sand, 1.04)], hills: [shade(reef, 0.82), shade(reef, 1.05)] };
    }
    case 'cavern': {
      // The cave's rock: its bedrock, damp and darker; flowstone pale on its walls.
      const stone = mix(hex(ROCK_COLORS[rock]), hex('#6a6258'), 0.3 + random() * 0.2);
      return { ground: [shade(stone, 0.7), shade(stone, 0.95)], hills: [shade(mix(stone, hex('#c8bca4'), 0.25), 0.85), shade(mix(stone, hex('#d8ccb4'), 0.3), 1.05)] };
    }
    case 'icecave': {
      // Glacier ice: blue where it is old and dense, paler where it holds air; grit in its floor.
      const ice = mix(hex('#7fb4d0'), hex('#a8d0e2'), random() * 0.5);
      return { ground: [shade(mix(ice, hex(ROCK_COLORS[rock]), 0.35), 0.8), shade(mix(ice, hex('#e8f2f6'), 0.3), 1)], hills: [shade(ice, 0.8), shade(mix(ice, hex('#e0eef4'), 0.35), 1.05)] };
    }
    case 'crystal': {
      const glass = mix(hex('#8a74b8'), hex('#5f8fa8'), random() * 0.5);
      return { ground: [shade(glass, 0.85), shade(glass, 1.2)], hills: [shade(glass, 1.0), shade(glass, 1.25)] };
    }
    case 'swamp': {
      const mire = mix(plants, hex('#4c4a32'), 0.5);
      return { ground: [shade(mire, 0.8), shade(mire, 1.15)], hills: [shade(plants, 0.85), shade(plants, 1.1)] };
    }
    case 'savanna': {
      // Tall grass gone golden in the dry season over red laterite soil; hills of olive scrub and grass.
      const grass = mix(hex('#c9a95c'), hex('#b88a4a'), random() * 0.6);
      const scrub = mix(plants, hex('#a89058'), 0.55);
      return { ground: [shade(grass, 0.86), shade(grass, 1.08)], hills: [shade(scrub, 0.95), shade(scrub, 1.2)] };
    }
    case 'taiga': {
      // Moss, needles and lichen on the floor; hills black-green with spruce.
      const floor = mix(plants, hex('#5a5236'), 0.45 + random() * 0.15);
      return { ground: [shade(floor, 0.85), shade(floor, 1.2)], hills: [shade(plants, 0.62), shade(plants, 0.85)] };
    }
    case 'tundra': {
      // Lichen, sedge and dwarf shrubs in olive, russet and grey; snow lies on the far hills.
      const heath = mix(mix(plants, hex('#8a7a52'), 0.6), hex('#9a6a48'), random() * 0.35);
      return { ground: [shade(heath, 0.9), shade(heath, 1.2)], hills: [mix(heath, hex('#c9ccc8'), 0.35), mix(heath, hex('#e8ecef'), 0.55)] };
    }
    case 'mediterranean': {
      // Sun-dried ochre earth between the shrubs; hills of dusty sage-green maquis.
      const earth = mix(hex('#c2a675'), hex('#b8875a'), random() * 0.5);
      const maquis = mix(plants, hex('#8a8f6a'), 0.5);
      return { ground: [shade(earth, 0.88), shade(earth, 1.08)], hills: [shade(maquis, 0.9), shade(maquis, 1.15)] };
    }
    case 'fungal': {
      // Dark humus felted with pale mycelium under the caps; hills of caps, crowding each other.
      const humus = mix(hex('#3d3034'), hex('#4a3a2c'), random());
      const caps = mix(alien, humus, 0.25);
      return { ground: [shade(humus, 0.9), shade(mix(humus, hex('#a8988a'), 0.18), 1.15)], hills: [shade(caps, 0.78), shade(caps, 1.02)] };
    }
    case 'frond': {
      // Pale silt between the stalks, tinged by fallen fronds; hills feathered with them.
      const silt = mix(mix(hex('#b9aa8c'), hex('#a09684'), random()), alien, 0.18);
      return { ground: [shade(silt, 0.82), shade(silt, 1.02)], hills: [shade(alien, 0.82), shade(alien, 1.08)] };
    }
    case 'lantern': {
      // Black peat and dark moss, blue-green sedge on the far banks.
      const peat = mix(hex('#26332f'), hex('#2e2c26'), random() * 0.5);
      return { ground: [shade(peat, 0.85), shade(peat, 1.3)], hills: [shade(alien, 0.85), shade(alien, 1.15)] };
    }
    case 'heath': {
      // Heather, purple in flower or brown, over peat; the hills the same, duller.
      const heather = mix(mix(hex('#7a4a6a'), hex('#6a5a3a'), random() * 0.6), plants, 0.2);
      return { ground: [shade(mix(heather, hex('#4a3a2a'), 0.3), 0.9), shade(heather, 1.15)], hills: [shade(heather, 0.85), shade(heather, 1.05)] };
    }
    case 'saltflat': {
      // White salt crust, a little pink or grey; the far shores sand.
      const salt = mix(hex('#ece8e0'), random() < 0.3 ? hex('#ecd8d4') : hex('#dcdcd8'), random());
      return { ground: [shade(salt, 0.9), salt], hills: [shade(hex('#c8a878'), 0.95), hex('#d4b88a')] };
    }
    case 'geothermal': {
      // Pale sinter and grey clay round the springs; the hills of tough grass and moss.
      const sinter = mix(hex('#cfc4a8'), hex('#b8b0a0'), random());
      const moss = mix(plants, hex('#8a8a5a'), 0.35);
      return { ground: [shade(sinter, 0.82), shade(sinter, 1.04)], hills: [shade(moss, 0.9), shade(moss, 1.15)] };
    }
    case 'floaters': {
      // A soft mossy floor, the far hills covered in the floaters' anchors and moss.
      const moss = mix(mix(plants, hex('#6a7a5a'), 0.4), alien, 0.12);
      return { ground: [shade(moss, 0.9), shade(moss, 1.25)], hills: [shade(mix(moss, alien, 0.25), 0.9), shade(mix(moss, alien, 0.25), 1.12)] };
    }
    case 'spires': {
      // Pale mineral sand round the spires' feet; the far land crowded with them.
      const sand = mix(hex('#d8c4a0'), alien, 0.15);
      return { ground: [shade(sand, 0.86), shade(sand, 1.05)], hills: [shade(alien, 0.85), shade(alien, 1.05)] };
    }
  }
}

/** The hills (`mid`) and ground (`front`) colours of a planet, from its biome, star and seed. */
export function biomeColors(environment: Environment, seed: number): { front: string; mid: string } {
  const { ground, hills, k } = pairs(environment, seed);
  return {
    front: `linear-gradient(0deg, ${css(shade(ground[0], k))} 0%, ${css(shade(ground[1], k))} 40%)`,
    mid: `linear-gradient(0deg, ${css(shade(hills[0], k))} 0%, ${css(shade(hills[1], k))} 50%)`,
  };
}

function pairs(environment: Environment, seed: number): Pair & { k: number } {
  const random = seededRandom(seed, 30);
  const plants = plantColor(environment.star.temperature, environment.star.insolation);
  const pair = basePalette(environment.biome, plants, random, rockOf(environment, seed), alienPigment(environment.biome, seed));
  // A little variation from the seed: brightness ±6 %, so neighbouring planets of a biome differ.
  return { ...varied(pair, variantOf(environment, seed), plants, seededRandom(seed, 36), surfaceTemperature(environment) < 14), k: 0.94 + random() * 0.12 };
}

/** What a biome's variant changes in its ground and hills (its classic look unchanged). `snows`: its winters freeze on the plain. */
function varied(pair: Pair, variant: Variant, plants: Rgb, random: () => number, snows: boolean): Pair {
  const both = (c: Rgb, low = 0.88, high = 1.08): [Rgb, Rgb] => [shade(c, low), shade(c, high)];
  const avg = (p: [Rgb, Rgb]) => mix(p[0], p[1], 0.5);
  switch (variant) {
    case 'autumn': {
      // Leaves turned gold, orange and red; their litter on the ground.
      const leaves = mix(hex('#c8782e'), random() < 0.5 ? hex('#a83a22') : hex('#d8a83a'), random() * 0.6);
      return { ground: both(mix(leaves, hex('#6a4a2e'), 0.55)), hills: both(leaves, 0.85, 1.05) };
    }
    case 'spring': {
      // Fresh leaves, bright and pale; the floor green.
      const leaves = mix(plants, inPigment(hex('#8ac850'), plants), 0.45);
      return { ground: both(mix(avg(pair.ground), leaves, 0.45), 0.9, 1.1), hills: both(leaves, 0.88, 1.1) };
    }
    case 'winter':
      // Bare grey-brown woods among dark conifers, snow on the ground (dead leaves and grass where it never freezes).
      return { ground: snows ? [hex('#d8e0e8'), hex('#eef2f6')] : both(mix(avg(pair.ground), hex('#7a6a50'), 0.55)), hills: both(mix(hex('#6a5e54'), shade(plants, 0.6), 0.3), 0.9, 1.1) };
    case 'thaw':
      // The snow going: wet earth and the first green, spruce dark.
      return { ground: both(mix(avg(pair.ground), hex('#7a6e58'), 0.4)), hills: pair.hills };
    case 'snowbound':
      return { ground: [hex('#d8e0e8'), hex('#eef2f6')], hills: both(mix(avg(pair.hills), hex('#dfe6ee'), 0.35), 0.9, 1.1) };
    case 'fall':
      // Tundra in autumn: dwarf birch and bilberry gone red and orange.
      return { ground: both(mix(hex('#a8502e'), hex('#c8783a'), random()), 0.86, 1.05), hills: both(mix(hex('#a8603a'), avg(pair.hills), 0.3), 0.9, 1.08) };
    case 'polar':
      return { ground: [hex('#d8e2ec'), hex('#eef3f8')], hills: [hex('#c4d2e0'), hex('#e2eaf2')] };
    case 'lakes':
      // Spring thaw: wet olive-brown ground, the snow's last patches.
      return { ground: both(mix(avg(pair.ground), hex('#6a6040'), 0.4)), hills: both(mix(avg(pair.hills), hex('#8a8a6a'), 0.3)) };
    case 'larch':
      // Larches gone golden among the spruce.
      return { ground: pair.ground, hills: both(mix(hex('#c8a040'), avg(pair.hills), 0.3), 0.85, 1.05) };
    case 'green':
      // The rains: the grass green again.
      return { ground: both(mix(avg(pair.ground), mix(plants, inPigment(hex('#6a8a3a'), plants), 0.4), 0.65), 0.9, 1.12), hills: both(mix(plants, inPigment(hex('#5a7a3a'), plants), 0.3), 0.9, 1.15) };
    case 'canyon': {
      // Red rock country: rust sand, banded red and cream rock.
      const red = mix(hex('#b8643a'), hex('#c87a4a'), random());
      return { ground: both(red, 0.86, 1.04), hills: both(mix(red, hex('#d8a878'), 0.25), 0.9, 1.05) };
    }
    case 'glass':
      // Black volcanic glass, a violet sheen.
      return { ground: both(mix(hex('#2a2630'), hex('#3a3448'), random()), 0.85, 1.2), hills: both(mix(avg(pair.hills), hex('#3a3448'), 0.6), 0.9, 1.15) };
    case 'cliffs':
      // A cold coast: grey shingle, a grey-green sea.
      return { ground: both(mix(hex('#8a8680'), hex('#9a9488'), random()), 0.88, 1.06), hills: both(mix(hex('#2a4a5a'), hex('#365a66'), random()), 0.8, 1.2) };
    case 'lava':
      // Black basalt, still warm.
      return { ground: both(hex('#221e1e'), 0.9, 1.25), hills: both(hex('#2e2826'), 0.9, 1.15) };
    case 'pack':
      // Sea ice, bluer than land snow.
      return { ground: [hex('#d8e4ee'), hex('#eef4f8')], hills: [hex('#c4d4e4'), hex('#e0eaf2')] };
    case 'mangrove':
      return { ground: both(mix(avg(pair.ground), hex('#4a4a32'), 0.3)), hills: both(mix(plants, hex('#2e4a2a'), 0.3), 0.85, 1.1) };
    case 'bog':
      return { ground: both(mix(avg(pair.ground), hex('#5a5a32'), 0.5)), hills: both(mix(avg(pair.hills), hex('#6a6a3a'), 0.5)) };
    default:
      return pair;
  }
}

/** What the land behind the gate is covered with, mostly (web/src/lib/terrain.ts). */
export type Cover = 'forest' | 'grass' | 'soil' | 'rock' | 'snow';

/**
 * The colours of the land behind the gate (the ranges, web/src/lib/terrain.ts), unlit: bare rock (the bedrock,
 * weathered), the soil or sand between plants, open plants (grass, heath, scrub, the alien worlds' sedge), tree
 * canopy seen from afar (darker than grass: its own shadows), snow; what covers its hills mostly; a beach's sea.
 * In the same family as the near ground and the old hills (`biomeColors`), the seed varying them a little.
 */
export type LandCover = Record<Cover, Rgb> & { cover: Cover; sea: Rgb | null };

export function landCover(environment: Environment, seed: number): LandCover {
  const { ground: g, hills: h, k } = pairs(environment, seed);
  const ground = shade(mix(g[0], g[1], 0.6), k);
  const hills = shade(mix(h[0], h[1], 0.5), k);
  const random = seededRandom(seed, 35);
  const plants = plantColor(environment.star.temperature, environment.star.insolation);
  const bedrock = rockOf(environment, seed);
  const straw = hex('#c9b36a');
  // Weathered rock: the fresh colour dulled towards a grey-brown, more or less.
  const stone = mix(hex(ROCK_COLORS[bedrock]), hex('#7a7266'), 0.18 + random() * 0.17);
  const snow = mix(hex('#eef3f8'), hex('#f4f1ea'), random() * 0.5);
  const base = { rock: stone, soil: mix(ground, hex('#6b5a44'), 0.25), grass: shade(mix(plants, straw, 0.3), 1.25), forest: shade(plants, 0.8), snow, sea: null };
  switch (environment.biome) {
    case 'desert':
      // Sand; the rock stained by it and darkened by desert varnish (canyon country's red, banded).
      if (variantOf(environment, seed) === 'canyon') return { ...base, soil: ground, rock: shade(mix(ground, hex('#c87a4a'), 0.4), 0.95), grass: mix(plants, ground, 0.6), cover: 'soil' };
      return { ...base, soil: ground, rock: shade(mix(stone, ground, 0.35), 0.9), grass: mix(mix(plants, straw, 0.6), ground, 0.35), cover: 'soil' };
    case 'forest':
      return { ...base, forest: shade(hills, 0.82), grass: shade(mix(hills, straw, 0.25), 1.2), soil: mix(hills, hex('#6b5a44'), 0.6), cover: 'forest' };
    case 'jungle':
      return { ...base, forest: shade(hills, 0.9), grass: shade(hills, 1.25), soil: mix(hills, hex('#5a4630'), 0.6), cover: 'forest' };
    case 'plains':
      return { ...base, grass: hills, forest: shade(mix(plants, hills, 0.3), 0.8), soil: mix(hills, hex('#6b5a44'), 0.55), cover: 'grass' };
    case 'ice':
      // Snow over blue ice; the rock that pokes through dark.
      return { ...base, snow: shade(hills, 1.06), soil: mix(hills, hex('#9fb6cc'), 0.35), rock: shade(stone, 0.72), cover: 'snow' };
    case 'beach':
      // The far coasts green with plants or bare rock, the sea between.
      return { ...base, soil: ground, grass: shade(plants, 1.15), forest: shade(plants, 0.85), sea: hills, cover: 'forest' };
    case 'volcanic':
      // Basalt and cinders; what little grows dulled by ash.
      return { ...base, rock: shade(hills, 0.82), soil: shade(mix(hills, ground, 0.5), 1.08), grass: mix(plants, hills, 0.6), cover: 'rock' };
    case 'rocky':
      return { ...base, rock: hills, soil: shade(mix(hills, ground, 0.5), 1.08), cover: 'rock' };
    case 'undersea':
      // Rises of rock and reef on the sand, furred with growth where life is.
      return { ...base, rock: hills, soil: ground, grass: shade(mix(plants, hills, 0.55), 0.95), forest: shade(mix(plants, hills, 0.4), 0.75), cover: 'rock' };
    case 'cavern':
      // Flowstone and bare rock.
      return { ...base, rock: hills, soil: shade(ground, 1.05), grass: shade(mix(plants, ground, 0.6), 0.8), cover: 'rock' };
    case 'icecave':
      // Ice, its floor gritty.
      return { ...base, rock: hills, soil: ground, snow: shade(hills, 1.15), cover: 'rock' };
    case 'crystal':
      return { ...base, rock: hills, soil: shade(ground, 0.95), cover: 'rock' };
    case 'swamp':
      return { ...base, forest: shade(mix(plants, hex('#2c3326'), 0.3), 0.8), grass: hills, soil: ground, cover: 'forest' };
    case 'savanna':
      // Golden grass, olive scrub, red laterite.
      return { ...base, grass: ground, forest: shade(hills, 0.82), soil: mix(hex('#9a5a38'), ground, 0.4), cover: 'grass' };
    case 'taiga':
      return { ...base, forest: hills, grass: ground, soil: mix(ground, hex('#5a5236'), 0.4), cover: 'forest' };
    case 'tundra':
      return { ...base, grass: ground, forest: shade(plants, 0.7), soil: mix(ground, hex('#6a5a44'), 0.4), cover: 'grass' };
    case 'mediterranean':
      // Maquis on ochre earth, darker where pines and oaks stand.
      return { ...base, grass: hills, forest: shade(mix(plants, hills, 0.5), 0.75), soil: ground, cover: 'grass' };
    case 'fungal':
      return { ...base, forest: hills, grass: mix(hills, hex('#8a9a6a'), 0.3), soil: ground, cover: 'forest' };
    case 'frond':
      return { ...base, forest: hills, grass: shade(hills, 1.15), soil: ground, cover: 'forest' };
    case 'lantern':
      return { ...base, grass: hills, forest: shade(hills, 0.7), soil: ground, cover: 'grass' };
    case 'heath':
      return { ...base, grass: hills, forest: shade(mix(plants, hills, 0.4), 0.7), soil: mix(ground, hex('#3a2e24'), 0.4), cover: 'grass' };
    case 'saltflat':
      // White salt; the far shores and hills sand and rock.
      return { ...base, soil: ground, rock: shade(mix(stone, hills, 0.3), 0.92), grass: mix(mix(plants, straw, 0.6), hills, 0.35), cover: 'soil' };
    case 'geothermal':
      return { ...base, grass: hills, forest: shade(plants, 0.78), soil: ground, cover: 'grass' };
    case 'floaters':
      return { ...base, grass: hills, forest: shade(hills, 0.82), soil: ground, cover: 'grass' };
    case 'spires':
      return { ...base, rock: hills, soil: ground, grass: mix(plants, ground, 0.5), cover: 'soil' };
  }
}
