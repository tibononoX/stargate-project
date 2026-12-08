// The scene viewer's "Gate light" sliders (lib/gateLighting.ts; the owner's request, 2026-12-08): how strongly the gate lights the world and
// itself, live; saved as the game's where it is made, or copied out.
import { useEffect, useState } from 'react';
import { SaveDefaults } from '../features/SaveDefaults.tsx';
import { Slider } from '../features/world/controls.tsx';
import { LIGHTING_DEFAULTS, LIGHTING_SLIDERS, lightingLines, setLighting, type GateLighting } from '../lib/gateLighting.ts';

export function GateLightControls({ lighting, onChange }: { lighting: Partial<GateLighting>; onChange: (l: Partial<GateLighting>) => void }) {
  const [copied, setCopied] = useState<string | null>(null);
  const lines = lightingLines(lighting);
  const without = (key: keyof GateLighting) => Object.fromEntries(Object.entries(lighting).filter(([k]) => k !== key));
  return (
    <>
      {LIGHTING_SLIDERS.map((group) => (
        <div key={group.title} role="group" aria-label={group.title}>
          <p className="vw-note">{group.title}</p>
          {group.sliders.map(({ key, label, max }) => {
            const value = lighting[key] ?? LIGHTING_DEFAULTS[key];
            const changed = value !== LIGHTING_DEFAULTS[key];
            return <Slider key={key} label={label} value={value} min={0} max={max} step={0.05} shown={`${Math.round(value * 100)} %`} changed={changed} onReset={changed ? () => onChange(without(key)) : undefined} onChange={(v) => onChange({ ...lighting, [key]: v })} />;
          })}
        </div>
      ))}
      <SaveDefaults
        className="vw-reset"
        disabled={!lines}
        editors={() => ({ gateLight: { ...LIGHTING_DEFAULTS, ...lighting } })}
        onSaved={() => {
          Object.assign(LIGHTING_DEFAULTS, lighting);
          onChange({});
        }}
      />
      <button type="button" className="vw-reset" disabled={!lines} onClick={() => void navigator.clipboard.writeText(lines).then(() => setCopied(lines), () => setCopied(null))}>
        {lines && copied === lines ? 'Copied' : 'Copy changes'}
      </button>
      <button type="button" className="vw-reset" disabled={!lines} onClick={() => onChange({})}>
        Back to the game&apos;s
      </button>
    </>
  );
}

/** The page's gates lit that way while it is open. */
export function useGateLighting(lighting: Partial<GateLighting> | undefined) {
  useEffect(() => setLighting(lighting ?? {}), [lighting]);
  useEffect(() => () => setLighting({}), []);
}
