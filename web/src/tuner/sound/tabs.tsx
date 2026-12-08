// The sound tester's panels: the planet (made by hand or one of the game's), its weather, the library of every sound.
import {
  ATMOSPHERE_PRESETS, BIOMES, BIOME_LABELS, SEASON_LABELS, VARIANTS, VARIANT_LABELS, WEATHERS, WEATHER_LABELS, isSeasonal, seasonAt, STORM_POWER, windSpeed,
  type AtmospherePreset, type Biome, type Environment, type Season,
} from '@stargate/shared';
import { useMemo, useState } from 'react';
import { gatePlaceOf } from '../../lib/ambience/gate.ts';
import { eventsPerMinute, textureLevel } from '../../lib/ambience/ground.ts';
import { activity } from '../../lib/ambience/life.ts';
import { groundMoment, landInWind, landRoll, lifeMoment, type Conditions } from '../../lib/ambience/score.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';
import { LIBRARY, type Item } from './library.ts';
import { STRIKE_NAMES, nameOf } from './names.ts';
import { Choices, Slider, pct } from './parts.tsx';
import { CALM, CANON, envOf, type Hand, type Setup } from './setup.ts';

type Props = { s: Setup; set: (patch: Partial<Setup>) => void; world: SoundWorld; env: Environment; c: Conditions };

export const clock = (hour: number) => `${String(Math.floor(hour) % 24).padStart(2, '0')}:${String(Math.round((hour % 1) * 60)).padStart(2, '0')}`;
const SEASONS: readonly Season[] = ['spring', 'summer', 'autumn', 'winter', 'wet', 'dry'];

export function PlanetTab({ s, set, world, env, c }: Props) {
  const seasons = useMemo(() => {
    const planet = envOf(s);
    const has = new Set(Array.from({ length: 100 }, (_, i) => seasonAt(planet, s.seed, i / 100)));
    return SEASONS.filter((season) => has.has(season));
  }, [s.source, s.seed, s.biome, s.variant, s.air]);
  const canon = CANON.find((w) => w.seed === s.seed);
  const anySeed = () => Math.floor(1 + Math.random() * 2_000_000_000);
  return (
    <>
      <h2>The planet</h2>
      <Choices
        label="Where the planet comes from"
        options={[['hand', 'Made by hand'], ['seed', 'A world of the game'], ['earth', "Earth's gate room"]]}
        value={s.earth ? 'earth' : s.source}
        pick={(v) => set(v === 'earth' ? { earth: true } : v === 'seed' ? { earth: false, source: 'seed', mode: 'own', ...(canon ? {} : { seed: CANON[0]!.seed }) } : { earth: false, source: 'hand' })}
      />
      {!s.earth && s.source === 'seed' && (
        <>
          <label className="st-field">
            <span>Canon world</span>
            <select value={canon ? s.seed : ''} onChange={(e) => e.target.value && set({ seed: Number(e.target.value) })}>
              <option value="">{canon ? 'Pick one' : 'None: another seed'}</option>
              {CANON.map((w) => (
                <option key={w.name} value={w.seed}>
                  {w.name}
                </option>
              ))}
            </select>
          </label>
          <div className="st-field">
            <span>Any planet</span>
            <div className="st-row">
              <button type="button" onClick={() => set({ seed: anySeed() })}>
                Surprise me
              </button>
              <label>
                Seed <input type="number" min={1} value={s.seed} style={{ width: 130 }} onChange={(e) => set({ seed: Math.max(1, Math.round(e.target.valueAsNumber) || 1) })} />
              </label>
            </div>
          </div>
          <p className="note">
            {BIOME_LABELS[env.biome]}, {VARIANT_LABELS[world.variant].toLowerCase()}.
          </p>
        </>
      )}
      {!s.earth && s.source === 'hand' && (
        <>
          <label className="st-field">
            <span>Land</span>
            <select value={s.biome} onChange={(e) => set({ biome: e.target.value as Biome, variant: VARIANTS[e.target.value as Biome][0] })}>
              {BIOMES.map((b) => (
                <option key={b} value={b}>
                  {BIOME_LABELS[b]}
                </option>
              ))}
            </select>
          </label>
          {!isSeasonal(s.biome) && (
            <div className="st-field">
              <span>Look</span>
              <Choices label="Look" options={VARIANTS[s.biome].map((v) => [v, VARIANT_LABELS[v]] as const)} value={s.variant} pick={(variant) => set({ variant })} />
            </div>
          )}
          <div className="st-field">
            <span>Air</span>
            <Choices label="Air" options={(Object.keys(ATMOSPHERE_PRESETS) as AtmospherePreset[]).map((a) => [a, ATMOSPHERE_PRESETS[a].label] as const)} value={s.air} pick={(air) => set({ air })} />
          </div>
          <div className="st-field">
            <span>Its life, its land</span>
            <div className="st-row">
              <button type="button" onClick={() => set({ seed: anySeed() })} title="Another planet like it: other species, other hills">
                Roll another
              </button>
              <span className="note">seed {s.seed}</span>
            </div>
          </div>
        </>
      )}
      {!s.earth && (
        <>
          <h3>Its hour and season</h3>
          {env.day.locked !== undefined ? (
            <p className="note">A tidally locked world: its sun stands still at {Math.round(c.sun)}°, whatever the hour.</p>
          ) : (
            <>
              <Choices
                label="Time of day"
                options={[['own', "The planet's own clock"], ['6', 'Dawn'], ['12', 'Noon'], ['18.5', 'Dusk'], ['23', 'Night']]}
                value={s.clock === 'own' ? 'own' : String(s.hour)}
                pick={(v) => set(v === 'own' ? { clock: 'own' } : { clock: 'hand', hour: Number(v) })}
              />
              {s.clock === 'hand' && <Slider label="Hour" value={s.hour} max={24} step={0.25} shown={clock} set={(hour) => set({ hour })} />}
            </>
          )}
          {seasons.length > 0 && <Choices label="Season" options={[['own' as const, 'Its season now'] as const, ...seasons.map((x) => [x, SEASON_LABELS[x]] as const)]} value={s.season} pick={(season) => set({ season })} />}
          <p className="note">
            The sun {Math.round(c.sun)}° {c.sun > 0 ? 'up' : 'under the horizon'}
            {c.season ? `, ${SEASON_LABELS[c.season].toLowerCase()}` : ''}, {Math.round(c.weather.temperature)} °C.
          </p>
        </>
      )}
      <Figures world={world} c={c} />
    </>
  );
}

