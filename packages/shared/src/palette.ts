// A planet's hills and ground colours, from its biome (and its star, for what grows): sand for deserts,
// snow for ice, basalt for volcanic worlds, sand and sea for beaches, golden grass for savannas, moss for
// taiga, lichen for tundra, dry earth and maquis for Mediterranean scrub, the bedrock for rocky worlds, plants for forests, jungles, grassland and
// swamps, coloured by the light they grow under. The seed varies them a little, so two deserts differ.
// The colours are the two-stop gradients the landscape layers have always used.
import type { Rgb } from './color.js';
import { rockOf, seededRandom, type Biome, type Environment, type Rock } from './environment.js';

const hex = (value: string): Rgb => {
  const n = parseInt(value.slice(1), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};
const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const shade = (a: Rgb, k: number): Rgb => ({ r: Math.min(255, a.r * k), g: Math.min(255, a.g * k), b: Math.min(255, a.b * k) });
const css = (c: Rgb) => `rgb(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)})`;

/**
 * The colour plants would take under a star: green under the Sun, darker and purple-black under red
 * dwarfs (they would absorb every photon they can), orange-brown under hotter, bluer stars.
 */
export function plantColor(temperature: number): Rgb {
  const stops: [number, string][] = [
    [3000, '#241c2a'],
    [4200, '#3a3424'],
    [5000, '#34482a'],
    [5800, '#2f5128'],
    [6600, '#4f5426'],
    [8000, '#6e4a24'],
  ];
  if (temperature <= stops[0]![0]) return hex(stops[0]![1]);
  for (let i = 1; i < stops.length; i++) {
    const [t1, c1] = stops[i]!;
    const [t0, c0] = stops[i - 1]!;
    if (temperature <= t1) return mix(hex(c0), hex(c1), (temperature - t0) / (t1 - t0));
  }
  return hex(stops[stops.length - 1]![1]);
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
      return { ground: [hex('#dfe8f0'), hex('#f3f7fa')], hills: [hex('#cddbe8'), hex('#e6eef5')] };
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
  }
}

/** The hills (`mid`) and ground (`front`) colours of a planet, from its biome, star and seed. */
export function biomeColors(environment: Environment, seed: number): { front: string; mid: string } {
  const random = seededRandom(seed, 30);
  const plants = plantColor(environment.star.temperature);
  const { ground, hills } = basePalette(environment.biome, plants, random, rockOf(environment, seed), alienPigment(environment.biome, seed));
  // A little variation from the seed: brightness ±6 %, so neighbouring planets of a biome differ.
  const k = 0.94 + random() * 0.12;
  return {
    front: `linear-gradient(0deg, ${css(shade(ground[0], k))} 0%, ${css(shade(ground[1], k))} 40%)`,
    mid: `linear-gradient(0deg, ${css(shade(hills[0], k))} 0%, ${css(shade(hills[1], k))} 50%)`,
  };
}
