// The stars of a gate's system (docs/PLANET_PLAN.md, phase 2): the seed's first draw, everything else following from
// it. Every kind of star: main-sequence stars of every class (O to M), brown dwarfs (L, T, Y), white dwarfs, giants
// and supergiants, Wolf-Rayet stars; the odd objects: neutron stars (pulsars, magnetars) and black holes (with an
// accretion disc that lights its planets, or quiet, a companion star lighting them instead). Alone, in a close pair
// (the planet round both), in a wide pair (round one, the other a bright star in its sky) or in a triple. Weighted
// towards what a gate's builders would pick (long-lived stars with a world to live on), the odd ones rare. Pure.
import { seededRandom } from './environment.js';

export type StellarKind = 'main' | 'brown dwarf' | 'white dwarf' | 'giant' | 'supergiant' | 'wolf-rayet' | 'neutron star' | 'pulsar' | 'magnetar' | 'black hole';
/** Main-sequence classes; L, T, Y brown dwarfs; D white dwarfs; WR Wolf-Rayet; NS neutron stars; BH black holes. */
export type SpectralClass = 'O' | 'B' | 'A' | 'F' | 'G' | 'K' | 'M' | 'L' | 'T' | 'Y' | 'D' | 'WR' | 'NS' | 'BH';

export type Star = {
  id: string;
  kind: StellarKind;
  spectral: SpectralClass;
  /** Kelvin: its surface (a black hole's disc: its light's colour; a quiet black hole: 0). */
  temperature: number;
  /** The Sun's = 1. */
  mass: number;
  luminosity: number;
  radius: number;
  /** Billions of years. */
  age: number;
  /** How often it storms (its wind, its flares, a pulsar's particles), the Sun's = 1. */
  activity: number;
  /** How heavy-tailed its storms are: higher, the great ones less rare (0.5 to 2). */
  violence: number;
  /** Its activity cycle (the Sun's eleven years: here real hours) and where in it it was at the epoch (0 to 1). */
  cycleHours: number;
  cycleOffset: number;
  /** A black hole's accretion disc (its light); a pulsar's or magnetar's spin period, seconds. */
  disc?: boolean;
  spin?: number;
  /** Which way a black hole's disc is seen from its planets: nearly edge on, or nearly face on (a vortex). */
  view?: HoleView;
};

export type HoleView = 'edge' | 'face';

/** A black hole's view by its id: edge on most often, face on a third of the time (a hash: no draw of its random). */
export function holeViewOf(id: string): HoleView {
  let h = 2166136261;
  for (let i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 16777619);
  return (h >>> 0) % 100 < 35 ? 'face' : 'edge';
}

export type StarLayout = 'single' | 'close pair' | 'wide pair' | 'triple';

export type Stars = {
  layout: StarLayout;
  /** The planet's star first (a close pair: both first), then the rest. */
  stars: Star[];
  /** How many of them, from the first, light the planet's days: one, or both of a close pair. */
  lit: number;
  /** A close pair's separation, or the far companion's distance, AU (0 alone). */
  separation: number;
  /** The planet's light: its colour as the scene draws it (K, 2,000 to 15,000) and the luminosity it comes from (Suns). */
  light: { temperature: number; luminosity: number };
  /** How often the gate's world round these stars is hostile (a dead or deadly world): rarely round a quiet star. */
  hostile: number;
};

const LIGHT_RANGE: [number, number] = [2000, 15000];

const MAIN_CLASSES: [SpectralClass, number, [number, number]][] = [
  ['O', 0.003, [30000, 45000]],
  ['B', 0.012, [10000, 30000]],
  ['A', 0.04, [7500, 10000]],
  ['F', 0.12, [6000, 7500]],
  ['G', 0.27, [5300, 6000]],
  ['K', 0.3, [3900, 5300]],
  ['M', 0.255, [2400, 3900]],
];

/** The class of a main-sequence star of a temperature (K). */
export function mainClass(temperature: number): SpectralClass {
  // From the hottest down: the first whose lower edge it reaches.
  return MAIN_CLASSES.find(([, , [lo]]) => temperature >= lo)?.[0] ?? 'M';
}

/**
 * The main sequence's own law, of a temperature as a share of the Sun's: T ∝ M^0.505; L ∝ M^4 above half a Sun, M^2.3 below (M^3.5 for the heaviest); R from L
 * and T. Right from the hottest down to the orange dwarfs; the red ones are measured (RED_DWARFS).
 */
