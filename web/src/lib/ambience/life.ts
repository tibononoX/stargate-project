// The planets' life to the ear (docs/SOUND_PLAN.md, phase 2): which creatures a planet has, by its seed, biome and look
// (only where its life is complex: shared planetBody), what each sings, and when. Pure, tested (test/ambienceLife.test.ts).
//
// Two kinds of creature: a singer, whose phrases are heard one by one (a bird, a far animal, some alien calls: hits),
// and a chorus, whose many individuals together make a steady sound (crickets, cicadas, grasshoppers, frogs, an alien
// chorus: a bed, rendered once per planet by creatures.ts). Each species' song and call come from its own seed: two
// forests never sound alike, a planet always like itself. Earth-like biomes get birds, insects, frogs and far animals
// (generic, made from their seeds, none of Earth's own species); the five alien biomes voices of their own, made the
// ways real life makes sound (stridulation, resonating chambers, gas bladders, wind through structures) with pitches,
// rhythms and intervals no Earth animal has.
//
// When they sing (`activity`): the day's birds most at dawn (the dawn chorus, as the sun nears the horizon), a little
// at dusk, little at midday, not at night; the night's own (owls' hoots, nightjars' churr) then; insects in the warmth
// (none below about 10 °C), crickets at night faster the warmer it is (Dolbear's law), cicadas in the day's heat;
// frogs at night, in spring and after rain; all by the season (spring's song, summer's insects, an almost silent
// winter; the savanna's rainy season), hushed by rain, a strong wind, snow.
import { ALIEN_BIOMES, planetBody, seededRandom, type Biome, type Environment, type Season, type Variant } from '@stargate/shared';

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const ramp = (v: number, lo: number, hi: number) => clamp01((v - lo) / (hi - lo));
const bell = (v: number, mid: number, half: number) => Math.max(0, 1 - ((v - mid) / half) ** 2);
const between = (random: () => number, lo: number, hi: number) => lo + (hi - lo) * random();

// ------------------------------------------------------------------------------------------ songs

/** A note of a phrase: when in it (s), how long, its pitch from and to (Hz; for noise, its band's middle), how loud (0 to 1). */
export type Note = { at: number; length: number; from: number; to: number; level: number };

/**
 * A phrase as it is sung: its notes and their voice: a pure tone (`sine`: a whistle), a softer one with a few
 * harmonics (`triangle`: a coo, a hoot), a throat's or a reed's (`sawtooth` or `square` through a resonance at `band`
 * with its sharpness `q`: a caw, a gull's cry, a roar; a slow one, a train of clicks ringing at `band`: a creak, a
 * rattle), or a breath of noise (`noise`, its band at each note's pitch: a puff, a sigh, a scrape). `vibrato`: its
 * pitch wavering (rate Hz, depth a share of it); `tremolo`: its loudness throbbing (a nightjar's churr).
 */
export type Song = {
  notes: Note[];
  length: number;
  wave: 'sine' | 'triangle' | 'sawtooth' | 'square' | 'noise';
  band?: number;
  q?: number;
  vibrato?: { rate: number; depth: number };
  tremolo?: { rate: number; depth: number };
  /** Its kind's trim (dB, SONG_TRIM): every kind about as loud at the same level. */
  trim?: number;
};

/**
 * The kinds of song. Birds: a whistle (a few pure notes, sliding), a trill (one note repeated fast), a warble (a quick
 * tumble of notes), chirps (short falling notes in a series), a coo (a few low soft notes), a caw (harsh). The night's
 * birds: a hoot, a churr. The shore's: a cry (a gull's), a pipe (a wader's). Far animals: a howl, a roar, a whoop, a
 * bugle, a bellow. The alien ones: a creak (a floater's tether), a rattle (a lichen barren's), clicks (the spire
 * builders'), a puff (spores), a sigh (a floater venting), a scrape (the spire builders').
 */
export type SongKind =
  | 'whistle' | 'trill' | 'warble' | 'chirps' | 'coo' | 'caw' | 'hoot' | 'churr' | 'cry' | 'pipe'
  | 'howl' | 'roar' | 'whoop' | 'bugle' | 'bellow'
  | 'creak' | 'rattle' | 'clicks' | 'puff' | 'sigh' | 'scrape'
  | 'grunt' | 'knock' | 'moan';