/** What is behind what is heard, in figures: the place, its life, its water and ground. */
function Figures({ world, c }: { world: SoundWorld; c: Conditions }) {
  const gate = gatePlaceOf(world);
  const m = groundMoment(c);
  const { shelter, land, life } = world;
  const loud = (v: number) => `${(20 * Math.log10(v)).toFixed(1)} dB`;
  const place = [
    world.air.level === 0 ? 'no air: no sound carries' : `the air ${loud(world.air.level)}, highs to ${Math.round(world.air.cutoff)} Hz`,
    shelter.by === 'water' ? `${shelter.depth} m under the sea` : shelter.by === 'rock' ? `a cave, ${shelter.closeness > 0 ? `${pct(shelter.closeness)} closed in` : 'a wide hall'}, ${shelter.opening ? 'open' : 'closed'} over the gate` : shelter.by === 'mountain' ? 'under the mountain' : `the land closes in ${pct(land.enclosure)} (thunder's roll ${loud(landRoll(land.enclosure).level)})`,
    `its echo ${world.space.decay.toFixed(1)} s, ${pct(world.space.send)} sent`,
    `the gate's sounds ${loud(gate.level)}, highs to ${Math.round(gate.cutoff)} Hz, ${pct(gate.send)} into the echo`,
    ...land.echoes.map((e) => `a range at ${e.distance.toFixed(1)} km answers thunder ${((2000 * e.distance) / c.speed).toFixed(0)} s later, ${loud(e.strength)}`),
  ];
  const creatures = [
    ...life.singers.map((x) => `${nameOf(x.id, world)}: ${x.individuals.map((i) => `${i.distance} m`).join(', ')}, up to ${x.rate.toFixed(1)} a minute each, now ${pct(activity(x, lifeMoment(c)))}`),
    ...life.choruses.map((x) => `${nameOf(x.id)}: ${x.individuals} of them, now ${pct(activity(x, lifeMoment(c)))}`),
    ...life.drones.map((x) => nameOf(x.id)),
  ];
  const rate = (kind: Parameters<typeof eventsPerMinute>[0]) => `${STRIKE_NAMES[kind].toLowerCase()} ${eventsPerMinute(kind, m).toFixed(1)} a minute`;
  const ground = world.features.map((f) => {
    switch (f.kind) {
      case 'texture': return `${nameOf(f.texture.id)}, ${pct(textureLevel(f.texture.id, m))}`;
      case 'surf': return `a wave every ${f.period} s${f.cliffs ? ', against cliffs' : ''}`;
      case 'geysers': return f.geysers.map((g) => `a geyser ${g.distance} m off, every ${g.interval} min`).join('; ');
      case 'eruptions': return `a far volcano (${f.distance[0]} to ${f.distance[1]} km), about every ${f.interval} min`;
      case 'ice': return (f.sea ? (['iceBoom', 'creak', 'ping'] as const) : (['crack', 'groan'] as const)).map(rate).join('; ');
      case 'shards': return rate('chime');
      case 'glass': return rate('tick');
      case 'snowfall': return rate('snow');
      case 'aurora': return `an aurora, ${pct(c.aurora)} overhead: ${rate('crackle')}`;
      case 'tremors': return `tidal tremors, about ${f.perHour} an hour`;
      case 'sea': return `the water, its swell every ${f.period} s`;
      case 'kelp': return 'the kelp creaking';
      case 'crystalDrips': return 'drips ringing its crystals';
      case 'tones': return `pillars sounding ${f.pitches.join(', ')} Hz`;
      default: return nameOf(f.kind);
    }
  });
  return (
    <details>
      <summary>The figures behind it</summary>
      <div className="st-figures note">
        {([['The place', place], ['Its life', creatures], ['Its water and ground', ground]] as const).map(([title, lines]) => (
          <div key={title} style={{ breakInside: 'avoid' }}>
            <h3>{title}</h3>
            {lines.length === 0 ? <p>Nothing to hear.</p> : lines.map((line, i) => <p key={i}>{line}</p>)}
          </div>
        ))}
      </div>
    </details>
  );
}

