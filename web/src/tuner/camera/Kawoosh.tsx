// The wormhole in 3D, for the event horizon's tool (HorizonTuner.tsx; the owner's request, 2026-12-08): our gate in the free camera's forest world,
// opened and closed by the tool's own clock and sliders, seen from any side. Drag to turn round it, the wheel to come nearer.
import { useEffect, useMemo, useRef, useState } from 'react';
import type { HorizonParams } from '../../lib/eventHorizon.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { timeAt } from '../../lib/look.ts';
import type { Passage, VortexParams } from '../../lib/vortex.ts';
import { CENTRE, KEYS } from './gateWorld.ts';
import { TrialRenderer } from './glTrial.ts';
import { heightAt } from './land.ts';
import { COLORS, ENV, skyAt } from './world.ts';

const RAD = Math.PI / 180;
/** Where it is seen from: how far round (degrees, 0 in front), how high (degrees), how far off, m. */
type Orbit = { round: number; up: number; far: number };
const VIEWS: readonly [string, Orbit][] = [
  ['In front', { round: 0, up: 3, far: 15 }],
  ['Aslant', { round: 40, up: 8, far: 15 }],
  ['Its side', { round: 82, up: 5, far: 14 }],
  ['Behind', { round: 160, up: 6, far: 15 }],
];
/** It looks at this, m in front of the ring. */
const AHEAD = 1.6;
const within = (v: number, low: number, high: number) => Math.min(high, Math.max(low, v));

/** `clock`: the passage's, read at each beat. */
export function Kawoosh({ params, vortex, passage, clock }: { params: HorizonParams; vortex: VortexParams; passage: Passage; clock: () => number }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [orbit, setOrbit] = useState<Orbit>(VIEWS[1]![1]);
  const [hour, setHour] = useState(11);
  const [error, setError] = useState('');
  const sky = useMemo(() => skyAt(timeAt(ENV, hour, 0), 'scattered'), [hour]);
  const latest = useRef({ params, vortex, passage, clock, orbit, sky });
  latest.current = { params, vortex, passage, clock, orbit, sky };

  useEffect(() => {
    const el = canvas.current!;
    let r: TrialRenderer;
    try {
      r = new TrialRenderer(el);
    } catch (e) {
      setError(String(e));
      return;
    }
    const stop = onBeat((now) => {
      const { params, vortex, passage, clock, orbit, sky } = latest.current;
      const [width, height] = [el.clientWidth, el.clientHeight];
      if (width < 2 || height < 2) return;
      const [a, p] = [orbit.round * RAD, orbit.up * RAD];
      const [x, z] = [Math.sin(a) * Math.cos(p) * orbit.far, AHEAD + Math.cos(a) * Math.cos(p) * orbit.far];
      const eye = { x, y: Math.max(heightAt(x, z) + 0.4, CENTRE + Math.sin(p) * orbit.far), z, pitch: p, yaw: a, level: 0.5 };
      const open = passage.kind === 'opening';
      const ms = clock();
      r.draw({
        width,
        height,
        dpr: Math.min(2, window.devicePixelRatio || 1),
        eye,
        focal: height / 2 / Math.tan(20 * RAD),
        who: { x: 0, y: -9999, z: 60 },
        round: { x: 0, y: 0, z: 4 },
        up: 0.35,
        map: 0,
        close: false,
        eyes: true,
        model: null,
        skin: null,
        from: 0,
        aside: 0,
        light: sky.light,
        clouds: sky.shade,
        wind: sky.wind,
        sky,
        gate: { ring: 0, lockTop: 0, lockBottom: 0, lit: 7, lockLit: true, passage, vortex: open && Number.isFinite(passage.at) ? { at: passage.at, clear: true } : null, ripples: [], ms, horizon: params, look: vortex, dhd: { keys: KEYS.map(() => 'idle' as const), dome: 'lit' }, exposure: 0.2 + 0.8 * sky.look.night },
        now,
        colors: COLORS,
      });
    }, 'kawoosh in 3D');
    // (React's own wheel can't keep the page from scrolling.)
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      setOrbit((o) => ({ ...o, far: within(o.far * 1.1 ** Math.sign(e.deltaY), 4, 60) }));
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => {
      stop();
      el.removeEventListener('wheel', wheel);
      r.dispose();
    };
  }, []);

  return (
    <div style={{ position: 'relative', width: '100%', height: '100%' }}>
      <canvas
        ref={canvas}
        aria-label="The gate in 3D"
        style={{ display: 'block', width: '100%', height: '100%', cursor: 'grab', touchAction: 'none' }}
        onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
        onPointerMove={(e) => {
          if (!e.currentTarget.hasPointerCapture(e.pointerId)) return;
          const [x, y] = [e.movementX, e.movementY];
          setOrbit((o) => ({ ...o, round: o.round - x * 0.3, up: within(o.up + y * 0.2, -5, 80) }));
        }}
      />
      {error && <p style={{ position: 'absolute', left: 12, top: 12, margin: 0 }}>{error}</p>}
      <div style={{ position: 'absolute', left: 12, bottom: 12, display: 'flex', gap: 6, alignItems: 'center', padding: '6px 10px', borderRadius: 4, background: 'rgb(20 22 26 / 75%)' }}>
        {VIEWS.map(([name, o]) => (
          <button key={name} type="button" onClick={() => setOrbit(o)}>
            {name}
          </button>
        ))}
        <label style={{ display: 'flex', gap: 6, marginLeft: 8 }}>
          Hour
          <input type="range" min={0} max={23.5} step={0.5} value={hour} onChange={(e) => setHour(e.target.valueAsNumber)} />
          <output style={{ width: 36 }}>{`${Math.floor(hour)}:${hour % 1 ? '30' : '00'}`}</output>
        </label>
      </div>
    </div>
  );
}
