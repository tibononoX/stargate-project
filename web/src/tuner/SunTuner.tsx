// Development page (web/sun.html via sunMain.tsx, not part of the build): the low sun's shimmer (lib/sunShimmer.ts)
// on suns of several sizes side by side, a slider for each of its figures, changed live. The values are kept in this
// browser and can be copied out, to become SHIMMER_DEFAULTS.
import { useEffect, useRef, useState } from 'react';
import { onBeat } from '../lib/frameClock.ts';
import { SaveDefaults } from '../features/SaveDefaults.tsx';
import { SHIMMER_DEFAULTS, SHIMMER_GROUPS, SHIMMER_SLIDERS, sunFlattening, sunGrain, sunOutline, sunShimmer, type ShimmerParams } from '../lib/sunShimmer.ts';

const STORE = 'stargate-sun-tuner';
const round = (v: number) => Math.round(v * 1000) / 1000;

const SKIES: Record<string, { sky: [string, string, string]; ground: string; core: string; glow: string }> = {
  'Sunset at sea': { sky: ['#5a3a2a', '#c8701c', '#e0902c'], ground: '#1d1712', core: '#fff3d6', glow: '#ffc46a' },
  'Red dusk': { sky: ['#3a1a14', '#a8401a', '#d0601c'], ground: '#170f0c', core: '#ffe8c8', glow: '#ff9a50' },
  Day: { sky: ['#4f86c6', '#9cc3e6', '#d8e6ee'], ground: '#4a5a3a', core: '#ffffff', glow: '#fff6dd' },
};

type Preview = { sizes: [number, number, number]; height: number; same: boolean; pressure: number; wind: number; sweep: boolean; sky: string };
const PREVIEW: Preview = { sizes: [1.5, 4, 10], height: 0.6, same: true, pressure: 1, wind: 0.2, sweep: false, sky: 'Sunset at sea' };

function load(): { params: ShimmerParams; preview: Preview } {
  try {
    const saved = JSON.parse(localStorage.getItem(STORE) ?? 'null') as { params?: Record<string, unknown>; preview?: Partial<Preview> } | null;
    const known = Object.entries(saved?.params ?? {}).filter(([k, v]) => k in SHIMMER_DEFAULTS && typeof v === 'number');
    return { params: { ...SHIMMER_DEFAULTS, ...(Object.fromEntries(known) as Partial<ShimmerParams>) }, preview: { ...PREVIEW, ...saved?.preview } };
  } catch {
    return { params: SHIMMER_DEFAULTS, preview: PREVIEW };
  }
}

/** The values as code for lib/sunShimmer.ts, rounded. */
const asCode = (p: ShimmerParams) => `export const SHIMMER_DEFAULTS: ShimmerParams = {\n${Object.entries(p).map(([k, v]) => `  ${k}: ${round(v)},`).join('\n')}\n};`;

const PANEL_W = 300;
const PANEL_H = 320;
const HORIZON = 230;
/** Px per degree when the suns are shown as their sizes in the sky. */
const SKY_SCALE = 9;