/** The pitch each kind of song sits at (Hz: a species' own somewhere in it), and how loud it is at 15 m (the game's scale). */
export const SONGS: Record<SongKind, { pitch: [number, number]; level: number; rate: [number, number]; far?: boolean }> = {
  whistle: { pitch: [1700, 4000], level: 0.12, rate: [4, 8] },
  trill: { pitch: [3000, 6500], level: 0.1, rate: [4, 8] },
  warble: { pitch: [2400, 4800], level: 0.09, rate: [3, 6] },
  chirps: { pitch: [3200, 5600], level: 0.08, rate: [6, 11] },
  coo: { pitch: [380, 700], level: 0.08, rate: [2, 4] },
  caw: { pitch: [480, 900], level: 0.14, rate: [1, 3] },
  hoot: { pitch: [300, 560], level: 0.11, rate: [1.5, 3] },
  churr: { pitch: [800, 1300], level: 0.07, rate: [1, 2] },
  cry: { pitch: [700, 1100], level: 0.14, rate: [2, 5] },
  pipe: { pitch: [2100, 3200], level: 0.09, rate: [3, 6] },
  howl: { pitch: [330, 520], level: 1, rate: [0.5, 1.2], far: true },
  roar: { pitch: [110, 220], level: 1.2, rate: [0.4, 1], far: true },
  whoop: { pitch: [280, 420], level: 0.9, rate: [0.5, 1.2], far: true },
  bugle: { pitch: [700, 1400], level: 0.9, rate: [0.4, 1], far: true },
  bellow: { pitch: [55, 110], level: 1.1, rate: [0.3, 0.8], far: true },
  creak: { pitch: [14, 30], level: 0.08, rate: [2, 5] },
  rattle: { pitch: [35, 70], level: 0.07, rate: [2, 4] },
  clicks: { pitch: [5, 12], level: 0.08, rate: [3, 6] },
  puff: { pitch: [500, 1100], level: 0.06, rate: [1, 3] },
  sigh: { pitch: [350, 700], level: 0.07, rate: [1, 2.5] },
  scrape: { pitch: [1800, 4200], level: 0.05, rate: [1, 3] },
  // Under the sea (heard through the water: farther than in air): a reef fish's grunts (pulses of its swim bladder,
  // tens a second, ringing low), knocks, and from the deep, something large's long low moan.
  grunt: { pitch: [20, 60], level: 0.09, rate: [2, 5] },
  knock: { pitch: [6, 14], level: 0.07, rate: [2, 5] },
  moan: { pitch: [35, 110], level: 0.9, rate: [0.2, 0.6], far: true },
};

/**
 * Each kind's trim (dB): measured offline in the browser (2026-12-06), every kind's phrase at level 1 to about -16 dB
 * RMS where it sounds in each ear (-14 before the centre's 3 dB), as every voice: short notes' attacks and releases,
 * a churr's throb, slow clicks' silences and noise's breadth make them differ.
 */
export const SONG_TRIM: Record<SongKind, number> = {
  whistle: 2.8, trill: 4.1, warble: 4.4, chirps: 3.3, coo: 2.3, caw: 3.5, hoot: 1.6, churr: 5, cry: -1.4, pipe: 3.1,
  howl: 2, roar: 3.7, whoop: 1.5, bugle: 3.2, bellow: 1.8, creak: 8.8, rattle: 4.2, clicks: 6, puff: -4.3, sigh: 0, scrape: -6.1,
  grunt: -5.4, knock: 2.6, moan: 0.9,
};

/**
 * A species' phrase: `version` one of its songs (a species has a few), the same notes every time it sings it;
 * `random`, this rendition's own small differences (a shade higher or lower, a little faster or slower, a trill a
 * note longer or shorter), as a bird never sings a song quite the same twice.
 */
export function songOf(singer: Pick<Singer, 'kind' | 'seed' | 'pitch'>, version: number, random: () => number): Song {
  return { ...shapeOf(singer, version, random), trim: SONG_TRIM[singer.kind] };
}

