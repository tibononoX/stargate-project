// The scene viewer, at /viewer (for admins, on the hub; its own chunk): a planet's
// landscape and gate under conditions picked by hand: the biome and its look or season, the hour and day, the
// weather (its kind, and any of its and its clouds' numbers by hand: WeatherEditor.tsx), the puddles (the puddle tool: how full, a flood, the rain on them), the air, the star, the moons, the gas
// giant (its kind, size, place, tilt, colour, storm and rings, as the full planet editor offers them), the gate open
// or shut, the screen, and what draws it (the graphics card, as in the game, or the browser); its soundscape, under the
// game's master volume (its slider over the top of the scene, as on the gate page) with a mixer (lib/ambience/, docs/SOUND_PLAN.md: where each phase of the
// sound is heard). Starts from any planet
// (or any seed); the choices are kept in this browser. Not indexed by search engines. Its star system and world
// are the world panel's (features/world/WorldPanel.tsx), the game's planet editor's too: one panel for both.
import {
  GIANT_LABELS,
  RING_MATERIALS,
  biomeColors,
  environmentSchema,
  OLD_DEFAULT,
  planetEnvironment,
  planetGiant,
  skyClock,
  withinLimits,
  type Environment,
  type GiantKind,
  type RingMaterial,
  type WeatherKind,
} from '@stargate/shared';
import { useEffect, useMemo, useRef, useState } from 'react';
import { Group, Pick, SeedRow, Slider } from '../features/world/controls.tsx';
import { useFind } from '../features/world/find.ts';
import { GateControls, WeatherControls } from '../features/world/LookControls.tsx';
import { StageView } from '../features/world/StageView.tsx';
import { useMoment } from '../features/world/useMoment.ts';
import { WorldPanel } from '../features/world/WorldPanel.tsx';
import { AmbienceMixer } from '../features/AmbienceMixer.tsx';
import { AllOpen } from '../features/Section.tsx';
import { webgl2Available } from '../features/useGlCanvas.ts';
import { useMasterVolume } from '../features/VolumeControl.tsx';
import { api, type Planet } from '../lib/api.ts';
import { lightingLines, validLighting, type GateLighting } from '../lib/gateLighting.ts';
import { LIVE_LOOK, sameAir, type Look } from '../lib/look.ts';
import { worldOf } from '../lib/planetDetails.ts';
import { planetClock } from '../lib/state.ts';
import { useStore } from '../lib/store.ts';
import { validTweaks } from '../lib/weatherTweaks.ts';
import {
  GIANT_KINDS, GIANT_SIZE, changedControls, withGiant, controlValues, decodeShort, decodeView, earthOrNot, encodeShort, giantFor, hourAndDay, presetName, readPresets, savePreset,
  type GiantChoice, type Preset, type RingsChoice, type ShortView,
} from './conditions.ts';
import { GateLightControls, useGateLighting } from './GateLightControls.tsx';

const STORE = 'stargate-scene-viewer';
/** The presets saved in this browser: named sets of the viewer's choices. */
const PRESETS = 'stargate-scene-viewer-presets';

const FRAMES = {
  'Desktop 1920 × 1080': [1920, 1080],
  'Laptop 1366 × 768': [1366, 768],
  'Tablet 1024 × 768': [1024, 768],
  'Phone 390 × 844': [390, 844],
} as const;
type FrameName = keyof typeof FRAMES;

/** How it is looked at (lib/look.ts), and the viewer's own choices. */
type Settings = Look & {
  planetId: number | null;
  seed: number;
  env: Environment | null;
  giant: GiantChoice;
  frame: FrameName;
  /** Drawn by the graphics card (WebGL2, as in the game) or by the browser (SVG); null: as the player's own setting. */
  gl: boolean | null;
  /** The preset last saved or loaded (what the highlighted controls differ from); null: none, the planet's own. */
  preset?: string | null;
  /** The world kept to what it can be (shared limits.ts): on unless unticked. */
  possible?: boolean;
  /** The gate's light by hand (lib/gateLighting.ts): what differs from the game's. */
  lighting?: Partial<GateLighting>;
};

