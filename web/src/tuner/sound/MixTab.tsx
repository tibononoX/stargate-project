// The sound tester's mix: a fader for each family of sounds, how much the rest gives way to thunder and to the gate, and
// one strike over a steady rain again and again, to judge them by ear.
import { seededRandom, type Environment } from '@stargate/shared';
import { useEffect, useRef, useState } from 'react';
import { audio } from '../../lib/audio.ts';
import { stormBase, inWater, thunderAir, thunderOf, type Conditions } from '../../lib/ambience/score.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';
import { cellBreaking } from './cell.ts';
import { GAME_MIX, type Mix } from '../../lib/ambience/mix.ts';
import { FAMILIES, dipShown, gateDipShown } from './mix.ts';
import { Choices, Slider, dB, whenHeard } from './parts.tsx';

/** How long between two strikes, or two outbreaks of a cell (s): the last one's roll mostly gone. */
const EVERY = { strike: 12, cell: 50 };
const RAINS = [['0', 'No rain'], ['0.3', 'Light rain'], ['0.6', 'Rain'], ['1', 'Downpour']] as const;

export type Which = 'mine' | 'game';

export function MixTab({ mix, set, which, hear, world, env, seed, c, rain, makeRain }: { mix: Mix; set: (patch: Partial<Mix>) => void; which: Which; hear: (which: Which) => void; world: SoundWorld; env: Environment; seed: number; c: Conditions; /** The steady rain heard now, if it is one. */ rain: number | null; makeRain: (rain: number) => void }) {
  const [strike, setStrike] = useState({ km: 1, id: 1, cell: false });
  const [repeat, setRepeat] = useState(false);
  const [turns, setTurns] = useState(false);
  const every = strike.cell ? EVERY.cell : EVERY.strike;
  const play = ({ km, id, cell }: typeof strike) =>
    whenHeard(() => {
      const pan = 0.8 * (seededRandom(id, 5)() - 0.5);
      if (cell) {
        // (The first flash's delay left out.)
        const now = Date.now();
        const struck = cellBreaking(world, env, seed, c, km, pan, id, now);
        const early = Math.min(...struck.map((s) => s.hit.at)) - now - 1500;
        for (const { hit } of struck) audio.ambiencePlay({ ...hit, at: hit.at - early });
        return;
      }
      const thunder = inWater(world, thunderOf(seed, id, km, c.speed, pan, 'ground', thunderAir(env.atmosphere, c.speed), stormBase(world, c)));
      audio.ambiencePlay({ id: `mix:${Date.now()}`, at: Date.now() + 500, voice: 'thunder', pan, thunder });
    });
  // Each strike as the page is by then (its faders, its planet).
  const again = useRef(() => {});
  again.current = () => {
    if (turns) hear(which === 'mine' ? 'game' : 'mine');
    play(strike);
  };
  useEffect(() => {
    if (!repeat) return;
    const timer = setInterval(() => again.current(), every * 1000);
    return () => clearInterval(timer);
  }, [repeat, every]);
  const pick = (change: Partial<typeof strike>) => {
    const next = { ...strike, ...change };
    setStrike(next);
    play(next);
  };
  return (
    <>
      <h2>The mix</h2>
      <p className="note">Set it until it sounds right, then save it as the game&apos;s, or copy your notes (under the mixer). What you move of one world&apos;s own birds or fish stays in your notes: another&apos;s are not the same.</p>
      <div className="st-figures st-families">
        <div className="st-faders">
          <h3>Louder or quieter</h3>
          {FAMILIES.map((f) => (
            <Slider key={f.id} label={f.name} title={`${f.name}: ${f.note}`} value={mix.families[f.id] ?? 0} min={-18} max={18} step={1} shown={(v) => (v === (GAME_MIX.families[f.id] ?? 0) ? 'as it is' : dB(v))} set={(v) => set({ families: { ...mix.families, [f.id]: v } })} />
          ))}
        </div>
        <div className="st-faders">
          <h3>Dampening</h3>
          <Slider label="Under thunder" title="How far the rain, the wind and the rest drop while a close strike sounds" value={mix.dip} max={2} step={0.125} shown={(v) => (v === GAME_MIX.dip ? `${dipShown(v)}, as it is` : dipShown(v))} set={(dip) => set({ dip })} />
          <Slider label="Under the gate" title="How far the soundscape drops under the kawoosh, and the gate room's under the alarm" value={mix.gateDip} max={2} step={0.25} shown={(v) => (v === GAME_MIX.gateDip ? `${gateDipShown(v)}, as it is` : gateDipShown(v))} set={(gateDip) => set({ gateDip })} />
          <p className="note">All the way left is off. Under thunder: only strikes within 2.5 km, heard from the next strike on.</p>
          <h3>Far thunder</h3>
          <Slider label="At 10 km" title="Thunder far off, louder or quieter; as it is at 1 km and nearer" value={mix.far} min={-18} max={18} step={1} shown={(v) => (v === GAME_MIX.far ? 'as it is' : dB(v))} set={(far) => set({ far })} />
          <p className="note">The closest strikes already play near the loudest the game allows: to bring them out, lower the rain rather than raise the thunder.</p>
        </div>
      </div>

      <h3>Try it: one strike over a steady rain</h3>
      <Choices label="Rain" options={RAINS} value={rain === null ? null : (String(rain) as (typeof RAINS)[number][0])} pick={(v) => makeRain(Number(v))} />
      <div className="st-row">
        <Choices label="The strike" options={['0.3', '1', '3', '8', '15'].map((km) => [km, `Strike at ${km} km`] as const)} value={strike.cell ? null : String(strike.km)} pick={(km) => pick({ km: Number(km), cell: false })} />
        <button type="button" className={strike.cell ? 'on' : ''} aria-pressed={strike.cell} title="8 to 14 flashes one after the other, 2 km off" onClick={() => pick({ km: 2, cell: true })}>
          A cell breaking out
        </button>
        <button type="button" title="Another one at the same distance: some are far stronger than others" onClick={() => pick({ id: Date.now() & 0x7fffffff })}>
          Another one
        </button>
      </div>
      <label className="st-check">
        <input
          type="checkbox"
          checked={repeat}
          onChange={(e) => {
            setRepeat(e.target.checked);
            if (e.target.checked) play(strike);
          }}
        />
        Strike again every {every} seconds, the same one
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
