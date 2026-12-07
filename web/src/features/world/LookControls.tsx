// What a world is looked at under (lib/look.ts), in the scene viewer's panel and the planet editor's: the weather (picked, or
// every number of it by hand: WeatherEditor.tsx), the aurora, the puddles, the gate. `full`: by hand too (the viewer, admins).
// `LookAtIt`, the editor's and sign-up's section of it all, says it isn't saved.
import { WEATHERS, WEATHER_LABELS, SETTLING, climate, groundWetness, seasonalTemperature, skyClock, starSystem, tearsWater, weatherAt, type Environment, type WeatherKind } from '@stargate/shared';
import { useMemo } from 'react';
import { amongOf, humidityAt } from '../../lib/among.ts';
import type { Look } from '../../lib/look.ts';
import { FLOOD_COVER, puddleCapacity, puddleStanding } from '../../lib/puddles.ts';
import { decksOf } from '../../lib/skyDecks.ts';
import { tweakAmong, tweakDecks, tweakGround, tweakWeather } from '../../lib/weatherTweaks.ts';
import { AmbienceMixer } from '../AmbienceMixer.tsx';
import { Check, Group, Pick, Slider } from './controls.tsx';
import { WeatherEditor } from './WeatherEditor.tsx';

type Props = {
  /** The sections' ids' prefix: `viewer`, `editor`, `signup`. */
  ids: string;
  env: Environment;
  seed: number;
  /** The moment shown (server time, ms). */
  now: number;
  look: Look;
  set: (patch: Partial<Look>) => void;
  full: boolean;
  /** Whether any of these controls differs from what was saved (the viewer's marks). */
  ch?: (...keys: string[]) => boolean;
};

const NONE = () => false;

export function WeatherControls({ ids, env, seed, now, look, set, full, ch = NONE }: Props) {
  const own = weatherAt(env, seed, now, look.weather || undefined);
  return (
    <>
      <Pick<WeatherKind | ''> label="Weather" changed={ch('weather')} value={look.weather} options={[['', `Its own: ${WEATHER_LABELS[own.kind]}`], ...WEATHERS.map((w) => [w, WEATHER_LABELS[w]] as const)] as const} onChange={(weather) => set({ weather })} />
      {full && <ByHand ids={ids} env={env} seed={seed} now={now} look={look} set={set} full ch={ch} />}
      <Pick
        label="Aurora"
        changed={ch('aurora')}
        tip="It shows only at night, in the dark (set the hour late). Picked here, it shows on any planet with air, but not under the sea or underground."
        value={look.aurora}
        options={[
          ['', 'Its own, by the time'],
          ['none', 'None'],
          ['quiet', 'A quiet night'],
          ['storm', 'A storm'],
          ['breakup', 'A storm breaking up (dancing)'],
        ] as const}
        onChange={(aurora) => set({ aurora })}
      />
      {full && <Puddles ids={ids} env={env} seed={seed} now={now} look={look} set={set} full ch={ch} />}
    </>
  );
}

/** The weather editor, over the weather and its clouds as drawn (the numbers set by hand in them). */
function ByHand({ ids, env, seed, now, look, set, ch = NONE }: Props) {
  const system = useMemo(() => starSystem(env, seed), [env, seed]);
  const clock = skyClock(env, seed, now);
  const weather = tweakWeather(weatherAt(env, seed, now, look.weather || undefined), look.tweaks);
  const decks = tweakDecks(decksOf(weather, env, seed, system.planet), look.tweaks);
  const among = tweakAmong(amongOf(weather, env, decks, humidityAt(env, weather.temperature, seasonalTemperature(env, seed, now)), { hour: clock.hour, altitude: clock.sun.altitude }), look.tweaks);
  return <WeatherEditor ids={ids} tweaks={look.tweaks} onTweaks={(tweaks) => set({ tweaks })} weather={weather} decks={decks} among={among} ground={tweakGround(groundWetness(env, seed, now, look.weather || undefined), look.tweaks)} ch={ch} />;
}

