// The sound tester's small pieces: a labelled slider, a row of choices, and playing once the browser lets it.
import type { ReactNode } from 'react';
import { audio } from '../../lib/audio.ts';
import { rangeFill } from '../../features/rangeFill.ts';

export const pct = (v: number) => `${Math.round(v * 100)} %`;
export const dB = (v: number) => `${v > 0 ? '+' : ''}${v.toFixed(v % 1 === 0 ? 0 : 1)} dB`;

export function Slider({ label, value, min = 0, max = 1, step = 0.01, shown = pct, set, title }: { label: ReactNode; value: number; min?: number; max?: number; step?: number; shown?: (v: number) => string; set: (v: number) => void; title?: string }) {
  return (
    <label className="st-slider" title={title}>
      <span>{label}</span>
      <input type="range" className="ui-range" min={min} max={max} step={step} value={value} style={rangeFill(value, min, max)} onChange={(e) => set(e.target.valueAsNumber)} />
      <output>{shown(value)}</output>
    </label>
  );
}

export function Choices<T extends string>({ label, options, value, pick }: { label: string; options: readonly (readonly [T, string])[]; value: T | null; pick: (v: T) => void }) {
  return (
    <div className="st-choices" role="group" aria-label={label}>
      {options.map(([id, name]) => (
        <button key={id} type="button" className={id === value ? 'on' : ''} aria-pressed={id === value} onClick={() => pick(id)}>
          {name}
        </button>
      ))}
    </div>
  );
}

/**
 * Does `then` once the sound runs: at once, or a moment after the page's first click (the browser starts the sound
 * then, the mixer a little later).
 */
export function whenHeard(then: () => void, tries = 40): void {
  if (audio.ambienceReport()?.on) then();
  else if (tries > 0) setTimeout(() => whenHeard(then, tries - 1), 50);
}