function shapeOf(singer: Pick<Singer, 'kind' | 'seed' | 'pitch'>, version: number, random: () => number): Song {
  const r = seededRandom(singer.seed, 31 + version);
  const pitch = singer.pitch * 2 ** ((random() - 0.5) * 0.08);
  const pace = 1 + (random() - 0.5) * 0.12;
  const notes: Note[] = [];
  let t = 0;
  const note = (length: number, from: number, to: number, level = 1, gap = 0) => {
    notes.push({ at: t, length: length * pace, from, to, level });
    t += (length + gap) * pace;
  };
  switch (singer.kind) {
    case 'whistle': {
      const n = 2 + Math.floor(r() * 4);
      for (let i = 0; i < n; i++) {
        const from = pitch * 2 ** (r() * 0.8 - 0.4);
        note(between(r, 0.12, 0.42), from, from * 2 ** ((r() - 0.5) * 0.6), 0.7 + 0.3 * r(), between(r, 0.04, 0.14));
      }
      break;
    }
    case 'trill': {
      const rate = between(r, 10, 22);
      const n = Math.max(5, 8 + Math.floor(r() * 16) + Math.round((random() - 0.5) * 3));
      const fall = 1 - 0.15 * r();
      if (r() < 0.4) note(between(r, 0.15, 0.3), pitch * 0.8, pitch * 0.9, 0.8, 0.05);
      for (let i = 0; i < n; i++) {
        const p = pitch * fall ** (i / n);
        note(0.6 / rate, p * 1.15, p * 0.85, 0.85, 0.4 / rate);
      }
      break;
    }
    case 'warble': {
      const n = 10 + Math.floor(r() * 13);
      for (let i = 0; i < n; i++) {
        const from = pitch * between(r, 0.7, 1.6);
        note(between(r, 0.04, 0.12), from, from * 2 ** ((r() - 0.5) * 0.4), 0.6 + 0.4 * r(), between(r, 0.01, 0.04));
      }
      break;
    }
    case 'chirps': {
      const n = 3 + Math.floor(r() * 6);
      for (let i = 0; i < n; i++) note(between(r, 0.05, 0.09), pitch * 1.5, pitch * 0.7, 0.9, between(r, 0.08, 0.2));
      break;
    }
    case 'coo': {
      const n = 2 + Math.floor(r() * 4);
      for (let i = 0; i < n; i++) note(between(r, 0.25, 0.6), pitch, pitch * between(r, 0.95, 1.1), i === 0 ? 0.7 : 1, between(r, 0.15, 0.4));
      break;
    }
    case 'caw': {
      const n = 1 + Math.floor(r() * 4);
      for (let i = 0; i < n; i++) note(between(r, 0.25, 0.4), pitch * 1.1, pitch * 0.9, 1, between(r, 0.2, 0.35));
      return { notes, length: t, wave: 'sawtooth', band: 1400 + 600 * r(), q: 2 };
    }
    case 'hoot': {
      const n = 2 + Math.floor(r() * 4);
      for (let i = 0; i < n; i++) note(i === 0 ? between(r, 0.4, 0.7) : between(r, 0.3, 0.5), pitch * 1.05, pitch * 0.97, i === 0 ? 1 : 0.8, between(r, 0.25, 0.8));
      return { notes, length: t, wave: 'triangle', band: pitch * 3, q: 0.7 };
    }
    case 'churr': {
      note(between(r, 2.5, 4.5), pitch, pitch * between(r, 0.95, 1.05), 1);
      return { notes, length: t, wave: 'sine', tremolo: { rate: between(r, 25, 40), depth: 0.9 }, vibrato: { rate: between(r, 0.5, 1.5), depth: 0.04 } };
    }
    case 'cry': {
      const n = 1 + Math.floor(r() * 4);
      for (let i = 0; i < n; i++) {
        note(between(r, 0.08, 0.14), pitch * 0.9, pitch * 1.3, 0.8);
        note(between(r, 0.25, 0.45), pitch * 1.3, pitch * 0.8, 1, between(r, 0.15, 0.3));
      }
      return { notes, length: t, wave: 'sawtooth', band: 1100 + 500 * r(), q: 1.5 };
    }
    case 'pipe': {
      const n = 2 + Math.floor(r() * 5);
      for (let i = 0; i < n; i++) note(between(r, 0.08, 0.15), pitch * 1.05, pitch * 0.95, 0.9, between(r, 0.06, 0.14));
      break;
    }
    case 'howl': {
      // Rising to its note, held, falling away: a long breath, its pitch wavering.
      const top = pitch * between(r, 1.3, 1.7);
      note(between(r, 0.4, 0.8), pitch, top, 0.8);
      note(between(r, 1.2, 2.4), top, top * between(r, 0.92, 1.02), 1);
      note(between(r, 0.6, 1.2), top, pitch * 0.8, 0.7);
      return { notes, length: t, wave: 'triangle', band: top * 2.5, q: 0.7, vibrato: { rate: between(r, 4, 6), depth: 0.012 } };
    }
    case 'roar': {
      // A deep roar and the grunts after it, each lower and shorter.
      note(between(r, 1, 1.8), pitch * 1.2, pitch, 1, 0.3);
      const n = 3 + Math.floor(r() * 5);
      for (let i = 0; i < n; i++) note(between(r, 0.35, 0.55) * 0.92 ** i, pitch * 0.95, pitch * 0.8, 0.9 * 0.9 ** i, between(r, 0.25, 0.45));
      return { notes, length: t, wave: 'sawtooth', band: pitch * 3.5, q: 1.2 };
    }
    case 'whoop': {
      const n = 2 + Math.floor(r() * 4);
      for (let i = 0; i < n; i++) note(between(r, 0.6, 1), pitch, pitch * between(r, 2, 2.8), 0.9, between(r, 0.4, 0.9));
      return { notes, length: t, wave: 'triangle', band: pitch * 6, q: 0.7 };
    }
    case 'bugle': {
      note(between(r, 0.3, 0.5), pitch * 0.6, pitch, 0.7);
      note(between(r, 0.8, 1.6), pitch, pitch * between(r, 1.05, 1.25), 1);
      note(between(r, 0.3, 0.6), pitch, pitch * 0.5, 0.6);
      return { notes, length: t, wave: 'sine', vibrato: { rate: between(r, 5, 8), depth: 0.02 } };
    }
    case 'bellow': {
      const n = 1 + Math.floor(r() * 3);
      for (let i = 0; i < n; i++) note(between(r, 0.8, 1.5), pitch * 1.05, pitch * 0.95, 1, between(r, 0.4, 0.8));
      return { notes, length: t, wave: 'sawtooth', band: pitch * 4, q: 1 };
    }
    case 'creak': {
      note(between(r, 0.5, 1.4), pitch, pitch * between(r, 0.6, 1.6), 1);
      return { notes, length: t, wave: 'sawtooth', band: between(r, 300, 800), q: 12 };
    }
    case 'rattle': {
      note(between(r, 0.4, 1), pitch, pitch * 0.8, 1);
      return { notes, length: t, wave: 'square', band: between(r, 2500, 4500), q: 8 };
    }
    case 'clicks': {
      const n = 1 + Math.floor(r() * 3);
      for (let i = 0; i < n; i++) note(between(r, 0.3, 0.8), pitch, pitch * between(r, 0.8, 1.3), 1, between(r, 0.2, 0.6));
      return { notes, length: t, wave: 'square', band: between(r, 1800, 3600), q: 10 };
    }
    case 'puff':
      note(between(r, 0.2, 0.5), pitch, pitch * 0.6, 1);
      return { notes, length: t, wave: 'noise', q: 1.2 };
    case 'sigh':
      note(between(r, 0.8, 2), pitch * 1.4, pitch * 0.6, 1);
      return { notes, length: t, wave: 'noise', q: 2.5 };
    case 'scrape': {
      const n = 1 + Math.floor(r() * 3);
      for (let i = 0; i < n; i++) note(between(r, 0.2, 0.6), pitch, pitch * between(r, 0.8, 1.2), 1, between(r, 0.1, 0.3));
      return { notes, length: t, wave: 'noise', q: 4 };
    }
    case 'grunt': {
      // Its swim bladder drummed: a few pulse trains (`pitch` pulses a second) ringing low.
      const n = 1 + Math.floor(r() * 4);
      for (let i = 0; i < n; i++) note(between(r, 0.15, 0.5), pitch, pitch * between(r, 0.85, 1.1), 1, between(r, 0.08, 0.25));
      return { notes, length: t, wave: 'square', band: between(r, 150, 400), q: 3 };
    }
    case 'knock': {
      const n = 2 + Math.floor(r() * 5);
      for (let i = 0; i < n; i++) note(between(r, 0.1, 0.25), pitch, pitch, 1, between(r, 0.05, 0.2));
      return { notes, length: t, wave: 'square', band: between(r, 600, 1200), q: 6 };
    }
    case 'moan': {
      // A long low call rising and falling, wavering, from far off in the deep.
      const top = pitch * between(r, 1.3, 2);
      note(between(r, 1.5, 3), pitch, top, 0.8);
      note(between(r, 1.5, 3.5), top, pitch * between(r, 0.8, 1.1), 1);
      return { notes, length: t, wave: 'triangle', band: top * 3, q: 0.7, vibrato: { rate: between(r, 0.5, 1.5), depth: 0.02 } };
    }
  }
  return { notes, length: t, wave: singer.kind === 'chirps' ? 'triangle' : 'sine' };
}

