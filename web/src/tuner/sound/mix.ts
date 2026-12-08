// The sound tester's mix by hand (lib/ambience/mix.ts): its faders' names, and what it changes from the game's in words (mixLines).
import { DIP_MOST } from '../../lib/ambience/engine.ts';
import { DUCK } from '../../lib/ambience/gate.ts';
import { GAME_MIX, type Family, type Mix } from '../../lib/ambience/mix.ts';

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

const signed = (v: number) => `${v > 0 ? '+' : ''}${v} dB`;
/** How far the rest drops under a thunder, or under the kawoosh: in words. */
export const dipShown = (share: number) => (share === 0 ? 'off' : `up to ${(DIP_MOST * share).toFixed(0)} dB`);
export const gateDipShown = (share: number) => (share === 0 ? 'off' : `${(-20 * Math.log10(DUCK.kawoosh) * share).toFixed(0)} dB`);

/** What the mix changes from the game's, a line each, to read and to act on. */
export function mixLines(mix: Mix, nameOf: (key: string) => string): string[] {
  return [
    ...FAMILIES.filter((f) => (mix.families[f.id] ?? 0) !== (GAME_MIX.families[f.id] ?? 0)).map((f) => `${f.name}, all of it (${f.id}): ${signed(mix.families[f.id] ?? 0)}`),
    ...(mix.far !== GAME_MIX.far ? [`Far thunder (far): ${signed(mix.far)} at 10 km, 0 at 1 km`] : []),
    ...(mix.dip !== GAME_MIX.dip ? [`The rest dropping under close thunder (dip): ${dipShown(mix.dip)}; the game's is ${dipShown(GAME_MIX.dip)}`] : []),
    ...(mix.gateDip !== GAME_MIX.gateDip ? [`The rest dropping under the gate (gateDip): ${gateDipShown(mix.gateDip)} under the kawoosh; the game's is ${gateDipShown(GAME_MIX.gateDip)}`] : []),
    ...Object.entries({ ...Object.fromEntries(Object.keys(GAME_MIX.trims).map((key) => [key, 0])), ...mix.trims }).filter(([key, v]) => v !== (GAME_MIX.trims[key] ?? 0)).map(([key, v]) => `${nameOf(key)} (${key}): ${signed(v)}`),
  ];
}
