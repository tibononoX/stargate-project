// The world panel: one panel for the scene viewer and the game's planet editor (the owner's request, 2026-12-05:
// "unify the editors ... so we have less to maintain and that changes can spread to both"). Laid out as the world is
// made (docs/PLANET_PLAN.md, the pyramid): the star system, from the seed (its stars, its light, its gas giant),
// then the gate's world in it (its body, its air, its day and year, its land). `full`: every control (admins, the
// viewer), the world set by hand, kept to what it can be unless `possible` is unticked; otherwise what the seed made
// of it, in words (a player names their planet and rolls its seed, nothing more: server access.ts).
import {
  ATMOSPHERE_PRESETS,
  BIOMES,
  BIOME_LABELS,
  GASES,
  GAS_LABELS,
  GIANT_KINDS,
  GIANT_LABELS,
  GIANT_ORBIT_LABELS,
  MOUNTS,
  RADIUS_MAX,
  REALISM_MESSAGES,
  RING_LABELS,
  RING_MATERIALS,
  ROCKS,
  ROCK_LABELS,
  SEASONAL_BIOMES,
  SEASON_LABELS,
  VARIANTS,
  VARIANT_LABELS,
  STELLAR_KIND_NAMES,
  STAR_LAYOUT_NAMES,
  chosenStars,
  giantColor,
  isSeasonal,
  mainClass,
  normalizedGases,
  offsetForHour,
  offsetForYearPhase,
  orbitOfSize,
  planetGiant,
  realismNotes,
  rockOf,
  seasonNow,
  seasonalTemperature,
  seededStars,
  skyClock,
  starChoiceOf,
  starName,
  starSystem,
  sunDeclination,
  surfaceTemperature,
  variantOf,
  withinLimits,
  worldLimits,
  yearLength,
  yearOf,
  yearPhase,
  type Environment,
  type GasGiant,
  type GiantChoice,
  type HoleView,
  type Rgb,
  type StarChoice,
  type StarLayout,
  type StarSystem,
  type StellarKind,
  type Variant,
} from '@stargate/shared';
import { useMemo, useRef, useState, type ReactNode } from 'react';
import { StarMap } from '../StarMap.tsx';
import { StarMapStill } from '../StarMapStill.tsx';
import { Check, Group, LogSlider, Pick, Slider } from './controls.tsx';
import { AirFacts, BodyFacts, DayFacts, LandFacts, SystemFacts, SystemPlanets, duration, percent } from './facts.tsx';

// The controls' keys (lib/look.ts worldValues and editedControls, viewer/conditions.ts controlValues), for the sections' marks: a section shows changed
// when any control in it is.
const STAR_KEYS = ['stars', 'starTemperature', 'insolation'];
export const GIANT_KEYS = ['giant', 'giantSize', 'giantAltitude', 'giantAcross', 'giantTilt', 'giantColor', 'giantStorm', 'rings', 'ringWidth', 'ringOpen'];
const AIR_KEYS = ['sky', 'paintedSky', 'pressure', 'dust', 'haze', 'clouds', ...GASES.map((g) => `gas:${g}`)];
const YEAR_KEYS = ['yearHours', 'yearTilt', 'yearPhase'];
const DAY_KEYS = ['dayLength', 'locked', 'localTime', 'latitude', 'moons', ...YEAR_KEYS];
const LAND_KEYS = ['biome', 'variant', 'rock', 'mount', 'detail'];
const PLANET_KEYS = ['radius', 'possible', ...AIR_KEYS, ...DAY_KEYS, ...LAND_KEYS];
const SYSTEM_KEYS = ['planet', 'seed', ...STAR_KEYS, ...GIANT_KEYS, ...PLANET_KEYS];

const STELLAR_LABELS: Record<StellarKind, string> = {
  main: 'A main-sequence star',
  'brown dwarf': 'A brown dwarf',
  'white dwarf': 'A white dwarf',
  giant: 'A giant',
  supergiant: 'A supergiant',
  'wolf-rayet': 'A Wolf-Rayet star',
  'neutron star': 'A neutron star',
  pulsar: 'A pulsar',
  magnetar: 'A magnetar',
  'black hole': 'A black hole',
};
const LAYOUT_LABELS: Record<StarLayout, string> = {
  single: 'One star',
  'close pair': 'A close pair (the planet circles both)',
  'wide pair': 'A wide pair (a far companion)',
  triple: 'Three (a close pair, a far third)',
};
const STAR_COUNT: Record<StarLayout, number> = { single: 1, 'close pair': 2, 'wide pair': 2, triple: 3 };
const ORDINAL = ['First star', 'Second star', 'Third star'];