// ------------------------------------------------------------------------------------------ species

/**
 * When a creature is about (the time of day's part of `activity`): the day's (`dawn`: its chorus at sunrise, a
 * little at dusk, little at midday), by day (`day`), in the day's heat (`heat`), at dusk and through the night
 * (`dusk`), at night (`night`), whatever the hour (`always`), or as the wind blows (`wind`: a tether's creak).
 */
export type Active = 'dawn' | 'day' | 'heat' | 'dusk' | 'night' | 'always' | 'wind';
/**
 * What a creature is, for the season's, the warmth's and the weather's say; `still` one where none reach (under the
 * sea, underground: the same through the day and the year).
 */
export type Class = 'bird' | 'insect' | 'frog' | 'beast' | 'alien' | 'still';

/** One of a singer's individuals: where it is (pan, -1 left to 1 right) and how far (m). */
export type Individual = { pan: number; distance: number };

/** A species heard phrase by phrase. */
export type Singer = {
  id: string;
  kind: SongKind;
  class: Class;
  active: Active;
  /** Its own stream: its songs. */
  seed: number;
  /** Its songs' pitch (Hz; a song's notes about it). */
  pitch: number;
  /** How many songs it has (`songOf`'s versions). */
  songs: number;
  /** Its phrases a minute, each individual, at its most active. */
  rate: number;
  /** How loud at 15 m (the game's scale). */
  level: number;
  individuals: Individual[];
};

/**
 * A chorus's call (creatures.ts renders it): each individual calls every `period` s, a call `pulses` pulses at
 * `pulseRate` a second, each a pure tone gliding from `f` to `to` (`tone`), a ring at `f` dying away (`ring`, sharper
 * the higher `q`: a click, a croak's pulse, a cicada's tymbal), or a burst of noise in a band at `f` (`noise`, its
 * width `f / q`: a katydid's rasp, a grasshopper's scrape). `alternate`: every other pulse that much higher (a glassy
 * two-note trill); `swell`: each call rising and falling (a cicada's song), 0 none.
 */
export type Call = {
  pulse: { kind: 'tone' | 'ring' | 'noise'; f: number; to: number; length: number; q: number };
  pulses: number;
  pulseRate: number;
  period: number;
  alternate: number;
  swell: number;
};

export type ChorusKind = 'crickets' | 'katydids' | 'cicadas' | 'grasshoppers' | 'frogs' | 'clicks' | 'ticks' | 'glass';

/** A species heard together, many individuals at once: a bed (insects, frogs, an alien chorus). */
export type Chorus = {
  id: string;
  kind: ChorusKind;
  class: Class;
  active: Active;
  seed: number;
  call: Call;
  /** How many individuals sing in it. */
  individuals: number;
  /** How loud at its fullest (the game's scale). */
  level: number;
  /** Its calls speed with the warmth (Dolbear's law: crickets, katydids), or a little (frogs), or not. */
  warmth: 'dolbear' | 'some' | 'none';
};

/** The steady sounds of an alien world's life and structures: their figures (each its own voice: lifeVoices.ts). */
export type Drone =
  | { id: 'bees'; kind: 'bees'; class: Class; pitch: number }
  | { id: 'bladders'; kind: 'bladders'; class: Class; pitches: number[] }
  | { id: 'pipes'; kind: 'pipes'; class: Class; pitches: number[]; q: number }
  | { id: 'fronds'; kind: 'fronds'; class: Class; band: number };

/** A planet's life to the ear: its singers, its choruses, its drones, and how rich it is (0 to 1). */
export type Life = { singers: Singer[]; choruses: Chorus[]; drones: Drone[]; richness: number };

export const NO_LIFE: Life = { singers: [], choruses: [], drones: [], richness: 0 };

/** Each Earth-like biome's life: how many birds, their kinds, the night's, the insects', the frogs', the far animals' chances. */
type BiomeLife = {
  birds: [number, number];
  songs: SongKind[];
  night: [SongKind, number][];
  insects: [ChorusKind, number][];
  frogs: number;
  beasts: [SongKind, number][];
  bees: number;
};

