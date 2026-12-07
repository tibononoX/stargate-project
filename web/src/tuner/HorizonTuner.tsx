// Development page (web/horizon.html via main.tsx, /tools/horizon on the hub): the gate, its wormhole opened and closed with
// their sounds (lib/vortex.ts), paused, stepped frame by frame, moved along a timeline or put at any of its steps; a few sliders
// for the vortex (the owner: more were confusing); folded away, a slider or a colour for each setting of the calm surface
// (lib/eventHorizon.ts), and the rest: where the gate stands, its size. The values are kept in this browser and can be copied
// out, to become the defaults.
import { useEffect, useRef, useState } from 'react';
import closeSound from '../assets/sounds/stargate/gateClose.mp3';
import openSound from '../assets/sounds/stargate/gateOpen.mp3';
import { EventHorizon, OPEN, horizonResolution, type HorizonHandle } from '../features/gate/EventHorizon.tsx';
import { GateArt } from '../features/gate/GateArt.tsx';
import { GateVortex } from '../features/gate/GateVortex.tsx';
import { HORIZON_COLORS, HORIZON_DEFAULTS, HORIZON_GROUPS, HORIZON_SLIDERS, type Color, type HorizonParams } from '../lib/eventHorizon.ts';
import type { Footing } from '../lib/character/ground.ts';
import { gateLights } from '../lib/gateLight.ts';
import { SHUTS, VORTEX_DEFAULTS, VORTEX_SLIDERS, WHEN, type Passage, type VortexParams } from '../lib/vortex.ts';

const STORE = 'stargate-horizon-tuner';
/** How the wormhole opens and closes: only what is changed from the defaults. */
const VORTEX_STORE = 'stargate-wormhole-tuner';

/** Where the gate stands: how its vortex is seen. */
const PLACES: Record<string, { footing: Footing; sea: boolean }> = {
  'The SGC (over its ramp)': { footing: 'sgc', sea: false },
  'On a platform': { footing: 'ramp', sea: false },
  'In the ground': { footing: 'buried', sea: false },
  'Under the sea': { footing: 'buried', sea: true },
};
/** How long each is played, ms: until it is done, the closing's sound; the opening's bubbles under the sea. */
const lasts = (kind: Passage['kind'], sea: boolean) => (kind === 'closing' ? 3600 : sea ? 6600 : 5800);
/** The steps of each on the timeline, by when they begin, ms. */
const STEPS: Record<Passage['kind'], (later: number) => [string, number][]> = {
  opening: (later) => [['Flecks', WHEN.flecks], ['Sound', WHEN.sound], ['Flare', WHEN.flare], ['White', WHEN.white], ['Burst', WHEN.burst + later], ['All out', WHEN.full + later], ['Drawn back', WHEN.back + later], ['Back in', WHEN.flat + later], ['Clear', WHEN.clear + later], ['Calm', WHEN.calm + later]],
  closing: () => [['Pales', SHUTS.pale], ['White', SHUTS.white], ['Tears', SHUTS.tear], ['Last sparks', SHUTS.torn], ['Gone', SHUTS.gone]],
};
/** A frame of the game's, ms. */
const FRAME = 1000 / 60;
const SLOW = 0.25;
/** How loud the gate's sound is played along. */
const LOUD = 0.35;

const BACKDROPS: Record<string, string> = {
  Studio: 'radial-gradient(ellipse at 50% 40%, #b8bcc4 0%, #8a8e96 60%, #5d6168 100%)',
  Dark: '#16181c',
  Sky: 'linear-gradient(#7fb2e5, #cfe3f5 70%, #c9b48a 70%, #a98f62)',
  Night: 'linear-gradient(#05070f, #141c33 70%, #1d1a16 70%, #0d0c0a)',
};

const toHex = (c: Color) => `#${c.map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, '0')).join('')}`;
const fromHex = (hex: string): Color => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255) as Color;
const round = (v: number) => Math.round(v * 1000) / 1000;

