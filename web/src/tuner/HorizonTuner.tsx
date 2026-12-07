// Development page (web/horizon.html via main.tsx, /tools/horizon on the hub): the gate with its rippling event horizon, and a
// slider or a colour for each of its settings, changed live; how the wormhole opens and closes (lib/vortex.ts), played, slowed
// down or held at any moment, its sliders too. The values are kept in this browser and can be copied out, to become the
// defaults in lib/eventHorizon.ts and lib/vortex.ts.
import { useEffect, useRef, useState } from 'react';
import closeSound from '../assets/sounds/stargate/gateClose.mp3';
import openSound from '../assets/sounds/stargate/gateOpen.mp3';
import { EventHorizon, OPEN, horizonResolution, type HorizonHandle } from '../features/gate/EventHorizon.tsx';
import { GateArt } from '../features/gate/GateArt.tsx';
import { GateVortex } from '../features/gate/GateVortex.tsx';
import { HORIZON_COLORS, HORIZON_DEFAULTS, HORIZON_GROUPS, HORIZON_SLIDERS, type Color, type HorizonParams } from '../lib/eventHorizon.ts';
import type { Footing } from '../lib/character/ground.ts';
import { gateLights } from '../lib/gateLight.ts';
import { TRY_KEYS, VORTEX_DEFAULTS, VORTEX_GROUPS, VORTEX_SLIDERS, VORTEX_TRIES, tried, type Medium, type Passage, type VortexParams } from '../lib/vortex.ts';

const STORE = 'stargate-horizon-tuner';
/** How the wormhole opens and closes: only what is changed from the defaults. */
const VORTEX_STORE = 'stargate-vortex';

/** Where the gate stands, and in what: what its vortex meets. */
const PLACES: Record<string, { footing: Footing; medium: Medium }> = {
  'The SGC (over its ramp)': { footing: 'sgc', medium: { gravity: 1, air: 1, wind: 0, sea: false } },
  'On a platform': { footing: 'ramp', medium: { gravity: 1, air: 1, wind: 2, sea: false } },
  'In the ground': { footing: 'buried', medium: { gravity: 1, air: 1, wind: 2, sea: false } },
  'A world without air': { footing: 'ramp', medium: { gravity: 0.3, air: 0, wind: 0, sea: false } },
  'Under the sea': { footing: 'ramp', medium: { gravity: 1, air: 3, wind: 0, sea: true } },
};
/** How long each is played, ms: the opening's bubbles under the sea, the closing's sound. */
const LASTS = { opening: 6200, closing: 3600 } as const;
/** The timing sliders' groups, and what each is of. */
const TIMES: Record<string, Passage['kind']> = { 'When it opens': 'opening', 'When it closes': 'closing' };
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
const newAt = () => Math.floor(Math.random() * 1e9);
const momentOf = (run: Run) => run.from + (performance.now() - run.since) * run.pace;

