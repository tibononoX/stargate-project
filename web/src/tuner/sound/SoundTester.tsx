// Development page (web/sound.html via soundMain.tsx, not part of the build): the sound tester. Ready-made scenes, any
// planet under any weather (docs/SOUND_PLAN.md), thunder struck where you click, the gate dialled over it, every sound
// of the game one by one, a mixer always in view (solo, mute, a level each), and notes to copy for whoever tunes the
// game. Its choices are kept in this browser.
import { BIOME_LABELS, VARIANT_LABELS, WEATHER_LABELS } from '@stargate/shared';
import { useEffect, useMemo, useRef, useState } from 'react';
import '../../app.css';
import './sound.css';
import { audio } from '../../lib/audio.ts';
import { KEY_HELD } from '../../lib/keyboard/clicks.ts';
import type { Place } from '../../lib/ambience/engine.ts';
import type { Bed } from '../../lib/ambience/score.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { VOLUME_STEP, gainOf, sliderPosition, volumeShown } from '../../lib/volume.ts';
import { GateTab, useGate } from './Gate.tsx';
import type { Item } from './library.ts';
import { GAME_MIX, byHand, type Mix } from '../../lib/ambience/mix.ts';
import { mixLines } from './mix.ts';
import { CharacterTab } from './Character.tsx';
import { Mixer, NotesPanel, notesText, type Notes } from './Mixer.tsx';
import { MixTab, type Which } from './MixTab.tsx';
import { nameOf } from './names.ts';
import { Slider, whenHeard } from './parts.tsx';
import { ALL_SCENES, SCENES } from './scenes.ts';
import { CALM, CANON, DEFAULTS, placeOf, type Setup } from './setup.ts';
import { LibraryTab, PlanetTab, WeatherTab, clock } from './tabs.tsx';
import { ThunderTab } from './Thunder.tsx';

const STORE = 'stargate-sound-tester';
const TABS = [['mix', 'Mix'], ['planet', 'Planet'], ['weather', 'Weather'], ['thunder', 'Thunder'], ['gate', 'Gate'], ['character', 'Character'], ['library', 'Every sound']] as const;
type Kept = { setup: Setup; scene: string; changed: boolean; tab: (typeof TABS)[number][0]; volume: number; ambienceVolume: number; mix: Mix; notes: Notes; saved: { name: string; setup: Setup }[] };
const FIRST: Kept = { setup: ALL_SCENES[0]!.setup, scene: ALL_SCENES[0]!.name, changed: false, tab: 'mix', volume: 0.5, ambienceVolume: 0.7, mix: { ...GAME_MIX }, notes: { text: '', flags: [] }, saved: [] };

function load(): Kept {
  try {
    const kept = { ...FIRST, ...(JSON.parse(localStorage.getItem(STORE) ?? 'null') as Partial<Kept> | null) };
    const whole = (s: Setup): Setup => ({ ...DEFAULTS, ...s, hand: { ...DEFAULTS.hand, ...s.hand } });
    const all = { ...kept, mix: { ...GAME_MIX, ...kept.mix }, setup: whole(kept.setup), saved: kept.saved.map((x) => ({ ...x, setup: whole(x.setup) })) };
    // (A setup this version can't play: a fresh start.)
    placeOf(all.setup).at(Date.now());
    return all;
  } catch {
    return FIRST;
  }
}

const SILENCE = (): Bed[] => [];

