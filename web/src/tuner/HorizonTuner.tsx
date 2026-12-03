// Development page (web/horizon.html, not part of the build): the gate with its rippling event horizon, and a
// slider or a colour for each of its settings, changed live. The values are kept in this browser and can be
// copied out, to become the defaults in lib/eventHorizon.ts.
import { StrictMode, useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { EventHorizon } from '../features/gate/EventHorizon.tsx';
import { GateArt } from '../features/gate/GateArt.tsx';
import { HORIZON_COLORS, HORIZON_DEFAULTS, HORIZON_SLIDERS, type Color, type HorizonParams } from '../lib/eventHorizon.ts';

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

function load(): HorizonParams {
  try {
    const saved = JSON.parse(localStorage.getItem(STORE) ?? 'null') as Partial<HorizonParams> | null;
    return { ...HORIZON_DEFAULTS, ...(saved ?? {}) };
  } catch {
    return HORIZON_DEFAULTS;
  }
}

/** The values as code for lib/eventHorizon.ts, rounded. */
function asCode(p: HorizonParams): string {
  const lines = Object.entries(p).map(([k, v]) => `  ${k}: ${Array.isArray(v) ? `[${v.map(round).join(', ')}]` : round(v)},`);
  return `export const HORIZON_DEFAULTS: HorizonParams = {\n${lines.join('\n')}\n};`;
}

function Tuner() {
  const [params, setParams] = useState<HorizonParams>(load);
  const [size, setSize] = useState(620);
  const [backdrop, setBackdrop] = useState('Studio');
  const [replay, setReplay] = useState(0);
  const [copied, setCopied] = useState('');
  const [paste, setPaste] = useState('');
  useEffect(() => localStorage.setItem(STORE, JSON.stringify(params)), [params]);
  const set = <K extends keyof HorizonParams>(key: K, value: HorizonParams[K]) => setParams((p) => ({ ...p, [key]: value }));
  const changed = (key: keyof HorizonParams) => JSON.stringify(params[key]) !== JSON.stringify(HORIZON_DEFAULTS[key]);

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
      setParams({ ...HORIZON_DEFAULTS, ...(JSON.parse(body) as Partial<HorizonParams>) });
      setCopied('Applied.');
    } catch {
      setCopied('Could not read that.');
    }
  };

  return (
    <div style={{ display: 'flex', minHeight: '100vh', fontFamily: 'system-ui, sans-serif', fontSize: 13, color: '#e6e8ec', background: '#202328' }}>
      <div style={{ flex: 1, display: 'flex', alignItems: 'center', justifyContent: 'center', background: BACKDROPS[backdrop], overflow: 'hidden', position: 'sticky', top: 0, height: '100vh' }}>
        <div style={{ position: 'relative', width: size, height: size }}>
          <EventHorizon key={replay} size={size} untilDark={() => null} params={params} />
          <div style={{ position: 'absolute', left: 0, top: 0 }}>
            <GateArt size={size} still />
          </div>
        </div>
      </div>
      <div style={{ width: 360, padding: '14px 16px', overflowY: 'auto', height: '100vh', boxSizing: 'border-box', borderLeft: '1px solid #33373e' }}>
        <h1 style={{ fontSize: 16, margin: '0 0 4px' }}>Event horizon</h1>
        <p style={{ margin: '0 0 12px', color: '#9aa0aa' }}>Changes show live and are kept in this browser. A setting changed from the default is marked •.</p>

        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 12 }}>
          <button type="button" onClick={() => void copy()}>Copy settings</button>
          <button type="button" onClick={() => setParams(HORIZON_DEFAULTS)}>Reset all</button>
          <button type="button" onClick={() => setReplay((n) => n + 1)}>Replay opening</button>
        </div>
        {copied && <p style={{ margin: '0 0 10px', color: '#9fd39f' }}>{copied}</p>}

        <h2 style={{ fontSize: 13, margin: '12px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>Colours</h2>
        {HORIZON_COLORS.map(({ key, label }) => (
          <label key={key} style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', margin: '4px 0' }}>
            <span>
              {label} {changed(key) && '•'}
            </span>
            <input type="color" value={toHex(params[key])} onChange={(e) => set(key, fromHex(e.target.value))} />
          </label>
        ))}

        <h2 style={{ fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>Shape and motion</h2>
        {HORIZON_SLIDERS.map(({ key, label, min, max, step, hint }) => (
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

        <h2 style={{ fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>Preview</h2>
        <label style={{ display: 'block', margin: '0 0 10px' }}>
          <span style={{ display: 'flex', justifyContent: 'space-between' }}>
            <span>Gate size</span>
            <output>{size} px</output>
          </span>
          <input type="range" min={250} max={1000} step={10} value={size} onChange={(e) => setSize(e.target.valueAsNumber)} style={{ width: '100%' }} />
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

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Tuner />
  </StrictMode>,
);