export function Tuner() {
  const [params, setParams] = useState<HorizonParams>(() => load(STORE, HORIZON_DEFAULTS));
  const [vortex, setVortex] = useState<VortexParams>(() => load(VORTEX_STORE, VORTEX_DEFAULTS));
  const [sound, setSound] = useState(true);
  const [again, setAgain] = useState(false);
  // The same opening and closing each time, or another.
  const [same, setSame] = useState(false);
  const kept = useRef(newAt());
  const heard = useRef<HTMLAudioElement | null>(null);
  const hush = () => {
    heard.current?.pause();
    heard.current = null;
  };
  useEffect(() => hush, []);
  const [place, setPlace] = useState(Object.keys(PLACES)[0]!);
  const [pace, setPace] = useState(1);
  const [run, setRun] = useState<Run | null>(null);
  const [moment, setMoment] = useState(0);
  const shown = run?.passage ?? OPEN;
  const clock = () => (run ? run.passage.at + momentOf(run) : 0);
  useEffect(() => {
    if (!run) return;
    setMoment(momentOf(run));
    if (run.pace === 0) return;
    const lasts = LASTS[run.passage.kind];
    const timer = setInterval(() => {
      const ms = momentOf(run);
      setMoment(Math.min(lasts, ms));
      // Played out: the other one, again and again; or open.
      if (ms <= lasts) return;
      if (again) play(run.passage.kind === 'opening' ? 'closing' : 'opening');
      else setRun(null);
    }, 100);
    return () => clearInterval(timer);
  }, [run, again, pace, sound, same]);
  /** Plays one from its start, its sound with it: another one than the last, unless the same is kept. */
  const play = (kind: Passage['kind']) => {
    if (!same) kept.current = newAt();
    setRun({ passage: { kind, at: kept.current }, from: 0, since: performance.now(), pace });
    hush();
    if (!sound) return;
    const audio = new Audio(kind === 'opening' ? openSound : closeSound);
    Object.assign(audio, { volume: LOUD, playbackRate: pace });
    heard.current = audio;
    void audio.play().catch(() => undefined);
  };
  /** Held at a moment of the one shown last. */
  const hold = (kind: Passage['kind'], ms: number) => {
    hush();
    setRun({ passage: { kind, at: kept.current }, from: ms, since: performance.now(), pace: 0 });
  };
  const vortexChanged = (key: keyof VortexParams) => round(vortex[key]) !== round(VORTEX_DEFAULTS[key]);
  useEffect(() => {
    localStorage.setItem(VORTEX_STORE, JSON.stringify(Object.fromEntries(Object.entries(vortex).filter(([k, v]) => round(v) !== round(VORTEX_DEFAULTS[k as keyof VortexParams])))));
  }, [vortex]);
  // A slider moved while nothing plays shows the moment it is about.
  const moveVortex = (key: keyof VortexParams, group: string, value: number) => {
    setVortex((v) => ({ ...v, [key]: value }));
    if (run && run.pace > 0) return;
    const kind = TIMES[group];
    if (kind) hold(kind, value);
    else if (group === 'Forming and closing') {
      if (!run || (run.passage.kind === 'opening' && run.from > vortex.whiteAt)) hold('opening', (vortex.flareAt + vortex.whiteAt) / 2);
    } else if (!run || run.passage.kind !== 'opening' || run.from < vortex.burstAt || run.from > vortex.flatAt) hold('opening', vortex.fullAt);
  };
  const isTry = (look: Partial<VortexParams>) => TRY_KEYS.every((k) => round(vortex[k]) === round(look[k] ?? VORTEX_DEFAULTS[k]));
  const [size, setSize] = useState(620);
  const [backdrop, setBackdrop] = useState('Studio');
  const [resolution, setResolution] = useState(0);
  const horizon = useRef<HorizonHandle>(null);
  const [copied, setCopied] = useState('');
  const [paste, setPaste] = useState('');
  useEffect(() => localStorage.setItem(STORE, JSON.stringify(params)), [params]);
  const set = <K extends keyof HorizonParams>(key: K, value: HorizonParams[K]) => setParams((p) => ({ ...p, [key]: value }));
  // Compared as "Copy settings" writes them (3 decimals), so a value copied into the defaults is not marked.
  const rounded = (v: HorizonParams[keyof HorizonParams]) => JSON.stringify(Array.isArray(v) ? v.map(round) : round(v));
  const changed = (key: keyof HorizonParams) => rounded(params[key]) !== rounded(HORIZON_DEFAULTS[key]);

  const copy = async () => {
    const text = asCode(params, vortex);
    try {
      await navigator.clipboard.writeText(text);
      setCopied('Copied: paste it to Claude, or into lib/eventHorizon.ts and lib/vortex.ts.');
    } catch {
      setCopied('The browser refused the clipboard: copy the text from the box below.');
      setPaste(text);
    }
  };
  const apply = () => {
    // Accepts the copied code or plain JSON: the surface's settings, the opening's, or both.
    const bodies = (paste.match(/\{[^{}]*\}/g) ?? []).map((b) => b.replace(/"?(\w+)"?:/g, '"$1":').replace(/,(\s*})/g, '$1'));
    try {
      const pasted = bodies.flatMap((b) => Object.entries(JSON.parse(b) as Record<string, unknown>));
      const of = <P extends object>(defaults: P, set: (p: P) => void) => {
        const known = pasted.filter(([k]) => k in defaults);
        if (known.length > 0) set({ ...defaults, ...(Object.fromEntries(known) as Partial<P>) });
        return known.length;
      };
      const found = of(HORIZON_DEFAULTS, setParams) + of(VORTEX_DEFAULTS, setVortex);
      setCopied(found > 0 ? 'Applied.' : 'Could not read that.');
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
          {/* (Room for it round the gate: it comes out further than the ring.) */}
          <div style={{ position: 'absolute', left: -size * 0.5, top: -size * 0.5, width: size * 2, height: size * 2, pointerEvents: 'none' }}>
            <GateVortex
              gate={{ cx: size, top: size * 0.5, size }}
              footing={PLACES[place]!.footing}
              view={{ width: size * 2, height: size * 2 }}
              lights={gateLights(7, true, true, run?.passage.kind === 'opening' ? { at: run.passage.at, clear: true } : null)}
              medium={PLACES[place]!.medium}
              params={vortex}
              clock={clock}
            />
          </div>
        </div>
      </div>
      <div style={{ width: 360, padding: '14px 16px', overflowY: 'auto', height: '100vh', boxSizing: 'border-box', borderLeft: '1px solid #33373e' }}>
        <h1 style={{ fontSize: 16, margin: '0 0 4px' }}>Event horizon and vortex</h1>
        <p style={{ margin: '0 0 12px', color: '#9aa0aa' }}>Changes show live and are kept in this browser. A setting changed from the default is marked •. Click the surface to ripple it.</p>

        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 12 }}>
          <button type="button" onClick={() => void copy()}>Copy settings</button>
          <button type="button" onClick={() => (setParams(HORIZON_DEFAULTS), setVortex(VORTEX_DEFAULTS))}>Reset all</button>
        </div>
        {copied && <p style={{ margin: '0 0 10px', color: '#9fd39f' }}>{copied}</p>}

        <h2 style={{ fontSize: 13, margin: '12px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>Opening and closing</h2>
        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 8 }}>
          <button type="button" onClick={() => play('opening')}>Play the opening</button>
          <button type="button" onClick={() => play('closing')}>Play the closing</button>
          {run && <button type="button" onClick={() => (hush(), setRun(null))}>Stop</button>}
          <select aria-label="How fast it is played" value={pace} onChange={(e) => setPace(Number(e.target.value))}>
            <option value={1}>As in the game</option>
            <option value={0.5}>Half as fast</option>
            <option value={0.2}>A fifth as fast</option>
          </select>
        </div>
        {(
          [
            ['With its sound', sound, setSound],
            ['Again and again', again, setAgain],
            ['The same one each time (to compare settings)', same, setSame],
          ] as const
        ).map(([label, on, change]) => (
          <label key={label} style={{ display: 'flex', gap: 6, margin: '0 0 6px' }}>
            <input type="checkbox" checked={on} onChange={(e) => change(e.target.checked)} />
            {label}
          </label>
        ))}
        <p style={{ margin: '10px 0 4px' }}>Start from one of the vortex&apos;s looks so far (its size and the timings stay):</p>
        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 10 }}>
          {VORTEX_TRIES.map(({ name, look }) => (
            <button
              key={name}
              type="button"
              style={isTry(look) ? { outline: '2px solid #f0863c' } : undefined}
              onClick={() => {
                setVortex((v) => tried(v, look));
                if (!run || run.pace === 0) hold('opening', vortex.fullAt);
              }}
            >
              {name}
            </button>
          ))}
        </div>
        {(['opening', 'closing'] as const).map((kind) => (
          <label key={kind} style={{ display: 'block', margin: '0 0 8px' }}>
            <span style={{ display: 'flex', justifyContent: 'space-between' }}>
              <span>Hold the {kind} at</span>
              <output style={{ fontVariantNumeric: 'tabular-nums' }}>{run?.passage.kind === kind ? `${(moment / 1000).toFixed(2)} s` : '-'}</output>
            </span>
            <input id={`hold-${kind}`} type="range" min={0} max={LASTS[kind]} step={20} value={run?.passage.kind === kind ? moment : 0} onChange={(e) => hold(kind, e.target.valueAsNumber)} style={{ width: '100%' }} />
          </label>
        ))}

        <label style={{ display: 'flex', justifyContent: 'space-between', margin: '0 0 8px' }}>
          <span>Where the gate stands</span>
          <select value={place} onChange={(e) => setPlace(e.target.value)}>
            {Object.keys(PLACES).map((p) => (
              <option key={p}>{p}</option>
            ))}
          </select>
        </label>
        {VORTEX_GROUPS.map((group) => (
          <section key={group}>
            <h2 style={{ fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>{group}</h2>
            {VORTEX_SLIDERS.filter((x) => x.group === group).map(({ key, label, min, max, step, hint }) => (
              <label key={key} style={{ display: 'block', margin: '0 0 10px' }}>
                <span style={{ display: 'flex', justifyContent: 'space-between' }}>
                  <span>
                    {label} {vortexChanged(key) && '•'}
                  </span>
                  <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                    <output style={{ fontVariantNumeric: 'tabular-nums' }}>{round(vortex[key])}</output>
                    {vortexChanged(key) && (
                      <button type="button" title="Back to the default" style={{ padding: '0 5px' }} onClick={(e) => (e.preventDefault(), setVortex((v) => ({ ...v, [key]: VORTEX_DEFAULTS[key] })))}>
                        ↺
                      </button>
                    )}
                  </span>
                </span>
                <input type="range" min={min} max={max} step={step} value={vortex[key]} onChange={(e) => moveVortex(key, group, e.target.valueAsNumber)} style={{ width: '100%' }} />
                <span style={{ color: '#7d838d', fontSize: 11 }}>{hint}</span>
              </label>
            ))}
          </section>
        ))}

        <h2 style={{ fontSize: 13, margin: '12px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>Colours</h2>
        {HORIZON_COLORS.map(({ key, label }) => (
          <ColorControl key={key} label={label} value={params[key]} changed={changed(key)} onChange={(c) => set(key, c)} onReset={() => set(key, HORIZON_DEFAULTS[key])} />
        ))}

        {HORIZON_GROUPS.map((group) => (
          <section key={group}>
            <h2 style={{ fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>{group}</h2>
            {HORIZON_SLIDERS.filter((x) => x.group === group).map(({ key, label, min, max, step, hint }) => (
              <label key={key} style={{ display: 'block', margin: '0 0 10px' }}>
                <span style={{ display: 'flex', justifyContent: 'space-between' }}>
                  <span>
                    {label} {changed(key) && '•'}
                  </span>
                  <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                    <output style={{ fontVariantNumeric: 'tabular-nums' }}>{round(params[key])}</output>
                    {changed(key) && (
                      <button type="button" title="Back to the default" style={{ padding: '0 5px' }} onClick={(e) => (e.preventDefault(), set(key, HORIZON_DEFAULTS[key]))}>
                        ↺
                      </button>
                    )}
                  </span>
                </span>
                <input type="range" min={min} max={max} step={step} value={params[key]} onChange={(e) => set(key, e.target.valueAsNumber)} style={{ width: '100%' }} />
                <span style={{ color: '#7d838d', fontSize: 11 }}>{hint}</span>
              </label>
            ))}
          </section>
        ))}

        <h2 style={{ fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>Preview</h2>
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
        <label style={{ display: 'flex', justifyContent: 'space-between', margin: '0 0 12px' }}>
          <span>Background</span>
          <select value={backdrop} onChange={(e) => setBackdrop(e.target.value)}>
            {Object.keys(BACKDROPS).map((b) => (
              <option key={b}>{b}</option>
            ))}
          </select>
        </label>

        <h2 style={{ fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>Paste settings</h2>
        <textarea value={paste} onChange={(e) => setPaste(e.target.value)} rows={6} style={{ width: '100%', boxSizing: 'border-box', fontFamily: 'monospace', fontSize: 11 }} placeholder="Paste copied settings here" />
        <button type="button" onClick={apply} disabled={!paste.trim()}>
          Apply
        </button>
      </div>
    </div>
  );
}
