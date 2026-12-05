// The scene viewer's weather editor (the owner's request, 2026-12-05): every number the weather and its clouds are
// made of (lib/weatherTweaks.ts), each slider showing what it is now and setting it by hand when moved. The weather's
// own parts and its cloud layers first, from which the decks and the clouds that rise are made; then each deck, the
// heaped clouds, the lenses, any of which can be set over what the weather made. Each section goes back to the
// weather's own on its own.
import type { Weather } from '@stargate/shared';
import { Check, Group, Slider } from '../features/world/controls.tsx';
import type { Decks } from '../lib/skyDecks.ts';
import { TWEAKS, groupSet, tweakPath, tweakShown, tweakValueIn, withTweak, withoutGroup, type TweakDef, type TweakGroup, type WeatherTweaks } from '../lib/weatherTweaks.ts';

const SECTIONS: { groups: TweakGroup[]; title: string; note: string }[] = [
  { groups: ['weather'], title: 'The weather', note: 'What falls, blows and darkens; the cloud cover lowers the sky’s light.' },
  { groups: ['layers'], title: 'Cloud layers', note: 'How much of each layer the weather makes: the decks and the heaped clouds below are made from them.' },
  { groups: ['heaps'], title: 'Heaped clouds', note: 'Cumulus to cumulonimbus, rising from the cloud base: how many form, how far apart, the tallest’s height (a storm’s reach the tropopause and spread an anvil).' },
  { groups: ['low'], title: 'Low deck', note: 'Stratocumulus rolls, stratus, a rain deck’s ragged ceiling.' },
  { groups: ['mid'], title: 'Middle deck', note: 'Altocumulus puffs, merging into altostratus.' },
  { groups: ['high', 'sky'], title: 'High deck', note: 'Cirrus streaks, thickening into a cirrostratus veil (a halo round the sun when thin).' },
  { groups: ['lenses'], title: 'Lenses', note: 'Lenticular clouds standing still in the lee of mountains.' },
];

export function WeatherEditor({
  tweaks,
  onTweaks,
  weather,
  decks,
  ch,
}: {
  tweaks: WeatherTweaks | undefined;
  onTweaks: (t: WeatherTweaks) => void;
  /** The weather and the clouds as drawn now (set numbers in them). */
  weather: Weather;
  decks: Decks;
  ch: (...keys: string[]) => boolean;
}) {
  const key = (d: TweakDef) => `tw:${tweakPath(d)}`;
  const control = (d: TweakDef) => {
    const value = tweakValueIn(d, weather, decks);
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
        shown={`${tweakShown(d, value)}${set ? '' : ' (its own)'}`}
        onChange={(v) => onTweaks(withTweak(tweaks, d, v))}
      />
    );
  };
  return (
    <Group id="viewer:weather-editor" title="Weather by hand" changed={ch(...TWEAKS.map(key))}>
      <p className="vw-note">Each slider shows the weather’s own number until moved; moved, it holds it. The layers make the clouds below them: a cloud’s own numbers, set, hold over what the layers make.</p>
      {SECTIONS.map((section) => (
        <Group key={section.title} id={`viewer:weather-${section.groups[0]}`} title={section.title} changed={ch(...TWEAKS.filter((d) => section.groups.includes(d.group)).map(key))}>
          <p className="vw-note">{section.note}</p>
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