const EARTHLY: Partial<Record<Biome, BiomeLife>> = {
  forest: { birds: [3, 6], songs: ['whistle', 'warble', 'trill', 'chirps', 'coo', 'caw'], night: [['hoot', 0.7]], insects: [['crickets', 0.7], ['cicadas', 0.3], ['grasshoppers', 0.15]], frogs: 0.4, beasts: [['bugle', 0.3], ['howl', 0.15]], bees: 0.3 },
  jungle: { birds: [4, 6], songs: ['whistle', 'warble', 'trill', 'chirps', 'caw', 'coo', 'whistle'], night: [['hoot', 0.6], ['churr', 0.3]], insects: [['crickets', 0.9], ['katydids', 0.7], ['cicadas', 0.9]], frogs: 1, beasts: [['roar', 0.6], ['whoop', 0.3]], bees: 0.1 },
  plains: { birds: [2, 4], songs: ['trill', 'warble', 'chirps', 'whistle'], night: [['churr', 0.3]], insects: [['grasshoppers', 0.9], ['crickets', 0.8]], frogs: 0.2, beasts: [['whoop', 0.15]], bees: 0.3 },
  swamp: { birds: [2, 4], songs: ['whistle', 'caw', 'trill', 'chirps'], night: [['hoot', 0.5]], insects: [['crickets', 0.8], ['cicadas', 0.5], ['katydids', 0.4]], frogs: 1, beasts: [['bellow', 0.4]], bees: 0 },
  beach: { birds: [1, 3], songs: ['cry', 'pipe', 'cry'], night: [], insects: [['crickets', 0.3]], frogs: 0, beasts: [], bees: 0 },
  savanna: { birds: [3, 5], songs: ['whistle', 'chirps', 'warble', 'coo', 'caw'], night: [['churr', 0.5], ['hoot', 0.3]], insects: [['cicadas', 0.8], ['crickets', 0.8], ['grasshoppers', 0.6]], frogs: 0.6, beasts: [['roar', 0.7], ['whoop', 0.6], ['bellow', 0.25]], bees: 0.2 },
  taiga: { birds: [2, 4], songs: ['whistle', 'trill', 'chirps', 'caw'], night: [['hoot', 0.8]], insects: [['crickets', 0.2]], frogs: 0.3, beasts: [['howl', 0.7], ['bugle', 0.4]], bees: 0.1 },
  tundra: { birds: [1, 3], songs: ['pipe', 'trill', 'whistle'], night: [['hoot', 0.3]], insects: [], frogs: 0.3, beasts: [['howl', 0.4]], bees: 0 },
  mediterranean: { birds: [2, 4], songs: ['warble', 'whistle', 'chirps', 'coo'], night: [['hoot', 0.4], ['churr', 0.3]], insects: [['cicadas', 1], ['crickets', 0.9], ['grasshoppers', 0.5]], frogs: 0.1, beasts: [], bees: 0.8 },
  heath: { birds: [2, 3], songs: ['trill', 'chirps', 'caw', 'pipe'], night: [['churr', 0.4]], insects: [['grasshoppers', 0.6], ['crickets', 0.4]], frogs: 0.2, beasts: [], bees: 0.6 },
  geothermal: { birds: [1, 3], songs: ['chirps', 'whistle', 'caw'], night: [], insects: [['crickets', 0.5]], frogs: 0.3, beasts: [], bees: 0.2 },
};

/** The frog choruses' calls a species may have. */
type FrogCall = 'peep' | 'croak' | 'trill' | 'bark';