function mainLaw(t: number) {
  const mass = Math.pow(t, 1 / 0.505);
  // (The heaviest held under half their Eddington limit: an O3 star of 60 Suns near 8·10⁵ Suns' light, not 2·10⁶.)
  const luminosity = mass > 20 ? Math.min(1.4 * Math.pow(mass, 3.5), 0.45 * EDDINGTON * mass) : mass > 0.43 ? Math.pow(mass, 4) : 0.23 * Math.pow(mass, 2.3);
  return { mass, luminosity, radius: Math.sqrt(luminosity) / (t * t) };
}
/**
 * The red dwarfs as measured, M9 to M0 (Pecaut and Mamajek 2013, their table kept up since): temperature (K), mass and radius (the Sun's). The law made the
 * coolest far too big and bright, a 2,400 K one fourteen times (the owner, 2026-12-16: "fix that one").
 */
export const RED_DWARFS: readonly (readonly [kelvin: number, mass: number, radius: number])[] = [
  [2380, 0.079, 0.102],
  [2570, 0.085, 0.114],
  [2680, 0.09, 0.12],
  [2810, 0.102, 0.137],
  [3060, 0.162, 0.196],
  [3210, 0.23, 0.274],
  [3430, 0.37, 0.361],
  [3560, 0.44, 0.446],
  [3660, 0.5, 0.501],
  [3850, 0.57, 0.588],
];
/** Where the law takes over from what is measured (K), each running into the other from the last of them. */
const LAW_FROM = 4700;

/** A main-sequence star of a temperature (K): its mass, luminosity and radius (the Sun's), its class. */
export function mainSequence(temperature: number): { mass: number; luminosity: number; radius: number; spectral: SpectralClass } {
  const t = temperature / 5778;
  const spectral = mainClass(temperature);
  if (temperature >= LAW_FROM) return { ...mainLaw(t), spectral };
  const joins = mainLaw(LAW_FROM / 5778);
  const rows = [...RED_DWARFS, [LAW_FROM, joins.mass, joins.radius] as const];
  const k = Math.max(1, rows.findIndex(([kelvin]) => temperature < kelvin));
  const [[from, m0, r0], [to, m1, r1]] = [rows[k - 1]!, rows[k]!];
  // (Between two of them by how many times; never under the lightest, where no star burns its hydrogen.)
  const way = Math.max(0, (temperature - from) / (to - from));
  const [mass, radius] = [m0 * Math.pow(m1 / m0, way), r0 * Math.pow(r1 / r0, way)];
  return { mass, luminosity: radius * radius * t ** 4, radius, spectral };
}

const logPick = (random: () => number, lo: number, hi: number) => Math.exp(Math.log(lo) + random() * (Math.log(hi) - Math.log(lo)));
const between = (random: () => number, lo: number, hi: number) => lo + random() * (hi - lo);
const fixed = (v: number, digits: number) => Number(v.toPrecision(digits));
/** Stefan-Boltzmann: the luminosity (Suns) of a body of radius (Suns) and temperature (K). */
const glow = (radius: number, temperature: number) => radius * radius * Math.pow(temperature / 5778, 4);
/** The radius (Suns) a body of a luminosity (Suns) has at a temperature (K): Stefan-Boltzmann the other way. */
const radiusFor = (luminosity: number, temperature: number) => Math.sqrt(luminosity) * (5778 / temperature) ** 2;

/** The Eddington limit, Suns' light per Sun of mass: no star outshines it (its light would blow it apart). */
export const EDDINGTON = 3.2e4;
/** The universe's age, billions of years: no star is older. */
export const UNIVERSE_AGE = 13.8;

/**
 * How long a star of a mass (Suns) lives on the main sequence, billions of years: ten for the Sun, as M^-2.5 for the
 * lighter, flattening for the heaviest (a 30-Sun star lives some 7 million years, a 60-Sun one 3).
 */
export const mainLifetime = (mass: number) => (mass <= 10 ? 10 * Math.pow(mass, -2.5) : 0.0316 * Math.pow(mass / 10, -1.3));

