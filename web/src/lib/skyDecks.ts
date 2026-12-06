// The sky's cloud decks (weather plan, phase 3): the weather's layers (shared weather.ts `layers`) as three decks at
// real heights, each a field of cloud cut from a noise at its cover, seen in perspective from the gate (drawn by
// glDecks.ts). Low: stratocumulus cells in rolls along the wind, merging into stratus, and in rain a ragged
// nimbostratus ceiling. Mid: altocumulus puffs, merging into a smooth altostratus. High: cirrus streaks along their
// own wind, thickening into a cirrostratus veil (a halo round the sun when thin). And the clouds that rise (the
// owner's request, 2026-12-05: instead of the first weather's puff sprites): cumulus heaped on flat bases at the low
// deck's height, building in the afternoon into towering congestus and in a storm into cumulonimbus flattened against
// the tropopause into anvils; smooth lenticular lenses standing still over the mountains; on a Titan, its amber haze in
// bands. Pure.
import { galeFactor, normalizedGases, seededRandom, type Biome, type Environment, type PlanetBody, type Weather } from '@stargate/shared';
import { humidityAt } from './among.ts';
import { optics } from './atmosphere.ts';
import { ACROSS, UP } from './skyProjection.ts';

export type Deck = {
  /** Its height, km. */
  height: number;
  /** The share of the sky it covers, 0 to 1. */
  cover: number;
  /** Its cells' size, km, and how much longer they are along its wind (rolls, streaks). */
  cell: number;
  stretch: number;
  /** How lumpy it stays where it is whole (0: smooth as altostratus; 1: every cell still shows). */
  lumps: number;
  /** How soft its cells' edges are (a share of the noise's range). */
  soft: number;
  /** Its wind on its plane, km/s (east, north as the view's right, ahead). */
  wind: [number, number];
  /** How dark its base is where it is thick, 0 to 1. */
  dark: number;
  /** How opaque it is at its thickest (a cirrus veil lets the sky through). */
  opacity: number;
  /** A ragged base (scud under rain), 0 to 1. */
  ragged: number;
  /** Its underside hanging in pouches (mammatus, under a storm's anvil), 0 to 1. */
  pouches: number;
};

/** The clouds that rise from the low deck's base: cumulus, congestus, cumulonimbus. */
export type Convection = {
  /** Their flat bases' height, km. */
  base: number;
  /** A cloud's size across, km (the field's cells). */
  cell: number;
  /** The share of the cells that hold a cloud, 0 to 1. */
  share: number;
  /** How high the tallest rise above their bases, km (the others less, by their place in the field). */
  top: number;
  /** The tropopause, km: what reaches it spreads into an anvil, `anvil` (0 to 1) of it. */
  cap: number;
  anvil: number;
  /** How dark their shaded sides and bases are (a storm's), 0 to 1. */
  dark: number;
  /** The rain (or snow, `snow` of it) falling from the deepest, 0 to 1; how much of it is gone before it lands, in dry air (virga). */
  rain: number;
  snow: number;
  virga: number;
  /** Their wind (the low deck's), km/s on its plane; where this planet's field starts (km), by its seed. */
  wind: [number, number];
  origin: [number, number];
};

/** Lenticular clouds: smooth lenses standing still in the lee of mountains, a few at most. */
export type Lenses = {
  height: number;
  cell: number;
  /** The share of the cells that hold a lens (a few hundredths at most), and their thickness, km. */
  share: number;
  thick: number;
  origin: [number, number];
  /** Their colours shifting at their thin edges (iridescence: a crystal world's). */
  iris: boolean;
};

export type Decks = {
  low: Deck;
  mid: Deck;
  high: Deck;
  /** The 22° halo round the sun (a thin cirrostratus veil, the sun shining through it), 0 to 1. */
  halo: number;
  convection: Convection;
  lenses: Lenses;
  /** The high deck tinted amber (a Titan's haze bands), 0 to 1. */
  amber: number;
  /** The air between the eye and the clouds: the far ones fade into it. */
  air: Air;
};

/**
 * The air the light of a cloud crosses on its way to the eye (the owner's request, 2026-12-05: the far clouds look
 * far, by the air's thickness, its fog and its smoke): how much it dims a kilometre's path at the ground (per km),
 * and how fast that thins with height (km): the gas and its high haze by the air's scale height; the dust held low;
 * the weather's fog, rain, snow, blown dust and falling ash in the lowest kilometre or so. From the same columns as
 * the sky's colours (lib/atmosphere.ts optics).
 */
