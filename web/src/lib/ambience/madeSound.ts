// A sound made of tones and noise, described finely enough to follow a recording it was measured from without holding it (the owner, 2026-12-14:
// "Rework the sounds to match Carter Addon Pack much more"): noise whose spectrum is given in every sixth of an octave from 50 Hz up, every `step`
// seconds; tones, each its own pitch and level every step, gliding between. Made sample by sample (`synthMade`), off the page's thread (render.ts, a
// job 'made'), then played as a recording would be. Its noise shaped in the frequency domain, bin by bin: a hum that falls 80 dB in an octave falls so,
// no filter's skirt under it. Pure.

/** Its bands of noise: their middles (Hz), a sixth of an octave apart from 50 Hz. */
export const MADE_BANDS = Array.from({ length: 50 }, (_, k) => 50 * 2 ** (k / 6));
/** Levels are written one character a step: this alphabet, MADE_DB dB apart, the first silence. */
const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
export const MADE_DB = 1.25;

/**
 * A made sound: how long (s), its step (s); per band of MADE_BANDS its noise's level each step (a string: a character a step, ALPHABET[k] k - 1 steps
 * of MADE_DB under `top`, its first none); its tones, each from step `at` on, its pitch each step (Hz; one: held) and its level each step (as its
 * bands'); `top`, the amplitude of a level of 0 dB; `loop`: made to loop, its end faded into its start over so many seconds.
 */
export type Made = {
  length: number;
  step: number;
  top: number;
  noise: readonly string[];
  tones: readonly { at: number; f: readonly number[]; a: string }[];
  loop?: number;
};

/** A level written as its character: its amplitude (0 for silence). */
export const levelOf = (c: string, top: number): number => {
  const k = ALPHABET.indexOf(c);
  return k <= 0 ? 0 : top * 10 ** (-((k - 1) * MADE_DB) / 20);
};
/** An amplitude as its character, `top` its loudest; past the alphabet's reach under it, silence. */
export const charOf = (amp: number, top: number): string => {
  if (!(amp > 0)) return ALPHABET[0]!;
  const k = Math.round(-20 * Math.log10(amp / top) / MADE_DB) + 1;
  return k >= ALPHABET.length ? ALPHABET[0]! : ALPHABET[Math.max(1, k)]!;
};

/**
 * The frames its noise is made in (samples, at 48 kHz), each over its own part of the spectrum: long ones under `cross` Hz, fine enough there for a
 * sixth of an octave at 50 Hz; short ones over, quick enough for what changes from step to step; crossing smoothly between `cross[0]` and `cross[1]`.
 */
const FRAMES = { long: 8192, short: 2048, cross: [300, 500] as const };
/** In place: the discrete Fourier transform of (re, im), its length a power of two; `inverse`, its inverse (unscaled). */
function fft(re: Float64Array, im: Float64Array, inverse = false) {
  const n = re.length;
  for (let i = 1, j = 0; i < n; i++) {
    let bit = n >> 1;
    for (; j & bit; bit >>= 1) j ^= bit;
    j ^= bit;
    if (i < j) {
      [re[i], re[j]] = [re[j]!, re[i]!];
      [im[i], im[j]] = [im[j]!, im[i]!];
    }
  }
  for (let len = 2; len <= n; len <<= 1) {
    const a = ((inverse ? 2 : -2) * Math.PI) / len;
    const [wr, wi] = [Math.cos(a), Math.sin(a)];
    for (let i = 0; i < n; i += len) {
      let [cr, ci] = [1, 0];
      for (let k = 0; k < len / 2; k++) {
        const [p, q] = [i + k, i + k + len / 2];
        const xr = re[q]! * cr - im[q]! * ci;
        const xi = re[q]! * ci + im[q]! * cr;
        re[q] = re[p]! - xr;
        im[q] = im[p]! - xi;
        re[p] = re[p]! + xr;
        im[p] = im[p]! + xi;
        [cr, ci] = [cr * wr - ci * wi, cr * wi + ci * wr];
      }
    }
  }
}