const hexOf = ({ r, g, b }: Rgb) => `#${[r, g, b].map((v) => Math.round(v).toString(16).padStart(2, '0')).join('')}`;
const capital = (s: string) => s[0]!.toUpperCase() + s.slice(1);

/** An air's pressure and gases, to tell one from another. */
const airKey = ({ atmosphere: a }: Environment) => JSON.stringify([a.pressure, a.gases]);

export type WorldPanelProps = {
  /** The world shown, and its seed. */
  env: Environment;
  seed: number;
  /** The moment shown (server time, ms): the time of year, the season. */
  now: number;
  /** Every control (admins, the viewer); else the facts. */
  full: boolean;
  /** The sections' ids' prefix (lib/sections.ts keeps each open or closed in this browser): `viewer`, `editor`. */
  ids: string;
  /** A change made by hand: the whole world after it, kept to what it can be when `possible`. */
  onEnv: (next: Environment) => void;
  /** Kept to what such a world can be (shared limits.ts): a box only the full panel shows. */
  possible: boolean;
  onPossible: (possible: boolean) => void;
  /** Whether any of these controls differs from what was saved (their marks in blue); none: nothing marked. */
  ch?: (...keys: string[]) => boolean;
  /** The world whose star system the map draws (the viewer's, with the giant it shows), and that giant as its sky has it. */
  systemEnv?: Environment;
  skyGiant?: GasGiant | null | undefined;
  /** What heads the star system: the seed, the planet picked. */
  top?: ReactNode;
  /** The gas giant's controls, in place of the panel's (the viewer's, placed by hand in its sky). */
  giant?: ReactNode;
  /** Under the sky's choice when it is painted (the editor's colour picker). */
  paintedSky?: ReactNode;
  /** The local time now, set (the editor: the day goes on from there). */
  localTime?: boolean;
  /** The little map opens the stage's; without one, the map over the whole window. */
  onMap?: () => void;
  /** The way back to the world's own (the viewer: the planet's; the editor: the seed's). */
  reset?: { label: string; onClick: () => void; disabled?: boolean };
};

