// The 3D planet viewer's season slider (the owner's request, 2026-12-12: "I'd like a slider to preview seasons in the planet viewer"): its maps at one
// moment of its year instead of over all of it (system/season.ts), from the middle of its north's winter to the next.
import { useMemo } from 'react';
import { HelpTip } from '../../features/HelpTip.tsx';
import type { Made, StepId } from '../system/made.ts';
import { seasonName, whiteThen, type SeasonNow, type Year } from '../system/season.ts';

/** The steps whose maps change through its year. */
export const SEASONAL: ReadonlySet<StepId> = new Set<StepId>(['warmth', 'rain', 'space']);
/** The moment of its year (season.ts `SeasonNow`) the slider stands at, 0 to 1 along it: its middle, its north's summer's. */
export const momentOf = (slider: number) => (slider + 0.5) % 1;
/** The slider's place in the page's address: none for the whole year. */
export function sliderFrom(asked: string | null): number | null {
  const v = asked === null || asked === '' ? NaN : Number(asked);
  return Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : null;
}
/** Where its year is, in words: its seasons in its north and its south, the day. */
export function yearWords(year: Year, slider: number, days: number): string {
  const at = momentOf(slider);
  const [north, south] = [seasonName(year, at), seasonName(year, at, true)];
  const long = Math.max(1, Math.round(days));
  const day = `day ${Math.min(long, 1 + Math.floor(slider * long)).toLocaleString('en')} of ${long.toLocaleString('en')}`;
  return north ? `${north[0]!.toUpperCase()}${north.slice(1)} in the north, ${south} in the south: ${day}` : day[0]!.toUpperCase() + day.slice(1);
}

export function SeasonBar({ made, year, now, step, slider, onSlider }: { made: Made; year: Year; now: SeasonNow | null; step: StepId; slider: number | null; onSlider: (slider: number | null) => void }) {
  const days = made.steps.year;
  const white = useMemo(() => (now && step === 'space' ? whiteThen(made, now) : null), [made, now, step]);
  // (A world whose sun stands still, on a round orbit: every day like the next.)
  if (year.most < 0.05 && !year.halves)
    return <p className="pv-season pv-seasonless">{made.map.sunward ? 'No seasons: its sun never moves' : 'No seasons: its axis hardly leans'}</p>;
  return (
    <div className="pv-season" role="group" aria-label="Its seasons">
      <button type="button" aria-pressed={slider === null} onClick={() => onSlider(null)} title={step === 'space' ? 'Its plants in their summer, and only the ice that never melts' : 'Over its whole year'}>
        All year
      </button>
      <input
        type="range"
        min={0}
        max={1}
        step={0.005}
        value={slider ?? 0.5}
        data-off={slider === null || undefined}
        onChange={(e) => onSlider(Number(e.target.value))}
        aria-label="The moment of its year"
        aria-valuetext={slider === null ? 'all year' : yearWords(year, slider, days)}
      />
      <HelpTip label="Its seasons">
        <span className="helpTipPara">One moment of its year instead of all of it: its warmth and its rain then; from space its snow, its frozen seas and lakes, its plants’ colours. The slider’s middle is its north’s summer.</span>
        <span className="helpTipPara">Its seasons go deeper the more its axis leans and the longer its year is: in a year of a few weeks, there is hardly time for one. Its rain belt goes with its summer: its land wet under it, hardly a drop where it has left.</span>
      </HelpTip>
      <output>
        {slider === null ? `Its year: ${Math.round(days).toLocaleString('en')} days` : yearWords(year, slider, days)}
        {white !== null && `; snow or ice on ${Math.round(100 * white)} % of it`}
      </output>
    </div>
  );
}