const SLIDERS: { title: string; rows: [keyof Hand, string][] }[] = [
  { title: 'Air', rows: [['wind', 'Wind'], ['dust', 'Dust'], ['fog', 'Fog'], ['ash', 'Ash']] },
  { title: 'Falling', rows: [['rain', 'Rain'], ['showery', 'In bursts'], ['sleet', 'Sleet in it'], ['hail', 'Hail'], ['snow', 'Snow']] },
  { title: 'Lightning', rows: [['lightning', 'Over the gate'], ['farStorm', 'A storm far off']] },
  { title: 'On the ground', rows: [['wet', 'Wet'], ['puddles', 'Puddles'], ['snowCover', 'Snow lying']] },
];

export function WeatherTab({ s, set, world, c }: Props) {
  const hand = (patch: Partial<Hand>) => set({ mode: 'hand', hand: { ...s.hand, ...patch } });
  /** Every figure by hand, starting from the weather heard now. */
  const take = () => {
    const w = c.weather;
    set({
      mode: 'hand',
      hand: { wind: w.wind, rain: w.rain, sleet: w.sleet, hail: w.hail, snow: w.snow, dust: w.dust, ash: w.ash, fog: w.fog, lightning: c.lightning, temperature: Math.round(w.temperature), showery: Math.min(1, w.layers.convective * 1.4), methane: w.liquid === 'methane', snowCover: c.snowCover, wet: c.wet, puddles: c.puddles, farStorm: c.farStorm, power: w.power },
    });
  };
  if (s.earth) return <p>No weather reaches the gate room, under the mountain. Pick another planet to hear some.</p>;
  const from = -Math.cos(c.wind.direction);
  return (
    <>
      <h2>The weather</h2>
      <Choices
        label="Weather"
        options={[['own', "The planet's own, now"] as const, ...WEATHERS.map((w) => [w, WEATHER_LABELS[w]] as const), ['hand', 'Every figure by hand'] as const]}
        value={s.mode === 'kind' ? s.kind : s.mode}
        pick={(v) => (v === 'own' ? set({ mode: 'own' }) : v === 'hand' ? s.mode !== 'hand' && take() : set({ mode: 'kind', kind: v }))}
      />
      {world.kind !== 'open' && <p className="note">{world.kind === 'undersea' ? 'Under the sea: the rain is heard on the surface, thunder through the water.' : 'Underground: only thunder, and the wind and the rain where the cave opens to the sky.'}</p>}
      <p className="note">
        Now: wind {c.wind.speed.toFixed(1)} m/s from the {from > 0.3 ? 'right' : from < -0.3 ? 'left' : 'front or back'}, gusts ×{c.wind.gust.toFixed(2)}; rain {pct(Math.min(1, c.weather.rain * c.rainSwing))}; lightning {pct(c.lightning)}; sound travels at {Math.round(c.speed)} m/s; this wind takes {(-20 * Math.log10(landInWind(c.wind.speed).level)).toFixed(1)} dB off the mountains&apos; echoes.
      </p>
      {s.mode === 'hand' ? (
        <>
          <div className="st-figures">
            {SLIDERS.map(({ title, rows }) => (
              <div key={title} style={{ breakInside: 'avoid' }}>
                <h3>{title}</h3>
                {rows.map(([key, label]) => (
                  <Slider key={key} label={label} value={Number(s.hand[key])} step={key === 'lightning' ? 0.1 : 0.01} shown={key === 'wind' ? (v) => `${windSpeed(v, c.weather.power).toFixed(1)} m/s` : pct} set={(v) => hand({ [key]: v })} />
                ))}
                {title === 'Air' && <Slider label="How strong its weather is" value={c.weather.power} min={STORM_POWER[0]} max={STORM_POWER[1]} step={0.1} shown={(v) => `×${v.toFixed(1)}`} set={(power) => hand({ power })} />}
              </div>
            ))}
            <div style={{ breakInside: 'avoid' }}>
              <h3>Warmth</h3>
              <Slider label="Temperature" value={s.hand.temperature} min={-60} max={50} step={1} shown={(v) => `${v} °C`} set={(temperature) => hand({ temperature })} />
              <label className="st-check">
                <input type="checkbox" checked={s.hand.methane} onChange={(e) => hand({ methane: e.target.checked })} />
                Methane rain (a Titan&apos;s)
              </label>
            </div>
          </div>
          <div className="st-row">
            <button type="button" onClick={() => set({ hand: { ...CALM, temperature: s.hand.temperature } })}>
              Clear it all
            </button>
          </div>
        </>
      ) : (
        <div className="st-row">
          <button type="button" onClick={take}>
            Fine-tune this weather
          </button>
        </div>
      )}
    </>
  );
}

