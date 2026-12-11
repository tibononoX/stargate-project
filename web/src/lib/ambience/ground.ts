// The planets' water and ground to the ear (docs/SOUND_PLAN.md, phase 3): what a planet's ground and water do, by its
// biome and look and seed, and when. Pure, tested (test/ambienceGround.test.ts).
//
// Two kinds of sound: a texture, many small events together rendered once per planet into a loop (the lapping of
// water, marsh gas bubbling up, a hot spring's bubbling, a lava lake's bubbling and its crust cracking, snapping
// shrimp among the mangroves' roots, a salt crust crackling), played as a bed; and a strike, one event heard on its
// own (a wave's rise, crash and backwash, a geyser's eruption, a far volcano's boom, the ice's cracks, groans, booms
// and singing, a crystal shard ringing, the glass plain ticking, snow sliding off a branch), a hit. A strike is made
// of partials (decaying tones, gliding: a boom, a bar's modes, the ice's dispersive "pew") and bursts (noise in a
// band, gliding: a crash, a roar, a hiss), each with its own start, attack, hold and decay.
import { planetBody, planetGiant, seededRandom, tidalHeat, type Environment, type Variant } from '@stargate/shared';
import { LIQUID_SECONDS, WAVE_BREAKS, waterSeconds, type WaterEvent } from './liquids.ts';
import { CAVE_SECONDS, caveWater, type CaveEvent } from './caves.ts';
import { WOOD_SECONDS, type WoodEvent } from './plants.ts';
import { TEMPEST_SECONDS, TEMPEST_TAKES, type TempestEvent } from './tempest.ts';

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const ramp = (v: number, lo: number, hi: number) => clamp01((v - lo) / (hi - lo));
const bell = (v: number, mid: number, half: number) => Math.max(0, 1 - ((v - mid) / half) ** 2);
const between = (random: () => number, lo: number, hi: number) => lo + (hi - lo) * random();

// ------------------------------------------------------------------------------------------ textures

/**
 * One kind of small event in a texture, `rate` a second (placed at random through the loop): a bubble (a ring at `f`
 * rising `rise` times over its short life: Minnaert's pitch, a bubble's size, climbing as it nears the surface), a slap
 * (a burst of noise in a band at `f`, `f / q` wide: water against a bank), a burst (a big bubble breaking: its ring
 * and the splash of it, four times higher, at once), a click (a sharp ring at `f`), a tick (the shortest broadband
 * click: a crust cracking). Its life (s) and loudness each between their two figures.
 */
export type Grain = { kind: 'bubble' | 'burst' | 'slap' | 'click' | 'tick'; rate: number; f: [number, number]; rise: number; decay: [number, number]; level: [number, number]; q: number; regular?: boolean };
export type TextureId = 'lapping' | 'bubbles' | 'springs' | 'lava' | 'shrimp' | 'crust' | 'seaBubbles' | 'drips' | 'trickle' | 'stream' | 'snaps';
export type Texture = { id: TextureId; seed: number; grains: Grain[]; seconds: number };

const grain = (kind: Grain['kind'], rate: number, f: [number, number], decay: [number, number], level: [number, number], rise = 1, q = 1): Grain => ({ kind, rate, f, rise, decay, level, q });

