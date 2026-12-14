// A plain FFT and a Hann-windowed power spectrum, for the made sounds' fitter (fit.mts), and WAV loading (16-bit mono).
import { readFileSync } from 'node:fs';
export function load(file) {
  const b = readFileSync(file);
  const data = b.indexOf('data');
  const n = b.readUInt32LE(data + 4) / 2;
  const s = new Float32Array(n);
  for (let i = 0; i < n; i++) s[i] = b.readInt16LE(data + 8 + i * 2) / 32768;
  return s;
}
export function fft(re, im) {
  const n = re.length;
  for (let i = 1, j = 0; i < n; i++) { let bit = n >> 1; for (; j & bit; bit >>= 1) j ^= bit; j ^= bit; if (i < j) { [re[i], re[j]] = [re[j], re[i]]; [im[i], im[j]] = [im[j], im[i]]; } }
  for (let len = 2; len <= n; len <<= 1) {
    const a = (-2 * Math.PI) / len;
    for (let i = 0; i < n; i += len) for (let k = 0; k < len / 2; k++) {
      const [c, s] = [Math.cos(a * k), Math.sin(a * k)];
      const [xr, xi] = [re[i + k + len / 2] * c - im[i + k + len / 2] * s, re[i + k + len / 2] * s + im[i + k + len / 2] * c];
      re[i + k + len / 2] = re[i + k] - xr; im[i + k + len / 2] = im[i + k] - xi; re[i + k] += xr; im[i + k] += xi;
    }
  }
}
/** Power spectrum (dB) of `n` samples from `at`, Hann-windowed. */
export function spectrum(s, at, n) {
  const re = new Float64Array(n), im = new Float64Array(n);
  for (let i = 0; i < n; i++) re[i] = (s[at + i] ?? 0) * (0.5 - 0.5 * Math.cos((2 * Math.PI * i) / (n - 1)));
  fft(re, im);
  return Array.from({ length: n / 2 }, (_, k) => 10 * Math.log10((re[k] ** 2 + im[k] ** 2) / n + 1e-14));
}