/** One sun over its horizon: its glare, its rippled disc (moved on the frame clock's beat), the ground over it. */
function SunPanel({ radius, preview, params, index }: { radius: number; preview: Preview; params: ShimmerParams; index: number }) {
  const disc = useRef<SVGPathElement>(null);
  const glareWide = useRef<SVGEllipseElement>(null);
  const glareClose = useRef<SVGEllipseElement>(null);
  const blur = useRef<SVGFEGaussianBlurElement>(null);
  const stop = useRef<SVGStopElement>(null);
  const info = useRef<HTMLDivElement>(null);
  const colors = SKIES[preview.sky] ?? SKIES['Sunset at sea']!;
  const r = preview.same ? 80 : Math.max(3, radius * SKY_SCALE);
  const id = `tuner-sun-${index}`;
  useEffect(() => {
    const start = performance.now();
    return onBeat((now) => {
      // The height in its own radii over the horizon; sweeping, from five radii down to under the ground in 20 s.
      const height = preview.sweep ? 5 - (((now - start) / 20_000) % 1) * 6 : preview.height;
      const altitude = height * radius;
      const ratio = sunFlattening(altitude, preview.pressure, radius, params);
      const shimmer = sunShimmer(altitude, preview.pressure, preview.wind, radius, params);
      const grain = sunGrain(radius, params);
      const cy = HORIZON - height * r * ratio;
      const cx = PANEL_W / 2;
      disc.current?.setAttribute('d', sunOutline(cx, cy, r, ratio, shimmer, now / 1000, 7 + index, HORIZON, grain, params));
      for (const [el, scale, ry] of [
        [glareWide.current, 3.7, 3.7],
        [glareClose.current, 2.2, 2.2 * ratio],
      ] as const) {
        el?.setAttribute('cx', String(cx));
        el?.setAttribute('cy', String(cy));
        el?.setAttribute('rx', String(r * scale));
        el?.setAttribute('ry', String(r * ry));
      }
      glareWide.current?.setAttribute('opacity', String(1 - params.glareWide * shimmer));
      glareClose.current?.setAttribute('opacity', String(1 - params.glareClose * shimmer));
      blur.current?.setAttribute('stdDeviation', `${(r * params.blurX * shimmer).toFixed(2)} ${(r * params.blurY * shimmer).toFixed(2)}`);
      stop.current?.setAttribute('offset', String(0.86 + params.rim * shimmer));
      if (info.current) info.current.textContent = `${radius}° radius · ${altitude.toFixed(1)}° up · shimmer ${shimmer.toFixed(2)} · grain ${grain.toFixed(2)} · height/width ${ratio.toFixed(2)}`;
    }, 'sun tuner');
  }, [radius, preview, params, r, index]);
  return (
    <div style={{ flex: '1 1 150px', maxWidth: PANEL_W, minWidth: 0 }}>
      <svg viewBox={`0 0 ${PANEL_W} ${PANEL_H}`} style={{ display: 'block', width: '100%', height: 'auto', borderRadius: 4 }}>
        <defs>
          <linearGradient id={`${id}-sky`} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor={colors.sky[0]} />
            <stop offset="0.75" stopColor={colors.sky[1]} />
            <stop offset="1" stopColor={colors.sky[2]} />
          </linearGradient>
          <radialGradient id={`${id}-wide`}>
            <stop offset="0" stopColor={colors.glow} stopOpacity={0.35} />
            <stop offset="1" stopColor={colors.glow} stopOpacity={0} />
          </radialGradient>
          <radialGradient id={`${id}-close`}>
            <stop offset={1 / 2.4} stopColor={colors.glow} stopOpacity={0.9} />
            <stop offset="1" stopColor={colors.glow} stopOpacity={0} />
          </radialGradient>
          <radialGradient id={`${id}-disc`}>
            <stop offset="0" stopColor={colors.core} />
            <stop ref={stop} offset="0.86" stopColor={colors.core} />
            <stop offset="1" stopColor={colors.core} stopOpacity={0} />
          </radialGradient>
          <filter id={`${id}-smear`} x="-20%" y="-25%" width="140%" height="150%">
            <feGaussianBlur ref={blur} stdDeviation="0" />
          </filter>
        </defs>
        <rect width={PANEL_W} height={HORIZON} fill={`url(#${id}-sky)`} />
        <g style={{ mixBlendMode: 'screen' }}>
          <ellipse ref={glareWide} fill={`url(#${id}-wide)`} />
          <ellipse ref={glareClose} fill={`url(#${id}-close)`} />
          <path ref={disc} fill={`url(#${id}-disc)`} filter={`url(#${id}-smear)`} />
        </g>
        <rect y={HORIZON} width={PANEL_W} height={PANEL_H - HORIZON} fill={colors.ground} />
      </svg>
      <div ref={info} style={{ fontSize: 11, color: '#9aa0aa', marginTop: 4, fontVariantNumeric: 'tabular-nums' }} />
    </div>
  );
}

