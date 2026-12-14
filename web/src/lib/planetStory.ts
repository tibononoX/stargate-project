// A planet in plain words (the owner's request, 2026-12-05): the planet info panel opens with it, before the figures
// (lib/planetDetails.ts; a canon world's description from the series comes first). What someone stepping through the
// gate would find, and what is unusual about the world: its land, its air and whether people can breathe it, its
// sun and sky, its days and seasons, its size, its field and aurorae, its life. From the same environment and star
// system the scene is drawn from, so it never says what the scene doesn't show. Pure, so it is tested.
import {
  GIANT_LABELS,
  RING_LABELS,
  SEASON_LABELS,
  SURVIVAL_MESSAGES,
  climate,
  gateTemperature,
  isSeasonal,
  planetEnvironment,
  rainRate,
  seasonNow,
  skyClock,
  starName,
  starSystem,
  stormPower,
  gateCover,
  gateSurvival,
  starDangers,
  tidalHeat,
  usableLight,
  variantOf,
  windSpeed,
  yearLength,
  yearOf,
  type Biome,
  type Environment,
  type Shield,
  type Star,
  type StarDanger,
  type StarSystem,
  type Variant,
  type WeatherKind,
} from '@stargate/shared';
import { SEA_DEPTH } from './ambience/world.ts';
import type { Planet } from './api.ts';
import { auroraOval } from './aurora.ts';
import { caveCloseness, realmOf } from './realms.ts';

/** A real duration in minutes: "45 min", "2 h", "1 h 30 min", "24 h". */
export function duration(minutes: number): string {
  const m = Math.round(minutes);
  const h = Math.floor(m / 60);
  const rest = m % 60;
  if (h === 0) return `${rest} min`;
  return rest ? `${h} h ${rest} min` : `${h} h`;
}

/**
 * How strong a world's storms are (shared weather.ts `stormPower`): in a word, its strongest winds at the gate (km/h)
 * and its heaviest downpours (mm of rain an hour; null: it has none, only dust or snow in a gale). Null where no season
 * of its year has a storm, a blizzard or a dust storm, and without air.
 */
export function stormsOf(env: Environment, seed: number): { power: number; word: string; wind: number; rain: number | null } | null {
  if (env.atmosphere.pressure < 0.003) return null;
  // (What its air and its warmth let happen, all through its year.)
  const year = yearOf(env, seed).hours * 3_600_000;
  const climates = Array.from({ length: 8 }, (_, i) => climate(env, seed, (i * year) / 8));
  const has = (kind: WeatherKind) => climates.some((c) => (c[kind] ?? 0) > 0);
  const pours = has('storm');
  if (!pours && !has('blizzard') && !has('dust')) return null;
  const power = stormPower(env, seed);
  const word = power < 0.7 ? 'Gentle' : power < 1.5 ? 'Ordinary' : power < 2.5 ? 'Strong' : power < 4 ? 'Violent' : 'Among the most violent';
  const ten = (v: number) => Math.round(v / 10) * 10;
  return { power, word, wind: ten(3.6 * windSpeed(1, power)), rain: pours ? ten(rainRate({ rain: 1, snow: 0, lightning: 1, power })) : null };
}

/** What the gate stands in, on a world's surface. */
const LAND: Record<Exclude<Biome, 'undersea' | 'cavern' | 'icecave'>, string> = {
  desert: 'a dry desert of sand and bare rock',
  forest: 'woodland',
  jungle: 'hot, dripping jungle',
  plains: 'open grassland',
  ice: 'a frozen land of ice and snow',
  beach: 'a coast, where the land meets the sea',
  volcanic: 'volcanic land of ash and black rock',
  rocky: 'bare rock, where nothing grows',
  crystal: 'a land where crystals grow out of the ground',
  swamp: 'a swamp of still water and trees',
  savanna: 'savanna: tall grass and scattered trees',
  taiga: 'a cold forest of conifers',
  tundra: 'tundra: cold, treeless land of moss and low shrubs',
  mediterranean: 'warm, dry scrubland',
  fungal: 'a forest of living columns standing where trees would',
  frond: 'a forest of giant fronds, plants Earth never had',
  lantern: 'a marsh of glowing lantern plants',
  heath: 'open moorland of heather and bog',
  saltflat: 'a flat, dazzling white plain of salt',
  geothermal: 'a basin of hot springs and steaming vents',
  floaters: 'a grove of living things that float, held up by bladders of gas',
  spires: 'a reef of tall banded spires, built by living things',
};