/** A texture's events, by what it is (its own seed varies its pitches a little: two marshes never bubble alike). */
export function textureOf(id: TextureId, seed: number): Texture {
  const r = seededRandom(seed, 601);
  const tune = 2 ** ((r() - 0.5) * 0.5);
  const f = (lo: number, hi: number): [number, number] => [Math.round(lo * tune), Math.round(hi * tune)];
  switch (id) {
    // The waters: made bubble by bubble (liquids.ts).
    case 'lapping':
    case 'bubbles':
    case 'springs':
    case 'seaBubbles':
    case 'drips':
    case 'trickle':
    case 'stream':
      return { id, seed, seconds: LIQUID_SECONDS[id], grains: [] };
    case 'lava':
      // Molten rock bubbling (big slow bubbles in a thick melt: tens of hertz, a tenth of a second), gas bursting
      // through it about one and a half times a second (the owner's recordings: 7 to 9 dB over the rest), the splash,
      // and the crust cracking (sparse ticks in the highs).
      return {
        id, seed, seconds: 9,
        grains: [
          grain('bubble', 26, f(30, 90), [0.012, 0.035], [0.3, 0.7], 1.25),
          grain('bubble', 30, f(100, 300), [0.006, 0.02], [0.25, 0.55], 1.3),
          grain('burst', 1.5, f(45, 130), [0.08, 0.2], [7, 9], 1.4),
          grain('slap', 2, f(200, 700), [0.03, 0.07], [0.3, 0.55], 1, 1),
          grain('tick', 4, [0, 0], [0.0005, 0.001], [0.8, 1.6]),
          grain('click', 2, f(2000, 5000), [0, 0], [0.3, 0.8], 1, 2),
        ],
      };
    case 'shrimp':
      // Snapping shrimp among the mangroves' roots: a dense crackle of sharp clicks.
      return { id, seed, seconds: 6, grains: [grain('click', 25, f(2500, 7000), [0, 0], [0.1, 1], 1, 3)] };
    case 'snaps':
      // The same heard under water, on the reef: each a soft dull pop, a far crackle of them.
      return { id, seed, seconds: 7, grains: [grain('slap', 16, f(380, 950), [0.002, 0.005], [0.08, 0.6], 1, 1.4), grain('bubble', 4, f(260, 600), [0.005, 0.012], [0.1, 0.5], 1.1)] };
    case 'crust':
      // A salt crust crackling as it heats or cools.
      return { id, seed, seconds: 8, grains: [grain('tick', 6, [0, 0], [0.0005, 0.001], [0.05, 0.4]), grain('click', 2, f(3000, 8000), [0, 0], [0.1, 0.4], 1, 4)] };
  }
}

// ------------------------------------------------------------------------------------------ strikes

/** A decaying tone in a strike: from `at` (s), rising over `attack`, held `hold`, dying over `decay` (to -43 dB), its pitch gliding `from` to `to`, wavering `wobble` (a share of it). */
export type Partial = { at: number; from: number; to: number; level: number; attack: number; hold: number; decay: number; wobble?: number };
/** A burst of noise in a band (its middle gliding `band` to `to`, `band / q` wide), with the same envelope. */
export type Burst = { at: number; band: number; to: number; q: number; level: number; attack: number; hold: number; decay: number };
export type StrikeKind = 'wave' | 'geyser' | 'boom' | 'crack' | 'groan' | 'iceBoom' | 'ping' | 'creak' | 'chime' | 'tick' | 'snow' | 'tremor' | 'crackle' | 'clap' | 'wings' | 'gust' | WoodEvent['of'] | CaveEvent['of'] | TempestEvent['of'];
/** An event made whole in the worker: water's (liquids.ts), birds taking off (vocal.ts), wood and dead leaves (plants.ts), a cave's (caves.ts), a violent storm's (tempest.ts). */
export type MadeEvent = WaterEvent | WoodEvent | CaveEvent | TempestEvent | { of: 'wings'; seed: number };

/**
 * One event heard on its own: its tones and bursts, how long it lasts (s), and its kind's trim (dB, STRIKE_TRIM). Water's
 * is `made` (liquids.ts, in the worker), played at its `pace`.
 */
export type Strike = { kind: StrikeKind; partials: Partial[]; bursts: Burst[]; length: number; trim: number; made?: MadeEvent; pace?: number };

/**
 * Each kind's trim (dB): measured offline in the browser (2026-12-06), every kind at level 1 to about -16 dB RMS
 * over its loudest second, as every hit (a tick, a hundredth of a second, and the aurora's crackle and clap, only
 * 10 dB up: they stay faint). Water's, made, are at it already.
 */
export const STRIKE_TRIM: Record<StrikeKind, number> = { wave: 0, geyser: 0, boom: -6.7, crack: 4.7, groan: -10.1, iceBoom: -2, ping: 4, creak: -1.8, chime: -3.5, tick: 10, snow: 4.4, tremor: -11.1, crackle: 10, clap: 10, wings: 0, gust: -4.3, timber: 0, branch: 0, deadFrond: 0, litter: 0, drop: 0, stone: 0, spall: 0, sizzle: 0, frost: 0, slam: 0, onslaught: 0, crash: 0, debris: 0, pelt: 0, strain: 0 };

const tone = (at: number, from: number, to: number, level: number, attack: number, hold: number, decay: number, wobble?: number): Partial => ({ at, from, to, level, attack, hold, decay, ...(wobble ? { wobble } : {}) });
const burst = (at: number, band: number, to: number, q: number, level: number, attack: number, hold: number, decay: number): Burst => ({ at, band, to, q, level, attack, hold, decay });
const strike = (kind: StrikeKind, partials: Partial[], bursts: Burst[]): Strike => {
  const end = (p: { at: number; attack: number; hold: number; decay: number }) => p.at + p.attack + p.hold + p.decay;
  return { kind, partials, bursts, length: Math.max(0, ...partials.map(end), ...bursts.map(end)) + 0.1, trim: STRIKE_TRIM[kind] };
};