/** The puddle tool: the puddles set by hand, or the weather's own (shown either way). */
function Puddles({ ids, env, seed, now, look, set, ch = NONE }: Props) {
  const { water } = look;
  const weather = weatherAt(env, seed, now, look.weather || undefined);
  const own = groundWetness(env, seed, now, look.weather || undefined);
  const standing = puddleStanding(seed, env.biome);
  const shown = water.on ? water : { puddles: own.puddles, flood: own.flood, rain: weather.rain };
  const setWater = (patch: Partial<Look['water']>) => set({ water: { ...water, ...patch } });
  const pct = (v: number) => `${Math.round(v * 100)} %`;
  return (
    <Group
      id={`${ids}:puddles`}
      title="Puddles"
      changed={ch('waterOn', 'puddles', 'flood', 'rain')}
      tip={`Full, this ground's puddles cover ${pct(puddleCapacity(seed, env.biome))} of it (its seed and soil); a flood, up to ${pct(FLOOD_COVER)}${standing > 0 ? `; a marsh, ${pct(standing)} even when dry` : ''}. Moving a slider sets them by hand. Under deep snow there are none.`}
    >
      <Check label="Set by hand" changed={ch('waterOn')} checked={water.on} shown={water.on ? '' : 'the weather'} onChange={(on) => setWater({ on })} />
      <Slider own={!water.on} label="How full" changed={ch('puddles')} value={shown.puddles} min={0} max={1} step={0.01} shown={pct(shown.puddles)} onChange={(puddles) => setWater({ on: true, puddles })} />
      <Slider own={!water.on} label="Flood" changed={ch('flood')} value={shown.flood} min={0} max={1} step={0.01} shown={pct(shown.flood)} onChange={(flood) => setWater({ on: true, flood })} />
      <Slider own={!water.on} label="Rain on them" changed={ch('rain')} value={shown.rain} min={0} max={1} step={0.01} shown={pct(shown.rain)} onChange={(rain) => setWater({ on: true, rain })} />
      {tearsWater(tweakWeather(weather, look.tweaks)) && <p className="vw-note">This wind blows them away; they fill again once it has calmed down (its mean under {SETTLING} m/s).</p>}
      <button type="button" className="vw-reset" onClick={() => setWater({ on: false })} disabled={!water.on}>
        Back to the weather&apos;s own
      </button>
    </Group>
  );
}

export function GateControls({ look, set, ch = NONE, label = 'Open' }: Pick<Props, 'look' | 'set' | 'ch'> & { label?: string }) {
  return (
    <>
      <Check label={label} changed={ch('open')} checked={look.open} onChange={(open) => set({ open })} />
      {!look.open && <Slider label="Chevrons lit" changed={ch('chevrons')} value={look.chevrons} min={0} max={7} step={1} onChange={(chevrons) => set({ chevrons })} />}
    </>
  );
}

/** The editor's and sign-up's: only looked at, with the weather usual there; `sound`: its soundscape plays, its layers one by one. */
export function LookAtIt(props: Props & { sound?: boolean }) {
  const usual = useMemo(
    () =>
      Object.entries(climate(props.env))
        .sort((a, b) => b[1] - a[1])
        .filter(([, share]) => share >= 0.01)
        .map(([w, share]) => `${WEATHER_LABELS[w as WeatherKind].toLowerCase()} ${Math.round(share * 100)} %`)
        .join(', '),
    [props.env],
  );
  return (
    <Group id={`${props.ids}:preview`} title="Look at it" tip="To see the planet in another weather or with its gate open; the bar under it sets the hour. Nothing here is saved: its weather follows its biome and its air, the same for everyone there.">
      <WeatherControls {...props} />
      <GateControls {...props} label="Gate open" />
      {props.full && props.sound && (
        <Group id={`${props.ids}:sound`} title="Sound" tip="The layers of the planet's ambient sound under these conditions. Each can be muted here, for listening.">
          <AmbienceMixer />
        </Group>
      )}
      <p className="vw-note">Usual here: {usual}.</p>
    </Group>
  );
}