/** The sound coming out, as a spectrum (40 Hz to 16 kHz, each octave as wide; before the volume, so a quiet one shows too), on the beat. */
function Spectrum({ volume }: { volume: number }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const turned = useRef(0);
  turned.current = 20 * Math.log10(Math.max(volume, 1e-3));
  useEffect(() => {
    let bins: Float32Array<ArrayBuffer> | null = null;
    let last = 0;
    return onBeat(() => {
      const g = canvas.current?.getContext('2d');
      const from = audio.listen();
      if (!g || !from || performance.now() - last < 45) return;
      last = performance.now();
      bins ??= new Float32Array(from.frequencyBinCount);
      from.getFloatFrequencyData(bins);
      const { width, height } = g.canvas;
      const bars = 60;
      const bin = (k: number) => (40 * 400 ** (k / bars) * from.fftSize) / from.context.sampleRate;
      g.clearRect(0, 0, width, height);
      g.fillStyle = 'rgb(238, 127, 79)';
      for (let k = 0; k < bars; k++) {
        let top = -Infinity;
        for (let i = Math.floor(bin(k)); i <= Math.floor(bin(k + 1)); i++) top = Math.max(top, bins[i] ?? -Infinity);
        // (From -105 to -20 dB.)
        const h = Math.max(0, Math.min(1, (top - turned.current + 105) / 85)) * height;
        g.fillRect((k * width) / bars, height - h, width / bars - 1, h);
      }
    }, 'sound tester spectrum');
  }, []);
  return <canvas ref={canvas} className="st-spectrum" width={300} height={46} title="What is heard: lows on the left, highs on the right" />;
}