export function WorldPanel(props: WorldPanelProps) {
  const { env, seed, now, full, ids } = props;
  const ch = props.ch ?? (() => false);
  const system = useMemo(() => starSystem(props.systemEnv ?? env, seed), [props.systemEnv, env, seed]);
  const limits = useMemo(() => worldLimits(env, seed), [env, seed]);
  const possible = props.possible;
  // A change by hand, kept within what the world can be (shared limits.ts) unless the box is unticked. What its air was asked
  // to be is kept: a sun dimmed, then as bright as before, gives back the vapour that froze out meanwhile.
  const asked = useRef<{ held: string; air: Pick<Environment['atmosphere'], 'pressure' | 'gases'> } | null>(null);
  const apply = (next: Environment) => {
    if (!possible) return props.onEnv(next);
    const now = airKey(env);
    const { pressure, gases } = next.atmosphere;
    const air = airKey(next) === now && asked.current?.held === now ? asked.current.air : { pressure, gases };
    const held = withinLimits({ ...next, atmosphere: { ...next.atmosphere, ...air } }, seed);
    asked.current = { held: airKey(held), air };
    props.onEnv(held);
  };
  const setEnv = (patch: Partial<Environment>) => apply({ ...env, ...patch });
  const id = (name: string) => `${ids}:${name}`;
  const [map, setMap] = useState(false);
  const world = { env: props.systemEnv ?? env, seed, giant: props.skyGiant };

  return (
    <Group id={id('system')} title="Star system" changed={ch(...SYSTEM_KEYS)}>
      {props.top}
      <StarMapStill {...world} onOpen={props.onMap ?? (() => setMap(true))} />
      {map && <StarMap {...world} place="stage" onClose={() => setMap(false)} />}
      <SystemFacts system={system} />
      <SystemPlanets {...world} />
      {full && (
        <Group id={id('star')} title="Stars" changed={ch(...STAR_KEYS)}>
          <StarsEditor env={env} seed={seed} system={system} onEnv={apply} ch={ch} />
        </Group>
      )}
      {full && (
        <Group id={id('giant')} title="Gas giant" changed={ch(...GIANT_KEYS)}>
          {props.giant ?? <GiantEditor env={env} seed={seed} onEnv={apply} ch={ch} />}
        </Group>
      )}
      <Group id={id('planet')} title="Planet (the gate's world)" changed={ch(...PLANET_KEYS)} tip="The weather, the puddles and the snow follow this world's air, warmth and biome, through their own cycles.">
        {full && (
          <Check
            label="Possible"
            changed={ch('possible')}
            checked={possible}
            shown={possible ? 'kept to what it can be' : 'anything goes'}
            title="Its air no more of a gas than its warmth holds, no clouds without air, big enough to hold its air (shared limits.ts)"
            onChange={props.onPossible}
          />
        )}
        <Group id={id('body')} title="Its body" changed={ch('radius')}>
          {full && <BodyEditor env={env} system={system} least={possible ? limits.radius[0] : 0.1} ch={ch} onEnv={apply} setEnv={setEnv} />}
          <BodyFacts system={system} env={env} />
        </Group>
        <Group id={id('air')} title="Sky and atmosphere" changed={ch(...AIR_KEYS)}>
          {full ? <AirEditor env={env} limits={possible ? limits : null} ch={ch} setEnv={setEnv} paintedSky={props.paintedSky} /> : <AirFacts env={env} />}
          <p className="vw-note">
            Mean temperature {Math.round(surfaceTemperature(env))} °C.
            {realismNotes(env).map((n) => ` ${REALISM_MESSAGES[n]}`)}
            {full && !limits.airborne && possible && ' No air: no clouds, haze or dust.'}
          </p>
        </Group>
        <Group id={id('day')} title="Day, year and moons" changed={ch(...DAY_KEYS)}>
          {full ? (
            <DayEditor env={env} seed={seed} now={now} ids={ids} ch={ch} localTime={!!props.localTime} setEnv={setEnv} />
          ) : (
            <DayFacts env={env} seed={seed} now={now} />
          )}
        </Group>
        <Group id={id('landscape')} title="Landscape" changed={ch(...LAND_KEYS)}>
          {full ? <LandEditor env={env} seed={seed} now={now} ch={ch} setEnv={setEnv} /> : <LandFacts env={env} seed={seed} now={now} />}
        </Group>
        {props.reset && (
          <button type="button" className="vw-reset" onClick={props.reset.onClick} disabled={props.reset.disabled}>
            {props.reset.label}
          </button>
        )}
      </Group>
    </Group>
  );
}

/**
 * The star system set by hand (admins; shared stars.ts `chosenStars`): how its stars are laid out, each one's kind
 * (a main-sequence star's temperature, a black hole's disc), how far apart; the planet's light comes from them, its
 * colour set to theirs. It starts from the stars shown (the seed's); "The seed's stars" goes back to them.
 */
