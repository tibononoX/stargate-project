// The volume sliders' audio taper (the owner's request, 2026-12-05: the ear hears loudness by ratios, not by
// differences, so a slider that changes the gain in equal steps does all its work at its bottom end). A slider's place
// (0 to 1) is a level in decibels: equal moves, equal changes of loudness, as an audio-taper knob turns (a tenth of the
// gain, -20 dB, halfway; TAPER_DB from end to end); over its last tenth it fades on to silence, so its bottom is off.
// What is kept and played is the gain (the live app's `volume` key held the gain too: a player's level is the same
// after the change); only the sliders take their place from it and give it back. Pure.

/** The level at the slider's bottom end before its fade to silence, in dB under its top (full). */
export const TAPER_DB = 40;
/** The share of the slider's travel, from its bottom, over which it fades on to silence. */
export const FADE = 0.1;

const K = (TAPER_DB * Math.LN10) / 20;

/** The gain (0 to 1) a slider at `position` (0 to 1) gives. */
export function gainOf(position: number): number {
  const p = Math.min(1, Math.max(0, position));
  if (p <= 0) return 0;
  const tapered = Math.exp(K * (p - 1));
  return p < FADE ? tapered * (p / FADE) : tapered;
}

/** Where a slider stands (0 to 1) for a `gain` (0 to 1): the inverse of `gainOf`. */
export function positionOf(gain: number): number {
  const g = Math.min(1, Math.max(0, gain));
  if (g <= 0) return 0;
  const p = 1 + Math.log(g) / K;
  if (p >= FADE) return p;
  // Within the fade: the place whose gain it is (gainOf only rises: halved to it).
  let lo = 0;
  let hi = FADE;
  for (let i = 0; i < 40; i++) {
    const mid = (lo + hi) / 2;
    if (gainOf(mid) < g) lo = mid;
    else hi = mid;
  }
  return (lo + hi) / 2;
}

/** The volume sliders' steps: a fiftieth of their travel. */
export const VOLUME_STEPS = 50;
export const VOLUME_STEP = 1 / VOLUME_STEPS;

/**
 * Where a slider stands for a gain, on its steps: where the browser puts its thumb (a value between two steps it moves
 * to the nearer), so its thumb, its fill and its number agree. The gain kept stays as it is until the slider moves.
 */
export const sliderPosition = (gain: number) => Math.round(positionOf(gain) * VOLUME_STEPS) / VOLUME_STEPS;

/** A gain as its slider shows it: how far along the slider stands (on its steps), in percent. */
export const volumeShown = (gain: number) => `${Math.round(sliderPosition(gain) * 100)}`;