/** A chorus's call from its kind and its own stream. */
export function callOf(kind: ChorusKind, random: () => number): Call {
  const r = random;
  switch (kind) {
    case 'crickets':
      // A chirp of 2 to 4 pure pulses at 3.5 to 5 kHz, one to two and a half a second at 20 °C; some kinds trill on and on.
      return r() < 0.3
        ? { pulse: { kind: 'tone', f: between(r, 2600, 3600), to: 0, length: 0.012, q: 0 }, pulses: 120, pulseRate: between(r, 40, 60), period: 3, alternate: 1, swell: 0 }
        : { pulse: { kind: 'tone', f: between(r, 3500, 5000), to: 0, length: between(r, 0.015, 0.025), q: 0 }, pulses: 2 + Math.floor(r() * 3), pulseRate: between(r, 28, 45), period: 1 / between(r, 1.2, 2.5), alternate: 1, swell: 0 };
    case 'katydids':
      return { pulse: { kind: 'noise', f: between(r, 6500, 10000), to: 0, length: between(r, 0.008, 0.015), q: 3 }, pulses: 2 + Math.floor(r() * 4), pulseRate: between(r, 12, 25), period: between(r, 0.9, 1.8), alternate: 1, swell: 0 };
    case 'cicadas':
      // A tymbal's clicks, hundreds a second, each ringing at 4 to 6.5 kHz, in a long swelling song.
      return { pulse: { kind: 'ring', f: between(r, 4000, 6500), to: 0, length: 0.004, q: 8 }, pulses: Math.round(between(r, 3, 6) * 250), pulseRate: between(r, 180, 320), period: between(r, 7, 12), alternate: 1, swell: 1 };
    case 'grasshoppers':
      return { pulse: { kind: 'noise', f: between(r, 6000, 11000), to: 0, length: 0.004, q: 2 }, pulses: 20 + Math.floor(r() * 40), pulseRate: between(r, 40, 80), period: between(r, 3, 6), alternate: 1, swell: 0.3 };
    case 'frogs': {
      const call: FrogCall = (['peep', 'croak', 'trill', 'bark'] as const)[Math.floor(r() * 4)]!;
      if (call === 'peep') {
        const f = between(r, 2400, 3200);
        return { pulse: { kind: 'tone', f, to: f * 1.15, length: between(r, 0.12, 0.2), q: 0 }, pulses: 1, pulseRate: 1, period: between(r, 0.8, 1.6), alternate: 1, swell: 0 };
      }
      if (call === 'croak') return { pulse: { kind: 'ring', f: between(r, 300, 900), to: 0, length: 0.03, q: 4 }, pulses: 6 + Math.floor(r() * 14), pulseRate: between(r, 60, 150), period: between(r, 1.5, 3), alternate: 1, swell: 0.2 };
      if (call === 'trill') return { pulse: { kind: 'ring', f: between(r, 1400, 2600), to: 0, length: 0.02, q: 6 }, pulses: 60 + Math.floor(r() * 90), pulseRate: between(r, 30, 50), period: between(r, 5, 9), alternate: 1, swell: 0.2 };
      return { pulse: { kind: 'ring', f: between(r, 150, 350), to: 0, length: 0.08, q: 3 }, pulses: 1 + Math.floor(r() * 2), pulseRate: 15, period: between(r, 1.5, 3), alternate: 1, swell: 0 };
    }
    case 'clicks':
      // Chitin clicking in bursts: hard rings at 2 to 5 kHz, an odd rhythm.
      return { pulse: { kind: 'ring', f: between(r, 2000, 5000), to: 0, length: 0.012, q: 15 }, pulses: 3 + Math.floor(r() * 7), pulseRate: between(r, 7, 19), period: between(r, 1.5, 4), alternate: between(r, 1.1, 1.6), swell: 0 };
    case 'ticks':
      // Soft ticks in waves passing through the forest.
      return { pulse: { kind: 'ring', f: between(r, 1500, 3000), to: 0, length: 0.02, q: 4 }, pulses: 15 + Math.floor(r() * 25), pulseRate: between(r, 8, 15), period: between(r, 6, 10), alternate: 1, swell: 1 };
    case 'glass':
      // Glassy two-note trills at intervals no Earth frog sings (between a minor and a major third, a tritone).
      return { pulse: { kind: 'tone', f: between(r, 1800, 3500), to: 0, length: between(r, 0.04, 0.08), q: 0 }, pulses: 6 + Math.floor(r() * 10), pulseRate: between(r, 8, 14), period: between(r, 2, 5), alternate: r() < 0.5 ? between(r, 1.22, 1.3) : between(r, 1.37, 1.45), swell: 0 };
  }
}

const CHORUSES: Record<ChorusKind, { class: Class; active: Active; level: number; individuals: [number, number]; warmth: Chorus['warmth'] }> = {
  crickets: { class: 'insect', active: 'night', level: 0.07, individuals: [6, 12], warmth: 'dolbear' },
  katydids: { class: 'insect', active: 'night', level: 0.06, individuals: [4, 8], warmth: 'dolbear' },
  cicadas: { class: 'insect', active: 'heat', level: 0.08, individuals: [3, 6], warmth: 'none' },
  grasshoppers: { class: 'insect', active: 'day', level: 0.05, individuals: [4, 8], warmth: 'some' },
  frogs: { class: 'frog', active: 'night', level: 0.08, individuals: [5, 10], warmth: 'some' },
  // (Clicks and ticks are mostly peak: their loops can't be as loud while they call as the rest, 6 dB more here.)
  clicks: { class: 'alien', active: 'night', level: 0.12, individuals: [5, 10], warmth: 'none' },
  ticks: { class: 'alien', active: 'day', level: 0.1, individuals: [6, 12], warmth: 'none' },
  glass: { class: 'alien', active: 'night', level: 0.07, individuals: [5, 9], warmth: 'some' },
};

/**
 * A planet's life to the ear (none unless its life is complex, and none yet under the sea or in a cave: phase 4),
 * from its seed: the same species every season (its look decides only where they can be: a bog's or a thaw's frogs,
 * a meadow's bees, a fungal forest's hollow columns or its lichen barrens' rattle, a floater's tether). Richer the
 * more habitable it is (shared planetBody: a cold or thin world's life is sparser).
 */
