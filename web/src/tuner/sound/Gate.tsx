// The sound tester's gate: dialled, opened, gone through and closed as in the game, its own sounds over the scene and what
// they do to it (the wildlife startled and hushed, the gust, the dips, the new world coming in).
import type { GatePhase } from '@stargate/shared';
import { useCallback, useEffect, useRef, useState } from 'react';
import { audio } from '../../lib/audio.ts';
import { hushOf } from '../../lib/ambience/gate.ts';
import { OPEN_AT, WHEN } from '../../lib/vortex.ts';
import { LOOPS } from '../../lib/sounds.ts';
import { pct, whenHeard } from './parts.tsx';
import { gateOf } from './setup.ts';

type Gate = { planet: number; phase: GatePhase; since: number; chevrons: number };

/** The gate by hand, kept while the tester is open; `earth`: dialled as the SGC does (the ring turning, the alarm). */
export function useGate(earth: boolean) {
  const [gate, setGate] = useState<Gate>({ planet: 1, phase: 'idle', since: 0, chevrons: 0 });
  const [iris, setIrisShut] = useState(false);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  const stop = () => {
    timers.current.forEach(clearTimeout);
    timers.current = [];
    audio.stopRoll();
  };
  useEffect(() => stop, []);
  const state = { ...gateOf(gate.phase, gate.since, iris, gate.chevrons), planetId: gate.planet };
  const key = JSON.stringify(state);
  useEffect(() => audio.setGate(JSON.parse(key) as typeof state), [key]);
  useEffect(() => () => audio.setGate(null), []);

  const to = (phase: GatePhase, chevrons: number) => setGate((g) => ({ ...g, phase, chevrons, since: Date.now() }));
  const open = (after: number) => {
    const at = (ms: number, then: () => void) => timers.current.push(setTimeout(then, after + ms));
    at(0, () => {
      audio.play('stargate/gateOpen', WHEN.sound);
      to('opening', 7);
    });
    at(OPEN_AT, () => to('open', 7));
  };
  const dial = () =>
    whenHeard(() => {
      stop();
      const at = (ms: number, then: () => void) => timers.current.push(setTimeout(then, ms));
      const each = earth ? 2700 : 1100;
      for (let n = 1; n <= 7; n++) {
        const start = (n - 1) * each;
        if (earth) {
          at(start, () => {
            audio.playRoll(`tester:${Date.now()}`, 'stargate/ringRoll', 1800);
            if (n === 1) to('encoding', 0);
          });
          at(start + 1800, () => audio.play(n < 7 ? 'stargate/chev_lock1' : 'stargate/chev_usual_lock2'));
          at(start + 2100, () => to(n < 7 ? 'dialing' : 'locked', n));
        } else {
          at(start, () => audio.play(`dhd/dhd_usual_${n}`));
          at(start + 350, () => {
            audio.play(`stargate/chev_usual_${n}`);
            to(n < 7 ? 'dialing' : 'locked', n);
          });
        }
      }
      if (!earth) at(7 * each + 300, () => audio.play('dhd/dhd_usual_dial'));
      open(7 * each + 1200);
    });
  const openNow = () =>
    whenHeard(() => {
      stop();
      open(0);
    });
  const close = () => {
    const dialled = gate.phase === 'open' || gate.phase === 'opening';
    stop();
    audio.play(dialled ? 'stargate/gateClose' : 'dhd/dhd_usual_fail');
    to('idle', 0);
  };
  /** Idle again, without a sound (Stop, another scene). */
  const still = () => {
    stop();
    setGate((g) => (g.phase === 'idle' ? g : { ...g, planet: g.planet + 1, phase: 'idle', since: 0, chevrons: 0 }));
  };
  const setIris = (shut: boolean) => {
    audio.play(shut ? 'stargate/iris_close' : 'stargate/iris_open');
    setIrisShut(shut);
  };
  /** Through it: the wormhole's sound, and the other side's gate, open too. */
  const through = () => {
    stop();
    audio.play(`stargate/teleport_${1 + Math.floor(Math.random() * 7)}`);
    setGate({ planet: gate.planet + 1, phase: 'open', since: Date.now(), chevrons: 7 });
  };
  const loops = [...(gate.phase === 'open' || gate.phase === 'opening' ? [LOOPS.wormhole] : []), ...(earth && gate.phase !== 'idle' ? [LOOPS.sgcAlarm] : [])];
  return { gate, state, iris, setIris, dial, openNow, close, through, still, loops };
}

const PHASES: Partial<Record<GatePhase, string>> = { idle: 'idle', encoding: 'dialling', dialing: 'dialling', locked: 'locked', opening: 'opening', open: 'open' };

export function GateTab({ g, earth, air, travel }: { g: ReturnType<typeof useGate>; earth: boolean; /** How loud the place's air carries a sound (1: Earth's). */ air: number; travel: () => void }) {
  const { gate } = g;
  const [now, setNow] = useState(Date.now);
  const tick = useCallback(() => setNow(Date.now()), []);
  useEffect(() => {
    const timer = setInterval(tick, 500);
    return () => clearInterval(timer);
  }, [tick]);
  const idle = gate.phase === 'idle';
  const open = gate.phase === 'open';
  const back = 1 - hushOf(g.state, now);
  return (
    <>
      <h2>The gate over the scene</h2>
      <p className="note">
        Its sounds as this place colours them, and what it does to the place: the first chevron startles the birds and hushes the wildlife, the kawoosh sends a gust.
        {earth ? ' Dialled the SGC way: the ring, the alarm.' : ''}
      </p>
      {air < 0.5 && <p>{air === 0 ? 'There is no air here: the gate works in silence.' : `The air here is thin: it carries the gate ${Math.round(-20 * Math.log10(air))} dB fainter than on Earth.`}</p>}
      <div className="st-row">
        <button type="button" onClick={g.dial} disabled={!idle}>
          Dial and open it
        </button>
        <button type="button" onClick={g.openNow} disabled={!idle}>
          Only the kawoosh
        </button>
        <button
          type="button"
          disabled={!open || g.iris}
          onClick={() => {
            g.through();
            travel();
          }}
        >
          Step through, to another scene
        </button>
        <button type="button" onClick={g.close} disabled={idle}>
          {open || gate.phase === 'opening' ? 'Close it' : 'Stop dialling'}
        </button>
      </div>
      <label className="st-check">
        <input type="checkbox" checked={g.iris} onChange={(e) => g.setIris(e.target.checked)} />
        The iris shut (the hum comes muffled through it)
      </label>
      <p>
        The gate is <strong>{PHASES[gate.phase] ?? gate.phase}</strong>
        {!idle && gate.chevrons > 0 && !open ? `, chevron ${gate.chevrons}` : ''}. The wildlife: <strong>{back === 0 ? 'hushed' : back === 1 ? 'as usual' : `${pct(back)} back`}</strong>
        {idle && back < 1 ? ` (all back in ${Math.ceil((gate.since + 120_000 - now) / 1000)} s)` : ''}.
      </p>
      <p className="note">Too loud or too quiet against the rest? The Mix tab has the gate&apos;s level and how far the rest drops under it; the mixer has the birds&apos; and the gust&apos;s.</p>
    </>
  );
}
