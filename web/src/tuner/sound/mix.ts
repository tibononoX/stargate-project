// The sound tester's mix by hand: a fader for each family of sounds, one for each sound, thunder's loudness far off, and
// how much the rest gives way to thunder and to the gate. What the owner settles on is copied out of it (mixLines).
import { DIP_MOST, type MixByHand } from '../../lib/ambience/engine.ts';
import { DUCK } from '../../lib/ambience/gate.ts';
import type { StrikeKind } from '../../lib/ambience/ground.ts';
import type { FoleyStrip } from '../../lib/ambience/foleySounds.ts';
import type { BedVoice, Hit } from '../../lib/ambience/score.ts';

export type Family = 'thunder' | 'rain' | 'wind' | 'plants' | 'life' | 'ground' | 'base' | 'gate' | 'character';
export type Mix = {
  /** Each family's fader (dB over what the game plays). */
  families: Readonly<Partial<Record<Family, number>>>;
  /** Thunder 10 km off (dB): none at 1 km and nearer, more with each tenfold distance. */
  far: number;
  /** How much the rest gives way (1: as in the game): to a close thunder, to the gate. */
  dip: number;
  gateDip: number;
  /** Each sound's own fader (dB), by its key (trimKey), over its family's. */
  trims: Readonly<Record<string, number>>;
};
export const GAME_MIX: Mix = { families: {}, far: 0, dip: 1, gateDip: 1, trims: {} };

export const FAMILIES: readonly { id: Family; name: string; note: string }[] = [
  { id: 'thunder', name: 'Thunder', note: 'near and far' },
  { id: 'rain', name: 'Rain', note: 'rain, hail, drops from the leaves' },
  { id: 'wind', name: 'Wind', note: 'the air itself, rock moaning, blown sand, hollow towers; a violent storm, what it throws' },
  { id: 'plants', name: 'Trees and grass', note: 'leaves, needles, reeds, trunks creaking' },
  { id: 'life', name: 'Wildlife', note: 'insects, frogs, birds, far animals' },
  { id: 'ground', name: 'Water and ground', note: 'surf, springs, lava, ice, drips' },
  { id: 'base', name: "The SGC's base", note: 'air handling, far doors' },
  { id: 'gate', name: 'The gate', note: 'chevrons, kawoosh, hum, alarms' },
  { id: 'character', name: 'The character', note: 'steps, climbing, gear, breath' },
];

const BEDS: Record<BedVoice, Family> = {
  rain: 'rain', drip: 'rain', hail: 'rain',
  plants: 'plants',
  wind: 'wind', drift: 'wind', ash: 'wind', pipes: 'wind', tones: 'wind', breath: 'wind', tempest: 'wind',
  growl: 'thunder',
  chorus: 'life', bees: 'life', bladders: 'life',
  texture: 'ground', wash: 'ground', sea: 'ground', steam: 'ground', falls: 'ground',
  roomTone: 'base', hum: 'base',
};
const WOOD: ReadonlySet<string> = new Set<StrikeKind>(['timber', 'branch', 'deadFrond', 'litter', 'crash']);
const BLOWN: ReadonlySet<string> = new Set<StrikeKind>(['gust', 'slam', 'onslaught', 'debris', 'pelt', 'strain']);
export const bedFamily = (voice: BedVoice): Family => BEDS[voice];
export const hitFamily = (hit: Hit): Family =>
  hit.voice === 'thunder' ? 'thunder' : hit.voice === 'song' ? 'life' : hit.voice !== 'strike' ? 'base' : hit.strike.kind === 'wings' ? 'life' : BLOWN.has(hit.strike.kind) ? 'wind' : WOOD.has(hit.strike.kind) ? 'plants' : 'ground';

/**
 * A one-off sound's own fader: a thunder `thunder`, the ground's events their kind (`wave`, `wings`, `gust`...), a
 * creature its species' id on its planet (`bird0`), the birds' alarm `alarm`.
 */
export const trimKey = (hit: Hit): string => (hit.voice === 'strike' ? hit.strike.kind : hit.voice !== 'song' ? hit.voice : hit.id.startsWith('startle:') ? 'alarm' : (hit.id.split(':')[1] ?? 'song'));

/** One of the characters' sounds' own fader: a ground's steps together (`on:gravel`), what else they are of (`foley:cloth`). */
export const foleyKey = (strip: FoleyStrip): string => (strip.of === 'step' ? `on:${strip.on}` : `foley:${strip.of}`);

/** The mix as the game's mixer takes it. */
export function byHand(mix: Mix): MixByHand {
  const family = (id: Family) => mix.families[id] ?? 0;
  return {
    bed: (bed) => family(bedFamily(bed.voice)) + (mix.trims[bed.id] ?? 0),
    hit: (hit) => {
      const far = hit.voice === 'thunder' ? mix.far * Math.log10(Math.max(1, hit.thunder.distance)) : 0;
      return family(hitFamily(hit)) + (mix.trims[trimKey(hit)] ?? 0) + far;
    },
    foley: (strip) => family('character') + (mix.trims[foleyKey(strip)] ?? 0),
    dip: mix.dip,
    gateDip: mix.gateDip,
  };
}

const signed = (v: number) => `${v > 0 ? '+' : ''}${v} dB`;
/** How far the rest drops under a thunder, or under the kawoosh: in words. */
export const dipShown = (share: number) => (share === 0 ? 'off' : `up to ${(DIP_MOST * share).toFixed(0)} dB`);
export const gateDipShown = (share: number) => (share === 0 ? 'off' : `${(-20 * Math.log10(DUCK.kawoosh) * share).toFixed(0)} dB`);

/** What the mix changes from the game's, a line each, to read and to act on. */
export function mixLines(mix: Mix, nameOf: (key: string) => string): string[] {
  return [
    ...FAMILIES.filter((f) => mix.families[f.id]).map((f) => `${f.name}, all of it (${f.id}): ${signed(mix.families[f.id]!)}`),
    ...(mix.far ? [`Far thunder (far): ${signed(mix.far)} at 10 km, 0 at 1 km`] : []),
    ...(mix.dip !== 1 ? [`The rest dropping under close thunder (dip): ${dipShown(mix.dip)}; the game's is ${dipShown(1)}`] : []),
    ...(mix.gateDip !== 1 ? [`The rest dropping under the gate (gateDip): ${gateDipShown(mix.gateDip)} under the kawoosh; the game's is ${gateDipShown(1)}`] : []),
    ...Object.entries(mix.trims).filter(([, v]) => v !== 0).map(([key, v]) => `${nameOf(key)} (${key}): ${signed(v)}`),
  ];
}