export function lifeOf(env: Environment, seed: number, variant: Variant): Life {
  const body = planetBody(env, seed);
  if (body.life !== 'complex') return NO_LIFE;
  const richness = clamp01(0.3 + (0.7 * body.habitability) / 0.8);
  const random = seededRandom(seed, 401);
  const place = (n: number, near: [number, number]): Individual[] =>
    Array.from({ length: n }, () => ({ pan: between(random, -0.9, 0.9), distance: Math.round(between(random, near[0], near[1])) }));
  const singer = (id: string, kind: SongKind, cls: Class, active: Active, count = 1 + Math.floor(random() * 3)): Singer => {
    const figures = SONGS[kind];
    return {
      id,
      kind,
      class: cls,
      active,
      seed: Math.floor(random() * 2 ** 31),
      pitch: Math.round(between(random, ...figures.pitch)),
      songs: 1 + Math.floor(random() * 3),
      rate: between(random, ...figures.rate) * (0.6 + 0.4 * richness),
      level: figures.level,
      individuals: figures.far ? place(1, [700, 3000]) : place(count, [12, 120]),
    };
  };
  const chorus = (id: string, kind: ChorusKind): Chorus => {
    const figures = CHORUSES[kind];
    const own = Math.floor(random() * 2 ** 31);
    return { id, kind, class: figures.class, active: figures.active, seed: own, call: callOf(kind, seededRandom(own, 7)), individuals: Math.round(between(random, ...figures.individuals) * (0.5 + 0.5 * richness)), level: figures.level, warmth: figures.warmth };
  };
  const singers: Singer[] = [];
  const choruses: Chorus[] = [];
  const drones: Drone[] = [];
  // Under the sea: a reef's fish grunting and knocking (fewer in the kelp), the deep's something large calling now and
  // then, far off. Underground: a fungal cavern's crickets (the only cave with complex life), slow in its cool.
  if (env.biome === 'undersea') {
    if (variant !== 'abyss') {
      const fish = variant === 'kelp' ? 1 : 2 + Math.floor(random() * 2);
      for (let i = 0; i < fish; i++) singers.push(singer(`fish${i}`, random() < 0.6 ? 'grunt' : 'knock', 'still', 'always'));
    } else singers.push(singer('deep', 'moan', 'still', 'always'));
    return { singers, choruses, drones, richness };
  }
  if (env.biome === 'cavern' || env.biome === 'icecave') {
    if (variant === 'fungi') {
      const own = Math.floor(random() * 2 ** 31);
      const call = callOf('crickets', seededRandom(own, 7));
      choruses.push({ id: 'caveCrickets', kind: 'crickets', class: 'still', active: 'always', seed: own, call: { ...call, period: call.period * 1.6 }, individuals: 3 + Math.floor(random() * 4), level: 0.04, warmth: 'none' });
    }
    return { singers, choruses, drones, richness };
  }
  if (ALIEN_BIOMES.includes(env.biome)) {
    switch (env.biome) {
      case 'fungal':
        choruses.push(chorus('clicks', 'clicks'));
        singers.push(singer('puffs', 'puff', 'alien', 'always', 2 + Math.floor(random() * 3)));
        if (variant === 'lichen') singers.push(singer('rattles', 'rattle', 'alien', 'day'));
        else drones.push({ id: 'pipes', kind: 'pipes', class: 'alien', pitches: chordOf(random, between(random, 90, 220), 2 + Math.floor(random() * 3)), q: 25 });
        break;
      case 'frond':
        drones.push({ id: 'fronds', kind: 'fronds', class: 'alien', band: Math.round(between(random, 500, 1100)) });
        choruses.push(chorus('ticks', 'ticks'));
        break;
      case 'lantern':
        choruses.push(chorus('glass', 'glass'));
        if (random() < 0.6) choruses.push(chorus('glass2', 'glass'));
        break;
      case 'floaters':
        drones.push({ id: 'bladders', kind: 'bladders', class: 'alien', pitches: Array.from({ length: 3 + Math.floor(random() * 3) }, () => Math.round(between(random, 38, 110))) });
        singers.push(singer('sighs', 'sigh', 'alien', 'always', 2 + Math.floor(random() * 3)));
        if (variant === 'drifting') drones.push({ id: 'pipes', kind: 'pipes', class: 'alien', pitches: chordOf(random, between(random, 160, 320), 3), q: 18 });
        else singers.push(singer('tethers', 'creak', 'alien', 'wind', 2 + Math.floor(random() * 3)));
        break;
      case 'spires':
        drones.push({ id: 'pipes', kind: 'pipes', class: 'alien', pitches: chordOf(random, between(random, 180, 420), 3 + Math.floor(random() * 3)), q: 35 });
        singers.push(singer('builders', 'clicks', 'alien', 'day'));
        if (random() < 0.8) singers.push(singer('scrapers', 'scrape', 'alien', 'day'));
        break;
    }
    return { singers, choruses, drones, richness };
  }
  const biome = EARTHLY[env.biome];
  if (!biome) return { singers, choruses, drones, richness };
  // The day's birds: two to six species, each its own kind of song (a second of a kind sings it its own way).
  const count = Math.max(1, Math.round(between(random, biome.birds[0], biome.birds[1] + 0.99) * (0.6 + 0.4 * richness) - 0.4));
  for (let i = 0; i < count; i++) singers.push(singer(`bird${i}`, biome.songs[Math.floor(random() * biome.songs.length)]!, 'bird', 'dawn'));
  for (const [kind, odds] of biome.night) if (random() < odds) singers.push(singer(kind, kind, 'bird', kind === 'churr' ? 'dusk' : 'night'));
  for (const [kind, odds] of biome.insects) if (random() < odds) choruses.push(chorus(kind, kind));
  const frogs = biome.frogs + (variant === 'bog' || variant === 'lakes' || variant === 'marsh' ? 0.6 : 0);
  if (random() < frogs) {
    choruses.push(chorus('frogs', 'frogs'));
    if (frogs >= 1 && random() < 0.5) choruses.push(chorus('frogs2', 'frogs'));
  }
  for (const [kind, odds] of biome.beasts) if (random() < odds) singers.push(singer(kind, kind, 'beast', kind === 'roar' || kind === 'howl' || kind === 'whoop' ? 'night' : kind === 'bugle' ? 'dawn' : 'dusk'));
  const bees = biome.bees + (variant === 'flowers' || variant === 'spring' || variant === 'moor' || variant === 'maquis' ? 0.6 : 0);
  if (random() < bees) drones.push({ id: 'bees', kind: 'bees', class: 'insect', pitch: Math.round(between(random, 180, 260)) });
  return { singers, choruses, drones, richness };
}

