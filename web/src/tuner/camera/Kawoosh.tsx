// The wormhole in 3D, for the event horizon's tool (HorizonTuner.tsx; the owner's request, 2026-12-08): our gate in the free camera's forest world,
// opened and closed by the tool's own clock and sliders, seen from any side. Drag to turn round it, the wheel to come nearer.
import { useEffect, useMemo, useRef, useState } from 'react';
import type { HorizonParams } from '../../lib/eventHorizon.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { timeAt } from '../../lib/look.ts';
import type { Footing } from '../../lib/character/ground.ts';
import type { Passage, VortexParams } from '../../lib/vortex.ts';
import { KEYS, centreFor } from './gateWorld.ts';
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
/** It is drawn on this long after anything changed, ms: held, then nothing moves (it heated the owner's graphics card for nothing); open and calm, longer. */
const SETTLES = 1200;
const CALM = 30_000;
const within = (v: number, low: number, high: number) => Math.min(high, Math.max(low, v));

type Rgb = readonly [number, number, number];
/** What is behind it: the world, or plain colours (up, level, under), by the light of an hour. */
export const BEHIND: Record<string, { colors: readonly [Rgb, Rgb, Rgb] | null; hour?: number }> = {
  'The forest': { colors: null },
  Studio: { colors: [[0.72, 0.74, 0.77], [0.6, 0.62, 0.65], [0.4, 0.42, 0.45]], hour: 11 },
  Dark: { colors: [[0.07, 0.078, 0.09], [0.094, 0.102, 0.118], [0.06, 0.066, 0.078]], hour: 0 },
  Sky: { colors: [[0.5, 0.7, 0.9], [0.81, 0.89, 0.96], [0.66, 0.56, 0.38]], hour: 11 },
  Night: { colors: [[0.02, 0.027, 0.06], [0.08, 0.11, 0.2], [0.06, 0.055, 0.047]], hour: 0 },
};
/** (The forest isn't under the sea.) */
const SEA: (typeof BEHIND)[string] = { colors: [[0.16, 0.42, 0.5], [0.07, 0.25, 0.34], [0.03, 0.12, 0.18]], hour: 11 };
/** What the water leaves of the light. */
const DEEP = [0.3, 0.6, 0.72] as const;

/** `clock`: the passage's, read at each beat; `place`: where the gate stands; `behind`: of BEHIND. */
export function Kawoosh({ params, vortex, passage, clock, place, behind }: { params: HorizonParams; vortex: VortexParams; passage: Passage; clock: () => number; place: { footing: Footing; sea: boolean }; behind: string }) {
  const at = BEHIND[behind]!;
  const { colors, hour: lit } = place.sea && !at.colors ? SEA : at;
  const canvas = useRef<HTMLCanvasElement>(null);
  const [orbit, setOrbit] = useState<Orbit>(VIEWS[1]![1]);
  const [hour, setHour] = useState(11);
  const [error, setError] = useState('');
  const sky = useMemo(() => skyAt(timeAt(ENV, lit ?? hour, 0), 'scattered'), [lit ?? hour]);
  const now = { params, vortex, passage, clock, orbit, sky, place, colors };
  const latest = useRef(now);
  latest.current = now;

  useEffect(() => {
    const el = canvas.current!;
    let r: TrialRenderer;
    try {
      r = new TrialRenderer(el);
    } catch (e) {
      setError(String(e));
      return;
    }
    let [last, changed]: [unknown[], number] = [[], 0];
    const began = performance.now();
    const stop = onBeat((now) => {
      const { params, vortex, passage, clock, orbit, sky, place, colors } = latest.current;
      const [width, height] = [el.clientWidth, el.clientHeight];
      if (width < 2 || height < 2) return;
      const [a, p] = [orbit.round * RAD, orbit.up * RAD];
      const [x, z] = [Math.sin(a) * Math.cos(p) * orbit.far, AHEAD + Math.cos(a) * Math.cos(p) * orbit.far];
      const eye = { x, y: Math.max(colors ? -99 : heightAt(x, z) + 0.4, centreFor(place.footing) + Math.sin(p) * orbit.far), z, pitch: p, yaw: a, level: 0.5 };
      const open = passage.kind === 'opening';
      const ms = clock();
      const all = [params, vortex, passage, ms, orbit, sky, place, colors, width, height];
      if (all.some((v, i) => !Object.is(v, last[i]))) [last, changed] = [all, now];
      // (At first its programs are still being made ready.)
      if (performance.now() - began > 12_000 && now - changed > (Number.isFinite(passage.at) && passage.at > 0 ? SETTLES : CALM)) return;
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
        light: place.sea ? { ...sky.light, direct: [0, 0, 0], ambient: sky.light.ambient.map((c, i) => c * DEEP[i]!) as [number, number, number], wash: { ...sky.light.wash, amount: 0 } } : sky.light,
        clouds: sky.shade,
        wind: sky.wind,
        sky,
        plain: colors,
        gate: { footing: place.footing, sea: place.sea, ring: 0, lockTop: 0, lockBottom: 0, lit: 7, lockLit: true, passage, vortex: open && Number.isFinite(passage.at) ? { at: passage.at, clear: true } : null, ripples: [], ms, horizon: params, look: vortex, dhd: { keys: KEYS.map(() => 'idle' as const), dome: 'lit' }, exposure: 0.2 + 0.8 * sky.look.night },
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
        {lit === undefined && <label style={{ display: 'flex', gap: 6, marginLeft: 8 }}>
          Hour
          <input type="range" min={0} max={23.5} step={0.5} value={hour} onChange={(e) => setHour(e.target.valueAsNumber)} />
          <output style={{ width: 36 }}>{`${Math.floor(hour)}:${hour % 1 ? '30' : '00'}`}</output>
        </label>}
      </div>
    </div>
  );
}
