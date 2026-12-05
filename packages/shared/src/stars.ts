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

/** A main-sequence star of a temperature (K): its mass, luminosity and radius (the Sun's), its class. */
export function mainSequence(temperature: number): { mass: number; luminosity: number; radius: number; spectral: SpectralClass } {
  const t = temperature / 5778;
  // T ∝ M^0.505 on the main sequence; L ∝ M^4 above half a Sun, M^2.3 below (M^3.5 for the heaviest); R from L and T.
  const mass = Math.pow(t, 1 / 0.505);
  const luminosity = mass > 20 ? 1.4 * Math.pow(mass, 3.5) : mass > 0.43 ? Math.pow(mass, 4) : 0.23 * Math.pow(mass, 2.3);
  const radius = Math.sqrt(luminosity) / (t * t);
  return { mass, luminosity, radius, spectral: mainClass(temperature) };
}

const logPick = (random: () => number, lo: number, hi: number) => Math.exp(Math.log(lo) + random() * (Math.log(hi) - Math.log(lo)));
const between = (random: () => number, lo: number, hi: number) => lo + random() * (hi - lo);
const fixed = (v: number, digits: number) => Number(v.toPrecision(digits));
/** Stefan-Boltzmann: the luminosity (Suns) of a body of radius (Suns) and temperature (K). */
const glow = (radius: number, temperature: number) => radius * radius * Math.pow(temperature / 5778, 4);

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

/** A star's age, activity and cycle, by seed (young stars storm more). */
function life(random: () => number, kind: StellarKind, spectral: SpectralClass, lifetime: number) {
  const age = Math.max(0.01, Math.min(0.9 * lifetime, between(random, 0.5, 10)));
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
  const lifetime = 10 * Math.pow(ms.mass, -2.5);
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
  const extra: Partial<Star> = {};
  switch (kind) {
    case 'brown dwarf': {
      const r = random();
      spectral = r < 0.5 ? 'L' : r < 0.85 ? 'T' : 'Y';
      temperature = spectral === 'L' ? between(random, 1300, 2400) : spectral === 'T' ? between(random, 600, 1300) : between(random, 300, 600);
      mass = between(random, 0.02, 0.075);
      radius = between(random, 0.08, 0.12);
      lifetime = 100;
      break;
    }
    case 'white dwarf':
      spectral = 'D';
      temperature = logPick(random, 4000, 30000);
      mass = between(random, 0.5, 1.1);
      radius = 0.02 - 0.01 * (mass - 0.5);
      lifetime = 100;
      break;
    case 'giant':
      spectral = random() < 0.7 ? 'K' : 'M';
      temperature = spectral === 'K' ? between(random, 3900, 5000) : between(random, 3500, 3900);
      mass = between(random, 0.9, 3);
      radius = logPick(random, 10, 60);
      lifetime = 12 * Math.pow(mass, -2.5);
      break;
    case 'supergiant': {
      const blue = random() < 0.4;
      temperature = blue ? between(random, 12000, 30000) : between(random, 3500, 4500);
      spectral = blue ? 'B' : 'M';
      mass = between(random, 10, 30);
      radius = blue ? between(random, 20, 60) : logPick(random, 200, 800);
      lifetime = 0.03;
      break;
    }
    case 'wolf-rayet':
      spectral = 'WR';
      temperature = between(random, 40000, 100000);
      mass = between(random, 10, 25);
      radius = between(random, 1, 4);
      lifetime = 0.006;
      break;
    case 'neutron star':
    case 'pulsar':
    case 'magnetar':
      spectral = 'NS';
      temperature = logPick(random, 3e5, 1.5e6);
      mass = between(random, 1.2, 2.1);
      radius = 1.7e-5;
      // Hardly any light to see by: a hot point, most of its glow X-rays.
      luminosity = logPick(random, 0.0005, 0.005);
      if (kind !== 'neutron star') extra.spin = fixed(kind === 'pulsar' ? logPick(random, 0.002, 2) : between(random, 2, 12), 3);
      lifetime = 100;
      break;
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
  return { id, kind, spectral, temperature: Math.round(temperature), mass: fixed(mass, 3), luminosity: fixed(lum, 4), radius: fixed(radius, 4), ...extra, ...life(random, kind, spectral, lifetime) };
}

/** How often a gate's world round each kind of star is hostile. */
function hostileOdds(star: Star): number {
  if (star.kind === 'main') return { O: 0.5, B: 0.45, A: 0.15, F: 0.04, G: 0.04, K: 0.04, M: 0.08 }[star.spectral as 'O'] ?? 0.05;
  return { 'brown dwarf': 0.5, 'white dwarf': 0.4, giant: 0.3, supergiant: 0.6, 'wolf-rayet': 0.8, 'neutron star': 0.8, pulsar: 0.9, magnetar: 0.95, 'black hole': 0.7, main: 0.05 }[star.kind];
}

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
    separation = logPick(random, 0.05, 0.5);
  } else if (layoutRoll < 0.93) {
    layout = 'wide pair';
    stars = [first, companion(`star-${seed}-b`, first.temperature)];
    separation = logPick(random, 30, 800);
  } else {
    layout = 'triple';
    stars = [first, companion(`star-${seed}-b`, first.temperature), companion(`star-${seed}-c`, first.temperature)];
    separation = logPick(random, 0.05, 0.4);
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
  const separation = choice.separation ?? (choice.layout === 'wide pair' ? 100 : choice.layout === 'single' ? 0 : 0.2);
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
  const au = separation < 1 ? separation.toFixed(2) : String(Math.round(separation));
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