/** The choices a preset keeps (all of them but which preset is open). */
const choices = ({ preset: _, ...rest }: Settings): Settings => rest;

/** Whether stored choices are ones the viewer can show (a preset from this browser's storage, which anything can write). */
function validSettings(v: unknown): v is Settings {
  const x = v as Partial<Settings> | null;
  if (!x || typeof x !== 'object') return false;
  if (typeof x.seed !== 'number' || !(x.seed >= 1) || (x.planetId !== null && typeof x.planetId !== 'number')) return false;
  if (typeof x.frame !== 'string' || !(x.frame in FRAMES) || !x.giant || typeof x.giant !== 'object' || !x.water || typeof x.water !== 'object') return false;
  if (!validTweaks(x.tweaks)) return false;
  return x.env === null || environmentSchema.safeParse(x.env).success;
}

function loadPresets(): Preset<Settings>[] {
  try {
    return readPresets(localStorage.getItem(PRESETS), validSettings).map((p) => ({ ...p, settings: { ...DEFAULTS, ...p.settings, water: { ...DEFAULTS.water, ...p.settings.water }, lighting: validLighting(p.settings.lighting) } }));
  } catch {
    return [];
  }
}

const DEFAULTS: Settings = {
  ...LIVE_LOOK,
  planetId: null,
  seed: 1234,
  env: null,
  giant: { mode: 'seed' },
  frame: 'Desktop 1920 × 1080',
  gl: null,
  possible: true,
};

/**
 * A view shared by link, if the page was opened from one: it wins over what was kept. Short links
 * (`/viewer#1_...`), and the first, longer ones (`/viewer#v=...`).
 */
function fromLink(): Settings | null {
  const hash = location.hash.slice(1);
  const long = /^v=([A-Za-z0-9_-]+)$/.exec(hash);
  const view: ShortView | null = long ? decodeView(long[1]!) : /^[0-9a-z_.-]+$/.test(hash) ? decodeShort(hash, Object.keys(FRAMES)) : null;
  if (!view) return null;
  // Opened, the link's part goes from the address bar (edits are kept as usual from then on).
  history.replaceState(null, '', location.pathname);
  return {
    ...DEFAULTS,
    planetId: view.planetId,
    seed: view.seed,
    env: view.env,
    hour: 12,
    at: view.at,
    live: false,
    weather: view.weather as WeatherKind | '',
    giant: view.giant,
    open: view.open,
    chevrons: view.chevrons,
    frame: view.frame in FRAMES ? (view.frame as FrameName) : DEFAULTS.frame,
    water: view.water ? { on: true, ...view.water } : DEFAULTS.water,
    ...(view.tweaks ? { tweaks: view.tweaks } : {}),
  };
}

function load(): Settings {
  const shared = fromLink();
  if (shared) return shared;
  try {
    const kept = JSON.parse(localStorage.getItem(STORE) ?? '{}') as Partial<Settings>;
    return { ...DEFAULTS, ...kept, water: { ...DEFAULTS.water, ...kept.water }, tweaks: validTweaks(kept.tweaks) ? kept.tweaks : undefined, lighting: validLighting(kept.lighting) };
  } catch {
    return DEFAULTS;
  }
}