/** A white dwarf's radius (Suns) by its mass (Suns): Nauenberg's law for degenerate matter (0.0124 at 0.6, none at 1.44). */
export const whiteDwarfRadius = (mass: number) => {
  const x = Math.min(0.999, mass / 1.44);
  return 0.0112 * Math.sqrt(Math.pow(x, -2 / 3) - Math.pow(x, 2 / 3));
};

/** The star a white dwarf of a mass (Suns) was (the initial-final mass relation, Cummings et al. 2018, turned round). */
const forebear = (mass: number) => (mass < 0.717 ? (mass - 0.489) / 0.08 : mass < 0.857 ? (mass - 0.184) / 0.187 : (mass - 0.471) / 0.107);

/** How long a white dwarf takes to cool to a luminosity (Suns), billions of years (Mestel's law, carbon and oxygen). */
const coolingAge = (luminosity: number, mass: number) => 8.8e-3 * Math.pow(mass, 5 / 7) * Math.pow(luminosity, -5 / 7);

/** A white dwarf's age at a mass and temperature: its forebear's main-sequence life, then its cooling since. */
const whiteDwarfAge = (mass: number, temperature: number) => mainLifetime(forebear(mass)) + coolingAge(glow(whiteDwarfRadius(mass), temperature), mass);

/**
 * The masses (Suns) a white dwarf of a temperature can have within the universe's age: heavy enough that its
 * forebear has died (0.56 Suns at least), light enough to have cooled that far (a heavier one is smaller, so dimmer,
 * so slower to cool): the coolest only about 0.6 to 0.7 Suns. The likeliest few if none quite fits.
 */
function whiteDwarfMasses(temperature: number): [number, number] {
  const fits: number[] = [];
  let best = 0.6;
  for (let m = 0.56; m <= 1.2; m += 0.005) {
    const age = whiteDwarfAge(m, temperature);
    if (age <= UNIVERSE_AGE - 0.3) fits.push(m);
    if (age < whiteDwarfAge(best, temperature)) best = m;
  }
  return fits.length ? [fits[0]!, fits[fits.length - 1]!] : [best, best];
}

/**
 * A brown dwarf's mass (Suns) and age (billions of years) for its temperature: it only cools as it ages (Burrows and
 * Liebert: T ≈ 1550 K (M/0.05)^0.83 t^-0.32), so a cold one is old or light (a 300 K Y dwarf a dozen Jupiters), a
 * warm L dwarf young or near the hydrogen-burning limit. `age` the one drawn; held between 13 Jupiters and 0.075 Suns.
 */
function brownDwarf(temperature: number, age: number): { mass: number; age: number } {
  const mass = 0.05 * Math.pow((temperature / 1550) * Math.pow(age, 0.32), 1 / 0.83);
  if (mass >= 0.0124 && mass <= 0.075) return { mass, age };
  const held = Math.min(0.075, Math.max(0.0124, mass));
  const aged = Math.pow((1550 * Math.pow(held / 0.05, 0.83)) / temperature, 1 / 0.32);
  return { mass: held, age: Math.min(UNIVERSE_AGE - 0.3, Math.max(0.01, aged)) };
}

/** How a star of each kind storms (the Sun's = 1): red dwarfs and brown dwarfs flare, pulsars and magnetars rage. */
const ACTIVITY: Record<StellarKind, number> = {
  main: 1,
  'brown dwarf': 2,
  'white dwarf': 0.05,
  giant: 0.3,
  supergiant: 0.5,
  'wolf-rayet': 4,
  'neutron star': 2,
  pulsar: 8,
  magnetar: 15,
  'black hole': 3,
};
const MAIN_ACTIVITY: Partial<Record<SpectralClass, number>> = { M: 3.5, K: 1.5, G: 1, F: 0.6, A: 0.35, B: 0.3, O: 0.5 };

/**
 * A star's age, activity and cycle, by seed (young stars storm more). Its age: within its main-sequence life (the
 * heaviest a few million years), or what its kind's physics makes it (`ageOf`, from the same draw).
 */
