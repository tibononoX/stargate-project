// The sky's cloud decks (weather plan, phase 3): the weather's layers (shared weather.ts `layers`) as three decks at
// real heights, each a field of cloud cut from a noise at its cover, seen in perspective from the gate (drawn by
// glDecks.ts). Low: stratocumulus cells in rolls along the wind, merging into stratus, and in rain a ragged
// nimbostratus ceiling. Mid: altocumulus puffs, merging into a smooth altostratus. High: cirrus streaks along their
// own wind, thickening into a cirrostratus veil (a halo round the sun when thin). Pure.
import { normalizedGases, seededRandom, type Environment, type PlanetBody, type Weather } from '@stargate/shared';
import { ACROSS, UP } from './skyProjection.ts';

/** The sprite kinds (lib/clouds.ts) the decks draw instead, on the graphics card: the sheets, the fields and the high cirrus. */
export const DECK_KINDS: readonly string[] = ['stratocumulus', 'altocumulus', 'stratus', 'nimbostratus', 'cirrus'];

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
};

export type Decks = {
  low: Deck;
  mid: Deck;
  high: Deck;
  /** The 22° halo round the sun (a thin cirrostratus veil, the sun shining through it), 0 to 1. */
  halo: number;
};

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

const none = (height: number): Deck => ({ height, cover: 0, cell: 1, stretch: 1, lumps: 1, soft: 0.1, wind: [0, 0], dark: 0, opacity: 0, ragged: 0 });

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
  const x = normalizedGases(air);
  if (air.pressure < 0.003 || (x.ch4 > 0.01 && air.haze > 0.3)) return { low: none(1.2), mid: none(4), high: none(9), halo: 0 };
  const thin = air.pressure < 0.05;
  const [aLow, aMid, aHigh] = winds(seed);
  // The wind of the moment (0 to 1) as km/s at each height: a breeze low, a jet stream high.
  const speed = 0.004 + 0.02 * w.wind;
  const along = (angle: number, k: number): [number, number] => [Math.cos(angle) * speed * k, Math.sin(angle) * speed * k];
  const wet = clamp01((w.rain + w.snow) * 1.3);
  const { high, mid, low } = w.layers;
  // An overcast is a full low deck, whatever made it.
  const lowCover = thin ? 0 : clamp01(Math.max(low, smooth(0.62, 0.95, w.cover), wet));
  const midCover = thin ? 0 : clamp01(mid);
  const highCover = clamp01(thin ? 0.25 * high : high);
  const veil = smooth(0.45, 0.9, highCover);
  return {
    low: {
      height: 1.2 * tall,
      cover: lowCover,
      // Rolls of stratocumulus, a kilometre or two across; under rain, one dark ceiling with lumps in it.
      cell: 1.6 * wide,
      stretch: 1.6,
      lumps: 1 - 0.3 * smooth(0.7, 1, lowCover) - 0.3 * wet,
      soft: 0.06 + 0.06 * wet,
      wind: along(aLow, 1),
      dark: clamp01(0.25 + 0.45 * lowCover + 0.5 * w.dark),
      opacity: 1,
      ragged: wet,
    },
    mid: {
      height: 4 * tall,
      cover: midCover,
      // Small puffs of a mackerel sky, smoothing into an even grey sheet as it closes.
      cell: 0.7 * wide,
      stretch: 1.2,
      lumps: 1 - 0.8 * smooth(0.6, 1, midCover),
      soft: 0.05 + 0.08 * smooth(0.6, 1, midCover),
      wind: along(aMid, 2.2),
      dark: clamp01(0.15 + 0.35 * midCover),
      opacity: 0.95,
      ragged: 0,
    },
    high: {
      height: 9 * tall,
      cover: highCover,
      // Long streaks of ice, combed along the high wind; thickening into a milky veil.
      cell: 3 * wide,
      stretch: 5 - 3 * veil,
      lumps: 1 - 0.7 * veil,
      soft: 0.12 + 0.1 * veil,
      wind: along(aHigh, 4),
      dark: 0,
      opacity: thin ? 0.35 : 0.55 + 0.15 * veil,
      ragged: 0,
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

/**
 * How often the decks need drawing (per second) to move smoothly: as often as their fastest overhead drift moves
 * half a pixel (`pxPerRadian`: the sky's scale overhead), between 4 and 30.
 */
export function deckRate(decks: Decks, pxPerRadian: number): number {
  let fastest = 0;
  for (const d of [decks.low, decks.mid, decks.high]) {
    if (d.cover <= 0.01) continue;
    fastest = Math.max(fastest, (Math.hypot(d.wind[0], d.wind[1]) / d.height) * pxPerRadian);
  }
  return Math.min(30, Math.max(4, fastest * 2));
}
