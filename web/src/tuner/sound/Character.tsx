// The sound tester's character: every ground walked, run, jumped and climbed on, in the scene now chosen (its air, its
// water, its echo, its cold), yours or another player's, dry to soaked. Sent as the game's own cues (lib/character/cues.ts).
import type { Figure } from '@stargate/shared';
import { useEffect, useRef, useState } from 'react';
import { sayCue, type SurfaceKind } from '../../lib/character/cues.ts';
import { underfoot } from '../../lib/ambience/foley.ts';
import type { Conditions } from '../../lib/ambience/score.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';
import type { Mix } from '../../lib/ambience/mix.ts';
import { MATERIAL_NAMES } from './names.ts';
import { Choices, Slider, dB, whenHeard } from './parts.tsx';
import { GROUNDS, ONCE, PACES, onceOf, stepOf, type Once, type Pace, type Timed, type Who } from './walks.ts';

/** How many walk at once when a crowd does: as many as the game draws. */
const CROWD = 24;

export function CharacterTab({ world, c, mix, set }: { world: SoundWorld; c: Conditions; mix: Mix; set: (patch: Partial<Mix>) => void }) {
  const [figure, setFigure] = useState<Figure>('man');
  const [whose, setWhose] = useState<'own' | 'other'>('own');
  const [away, setAway] = useState(5);
  const [wet, setWet] = useState(0);
  const [going, setGoing] = useState<{ on: SurfaceKind; pace: Pace; crowd: boolean } | null>(null);
  const timers = useRef(new Set<ReturnType<typeof setTimeout>>());
  const later = (ms: number, then: () => void) => {
    const timer = setTimeout(() => {
      timers.current.delete(timer);
      then();
    }, ms);
    timers.current.add(timer);
  };
  const send = (cues: Timed[]) => {
    for (const { after, cue } of cues) later(1000 * after, () => sayCue(cue));
  };
  // (Another player's, that far to the right of yours, which stands before the gate.)
  const who: Who = { who: whose === 'own' ? '' : 'another', figure, x: whose === 'own' ? 0 : away, z: 6, wet };
  const now = useRef(who);
  now.current = who;

  useEffect(() => {
    if (!going) return;
    let over = false;
    const walk = (of: () => Who, start: number) => {
      const step = (i: number) => {
        if (over) return;
        send(stepOf(going.on, going.pace, i, of(), Math.random));
        later(1000 * PACES[going.pace].step * (0.97 + 0.06 * Math.random()), () => step(i + 1));
      };
      later(start, () => step(0));
    };
    whenHeard(() => {
      if (over) return;
      if (!going.crowd) walk(() => now.current, 0);
      else for (let k = 0; k < CROWD; k++) walk(() => ({ ...now.current, who: `crowd${k}`, figure: k % 2 ? 'man' : 'woman', x: 14 * ((k * 0.618) % 1) - 7, z: 8 * ((k * 0.382) % 1) }), 800 * Math.random());
    });
    const all = timers.current;
    return () => {
      over = true;
      for (const timer of all) clearTimeout(timer);
      all.clear();
    };
  }, [going]);

  const once = (on: SurfaceKind, what: Once) => whenHeard(() => send(onceOf(on, what, who, Math.random)));
  const toggle = (on: SurfaceKind, pace: Pace, crowd = false) => setGoing(going && going.on === on && going.pace === pace && going.crowd === crowd ? null : { on, pace, crowd });
  const air = world.kind === 'undersea' ? 'Heard through the water here.' : world.air.level === 0 ? 'There is no air here: yours come only through your own boots and body, the others not at all.' : world.air.level < 0.5 ? `The air here is thin: it carries them ${Math.round(-20 * Math.log10(world.air.level))} dB fainter than on Earth.` : 'Heard through the air and the echo of the scene now chosen.';
  return (
    <>
      <h2>The character on every ground</h2>
      <p className="note">
        {air} Sneak, walk, run and sprint go on until clicked again. Snow follows the scene&apos;s warmth ({Math.round(c.weather.temperature)} °C): it creaks under about -5 °C and turns to slush in a thaw.
      </p>
      <div className="st-row">
        <Choices label="Who" options={[['man', 'The man'], ['woman', 'The woman']]} value={figure} pick={setFigure} />
        <Choices label="Whose" options={[['own', 'Yours'], ['other', "Another player's"]]} value={whose} pick={setWhose} />
      </div>
      {whose === 'other' && <Slider label="How far from you" value={away} min={1} max={15} step={0.5} shown={(v) => `${v} m`} set={setAway} />}
      <Slider label="How wet the ground is" value={wet} set={setWet} />
      <div className="st-library">
        {GROUNDS.map((on) => {
          const made = underfoot(on, wet, c.weather.temperature).map(([material]) => MATERIAL_NAMES[material].toLowerCase());
          const trim = mix.trims[`on:${on}`] ?? 0;
          return (
            <section key={on}>
              <h3>{MATERIAL_NAMES[on]}</h3>
              {made.join() !== MATERIAL_NAMES[on].toLowerCase() && <p className="note">Now: {made.join(', ')}</p>}
              <div className="st-row">
                {(Object.keys(PACES) as Pace[]).map((pace) => (
                  <button key={pace} type="button" className={going?.on === on && going.pace === pace && !going.crowd ? 'on' : ''} aria-pressed={going?.on === on && going.pace === pace && !going.crowd} onClick={() => toggle(on, pace)}>
                    {PACES[pace].name}
                  </button>
                ))}
                {(Object.keys(ONCE) as Once[]).map((what) => (
                  <button key={what} type="button" onClick={() => once(on, what)}>
                    {ONCE[what]}
                  </button>
                ))}
              </div>
              <Slider label="Louder or quieter" value={trim} min={-18} max={18} step={1} shown={(v) => (v === 0 ? '0 dB' : dB(v))} set={(v) => set({ trims: { ...mix.trims, [`on:${on}`]: v } })} />
            </section>
          );
        })}
      </div>
      <h3>The rest of him</h3>
      {['foley:cloth', 'foley:gear', 'foley:breath', 'foley:effort', 'foley:switch'].map((key) => (
        <Slider key={key} label={{ 'foley:cloth': 'Cloth', 'foley:gear': 'Gear', 'foley:breath': 'Breath', 'foley:effort': 'Efforts', 'foley:switch': 'Flashlight' }[key]} value={mix.trims[key] ?? 0} min={-18} max={18} step={1} shown={(v) => (v === 0 ? '0 dB' : dB(v))} set={(v) => set({ trims: { ...mix.trims, [key]: v } })} />
      ))}
      <div className="st-row">
        <button type="button" className={going?.crowd ? 'on' : ''} aria-pressed={going?.crowd ?? false} onClick={() => toggle('gravel', 'walk', true)}>
          {CROWD} players walking on gravel
        </button>
      </div>
      <p className="note">All of it louder or quieter: the Mix tab, The character. What you change goes in your notes.</p>
    </>
  );
}
