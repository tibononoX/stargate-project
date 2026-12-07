// The event horizon's tool's timeline (SoundTimeline.tsx): the gate's sound as a spectrum over its time, and the moments of the
// opening and the closing as keys moved by hand along it. Pure, tested (test/timeline.test.ts).
import { fourier } from '../lib/ambience/convolve.ts';
import { SHUTS_DEFAULTS, WHEN_DEFAULTS, type Opens, type Passage, type Shuts } from '../lib/vortex.ts';

// ------------------------------------------------------------------------------------------ the sound

/** The rate the sound is read at, Hz; a column each STEP ms, heard through a window of WINDOW samples (32 ms) round it. */
export const RATE = 32000;
export const STEP = 5;
const WINDOW = 1024;
/** The rows' pitches, from the lowest, Hz: each as far from the next, to the ear. */
export const ROWS = 96;
const LOW = 40;
const HIGH = 14000;
/** How far under the loudest a sound still shows, dB. */
const DEEP = 54;
export const pitchOf = (row: number) => LOW * (HIGH / LOW) ** (row / (ROWS - 1));
export const rowOf = (hz: number) => ((ROWS - 1) * Math.log(hz / LOW)) / Math.log(HIGH / LOW);

/** `levels`: column after column, each from its lowest row, 0 (silent) to 1 (the loudest there is), the lows held back 3 dB an octave (they would drown the rest); `loud`: how loud each is, 0 to 1. */
export type Spectrum = { columns: number; levels: Float32Array; loud: Float32Array };

export function spectrumOf(samples: Float32Array): Spectrum {
  const hop = (RATE * STEP) / 1000;
  const columns = Math.ceil(samples.length / hop);
  const { forward } = fourier(WINDOW);
  const bits = Math.log2(WINDOW);
  // (The transform leaves its values in bit-reversed order.)
  const place = Array.from({ length: WINDOW }, (_, k) => parseInt(k.toString(2).padStart(bits, '0').split('').reverse().join(''), 2));
  const hann = Float64Array.from({ length: WINDOW }, (_, i) => 0.5 - 0.5 * Math.cos((2 * Math.PI * i) / WINDOW));
  // Each row takes the strongest of the pitches nearest to it.
  const bin = (row: number) => (pitchOf(row) * WINDOW) / RATE;
  const spans = Array.from({ length: ROWS }, (_, row) => [Math.max(1, Math.round(bin(row - 0.5))), Math.min(WINDOW / 2 - 1, Math.round(bin(row + 0.5)))] as const);
  const levels = new Float32Array(columns * ROWS);
  const loud = new Float32Array(columns);
  const re = new Float64Array(WINDOW);
  const im = new Float64Array(WINDOW);
  for (let c = 0; c < columns; c++) {
    const from = Math.round(c * hop - WINDOW / 2);
    for (let i = 0; i < WINDOW; i++) re[i] = (samples[from + i] ?? 0) * hann[i]!;
    im.fill(0);
    forward(re, im);
    for (let row = 0; row < ROWS; row++) {
      const [first, last] = spans[row]!;
      let most = 0;
      for (let k = first; k <= Math.max(first, last); k++) most = Math.max(most, re[place[k]!]! ** 2 + im[place[k]!]! ** 2);
      levels[c * ROWS + row] = most * (pitchOf(row) / 1000);
    }
    // (Over two columns: smoother.)
    let sum = 0;
    for (let i = Math.round((c - 0.5) * hop); i < (c + 1.5) * hop; i++) sum += (samples[i] ?? 0) ** 2;
    loud[c] = Math.sqrt(sum / (2 * hop));
  }
  const loudest = levels.reduce((a, b) => Math.max(a, b), 1e-12);
  const highest = loud.reduce((a, b) => Math.max(a, b), 1e-6);
  return { columns, levels: levels.map((v) => Math.max(0, 1 + (10 * Math.log10(v / loudest + 1e-12)) / DEEP)), loud: loud.map((v) => v / highest) };
}

const SHADES = [[14, 16, 22], [33, 45, 92], [104, 62, 140], [222, 106, 62], [255, 206, 110], [255, 252, 236]] as const;
/** A level's colour: dark, blue, violet, orange, near white. */
export function shadeOf(level: number): [number, number, number] {
  const at = Math.min(1, Math.max(0, level)) * (SHADES.length - 1);
  const i = Math.min(SHADES.length - 2, Math.floor(at));
  return [0, 1, 2].map((c) => Math.round(SHADES[i]![c]! + (at - i) * (SHADES[i + 1]![c]! - SHADES[i]![c]!))) as [number, number, number];
}