export type Air = { gas: number; gasScale: number; dust: number; dustScale: number; weather: number; weatherScale: number };

/** The air's dimming as drawn (a share of its real optical depth: the art keeps the far clouds faint, not gone). */
export const FAR_AIR = 0.6;

/** The air of a weather on a planet (`tall`: its scale height over Earth's, as the decks' heights). */
export function airOf(w: Weather, env: Environment, scaleHeight: number): Air {
  const o = optics(env.atmosphere);
  if (o.pressure < 0.003 || scaleHeight <= 0) return { gas: 0, gasScale: 1, dust: 0, dustScale: 1, weather: 0, weatherScale: 1 };
  const tall = Math.min(2.5, Math.max(0.5, scaleHeight / 8.5));
  // Fog hugs the ground; rain, snow, sleet, blown dust and ash fill the air below the clouds' bases.
  const fog = 1.5 * w.fog;
  const fall = 0.4 * w.rain + 1.0 * w.snow + 0.6 * w.sleet + 0.3 * w.hail + 2.0 * w.dust + 1.2 * w.ash;
  const weather = fog + fall;
  return {
    gas: (o.rayleigh[1] + o.absorb[1] + o.haze[1]) / scaleHeight,
    gasScale: scaleHeight,
    dust: o.dust[1] / (1.5 * tall),
    dustScale: 1.5 * tall,
    weather,
    weatherScale: weather > 1e-6 ? (fog * 0.3 + fall * 1.2 * tall) / weather : 1,
  };
}

/**
 * The share of a cloud's light that reaches the eye through `air` from `distance` km away, `height` km up: along its
 * slant path, through thinner air the higher it is (an exponential air: each part's dimming over its path, its scale
 * height `s`: s / h · (1 - e^(-h / s)) of the ground's).
 */
export function airThrough(air: Air, distance: number, height: number): number {
  const h = Math.max(0.01, height);
  const part = (k: number, s: number) => (k * s * (1 - Math.exp(-h / s))) / h;
  return Math.exp(-distance * (part(air.gas, air.gasScale) + part(air.dust, air.dustScale) + part(air.weather, air.weatherScale)) * FAR_AIR);
}

/**
 * How given each biome's sky is to each kind that rises (cumulus, congestus, cumulonimbus) and to lenses, 0 to 1: the
 * first weather's skies (its puff sprites' counts) kept, so a beach's sky still heaps with cumulus and a desert's
 * barely, a jungle's builds storms and an ice field's stands lenses over its mountains.
 */
export const CONVECTIVE: Record<Biome, { cumulus: number; congestus: number; cumulonimbus: number; lenticular: number }> = {
  forest: { cumulus: 0.9, congestus: 0, cumulonimbus: 0.5, lenticular: 0 },
  jungle: { cumulus: 0.75, congestus: 1, cumulonimbus: 1, lenticular: 0 },
  plains: { cumulus: 1, congestus: 0, cumulonimbus: 0.5, lenticular: 0 },
  savanna: { cumulus: 0.75, congestus: 0.75, cumulonimbus: 1, lenticular: 0 },
  desert: { cumulus: 0.25, congestus: 0, cumulonimbus: 0.5, lenticular: 0 },
  beach: { cumulus: 1, congestus: 0, cumulonimbus: 0.5, lenticular: 0 },
  swamp: { cumulus: 0.5, congestus: 0, cumulonimbus: 0.5, lenticular: 0 },
  mediterranean: { cumulus: 0.5, congestus: 0, cumulonimbus: 0.5, lenticular: 0 },
  taiga: { cumulus: 0.5, congestus: 0, cumulonimbus: 0, lenticular: 0.5 },
  tundra: { cumulus: 0, congestus: 0, cumulonimbus: 0, lenticular: 0 },
  ice: { cumulus: 0, congestus: 0, cumulonimbus: 0, lenticular: 1 },
  volcanic: { cumulus: 0.4, congestus: 0, cumulonimbus: 0.5, lenticular: 0 },
  rocky: { cumulus: 0, congestus: 0, cumulonimbus: 0, lenticular: 0.5 },
  crystal: { cumulus: 0.25, congestus: 0, cumulonimbus: 0, lenticular: 0.5 },
  fungal: { cumulus: 0, congestus: 0, cumulonimbus: 0, lenticular: 0 },
  frond: { cumulus: 0.9, congestus: 0.75, cumulonimbus: 0.5, lenticular: 0 },
  lantern: { cumulus: 0.25, congestus: 0, cumulonimbus: 0, lenticular: 0 },
  heath: { cumulus: 0.4, congestus: 0, cumulonimbus: 0, lenticular: 0 },
  saltflat: { cumulus: 0.15, congestus: 0, cumulonimbus: 0, lenticular: 0.5 },
  geothermal: { cumulus: 0.5, congestus: 0, cumulonimbus: 0, lenticular: 0.5 },
  floaters: { cumulus: 0.75, congestus: 0, cumulonimbus: 0, lenticular: 0 },
  spires: { cumulus: 0.5, congestus: 0.25, cumulonimbus: 0, lenticular: 0 },
  // No sky seen from under the sea or underground (but a cave's opening, which shows the decks).
  undersea: { cumulus: 0, congestus: 0, cumulonimbus: 0, lenticular: 0 },
  cavern: { cumulus: 0.5, congestus: 0, cumulonimbus: 0, lenticular: 0 },
  icecave: { cumulus: 0, congestus: 0, cumulonimbus: 0, lenticular: 0 },
};

