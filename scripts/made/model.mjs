// Analysis of a recording into the made model's terms (web/src/lib/ambience/madeSound.ts): its tones tracked, its noise per sixth of an octave.
import { load, spectrum } from './fft.mjs';
export { load };
export const STEP = 0.025, RATE = 48000;
export const BANDS = Array.from({ length: 50 }, (_, k) => 50 * 2 ** (k / 6));
const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
export const DB = 1.25;
export const charOf = (amp, top) => { if (!(amp > 0)) return 'A'; const k = Math.round(-20 * Math.log10(amp / top) / DB) + 1; return k >= ALPHABET.length ? 'A' : ALPHABET[Math.max(1, k)]; };
export const levelOf = (c, top) => { const k = ALPHABET.indexOf(c); return k <= 0 ? 0 : top * 10 ** (-((k - 1) * DB) / 20); };
const sizeFor = (c) => (c < 300 ? 8192 : c < 1200 ? 4096 : 2048);
/** Spectra at every step, at the three sizes. */
export function spectra(s) {
  const frames = Math.ceil(s.length / RATE / STEP);
  const at = (n) => Array.from({ length: frames }, (_, i) => spectrum(s, Math.round(i * STEP * RATE) - n / 2, n));
  return { frames, by: { 8192: at(8192), 4096: at(4096), 2048: at(2048) } };
}
/** Tones tracked through the 4096 spectra: each { start, f[], db[] }. */
export function track(sp, most = 40) {
  const n = 4096, bin = RATE / n, S = sp.by[4096];
  const top = Math.max(...S.map((d) => Math.max(...d.slice(5, 1800))));
  const tracks = [], open = [];
  for (let i = 0; i < S.length; i++) {
    const d = S[i];
    const peaks = [];
    for (let k = Math.round(40 / bin); k < Math.min(d.length - 30, 9000 / bin); k++) {
      if (!(d[k] > d[k - 1] && d[k] >= d[k + 1]) || d[k] < top - 60) continue;
      const around = d.slice(k - 25, k + 26).slice().sort((x, y) => x - y)[25];
      if (d[k] - around < 9) continue;
      const [a, b, c] = [d[k - 1], d[k], d[k + 1]];
      const off = (0.5 * (a - c)) / (a - 2 * b + c || 1e-9);
      peaks.push({ f: (k + off) * bin, db: b - 0.25 * (a - c) * off });
    }
    peaks.sort((x, y) => y.db - x.db);
    const used = new Set();
    for (const p of peaks) {
      const t = open.find((t) => !used.has(t) && i - t.last <= 2 && Math.abs(p.f - t.f[t.f.length - 1]) < Math.max(4, 0.015 * p.f));
      if (t) { while (t.start + t.f.length < i) { t.f.push(t.f[t.f.length - 1]); t.db.push(t.db[t.db.length - 1] - 6); } t.f.push(p.f); t.db.push(p.db); t.last = i; used.add(t); }
      else { const nt = { start: i, f: [p.f], db: [p.db], last: i }; open.push(nt); tracks.push(nt); used.add(nt); }
    }
    for (let j = open.length - 1; j >= 0; j--) if (i - open[j].last > 2) open.splice(j, 1);
  }
  const kept = tracks.filter((t) => t.f.length >= 4).map((t) => ({ ...t, e: t.db.reduce((s, v) => s + 10 ** (v / 10), 0) }));
  kept.sort((a, b) => b.e - a.e);
  return kept.slice(0, most).map(({ start, f, db }) => ({ start, f, db }));
}
/** Each band's energy each step (dB), the tones' bins left out (their pitch each step, `notch` given). */
export function bandsOf(sp, notch) {
  return BANDS.map((c) => {
    const n = sizeFor(c), bin = RATE / n, S = sp.by[n];
    const [lo, hi] = [Math.round(c / 2 ** (1 / 12) / bin), Math.max(Math.round(c / 2 ** (1 / 12) / bin) + 1, Math.round(c * 2 ** (1 / 12) / bin))];
    return S.map((d, i) => {
      const skip = new Set();
      for (const t of notch) { const j = i - t.start; if (j >= 0 && j < t.f.length) { const k = Math.round(t.f[j] / bin); for (let q = -Math.ceil(2 * 4096 / n); q <= Math.ceil(2 * 4096 / n); q++) skip.add(k + q); } }
      let e = 0, m = 0; for (let k = lo; k < hi; k++) { if (skip.has(k)) continue; e += 10 ** (d[k] / 10); m++; }
      // (All its bins a tone's: as the median of those round it.)
      if (!m) { const r = d.slice(Math.max(0, lo - 10), hi + 10).sort((x, y) => x - y); e = 10 ** (r[r.length >> 1] / 10) * (hi - lo); }
      return 10 * Math.log10((e * (hi - lo)) / Math.max(1, m) + 1e-14);
    });
  });
}
/** A tone's level each step as the 4096 spectra show it (dB, the strongest bin within two of its pitch). */
export function toneDb(sp, t) {
  const bin = RATE / 4096, S = sp.by[4096];
  return t.f.map((f, j) => { const d = S[t.start + j]; if (!d) return -140; const k = Math.round(f / bin); let m = -140; for (let q = -2; q <= 2; q++) m = Math.max(m, d[k + q] ?? -140); return m; });
}