function StarsEditor({ env, seed, system, onEnv, ch }: { env: Environment; seed: number; system: StarSystem; onEnv: (next: Environment) => void; ch: (...keys: string[]) => boolean }) {
  const choice: StarChoice = env.stars ?? starChoiceOf(system);
  const count = STAR_COUNT[choice.layout];
  const list = Array.from({ length: count }, (_, i) => choice.stars[i] ?? { kind: 'main' as const });
  // The planet's light takes the colour of the stars chosen (the scene draws it from env.star).
  const setChoice = (next: StarChoice) => onEnv({ ...env, stars: next, star: { ...env.star, temperature: chosenStars(next, seed).light.temperature } });
  const setStar = (i: number, kind: StellarKind) => {
    const shown = system.stars[i];
    const stars = list.map((s, k) => (k !== i ? s : kind === 'main' ? { kind, temperature: Math.min(45000, Math.max(2400, shown?.kind === 'main' ? shown.temperature : 5600)) } : kind === 'black hole' ? { kind, disc: true } : { kind }));
    setChoice({ ...choice, stars });
  };
  const patchStar = (i: number, patch: Partial<StarChoice['stars'][number]>) => setChoice({ ...choice, stars: list.map((s, k) => (k === i ? { ...s, ...patch } : s)) });
  const wide = choice.layout === 'wide pair';
  const separation = system.separation;
  const reset = () => {
    const { stars: _stars, ...rest } = env;
    onEnv({ ...rest, star: { ...env.star, temperature: seededStars(seed).light.temperature } });
  };
  return (
    <>
      <Pick<StarLayout>
        label="Layout"
        changed={ch('stars')}
        value={choice.layout}
        options={STAR_LAYOUT_NAMES.map((l) => [l, LAYOUT_LABELS[l]] as const)}
        // A new layout: its own usual separation (a close pair's is a wide pair's thousandth).
        onChange={(layout) => setChoice({ layout, stars: Array.from({ length: STAR_COUNT[layout] }, (_, i) => list[i] ?? { kind: 'main' }) })}
      />
      {list.map((s, i) => (
        <div key={i} className="vw-star">
          <Pick<StellarKind> label={ORDINAL[i]!} changed={ch('stars')} value={s.kind} options={STELLAR_KIND_NAMES.map((k) => [k, STELLAR_LABELS[k]] as const)} onChange={(kind) => setStar(i, kind)} />
          {s.kind === 'main' && (
            <Slider
              label="Its surface"
              changed={ch('stars')}
              value={Math.log10(s.temperature ?? system.stars[i]?.temperature ?? 5600)}
              min={Math.log10(2400)}
              max={Math.log10(45000)}
              step={0.001}
              shown={`${s.temperature ?? system.stars[i]?.temperature} K, class ${mainClass(s.temperature ?? system.stars[i]?.temperature ?? 5600)}`}
              onChange={(v) => patchStar(i, { temperature: Math.round(Math.pow(10, v) / 10) * 10 })}
            />
          )}
          {s.kind === 'black hole' && <Check label="Its disc" changed={ch('stars')} checked={s.disc !== false} shown={s.disc !== false ? 'glowing: its light' : 'quiet: no light'} onChange={(disc) => patchStar(i, { disc })} />}
          {s.kind === 'black hole' && s.disc !== false && (
            <Pick<'' | HoleView>
              label="Seen"
              changed={ch('stars')}
              value={s.view ?? ''}
              options={[['', `By the seed (${system.stars[i]?.view === 'face' ? 'face on' : 'edge on'})`], ['edge', 'Edge on: its light bent over it'], ['face', 'Face on: a vortex']] as const}
              onChange={(view) => {
                const { view: _old, ...rest } = s;
                setChoice({ ...choice, stars: list.map((t, k) => (k === i ? (view ? { ...rest, view } : rest) : t)) });
              }}
            />
          )}
          {system.stars[i] && s.kind !== 'main' && <p className="vw-note">{capital(starName(system.stars[i]!))}.</p>}
        </div>
      ))}
      {choice.layout !== 'single' && (
        <LogSlider
          label={wide ? 'Its companion, away' : 'The pair, apart'}
          changed={ch('stars')}
          value={separation}
          lo={wide ? 1 : -2}
          hi={wide ? Math.log10(5000) : Math.log10(2)}
          shown={`${separation < 1 ? separation.toFixed(separation < 0.1 ? 3 : 2) : Math.round(separation)} AU`}
          // Held to where its planets' orbits last (shared system.ts).
          note={wide ? ((choice.separation ?? separation) < separation * 0.98 ? 'any nearer, it would pull its planets away' : undefined) : (choice.separation ?? separation) > separation * 1.02 ? 'any wider, its planets could not circle both' : undefined}
          onChange={(v) => setChoice({ ...choice, separation: Math.min(5000, Math.max(0.01, v)) })}
        />
      )}
      <LogSlider
        label="Light on the planet × Earth's"
        changed={ch('insolation')}
        value={env.star.insolation}
        lo={-2}
        hi={Math.log10(5)}
        shown={`${+env.star.insolation.toFixed(2)} (${system.orbit.distance < 0.1 ? system.orbit.distance.toFixed(3) : system.orbit.distance.toFixed(2)} AU out)`}
        onChange={(insolation) => onEnv({ ...env, star: { ...env.star, insolation: Math.max(0.01, insolation) } })}
      />
      <button type="button" className="vw-reset" onClick={reset} disabled={!env.stars}>
        The seed&apos;s stars
      </button>
    </>
  );
}