export function LibraryTab({ play, on }: { play: (item: Item) => void; on: ReadonlySet<string> }) {
  const [find, setFind] = useState('');
  const wanted = find.trim().toLowerCase();
  const groups = LIBRARY.map((g) => ({ ...g, items: g.items.filter((i) => `${g.name} ${i.name}`.toLowerCase().includes(wanted)) })).filter((g) => g.items.length > 0);
  return (
    <>
      <h2>Every sound, one by one</h2>
      <p className="note">Click to hear one. The steady sounds play alone until clicked again; the others play over what is on.</p>
      <div className="st-row">
        <input type="search" placeholder="Find a sound" aria-label="Find a sound" value={find} onChange={(e) => setFind(e.target.value)} style={{ width: 260 }} />
      </div>
      <div className="st-library">
        {groups.map((g) => (
          <section key={g.name}>
            <h3>{g.name}</h3>
            <p className="note">{g.note}</p>
            <div className="st-row">
              {g.items.map((item) => (
                <button key={item.id} type="button" className={on.has(item.id) ? 'on' : ''} aria-pressed={item.plays === 'on' || item.plays === 'loop' ? on.has(item.id) : undefined} onClick={() => play(item)}>
                  {item.name}
                </button>
              ))}
            </div>
          </section>
        ))}
        {groups.length === 0 && <p>No sound by that name.</p>}
      </div>
    </>
  );
}