export function SoundTester() {
  const [k, setK] = useState(load);
  const keep = (patch: Partial<Kept>) => setK((old) => ({ ...old, ...patch }));
  useEffect(() => localStorage.setItem(STORE, JSON.stringify(k)), [k]);
  const s = k.setup;
  const [playing, setPlaying] = useState(false);

  // The library's steady sounds that are on, in place of the scene while any is.
  const [alone, setAlone] = useState<Readonly<Record<string, Bed>>>({});
  const [looped, setLooped] = useState<readonly string[]>([]);
  const aloneOn = Object.keys(alone).length > 0;

  const place = useMemo(() => placeOf(s), [s]);
  // Each scene picked is a place of its own, even two of the same world, and so is none: what the last one left sounding
  // (a thunder rolls on for most of a minute) goes with it. `arrive`: come to through the gate, as in the game.
  const [take, setTake] = useState({ n: 0, arrive: false });
  // Always there once the sound runs (thunder, the gate and the library play into it); silent of itself when stopped.
  const heard = useMemo<Place>(() => {
    const as = (what: string, rest: Partial<Place> = {}): Place => ({ ...place, key: `${place.key}:${what}`, prompt: true, ...rest });
    if (aloneOn) return as('alone', { beds: () => Object.values(alone) });
    return playing ? as(`scene ${take.n}`, { prompt: !take.arrive }) : as('stopped', { beds: SILENCE });
  }, [place, playing, alone, aloneOn, take]);
  useEffect(() => audio.setAmbience(heard), [heard]);
  useEffect(() => () => audio.setAmbience(null), []);
  useEffect(() => audio.setVolume(k.volume), [k.volume]);
  useEffect(() => audio.setAmbienceVolume(k.ambienceVolume), [k.ambienceVolume]);
  // Yours or the game's, to compare; a fader moved is heard.
  const [which, setWhich] = useState<Which>('mine');
  const setMix = (patch: Partial<Mix>) => {
    keep({ mix: { ...k.mix, ...patch } });
    setWhich('mine');
  };
  useEffect(() => {
    const mix = which === 'mine' ? k.mix : GAME_MIX;
    audio.setByHand(byHand(mix), mix.families.gate ?? 0);
  }, [k.mix, which, playing]);

  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 500);
    return () => clearInterval(timer);
  }, []);
  const { world, env, conditions: c } = useMemo(() => place.at(now), [place, now]);
  useEffect(() => audio.setGatePlace(world), [world]);
  useEffect(() => () => audio.setGatePlace(null), []);
  const gate = useGate(s.earth);
  const loops = [...new Set([...gate.loops, ...looped])].join();
  useEffect(() => audio.setLoops(loops ? loops.split(',') : []), [loops]);

  /** Nothing of what played before: the gate's sounds, the recordings, the library's. */
  const silence = () => {
    gate.still();
    audio.stopOnce();
    setLooped([]);
    setAlone({});
  };
  const listen = (scene: string, setup: Setup, arrive = false) => {
    if (!arrive) silence();
    keep({ scene, setup, changed: false });
    setAlone({});
    setTake((t) => ({ n: t.n + 1, arrive }));
    setPlaying(true);
  };
  const toggle = () => {
    if (!aloneOn && playing) silence();
    setAlone({});
    setTake((t) => ({ ...t, arrive: false }));
    setPlaying(aloneOn || !playing);
  };
  // The space bar plays and stops, but where it already does something.
  const press = useRef(toggle);
  press.current = toggle;
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.code !== 'Space' || (e.target instanceof Element && e.target.closest('button, input, select, textarea, summary'))) return;
      e.preventDefault();
      press.current();
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  }, []);

  const play = (item: Item) => {
    if (item.plays === 'on') setAlone((old) => (old[item.id] ? Object.fromEntries(Object.entries(old).filter(([id]) => id !== item.id)) : { ...old, [item.id]: item.bed() }));
    else if (item.plays === 'loop') setLooped((old) => (old.includes(item.key) ? old.filter((x) => x !== item.key) : [...old, item.key]));
    else
      whenHeard(() => {
        if (item.plays === 'once') for (const hit of item.make(Date.now() + 30, world)) audio.ambiencePlay(hit);
        else if (item.plays === 'key') {
          const key = { key: Math.floor(39 * Math.random()), big: item.big, pan: 1.6 * Math.random() - 0.8 };
          audio.keyStroke({ ...key, way: 'down' });
          audio.keyStroke({ ...key, way: 'up', after: KEY_HELD + 40 * Math.random() });
        } else audio.play(item.key);
      });
  };
  /** A steady rain and nothing else, to strike thunder over: here, or over a forest where no rain is heard as it falls. */
  const makeRain = (rain: number) => {
    const at = s.earth || world.kind !== 'open' ? DEFAULTS : s;
    const steady = { ...CALM, rain, wet: rain > 0 ? 1 : 0, puddles: rain > 0.5 ? 0.6 : 0, showery: 0, temperature: Math.max(8, Math.round(c.weather.temperature)) };
    const setup: Setup = { ...at, mode: 'hand', hand: steady };
    // (More or less of it: the same rain, its strike rolling on.)
    if (k.scene === 'Steady rain' && !k.changed && playing && !aloneOn) keep({ setup });
    else listen('Steady rain', setup);
  };
  const travel = () => {
    const others = ALL_SCENES.filter((x) => x.name !== k.scene && !x.setup.earth);
    const next = others[Math.floor(Math.random() * others.length)]!;
    listen(next.name, next.setup, true);
  };

  const name = k.changed ? `${k.scene}, changed` : k.scene;
  const canon = s.source === 'seed' ? CANON.find((w) => w.seed === s.seed)?.name : undefined;
  const about = s.earth
    ? "Earth: the SGC's gate room, under the mountain"
    : `${canon ? `${canon}: ` : ''}${BIOME_LABELS[env.biome]}, ${VARIANT_LABELS[world.variant].toLowerCase()}; ${s.clock === 'hand' ? clock(s.hour) : 'its own hour'}; ${s.mode === 'hand' ? `${Math.round(c.weather.temperature)} °C` : s.mode === 'kind' ? WEATHER_LABELS[s.kind].toLowerCase() : `its own weather: ${WEATHER_LABELS[c.weather.kind].toLowerCase()}`}`;
  const set = (patch: Partial<Setup>) => keep({ setup: { ...s, ...patch }, changed: true });
  const props = { s, set, world, env, c };
  const [saveAs, setSaveAs] = useState('');
  const moved = mixLines(k.mix, nameOf).length;

  return (
    <div className="st">
      <header className="st-bar">
        <button type="button" className={`st-play${playing || aloneOn ? ' on' : ''}`} onClick={toggle}>
          {aloneOn ? 'Back' : playing ? 'Stop' : 'Play'}
        </button>
        <div className="st-now">
          <strong>{aloneOn ? `Only: ${Object.values(alone).map((b) => nameOf(b.id)).join(', ')}` : name}</strong>
          <span>{aloneOn ? `Back returns to ${name}` : about}</span>
        </div>
        <Spectrum volume={k.volume} />
        <div className="st-volumes">
          <Slider label="Volume" value={sliderPosition(k.volume)} step={VOLUME_STEP} shown={() => `${volumeShown(k.volume)} %`} set={(v) => keep({ volume: gainOf(v) })} />
          <Slider label="Ambience" value={sliderPosition(k.ambienceVolume)} step={VOLUME_STEP} shown={() => `${volumeShown(k.ambienceVolume)} %`} set={(v) => keep({ ambienceVolume: gainOf(v) })} />
        </div>
      </header>

      <nav className="st-scenes" aria-label="Scenes">
        <h2>Scenes</h2>
        <p className="note">Click one to hear it. Space plays and stops.</p>
        {k.saved.length > 0 && <h3>Yours</h3>}
        {k.saved.map((x, i) => (
          <div key={`${i}:${x.name}`} style={{ display: 'flex', gap: 4 }}>
            <button type="button" className={x.name === k.scene && !k.changed ? 'on' : ''} onClick={() => listen(x.name, x.setup)}>
              {x.name}
            </button>
            <button type="button" style={{ width: 'auto' }} aria-label={`Delete ${x.name}`} title="Delete it" onClick={() => keep({ saved: k.saved.filter((_, n) => n !== i) })}>
              ×
            </button>
          </div>
        ))}
        {k.changed && (
          <form
            className="st-row"
            onSubmit={(e) => {
              e.preventDefault();
              const called = saveAs.trim() || name;
              keep({ saved: [...k.saved.filter((x) => x.name !== called), { name: called, setup: s }], scene: called, changed: false });
              setSaveAs('');
            }}
          >
            <input type="search" placeholder="Name your scene" aria-label="Name your scene" value={saveAs} onChange={(e) => setSaveAs(e.target.value)} style={{ width: 140 }} />
            <button type="submit" style={{ width: 'auto' }}>
              Save
            </button>
          </form>
        )}
        {SCENES.map((group) => (
          <div key={group.name}>
            <h3>{group.name}</h3>
            {group.scenes.map((x) => (
              <button key={x.name} type="button" className={x.name === k.scene && !k.changed ? 'on' : ''} onClick={() => listen(x.name, x.setup)}>
                {x.name}
                <small>{x.note}</small>
              </button>
            ))}
          </div>
        ))}
      </nav>

      <main className="st-main">
        <div className="st-tabs" role="tablist">
          {TABS.map(([id, label]) => (
            <button key={id} type="button" role="tab" aria-selected={k.tab === id} className={k.tab === id ? 'on' : ''} onClick={() => keep({ tab: id })}>
              {label}
            </button>
          ))}
        </div>
        {k.tab === 'mix' && <MixTab mix={k.mix} set={setMix} which={which} hear={setWhich} world={world} env={env} seed={s.seed} c={c} rain={k.scene === 'Steady rain' && !k.changed && playing ? s.hand.rain : null} makeRain={makeRain} />}
        {k.tab === 'planet' && <PlanetTab {...props} />}
        {k.tab === 'weather' && <WeatherTab {...props} />}
        {k.tab === 'thunder' && <ThunderTab world={world} env={env} seed={s.seed} c={c} />}
        {k.tab === 'gate' && <GateTab g={gate} earth={s.earth} air={world.air.level} travel={travel} />}
        {k.tab === 'character' && <CharacterTab world={world} c={c} mix={k.mix} set={setMix} />}
        {k.tab === 'library' && <LibraryTab play={play} on={new Set([...Object.keys(alone), ...looped])} />}
      </main>

      <aside className="st-mixer" aria-label="Mixer and notes">
        <Mixer
          world={world}
          place={place.key}
          name={name}
          mix={k.mix}
          set={setMix}
          which={which}
          hear={setWhich}
          changed={moved > 0}
          flag={(what) => keep({ notes: { ...k.notes, flags: [...k.notes.flags, what] } })}
        />
        <NotesPanel
          notes={k.notes}
          mix={k.mix}
          saved={() => keep({ mix: { ...k.mix } })}
          set={(notes) => keep({ notes })}
          copyText={() => notesText(`${name} (${about})`, s, k.mix, k.notes, world)}
          moved={moved}
          clear={() => keep({ mix: { ...GAME_MIX }, notes: { text: '', flags: [] } })}
        />
      </aside>
    </div>
  );
}