/** Its size (Earth = 1): what holds its air, and what follows (gravity, core, field). */
function BodyEditor({ env, system, least, ch, onEnv, setEnv }: { env: Environment; system: StarSystem; least: number; ch: (...keys: string[]) => boolean; onEnv: (next: Environment) => void; setEnv: (patch: Partial<Environment>) => void }) {
  const body = system.planet;
  const min = Math.max(0.1, Math.ceil(least * 100) / 100);
  return (
    <>
      <Slider
        label="Radius"
        changed={ch('radius')}
        value={body.radius}
        min={min}
        max={RADIUS_MAX}
        step={0.01}
        shown={`× ${body.radius.toFixed(2)} Earth${env.body || env.world === 'earth' ? '' : " (its seed's)"}`}
        note={min > 0.1 ? `at least × ${min.toFixed(2)} to hold its air` : undefined}
        onChange={(radius) => setEnv({ body: { radius } })}
      />
      <button
        type="button"
        className="vw-reset"
        onClick={() => {
          const { body: _body, ...rest } = env;
          onEnv(rest);
        }}
        disabled={!env.body}
      >
        Its seed&apos;s size
      </button>
    </>
  );
}

/** Its air: a preset, the sky computed or painted, the pressure, each gas, the dust, haze and clouds. */
function AirEditor({ env, limits, ch, setEnv, paintedSky }: { env: Environment; limits: ReturnType<typeof worldLimits> | null; ch: (...keys: string[]) => boolean; setEnv: (patch: Partial<Environment>) => void; paintedSky: ReactNode }) {
  const air = env.atmosphere;
  const mix = normalizedGases(air);
  const setAir = (patch: Partial<Environment['atmosphere']>) => setEnv({ atmosphere: { ...air, ...patch } });
  return (
    <>
      <Pick
        label="Preset"
        value=""
        options={[['', 'Choose...'], ...Object.entries(ATMOSPHERE_PRESETS).map(([k, p]) => [k, p.label] as const)] as const}
        onChange={(k) => k && setEnv({ atmosphere: structuredClone(ATMOSPHERE_PRESETS[k as keyof typeof ATMOSPHERE_PRESETS].atmosphere) })}
      />
      <Pick label="Sky" changed={ch('sky')} value={env.sky} options={[['atmosphere', 'Computed from the air'], ['painted', 'Painted by day']] as const} onChange={(sky) => setEnv({ sky })} />
      {env.sky === 'painted' && paintedSky}
      <LogSlider label="Pressure" changed={ch('pressure')} value={air.pressure} lo={-4} hi={2} zero shown={air.pressure <= 0 ? 'none' : `${+air.pressure.toPrecision(2)} bar`} onChange={(pressure) => setAir({ pressure })} />
      {GASES.map((gas) => (
        <LogSlider
          key={gas}
          label={GAS_LABELS[gas]}
          changed={ch(`gas:${gas}`)}
          value={air.gases[gas]}
          lo={-6}
          hi={0}
          zero
          shown={percent(mix[gas])}
          note={limits && limits.gases[gas] < 0.5 ? `at most ${percent(limits.gases[gas])}${gas === 'h2o' ? '' : ` at ${Math.round(limits.temperature)} °C`}: more condenses` : undefined}
          onChange={(v) => setAir({ gases: { ...air.gases, [gas]: v } })}
        />
      ))}
      <Slider label="Dust" changed={ch('dust')} value={air.dust} min={0} max={1} step={0.01} shown={`${Math.round(air.dust * 100)} %`} onChange={(dust) => setAir({ dust })} />
      <Slider label="Haze" changed={ch('haze')} value={air.haze} min={0} max={1} step={0.01} shown={`${Math.round(air.haze * 100)} %`} onChange={(haze) => setAir({ haze })} />
      <Slider label="Clouds" changed={ch('clouds')} value={air.clouds} min={0} max={1} step={0.01} shown={`${Math.round(air.clouds * 100)} %`} onChange={(clouds) => setAir({ clouds })} />
    </>
  );
}