/** A chord no Earth instrument tunes: `n` pitches from `base`, each a seeded step of 1.12 to 1.42 over the last. */
function chordOf(random: () => number, base: number, n: number): number[] {
  const out: number[] = [];
  let f = base;
  for (let i = 0; i < n; i++) {
    out.push(Math.round(f));
    f *= between(random, 1.12, 1.42);
  }
  return out;
}

// ------------------------------------------------------------------------------------------ when

/** The moment to life: the sun's height (°), whether it is rising (null on a locked world: no dawn nor dusk), the season, the weather's say. */
export type LifeMoment = {
  sun: number;
  rising: boolean | null;
  season: Season | null;
  temperature: number;
  rain: number;
  snow: number;
  fog: number;
  wind: number;
  wet: number;
};

/** The time of day's part of an activity (0 to 1). */
export function dayPart(active: Active, sun: number, rising: boolean | null): number {
  const day = ramp(sun, -6, 6);
  const night = 1 - ramp(sun, -10, -2);
  switch (active) {
    case 'dawn': {
      // The dawn chorus as the sun nears the horizon (peaking just after sunrise), a smaller one at dusk; the day's
      // song, less in the midday heat; none at night.
      const chorus = rising === null ? 0 : rising ? bell(sun, 2, 9) : 0.55 * bell(sun, 1, 7);
      const lull = 1 - 0.5 * ramp(sun, 40, 70);
      return clamp01(Math.max(chorus, 0.35 * day * lull));
    }
    case 'day':
      return ramp(sun, 0, 15);
    case 'heat':
      return ramp(sun, 12, 35);
    case 'dusk':
      return clamp01(Math.max(night * 0.6, rising === false ? bell(sun, -4, 5) : 0));
    case 'night':
      return night;
    case 'always':
    case 'wind':
      return 1;
  }
}

const SEASON: Record<Class, Record<Season | 'none', number>> = {
  bird: { spring: 1, summer: 0.7, autumn: 0.35, winter: 0.12, wet: 0.9, dry: 0.5, none: 0.7 },
  insect: { spring: 0.5, summer: 1, autumn: 0.6, winter: 0, wet: 1, dry: 0.6, none: 0.8 },
  frog: { spring: 1, summer: 0.7, autumn: 0.2, winter: 0, wet: 1, dry: 0.15, none: 0.7 },
  beast: { spring: 0.8, summer: 0.7, autumn: 1, winter: 0.6, wet: 0.9, dry: 0.8, none: 0.8 },
  alien: { spring: 1, summer: 1, autumn: 0.9, winter: 0.7, wet: 1, dry: 0.9, none: 1 },
  still: { spring: 1, summer: 1, autumn: 1, winter: 1, wet: 1, dry: 1, none: 1 },
};

/**
 * How active a creature is now (0 to 1): the time of day's part, the season's (birds sing most in spring, insects in
 * summer, frogs in spring and the rainy season; winter almost silent), the warmth's (insects not below about 10 °C,
 * frogs not below about 6, birds little in a hard frost) and the weather's (rain and snow hush birds and insects, not
 * frogs, who call more on wet ground; a strong wind hushes the small ones; fog a little).
 */
export function activity(who: { class: Class; active: Active }, m: LifeMoment): number {
  if (who.active === 'wind') return clamp01(m.wind / 12) * SEASON.alien[m.season ?? 'none'];
  if (who.class === 'still') return dayPart(who.active, m.sun, m.rising);
  const time = dayPart(who.active, m.sun, m.rising);
  const season = SEASON[who.class][m.season ?? 'none'];
  const t = m.temperature;
  const warmth = who.class === 'insect' ? ramp(t, 10, 15) * (1 - ramp(t, 42, 48)) : who.class === 'frog' ? ramp(t, 6, 12) : who.class === 'bird' ? ramp(t, -18, -2) : who.class === 'beast' ? 1 : ramp(t, -10, 5);
  const wet = clamp01(m.rain);
  const weather =
    who.class === 'frog'
      ? (0.55 + 0.45 * clamp01(m.wet + wet)) * (1 - 0.3 * wet)
      : who.class === 'beast'
        ? 1 - 0.6 * wet
        : (1 - 0.9 * wet ** 0.6) * (1 - clamp01(m.snow)) * (1 - 0.85 * ramp(m.wind, who.class === 'insect' ? 6 : 8, who.class === 'insect' ? 14 : 18)) * (1 - 0.3 * clamp01(m.fog));
  return clamp01(time * season * warmth * weather);
}

/**
 * How fast a chorus calls at `temperature` (°C), against its pace at 20 °C: crickets and katydids by Dolbear's law (a
 * snowy tree cricket's chirps a minute about 7 × T - 30: 110 at 20 °C, 40 at 10, 180 at 30), frogs a little (3 % a
 * degree), the rest not. Its pitch goes with it (a tree cricket's rises with the warmth too).
 */
export function chorusPace(warmth: Chorus['warmth'], temperature: number): number {
  if (warmth === 'dolbear') return Math.min(1.7, Math.max(0.35, (7 * temperature - 30) / 110));
  if (warmth === 'some') return Math.min(1.3, Math.max(0.7, 1 + 0.03 * (temperature - 20)));
  return 1;
}
