// A basic colour picker for one landscape layer: a bottom and a top colour (native colour inputs) and
// where the blend between them starts and ends. The CSS stays editable for anything else (a third stop,
// transparency); the picker then starts from the layer's default colour and replaces it.
import { isPlanetColor } from '@stargate/shared';
import { parseTwoStop, twoStopCss, type TwoStop } from '../lib/gradient.ts';
import { useSectionOpen } from '../lib/sections.ts';
import { rangeFill } from './rangeFill.ts';

type Props = {
  label: string;
  value: string;
  /** The layer's default colour, used when `value` is custom CSS the picker can't show. */
  fallback: string;
  error: string | undefined;
  onChange(css: string): void;
};

export function GradientPicker({ label, value, fallback, error, onChange }: Props) {
  const parsed = parseTwoStop(value);
  const g = parsed ?? parseTwoStop(fallback) ?? { bottom: '#000000', top: '#ffffff', from: 0, to: 100 };
  const [css, setCss] = useSectionOpen('editor:sky-css', false);
  const set = (patch: Partial<TwoStop>) => onChange(twoStopCss({ ...g, ...patch }));

  return (
    <div className={error ? 'gradient-picker invalid' : 'gradient-picker'} role="group" aria-label={label}>
      <span className="gradient-title">{label}</span>
      <div className="gradient-body">
        <div className="gradient-swatch" style={{ background: isPlanetColor(value) ? value : undefined }} aria-hidden="true" />
        <div className="gradient-controls">
          <label>
            <span>Top</span>
            <input type="color" value={g.top} onChange={(e) => set({ top: e.target.value })} />
          </label>
          <label>
            <span>Bottom</span>
            <input type="color" value={g.bottom} onChange={(e) => set({ bottom: e.target.value })} />
          </label>
          <label>
            <span>Blend starts at {g.from}%</span>
            <input
              type="range"
              className="ui-range"
              min={0}
              max={100}
              value={g.from}
              style={rangeFill(g.from, 0, 100)}
              onChange={(e) => {
                const from = Number(e.target.value);
                set({ from, to: Math.max(g.to, from) });
              }}
            />
          </label>
          <label>
            <span>Top colour from {g.to}%</span>
            <input
              type="range"
              className="ui-range"
              min={0}
              max={100}
              value={g.to}
              style={rangeFill(g.to, 0, 100)}
              onChange={(e) => {
                const to = Number(e.target.value);
                set({ to, from: Math.min(g.from, to) });
              }}
            />
          </label>
        </div>
      </div>
      {!parsed && isPlanetColor(value) && <span className="hint">Custom CSS: using the picker replaces it.</span>}
      <details open={css} onToggle={(e) => e.currentTarget.open !== css && setCss(e.currentTarget.open)}>
        <summary>CSS</summary>
        <input value={value} onChange={(e) => onChange(e.target.value)} spellCheck={false} aria-label={`${label} CSS`} />
      </details>
      {error && <span className="form-error">{error}</span>}
    </div>
  );
}