function life(random: () => number, kind: StellarKind, spectral: SpectralClass, lifetime: number, ageOf?: (draw: number) => number) {
  const draw = between(random, 0.5, 10);
  const age = ageOf ? ageOf((draw - 0.5) / 9.5) : Math.min(0.9 * lifetime, draw);
  const byKind = kind === 'main' ? (MAIN_ACTIVITY[spectral] ?? 1) : ACTIVITY[kind];
  return {
    age: fixed(age, 3),
    activity: fixed(byKind * Math.sqrt(Math.min(10, 4.6 / age)) * logPick(random, 0.35, 2.8), 3),
    violence: fixed(between(random, 0.5, 2), 3),
    cycleHours: fixed(logPick(random, 30, 600), 4),
    cycleOffset: fixed(random(), 3),
  };
}

/** A main-sequence star of a temperature (K), its age and activity by `random`. */
export function mainStar(id: string, temperature: number, random: () => number): Star {
  const ms = mainSequence(temperature);
  // How long it lives: ten billion years for the Sun, far less for the heavy ones.
  const lifetime = mainLifetime(ms.mass);
  return { id, kind: 'main', temperature: Math.round(temperature), ...ms, ...life(random, 'main', ms.spectral, lifetime) };
}

function pickMain(random: () => number): number {
  let left = random() * MAIN_CLASSES.reduce((sum, [, w]) => sum + w, 0);
  for (const [, w, [lo, hi]] of MAIN_CLASSES) {
    if ((left -= w) < 0) return Math.round(between(random, lo, hi) / 10) * 10;
  }
  return 5800;
}