function Row({ label, value, children }: { label: string; value?: string; children: React.ReactNode }) {
  return (
    <label style={{ display: 'block', margin: '0 0 10px' }}>
      <span style={{ display: 'flex', justifyContent: 'space-between' }}>
        <span>{label}</span>
        {value !== undefined && <output style={{ fontVariantNumeric: 'tabular-nums' }}>{value}</output>}
      </span>
      {children}
    </label>
  );
}

const heading = { fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 } as const;

export function SunTuner() {
  const [{ params: first, preview: firstPreview }] = useState(load);
  const [params, setParams] = useState(first);
  const [preview, setPreview] = useState(firstPreview);
  const [copied, setCopied] = useState('');
  const [paste, setPaste] = useState('');
  useEffect(() => localStorage.setItem(STORE, JSON.stringify({ params, preview })), [params, preview]);
  const set = (key: keyof ShimmerParams, value: number) => setParams((p) => ({ ...p, [key]: value }));
  const view = <K extends keyof Preview>(key: K, value: Preview[K]) => setPreview((p) => ({ ...p, [key]: value }));
  const changed = (key: keyof ShimmerParams) => round(params[key]) !== round(SHIMMER_DEFAULTS[key]);

  const copy = async () => {
    const text = asCode(params);
    try {
      await navigator.clipboard.writeText(text);
      setCopied('Copied: paste it to Claude, or into lib/sunShimmer.ts.');
    } catch {
      setCopied('The browser refused the clipboard: copy the text from the box below.');
      setPaste(text);
    }
  };
  const apply = () => {
    const body = paste.slice(paste.indexOf('{'), paste.lastIndexOf('}') + 1).replace(/(\w+):/g, '"$1":').replace(/,(\s*})/g, '$1');
    try {
      const pasted = Object.entries(JSON.parse(body) as Record<string, unknown>).filter(([k, v]) => k in SHIMMER_DEFAULTS && typeof v === 'number');
      setParams({ ...SHIMMER_DEFAULTS, ...(Object.fromEntries(pasted) as Partial<ShimmerParams>) });
      setCopied('Applied.');
    } catch {
      setCopied('Could not read that.');
    }
  };

  return (
    <div style={{ display: 'flex', minHeight: '100vh', fontFamily: 'system-ui, sans-serif', fontSize: 13, color: '#e6e8ec', background: '#202328' }}>
      <div style={{ flex: 1, minWidth: 0, padding: 16, display: 'flex', flexWrap: 'wrap', gap: 12, alignContent: 'flex-start', position: 'sticky', top: 0, height: '100vh', boxSizing: 'border-box', overflow: 'auto' }}>
        {preview.sizes.map((radius, i) => (
          <SunPanel key={i} index={i} radius={radius} preview={preview} params={params} />
        ))}
        <p style={{ width: '100%', color: '#9aa0aa', margin: 0 }}>
          Small, medium and big suns (their radius in the sky, set on the right).{' '}
          {preview.same ? 'Drawn at the same size, to compare the effect on each.' : 'Drawn at their sizes in the sky.'} The game draws its sun several degrees in radius (the real one is a quarter of a degree).
        </p>
      </div>
      <div style={{ width: 360, padding: '14px 16px', overflowY: 'auto', height: '100vh', boxSizing: 'border-box', borderLeft: '1px solid #33373e' }}>
        <h1 style={{ fontSize: 16, margin: '0 0 4px' }}>The low sun's shimmer</h1>
        <p style={{ margin: '0 0 12px', color: '#9aa0aa' }}>Changes show live and are kept in this browser. A setting changed from the default is marked •.</p>
        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 12 }}>
          <button type="button" onClick={() => void copy()}>
            Copy settings
          </button>
          <SaveDefaults editors={() => ({ sun: params })} onSaved={() => (Object.assign(SHIMMER_DEFAULTS, params), setParams({ ...params }))} />
          <button type="button" onClick={() => setParams(SHIMMER_DEFAULTS)}>
            Reset all
          </button>
        </div>
        {copied && <p style={{ margin: '0 0 10px', color: '#9fd39f' }}>{copied}</p>}

        <h2 style={heading}>Preview</h2>
        <Row label="Height over the horizon" value={preview.sweep ? 'sweeping' : `${preview.height.toFixed(2)} radii`}>
          <input type="range" min={-1} max={6} step={0.01} value={preview.height} disabled={preview.sweep} onChange={(e) => view('height', e.target.valueAsNumber)} style={{ width: '100%' }} />
        </Row>
        <label style={{ display: 'flex', gap: 6, margin: '0 0 8px' }}>
          <input type="checkbox" checked={preview.sweep} onChange={(e) => view('sweep', e.target.checked)} />
          Set and set again (from 5 radii up to under the ground, 20 s)
        </label>
        <label style={{ display: 'flex', gap: 6, margin: '0 0 10px' }}>
          <input type="checkbox" checked={preview.same} onChange={(e) => view('same', e.target.checked)} />
          Same size on screen
        </label>
        {(['Small sun', 'Medium sun', 'Big sun'] as const).map((label, i) => (
          <Row key={label} label={`${label}: radius`} value={`${preview.sizes[i]}°`}>
            <input
              type="range"
              min={0.3}
              max={20}
              step={0.1}
              value={preview.sizes[i]}
              onChange={(e) => {
                const sizes = [...preview.sizes] as Preview['sizes'];
                sizes[i] = e.target.valueAsNumber;
                view('sizes', sizes);
              }}
              style={{ width: '100%' }}
            />
          </Row>
        ))}
        <Row label="Air pressure" value={`${preview.pressure} bar`}>
          <input type="range" min={0} max={5} step={0.05} value={preview.pressure} onChange={(e) => view('pressure', e.target.valueAsNumber)} style={{ width: '100%' }} />
        </Row>
        <Row label="Wind" value={preview.wind.toFixed(2)}>
          <input type="range" min={0} max={1} step={0.01} value={preview.wind} onChange={(e) => view('wind', e.target.valueAsNumber)} style={{ width: '100%' }} />
        </Row>
        <label style={{ display: 'flex', justifyContent: 'space-between', margin: '0 0 12px' }}>
          <span>Sky</span>
          <select value={preview.sky} onChange={(e) => view('sky', e.target.value)}>
            {Object.keys(SKIES).map((s) => (
              <option key={s}>{s}</option>
            ))}
          </select>
        </label>

        {SHIMMER_GROUPS.map((group) => (
          <section key={group}>
            <h2 style={heading}>{group}</h2>
            {SHIMMER_SLIDERS.filter((x) => x.group === group).map(({ key, label, min, max, step, hint }) => (
              <label key={key} style={{ display: 'block', margin: '0 0 10px' }}>
                <span style={{ display: 'flex', justifyContent: 'space-between' }}>
                  <span>
                    {label} {changed(key) && '•'}
                  </span>
                  <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                    <output style={{ fontVariantNumeric: 'tabular-nums' }}>{round(params[key])}</output>
                    {changed(key) && (
                      <button type="button" title="Back to the default" style={{ padding: '0 5px' }} onClick={(e) => (e.preventDefault(), set(key, SHIMMER_DEFAULTS[key]))}>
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

        <h2 style={heading}>Paste settings</h2>
        <textarea value={paste} onChange={(e) => setPaste(e.target.value)} rows={6} style={{ width: '100%', boxSizing: 'border-box', fontFamily: 'monospace', fontSize: 11 }} placeholder="Paste copied settings here" />
        <button type="button" onClick={apply} disabled={!paste.trim()}>
          Apply
        </button>
      </div>
    </div>
  );
}