/** A strike made whole (liquids.ts). */
const made = (kind: StrikeKind, event: WaterEvent, pace = 1): Strike => ({ kind, partials: [], bursts: [], length: waterSeconds(event) / pace + 0.3, trim: STRIKE_TRIM[kind], made: event, pace });

/** How many waves each shore has, over and over, each a little faster or slower, from another side: none is known again. */
const WAVES = 5;

/**
 * A wave on the shore, `size` 0 to 1 (the swell and the wind; up to 2 a violent storm's), made by liquids.ts: it heaves up, breaks along the
 * beach, its foam fizzing up the sand, the water draining back; against cliffs, a boom and its spray.
 */
export function waveStrike(size: number, cliffs: boolean, random: () => number): Strike {
  return waveOf(size, cliffs, 1 + Math.floor(WAVES * random()), between(random, 0.88, 1.12));
}
/** The same, one of its shore's waves (`take`) at its pace. */
export const waveOf = (size: number, cliffs: boolean, take: number, pace: number): Strike => made('wave', { of: 'wave', size: Math.round(Math.min(2, Math.max(0, size)) * 3) / 3, cliffs, seed: take }, pace);

/**
 * A wave of a beach's swell, one each `period` s (its `slot`), the same for every player: when it is first heard and when
 * it breaks (server time, ms), how big it is against the others (0.85 to 1.15), where it breaks first (-0.6 left to 0.6
 * right), its sound's take and pace. The scene's waves are these (lib/sea.ts): each breaks as it is heard to.
 */
export type SurfWave = { at: number; breaks: number; size: number; pan: number; take: number; pace: number };
export function surfWave(planet: number, salt: number, period: number, slot: number): SurfWave {
  const random = seededRandom(Math.imul(planet, 3371) ^ Math.imul(slot, 0x2c1b3c6d) ^ Math.imul(salt, 0x165667b1), 97);
  const size = 0.85 + 0.3 * random();
  const at = (slot + 0.3 * random()) * period * 1000;
  const take = 1 + Math.floor(WAVES * random());
  const pace = between(random, 0.88, 1.12);
  return { at, breaks: at + (1000 * WAVE_BREAKS) / pace, size, pan: -0.6 + 1.2 * random(), take, pace };
}

/** A beach's swell (its feature below), and what its waves are drawn from (`surfWave`'s salt: its place among the features); null elsewhere. */
export function surfOf(env: Environment, seed: number, variant: Variant): { period: number; cliffs: boolean; salt: number } | null {
  const features = env.biome === 'beach' ? featuresOf(env, seed, variant) : [];
  const k = features.findIndex((f) => f.kind === 'surf');
  const surf = features[k];
  return surf?.kind === 'surf' ? { period: surf.period, cliffs: surf.cliffs, salt: surfSalt(k) } : null;
}
/** How much of the sea is frozen, 0 to 1: salt water freezes colder than a pond, waves keep it open longer still. */
export const seaIce = (temperature: number) => 1 - ramp(temperature, -16, -8);
/** The stream of the events of a planet's `k`th feature (score.ts groundHits). */
export const surfSalt = (k: number) => (k + 1) * 64;

/** A geyser erupting (liquids.ts): its water heaving in its throat and slopping over, then its jet, held, its water raining back, its steam. */
export function geyserStrike(random: () => number): Strike {
  return made('geyser', { of: 'geyser', seed: Math.floor(random() * 2 ** 31) });
}

/** A far volcano's boom (`distance` km): a low thump and the long rumble after it; near enough, a crack in it. */
export function boomStrike(distance: number, random: () => number): Strike {
  const f = between(random, 32, 55);
  return strike('boom', [tone(0, f, f * 0.8, 1, 0.03, 0, 2.5)], [burst(0.05, 80, 50, 0.5, 0.8, 0.1, between(random, 0.5, 2), 6), burst(0, 900, 500, 0.5, 0.3 * ramp(12 - distance, 0, 7), 0.005, 0, 0.3)]);
}