/** A star of a kind, its properties as such stars have them, by `random`. */
function starOfKind(id: string, kind: StellarKind, random: () => number): Star {
  if (kind === 'main') return mainStar(id, pickMain(random), random);
  let spectral: SpectralClass;
  let temperature: number;
  let mass: number;
  let radius: number;
  let luminosity: number | null = null;
  let lifetime = 10;
  let ageOf: ((u: number) => number) | undefined;
  const extra: Partial<Star> = {};
  // Each kind as real physics has it (the owner's request, 2026-12-06): its light from its size and temperature
  // (Stefan-Boltzmann), never over its Eddington limit, its age as its kind's life allows. Every draw kept, in its
  // order (where one is no longer needed, it is still drawn), so the stars after it, and the worlds, stay the same.
  switch (kind) {
    case 'brown dwarf': {
      const r = random();
      spectral = r < 0.5 ? 'L' : r < 0.85 ? 'T' : 'Y';
      temperature = spectral === 'L' ? between(random, 1300, 2400) : spectral === 'T' ? between(random, 600, 1300) : between(random, 300, 600);
      // Its mass and age go with its temperature (`brownDwarf`), its age drawn as before.
      const dwarf = brownDwarf(temperature, 0.5 + 9.5 * random());
      mass = dwarf.mass;
      radius = between(random, 0.08, 0.12);
      lifetime = 100;
      ageOf = () => dwarf.age;
      break;
    }
    case 'white dwarf': {
      spectral = 'D';
      temperature = logPick(random, 4000, 30000);
      // A mass it can have at that temperature within the universe's age, its radius by its mass (degenerate matter:
      // the heavier, the smaller), its age its forebear's life and its cooling since.
      const [lo, hi] = whiteDwarfMasses(temperature);
      mass = lo + (hi - lo) * random();
      radius = whiteDwarfRadius(mass);
      lifetime = 100;
      const age = Math.min(UNIVERSE_AGE - 0.3, whiteDwarfAge(mass, temperature));
      ageOf = () => age;
      break;
    }
    case 'giant': {
      spectral = random() < 0.7 ? 'K' : 'M';
      temperature = spectral === 'K' ? between(random, 3900, 5000) : between(random, 3500, 3900);
      // A star that has left the main sequence (at least 0.9 Suns: no lighter one has yet, in the universe's age), as
      // big as the giant branch makes it at that temperature: the cooler, the bigger and brighter (8 to 20 Suns'
      // radius at 5,000 K, 60 to 200 at 3,500); its age its main-sequence life and a little more.
      mass = fixed(between(random, 0.9, 3), 3);
      const along = (5000 - temperature) / 1500;
      radius = 8 * Math.pow(7.5, along) * Math.pow((20 * Math.pow(10, along)) / (8 * Math.pow(7.5, along)), random());
      lifetime = mainLifetime(mass);
      ageOf = (u) => Math.min(UNIVERSE_AGE - 0.2, lifetime * (1.005 + 0.12 * u));
      break;
    }
    case 'supergiant': {
      const blue = random() < 0.4;
      temperature = blue ? between(random, 12000, 30000) : between(random, 3500, 4500);
      // Classed by its temperature (a red supergiant over 3,900 K is a K star), as bright as its mass makes it (well
      // under its Eddington limit), as big as that light needs at that temperature; near the end of its short life.
      spectral = blue ? 'B' : temperature < 3900 ? 'M' : 'K';
      mass = fixed(between(random, 10, 30), 3);
      random();
      luminosity = 4e4 * Math.pow(mass / 10, 2.3);
      radius = radiusFor(luminosity, temperature);
      lifetime = mainLifetime(mass);
      ageOf = (u) => lifetime * (1 + 0.1 * u);
      break;
    }
    case 'wolf-rayet': {
      spectral = 'WR';
      temperature = between(random, 40000, 100000);
      // The bared core of a star born above 25 Suns, a few million years old: as bright as its mass makes it (under its
      // Eddington limit), its radius from that light at that temperature.
      mass = between(random, 10, 25);
      random();
      luminosity = 1e5 * Math.pow(mass / 10, 2);
      radius = radiusFor(luminosity, temperature);
      lifetime = 0.007;
      ageOf = (u) => 0.003 + 0.004 * u;
      break;
    }
    case 'neutron star':
    case 'pulsar':
    case 'magnetar': {
      spectral = 'NS';
      const hot = random();
      mass = between(random, 1.2, 2.1);
      radius = 1.7e-5;
      if (kind === 'magnetar') {
        // A magnetar is young (its field decays within some 100,000 years), so hot, 1.2 to 3 million kelvin: its glow
        // (X-rays) as bright as that makes it.
        random();
        temperature = 1.2e6 * Math.pow(2.5, hot);
        luminosity = glow(radius, temperature);
        ageOf = (u) => 1e-6 * Math.pow(100, u);
      } else {
        // An old one (billions of years), kept warm by its spin: its surface's temperature from the glow it gives
        // (mostly X-rays); a pulsar that old turns in milliseconds, spun up by a companion (a slow one would have
        // fallen silent long ago).
        luminosity = logPick(random, 0.0005, 0.005);
        temperature = 5778 * Math.pow(luminosity / (radius * radius), 0.25);
      }
      if (kind !== 'neutron star') {
        const s = random();
        extra.spin = fixed(kind === 'pulsar' ? 0.0016 * Math.pow(0.03 / 0.0016, s) : 2 + 10 * s, 3);
      }
      lifetime = 100;
      break;
    }
    case 'black hole': {
      spectral = 'BH';
      mass = between(random, 5, 30);
      radius = 4.24e-6 * mass;
      const disc = random() < 0.6;
      extra.disc = disc;
      if (disc) extra.view = holeViewOf(id);
      // Its disc's light (what its planets live by), blue-white; quiet, it gives none.
      temperature = disc ? between(random, 8000, 14000) : 0;
      luminosity = disc ? logPick(random, 0.3, 20) : 0;
      lifetime = 100;
      break;
    }
  }
  const lum = luminosity ?? glow(radius, temperature);
  return { id, kind, spectral, temperature: Math.round(temperature), mass: fixed(mass, 3), luminosity: fixed(lum, 4), radius: fixed(radius, 4), ...extra, ...life(random, kind, spectral, lifetime, ageOf) };
}

/** How often a gate's world round each kind of star is hostile. */
function hostileOdds(star: Star): number {
  if (star.kind === 'main') return { O: 0.5, B: 0.45, A: 0.15, F: 0.04, G: 0.04, K: 0.04, M: 0.08 }[star.spectral as 'O'] ?? 0.05;
  return { 'brown dwarf': 0.5, 'white dwarf': 0.4, giant: 0.3, supergiant: 0.6, 'wolf-rayet': 0.8, 'neutron star': 0.8, pulsar: 0.9, magnetar: 0.95, 'black hole': 0.7, main: 0.05 }[star.kind];
}

/**
 * The least separation (AU) of a close pair whose stars each keep within their Roche lobe (about 0.38 of it for two
 * alike): nearer, they would touch, or pour into each other (hot O and B stars, a few dozen Suns' radius, in 0.05 AU).
 */
export const detached = (a: Pick<Star, 'radius'>, b: Pick<Star, 'radius'>) => 2.65 * (a.radius + b.radius) * 0.00465;

