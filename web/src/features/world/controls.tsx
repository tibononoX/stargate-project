// The world panel's controls (the scene viewer's, and the game's planet editor's: one set, so a change reaches both):
// a section that opens and closes (left as it was in this browser: lib/sections.ts), a dropdown on a row, a slider
// across the whole width with its name and value above it, a box to tick. `changed` marks a control in blue: changed
// since the preset was saved (the viewer) or since the planet was (the editor).
import type { CSSProperties, ReactNode } from 'react';
import { Section } from '../Section.tsx';
import './world.css';

/** A section of the panel, open or closed as it was last left in this browser (`closed`: closed the first time); they nest. */
export function Group({ id, title, changed, closed = false, children }: { id: string; title: string; changed?: boolean; closed?: boolean; children: ReactNode }) {
  return (
    <Section id={id} title={title} closed={closed} className={changed ? 'vw-group vw-group-changed' : 'vw-group'}>
      {children}
    </Section>
  );
}

/** A slider across the panel's whole width (finer control), its name and value above it, filled in orange to its thumb. */
export function Slider(props: { label: string; value: number; min: number; max: number; step: number; shown?: string; changed?: boolean; note?: string | undefined; onChange: (v: number) => void }) {
  const fill = props.max > props.min ? Math.min(100, Math.max(0, ((props.value - props.min) / (props.max - props.min)) * 100)) : 0;
  return (
    <label className={props.changed ? 'vw-slider vw-changed' : 'vw-slider'} title={props.changed ? 'Changed' : undefined}>
      <span className="vw-slider-head">
        <span>{props.label}</span>
        <output>{props.shown ?? props.value}</output>
      </span>
      <input type="range" min={props.min} max={props.max} step={props.step} value={props.value} style={{ '--fill': `${fill}%` } as CSSProperties} onChange={(e) => props.onChange(e.target.valueAsNumber)} />
      {props.note && <small className="vw-limit">{props.note}</small>}
    </label>
  );
}

/** A dropdown on a row. */
export function Pick<T extends string>(props: { label: string; value: T; options: readonly (readonly [T, string])[]; changed?: boolean; onChange: (v: T) => void }) {
  return (
    <label className={props.changed ? 'vw-row vw-changed' : 'vw-row'} title={props.changed ? 'Changed' : undefined}>
      <span>{props.label}</span>
      <select value={props.value} onChange={(e) => props.onChange(e.target.value as T)}>
        {props.options.map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </select>
    </label>
  );
}

/** A box to tick on a row, what it means said after it. */
export function Check(props: { label: string; checked: boolean; shown?: string; changed?: boolean; title?: string; onChange: (v: boolean) => void }) {
  return (
    <label className={props.changed ? 'vw-row vw-changed' : 'vw-row'} title={props.title}>
      <span>{props.label}</span>
      <input type="checkbox" checked={props.checked} onChange={(e) => props.onChange(e.target.checked)} />
      {props.shown !== undefined && <output>{props.shown}</output>}
    </label>
  );
}

/** A slider whose value runs over powers of ten (0 at its far left: none), for what spans orders of magnitude. */
export function LogSlider(props: { label: string; value: number; lo: number; hi: number; zero?: boolean; shown: string; changed?: boolean; note?: string | undefined; onChange: (v: number) => void }) {
  const { lo, hi } = props;
  const position = props.value <= 0 ? 0 : Math.max(props.zero ? 0.001 : 0, Math.min(1, (Math.log10(props.value) - lo) / (hi - lo)));
  return (
    <Slider
      label={props.label}
      value={position}
      min={0}
      max={1}
      step={0.001}
      shown={props.shown}
      {...(props.changed !== undefined ? { changed: props.changed } : {})}
      note={props.note}
      onChange={(p) => props.onChange(props.zero && p <= 0 ? 0 : Number(Math.pow(10, lo + (hi - lo) * p).toPrecision(3)))}
    />
  );
}

/**
 * A planet's seed on a row (its star system, its world, its land, down to the stones): typed, or rolled; `fixed`:
 * shown, not changed (a planet's own for good, for whoever can't move it).
 */
export function SeedRow(props: { seed: number; fixed?: boolean; changed?: boolean; onSeed: (seed: number) => void }) {
  return (
    <label className={props.changed ? 'vw-row vw-seed vw-changed' : 'vw-row vw-seed'}>
      <span>Seed</span>
      <input type="number" value={props.seed} disabled={props.fixed} onChange={(e) => props.onSeed(Math.max(1, Math.round(e.target.valueAsNumber || 1)))} />
      {!props.fixed && (
        <button type="button" onClick={() => props.onSeed(1 + Math.floor(Math.random() * 1_000_000))}>
          Roll
        </button>
      )}
    </label>
  );
}