/** The ice's own: a crack (sharp, its low boom after), a groan (a low slow glide, rough), a frozen sea's boom, its singing ping (a dispersive "pew", high to low in a blink), a creak. */
export function iceStrike(kind: 'crack' | 'groan' | 'iceBoom' | 'ping' | 'creak', random: () => number): Strike {
  switch (kind) {
    case 'crack':
      return strike('crack', [tone(0.005, between(random, 90, 150), 55, 0.6, 0.005, 0, 0.8)], [burst(0, between(random, 2500, 4000), 1500, 0.4, 1, 0.002, 0, 0.15)]);
    case 'groan': {
      const f = between(random, 90, 180);
      return strike('groan', [tone(0, f, f * between(random, 0.7, 1.3), 1, 0.4, between(random, 0.8, 2), 0.8, 0.03)], [burst(0, 400, 350, 3, 0.3, 0.4, 1, 0.8)]);
    }
    case 'iceBoom':
      return strike('iceBoom', [tone(0, between(random, 40, 70), between(random, 25, 40), 1, 0.01, 0, 1.5)], [burst(0, 200, 150, 0.5, 0.5, 0.01, 0, 0.6)]);
    case 'ping': {
      const top = between(random, 4000, 7000);
      const end = between(random, 300, 800);
      return strike('ping', [tone(0, top, end, 1, 0.002, 0, between(random, 0.25, 0.45)), tone(between(random, 0.08, 0.14), top * 0.9, end, 0.4, 0.002, 0, 0.3)], []);
    }
    case 'creak':
      return strike('creak', [], [burst(0, between(random, 600, 1500), between(random, 500, 1400), 6, 1, 0.05, between(random, 0.2, 0.5), 0.3)]);
  }
}

/** A crystal shard ringing: a bar's modes (1, 2.76, 5.40, 8.93 times its note), struck softly by the wind, the higher dying first. */
export function chimeStrike(random: () => number): Strike {
  const f = between(random, 1500, 4000);
  return strike('chime', [[1, 1, 2.5], [2.76, 0.5, 1.5], [5.4, 0.3, 0.8], [8.93, 0.15, 0.5]].map(([k, a, d]) => tone(0, f * k!, f * k!, a! * between(random, 0.7, 1), 0.001, 0, d!)), []);
}

/** The glass plain ticking as it cools or warms: a click and its brief ring. */
export function tickStrike(random: () => number): Strike {
  return strike('tick', [tone(0, between(random, 3000, 6000), 3000, 0.5, 0.0005, 0, 0.02)], [burst(0, 5000, 5000, 1, 1, 0.0005, 0, 0.01)]);
}

/**
 * A tidal tremor (a moon its giant's tides knead): the ground's deep shudder rising and dying over seconds, felt more
 * than heard, and loose stones rattling in it.
 */
export function tremorStrike(random: () => number): Strike {
  const hold = between(random, 2, 5);
  const rattles: Burst[] = Array.from({ length: 3 + Math.floor(random() * 5) }, () => burst(between(random, 0.8, 0.8 + hold), between(random, 1500, 3000), 1500, 2, between(random, 0.1, 0.25), 0.002, 0, 0.05));
  return strike('tremor', [tone(0, between(random, 12, 25), between(random, 10, 20), 1, 1, hold, 3, 0.05)], [burst(0, 60, 45, 0.5, 0.8, 1, hold, 4), ...rattles]);
}

/**
 * The aurora's sounds people under strong ones have reported and recorded: a crackle (a run of faint sharp clicks
 * over a second or two) or a soft clap.
 */
export function auroraStrike(kind: 'crackle' | 'clap', random: () => number): Strike {
  if (kind === 'clap') return strike('clap', [], [burst(0, between(random, 600, 1200), 500, 0.5, 1, 0.002, 0, 0.08)]);
  const span = between(random, 0.5, 2);
  return strike('crackle', [], Array.from({ length: 6 + Math.floor(random() * 15) }, () => burst(span * random(), between(random, 3000, 6000), 3000, 1, between(random, 0.4, 1), 0.001, 0, between(random, 0.01, 0.03))));
}

/** How many takes of each the kit keeps making: enough that none is known again. */
const WOOD_TAKES = 9;

/**
 * Wood moving in the wind, or dry leaves (plants.ts): one of the few trees of `planet` that creak, each in its own voice;
 * leaves the way the wind blows (`way`).
 */
export function woodStrike(kind: WoodEvent['of'], planet: number, way: -1 | 1, random: () => number): Strike {
  const seed = 1 + Math.floor(WOOD_TAKES * random());
  const event: WoodEvent = kind === 'litter' ? { of: kind, seed, way } : { of: kind, seed, tree: (planet % 100_000) * 4 + (seed % 4) };
  const pace = between(random, 0.92, 1.08);
  return { kind, partials: [], bursts: [], length: WOOD_SECONDS[kind] / pace + 0.3, trim: STRIKE_TRIM[kind], made: event, pace };
}

