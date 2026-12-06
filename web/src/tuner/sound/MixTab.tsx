// The sound tester's mix: a fader for each family of sounds, how much the rest gives way to thunder and to the gate, and
// one strike over a steady rain again and again, to judge them by ear.
import { seededRandom, type Environment } from '@stargate/shared';
import { useEffect, useRef, useState } from 'react';
import { audio } from '../../lib/audio.ts';
import { stormBase, thunderAir, thunderOf, type Conditions } from '../../lib/ambience/score.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';
import { FAMILIES, dipShown, gateDipShown, type Mix } from './mix.ts';
import { Choices, Slider, dB, whenHeard } from './parts.tsx';

/** How long between two strikes (s): the last one's roll mostly gone. */
const EVERY = 12;
const RAINS = [['0', 'No rain'], ['0.3', 'Light rain'], ['0.6', 'Rain'], ['1', 'Downpour']] as const;

export type Which = 'mine' | 'game';

export function MixTab({ mix, set, which, hear, world, env, seed, c, rain, makeRain }: { mix: Mix; set: (patch: Partial<Mix>) => void; which: Which; hear: (which: Which) => void; world: SoundWorld; env: Environment; seed: number; c: Conditions; /** The steady rain heard now, if it is one. */ rain: number | null; makeRain: (rain: number) => void }) {
  const [strike, setStrike] = useState({ km: 1, id: 1 });
  const [repeat, setRepeat] = useState(false);
  const [turns, setTurns] = useState(false);
  const play = (km: number, id: number) =>
    whenHeard(() => {
      const pan = 0.8 * (seededRandom(id, 5)() - 0.5);
      const thunder = thunderOf(seed, id, km, c.speed, pan, 'ground', thunderAir(env.atmosphere, c.speed), stormBase(world, c));
      audio.ambiencePlay({ id: `mix:${Date.now()}`, at: Date.now() + 500, voice: 'thunder', pan, thunder });
    });
  // Each strike as the page is by then (its faders, its planet).
  const again = useRef(() => {});
  again.current = () => {
    if (turns) hear(which === 'mine' ? 'game' : 'mine');
    play(strike.km, strike.id);
  };
  useEffect(() => {
    if (!repeat) return;
    const timer = setInterval(() => again.current(), EVERY * 1000);
    return () => clearInterval(timer);
  }, [repeat]);
  const pick = (km: number, id = strike.id) => {
    setStrike({ km, id });
    play(km, id);
  };
  return (
    <>
      <h2>The mix</h2>
      <p className="note">Set it until it sounds right, then press Copy my notes (under the mixer) and paste them to Claude: they hold every figure you moved.</p>
      <div className="st-figures st-families">
        <div className="st-faders">
          <h3>Louder or quieter</h3>
          {FAMILIES.map((f) => (
            <Slider key={f.id} label={f.name} title={`${f.name}: ${f.note}`} value={mix.families[f.id] ?? 0} min={-18} max={18} step={1} shown={(v) => (v === 0 ? 'as it is' : dB(v))} set={(v) => set({ families: { ...mix.families, [f.id]: v } })} />
          ))}
        </div>
        <div className="st-faders">
          <h3>Dampening</h3>
          <Slider label="Under thunder" title="How far the rain, the wind and the rest drop while a close strike sounds" value={mix.dip} max={2} step={0.125} shown={(v) => (v === 1 ? `${dipShown(1)}, as it is` : dipShown(v))} set={(dip) => set({ dip })} />
          <Slider label="Under the gate" title="How far the soundscape drops under the kawoosh, and the gate room's under the alarm" value={mix.gateDip} max={2} step={0.25} shown={(v) => (v === 1 ? `${gateDipShown(1)}, as it is` : gateDipShown(v))} set={(gateDip) => set({ gateDip })} />
          <p className="note">All the way left is off. Under thunder: only strikes within 2.5 km, heard from the next strike on.</p>
          <h3>Far thunder</h3>
          <Slider label="At 10 km" title="Thunder far off, louder or quieter; as it is at 1 km and nearer" value={mix.far} min={-18} max={18} step={1} shown={(v) => (v === 0 ? 'as it is' : dB(v))} set={(far) => set({ far })} />
          <p className="note">The closest strikes already play near the loudest the game allows: to bring them out, lower the rain rather than raise the thunder.</p>
        </div>
      </div>

      <h3>Try it: one strike over a steady rain</h3>
      <Choices label="Rain" options={RAINS} value={rain === null ? null : (String(rain) as (typeof RAINS)[number][0])} pick={(v) => makeRain(Number(v))} />
      <div className="st-row">
        <Choices label="The strike" options={['0.3', '1', '3', '8', '15'].map((km) => [km, `Strike at ${km} km`] as const)} value={String(strike.km)} pick={(km) => pick(Number(km))} />
        <button type="button" title="Another flash at the same distance: some are far stronger than others" onClick={() => pick(strike.km, Date.now() & 0x7fffffff)}>
          Another strike
        </button>
      </div>
      <label className="st-check">
        <input
          type="checkbox"
          checked={repeat}
          onChange={(e) => {
            setRepeat(e.target.checked);
            if (e.target.checked) play(strike.km, strike.id);
          }}
        />
        Strike again every {EVERY} seconds, the same strike
      </label>
      <br />
      <label className="st-check">
        <input type="checkbox" checked={turns} disabled={!repeat} onChange={(e) => setTurns(e.target.checked)} />
        Take turns: your mix, then the game&apos;s
      </label>
      {repeat && turns && (
        <p role="status">
          Now: <strong>{which === 'mine' ? 'your mix' : "the game's mix"}</strong>
        </p>
      )}
    </>
  );
}