/** Its day (length, the local time, the gate's latitude), its moons, its year and seasons. */
function DayEditor({ env, seed, now, ids, ch, localTime, setEnv }: { env: Environment; seed: number; now: number; ids: string; ch: (...keys: string[]) => boolean; localTime: boolean; setEnv: (patch: Partial<Environment>) => void }) {
  const hour = skyClock(env, seed, now).hour;
  const year = yearOf(env, seed);
  const phase = yearPhase(env, seed, now);
  const season = seasonNow(env, seed, now);
  const setYear = (patch: Partial<typeof year>) => setEnv({ year: { ...year, ...patch } });
  return (
    <>
      <LogSlider
        label="Length of a day"
        changed={ch('dayLength')}
        value={env.day.minutes}
        lo={Math.log10(2)}
        hi={Math.log10(1440)}
        shown={duration(env.day.minutes)}
        // The local time stays where it is: only the pace of the day changes.
        onChange={(v) => {
          const minutes = Math.min(1440, Math.max(2, v));
          setEnv({ day: { ...env.day, minutes, offset: offsetForHour(minutes, hour, now) } });
        }}
      />
      <Check
        label="Tidally locked"
        changed={ch('locked')}
        checked={env.day.locked !== undefined}
        title="One face always towards its star: the sun stands still, no seasons; the stars turn once a year."
        // Locked where the gate's hour is now (its longitude from the point under the sun), or turning again.
        onChange={(on) => setEnv({ day: on ? { ...env.day, locked: Math.round(((hour - 12) * 15) * 10) / 10 } : (({ locked: _locked, ...day }) => day)(env.day) })}
      />
      {env.day.locked !== undefined && (
        <Slider
          label="Where the gate stands"
          changed={ch('locked')}
          value={env.day.locked}
          min={-180}
          max={180}
          step={0.5}
          shown={`${Math.round(skyClock(env, seed, now).sun.altitude)}° sun`}
          onChange={(locked) => setEnv({ day: { ...env.day, locked } })}
        />
      )}
      {localTime && env.day.locked === undefined && (
        <Slider
          label="Local time now"
          changed={ch('localTime')}
          value={hour}
          min={0}
          max={23.99}
          step={0.05}
          shown={`${String(Math.floor(hour)).padStart(2, '0')}:${String(Math.floor((hour % 1) * 60)).padStart(2, '0')}, then the day goes on`}
          onChange={(h) => setEnv({ day: { ...env.day, offset: offsetForHour(env.day.minutes, h, now) } })}
        />
      )}
      <Slider label="Latitude of the gate" changed={ch('latitude')} value={env.day.latitude} min={-80} max={80} step={1} shown={`${Math.round(env.day.latitude * 10) / 10}°`} onChange={(latitude) => setEnv({ day: { ...env.day, latitude } })} />
      <Slider label="Moons" changed={ch('moons')} value={env.moons} min={0} max={3} step={1} onChange={(moons) => setEnv({ moons })} />
      <Group id={`${ids}:year`} title="Year and seasons" changed={ch(...YEAR_KEYS)} tip={`Some lands take their season's look: ${SEASONAL_BIOMES.map((b) => BIOME_LABELS[b].replace(/ \(.*\)$/, '').toLowerCase()).join(', ')}.`}>
        <LogSlider
          label="Length of a year"
          changed={ch('yearHours')}
          value={year.hours}
          lo={0}
          hi={Math.log10(2000)}
          shown={yearLength(year.hours)}
          // The time of year stays where it is: only the pace of the year changes.
          onChange={(v) => {
            const hours = Math.min(2000, Math.max(1, v));
            setYear({ hours, offset: offsetForYearPhase(hours, phase, now) });
          }}
        />
        <Slider label="Tilt of the axis" changed={ch('yearTilt')} value={year.tilt} min={0} max={90} step={0.5} shown={`${year.tilt}°${year.tilt < 3 ? ': no seasons' : ''}`} onChange={(tilt) => setYear({ tilt })} />
        <Slider
          label="Time of year"
          changed={ch('yearPhase')}
          value={phase}
          min={0}
          max={0.999}
          step={0.002}
          shown={`${season ? SEASON_LABELS[season] : 'No seasons'} (day ${Math.floor(phase * ((year.hours * 60) / env.day.minutes)) + 1} of ${Math.max(1, Math.round((year.hours * 60) / env.day.minutes))})`}
          onChange={(p) => setYear({ offset: offsetForYearPhase(year.hours, p, now) })}
        />
        <p className="vw-note">
          Sun {Math.round(90 - Math.abs(env.day.latitude - sunDeclination(env, seed, now)))}° up at noon, {Math.round(seasonalTemperature(env, seed, now))} °C now{planetGiant(seed, env) ? " (on its gas giant's year and tilt)" : ''}.
        </p>
      </Group>
    </>
  );
}