/** What a violent storm does (tempest.ts): one of a few takes, a shade slower or faster each time; what is torn loose (`on`) goes the wind's `way`. */
export function tempestStrike(kind: TempestEvent['of'], random: () => number, on: 'stone' | 'wood' = 'stone', way: -1 | 1 = 1): Strike {
  // (The great squalls' are long: fewer of them kept.)
  const seed = 1 + Math.floor((kind === 'onslaught' ? 3 : TEMPEST_TAKES) * random());
  const pace = between(random, 0.88, 1.12);
  return { kind, partials: [], bursts: [], length: TEMPEST_SECONDS[kind] / pace + 0.3, trim: STRIKE_TRIM[kind], made: kind === 'debris' ? { of: kind, seed, on, way } : kind === 'slam' || kind === 'onslaught' ? { of: kind, seed, way } : { of: kind, seed }, pace };
}

/** A cave's event (caves.ts): one of a few takes, or a drip point's own drop (`point`), a shade higher or lower each time. */
export function caveStrike(kind: CaveEvent['of'], random: () => number, point = 1 + Math.floor(12 * random())): Strike {
  const pace = kind === 'drop' ? between(random, 0.97, 1.03) : between(random, 0.9, 1.1);
  return { kind, partials: [], bursts: [], length: CAVE_SECONDS[kind] / pace + 0.3, trim: STRIKE_TRIM[kind], made: { of: kind, seed: point }, pace };
}

/** Snow sliding off a branch: its soft thump on the snow below and the powder's hiss. */
export function snowStrike(random: () => number): Strike {
  return strike('snow', [], [burst(0, 150, 100, 0.6, 1, 0.01, 0.05, 0.25), burst(0.02, between(random, 2500, 3500), 2500, 0.5, 0.3, 0.05, 0.3, 0.8)]);
}

// ------------------------------------------------------------------------------------------ features

/**
 * What a planet's water and ground do, under the open sky, under the sea and underground: textures (`level` at their
 * fullest, `wet` their share of the place's echo: a cave's drips mostly echo) and the events' figures by seed. A moon
 * its giant's tides knead (shared tidalHeat) erupts oftener (its geysers and volcanoes up to three times as often)
 * and shudders now and then (`tremors`). Under the sea: the water's drone and swell (`sea`), its bubbles, a reef's
 * shrimp, the kelp's creak. Underground: each cave's own water (none, a lone drop, drips, a far stream), pebbles and
 * grit falling, a draught in its passages, a crystal cave's drips ringing its crystals, a magma cave's lava
 * and steam, a shaft's or a moulin's breath (the air moaning in its mouth, the rain outside muffled through it), an
 * ice cave's creaks and groans and meltwater, a moulin's falling water, a fumarole's steam. Under a strong aurora
 * (`aurora`: where the planet has one, in the open air), its crackles and claps.
 */
export type Feature =
  | { kind: 'texture'; texture: Texture; level: number; wet?: number; /** Only as it rains outside (a dry cave's shaft). */ rain?: true; /** Frozen in the cold, as any surface water (an ice cave's meltwater not fed from below). */ melts?: true }
  /** Lone drip points: each a drop every `period` s, from its place, always about the same. */
  | { kind: 'drops'; points: { seed: number; period: number; pan: number }[] }
  /** What falls or cracks in a cave now and then (caves.ts). */
  | { kind: 'cave'; events: readonly Exclude<CaveEvent['of'], 'drop'>[] }
  /** The air moving in a closed cave's passages, hardly heard. */
  | { kind: 'draught'; pitches: number[] }
  | { kind: 'sea'; depth: number; period: number }
  | { kind: 'kelp'; seed: number }
  | { kind: 'steam'; level: number }
  | { kind: 'falls'; /** Fed from under the ice, running all year; else frozen in the cold. */ fed: boolean }
  | { kind: 'breath'; pitches: number[] }
  | { kind: 'crystalDrips'; seed: number; perMinute: number }
  | { kind: 'tremors'; seed: number; perHour: number }
  | { kind: 'aurora'; seed: number }
  /** The sea breaking on the shore; in a 3D world as far as its shore is (m, the 2D game's beach: some 40) and from its side (-1 left to 1 right). */
  | { kind: 'surf'; seed: number; period: number; cliffs: boolean; far?: number; side?: number }
  | { kind: 'geysers'; seed: number; geysers: { interval: number; distance: number; pan: number }[] }
  | { kind: 'eruptions'; seed: number; interval: number; distance: [number, number] }
  | { kind: 'ice'; seed: number; sea: boolean; rate?: number }
  | { kind: 'shards'; seed: number }
  | { kind: 'glass'; seed: number }
  | { kind: 'tones'; pitches: number[]; q: number }
  | { kind: 'snowfall'; seed: number }
  /** What its trees do in the wind now and then: trunks creaking, branches knocking, dead fronds, dry leaves on the ground. */
  | { kind: 'wood'; events: readonly WoodEvent['of'][] };

