// A long echo worked out ahead (docs/SOUND_PLAN.md, phase 6): a sound through an impulse response as the browser's
// ConvolverNode plays it, by large Fourier transforms, once, in the worker (render.ts). Live, a thunder's roll took
// about 3 % of a core all through a storm; made so, about a tenth of it. Pure, tested (test/ambienceRender.test.ts).

/**
 * The Fourier transform of `size` (a power of two) complex values and its inverse (times `size`), in place. The
 * transform leaves its values in bit-reversed order and the inverse takes them so: no time lost putting them in order.
 * Each half is finished before the next (the processor's caches hold it), its twiddles in a row, stage by stage.
 */
export function fourier(size: number): { forward(re: Float64Array, im: Float64Array): void; inverse(re: Float64Array, im: Float64Array): void } {
  const bits = Math.log2(size);
  if (!Number.isInteger(bits) || size < 4) throw new Error('a power of two, 4 at least');
  // Stage by stage, halves of 1 << b: their twiddles.
  const cos = Array.from({ length: bits }, (_, b) => Float64Array.from({ length: 1 << b }, (_v, k) => Math.cos((Math.PI * k) / (1 << b))));
  const sin = Array.from({ length: bits }, (_, b) => Float64Array.from({ length: 1 << b }, (_v, k) => Math.sin((Math.PI * k) / (1 << b))));
  /** What the caches hold: smaller than this, the stages run one after the other; larger, each half is finished first. */
  const BLOCK = 11;
  const apart = (re: Float64Array, im: Float64Array, from: number, b: number) => {
    const half = 1 << b;
    const c = cos[b]!;
    const s = sin[b]!;
    for (let k = 0; k < half; k++) {
      const p = from + k;
      const q = p + half;
      const pr = re[p]!, pi = im[p]!, qr = re[q]!, qi = im[q]!;
      const x = pr - qr, y = pi - qi, cr = c[k]!, ci = s[k]!;
      re[p] = pr + qr;
      im[p] = pi + qi;
      re[q] = x * cr + y * ci;
      im[q] = y * cr - x * ci;
    }
  };
  const together = (re: Float64Array, im: Float64Array, from: number, b: number) => {
    const half = 1 << b;
    const c = cos[b]!;
    const s = sin[b]!;
    for (let k = 0; k < half; k++) {
      const p = from + k;
      const q = p + half;
      const pr = re[p]!, pi = im[p]!, qr = re[q]!, qi = im[q]!, cr = c[k]!, ci = s[k]!;
      const x = qr * cr - qi * ci, y = qi * cr + qr * ci;
      re[q] = pr - x;
      im[q] = pi - y;
      re[p] = pr + x;
      im[p] = pi + y;
    }
  };
  /** The transform's last two stages (`foursBack`: the inverse's first two) at once: no twiddle but a quarter turn. */
  const fours = (re: Float64Array, im: Float64Array, from: number, to: number) => {
    for (let i = from; i < to; i += 4) {
      const ar = re[i]!, ai = im[i]!, br = re[i + 1]!, bi = im[i + 1]!, cr = re[i + 2]!, ci = im[i + 2]!, dr = re[i + 3]!, di = im[i + 3]!;
      const sr = ar + cr, si = ai + ci, tr = br + dr, ti = bi + di, ur = ar - cr, ui = ai - ci, vr = bi - di, vi = dr - br;
      re[i] = sr + tr;
      im[i] = si + ti;
      re[i + 1] = sr - tr;
      im[i + 1] = si - ti;
      re[i + 2] = ur + vr;
      im[i + 2] = ui + vi;
      re[i + 3] = ur - vr;
      im[i + 3] = ui - vi;
    }
  };
  const foursBack = (re: Float64Array, im: Float64Array, from: number, to: number) => {
    for (let i = from; i < to; i += 4) {
      const ar = re[i]!, ai = im[i]!, br = re[i + 1]!, bi = im[i + 1]!, cr = re[i + 2]!, ci = im[i + 2]!, dr = re[i + 3]!, di = im[i + 3]!;
      const sr = ar + br, si = ai + bi, tr = ar - br, ti = ai - bi, ur = cr + dr, ui = ci + di, vr = di - ci, vi = cr - dr;
      re[i] = sr + ur;
      im[i] = si + ui;
      re[i + 1] = tr + vr;
      im[i + 1] = ti + vi;
      re[i + 2] = sr - ur;
      im[i + 2] = si - ui;
      re[i + 3] = tr - vr;
      im[i + 3] = ti - vi;
    }
  };
  const forward = (re: Float64Array, im: Float64Array, from: number, b: number) => {
    if (b > BLOCK) {
      apart(re, im, from, b - 1);
      forward(re, im, from, b - 1);
      forward(re, im, from + (1 << (b - 1)), b - 1);
      return;
    }
    const to = from + (1 << b);
    for (let stage = b - 1; stage >= 2; stage--) for (let i = from; i < to; i += 2 << stage) apart(re, im, i, stage);
    fours(re, im, from, to);
  };
  const inverse = (re: Float64Array, im: Float64Array, from: number, b: number) => {
    if (b > BLOCK) {
      inverse(re, im, from, b - 1);
      inverse(re, im, from + (1 << (b - 1)), b - 1);
      together(re, im, from, b - 1);
      return;
    }
    const to = from + (1 << b);
    foursBack(re, im, from, to);
    for (let stage = 2; stage < b; stage++) for (let i = from; i < to; i += 2 << stage) together(re, im, i, stage);
  };
  return { forward: (re, im) => forward(re, im, 0, bits), inverse: (re, im) => inverse(re, im, 0, bits) };
}

