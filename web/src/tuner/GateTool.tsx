// The two gates (web/gate.html via gateMain.tsx; on the hub at /tools/gate; docs/GATE_PLAN.md phase 1): our own gate and the one drawn in
// SVG, the same scene round each, side by side or in turns, on real worlds (found by trying seeds, as the game rolls them) at moments
// of their own days, on a computer's screen or a phone's, whole or close up; dialled together, as Earth does or with a DHD, by the game's own
// rules and with its sounds (dialler.ts), their iris shut and opened. ?world=2&moment=dusk&screen=1&near=2&lit=3&open&turns=new (or
// old)&dial (or iris): as it opens. Ours is shown with the textures set in the 3D model viewer, if any; nothing else is kept.
import { biomeColors, type DialMode, type GateState } from '@stargate/shared';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import '../app.css';
import { GateModel } from '../features/gate/GateModel.tsx';
import { SceneStage } from '../features/SceneStage.tsx';
import { Dialler } from './dialler.ts';
import { MOMENTS, WORLDS, momentOf, worldOf, type MomentName } from './gateWorlds.ts';
import { useKeptTextures } from './models/useKeptTextures.ts';
import './gate.css';

const SCREENS = [
  { label: 'Computer, 1920 × 1080', w: 1920, h: 1080 },
  { label: 'Laptop, 1366 × 768', w: 1366, h: 768 },
  { label: 'Phone, upright', w: 390, h: 844 },
  { label: 'Phone, on its side', w: 844, h: 390 },
] as const;

/** As the game places it, or nearer: so many times as big, what of it is in the middle (in gate sizes). */
const NEAR = [
  { label: 'As in the game', k: 1, x: 0.5, y: 0 },
  { label: 'The top half', k: 1.9, x: 0.5, y: 0.3 },
  { label: 'The top chevron', k: 4.5, x: 0.5, y: 0.1 },
  { label: 'The left chevron, its inner side', k: 5.5, x: 0.1, y: 0.42 },
] as const;

const asked = new URLSearchParams(location.search);
const PANEL = 270;