export function featuresOf(env: Environment, seed: number, variant: Variant): Feature[] {
  const random = seededRandom(seed, 603);
  const own = () => Math.floor(random() * 2 ** 31);
  const heat = tidalHeat(env, seed);
  const often = 1 + 2 * heat;
  const texture = (id: TextureId, level: number, wet?: number): Feature => ({ kind: 'texture', texture: textureOf(id, own()), level, ...(wet === undefined ? {} : { wet }) });
  const breath = (): Feature => {
    const low = between(random, 40, 70);
    return { kind: 'breath', pitches: [Math.round(low), Math.round(low * between(random, 1.3, 1.6))] };
  };
  const draught = (r: () => number): Feature => {
    const low = between(r, 85, 170);
    return { kind: 'draught', pitches: [Math.round(low), Math.round(low * between(r, 1.35, 1.9))] };
  };
  const out: Feature[] = [];
  // Every world its giant's tides knead hard enough shudders now and then (two to twelve times an hour).
  const tremors: Feature | null = heat >= 0.3 ? { kind: 'tremors', seed: own(), perHour: Math.round(2 + 10 * heat) } : null;
  switch (env.biome) {
    case 'undersea': {
      const depth = variant === 'abyss' ? 1500 : variant === 'kelp' ? 20 : 8;
      out.push({ kind: 'sea', depth, period: Math.round(between(random, 8, 14) * 10) / 10 });
      // (None in the deep: nothing there lets any go.)
      const bubbles = texture('seaBubbles', variant === 'kelp' ? 0.055 : 0.07);
      if (variant !== 'abyss') out.push(bubbles);
      if (variant === 'coral') out.push(texture('snaps', 0.05));
      if (variant === 'kelp') out.push(texture('snaps', 0.02), { kind: 'kelp', seed: own() });
      break;
    }
    case 'cavern': {
      // Each its own water (caves.ts caveWater): not every cave drips.
      const water = caveWater(env, seed, variant);
      const r = seededRandom(seed, 609);
      const drips = texture('drips', variant === 'dark' ? 0.055 : 0.095, 1);
      if (water === 'wet' || (water === 'stream' && r() < 0.5)) out.push(drips);
      else if (water === 'damp' && variant !== 'magma') out.push({ kind: 'drops', points: Array.from({ length: 1 + Math.floor(2.4 * r()) }, () => ({ seed: 100 + Math.floor(r() * 2 ** 20), period: Math.round(between(r, 4, 17) * 10) / 10, pan: Math.round(between(r, -0.8, 0.8) * 100) / 100 })) });
      else if (water === 'dry' && variant === 'shaft') out.push({ ...drips, rain: true } as Feature);
      if (water === 'stream') out.push({ kind: 'texture', texture: textureOf('stream', Math.floor(r() * 2 ** 31)), level: between(r, 0.016, 0.045), wet: 1 });
      // (A dry one's crystals ring only as one settles or a splinter falls.)
      if (variant === 'crystals') out.push({ kind: 'crystalDrips', seed: own(), perMinute: water === 'dry' ? 0.3 : water === 'damp' ? 1 : 2 });
      if (variant === 'magma') out.push(texture('lava', 0.06, 0.6), { kind: 'steam', level: 0.04 });
      if (variant === 'shaft') out.push(breath());
      else if (variant !== 'magma' && (water === 'dry' || r() < 0.3)) out.push(draught(r));
      out.push({ kind: 'cave', events: variant === 'magma' ? (water === 'damp' ? ['spall', 'sizzle', 'stone'] : ['spall', 'stone']) : ['stone'] });
      break;
    }
    case 'icecave': {
      // A fumarole's heat keeps its meltwater running, as does the ground's under some others; the rest freeze in the cold.
      const r = seededRandom(seed, 609);
      const fed = variant === 'fumarole' || r() < 0.45;
      const trickle = texture('trickle', variant === 'fumarole' ? 0.033 : 0.02, 0.8);
      if (variant !== 'gloom') out.push(fed ? trickle : ({ ...trickle, melts: true } as Feature));
      out.push({ kind: 'ice', seed: own(), sea: false, rate: variant === 'gloom' ? 0.15 : 0.35 });
      if (variant === 'moulin') out.push({ kind: 'falls', fed }, breath());
      // (Where its water freezes, the air moving is what is left.)
      else if (variant !== 'fumarole' && (!fed || variant === 'gloom' || r() < 0.3)) out.push(draught(r));
      if (variant === 'fumarole') out.push({ kind: 'steam', level: 0.06 });
      else out.push({ kind: 'cave', events: ['frost'] });
      break;
    }
    case 'beach':
      out.push({ kind: 'surf', seed: own(), period: Math.round(between(random, 7, 14) * 10) / 10, cliffs: variant === 'cliffs' });
      break;
    case 'swamp':
      out.push(texture('lapping', 0.04), texture('bubbles', 0.05));
      if (variant === 'mangrove') out.push(texture('shrimp', 0.08));
      break;
    case 'lantern':
      out.push(texture('lapping', 0.05), texture('bubbles', variant === 'grove' ? 0.03 : 0.05));
      break;
    case 'heath':
      if (variant === 'bog') out.push(texture('lapping', 0.02), texture('bubbles', 0.04));
      break;
    case 'tundra':
      if (variant === 'lakes') out.push(texture('lapping', 0.04));
      break;
    case 'saltflat':
      out.push(variant === 'mirror' ? texture('lapping', 0.015) : texture('crust', 0.12));
      break;
    case 'forest':
    case 'taiga':
      out.push({ kind: 'snowfall', seed: own() });
      break;
    case 'geothermal':
      out.push(texture('springs', 0.07));
      if (variant === 'geysers')
        out.push({
          kind: 'geysers',
          seed: own(),
          geysers: Array.from({ length: 1 + Math.floor(random() * 3) }, () => ({ interval: Math.round(between(random, 4, 15) / often), distance: Math.round(between(random, 80, 400)), pan: Math.round(between(random, -0.8, 0.8) * 100) / 100 })),
        });
      break;
    case 'volcanic':
      if (variant === 'lava') out.push(texture('lava', 0.1), { kind: 'eruptions', seed: own(), interval: Math.max(5, Math.round(between(random, 15, 40) / often)), distance: [6, 25] });
      else out.push({ kind: 'eruptions', seed: own(), interval: Math.max(2, Math.round(between(random, 3, 10) / often)), distance: [4, 18] });
      break;
    case 'ice':
      out.push({ kind: 'ice', seed: own(), sea: variant === 'pack' });
      break;
    case 'crystal':
      out.push(variant === 'glass' ? { kind: 'glass', seed: own() } : { kind: 'shards', seed: own() });
      break;
    case 'rocky':
      if (variant === 'pillars') {
        const base = between(random, 70, 160);
        out.push({ kind: 'tones', pitches: [1, between(random, 1.2, 1.35), between(random, 1.45, 1.7)].map((k) => Math.round(base * k)), q: 6 });
      }
      break;
  }
  if (tremors) out.push(tremors);
  const wood = woodOf(env.biome, variant);
  if (wood.length > 0) out.push({ kind: 'wood', events: wood });
  // The aurora where the planet has one (a field of its own, or its giant's), in the open air with air enough to
  // carry a sound (the scene's own rule: lib/scene.ts).
  const realm = env.biome === 'undersea' || env.biome === 'cavern' || env.biome === 'icecave';
  if (!realm && env.atmosphere.pressure > 0.05 && (planetGiant(seed, env) !== null || planetBody(env, seed).oval !== null)) out.push({ kind: 'aurora', seed: own() });
  return out;
}

