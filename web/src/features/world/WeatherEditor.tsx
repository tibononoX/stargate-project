// The weather editor (the scene viewer's, and the planet editor's for admins; the owner's request, 2026-12-05): every number the weather and its clouds are
// made of (lib/weatherTweaks.ts), each slider showing what it is now and setting it by hand when moved. The weather's
// own parts and its cloud layers first, from which the decks and the clouds that rise are made; then each deck, the
// heaped clouds, the lenses, any of which can be set over what the weather made. Each section goes back to the
// weather's own on its own.
import type { Weather } from '@stargate/shared';
import { Check, Group, Slider } from './controls.tsx';
import type { Among } from '../../lib/among.ts';
import type { Decks } from '../../lib/skyDecks.ts';
import { TWEAKS, groupSet, tweakPath, tweakShown, tweakValueIn, withTweak, withoutGroup, withoutTweak, type TweakDef, type TweakGroup, type WeatherTweaks } from '../../lib/weatherTweaks.ts';

/** The editor's sections: what their "?" says is kept true (the owner's rule: test/tips.test.ts). */
export const SECTIONS: { groups: TweakGroup[]; title: string; note: string }[] = [
  { groups: ['weather'], title: 'The weather', note: 'What falls, blows and darkens, how strong and how warm; the cloud cover lowers the sky’s light.' },
  { groups: ['layers'], title: 'Cloud layers', note: 'How much of each layer the weather makes: the decks and the heaped clouds below are made from them.' },
  { groups: ['heaps'], title: 'Heaped clouds', note: 'Cumulus to cumulonimbus, rising from the cloud base: how many form, how far apart, the tallest’s height (a storm’s reach the tropopause and spread an anvil), the rain under the deepest, and how much of it dries up before it lands.' },
  { groups: ['low'], title: 'Low deck', note: 'Stratocumulus rolls, stratus, a rain deck’s ragged ceiling.' },
  { groups: ['mid'], title: 'Middle deck', note: 'Altocumulus puffs, merging into altostratus; pouches hanging under a storm’s anvil.' },
  { groups: ['high', 'sky'], title: 'High deck', note: 'Cirrus streaks, thickening into a cirrostratus veil (a halo round the sun when thin); a Titan’s amber haze.' },
  { groups: ['lenses'], title: 'Lenses', note: 'Lenticular clouds standing still in the lee of mountains, some with rainbow edges.' },
  { groups: ['among'], title: 'Among the mountains', note: 'Each at its distance, between the ranges: low cloud along the slopes and caps on the summits where the air is damp, an overcast swallowing the peaks, fog in the valleys at dawn, showers under a closed sky, the clouds’ shadows while the sun shines.' },
  { groups: ['ground'], title: 'On the ground', note: 'The snow that has settled: between the clods and in the hollows first, then all over, piling up on rocks, steps and branches. The hailstones lying. How far the puddles have frozen, from their shores in (the puddles themselves have their own tool). With the weather set by hand, the ground goes on changing as you watch, much faster than in the game: hail gathers, then melts into puddles, which dry, or freeze when it is cold.' },
];

export function WeatherEditor({
  ids,
  tweaks,
  onTweaks,
  weather,
  decks,
  among,
  ground,
  ch,
}: {
  /** The sections' ids' prefix. */
  ids: string;
  tweaks: WeatherTweaks | undefined;
  onTweaks: (t: WeatherTweaks) => void;
  /** The weather and the clouds as drawn now (set numbers in them). */
  weather: Weather;
  decks: Decks;
  among: Among;
  ground: { snow: number; hail: number; ice: number };
  ch: (...keys: string[]) => boolean;
}) {
  const key = (d: TweakDef) => `tw:${tweakPath(d)}`;
  const control = (d: TweakDef) => {
    const value = tweakValueIn(d, weather, decks, among, ground);
    const set = tweaks?.[tweakPath(d)] !== undefined;
    if (d.key === 'iris')
      return <Check key={key(d)} label={d.label} checked={value >= 0.5} changed={ch(key(d))} shown={set ? '' : 'the planet’s'} onChange={(on) => onTweaks(withTweak(tweaks, d, on ? 1 : 0))} />;
    return (
      <Slider
        key={key(d)}
        label={d.label}
        changed={ch(key(d))}
        value={Math.min(d.max, Math.max(d.min, value))}
        min={d.min}
        max={d.max}
        step={d.step}
        shown={tweakShown(d, value)}
        own={!set}
        onReset={() => onTweaks(withoutTweak(tweaks, d))}
        onChange={(v) => onTweaks(withTweak(tweaks, d, v))}
      />
    );
  };
  return (
    <Group id={`${ids}:weather-editor`} title="Weather by hand" changed={ch(...TWEAKS.map(key))} tip="Each slider shows the weather’s own number, in grey, until moved; moved, it holds it. The layers make the clouds below them: a cloud’s own numbers, set, hold over what the layers make.">
      {SECTIONS.map((section) => (
        <Group key={section.title} id={`${ids}:weather-${section.groups[0]}`} title={section.title} changed={ch(...TWEAKS.filter((d) => section.groups.includes(d.group)).map(key))} tip={section.note}>
          {TWEAKS.filter((d) => section.groups.includes(d.group)).map(control)}
          <button type="button" className="vw-reset" onClick={() => onTweaks(section.groups.reduce<WeatherTweaks>((t, g) => withoutGroup(t, g), tweaks ?? {}))} disabled={!groupSet(tweaks, ...section.groups)}>
            Back to the weather’s own
          </button>
        </Group>
      ))}
      <button type="button" className="vw-reset" onClick={() => onTweaks({})} disabled={Object.keys(tweaks ?? {}).length === 0}>
        All of it back to the weather’s own
      </button>
    </Group>
  );
}