/** A stereo impulse response ready to convolve: its sides' transforms, its length. */
export type Echo = { size: number; length: number; transform: ReturnType<typeof fourier>; left: [Float64Array, Float64Array]; right: [Float64Array, Float64Array] };

export function echoOf([left, right]: [Float32Array, Float32Array]): Echo {
  let size = 4;
  while (size < 2.5 * left.length) size *= 2;
  const transform = fourier(size);
  const side = (h: Float32Array): [Float64Array, Float64Array] => {
    const re = new Float64Array(size);
    // (Over the size: the inverse transform gives its values that many times over.)
    for (let i = 0; i < h.length; i++) re[i] = h[i]! / size;
    const im = new Float64Array(size);
    transform.forward(re, im);
    return [re, im];
  };
  return { size, length: left.length, transform, left: side(left), right: side(right) };
}

/** Stereo samples through a stereo echo, each side its own: the whole of it, to the end of its tail. */
export function convolve([left, right]: [Float32Array, Float32Array], echo: Echo): [Float32Array, Float32Array] {
  const { size, length, transform } = echo;
  const [lr, li] = echo.left;
  const [rr, ri] = echo.right;
  const total = left.length + length - 1;
  const outLeft = new Float32Array(total);
  const outRight = new Float32Array(total);
  const hop = size - length + 1;
  const re = new Float64Array(size);
  const im = new Float64Array(size);
  /** The value at `i` times the echo's, `m` where its mirror (the frequency as far under 0) is. */
  const times = (i: number, m: number) => {
    const a = re[i]!, b = im[i]!, c = re[m]!, d = im[m]!;
    // The two sides' own transforms, taken apart; each times its echo's; put together again.
    const lx = (a + c) / 2, ly = (b - d) / 2, rx = (b + d) / 2, ry = (c - a) / 2;
    const px = lx * lr[i]! - ly * li[i]!, py = lx * li[i]! + ly * lr[i]!;
    const qx = rx * rr[i]! - ry * ri[i]!, qy = rx * ri[i]! + ry * rr[i]!;
    re[i] = px - qy;
    im[i] = py + qx;
    re[m] = px + qy;
    im[m] = qx - py;
  };
  for (let from = 0; from < left.length; from += hop) {
    // Both sides in one transform, the left its real part, the right its imaginary one.
    re.fill(0);
    im.fill(0);
    re.set(left.subarray(from, from + hop));
    im.set(right.subarray(from, from + hop));
    transform.forward(re, im);
    // In bit-reversed order, 0 and the highest are their own mirrors; in each [n, 2n), the first mirrors the last.
    times(0, 0);
    times(1, 1);
    for (let n = 2; n < size; n *= 2) for (let i = n, m = 2 * n - 1; i < m; i++, m--) times(i, m);
    transform.inverse(re, im);
    const end = Math.min(size, total - from);
    for (let i = 0; i < end; i++) {
      outLeft[from + i] = outLeft[from + i]! + re[i]!;
      outRight[from + i] = outRight[from + i]! + im[i]!;
    }
  }
  return [outLeft, outRight];
}

/** The factor a ConvolverNode puts on its impulse response at `rate` (the Web Audio spec's normalization). */
export function convolverScale(sides: Float32Array[], rate: number): number {
  let power = 0;
  for (const side of sides) for (const v of side) power += v * v;
  power = Math.max(0.000125, Math.sqrt(power / (sides.length * sides[0]!.length)));
  return (0.00125 / power) * (44100 / rate);
}

/** Every other sample, what is over half the new rate taken out first (a windowed sinc): half the rate, the rest as it was. */
export function halved(samples: Float32Array): Float32Array {
  const REACH = 63;
  const taps = Float64Array.from({ length: 2 * REACH + 1 }, (_, i) => {
    const x = i - REACH;
    const sinc = x === 0 ? 0.5 : Math.sin((Math.PI * x) / 2) / (Math.PI * x);
    return sinc * (0.42 + 0.5 * Math.cos((Math.PI * x) / REACH) + 0.08 * Math.cos((2 * Math.PI * x) / REACH));
  });
  const out = new Float32Array(Math.ceil(samples.length / 2));
  for (let i = 0; i < out.length; i++) {
    let v = 0;
    for (let t = 0; t < taps.length; t++) v += taps[t]! * (samples[2 * i + t - REACH] ?? 0);
    out[i] = v;
  }
  return out;
}
