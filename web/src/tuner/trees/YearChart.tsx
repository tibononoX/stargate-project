// A place's year under the tree maker's slider (docs/seeded-trees-plan/04-their-seasons.md): its warmth, its rain, and what a species does with its leaves through it:
// their own colours, as high as there are leaves on it. Two small plots, one scale each, the same year; a line where the slider stands.
import { useMemo } from 'react';
import { lookOf, type Species } from './species.ts';
import type { TreePlace } from './world.ts';
import { atPhase, STEPS, yearOf } from './year.ts';

const WIDE = 240, HIGH = 34, LEAF = 26;
const css = (c: readonly number[]) => `rgb(${c.map((v) => Math.round(255 * Math.min(1, v))).join(',')})`;

/** The time of year in a word: its season, or where warmth hardly changes, its rains'. */
export function seasonWord(p: TreePlace, phase: number): string {
  const { warmth, rain } = yearOf(p), [cold, hot] = [Math.min(...warmth), Math.max(...warmth)];
  if (hot - cold > 9 && cold < 14) return ['Spring', 'Summer', 'Autumn', 'Winter'][Math.round(phase * 4) % 4]!;
  if (Math.min(...rain) > 0.6) return hot - cold < 6 ? 'No seasons to speak of' : atPhase(warmth, phase) > (hot + cold) / 2 ? 'The hot season' : 'The cooler season';
  return atPhase(rain, phase) > 0.6 ? 'The rains' : 'The dry season';
}

export function YearChart({ place, species, when }: { place: TreePlace; species: Species; when: number }) {
  const { warmth, rain } = useMemo(() => yearOf(place), [place]);
  const line = (v: readonly number[], low: number, high: number) => Array.from({ length: STEPS + 1 }, (_, k) => `${((k / STEPS) * WIDE).toFixed(1)},${(HIGH - 2 - ((v[k % STEPS]! - low) / Math.max(1e-6, high - low)) * (HIGH - 4)).toFixed(1)}`).join(' ');
  const [cold, hot] = [Math.min(...warmth), Math.max(...warmth)], [least, most] = [Math.min(...rain), Math.max(...rain)];
  const looks = useMemo(
    () =>
      Array.from({ length: STEPS }, (_, k) => {
        const look = lookOf(species, (k + 0.5) / STEPS), col = species.matter.cols[0];
        return { leaves: look.leaves, colour: css(col.map((v, j) => v * look.tone[0][j]!)) };
      }),
    [species],
  );
  const now = <line x1={when * WIDE} x2={when * WIDE} y1={0} y2={HIGH} className="year-now" />;
  const plot = (label: string, range: string, body: React.ReactNode, high = HIGH) => (
    <div className="year-plot">
      <span>
        {label} <small>{range}</small>
      </span>
      <svg viewBox={`0 0 ${WIDE} ${high}`} preserveAspectRatio="none" role="img" aria-label={`${label} through its year: ${range}`}>
        {body}
        {now}
      </svg>
    </div>
  );
  return (
    <div className="year-chart">
      {plot('Warmth', `${cold.toFixed(0)} to ${hot.toFixed(0)} °C`, (
        // (Under some 9° of change, drawn on a scale of 9: a steady year looks steady.)
        <polyline points={line(warmth, Math.min(cold, (cold + hot) / 2 - 4.5), Math.max(hot, (cold + hot) / 2 + 4.5))} className="year-warmth" />
      ))}
      {plot('Rain', `${least.toFixed(1)} to ${most.toFixed(1)} m a year`, <polygon points={`0,${HIGH} ${line(rain, 0, Math.max(most, 1))} ${WIDE},${HIGH}`} className="year-rain" />)}
      {plot(
        'Its leaves',
        '',
        looks.map(({ leaves, colour }, k) => <rect key={k} x={(k / STEPS) * WIDE} width={WIDE / STEPS + 0.4} y={LEAF * (1 - leaves)} height={LEAF * leaves} fill={colour} />),
        LEAF,
      )}
    </div>
  );
}