/** The odd and rare first: what the planet's star is (the rest are main-sequence stars). */
const KINDS: [StellarKind, number][] = [
  ['black hole', 0.012],
  ['magnetar', 0.003],
  ['pulsar', 0.009],
  ['neutron star', 0.004],
  ['white dwarf', 0.03],
  ['brown dwarf', 0.025],
  ['giant', 0.035],
  ['supergiant', 0.006],
  ['wolf-rayet', 0.003],
];

/** The seed's stars: its planet's star (what kind, alone or with others), the light it lives by. */
export function seededStars(seed: number): Stars {
  const random = seededRandom(seed, 120);
  const roll = random();
  let kind: StellarKind = 'main';
  let left = roll;
  for (const [k, w] of KINDS) {
    if ((left -= w) < 0) {
      kind = k;
      break;
    }
  }
  const first = starOfKind(`star-${seed}-a`, kind, random);
  const companion = (id: string, below: number) => mainStar(id, Math.max(2400, Math.round((between(random, 0.25, 1) * below) / 10) * 10), random);
  const layoutRoll = random();
  let layout: StarLayout;
  let stars: Star[];
  let separation = 0;
  if ((kind === 'black hole' && !first.disc) || kind === 'neutron star') {
    // A quiet black hole or neutron star lights nothing: the planet circles a companion star, the dead one far off.
    layout = 'wide pair';
    stars = [mainStar(`star-${seed}-b`, pickMain(random), random), first];
    separation = logPick(random, 30, 400);
  } else if (kind !== 'main') {
    // The odd ones mostly alone.
    layout = layoutRoll < 0.8 ? 'single' : 'wide pair';
    stars = layout === 'single' ? [first] : [first, companion(`star-${seed}-b`, 5800)];
    if (layout === 'wide pair') separation = logPick(random, 50, 600);
  } else if (layoutRoll < 0.6) {
    layout = 'single';
    stars = [first];
  } else if (layoutRoll < 0.75) {
    layout = 'close pair';
    stars = [first, companion(`star-${seed}-b`, first.temperature)];
    separation = Math.max(logPick(random, 0.05, 0.5), detached(stars[0]!, stars[1]!));
  } else if (layoutRoll < 0.93) {
    layout = 'wide pair';
    stars = [first, companion(`star-${seed}-b`, first.temperature)];
    separation = logPick(random, 30, 800);
  } else {
    layout = 'triple';
    stars = [first, companion(`star-${seed}-b`, first.temperature), companion(`star-${seed}-c`, first.temperature)];
    separation = Math.max(logPick(random, 0.05, 0.4), detached(stars[0]!, stars[1]!));
  }
  // Round its own star, that star's odds; round a companion of a quiet dead star, a little worse (it was a supernova).
  const host = stars[0]!;
  const hostile = host === first ? hostileOdds(first) : Math.min(1, hostileOdds(host) + 0.15);
  return { layout, stars, ...lightOf(layout, stars), separation: fixed(separation, 4), hostile };
}

/** What lights a planet round these stars: how many (one, or both of a close pair), their light's colour and sum. */
function lightOf(layout: StarLayout, stars: Star[]): Pick<Stars, 'lit' | 'light'> {
  const lit = layout === 'close pair' || layout === 'triple' ? 2 : 1;
  const lighting = stars.slice(0, lit);
  const luminosity = lighting.reduce((sum, s) => sum + s.luminosity, 0);
  // Its colour: the light-weighted mean of what lights it, as the scene can draw it.
  const mean = luminosity > 0 ? lighting.reduce((sum, s) => sum + s.temperature * s.luminosity, 0) / luminosity : 15000;
  const temperature = Math.min(LIGHT_RANGE[1], Math.max(LIGHT_RANGE[0], Math.round(mean / 10) * 10));
  return { lit, light: { temperature, luminosity: Math.max(1e-6, luminosity) } };
}

/** A star system set by hand: its layout, each star's kind (a main-sequence star's temperature, a black hole's disc). */
export type StarChoice = { layout: StarLayout; stars: { kind: StellarKind; temperature?: number; disc?: boolean; view?: HoleView }[]; separation?: number };

/**
 * The stars of a system set by hand (an admin's star system editor): as many as its layout has (missing ones
 * main-sequence stars, by seed), each of its chosen kind, the rest of it (mass, size, age, activity) as such stars
 * have it, by seed. The planet circles the first (a close pair: both).
 */