/** What a look of a biome adds, where it adds something. */
const LOOK: Partial<Record<Variant, string>> = {
  erg: 'Great dunes roll to the horizon.',
  canyon: 'Deep canyons cut through it.',
  cloud: 'It clings to misty mountainsides, often inside the clouds.',
  flowers: 'Wildflowers carpet it.',
  glacier: 'Glaciers fill its valleys.',
  pack: 'Its sea is frozen over.',
  cliffs: 'Cliffs drop to the sea.',
  lava: 'Rivers and lakes of molten lava glow across it.',
  pillars: 'Tall pillars of stone rise from it.',
  glass: 'Its ground is a plain of glass.',
  mangrove: 'Mangroves stand in the water on their stilt roots.',
  pines: 'Stone pines shade it.',
  columns: 'The fungi stand as tall, branchless columns.',
  lichen: 'Little grows but lichens crusting the ground.',
  fans: 'Giant fans spread over it.',
  grove: 'The lantern plants grow as tall as trees.',
  bog: 'Much of it is soggy bog.',
  mirror: 'A thin sheet of water lies over the salt, mirroring the sky.',
  geysers: 'Geysers burst from the ground.',
  tethered: 'They are anchored to the ground by long stalks.',
  drifting: 'They drift freely on the wind.',
  towers: 'Some stand as tall as great towers.',
};

/** Where an ocean world's gate stands. */
const SEA: Partial<Record<Variant, string>> = {
  coral: 'An ocean covers this world. Its gate stands on the sea floor, in sunlit shallows among the corals.',
  kelp: 'An ocean covers this world. Its gate stands on the sea floor, in a forest of tall kelp swaying in the current.',
  abyss: 'An ocean covers this world. Its gate stands on the floor of the deep sea, where daylight hardly reaches.',
};

/** What lights a cave. */
const CAVE: Partial<Record<Variant, string>> = {
  crystals: 'lit by glowing crystals',
  fungi: 'lit by glowing fungi',
  magma: 'lit red by seams of molten rock',
  shaft: 'lit by a shaft of daylight falling through a hole in its roof, which moves with the sun',
  dark: 'in near-total darkness',
  blue: 'glowing blue with the daylight filtering through the ice',
  moulin: 'lit by a shaft of daylight down a moulin, a well that meltwater bored through the ice',
  fumarole: 'warmed and lit by a fumarole, a vent of volcanic heat',
  gloom: 'in near-total darkness',
};

/** How big its giant looks, by how near it is. */
const GIANT_SIZE = { far: 'looking as big as a large moon', close: 'filling a good part of it', 'very close': 'filling much of it' } as const;

/** Biomes whose plants take their colour from the star's light (shared palette.ts plantColor). */
const GREEN: readonly Biome[] = ['forest', 'jungle', 'plains', 'swamp', 'savanna', 'taiga', 'tundra', 'mediterranean'];

const lower = (s: string) => s.charAt(0).toLowerCase() + s.slice(1);
const list = (items: string[]) => (items.length < 2 ? items.join('') : `${items.slice(0, -1).join(', ')} and ${items[items.length - 1]}`);

/** Warmth in words. */
export function warmthWord(celsius: number): string {
  if (celsius < -60) return 'deadly cold';
  if (celsius < -30) return 'bitterly cold';
  if (celsius < -5) return 'freezing';
  if (celsius < 8) return 'cold';
  if (celsius < 16) return 'cool';
  if (celsius < 24) return 'mild';
  if (celsius < 32) return 'warm';
  if (celsius <= 50) return 'hot';
  return 'deadly hot';
}

