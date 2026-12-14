// For the made sounds' fitter: node_modules/.bin/tsx scripts/made/check.mts <recording.wav> <name>: how far it is from the recording, and its floor.
// The fit's floor (ours against ours, noise drawn apart) and what is left beyond it, by band.
import { readFileSync } from 'node:fs';
import { BANDS, RATE, STEP, bandsOf, load, spectra, toneDb } from './model.mjs';
import { synthMade } from '../../web/src/lib/ambience/madeSound.ts';
const [file, name] = [process.argv[2], process.argv[3]];
const made = JSON.parse(readFileSync(`made-${name}.json`, 'utf8'));
const st = JSON.parse(readFileSync(`state-${name}.json`, 'utf8'));
const ref = load(file);
const [a, b] = [synthMade(made, RATE, 1), synthMade(made, RATE, 7)];
const [sr, sa, sb] = [spectra(ref), spectra(a), spectra(b)];
const [br, ba, bb] = [bandsOf(sr, st.tracks), bandsOf(sa, st.tracks), bandsOf(sb, st.tracks)];
const most = Math.max(...br.flat());
const rms = (xs: number[]) => Math.sqrt(xs.reduce((s, v) => s + v * v, 0) / Math.max(1, xs.length));
const cells = (x: number[][], y: number[][]) => { const out: number[] = []; x.forEach((row, k) => row.forEach((v, i) => { if (br[k][i] > most - 45) out.push(v - y[k][i]); })); return out; };
const lv = (s: Float32Array) => Array.from({ length: sr.frames }, (_, i) => { let e = 0; const o = Math.round(i * STEP * RATE); for (let k = 0; k < STEP * RATE; k++) e += (s[o + k] ?? 0) ** 2; return 10 * Math.log10(e / (STEP * RATE) + 1e-12); });
const [lr, la, lb] = [lv(ref), lv(a), lv(b)];
const top = Math.max(...lr);
const keep = (i: number) => lr[i] > top - 40;
const tones = (s1: any, s2: any) => { const out: number[] = []; st.tracks.forEach((t: any) => { const [x, y] = [toneDb(s1, t), toneDb(s2, t)]; x.forEach((v: number, j: number) => { if (v > most - 45) out.push(v - y[j]); }); }); return out; };
console.log(`${name}: recording vs ours: cells ${rms(cells(br, ba)).toFixed(1)}, tones ${rms(tones(sr, sa)).toFixed(1)}, each 25 ms ${rms(lr.map((v, i) => v - la[i]).filter((_, i) => keep(i))).toFixed(1)} dB rms`);
console.log(`${name}: ours vs ours (floor): cells ${rms(cells(ba, bb)).toFixed(1)}, tones ${rms(tones(sa, sb)).toFixed(1)}, each 25 ms ${rms(la.map((v, i) => v - lb[i]).filter((_, i) => keep(i))).toFixed(1)}`);
const pow = (row: number[]) => 10 * Math.log10(row.reduce((s, v) => s + 10 ** (v / 10), 0) / row.length);
console.log('bias by band (recording - ours, dB):', BANDS.map((c, k) => (pow(br[k]) > most - 60 ? `${Math.round(c)}:${(pow(br[k]) - pow(ba[k])).toFixed(0)}` : '')).filter(Boolean).join(' '));
let [er, ea] = [0, 0]; for (const v of ref) er += v * v; for (const v of a) ea += v * v;
console.log('loudness: recording', (10 * Math.log10(er / ref.length)).toFixed(1), 'ours', (10 * Math.log10(ea / a.length)).toFixed(1), 'dBFS');