export function chosenStars(choice: StarChoice, seed: number): Stars {
  const random = seededRandom(seed, 121);
  const count = { single: 1, 'close pair': 2, 'wide pair': 2, triple: 3 }[choice.layout];
  const stars = Array.from({ length: count }, (_, i) => {
    const c = choice.stars[i] ?? { kind: 'main' as const };
    const id = `star-${seed}-${'abc'[i]}`;
    if (c.kind === 'main') return mainStar(id, c.temperature ?? pickMain(random), random);
    const s = starOfKind(id, c.kind, random);
    let star = s;
    if (c.kind === 'black hole' && c.disc !== undefined && c.disc !== s.disc) {
      const { view: _view, ...rest } = s;
      star = { ...rest, disc: c.disc, temperature: c.disc ? 11000 : 0, luminosity: c.disc ? 2 : 0, ...(c.disc ? { view: holeViewOf(id) } : {}) };
    }
    if (star.disc && c.view) star = { ...star, view: c.view };
    return star;
  });
  const asked = choice.separation ?? (choice.layout === 'wide pair' ? 100 : choice.layout === 'single' ? 0 : 0.2);
  // (A close pair's stars never nearer than they can be: `detached`.)
  const separation = choice.layout === 'close pair' || choice.layout === 'triple' ? Math.max(asked, Number(detached(stars[0]!, stars[1]!).toPrecision(3))) : asked;
  return { layout: choice.layout, stars, ...lightOf(choice.layout, stars), separation, hostile: hostileOdds(stars[0]!) };
}

/** The choice that makes a system's stars (what the star system editor starts from). */
export function starChoiceOf(stars: Pick<Stars, 'layout' | 'stars' | 'separation'>): StarChoice {
  return {
    layout: stars.layout,
    stars: stars.stars.map((s) => ({ kind: s.kind, ...(s.kind === 'main' ? { temperature: s.temperature } : {}), ...(s.kind === 'black hole' ? { disc: !!s.disc, ...(s.view ? { view: s.view } : {}) } : {}) })),
    ...(stars.separation > 0 ? { separation: stars.separation } : {}),
  };
}

const MAIN_NAMES: Partial<Record<SpectralClass, string>> = { O: 'blue', B: 'blue-white', A: 'white', F: 'yellow-white', G: 'yellow', K: 'orange', M: 'red dwarf' };

/** A star's name for people: its class and kind ("a K orange star", "a pulsar"...). */
export function starName(star: Star): string {
  switch (star.kind) {
    case 'main':
      return star.spectral === 'M' ? 'an M red dwarf' : `${/^[AEFO]/.test(star.spectral) ? 'an' : 'a'} ${star.spectral} ${MAIN_NAMES[star.spectral]} star`;
    case 'brown dwarf':
      return `${star.spectral === 'L' ? 'an' : 'a'} ${star.spectral} brown dwarf`;
    case 'white dwarf':
      return 'a white dwarf';
    case 'giant':
      return star.spectral === 'K' ? 'an orange giant' : 'a red giant';
    case 'supergiant':
      return star.temperature > 10000 ? 'a blue supergiant' : 'a red supergiant';
    case 'wolf-rayet':
      return 'a Wolf-Rayet star';
    case 'neutron star':
      return 'a neutron star';
    case 'pulsar':
      return `a pulsar (turning in ${star.spin! < 0.1 ? `${Math.round(star.spin! * 1000)} ms` : `${star.spin} s`})`;
    case 'magnetar':
      return 'a magnetar';
    case 'black hole':
      return star.disc ? 'a black hole and its glowing disc' : 'a black hole';
  }
}

/** How a system's stars are laid out, for people (`separation` in AU). */
export function layoutName(layout: StarLayout, separation: number): string {
  const au = separation < 0.1 ? separation.toFixed(3) : separation < 1 ? separation.toFixed(2) : String(Math.round(separation));
  switch (layout) {
    case 'single':
      return 'alone';
    case 'close pair':
      return `a close pair ${au} AU apart, the planet circling both`;
    case 'wide pair':
      return `the second ${au} AU off, a bright star in the planet's sky`;
    case 'triple':
      return `a close pair ${au} AU apart, the planet circling both, and a third far off`;
  }
}