/** RGB (0-1) to hue (0-360), saturation and lightness (0-100), and back. */
function toHsl([r, g, b]: Color): [number, number, number] {
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  const d = max - min;
  if (d === 0) return [0, 0, l * 100];
  const s = d / (1 - Math.abs(2 * l - 1));
  const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h * 60, s * 100, l * 100];
}
function fromHsl([h, s, l]: [number, number, number]): Color {
  const S = s / 100;
  const L = l / 100;
  const k = (n: number) => (n + h / 30) % 12;
  const a = S * Math.min(L, 1 - L);
  const f = (n: number) => L - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1));
  return [f(0), f(8), f(4)];
}

/** Hues from cyan to deep blue only: the event horizon is blue. */
const HUE_MIN = 180;
const HUE_MAX = 240;

const HSL_SLIDERS = [
  { label: 'Hue', min: HUE_MIN, max: HUE_MAX, step: 0.1, unit: '°' },
  { label: 'Saturation', min: 0, max: 100, step: 0.25, unit: '%' },
  { label: 'Lightness', min: 0, max: 100, step: 0.1, unit: '%' },
] as const;

/** A colour's HSL, its hue held to the blues (a grey's hue means nothing, so it starts in the middle). */
function blueHsl(c: Color): [number, number, number] {
  const [h, s, l] = toHsl(c);
  return [s < 0.5 ? (HUE_MIN + HUE_MAX) / 2 : Math.min(HUE_MAX, Math.max(HUE_MIN, h)), s, l];
}

function hueStrip([, sat, light]: [number, number, number]): string {
  const s = Math.max(sat, 35);
  const l = Math.min(70, Math.max(30, light));
  return `linear-gradient(to right, hsl(${HUE_MIN} ${s}% ${l}%), hsl(${(HUE_MIN + HUE_MAX) / 2} ${s}% ${l}%), hsl(${HUE_MAX} ${s}% ${l}%))`;
}

/** A colour: its picker, and a hue, saturation and lightness slider each, for fine changes. */
function ColorControl(props: { label: string; value: Color; changed: boolean; onChange: (c: Color) => void; onReset: () => void }) {
  // The sliders keep their own HSL, so a grey's hue (or a black's saturation) does not jump while moving another.
  const [hsl, setHsl] = useState(() => blueHsl(props.value));
  const shown = fromHsl(hsl);
  useEffect(() => {
    if (props.value.some((v, i) => Math.abs(v - shown[i]!) > 0.002)) setHsl(blueHsl(props.value));
  }, [props.value]);
  const move = (i: number, v: number) => {
    const next = [...hsl] as [number, number, number];
    next[i] = v;
    setHsl(next);
    props.onChange(fromHsl(next));
  };
  return (
    <div style={{ margin: '0 0 12px', padding: '6px 8px', background: '#2a2e34', borderRadius: 4 }}>
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
        <span>
          {props.label} {props.changed && '•'}
        </span>
        <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          {props.changed && (
            <button type="button" title="Back to the default" style={{ padding: '0 5px' }} onClick={props.onReset}>
              ↺
            </button>
          )}
          <input
            type="color"
            value={toHex(props.value)}
            onChange={(e) => {
              // A colour picked outside the blues comes back with its hue brought into them.
              const next = blueHsl(fromHex(e.target.value));
              setHsl(next);
              props.onChange(fromHsl(next));
            }}
          />
        </span>
      </div>
      {HSL_SLIDERS.map(({ label, min, max, step, unit }, i) => (
        <label key={label} style={{ display: 'grid', gridTemplateColumns: '72px 1fr 48px', alignItems: 'center', gap: 6, fontSize: 12 }}>
          <span style={{ color: '#9aa0aa' }}>{label}</span>
          <span style={{ display: 'flex', flexDirection: 'column' }}>
            <input type="range" min={min} max={max} step={step} value={hsl[i]} onChange={(e) => move(i, e.target.valueAsNumber)} />
            {i === 0 && (
              // The hues the slider covers, at this colour's saturation (its lightness held readable).
              <span style={{ height: 4, margin: '0 7px', borderRadius: 2, background: hueStrip(hsl) }} />
            )}
          </span>
          <output style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>
            {hsl[i]!.toFixed(1)}
            {unit}
          </output>
        </label>
      ))}
    </div>
  );
}

