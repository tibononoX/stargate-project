// How far a slider's track is filled in orange (app.css `.ui-range`, `.vw-slider input`): its value's share of its
// range, as the CSS variable the track's gradient reads (Firefox fills it on its own).
import type { CSSProperties } from 'react';

export const rangeFill = (value: number, min = 0, max = 1): CSSProperties => ({ '--fill': `${(Math.min(1, Math.max(0, (value - min) / (max - min || 1))) * 100).toFixed(2)}%` }) as CSSProperties;