/** One star, in a sentence's words. */
export function starWords(star: Star): string {
  const name = starName(star);
  switch (star.kind) {
    case 'main':
      switch (star.spectral) {
        case 'O':
        case 'B':
          return `${name}, far bigger and hotter than ours, its light a fierce blue-white`;
        case 'A':
          return `${name}, hotter and brighter than ours, its light bluish-white`;
        case 'F':
          return `${name}, a little hotter than ours, its light a crisp white`;
        case 'G':
          return 'a yellow star much like ours';
        case 'K':
          return `${name}, a little smaller and cooler than ours, its light golden-orange`;
        default:
          return 'a red dwarf, a small, cool star whose light is dim and reddish';
      }
    case 'brown dwarf':
      return 'a brown dwarf, a "failed star" too small to truly shine, glowing a dim deep red';
    case 'white dwarf':
      return 'a white dwarf, the small, hot core a star like ours leaves when it dies';
    case 'giant':
      return `${name}, an old star swollen to many times its size, near the end of its life`;
    case 'supergiant':
      return `${name}, one of the largest stars there are, bound one day to explode`;
    case 'wolf-rayet':
      return 'a Wolf-Rayet star, huge and scorching, blowing its own outer layers away in a fierce wind';
    case 'neutron star':
      return 'a neutron star, the collapsed core of a star that exploded: no bigger than a city, heavier than the Sun';
    case 'pulsar':
      return `${name}: the collapsed core of an exploded star, spinning fast and sweeping beams of radiation across space`;
    case 'magnetar':
      return 'a magnetar, the collapsed core of an exploded star, with the strongest magnetic field there is';
    case 'black hole':
      return star.disc ? 'a black hole: the planet lives by the light of the glowing disc of gas swirling into it' : 'a black hole, which gives no light of its own';
  }
}

/** The deadliest kind of star (the owner and a friend, 2026-12-07), said wherever there is one, the sun or not. */
const MAGNETAR = 'A magnetar is the deadliest kind of star there is: its magnetic field tears apart any ship that comes near, even an Asgard one.';

/** A diver's gear holds to about 90 m down, 10 bar. */
const DIVERS = 10;

const DEADLY: Record<StarDanger, string> = { magnetar: 'magnetar', pulsar: 'pulsar', neutron_star: 'neutron star', black_hole: 'black hole', wolf_rayet: 'Wolf-Rayet star' };

/** Why a deadly star harms no one at the gate (shared limits.ts starDangers). */
export function shieldWords(danger: StarDanger, shield: Shield): string {
  const star = DEADLY[danger];
  if (shield === 'rock') return `What lies overhead shields the gate from the deadly radiation of its ${star}.`;
  if (shield === 'planet') return `The planet itself shields the gate from its ${star}, whose radiation beats down on the other side.`;
  return shield === 'air' ? `Its air stops the deadly radiation of its ${star}.` : `Its magnetic field and its air shield it from the deadly radiation of its ${star}.`;
}

/** The planet's sun or suns, and any star far off in its sky. */
function sunSentence(system: StarSystem): string {
  const stars = starsSentence(system);
  return system.stars.some((s) => s.kind === 'magnetar') ? `${stars} ${MAGNETAR}` : stars;
}

function starsSentence(system: StarSystem): string {
  const [a, b, c] = system.stars;
  if ((system.layout === 'close pair' || system.layout === 'triple') && a && b) {
    const pair = `It circles two stars at once, ${starName(a)} and ${starName(b)}: two suns cross its sky together.`;
    return c ? `${pair} A third star, ${starName(c)}, shines far off, brighter than any other in its sky.` : pair;
  }
  const own = `Its sun is ${starWords(a!)}.`;
  return system.layout === 'wide pair' && b ? `${own} A second star, ${starName(b)}, shines far off, brighter than any other in its sky.` : own;
}

/** The colour of a world's plants, when it is not green (shared palette.ts plantColor: by the light they get). */
export function plantWords(env: Environment): string | null {
  const t = env.star.temperature;
  const light = usableLight(t, env.star.insolation);
  if (t < 3400) return 'Its plants are dark violet, nearly black, to drink in all they can of the dim red light.';
  if (t < 4000) return "Its plants are purple, suited to its sun's reddish light.";
  if (t < 4900) return "Its plants are red and wine-coloured, suited to its sun's orange light.";
  if (t < 5300) return 'Its plants are olive and brown, not quite green.';
  if (t > 7000) return "Its plants are yellow-brown, shielding themselves from its sun's harsh bluish light.";
  if (light < 0.4) return 'Its plants are very dark, to catch what little light reaches them.';
  if (light > 2.5) return 'Its plants are pale, shielding themselves from the strong light.';
  return null;
}