// ------------------------------------------------------------------------------------------ the keys

/** A moment on the timeline: `ms` from the start of its sound. */
export type Key = { key: string; ms: number };
/** What each is, for whoever moves it. */
export const KEYS: Record<Passage['kind'], { key: string; name: string; about: string }[]> = {
  opening: [
    { key: 'flecks', name: 'Flecks', about: 'the first flecks appear' },
    { key: 'flare', name: 'Flare', about: 'the white starts to come in, from one side' },
    { key: 'white', name: 'White', about: 'the whole disc is white' },
    { key: 'burst', name: 'Burst', about: 'the kawoosh starts to come out' },
    { key: 'full', name: 'All out', about: 'the kawoosh is all the way out' },
    { key: 'back', name: 'Drawn back', about: 'it starts to be sucked back in' },
    { key: 'flat', name: 'Back in', about: 'it is back in the disc' },
    { key: 'clear', name: 'Clear', about: 'its last flakes are gone' },
    { key: 'calm', name: 'Calm', about: 'the surface is at rest' },
  ],
  closing: [
    { key: 'pale', name: 'Pales', about: 'the surface starts to go white' },
    { key: 'white', name: 'White', about: 'the whole disc is white' },
    { key: 'tear', name: 'Tears', about: 'the white starts to tear' },
    { key: 'torn', name: 'Last sparks', about: 'only its last sparks are left' },
    { key: 'gone', name: 'Gone', about: 'nothing is left' },
  ],
};
/** The timeline's two ends, ms from the sound's start. */
export const SPAN: Record<Passage['kind'], readonly [number, number]> = { opening: [-1000, 8500], closing: [-100, 3700] };
/** The closest two keys may be, ms. */
export const APART = 20;

export type Moments = { opens: Opens; shuts: Shuts };
export const DEFAULT_MOMENTS: Moments = { opens: WHEN_DEFAULTS, shuts: SHUTS_DEFAULTS };
/** How long after it begins its sound does. */
export const soundAt = (kind: Passage['kind'], m: Moments) => (kind === 'opening' ? m.opens.sound : 0);

export const keysOf = (kind: Passage['kind'], m: Moments): Key[] => KEYS[kind].map(({ key }) => ({ key, ms: (kind === 'opening' ? m.opens : m.shuts)[key as never] - soundAt(kind, m) }));

/** The moments with these keys. (An opening's first flecks always come as long after it begins: its sound, when they say.) */
export function withKeys(kind: Passage['kind'], m: Moments, keys: readonly Key[]): Moments {
  const at = Object.fromEntries(keys.map(({ key, ms }) => [key, ms]));
  if (kind === 'closing') return { ...m, shuts: { ...m.shuts, ...at } };
  const sound = m.opens.flecks - at.flecks!;
  return { ...m, opens: { ...m.opens, ...Object.fromEntries(keys.map(({ key, ms }) => [key, ms + sound])), sound } };
}

/**
 * A key moved to `to`, to the hundredth of a second, never past its neighbours; `rest`: those after it move along. The flecks
 * never start after the sound, nor anything else before it.
 */
export function moveKey(kind: Passage['kind'], keys: readonly Key[], key: string, to: number, rest = false): Key[] {
  const i = keys.findIndex((k) => k.key === key);
  if (i < 0) return [...keys];
  const flecks = key === 'flecks';
  const along = rest && !flecks ? keys.slice(i) : [keys[i]!];
  const before = keys[i - 1];
  const after = keys[i + along.length];
  const low = flecks || !before ? SPAN[kind][0] : Math.max(0, before.ms + APART);
  const high = flecks ? 0 : (after ? after.ms - APART : SPAN[kind][1]) - (along.at(-1)!.ms - keys[i]!.ms);
  const by = Math.min(high, Math.max(low, Math.round(to / 10) * 10)) - keys[i]!.ms;
  return keys.map((k) => (along.includes(k) ? { ...k, ms: k.ms + by } : k));
}

/** Saved or pasted keys, if they can be: every one a number, in their order. */
export function readKeys(kind: Passage['kind'], saved: unknown): Key[] | null {
  if (typeof saved !== 'object' || saved === null) return null;
  const keys = KEYS[kind].map(({ key }) => ({ key, ms: (saved as Record<string, unknown>)[key] as number }));
  const fits = keys.every(({ ms }, i) => Number.isFinite(ms) && ms >= SPAN[kind][0] && ms <= SPAN[kind][1] && (i === 0 || ms > keys[i - 1]!.ms));
  return fits && (kind === 'closing' || keys[0]!.ms <= 0) && keys[1]!.ms >= 0 ? keys : null;
}