/** Its land: the biome, its look (a seasonal one's follows its year), the bedrock, how the gate stands, the detail. */
function LandEditor({ env, seed, now, ch, setEnv }: { env: Environment; seed: number; now: number; ch: (...keys: string[]) => boolean; setEnv: (patch: Partial<Environment>) => void }) {
  const season = seasonNow(env, seed, now);
  return (
    <>
      <Pick label="Biome" changed={ch('biome')} value={env.biome} options={BIOMES.map((b) => [b, BIOME_LABELS[b]] as const)} onChange={(biome) => setEnv({ biome, variant: undefined })} />
      {isSeasonal(env.biome) ? (
        <p className="vw-note">Its look follows the seasons of its year: {season ? `${SEASON_LABELS[season].toLowerCase()} now` : 'no seasons on an upright planet'}.</p>
      ) : (
        <Pick
          label="Look"
          changed={ch('variant')}
          value={env.variant && (VARIANTS[env.biome] as readonly string[]).includes(env.variant) ? env.variant : ''}
          options={[['', `By the seed (${VARIANT_LABELS[variantOf({ ...env, variant: undefined }, seed)]})`], ...(VARIANTS[env.biome] as readonly Variant[]).map((v) => [v, VARIANT_LABELS[v]] as const)] as const}
          onChange={(v) => setEnv({ variant: v || undefined })}
        />
      )}
      <Pick
        label="Bedrock"
        changed={ch('rock')}
        tip="The usual rock is the seed's, among its biome's rocks those its crust can make: granite and slate only where moving plates and water made them, limestone only where seas stood, sandstone only with air; basalt anywhere."
        value={env.rock ?? ''}
        options={[['', `Usual (${ROCK_LABELS[rockOf({ ...env, rock: undefined }, seed)]})`], ...ROCKS.map((r) => [r, ROCK_LABELS[r]] as const)] as const}
        onChange={(rock) => setEnv({ rock: rock || undefined })}
      />
      <Pick label="Gate stands" changed={ch('mount')} value={env.mount} options={MOUNTS.map((m) => [m, m === 'ramp' ? 'On a platform with steps' : 'Sunk in the ground'] as const)} onChange={(mount) => setEnv({ mount })} />
      <Slider label="Detail" changed={ch('detail')} value={env.detail} min={0} max={1} step={0.05} shown={`${Math.round(env.detail * 100)} %`} onChange={(detail) => setEnv({ detail })} />
    </>
  );
}

/**
 * The gas giant the world orbits, set by hand (admins): the seed's, none, or one chosen part by part (its model,
 * size and so orbit, colour, tilt, storm, rings), each part not chosen the seed's; it moves in the sky as any does.
 */