/**
 * How much of each kind that rises the weather makes, 0 to 1 (before the biome's leaning): none in a clear sky; a few
 * cumulus with few clouds, many when scattered, fewer under a closing deck or in rain; the day's cumulus building into
 * towers as the convective layer grows; cumulonimbus with lightning; lenses on fair days.
 */
export function risingShares(w: Weather): { cumulus: number; congestus: number; cumulonimbus: number; lenticular: number } {
  const wet = clamp01(w.rain + w.snow);
  const c = w.cover;
  const { convective } = w.layers;
  const fair = c <= 0.55 ? clamp01((c - 0.08) * 2.2) : clamp01(0.8 - (c - 0.55) * 1.6);
  const misty = 1 - w.fog * 0.6;
  return {
    cumulus: clamp01(Math.max(fair, convective * 0.9) * (1 - wet * 0.8) * misty),
    congestus: clamp01(Math.max((c - 0.4) * 1.2, convective * 1.2 - 0.35) + w.lightning) * misty,
    cumulonimbus: clamp01(w.lightning * 1.3 + Math.max(0, convective - 0.8) * 1.5),
    lenticular: c < 0.5 ? 0.2 + c * 0.6 : 0,
  };
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const smooth = (a: number, b: number, v: number) => {
  const x = clamp01((v - a) / (b - a));
  return x * x * (3 - 2 * x);
};

/** Each deck's wind's direction, by seed (a planet's prevailing winds: the higher ones veer from the lower). */
function winds(seed: number): [number, number, number] {
  const random = seededRandom(seed, 90);
  const low = random() * Math.PI * 2;
  return [low, low + (random() - 0.3) * 1.2, low + (random() - 0.2) * 1.6];
}

const none = (height: number): Deck => ({ height, cover: 0, cell: 1, stretch: 1, lumps: 1, soft: 0.1, wind: [0, 0], dark: 0, opacity: 0, ragged: 0, pouches: 0 });
const still = (base: number): Convection => ({ base, cell: 1.5, share: 0, top: 1, cap: 10, anvil: 0, dark: 0, rain: 0, snow: 0, virga: 0, wind: [0, 0], origin: [0, 0] });
const noLenses = (height: number): Lenses => ({ height, cell: 14, share: 0, thick: 0.3, origin: [0, 0], iris: false });

/**
 * The decks for a weather on a planet. No air, none; a thin air (Mars) only a faint high ice veil; a Titan's smog
 * is its own (the sprites' haze bands): no decks there.
 */
export function decksOf(w: Weather, env: Environment, seed: number, body?: Pick<PlanetBody, 'scaleHeight'>): Decks {
  const air = env.atmosphere;
  // The decks' heights by the air's scale height (shared system.ts; Earth's 8.5 km): a light world's air is tall, its
  // clouds high; a heavy, cold world's squat. Within limits; the cells grow with their layer's depth, less than it.
  const tall = body && body.scaleHeight > 0 ? Math.min(2.5, Math.max(0.5, body.scaleHeight / 8.5)) : 1;
  const wide = Math.sqrt(tall);
  const between = airOf(w, env, body && body.scaleHeight > 0 ? body.scaleHeight : 8.5);
  const x = normalizedGases(air);
  const [aLow, aMid, aHigh] = winds(seed);
  // Where this planet's fields start (km): each world its own clouds.
  const origin = (n: number): [number, number] => {
    const r = seededRandom(seed, 91 + n);
    return [r() * 4000, r() * 4000];
  };
  if (air.pressure < 0.003) return { low: none(1.2), mid: none(4), high: none(9), halo: 0, convection: still(1.2), lenses: noLenses(4.5), amber: 0, air: between };
  // A Titan: its smog in amber bands high up, combed along a slow wind; a little cumulus of methane under it.
  if (x.ch4 > 0.01 && air.haze > 0.3) {
    const slow: [number, number] = [Math.cos(aHigh) * 0.006, Math.sin(aHigh) * 0.006];
    const band: Deck = { height: 9 * tall, cover: 0.7, cell: 12 * wide, stretch: 14, lumps: 0.15, soft: 0.25, wind: slow, dark: 0, opacity: 0.5, ragged: 0, pouches: 0 };
    const cumulus = 0.25 * risingShares(w).cumulus;
    return {
      low: none(1.2 * tall),
      mid: none(4 * tall),
      high: band,
      halo: 0,
      convection: { ...still(1.2 * tall), cell: 1.5 * wide, share: 0.3 * cumulus, top: 1.2 * tall, cap: 10 * tall, wind: [Math.cos(aLow) * 0.004, Math.sin(aLow) * 0.004], origin: origin(0) },
      lenses: noLenses(4.5 * tall),
      amber: 1,
      air: between,
    };
  }
  const thin = air.pressure < 0.05;
  // The wind of the moment (0 to 1) as km/s at each height: a breeze low, a jet stream high; a violent world's gales
  // blow it faster (shared weather.ts galeFactor).
  const speed = (0.004 + 0.02 * w.wind) * galeFactor(w.wind, w.power);
  const along = (angle: number, k: number): [number, number] => [Math.cos(angle) * speed * k, Math.sin(angle) * speed * k];
  const wet = clamp01((w.rain + w.snow) * 1.3);
  const { high, mid, low } = w.layers;
  const lean = CONVECTIVE[env.biome];
  // An overcast is a full low deck, whatever made it.
  const lowCover = thin ? 0 : clamp01(Math.max(low, smooth(0.62, 0.95, w.cover), wet));
  // A storm moving off leaves its anvil overhead: a smooth sheet, its underside hanging in pouches.
  const anvil = thin ? 0 : w.anvil * lean.cumulonimbus;
  const midCover = thin ? 0 : clamp01(Math.max(mid, 0.9 * anvil));
  const highCover = clamp01(thin ? 0.25 * high : high);
  const veil = smooth(0.45, 0.9, highCover);
  // What rises: the weather's shares by the biome's leaning, more on a cloudier world (its air's clouds).
  const rising = risingShares(w);
  const amount = 0.4 + Math.min(1.2, air.clouds * 1.4);
  const cu = thin ? 0 : rising.cumulus * lean.cumulus;
  const cg = thin ? 0 : rising.congestus * lean.congestus;
  const cb = thin ? 0 : rising.cumulonimbus * lean.cumulonimbus;
  const lens = thin ? 0 : rising.lenticular * lean.lenticular;
  // Hidden above an overcast's low deck, but for the towers that rise through it.
  const under = 1 - 0.7 * smooth(0.7, 1, lowCover);
  const convection: Convection = {
    base: 1.2 * tall,
    // Fair cumulus a kilometre or two across; towers wider, a storm's several kilometres.
    cell: (1.4 + 2.2 * cg + 4.5 * cb) * wide,
    // (As they grow into towers the small ones are drawn into them: fewer, bigger.)
    share: clamp01((0.45 * cu * under * (1 - 0.7 * Math.max(cg, cb)) + 0.15 * cg + 0.06 * cb) * amount),
    // Fair cumulus a kilometre or so deep; congestus up to five or six; a cumulonimbus to the tropopause.
    top: (0.8 + 0.6 * cu + 4.5 * cg + 9 * cb) * tall,
    cap: 10 * tall,
    anvil: cb,
    dark: clamp01(0.15 + 0.3 * cg + 0.6 * cb + 0.5 * w.dark),
    rain: clamp01(cg + 1.5 * cb),
    snow: smooth(2, -2, w.temperature),
    virga: smooth(0.6, 0.3, humidityAt(env, w.temperature, w.temperature)),
    wind: along(aLow, 1),
    origin: origin(0),
  };
  const lenses: Lenses = { height: 4.5 * tall, cell: 14 * wide, share: clamp01(0.12 * lens), thick: 0.35 * tall, origin: origin(1), iris: env.biome === 'crystal' };
  return {
    convection,
    lenses,
    amber: 0,
    air: between,
    low: {
      height: 1.2 * tall,
      cover: lowCover,
      // Rolls of stratocumulus, a kilometre or two across; under rain, one dark ceiling with lumps in it.
      cell: 1.6 * wide,
      stretch: 1.6,
      lumps: 1 - 0.3 * smooth(0.7, 1, lowCover) - 0.3 * wet,
      soft: 0.06 + 0.06 * wet + 0.07 * smooth(0.5, 0.12, lowCover),
      wind: along(aLow, 1),
      dark: clamp01(0.25 + 0.45 * lowCover + 0.5 * w.dark),
      opacity: smooth(0.03, 0.35, lowCover),
      ragged: wet,
      pouches: 0,
    },
    mid: {
      height: 4 * tall,
      cover: midCover,
      // Small puffs of a mackerel sky (a few degrees of it each), smoothing into an even grey sheet as it closes.
      cell: 0.32 * wide,
      stretch: 1.2,
      lumps: (1 - 0.8 * smooth(0.6, 1, midCover)) * (1 - anvil),
      soft: 0.05 + 0.08 * smooth(0.6, 1, midCover) + 0.09 * smooth(0.5, 0.12, midCover),
      wind: along(aMid, 2.2),
      dark: clamp01(0.15 + 0.35 * midCover),
      // (A little of it is thin, soft patches: solid, it was torn scraps.)
      opacity: 0.95 * smooth(0.06, 0.45, midCover),
      ragged: 0,
      pouches: anvil,
    },
    high: {
      height: 9 * tall,
      cover: highCover,
      // Long streaks of ice, combed along the high wind; thickening into a milky veil.
      // (Its streaks always as long: stretched by the weather they slid along the sky.)
      cell: 3 * wide,
      stretch: 4.4,
      lumps: 1 - 0.7 * veil,
      soft: 0.12 + 0.1 * veil,
      wind: along(aHigh, 4),
      dark: 0,
      opacity: thin ? 0.35 : 0.55 + 0.15 * veil,
      ragged: 0,
      pouches: 0,
    },
    // A halo needs a thin veil the sun shines through: none under a low or mid deck.
    halo: thin ? 0 : veil * (1 - smooth(0.3, 0.7, lowCover)) * (1 - smooth(0.3, 0.7, midCover)),
  };
}


/**
 * The direction (right, up, ahead: a unit vector) seen at a point of the screen: the inverse of `skyPoint`'s
 * stereographic projection (`vw` the screen's width, `horizon` its height on it).
 */
export function skyDirection(x: number, y: number, vw: number, horizon: number): [number, number, number] {
  const X = (x - vw / 2) / (vw * ACROSS);
  const Y = (horizon - y) / (horizon * UP);
  const r2 = X * X + Y * Y;
  return [(2 * X) / (1 + r2), (2 * Y) / (1 + r2), (1 - r2) / (1 + r2)];
}

/** Where the line of sight in `dir` meets a deck `height` km up: its place on the deck (km), and how far it is. */
export function deckPoint(dir: [number, number, number], height: number): { x: number; z: number; distance: number } | null {
  const up = dir[1];
  if (up <= 0.0005) return null;
  const t = height / up;
  return { x: dir[0] * t, z: dir[2] * t, distance: t };
}

/** How fast the clouds cross the sky, px/s: the fastest of them, overhead (`pxPerRadian`: the sky's scale there). */
export function deckSpeed(decks: Decks, pxPerRadian: number): number {
  let fastest = 0;
  for (const d of [decks.low, decks.mid, decks.high]) {
    if (d.cover <= 0.01) continue;
    fastest = Math.max(fastest, (Math.hypot(d.wind[0], d.wind[1]) / d.height) * pxPerRadian);
  }
  const c = decks.convection;
  if (c.share > 0.005) fastest = Math.max(fastest, (Math.hypot(c.wind[0], c.wind[1]) / c.base) * pxPerRadian);
  return fastest;
}

/**
 * How long (ms) the clouds' picture can stand for, at that speed (px/s): until they have moved a pixel, between 33 ms
 * and a second. Drawn for the moment it ends, the last one fading into it meanwhile (lib/glDecks.ts): shifted by no
 * more than a pixel, the one fading into the other moves as smoothly as if it were drawn at every frame.
 */
export const pictureMs = (speed: number) => Math.min(1000, Math.max(33, 1000 / Math.max(0.01, speed)));

/** And how often the fade moves on (ms): a tenth of a pixel at a time, twelve times a second at least. */
export const fadeMs = (speed: number) => Math.min(80, 100 / Math.max(0.01, speed));