export function SceneViewer() {
  const [s, setS] = useState<Settings>(load);
  // What draws the scene: the viewer's choice, else the player's own setting (Settings > Display), as the game does.
  const playerCard = useStore((st) => st.settings.graphicsCard);
  // Its sound plays under the game's master volume, and is muted with it.
  const { heard, toggle: toggleSound } = useMasterVolume();
  const card = s.gl ?? playerCard;
  const cardHere = useMemo(() => webgl2Available(), []);
  const [planets, setPlanets] = useState<Planet[]>([]);
  // The seeds left behind by the quick roll, the last one first to go back to.
  const [trail, setTrail] = useState<{ planetId: number | null; seed: number }[]>([]);
  const panel = useRef<HTMLDivElement>(null);
  const [query, setQuery] = useState('');
  const found = useFind(panel, query);
  const set = (patch: Partial<Settings>) => setS((old) => ({ ...old, ...patch }));
  const [presets, setPresets] = useState<Preset<Settings>[]>(loadPresets);
  const active = presets.find((p) => p.name === s.preset) ?? null;
  const [presetText, setPresetText] = useState(s.preset ?? '');
  const keepPresets = (list: Preset<Settings>[]) => {
    setPresets(list);
    localStorage.setItem(PRESETS, JSON.stringify(list));
  };

  useEffect(() => localStorage.setItem(STORE, JSON.stringify(s)), [s]);
  useGateLighting(s.lighting);
  // Kept out of search engines, and titled while it is open.
  useEffect(() => {
    const meta = document.createElement('meta');
    meta.name = 'robots';
    meta.content = 'noindex';
    document.head.append(meta);
    const title = document.title;
    document.title = 'Stargate: scene viewer';
    return () => {
      meta.remove();
      document.title = title;
    };
  }, []);
  useEffect(() => {
    api.planets().then(setPlanets, () => setPlanets([]));
  }, []);

  const planet = planets.find((p) => p.id === s.planetId) ?? null;
  const seed = planet ? planet.seed : s.seed;
  const base = useMemo(
    // (Earth's is the real one.)
    () => (planet ? worldOf(planet).env : planetEnvironment({ seed: s.seed, colors: { ...OLD_DEFAULT, sky: '#87ceeb' } })),
    [planet, s.seed],
  );
  const env = s.env ?? base;
  // What the highlighted controls differ from: the preset saved or loaded last, else the planet's own as the viewer opens it.
  const saved: Settings = active ? active.settings : { ...DEFAULTS, planetId: s.planetId, seed: s.seed };
  const savedPlanet = planets.find((p) => p.id === saved.planetId) ?? null;
  const savedEnv = useMemo(
    () =>
      saved.env ??
      (savedPlanet ? worldOf(savedPlanet).env : planetEnvironment({ seed: saved.seed, colors: { ...OLD_DEFAULT, sky: '#87ceeb' } })),
    [saved.env, saved.seed, savedPlanet],
  );
  // The same object while nothing it comes from changes: the scene is built again whenever its colours change (with
  // Live on, a new object each second rebuilt the whole scene each second).
  const colors = useMemo(() => (planet && !planet.alarm ? planet.colors : { ...biomeColors(env, seed), sky: planet?.colors.sky ?? '#87ceeb' }), [planet, env, seed]);
  // Kept to what such a world can be (shared limits.ts), unless unticked: what is changed brings the rest within
  // (the world panel's, features/world/WorldPanel.tsx).
  const possible = s.possible ?? true;
  // The world with the giant chosen here in it (conditions.ts withGiant): the system the map and the facts show is
  // the sky's, the gate's world a moon of the giant drawn.
  const systemEnv = useMemo(() => withGiant(env, s.giant), [env, s.giant]);
  const moment = useMoment(env, s, set);
  const { now, picked } = moment;
  const savedPicked = saved.at !== null ? hourAndDay(savedEnv, saved.at) : { hour: saved.hour, days: saved.days };
  const changes = sameAir(changedControls(controlValues(s, env, picked), controlValues(saved, savedEnv, savedPicked)), env, savedEnv);
  /** Whether any of these controls differs from the saved preset (a section's title shows it). */
  const ch = (...keys: string[]) => keys.some((k) => changes.has(k));
  const changedClass = (key: string) => (changes.has(key) ? 'vw-row vw-changed' : 'vw-row');
  const name = presetName(presetText);
  const replacing = name !== '' && name !== s.preset && presets.some((p) => p.name === name);
  const savePresetNow = () => {
    if (!name) return;
    keepPresets(savePreset(presets, name, choices(s)));
    set({ preset: name });
    setPresetText(name);
  };
  const loadPreset = (n: string) => {
    const p = presets.find((q) => q.name === n);
    if (!p) return;
    setS({ ...p.settings, preset: p.name });
    moment.stop();
    setPresetText(p.name);
  };
  const deletePreset = () => {
    if (!active || !window.confirm(`Delete the preset "${active.name}"? It is kept only in this browser: it can't be brought back.`)) return;
    keepPresets(presets.filter((p) => p.name !== active.name));
    set({ preset: null });
    setPresetText('');
  };
  const giant = useMemo(() => giantFor(s.giant, seed, env), [s.giant, seed, env]);
  // The giant the planet itself shows (its seed's, or its world's set by hand): what "the planet's own" means.
  const ownGiant = useMemo(() => planetGiant(seed, env), [seed, env]);
  const clock = skyClock(env, seed, now);
  const giantKind = s.giant.mode === 'kind' ? s.giant : null;
  const setGiant = (patch: Partial<Extract<GiantChoice, { mode: 'kind' }>>) =>
    set({ giant: { mode: 'kind', kind: ownGiant?.kind ?? 'jovian', size: 300, altitude: 25, across: -0.3, tilt: 12, ...giantKind, ...patch } });
  const rings = giantKind?.rings;
  const setRings = (patch: Partial<Exclude<RingsChoice, 'none'>>) => setGiant({ rings: { ...(rings && rings !== 'none' ? rings : {}), ...patch } });
  // What the giant drawn has now (the rolled parts where none is chosen), for the sliders to start from.
  const drawn = giant ?? ownGiant;
  // The hour, set from the panel or the time bar under the render: a tidally locked world's never moves (moving it
  // moves the gate across the world, as the panel's Star system › Planet › Day's "Where the gate stands" does).
  const moveGate = (hour: number) => set({ env: { ...env, day: { ...env.day, locked: Math.round(((((hour - 12) * 15 + 540) % 360) - 180) * 10) / 10 } } });
  /** Another planet or seed, at the hour it was here: held, playing or live as it was. */
  const goTo = (to: { planetId: number | null; seed: number }) => {
    const there = planets.find((p) => p.id === to.planetId);
    set({ ...to, env: null, ...moment.keepHour(there ? worldOf(there).env : planetEnvironment({ seed: to.seed, colors: { ...OLD_DEFAULT, sky: '#87ceeb' } })) });
  };
  const roll = () => {
    setTrail((t) => [...t.slice(-49), { planetId: s.planetId, seed: s.seed }]);
    goTo({ planetId: null, seed: 1 + Math.floor(Math.random() * 1_000_000) });
  };
  const back = () => {
    const last = trail[trail.length - 1];
    if (!last) return;
    setTrail((t) => t.slice(0, -1));
    goTo(last);
  };
  // The share link: this exact view (planet, conditions, moment), in the link itself.
  const [shared, setShared] = useState<{ link: string; copied: boolean } | null>(null);
  const share = () => {
    const view = { planetId: s.planetId, seed, env: s.env ? env : null, at: now, weather: s.weather, giant: s.giant, open: s.open, chevrons: s.chevrons, frame: s.frame, ...(s.water.on ? { water: { puddles: s.water.puddles, flood: s.water.flood, rain: s.water.rain } } : {}), ...(s.tweaks && Object.keys(s.tweaks).length > 0 ? { tweaks: s.tweaks } : {}) };
    const link = `${location.origin}/viewer#${encodeShort(view, Object.keys(FRAMES))}`;
    navigator.clipboard?.writeText(link).then(
      () => setShared({ link, copied: true }),
      () => setShared({ link, copied: false }),
    ) ?? setShared({ link, copied: false });
  };

  return (
    <div className="vw">
      <StageView
        className="vw-stage"
        env={env}
        seed={seed}
        sky={colors.sky}
        colors={colors}
        look={s}
        set={set}
        moment={moment}
        screen={FRAMES[s.frame]}
        card={card}
        systemEnv={systemEnv}
        giant={giant}
        name={planet?.name}
        sound
        character
        dhd={planet?.dialMode !== 'earth'}
        onLockedHour={moveGate}
      />

      <aside ref={panel} className={found === null ? 'vw-panel world-panel' : 'vw-panel world-panel vw-finding'}>
        <header className="vw-head">
          <h1 className="vw-unseen">Scene viewer</h1>
          <button type="button" className="vw-reset vw-roll" onClick={roll} title="Another star system, from a new seed">
            New seed
          </button>
          <button type="button" className="vw-reset" onClick={back} disabled={trail.length === 0} title="Back to the one before" aria-label="Back to the seed before">
            ‹
          </button>
          <input type="search" value={query} placeholder="Find a setting" aria-label="Find a setting" onChange={(e) => setQuery(e.target.value)} onKeyDown={(e) => e.key === 'Escape' && setQuery('')} />
        </header>
        {found === 0 && <p className="vw-none">No setting has that name.</p>}
        <AllOpen value={found !== null}>
        <Group id="viewer:presets" title="Presets">
          <Pick
            label="Preset"
            value={active ? active.name : ''}
            options={[['', presets.length ? (active ? 'None (the planet\'s own)' : 'Choose a preset...') : 'None saved yet'], ...presets.map((p) => [p.name, p.name] as const)] as const}
            onChange={(n) => (n ? loadPreset(n) : (set({ preset: null }), setPresetText('')))}
          />
          <label className="vw-row vw-preset-save">
            <span>Name</span>
            <input type="text" value={presetText} maxLength={40} placeholder="A name for these settings" onChange={(e) => setPresetText(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && savePresetNow()} />
            <button type="button" className={changes.size > 0 || name !== (s.preset ?? '') ? 'vw-save' : undefined} onClick={savePresetNow} disabled={!name}>
              {replacing ? 'Replace' : 'Save'}
            </button>
          </label>
          {/* (One line whatever it says: the panel must not jump while a slider is moved.) */}
          <p className={changes.size > 0 ? 'vw-note vw-status vw-unsaved' : 'vw-note vw-status'}>
            {replacing
              ? 'Saving replaces the preset of that name.'
              : changes.size > 0
                ? `${changes.size} changed, in blue${active ? `, from "${active.name}"` : ''}`
                : active
                  ? `As saved in "${active.name}".`
                  : "The planet's own settings."}
          </p>
          <div className="vw-buttons">
            <button type="button" className="vw-reset" onClick={() => setS({ ...saved, preset: s.preset ?? null })} disabled={changes.size === 0}>
              {active ? 'Back to the saved' : "Back to the planet's own"}
            </button>
            <button type="button" className="vw-reset" onClick={deletePreset} disabled={!active}>
              Delete
            </button>
            <button type="button" className="vw-reset vw-share-button" onClick={share} title="A link to this exact view, to send to a friend">
              Share
            </button>
          </div>
          {shared && (
            <div className="vw-share">
              <span>{shared.copied ? 'Link copied: send it to a friend.' : 'Copy this link:'}</span>
              <input readOnly value={shared.link} onFocus={(e) => e.target.select()} autoFocus={!shared.copied} />
            </div>
          )}
        </Group>
        <WorldPanel
          ids="viewer"
          env={env}
          seed={seed}
          now={now}
          full
          possible={possible}
          onPossible={(v) => set({ possible: v, ...(v && s.env ? { env: withinLimits(s.env, seed) } : {}) })}
          onEnv={(next) => set({ env: next.world === 'earth' ? earthOrNot(next) : next })}
          ch={ch}
          systemEnv={systemEnv}
          skyGiant={giant}
          onMap={() => set({ view: 'system' })}
          top={
            <>
              <Pick<string>
                label="Planet"
                changed={ch('planet')}
                value={String(s.planetId ?? '')}
                // (Earth first, then by name.)
                options={[['', 'Any seed'], ...[...planets].sort((a, b) => Number(b.alarm) - Number(a.alarm) || a.name.localeCompare(b.name)).map((p) => [String(p.id), p.name] as const)]}
                onChange={(id) => goTo({ planetId: id ? Number(id) : null, seed: s.seed })}
              />
              {!planet && <SeedRow seed={s.seed} changed={ch('seed')} onSeed={(seed) => goTo({ planetId: null, seed })} />}
            </>
          }
          giant={
            <>
          <Pick
            label="Giant" changed={ch('giant')}
            value={s.giant.mode === 'kind' ? s.giant.kind : s.giant.mode}
            options={[['seed', `Its own: ${ownGiant ? GIANT_LABELS[ownGiant.kind] : 'none'}`], ['none', 'None'], ...GIANT_KINDS.map((k) => [k, GIANT_LABELS[k]] as const)] as const}
            onChange={(v) => (v === 'seed' || v === 'none' ? set({ giant: { mode: v } }) : setGiant({ kind: v as GiantKind }))}
          />
          {giantKind && drawn && (
            <>
              <Slider label="Size" changed={ch('giantSize')} value={Math.min(GIANT_SIZE[1], Math.max(GIANT_SIZE[0], giantKind.size))} min={GIANT_SIZE[0]} max={GIANT_SIZE[1]} step={5} shown={`${giantKind.size} px`} onChange={(size) => setGiant({ size })} />
              <Slider label="Altitude" changed={ch('giantAltitude')} value={giantKind.altitude} min={-10} max={80} step={1} shown={`${giantKind.altitude}°`} onChange={(altitude) => setGiant({ altitude })} />
              <Slider label="Across" changed={ch('giantAcross')} value={giantKind.across} min={-1} max={1} step={0.01} onChange={(across) => setGiant({ across })} />
              <Slider label="Tilt" changed={ch('giantTilt')} value={giantKind.tilt} min={-70} max={70} step={1} shown={`${giantKind.tilt}°`} onChange={(tilt) => setGiant({ tilt })} />
              <label className={changedClass('giantColor')}>
                <span>Colour</span>
                <input type="checkbox" checked={giantKind.color !== undefined} onChange={(e) => setGiant({ color: e.target.checked ? (drawn.bands[0]?.color ?? '#c99a6b') : undefined })} title="Its own colours, or one chosen" />
                <input type="color" value={giantKind.color ?? drawn.bands[0]?.color ?? '#c99a6b'} onChange={(e) => setGiant({ color: e.target.value })} />
              </label>
              <Pick
                label="Storm" changed={ch('giantStorm')}
                value={giantKind.storm === undefined ? '' : giantKind.storm ? 'on' : 'off'}
                options={[['', `Rolled (${drawn.spot ? 'one' : 'none'})`], ['on', 'A great storm'], ['off', 'None']] as const}
                onChange={(v) => setGiant({ storm: v === '' ? undefined : v === 'on' })}
              />
              <Pick
                label="Rings" changed={ch('rings')}
                value={rings === undefined ? '' : rings === 'none' ? 'none' : (rings.material ?? drawn.rings?.material ?? 'icy')}
                options={[['', `Rolled (${drawn.rings && !giantKind.rings ? drawn.rings.material : giantKind.rings ? 'its own' : 'none'})`], ['none', 'None'], ...RING_MATERIALS.map((m) => [m, `${m[0]!.toUpperCase()}${m.slice(1)}`] as const)] as const}
                onChange={(v) => setGiant({ rings: v === '' ? undefined : v === 'none' ? 'none' : { ...(rings && rings !== 'none' ? rings : {}), material: v as RingMaterial } })}
              />
              {rings !== undefined && rings !== 'none' && drawn.rings && (
                <>
                  <Slider label="Ring width" changed={ch('ringWidth')} value={rings.width ?? +(drawn.rings.outer - drawn.rings.inner).toFixed(2)} min={0.05} max={2} step={0.01} shown={`${+(rings.width ?? drawn.rings.outer - drawn.rings.inner).toFixed(2)} radii`} onChange={(width) => setRings({ width })} />
                  <Slider label="Rings open" changed={ch('ringOpen')} value={rings.open ?? drawn.rings.open} min={0.02} max={0.6} step={0.01} shown={(rings.open ?? drawn.rings.open).toFixed(2)} onChange={(open) => setRings({ open })} />
                </>
              )}
              <p className="vw-note">Placed by hand: it stays where it is put.</p>
            </>
          )}
            </>
          }
          reset={{ label: "Back to the planet's own", onClick: () => set({ env: null }), disabled: !s.env }}
        />

        <Group closed id="viewer:time" title="Time" changed={ch('live', 'hour', 'days')}>
          <label className={changedClass('live')}>
            <span>Live</span>
            <input type="checkbox" checked={s.live} onChange={(e) => (e.target.checked ? moment.goLive() : moment.hold())} />
            <output>{planetClock(clock.hour)}</output>
          </label>
          {env.day.locked !== undefined ? (
            // A tidally locked world's hour never moves: moving it moves the gate across the world (Star system ›
            // Planet › Day's "Where the gate stands").
            <Slider
              label="Hour"
              changed={ch('locked')}
              value={clock.hour}
              min={0}
              max={24}
              step={0.05}
              shown={`${planetClock(clock.hour)}, for good`}
              onChange={moveGate}
            />
          ) : (
            <Slider label="Hour" changed={ch('hour')} value={picked.hour} min={0} max={24} step={0.05} shown={planetClock(picked.hour)} onChange={(hour) => moment.pick(hour, picked.days)} />
          )}
          <Slider
            label="Day" changed={ch('days')}
            value={picked.days}
            min={-30}
            max={30}
            step={1}
            shown={`${picked.days >= 0 ? '+' : ''}${picked.days}`}
            onChange={(days) => moment.pick(picked.hour, days)}
          />
        </Group>

        <Group id="viewer:weather" title="Weather" changed={ch('weather', 'aurora', 'waterOn', 'puddles', 'flood', 'rain') || [...changes].some((k) => k.startsWith('tw:'))}>
          <WeatherControls ids="viewer" env={env} seed={seed} now={now} look={s} set={set} full ch={ch} />
        </Group>

        <Group closed id="viewer:gate" title="Gate" changed={ch('open', 'chevrons')}>
          <GateControls look={s} set={set} ch={ch} />
        </Group>

        <Group
          closed
          id="viewer:gatelight"
          title="Gate light"
          changed={!!lightingLines(s.lighting ?? {})}
          tip="How strongly the event horizon, the kawoosh and the lit chevrons light the world and the gate itself; 100 % is what their lamps give. Open the gate or light its chevrons above, and go to a night hour to see it best. It only changes this viewer, until saved as new defaults, which can be done where the game is made; elsewhere, Copy changes writes the numbers out."
        >
          <GateLightControls lighting={s.lighting ?? {}} onChange={(lighting) => set({ lighting })} />
        </Group>

        <Group
          id="viewer:sound"
          title="Sound"
          tip="The planet's ambient sound under these conditions, under the master volume and its mute over the top of the scene (the game's own: Settings > Sound, where the ambient sound's share of it is set). Each layer can be muted here, for listening."
        >
          <label className="vw-row">
            <span>Soundscape</span>
            <input type="checkbox" checked={heard > 0} onChange={toggleSound} />
          </label>
          {heard > 0 && <AmbienceMixer />}
        </Group>

        <Group closed id="viewer:drawing" title="Drawing" changed={ch('gl', 'frame')}>
          <Pick
            label="Drawn by" changed={ch('gl')}
            tip="The graphics card draws the whole scene, as in the game. The browser draws a simpler one, as the game does with that setting off: no clouds, only a grey sky, and no aurora."
            value={s.gl === null ? '' : s.gl ? 'card' : 'browser'}
            options={[['', `My setting: ${playerCard ? 'the graphics card' : 'the browser'}`], ['card', 'The graphics card (WebGL2)'], ['browser', 'The browser (SVG)']] as const}
            onChange={(v) => set({ gl: v === '' ? null : v === 'card' })}
          />
          {card && !cardHere && <p className="vw-note">This browser has no WebGL2: the browser draws it, as the game would here.</p>}
          <Pick label="Screen" changed={ch('frame')} value={s.frame} options={Object.keys(FRAMES).map((f) => [f as FrameName, f] as const)} onChange={(frame) => set({ frame })} />
        </Group>

        <button type="button" className="vw-reset" onClick={() => setS({ ...DEFAULTS, planetId: s.planetId, preset: s.preset ?? null })}>
          Reset everything
        </button>
        </AllOpen>
      </aside>
    </div>
  );
}