function GiantEditor({ env, seed, onEnv, ch }: { env: Environment; seed: number; onEnv: (next: Environment) => void; ch: (...keys: string[]) => boolean }) {
  const chosen = env.giant;
  const seeds = planetGiant(seed, { ...env, world: undefined });
  const shown = planetGiant(seed, env);
  const setGiant = (next: Environment['giant']) => {
    const { giant: _giant, ...rest } = env;
    onEnv({ ...rest, ...(next === undefined ? {} : { giant: next }) });
  };
  const choice: GiantChoice = typeof chosen === 'object' ? chosen : {};
  const setPart = (patch: Partial<GiantChoice>) => setGiant({ ...choice, ...patch });
  const without = (key: keyof GiantChoice) => {
    const { [key]: _gone, ...rest } = choice;
    setGiant(rest);
  };
  const mode = chosen === undefined ? 'seed' : chosen === 'none' ? 'none' : 'chosen';
  const rings = choice.rings;
  return (
    <>
      <Pick
        label="It orbits"
        changed={ch('giant')}
        value={mode}
        options={[['seed', `The seed's (${seeds ? GIANT_LABELS[seeds.kind] : 'no giant'})`], ['none', 'No giant'], ['chosen', 'A giant of my choosing']] as const}
        onChange={(v) => setGiant(v === 'seed' ? undefined : v === 'none' ? 'none' : {})}
      />
      {mode === 'chosen' && shown && (
        <>
          <Pick label="Model" changed={ch('giant')} value={choice.kind ?? ''} options={[['', `The seed's (${GIANT_LABELS[shown.kind]})`], ...GIANT_KINDS.map((k) => [k, GIANT_LABELS[k]] as const)] as const} onChange={(k) => (k ? setPart({ kind: k }) : without('kind'))} />
          <Slider label="Size in the sky" changed={ch('giantSize')} value={shown.size} min={45} max={620} step={5} shown={`${Math.round(shown.size)} px, ${GIANT_ORBIT_LABELS[orbitOfSize(shown.size)]}`} onChange={(size) => setPart({ size })} />
          <label className={ch('giantColor') ? 'vw-row vw-changed' : 'vw-row'}>
            <span>Colour</span>
            <input type="checkbox" checked={choice.color !== undefined} onChange={(e) => (e.target.checked ? setPart({ color: hexOf(giantColor(shown)) }) : without('color'))} title="A colour of my choosing" />
            <input type="color" value={choice.color ?? hexOf(giantColor(shown))} disabled={choice.color === undefined} onChange={(e) => setPart({ color: e.target.value })} />
          </label>
          <Slider label="Tilt" changed={ch('giantTilt')} value={shown.tilt} min={-70} max={70} step={1} shown={`${Math.round(shown.tilt)}°`} onChange={(tilt) => setPart({ tilt })} />
          <Pick label="Great storm" changed={ch('giantStorm')} value={choice.storm === undefined ? '' : choice.storm ? 'yes' : 'no'} options={[['', `The seed's (${shown.spot ? 'one' : 'none'})`], ['yes', 'One'], ['no', 'None']] as const} onChange={(v) => (v ? setPart({ storm: v === 'yes' }) : without('storm'))} />
          <Pick
            label="Rings"
            changed={ch('rings')}
            value={rings === undefined ? '' : rings === 'none' ? 'none' : (rings.material ?? '')}
            options={[['', `The seed's (${shown.rings ? RING_LABELS[shown.rings.material] : 'none'})`], ['none', 'None'], ...RING_MATERIALS.map((m) => [m, capital(RING_LABELS[m])] as const)] as const}
            onChange={(v) => (!v ? without('rings') : v === 'none' ? setPart({ rings: 'none' }) : setPart({ rings: { ...(typeof rings === 'object' ? rings : {}), material: v } }))}
          />
          {typeof rings === 'object' && shown.rings && (
            <>
              <Slider label="Ring width" changed={ch('ringWidth')} value={shown.rings.outer - shown.rings.inner} min={0.05} max={2} step={0.01} shown={`× ${(shown.rings.outer - shown.rings.inner).toFixed(2)} its radius`} onChange={(width) => setPart({ rings: { ...rings, width } })} />
              <Slider label="Rings open" changed={ch('ringOpen')} value={shown.rings.open} min={0.02} max={0.6} step={0.01} shown={`${Math.round(shown.rings.open * 100)} %`} onChange={(open) => setPart({ rings: { ...rings, open } })} />
            </>
          )}
          <p className="vw-note">Each part left to the seed is rolled by it; the giant rises, sets or sways in the sky as any does.</p>
        </>
      )}
    </>
  );
}