/** What a planet's trees and dead leaves do in the wind (woodStrike): trunks and branches where there are tall trees, litter where leaves fall dry. */
function woodOf(biome: Environment['biome'], variant: Variant): readonly WoodEvent['of'][] {
  switch (biome) {
    case 'forest':
      return variant === 'autumn' || variant === 'winter' ? ['timber', 'branch', 'litter'] : ['timber', 'branch'];
    case 'taiga':
      return ['timber', 'branch'];
    case 'swamp':
      return variant === 'mangrove' ? ['branch'] : ['timber', 'branch'];
    case 'jungle':
      return ['timber', 'branch', 'deadFrond'];
    case 'beach':
      return variant === 'tropical' ? ['deadFrond'] : [];
    case 'mediterranean':
      return ['timber', 'litter'];
    case 'savanna':
      return variant === 'dry' ? ['branch', 'litter'] : ['branch'];
    default:
      return [];
  }
}

// ------------------------------------------------------------------------------------------ when

/**
 * The moment to the ground: the sun's height and way, the warmth, the wind (m/s), the snow lying, the rain, how wet the ground is, the
 * aurora over the gate (0 to 1: its strength, how near overhead, at night, under a clear sky: score.ts auroraAt).
 */
export type GroundMoment = { sun: number; rising: boolean | null; temperature: number; wind: number; snowCover: number; rain: number; wet: number; aurora: number };