/** Where a tidally locked world's gate stands, by the height of its still sun. */
export function lockedWords(altitude: number): string {
  const where =
    altitude >= 15
      ? 'on its day side, under a sun that never moves'
      : altitude >= 0
        ? 'near the edge of its day side, its sun forever low on the horizon'
        : altitude >= -18
          ? 'just past the edge of its night side, in an endless dusk'
          : 'on its night side, in a darkness that never ends';
  return `It is tidally locked: one face always turned to its sun, the other in endless night. The gate stands ${where}.`;
}

/** Below this tilt (degrees) a world has no seasons (shared calendar.ts). */
const NO_SEASONS = 3;

/** Whether the aurora's curtains rise over the gate's horizon at an activity (PlanetScene's test). */
function auroraSeen(activity: number, latitude: number, body: StarSystem['planet']): boolean {
  const oval = auroraOval(activity, latitude, false, body);
  return oval !== null && oval.near < Math.sqrt(2 * oval.planet * oval.top);
}

/**
 * The planet described in plain words: paragraphs on the place where the gate stands, the sky and the days, the world
 * and its life (`now`, server time: the season). Earth, whose gate is at Stargate Command, gets a line of its own.
 */
export function describePlanet(planet: Planet, now: number): string[] {
  if (planet.alarm) return ['Our own world. Its gate stands deep under Cheyenne Mountain, at Stargate Command.'];
  const env = planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: planet.environment ?? null });
  const seed = planet.seed;
  const system = starSystem(env, seed);
  const body = system.planet;
  const realm = realmOf(env);
  const variant = variantOf(env, seed);
  const air = env.atmosphere;
  const airless = air.pressure < 0.003;

  // The place: what the gate stands in, its warmth, its air.
  const place: string[] = [];
  if (env.biome === 'undersea') place.push(SEA[variant] ?? SEA.coral!);
  else if (realm === 'cavern') {
    const room = env.biome === 'icecave' ? 'a cave of ice' : caveCloseness(env, seed) > 0 ? 'a tight chamber of rock, its walls close around it' : 'a wide cavern';
    place.push(`Its gate stands underground, in ${room}, ${CAVE[variant] ?? CAVE.dark!}.`);
  } else {
    place.push(`Its gate stands in ${LAND[env.biome as keyof typeof LAND]}.`);
    if (!isSeasonal(env.biome) && LOOK[variant]) place.push(LOOK[variant]!);
  }
  const warmth = Math.round(gateTemperature(env, system.orbit.tilt));
  if (env.biome !== 'undersea') place.push(`It is ${warmthWord(warmth)} there: about ${warmth} °C on average.`);
  const problems = gateSurvival(env, system);
  const above = problems.filter((p) => p !== 'underwater' && p !== 'gravity').map((p) => SURVIVAL_MESSAGES[p]);
  if (env.biome === 'undersea') {
    // (What weighs on them: the air's bar and the water's, a bar each 10 m at Earth's gravity.)
    const bars = Math.round(air.pressure + ((SEA_DEPTH[variant as keyof typeof SEA_DEPTH] ?? SEA_DEPTH.coral) / 10) * body.gravity);
    place.push(bars > DIVERS ? `Travellers arrive deep under water: only an armoured diving suit can bear its weight, ${bars} times that of Earth's air.` : 'Travellers arrive under water: they need diving gear.');
    if (above.length) place.push(`Even above the waves, people would need a suit: ${list(above)}.`);
  } else if (above.length === 0) place.push('Its air is good to breathe: people can step through the gate without a suit.');
  else place.push(`People need a suit here: ${list(above)}.`);
  if (problems.includes('gravity')) place.push(body.gravity < 1 ? 'Its gravity is too weak for a body to stay healthy for long.' : 'No suit helps against its gravity, which a body cannot bear for long.');
  for (const { danger, shield } of starDangers(system, gateCover(env, body))) if (shield) place.push(shieldWords(danger, shield));
  if (airless) place.push('With no air, its sky is black even by day, and no sound carries.');
  else {
    if (air.pressure >= 3 && !problems.includes('crushing_air')) place.push('Its air is thick and heavy to move through.');
    if (air.haze > 0.5) place.push('A thick haze dims and tints its sky.');
    if (air.clouds > 0.8) place.push('Clouds cover its sky nearly all the time.');
    if (air.dust > 0.4) place.push('Dust hangs in its air.');
    const storms = realm ? null : stormsOf(env, seed);
    if (storms && storms.power >= 2.5) place.push(`Its storms are ${storms.power >= 4 ? 'among the most violent anywhere' : 'violent'}: winds of up to ${storms.wind} km/h${storms.rain ? ' and blinding downpours' : ''}.`);
  }

  // The sky and the days.
  const sky: string[] = [sunSentence(system)];
  const giant = system.giant;
  if (giant) {
    const kind = lower(GIANT_LABELS[giant.kind]);
    const moves = giant.motion.kind === 'locked' ? 'hangs still in its sky, never setting' : 'rises and sets in its sky';
    sky.push(`It is itself a moon of a ${kind}${giant.rings ? `, girdled by ${RING_LABELS[giant.rings.material]}` : ''}: the giant ${moves}, ${GIANT_SIZE[giant.orbit]}.`);
  }
  if (env.moons >= 2) sky.push(`${env.moons === 2 ? 'Two' : 'Three'} moons cross its sky.`);
  if (env.day.locked !== undefined) sky.push(lockedWords(skyClock(env, seed, now).sun.altitude));
  else sky.push(`A full day and night there pass in ${duration(env.day.minutes)} of our time.`);
  const year = yearOf(env, seed);
  const tilt = Math.round(year.tilt);
  // (Its unrounded tilt, as shared calendar.ts tests it: 2.6° is no seasons there, though it reads "3°".)
  const seasons = year.tilt < NO_SEASONS ? 'its axis barely tilts, so it has no real seasons' : tilt > 40 ? `its axis tilts ${tilt}°, so its seasons are extreme` : `its axis tilts ${tilt}°, giving it seasons`;
  const season = isSeasonal(env.biome) ? seasonNow(env, seed, now) : null;
  sky.push(
    `${giant ? "Its year, its giant's journey round the sun," : 'Its year'} lasts ${yearLength(year.hours)} of our time; ${seasons}${season ? `. At the gate it is ${lower(SEASON_LABELS[season])} now` : ''}.`,
  );
  if (env.day.locked === undefined && tilt >= 5 && Math.abs(env.day.latitude) > 90 - tilt) {
    sky.push('The gate lies inside its polar circle: around midsummer the sun never sets, and around midwinter it never rises.');
  }
  // Aurorae as the scene shows them (PlanetScene): a giant's moon in its giant's magnetism, anywhere; else where the
  // planet's own oval rises over the gate's horizon, on a quiet night or in a storm.
  if (air.pressure > 0.05 && !realm) {
    if (giant) sky.push("Bathed in its giant's magnetism, it can see aurorae at any latitude.");
    else if (auroraSeen(0.25, env.day.latitude, body)) sky.push('The gate lies near its auroral zone: on dark nights, aurorae often ripple across the sky.');
    else if (auroraSeen(0.95, env.day.latitude, body)) sky.push(`When its ${system.stars.length > 1 ? 'stars storm' : 'star storms'}, aurorae can light the gate's night sky.`);
  }

  // The world itself and its life.
  const world: string[] = [];
  const g = +body.gravity.toFixed(1);
  if (body.gravity < 0.6) world.push(`It is a small world: a person weighs ${Math.round(body.gravity * 100)} % of what they do on Earth, and can leap far.`);
  else if (body.gravity > 1.4) world.push(`It is a big, heavy world: everything weighs ${g === 2 ? 'twice' : `${g} times`} what it does on Earth.`);
  if (body.magnetic < 0.05) world.push(`It has no magnetic field of its own to shield it from its star's wind${giant ? '' : ', and so no aurorae'}.`);
  if (tidalHeat(env, seed) >= 0.4) world.push("Its giant's pull squeezes and kneads it, heating it from within.");
  // A world set back past its star's Roche limit (shared system.ts): its star's tides give it the warmth its light can't.
  const tides = system.orbit.tides;
  if (tides >= 0.5) world.push("Its star gives it little light: it is warmed from within, so close that the star's pull kneads it, as Jupiter's kneads its moon Io.");
  else if (tides >= 0.1) world.push("It circles so close to its star that the star's pull kneads it, adding to the warmth its light gives.");
  if (body.life === 'none') world.push('Nothing lives here.');
  else if (body.life === 'microbial') world.push('Nothing lives here but microbes.');
  else if (GREEN.includes(env.biome)) {
    const plants = plantWords(env);
    if (plants) world.push(plants);
  }

  return [place, sky, world].filter((p) => p.length > 0).map((p) => p.join(' '));
}
