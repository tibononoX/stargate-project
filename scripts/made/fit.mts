// Fits a made sound (web/src/lib/ambience/madeSound.ts) to a recording, cell by cell: made as the game makes it, measured as the recording is (model.mjs),
// put right round after round. Run from a folder of its own, its recordings outside the repository (none of them goes in it), mono WAVs at 48 kHz:
//   node_modules/.bin/tsx scripts/made/fit.mts <recording.wav> <name> [rounds] [loop: 1]
// writes state-<name>.json (to go on from) and made-<name>.json (the made sound); loop.mjs, stretch.mjs shape it; write.mjs writes craftMade.ts.
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { BANDS, RATE, STEP, bandsOf, charOf, load, spectra, toneDb, track } from './model.mjs';
import { synthMade } from '../../web/src/lib/ambience/madeSound.ts';
const [file, name, rounds = 8, loop = 0] = [process.argv[2], process.argv[3], Number(process.argv[4] ?? 8), Number(process.argv[5] ?? 0)];
const ref = load(file);
const sp = spectra(ref);
const frames = sp.frames;
const statePath = `state-${name}.json`;
let st;
if (existsSync(statePath)) st = JSON.parse(readFileSync(statePath, 'utf8'));
else {
  const tracks = track(sp);
  st = { tracks: tracks.map((t) => ({ start: t.start, f: t.f.map((v) => Math.round(v * 10) / 10) })), noise: null, tones: tracks.map((t) => t.db.map((d) => 4 * Math.sqrt(10 ** (d / 10) / 4096))) };
}
const refBands = bandsOf(sp, st.tracks);
const refTones = st.tracks.map((t) => toneDb(sp, t));
const most = Math.max(...refBands.flat());
st.noise ??= refBands.map((row) => row.map((d) => (d < most - 75 ? 0 : 10 ** ((d - most) / 20) * 0.05)));
const steady = (f) => (Math.max(...f) / Math.min(...f) < 1.003 ? [Math.round((f.reduce((a, b) => a + b, 0) / f.length) * 10) / 10] : f);
const made = () => ({ length: frames * STEP, step: STEP, top: 1, noise: st.noise.map((row) => row.map((a) => charOf(a, 1)).join('')), tones: st.tracks.map((t, i) => ({ at: t.start, f: steady(t.f), a: st.tones[i].map((a) => charOf(a, 1)).join('') })), ...(loop ? { loop: 0.1 } : {}) });
const rms = (xs) => Math.sqrt(xs.reduce((s, v) => s + v * v, 0) / Math.max(1, xs.length));
const level25 = (s) => Array.from({ length: frames }, (_, i) => { let e = 0; const a = Math.round(i * STEP * RATE); for (let k = 0; k < STEP * RATE; k++) e += (s[a + k] ?? 0) ** 2; return 10 * Math.log10(e / (STEP * RATE) + 1e-12); });
const refLevel = level25(ref);
try {
  for (let r = 0; r < rounds; r++) {
    const s = synthMade(made(), RATE, 1);
    const ours = spectra(s);
    const ourBands = bandsOf(ours, st.tracks);
    const ourTones = st.tracks.map((t) => toneDb(ours, t));
    const cells = [], toneE = [];
    st.noise = st.noise.map((row, b) => row.map((a, i) => {
      const ref3 = refBands[b].slice(Math.max(0, i - 1), i + 2), our3 = ourBands[b].slice(Math.max(0, i - 1), i + 2);
      const err = 10 * Math.log10(ref3.reduce((x, v) => x + 10 ** (v / 10), 0) / Math.max(1e-30, our3.reduce((x, v) => x + 10 ** (v / 10), 0)));
      if (refBands[b][i] > most - 45) cells.push(refBands[b][i] - ourBands[b][i]);
      if (refBands[b][i] < most - 75) return 0;
      const base = a > 0 ? a : 1e-4;
      return Math.min(1000, base * 10 ** ((Math.max(-20, Math.min(20, err)) * 0.7) / 20));
    }));
    st.tones = st.tones.map((row, t) => row.map((a, j) => { const e = refTones[t][j] - ourTones[t][j]; if (refTones[t][j] > most - 45) toneE.push(e); return Math.min(5, Math.max(1e-6, a * 10 ** ((Math.max(-20, Math.min(20, e)) * 0.7) / 20))); }));
    const lv = level25(s);
    const whole = refLevel.map((v, i) => v - lv[i]).filter((_, i) => refLevel[i] > Math.max(...refLevel) - 40);
    console.log(`${name} round ${r}: cells ${rms(cells).toFixed(1)} dB rms, tones ${rms(toneE).toFixed(1)}, each 25 ms ${rms(whole).toFixed(1)}`);
    writeFileSync(statePath, JSON.stringify(st));
    writeFileSync(`made-${name}.json`, JSON.stringify(made()));
    if (r === rounds - 1) writeFileSync(`ours-${name}.raw`, Buffer.from(Int16Array.from(s, (v) => Math.round(Math.max(-1, Math.min(1, v)) * 32767)).buffer));
  }
} finally {
  // (Nothing to close.)
}
console.log(name, 'tones', st.tracks.length, 'frames', frames, 'size', JSON.stringify(made()).length, 'bytes');
process.exit(0);
