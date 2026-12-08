// The mix: a fader for each family of sounds, one for each sound, thunder's loudness far off, and how much the rest gives way to thunder and to the gate. The game plays the
// owner's, set by hand in the sound tester (src/tuner/sound) and saved there (src/defaults/mix.ts). Pure.
import kept from '../../defaults/mix.ts';
import type { MixByHand } from './engine.ts';
import type { FoleyStrip } from './foleySounds.ts';
import type { StrikeKind } from './ground.ts';
import type { BedVoice, Hit } from './score.ts';

export type Family = 'thunder' | 'rain' | 'wind' | 'plants' | 'life' | 'ground' | 'base' | 'gate' | 'character';
export type Mix = {
  /** Each family's fader (dB over the sounds' own level). */
  families: Readonly<Partial<Record<Family, number>>>;
  /** Thunder 10 km off (dB): none at 1 km and nearer, more with each tenfold distance. */
  far: number;
  /** How much the rest gives way (1: as in the game): to a close thunder, to the gate. */
  dip: number;
  gateDip: number;
  /** Each sound's own fader (dB), by its key (trimKey), over its family's. */
  trims: Readonly<Record<string, number>>;
};
/** Every sound at its own level. */
export const PLAIN_MIX: Mix = { families: {}, far: 0, dip: 1, gateDip: 1, trims: {} };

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

/** A creature that is a world's own: the first bird of one is nothing like another's. */
const OWN = /^(bird|fish)[0-9]+$/;
/** What of a mix goes for every world: what is saved; and one saved, whatever of it still means something. */
export function forAll(mix: unknown): Mix {
  const { families, far, dip, gateDip, trims } = (mix ?? {}) as Record<string, unknown>;
  const moved = (v: unknown, known: (key: string) => boolean) => Object.fromEntries(Object.entries(v ?? {}).filter(([k, dB]) => known(k) && Number.isFinite(dB) && dB !== 0));
  const number = (v: unknown, own: number) => (typeof v === 'number' && Number.isFinite(v) ? v : own);
  const all = new Set<string>([...Object.values(BEDS), 'gate', 'character']);
  return { families: moved(families, (k) => all.has(k)), far: number(far, 0), dip: number(dip, 1), gateDip: number(gateDip, 1), trims: moved(trims, (k) => !OWN.test(k)) };
}
/** The game's. */
export const GAME_MIX: Mix = forAll(kept);
/** As the game's mixer takes it: nothing, while every sound keeps its own level. */
export const gameMix = (): MixByHand | null => (JSON.stringify(GAME_MIX) === JSON.stringify(PLAIN_MIX) ? null : byHand(GAME_MIX));
