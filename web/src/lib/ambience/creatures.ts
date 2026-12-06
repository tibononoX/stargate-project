// The planets' choruses as sound (docs/SOUND_PLAN.md, phase 2): a species' many individuals calling together (life.ts
// Chorus: crickets, katydids, cicadas, grasshoppers, frogs, an alien world's clicking, ticking or glassy chorus),
// rendered by code once per planet into a few seconds of buffer the voice loops (lifeVoices.ts). Each individual its own
// place across the view, its own distance and a shade of its own pitch; its calls a little its own pace, fitted so the
// loop joins seamlessly. Pure, tested (test/ambienceLife.test.ts). Nothing recorded.
import { seededRandom } from '@stargate/shared/random';
import type { Call, Chorus } from './life.ts';

/** The choruses' rate (Hz): nothing in them above about 11 kHz (a grasshopper's scrape, a katydid's rasp). */
export const CHORUS_RATE = 24000;
/** A chorus's highest peak in its loop (its level 1): twice full scale, as the beds play at a tenth of it or less. */
export const CHORUS_PEAK = 2;

/** How long a chorus's two loops last (s): long enough for its calls (a cicada's song of seconds), apart enough never to line up. */
export function chorusSeconds(call: Call, layer: number): number {
  const length = (call.pulses - 1) / call.pulseRate + call.pulse.length;
  return Math.max(6, call.period * 1.2, length * 1.3) * (layer === 0 ? 1 : 1.21);
}

/** A call's length (s): its pulses at their rate, the last one's own. */
export const callLength = (call: Call) => (call.pulses - 1) / call.pulseRate + call.pulse.length;

/**
 * One loop of a chorus (`layer` 0 or 1: each half its individuals, a loop of its own length, `seconds`), stereo, at
 * `rate`: as loud while it calls as every voice at level 1 (its loudest tenths of a second about 0.2 RMS, -14 dB),
 * its peaks at most CHORUS_PEAK.
 */
export function renderChorus(chorus: Chorus, rate: number, seconds: number, layer: number): [Float32Array, Float32Array] {
  const length = Math.max(1, Math.round(rate * seconds));
  const left = new Float32Array(length);
  const right = new Float32Array(length);
  const random = seededRandom(chorus.seed, 50 + layer);
  const call = chorus.call;
  const span = callLength(call);
  const n = Math.max(1, Math.round(chorus.individuals / 2));
  for (let k = 0; k < n; k++) {
    const pan = -0.9 + 1.8 * random();
    const gain = 0.35 + 0.65 * random();
    const gains: [number, number] = [gain * Math.sqrt((1 - pan) / 2), gain * Math.sqrt((1 + pan) / 2)];
    const tune = 2 ** ((random() - 0.5) * 0.06);
    // Its calls a little its own pace, a whole number of them in the loop (so it joins), never overlapping.
    const own = call.period * (0.9 + 0.2 * random());
    const count = Math.max(1, Math.round(seconds / Math.max(own, span + 0.05)));
    const period = seconds / count;
    const phase = random() * period;
    for (let c = 0; c < count; c++) {
      // Now and then one stays silent a call.
      if (random() < 0.1) continue;
      const start = phase + c * period;
      for (let j = 0; j < call.pulses; j++) {
        const x = call.pulses > 1 ? j / (call.pulses - 1) : 0.5;
        const swell = call.swell > 0 ? Math.sin(Math.PI * Math.min(1, Math.max(0, x))) ** call.swell : 1;
        const f = call.pulse.f * tune * (call.alternate !== 1 && j % 2 === 1 ? call.alternate : 1);
        const to = call.pulse.to > 0 ? call.pulse.to * tune : f;
        pulse(left, right, rate, start + j / call.pulseRate, call.pulse.kind, f, to, call.pulse.length, call.pulse.q, gains, swell * (0.85 + 0.15 * random()), random);
      }
    }
  }
  // Its loudness as the ear takes it while it calls: its loudest tenths of a second (the 90th percentile of their
  // RMS; the ear sums about that long, so a click is quieter than a tone as loud at its peak), not the silences
  // between (a sparse chorus is as loud while it calls as a dense one, only less often); its peaks held.
  let peak = 0;
  for (let i = 0; i < length; i++) peak = Math.max(peak, Math.abs(left[i]!), Math.abs(right[i]!));
  const rms = loudestTenths(left, right, rate);
  // (Its peaks may pass full scale here: a chorus plays at a tenth of it at most, and a click is mostly peak.)
  const scale = rms > 0 ? Math.min(0.2 / rms, CHORUS_PEAK / peak) : 0;
  for (let i = 0; i < length; i++) {
    left[i]! *= scale;
    right[i]! *= scale;
  }
  return [left, right];
}

/**
 * One pulse written into the loop at `at` (s; wrapping round its end): a pure tone gliding `f` to `to` under a smooth
 * envelope; a ring at `f` dying away (sharper the higher `q`: its time constant q / (π f)); or noise through a
 * resonance at `f`, `f / q` wide.
 */
function pulse(left: Float32Array, right: Float32Array, rate: number, at: number, kind: Call['pulse']['kind'], f: number, to: number, length: number, q: number, [gl, gr]: [number, number], amp: number, random: () => number): void {
  const size = left.length;
  const start = Math.round(at * rate);
  const write = (i: number, v: number) => {
    const k = (((start + i) % size) + size) % size;
    left[k]! += v * gl;
    right[k]! += v * gr;
  };
  if (kind === 'ring') {
    const tau = q / (Math.PI * f);
    const n = Math.min(Math.round(rate * 5 * tau), Math.round(rate * 0.06));
    const w = (2 * Math.PI * f) / rate;
    for (let i = 0; i < n; i++) write(i, amp * Math.exp(-i / (rate * tau)) * Math.sin(w * i));
    return;
  }
  const n = Math.max(2, Math.round(rate * length));
  if (kind === 'tone') {
    let phase = 0;
    for (let i = 0; i < n; i++) {
      const x = i / (n - 1);
      phase += (2 * Math.PI * (f * (to / f) ** x)) / rate;
      write(i, amp * (0.5 - 0.5 * Math.cos(2 * Math.PI * x)) * Math.sin(phase));
    }
    return;
  }
  // Noise in a band: a two-pole resonance, its gain brought back to about one at its peak.
  const r = Math.exp((-Math.PI * (f / Math.max(0.3, q))) / rate);
  const a1 = 2 * r * Math.cos((2 * Math.PI * f) / rate);
  const a2 = -r * r;
  let y1 = 0;
  let y2 = 0;
  for (let i = 0; i < n; i++) {
    const x = i / (n - 1);
    const y = (1 - r) * (random() * 2 - 1) + a1 * y1 + a2 * y2;
    y2 = y1;
    y1 = y;
    write(i, amp * 4 * (0.5 - 0.5 * Math.cos(2 * Math.PI * x)) * y);
  }
}

/** A stereo sound's loudness while it sounds: the 90th percentile of its RMS over tenths of a second (both sides). */
export function loudestTenths(left: Float32Array, right: Float32Array, rate: number): number {
  const size = Math.max(1, Math.round(rate / 10));
  const windows: number[] = [];
  for (let start = 0; start + size <= left.length; start += size) {
    let e = 0;
    for (let i = start; i < start + size; i++) e += left[i]! * left[i]! + right[i]! * right[i]!;
    windows.push(Math.sqrt(e / (2 * size)));
  }
  if (windows.length === 0) return 0;
  windows.sort((a, b) => a - b);
  return windows[Math.min(windows.length - 1, Math.floor(0.9 * windows.length))]!;
}