/** Its samples at `rate`, its noise drawn from `seed` (the same each time for the same seed). */
export function synthMade(made: Made, rate: number, seed = 1): Float32Array {
  const extra = made.loop ?? 0;
  const length = Math.ceil((made.length + extra) * rate);
  const out = new Float32Array(length);
  const steps = Math.max(1, Math.round(made.length / made.step));
  // (Past its end, made to loop: its start again.)
  const cellAt = (row: Float32Array, t: number) => {
    const u = t / made.step;
    const i = Math.floor(u);
    const at = (k: number) => row[extra > 0 ? ((k % steps) + steps) % steps : Math.max(0, Math.min(row.length - 1, k))]!;
    return at(i) + (at(i + 1) - at(i)) * (u - i);
  };
  let s = seed >>> 0 || 1;
  const random = () => (s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32;
  // Its noise: each frame a spectrum, its bins as loud as its bands say there and then, its phases at random, overlapped under a window; low in long
  // frames, high in short ones (FRAMES).
  const rows = made.noise.map((levels) => Float32Array.from(levels, (c) => levelOf(c, made.top)));
  const scaleN = (n: number) => Math.round((n * rate) / 48000) || 1;
  const [lowN, highN] = [2 ** Math.round(Math.log2(scaleN(FRAMES.long))), 2 ** Math.round(Math.log2(scaleN(FRAMES.short)))];
  const share = (f: number, low: boolean) => {
    const u = Math.min(1, Math.max(0, (Math.log2(f) - Math.log2(FRAMES.cross[0])) / (Math.log2(FRAMES.cross[1]) - Math.log2(FRAMES.cross[0]))));
    const w = Math.cos((u * Math.PI) / 2);
    return low ? w : Math.sqrt(Math.max(0, 1 - w * w));
  };
  for (const [N, low] of [[lowN, true], [highN, false]] as const) {
    const HOP = N / 4;
    const bin = rate / N;
    // (Each bin's place among the bands: the band under it and how far to the next; its share of this part of the spectrum.)
    const place = Array.from({ length: N / 2 }, (_, k) => {
      const u = k === 0 ? -1 : 6 * Math.log2((k * bin) / 50);
      return [Math.floor(u), u - Math.floor(u), k === 0 ? 0 : share(k * bin, low)] as const;
    });
    const window = Float64Array.from({ length: N }, (_, i) => 0.5 - 0.5 * Math.cos((2 * Math.PI * i) / N));
    // (Hann windows overlapped by a quarter add up to 1.5: each made so much the quieter; a bin of amplitude 1 as loud, white, whatever the frame.)
    const scale = (1 / 1.5) * Math.sqrt(2 / N);
    const [re, im] = [new Float64Array(N), new Float64Array(N)];
    const band = new Float64Array(MADE_BANDS.length);
    for (let start = -N / 2; start < length; start += HOP) {
      const t = Math.max(0, (start + N / 2) / rate);
      for (let b = 0; b < band.length; b++) band[b] = rows[b] ? cellAt(rows[b]!, t) : 0;
      re.fill(0);
      im.fill(0);
      for (let k = 1; k < N / 2; k++) {
        const [b, f, w] = place[k]!;
        if (w <= 0) continue;
        const lo = b < 0 || b >= band.length ? 0 : band[b]!;
        const hi = b + 1 < 0 || b + 1 >= band.length ? 0 : band[b + 1]!;
        // (Under the first band, as the first; between two, the one nearer the more.)
        const amp = (b < 0 ? band[0]! : lo + (hi - lo) * f) * w;
        if (amp <= 0) continue;
        const phase = 2 * Math.PI * random();
        re[k] = amp * Math.cos(phase);
        im[k] = amp * Math.sin(phase);
        re[N - k] = re[k]!;
        im[N - k] = -im[k]!;
      }
      fft(re, im, true);
      for (let i = 0; i < N; i++) {
        const j = start + i;
        if (j >= 0 && j < length) out[j]! += re[i]! * window[i]! * scale;
      }
    }
  }
  // Its tones, sample by sample, each its pitch and level gliding from step to step.
  for (const tone of made.tones) {
    const amps = Float32Array.from(tone.a, (c) => levelOf(c, made.top));
    const freqs = Float32Array.from(tone.f);
    const from = Math.round(tone.at * made.step * rate);
    // (Made to loop, a tone held all through it goes on round it.)
    const round = extra > 0 && tone.at === 0 && amps.length >= steps - 1;
    const to = round ? length : Math.min(length, from + Math.round(amps.length * made.step * rate));
    let phase = random() * 2 * Math.PI;
    for (let j = Math.max(0, from); j < to; j++) {
      const u = (j - from) / rate / made.step;
      const i = round ? Math.floor(u) % amps.length : Math.min(amps.length - 1, Math.floor(u));
      const next = round ? (i + 1) % amps.length : Math.min(amps.length - 1, i + 1);
      // (How far between its step and the next: past its last step, held.)
      const w = round || i + 1 < amps.length ? u - Math.floor(u) : 0;
      const a = amps[i]! + (amps[next]! - amps[i]!) * w;
      const f = freqs.length > 1 ? freqs[Math.min(freqs.length - 1, i)]! + (freqs[Math.min(freqs.length - 1, next)]! - freqs[Math.min(freqs.length - 1, i)]!) * w : freqs[0]!;
      phase += (2 * Math.PI * f) / rate;
      out[j]! += a * Math.sin(phase);
    }
  }
  if (!extra) return out;
  // (Made to loop: its last `extra` seconds faded into its first, equal power, and cut to its length.)
  const kept = Math.round(made.length * rate);
  const n = Math.min(Math.round(extra * rate), length - kept);
  const looped = out.slice(0, kept);
  for (let i = 0; i < n; i++) {
    const u = i / n;
    looped[i] = out[i]! * Math.sin((u * Math.PI) / 2) + out[kept + i]! * Math.cos((u * Math.PI) / 2);
  }
  return looped;
}