function load<P extends object>(key: string, defaults: P): P {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? 'null') as Record<string, unknown> | null;
    // Only the settings that still exist (older saves hold some that were since fixed in the shader).
    const known = Object.entries(saved ?? {}).filter(([k]) => k in defaults);
    return { ...defaults, ...(Object.fromEntries(known) as Partial<P>) };
  } catch {
    return defaults;
  }
}

/** The values as code for lib/eventHorizon.ts and lib/vortex.ts, rounded. */
function asCode(p: HorizonParams, v: VortexParams): string {
  const lines = (o: object) => Object.entries(o).map(([k, v]: [string, number | Color]) => `  ${k}: ${Array.isArray(v) ? `[${v.map(round).join(', ')}]` : round(v)},`).join('\n');
  return `export const HORIZON_DEFAULTS: HorizonParams = {\n${lines(p)}\n};\nexport const VORTEX_DEFAULTS: VortexParams = {\n${lines(v)}\n};`;
}

/**
 * The opening or the closing as played here: `at`, when it began by its own clock, which runs at `pace` (0: held). Read by
 * the drawing at each beat; the page shows its moment ten times a second.
 */
type Run = { passage: Passage; from: number; since: number; pace: number };
const momentOf = (run: Run) => run.from + (performance.now() - run.since) * run.pace;

const HEAD = { fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 } as const;

/** A number and its slider. */
function Slide(props: { label: string; value: number; min: number; max: number; step: number; hint: string; changed: boolean; onChange: (v: number) => void; onReset: () => void }) {
  return (
    <label style={{ display: 'block', margin: '0 0 10px' }}>
      <span style={{ display: 'flex', justifyContent: 'space-between' }}>
        <span>
          {props.label} {props.changed && '•'}
        </span>
        <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          <output style={{ fontVariantNumeric: 'tabular-nums' }}>{round(props.value)}</output>
          {props.changed && (
            <button type="button" title="Back to the default" style={{ padding: '0 5px' }} onClick={(e) => (e.preventDefault(), props.onReset())}>
              ↺
            </button>
          )}
        </span>
      </span>
      <input type="range" min={props.min} max={props.max} step={props.step} value={props.value} onChange={(e) => props.onChange(e.target.valueAsNumber)} style={{ width: '100%' }} />
      <span style={{ color: '#7d838d', fontSize: 11 }}>{props.hint}</span>
    </label>
  );
}

