// Development page (web/horizon.html via main.tsx, not part of the build): the gate with its rippling event horizon, and a
// slider or a colour for each of its settings, changed live. The values are kept in this browser and can be
// copied out, to become the defaults in lib/eventHorizon.ts.
import { useEffect, useRef, useState } from 'react';
import { EventHorizon, horizonResolution, type HorizonHandle } from '../features/gate/EventHorizon.tsx';
import { GateArt } from '../features/gate/GateArt.tsx';
import { HORIZON_COLORS, HORIZON_DEFAULTS, HORIZON_GROUPS, HORIZON_SLIDERS, type Color, type HorizonParams } from '../lib/eventHorizon.ts';

const STORE = 'stargate-horizon-tuner';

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

function load(): HorizonParams {
  try {
    const saved = JSON.parse(localStorage.getItem(STORE) ?? 'null') as Record<string, unknown> | null;
    // Only the settings that still exist (older saves hold some that were since fixed in the shader).
    const known = Object.entries(saved ?? {}).filter(([k]) => k in HORIZON_DEFAULTS);
    return { ...HORIZON_DEFAULTS, ...(Object.fromEntries(known) as Partial<HorizonParams>) };
  } catch {
    return HORIZON_DEFAULTS;
  }
}

/** The values as code for lib/eventHorizon.ts, rounded. */
function asCode(p: HorizonParams): string {
  const lines = Object.entries(p).map(([k, v]) => `  ${k}: ${Array.isArray(v) ? `[${v.map(round).join(', ')}]` : round(v)},`);
  return `export const HORIZON_DEFAULTS: HorizonParams = {\n${lines.join('\n')}\n};`;
}

export function Tuner() {
  const [params, setParams] = useState<HorizonParams>(load);
  const [size, setSize] = useState(620);
  const [backdrop, setBackdrop] = useState('Studio');
  const [resolution, setResolution] = useState(0);
  const horizon = useRef<HorizonHandle>(null);
  const [replay, setReplay] = useState(0);
  const [copied, setCopied] = useState('');
  const [paste, setPaste] = useState('');
  useEffect(() => localStorage.setItem(STORE, JSON.stringify(params)), [params]);
  const set = <K extends keyof HorizonParams>(key: K, value: HorizonParams[K]) => setParams((p) => ({ ...p, [key]: value }));
  // Compared as "Copy settings" writes them (3 decimals), so a value copied into the defaults is not marked.
  const rounded = (v: HorizonParams[keyof HorizonParams]) => JSON.stringify(Array.isArray(v) ? v.map(round) : round(v));
  const changed = (key: keyof HorizonParams) => rounded(params[key]) !== rounded(HORIZON_DEFAULTS[key]);

  const copy = async () => {
    const text = asCode(params);
    try {
      await navigator.clipboard.writeText(text);
      setCopied('Copied: paste it to Claude, or into lib/eventHorizon.ts.');
    } catch {
      setCopied('The browser refused the clipboard: copy the text from the box below.');
      setPaste(text);
    }
  };
  const apply = () => {
    // Accepts the copied code or plain JSON.
    const body = paste.slice(paste.indexOf('{'), paste.lastIndexOf('}') + 1).replace(/(\w+):/g, '"$1":').replace(/,(\s*})/g, '$1');
    try {
      const pasted = Object.entries(JSON.parse(body) as Record<string, unknown>).filter(([k]) => k in HORIZON_DEFAULTS);
      setParams({ ...HORIZON_DEFAULTS, ...(Object.fromEntries(pasted) as Partial<HorizonParams>) });
      setCopied('Applied.');
    } catch {
      setCopied('Could not read that.');
    }
  };

  return (
    <div style={{ display: 'flex', minHeight: '100vh', fontFamily: 'system-ui, sans-serif', fontSize: 13, color: '#e6e8ec', background: '#202328' }}>
      <div style={{ flex: 1, display: 'flex', alignItems: 'center', justifyContent: 'center', background: BACKDROPS[backdrop], overflow: 'hidden', position: 'sticky', top: 0, height: '100vh' }}>
        {/* A press on the surface ripples it, as on the gate page. */}
        <div style={{ position: 'relative', width: size, height: size, cursor: 'pointer' }} onPointerDown={(e) => horizon.current?.ripple(e.clientX, e.clientY)}>
          <EventHorizon ref={horizon} key={replay} size={size} untilDark={() => null} params={params} {...(resolution ? { resolution } : {})} />
          <div style={{ position: 'absolute', left: 0, top: 0 }}>
            <GateArt size={size} still />
          </div>
        </div>
      </div>
      <div style={{ width: 360, padding: '14px 16px', overflowY: 'auto', height: '100vh', boxSizing: 'border-box', borderLeft: '1px solid #33373e' }}>
        <h1 style={{ fontSize: 16, margin: '0 0 4px' }}>Event horizon</h1>
        <p style={{ margin: '0 0 12px', color: '#9aa0aa' }}>Changes show live and are kept in this browser. A setting changed from the default is marked •. Click the surface to ripple it.</p>

        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 12 }}>
          <button type="button" onClick={() => void copy()}>Copy settings</button>
          <button type="button" onClick={() => setParams(HORIZON_DEFAULTS)}>Reset all</button>
          <button type="button" onClick={() => setReplay((n) => n + 1)}>Replay opening</button>
        </div>
        {copied && <p style={{ margin: '0 0 10px', color: '#9fd39f' }}>{copied}</p>}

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