/**
 * How loud a texture is now against its fullest: water laps more in the wind and not at all frozen; marsh gas rises
 * more in the warmth; a salt crust crackles as it heats in the morning and cools at dusk; the rest steadily.
 */
export function textureLevel(id: TextureId, m: GroundMoment): number {
  const liquid = ramp(m.temperature, -3, 1);
  switch (id) {
    case 'lapping':
      return liquid * (0.35 + 0.65 * ramp(m.wind, 1, 10));
    case 'bubbles':
      return liquid * (0.5 + 0.5 * ramp(m.temperature, 0, 25));
    case 'crust':
      return Math.max(m.rising === false ? 0 : bell(m.sun, 10, 14), m.rising === true ? 0 : bell(m.sun, 3, 12), 0.15 * ramp(m.sun, 0, 30));
    case 'shrimp':
      return liquid * (m.sun < -6 ? 1 : 0.75);
    case 'drips':
      // More in a wet spell: the rain outside seeping through.
      return 0.6 + 0.4 * clamp01(2 * m.rain);
    case 'trickle':
      return 0.5 + 0.5 * ramp(m.temperature, -15, 2);
    default:
      return 1;
  }
}

/**
 * How many of a kind of event a minute now: the ice cracks and groans more as it warms (in the day's warmth, near
 * thawing), a frozen sea booms and creaks, and sings on cold still nights; crystal shards ring only in a strong wind;
 * the glass plain ticks as it cools at dusk and warms at dawn; snow slides off the branches as it lies on them, more
 * in the wind and as it thaws; trunks creak and branches knock from a fresh wind up; dry leaves scuttle in any breeze,
 * not when the rain or the snow holds them down.
 */
export function eventsPerMinute(kind: WoodEvent['of'] | Exclude<CaveEvent['of'], 'drop'> | 'crack' | 'groan' | 'iceBoom' | 'ping' | 'creak' | 'chime' | 'tick' | 'snow' | 'crackle' | 'clap', m: GroundMoment): number {
  const day = ramp(m.sun, -6, 10);
  const warming = ramp(m.temperature, -25, 0) * (0.4 + 0.6 * day);
  switch (kind) {
    case 'crack':
      return 0.5 + 4 * warming;
    case 'groan':
      return 0.3 + 1.5 * warming;
    case 'iceBoom':
      return 0.6 + 1.5 * ramp(-m.temperature, 5, 25);
    case 'creak':
      return 1 + 2 * ramp(m.wind, 3, 15);
    case 'ping':
      // Thin ice sings on cold still nights.
      return 24 * (1 - ramp(m.sun, -8, -2)) * ramp(-m.temperature, 5, 15) * (1 - ramp(m.wind, 2, 6));
    case 'chime':
      return 20 * ramp(m.wind, 8, 18) ** 2;
    case 'tick':
      return 30 * Math.max(bell(m.sun, 0, 8), 0);
    case 'snow':
      return 3 * clamp01(m.snowCover) * (0.3 + ramp(m.wind, 3, 12) + 0.5 * ramp(m.temperature, -3, 2));
    case 'stone':
      return 0.5;
    case 'spall':
      return 1.2;
    case 'sizzle':
      return 2;
    case 'frost':
      // Only where it stays dry and cold enough to grow.
      return 1.1 * ramp(-m.temperature, 3, 10);
    case 'timber':
      return 9 * ramp(m.wind, 5, 20);
    case 'branch':
      return 10 * ramp(m.wind, 6, 22);
    case 'deadFrond':
      return 10 * ramp(m.wind, 4, 16);
    case 'litter':
      return 14 * ramp(m.wind, 2.5, 10) * (1 - clamp01(2 * Math.max(m.wet, m.rain))) * (1 - clamp01(2 * m.snowCover));
    case 'crackle':
      // Rare and faint, only under a strong aurora: never in a quiet night.
      return 1.2 * ramp(m.aurora, 0.35, 0.9);
    case 'clap':
      return 0.4 * ramp(m.aurora, 0.45, 0.95);
  }
}