export function Tuner() {
  const [params, setParams] = useState<HorizonParams>(() => load(STORE, HORIZON_DEFAULTS));
  const [vortex, setVortex] = useState<VortexParams>(() => load(VORTEX_STORE, VORTEX_DEFAULTS));
  const [place, setPlace] = useState(Object.keys(PLACES)[0]!);
  const [slow, setSlow] = useState(false);
  const [sound, setSound] = useState(true);
  const [run, setRun] = useState<Run | null>(null);
  const [moment, setMoment] = useState(0);
  // Which of the two the timeline is of.
  const [kind, setKind] = useState<Passage['kind']>('opening');
  const end = lasts(kind, PLACES[place]!.sea);
  const [size, setSize] = useState(620);
  const [backdrop, setBackdrop] = useState('Studio');
  const [resolution, setResolution] = useState(0);
  const horizon = useRef<HorizonHandle>(null);
  const [copied, setCopied] = useState('');
  const [paste, setPaste] = useState('');
  // The opening shown last: held or moved, it stays the same one.
  const kept = useRef(1);
  const heard = useRef<HTMLAudioElement | null>(null);
  const due = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const hush = () => {
    clearTimeout(due.current);
    heard.current?.pause();
    heard.current = null;
  };
  useEffect(() => hush, []);
  const shown = run?.passage ?? OPEN;
  const clock = () => (run ? run.passage.at + momentOf(run) : 0);
  useEffect(() => {
    if (!run) return;
    setMoment(momentOf(run));
    if (run.pace === 0) return;
    const timer = setInterval(() => {
      const ms = momentOf(run);
      setMoment(Math.min(end, ms));
      if (ms > end) setRun(null);
    }, 50);
    return () => clearInterval(timer);
  }, [run, end]);
  /** Plays one on from a moment of it, its sound with it. */
  const playFrom = (kind: Passage['kind'], ms: number) => {
    const pace = slow ? SLOW : 1;
    setKind(kind);
    setRun({ passage: { kind, at: kept.current }, from: ms, since: performance.now(), pace });
    hush();
    if (!sound) return;
    const audio = new Audio(kind === 'opening' ? openSound : closeSound);
    // (The opening's comes a little after its first flecks.)
    const into = ms - (kind === 'opening' ? WHEN.sound : 0);
    Object.assign(audio, { volume: LOUD, playbackRate: pace, currentTime: Math.max(0, into) / 1000 });
    heard.current = audio;
    due.current = setTimeout(() => void audio.play().catch(() => undefined), Math.max(0, -into) / pace);
  };
  /** From its start, another one each time, as in the game. */
  const play = (kind: Passage['kind']) => {
    kept.current = Math.floor(Math.random() * 1e9);
    playFrom(kind, 0);
  };
  const hold = (kind: Passage['kind'], ms: number) => {
    hush();
    setKind(kind);
    setRun({ passage: { kind, at: kept.current }, from: Math.min(lasts(kind, PLACES[place]!.sea), Math.max(0, ms)), since: performance.now(), pace: 0 });
  };
  const playing = !!run && run.pace > 0;
  /** Where it is now; the page's own number lags a little as it plays. */
  const now = () => (run ? momentOf(run) : moment);

  // Only what is changed is kept: a default changed later is not hidden by an old save.
  useEffect(() => localStorage.setItem(STORE, JSON.stringify(params)), [params]);
  const vortexChanged = (key: keyof VortexParams) => round(vortex[key]) !== round(VORTEX_DEFAULTS[key]);
  useEffect(() => {
    localStorage.setItem(VORTEX_STORE, JSON.stringify(Object.fromEntries(Object.entries(vortex).filter(([k]) => vortexChanged(k as keyof VortexParams)))));
  }, [vortex]);
  // A slider moved while nothing plays shows the vortex fully out, or its flecks.
  const moveVortex = (key: keyof VortexParams, value: number) => {
    setVortex((v) => ({ ...v, [key]: value }));
    if (run && run.pace > 0) return;
    if (key === 'flecks') hold('opening', (WHEN.flare + WHEN.white) / 2);
    else if (!run || run.passage.kind !== 'opening' || run.from < WHEN.burst || run.from > WHEN.flat) hold('opening', WHEN.full + 150);
  };
  const set = <K extends keyof HorizonParams>(key: K, value: HorizonParams[K]) => setParams((p) => ({ ...p, [key]: value }));
  // Compared as "Copy settings" writes them (3 decimals), so a value copied into the defaults is not marked.
  const rounded = (v: HorizonParams[keyof HorizonParams]) => JSON.stringify(Array.isArray(v) ? v.map(round) : round(v));
  const changed = (key: keyof HorizonParams) => rounded(params[key]) !== rounded(HORIZON_DEFAULTS[key]);

  const copy = async () => {
    const text = asCode(params, vortex);
    try {
      await navigator.clipboard.writeText(text);
      setCopied('Copied: paste it to Claude.');
    } catch {
      setCopied('The browser refused the clipboard: copy the text from the box under "More".');
      setPaste(text);
    }
  };
  const apply = () => {
    // Accepts the copied code or plain JSON: the surface's settings, the opening's, or both.
    const bodies = (paste.match(/\{[^{}]*\}/g) ?? []).map((b) => b.replace(/"?(\w+)"?:/g, '"$1":').replace(/,(\s*})/g, '$1'));
    try {
      const pasted = bodies.flatMap((b) => Object.entries(JSON.parse(b) as Record<string, unknown>));
      const of = <P extends object>(defaults: P, put: (p: P) => void) => {
        const known = pasted.filter(([k]) => k in defaults);
        if (known.length > 0) put({ ...defaults, ...(Object.fromEntries(known) as Partial<P>) });
        return known.length;
      };
      setCopied(of(VORTEX_DEFAULTS, setVortex) + of(HORIZON_DEFAULTS, setParams) > 0 ? 'Applied.' : 'Could not read that.');
    } catch {
      setCopied('Could not read that.');
    }
  };

  return (
    <div style={{ display: 'flex', minHeight: '100vh', fontFamily: 'system-ui, sans-serif', fontSize: 13, color: '#e6e8ec', background: '#202328' }}>
      <div style={{ flex: 1, display: 'flex', alignItems: 'center', justifyContent: 'center', background: BACKDROPS[backdrop], overflow: 'hidden', position: 'sticky', top: 0, height: '100vh' }}>
        {/* A press on the surface ripples it, as on the gate page. */}
        <div style={{ position: 'relative', width: size, height: size, cursor: 'pointer' }} onPointerDown={(e) => horizon.current?.ripple(e.clientX, e.clientY)}>
          <EventHorizon ref={horizon} size={size} params={params} vortex={vortex} passage={shown} clock={clock} {...(resolution ? { resolution } : {})} />
          <div style={{ position: 'absolute', left: 0, top: 0 }}>
            <GateArt size={size} still />
          </div>
          {/* (Room for it round the gate: it gets bigger than the ring.) */}
          <div style={{ position: 'absolute', left: -size * 0.5, top: -size * 0.5, width: size * 2, height: size * 2, pointerEvents: 'none' }}>
            <GateVortex
              gate={{ cx: size, top: size * 0.5, size }}
              footing={PLACES[place]!.footing}
              view={{ width: size * 2, height: size * 2 }}
              lights={gateLights(7, true, true, run?.passage.kind === 'opening' ? { at: run.passage.at, clear: true } : null)}
              sea={PLACES[place]!.sea}
              params={vortex}
              clock={clock}
            />
          </div>
        </div>
      </div>
      <div style={{ width: 360, padding: '14px 16px', overflowY: 'auto', height: '100vh', boxSizing: 'border-box', borderLeft: '1px solid #33373e' }}>
        <h1 style={{ fontSize: 16, margin: '0 0 10px' }}>The wormhole</h1>
        <div style={{ display: 'flex', gap: 8, marginBottom: 10 }}>
          <button type="button" style={{ flex: 1, padding: '8px 0' }} onClick={() => play('opening')}>
            Open
          </button>
          <button type="button" style={{ flex: 1, padding: '8px 0' }} onClick={() => play('closing')}>
            Close
          </button>
        </div>
        <div style={{ display: 'flex', gap: 16, marginBottom: 14 }}>
          <label style={{ display: 'flex', gap: 6 }}>
            <input type="checkbox" checked={sound} onChange={(e) => setSound(e.target.checked)} />
            Sound
          </label>
          <label style={{ display: 'flex', gap: 6 }}>
            <input type="checkbox" checked={slow} onChange={(e) => setSlow(e.target.checked)} />
            Slow motion
          </label>
        </div>
        <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          {/* (The same one again: at its end, from its start.) */}
          <button type="button" style={{ width: 76, padding: '5px 0' }} onClick={() => (playing ? hold(kind, now()) : playFrom(kind, run && moment < end ? moment : 0))}>
            {playing ? 'Pause' : 'Play'}
          </button>
          <button type="button" title="A frame back" style={{ padding: '5px 9px' }} onClick={() => hold(kind, now() - FRAME)}>
            ‹
          </button>
          <button type="button" title="A frame on" style={{ padding: '5px 9px' }} onClick={() => hold(kind, now() + FRAME)}>
            ›
          </button>
          <span style={{ marginLeft: 'auto', color: '#9aa0aa' }}>{kind === 'opening' ? 'Opening' : 'Closing'}</span>
          <output style={{ fontVariantNumeric: 'tabular-nums' }}>{(moment / 1000).toFixed(2)} s</output>
        </div>
        <input id={`hold-${kind}`} type="range" aria-label="Moment" min={0} max={end} step={10} value={moment} onChange={(e) => hold(kind, e.target.valueAsNumber)} style={{ width: '100%', margin: '8px 0 4px' }} />
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 4, marginBottom: 14 }}>
          {STEPS[kind](vortex.later).map(([label, ms], i, all) => (
            <button key={label} type="button" title={`${(ms / 1000).toFixed(2)} s`} style={{ padding: '2px 7px', fontSize: 12, outline: run && moment >= ms - 5 && moment < (all[i + 1]?.[1] ?? Infinity) - 5 ? '2px solid #f08a24' : 'none' }} onClick={() => hold(kind, ms)}>
              {label}
            </button>
          ))}
        </div>

        <h2 style={HEAD}>The vortex</h2>
        {VORTEX_SLIDERS.map(({ key, ...slider }) => (
          <Slide key={key} {...slider} value={vortex[key]} changed={vortexChanged(key)} onChange={(v) => moveVortex(key, v)} onReset={() => setVortex((v) => ({ ...v, [key]: VORTEX_DEFAULTS[key] }))} />
        ))}
        <div style={{ display: 'flex', gap: 6, margin: '4px 0 10px' }}>
          <button type="button" onClick={() => void copy()}>
            Copy settings
          </button>
          <button type="button" onClick={() => setVortex(VORTEX_DEFAULTS)}>
            Reset
          </button>
        </div>
        {copied && <p style={{ margin: '0 0 10px', color: '#9fd39f' }}>{copied}</p>}

        <details>
          <summary style={{ ...HEAD, cursor: 'pointer' }}>The calm surface</summary>
          <button type="button" style={{ margin: '4px 0 10px' }} onClick={() => setParams(HORIZON_DEFAULTS)}>
            Reset
          </button>
          {HORIZON_COLORS.map(({ key, label }) => (
            <ColorControl key={key} label={label} value={params[key]} changed={changed(key)} onChange={(c) => set(key, c)} onReset={() => set(key, HORIZON_DEFAULTS[key])} />
          ))}
          {HORIZON_GROUPS.map((group) => (
            <section key={group}>
              <h2 style={HEAD}>{group}</h2>
              {HORIZON_SLIDERS.filter((x) => x.group === group).map(({ key, label, min, max, step, hint }) => (
                <Slide key={key} label={label} min={min} max={max} step={step} hint={hint} value={params[key]} changed={changed(key)} onChange={(v) => set(key, v)} onReset={() => set(key, HORIZON_DEFAULTS[key])} />
              ))}
            </section>
          ))}
        </details>

        <details>
          <summary style={{ ...HEAD, cursor: 'pointer' }}>More</summary>
          {(
            [
              ['Where the gate stands', place, setPlace, Object.keys(PLACES)],
              ['Background', backdrop, setBackdrop, Object.keys(BACKDROPS)],
            ] as const
          ).map(([label, value, put, all]) => (
            <label key={label} style={{ display: 'flex', justifyContent: 'space-between', margin: '0 0 8px' }}>
              <span>{label}</span>
              <select value={value} onChange={(e) => put(e.target.value)}>
                {all.map((x) => (
                  <option key={x}>{x}</option>
                ))}
              </select>
            </label>
          ))}
          <label style={{ display: 'block', margin: '0 0 10px' }}>
            <span style={{ display: 'flex', justifyContent: 'space-between' }}>
              <span>Gate size</span>
              <output>{size} px</output>
            </span>
            <input type="range" min={250} max={1000} step={10} value={size} onChange={(e) => setSize(e.target.valueAsNumber)} style={{ width: '100%' }} />
          </label>
          <label style={{ display: 'flex', justifyContent: 'space-between', margin: '0 0 8px' }}>
            <span>Resolution (pixels drawn per screen pixel)</span>
            <select value={resolution} onChange={(e) => setResolution(Number(e.target.value))}>
              <option value={0}>As in the game ({horizonResolution()}×)</option>
              {[1, 1.5, 2, 3, 4].map((r) => (
                <option key={r} value={r}>
                  {r}×
                </option>
              ))}
            </select>
          </label>
          <textarea value={paste} onChange={(e) => setPaste(e.target.value)} rows={4} style={{ width: '100%', boxSizing: 'border-box', fontFamily: 'monospace', fontSize: 11 }} placeholder="Paste copied settings here" />
          <button type="button" onClick={apply} disabled={!paste.trim()}>
            Apply
          </button>
        </details>
      </div>
    </div>
  );
}