export function GateTool() {
  const all = useMemo(() => WORLDS.map((_, i) => worldOf(i)), []);
  const [world, setWorld] = useState(Math.min(all.length - 1, Number(asked.get('world') ?? 0)));
  const [moment, setMoment] = useState<MomentName>(((asked.get('moment') ?? 'day') in MOMENTS ? (asked.get('moment') ?? 'day') : 'day') as MomentName);
  const [screen, setScreen] = useState(Number(asked.get('screen') ?? 0));
  const [near, setNear] = useState(Number(asked.get('near') ?? 0));
  const [lit, setLit] = useState(Number(asked.get('lit') ?? 0));
  const [open, setOpen] = useState(asked.has('open'));
  const [ring, setRing] = useState(Number(asked.get('ring') ?? 0));
  const [turns, setTurns] = useState<null | 'new' | 'old'>(asked.get('turns') as 'new' | 'old' | null);
  const [alone, setAlone] = useState(false);
  const [textured, setTextured] = useState(true);
  const textures = useKeptTextures(textured);
  // The gate they both play, once dialled or its iris moved; its hand, kept while the way of dialling is.
  const [mode, setMode] = useState<DialMode>((asked.get('mode') as DialMode | null) ?? 'earth');
  const [heard, setHeard] = useState(false);
  const [gateNow, setGateNow] = useState<GateState | null>(null);
  const hand = useRef<Dialler | null>(null);
  useEffect(() => {
    const dialler = new Dialler(mode, setGateNow);
    hand.current = dialler;
    if (asked.has('dial')) dialler.dial();
    if (asked.has('iris')) dialler.iris();
    return () => {
      dialler.dispose();
      hand.current = null;
      setGateNow(null);
    };
  }, [mode]);
  useEffect(() => {
    if (hand.current) hand.current.sound = heard;
  }, [heard, mode]);
  const played = useMemo(() => (gateNow ? { gate: gateNow, dialMode: mode } : null), [gateNow, mode]);
  const phase = gateNow?.phase ?? 'idle';
  const byHand = !gateNow;
  const box = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState({ w: 800, h: 600 });
  useLayoutEffect(() => {
    const el = box.current!;
    const measure = () => setRoom({ w: el.clientWidth, h: el.clientHeight });
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  // In turns: each for a second and a half, or at a press of the space bar.
  useEffect(() => {
    if (!alone || !turns) return;
    const timer = setInterval(() => setTurns((t) => (t === 'new' ? 'old' : 'new')), 1500);
    return () => clearInterval(timer);
  }, [alone, turns]);
  useEffect(() => {
    const press = (e: KeyboardEvent) => {
      if (e.code !== 'Space' || !turns) return;
      e.preventDefault();
      setTurns(turns === 'new' ? 'old' : 'new');
    };
    window.addEventListener('keydown', press);
    return () => window.removeEventListener('keydown', press);
  }, [turns]);

  const here = all[world]!;
  const { seed, env, earth } = here;
  const { w, h } = SCREENS[screen]!;
  const planet = useMemo(() => ({ seed, alarm: !!earth, colors: { sky: '#87ceeb', ...biomeColors(env, seed) } }), [seed, env, earth]);
  const time = useMemo(() => momentOf(here, moment), [here, moment]);
  const gate = useMemo(() => {
    const { k, x, y } = NEAR[near]!;
    const size = Math.round(Math.min(650, w) * k);
    return { cx: w / 2 + Math.round((0.5 - x) * size), top: Math.round(k === 1 ? h * 0.06 : h / 2 - y * size), size };
  }, [near, w, h]);
  const frame = useMemo(() => ({ width: Math.max(1920, w), height: Math.max(1080, h), viewportWidth: w, viewportHeight: h }), [w, h]);
  const across = !turns && room.w * h > room.h * w * 0.9;
  const scale = Math.min(1, turns ? Math.min(room.w / w, room.h / h) : across ? Math.min((room.w - 6) / 2 / w, room.h / h) : Math.min(room.w / w, (room.h - 6) / 2 / h));
  const show = { chevrons: open ? 7 : Math.min(8, lit), lock: open || lit > 8, open };
  const stage = (which: 'new' | 'old') => (
    <figure key={which} className="two-gates-one" style={{ width: w * scale, height: h * scale, ...(turns ? { position: 'absolute', visibility: turns === which ? 'visible' : 'hidden' } : {}) }}>
      <div style={{ width: w, height: h, transform: `scale(${scale})`, transformOrigin: '0 0' }}>
        <SceneStage away={false} planet={planet} environment={env} frame={frame} gate={gate} gl time={time} {...(byHand ? { show } : {})} played={played} {...(which === 'new' ? { model: GateModel, turned: byHand ? ring : 0 } : {})} />
      </div>
      <figcaption>{which === 'new' ? 'Ours' : 'SVG'}</figcaption>
    </figure>
  );
  const choice = (label: string, value: number, set: (v: number) => void, options: readonly { label: string }[]) => (
    <label>
      {label}
      <select value={value} onChange={(e) => set(Number(e.target.value))}>
        {options.map((o, i) => (
          <option key={o.label} value={i}>
            {o.label}
          </option>
        ))}
      </select>
    </label>
  );
  return (
    <div className="two-gates" style={{ gridTemplateColumns: `minmax(0, 1fr) ${PANEL}px` }}>
      <div className="two-gates-stage" ref={box} style={{ flexDirection: across ? 'row' : 'column' }}>
        {stage('new')}
        {stage('old')}
      </div>
      <form className="two-gates-panel" onSubmit={(e) => e.preventDefault()}>
        <h1>The two gates</h1>
        <fieldset>
          <legend>Shown</legend>
          <label>
            <input type="radio" name="shown" checked={!turns} onChange={() => setTurns(null)} /> Side by side
          </label>
          <label>
            <input type="radio" name="shown" checked={turns === 'new'} onChange={() => setTurns('new')} /> Ours
          </label>
          <label>
            <input type="radio" name="shown" checked={turns === 'old'} onChange={() => setTurns('old')} /> SVG
          </label>
          {turns && (
            <label>
              <input type="checkbox" checked={alone} onChange={(e) => setAlone(e.target.checked)} /> In turns by themselves
            </label>
          )}
          {turns && <p>The space bar swaps them.</p>}
          {textures && (
            <label>
              <input type="checkbox" checked={textured} onChange={(e) => setTextured(e.target.checked)} /> Ours with the textures you set
            </label>
          )}
        </fieldset>
        {choice('World', world, setWorld, all)}
        {!earth && choice('Moment', Object.keys(MOMENTS).indexOf(moment), (i) => setMoment(Object.keys(MOMENTS)[i] as MomentName), Object.values(MOMENTS).map((label) => ({ label })))}
        {choice('Screen', screen, setScreen, SCREENS)}
        {choice('Seen', near, setNear, NEAR)}
        <fieldset>
          <legend>Dial them both</legend>
          <label>
            <input type="radio" name="mode" checked={mode === 'earth'} onChange={() => setMode('earth')} /> As Earth does, the ring turning
          </label>
          <label>
            <input type="radio" name="mode" checked={mode === 'dhd'} onChange={() => setMode('dhd')} /> With a DHD
          </label>
          <label>
            <input type="checkbox" checked={heard} onChange={(e) => setHeard(e.target.checked)} /> With the sound
          </label>
          <div className="two-gates-buttons">
            <button type="button" disabled={phase !== 'idle'} onClick={() => hand.current?.dial()}>
              Dial
            </button>
            <button type="button" disabled={phase === 'idle' || phase === 'closing' || phase === 'resetting' || phase === 'failing'} onClick={() => hand.current?.close()}>
              {phase === 'open' ? 'Close' : 'Stop'}
            </button>
            <button type="button" disabled={gateNow?.iris?.movingUntil != null} onClick={() => hand.current?.iris()}>
              {gateNow?.iris?.closed ? 'Open the iris' : 'Shut the iris'}
            </button>
          </div>
        </fieldset>
        {byHand && <p>Or by hand, standing still:</p>}
        {byHand && (
        <label>
          Chevrons lit: {open ? 8 : lit}
          <input className="ui-range" type="range" min={0} max={9} value={lit} disabled={open} onChange={(e) => setLit(Number(e.target.value))} />
        </label>
        )}
        {byHand && (
        <label>
          Our ring turned by {ring}°
          <input className="ui-range" type="range" min={-180} max={180} value={ring} onChange={(e) => setRing(Number(e.target.value))} />
        </label>
        )}
        {byHand && (
        <label>
          <input type="checkbox" checked={open} onChange={(e) => setOpen(e.target.checked)} /> Open
        </label>
        )}
        {!byHand && (
          <button type="button" disabled={phase !== 'idle'} onClick={() => setGateNow(null)}>
            Set them by hand again
          </button>
        )}
      </form>
    </div>
  );
}
