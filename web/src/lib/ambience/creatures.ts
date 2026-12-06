// The planets' choruses as sound (docs/SOUND_PLAN.md, phase 2; remade 2026-12-06 with vocal.ts): a species' many
// individuals calling together (life.ts Chorus: crickets, katydids, cicadas, grasshoppers, frogs, an alien world's
// clicking, ticking or glassy chorus), rendered by code into some seconds of buffer the voice loops (lifeVoices.ts).
// Each individual has its place, near or far (fainter and duller), a shade of its own pitch, its own pace fitted so the
// loop joins; it sings in bouts, and a frog answers its neighbour. Each call is made as the animal makes it: a wing's
// file struck tooth by tooth, a tymbal buckling in and out, a vocal sac ringing. And the steady ones: bees coming and
// going over a meadow, the floaters' bladders. Pure, tested (test/ambienceLife.test.ts). Nothing recorded.
import { seededRandom } from '@stargate/shared/random';
import type { Call, Chorus, Drone } from './life.ts';

/** The choruses' rate (Hz): nothing in them above about 11 kHz (a grasshopper's scrape, a katydid's rasp). */
export const CHORUS_RATE = 24000;
/** A chorus's highest peak in its loop (its level 1): twice full scale, as the beds play at a tenth of it or less. */
export const CHORUS_PEAK = 2;

/** How long a chorus's two loops last (s): long enough for its calls (a cicada's song of seconds), apart enough never to line up. */
export function chorusSeconds(call: Call, layer: number): number {
  return Math.max(9, call.period * 1.2, callLength(call) * 1.3) * (layer === 0 ? 1 : 1.21);
}

/** A call's length (s): its pulses at their rate, the last one's own. */
export const callLength = (call: Call) => (call.pulses - 1) / call.pulseRate + call.pulse.length;

/**
 * A species' call in the warmth: at `pace` times its pace at 20 °C (life.ts chorusPace) it calls oftener and quicker, its
 * pitch hardly higher (a tree cricket's a few percent over ten degrees: its wing's own resonance).
 */
export function warmedCall(call: Call, pace: number): Call {
  const quick = pace ** 0.8;
  return { ...call, pulse: { ...call.pulse, f: call.pulse.f * pace ** 0.15, to: call.pulse.to * pace ** 0.15, length: call.pulse.length / quick }, pulseRate: call.pulseRate * quick, period: call.period / pace };
}

/**
 * One loop of a chorus (`layer` 0 or 1: each half its individuals, a loop of its own length, `seconds`), stereo, at
 * `rate`: as loud while it calls as every voice at level 1 (its loudest tenths of a second about 0.2 RMS, -14 dB),
 * its peaks at most CHORUS_PEAK.
 */
export function renderChorus(chorus: Chorus, rate: number, seconds: number, layer: number): [Float32Array, Float32Array] {
  const length = Math.max(1, Math.round(rate * seconds));
  const left = new Float32Array(length);
  const right = new Float32Array(length);
  const own = new Float32Array(length);
  const random = seededRandom(chorus.seed, 50 + layer);
  const { call, kind } = chorus;
  const span = callLength(call);
  // Those near enough to tell apart, and twice as many beyond (a cicada drowns its own).
  const near = Math.max(1, Math.round(chorus.individuals / 2));
  const beyond = kind === 'cicadas' ? 0 : 2 * near;
  let last = 0;
  for (let k = 0; k < near + beyond; k++) {
    const metres = k === 0 ? 4 + 6 * random() : k < near ? 8 + 45 * random() : 60 + 90 * random();
    const tune = 2 ** ((random() - 0.5) * 0.06);
    // Its calls a little its own pace, a whole number of them in the loop (so it joins), never overlapping.
    const paced = call.period * (0.9 + 0.2 * random());
    const count = Math.max(1, Math.round(seconds / Math.max(paced, span + 0.05)));
    const period = seconds / count;
    // A frog answers its neighbour, calling in its silences.
    const phase = kind === 'frogs' && k % 2 === 1 ? last + period * (0.42 + 0.16 * random()) : random() * period;
    last = phase;
    // In bouts: silent for a while each time round, if it calls often enough to be missed.
    const rest = count >= 5 ? Math.floor(count * (0.15 + 0.3 * random())) : 0;
    const resting = Math.floor(random() * count);
    own.fill(0);
    for (let c = 0; c < count; c++) {
      if ((c - resting + count) % count < rest) continue;
      sing(own, rate, phase + c * period, kind, call, tune, random);
    }
    mix(own, left, right, rate, metres, -0.95 + 1.9 * random());
  }
  return levelled(left, right, rate);
}

/** One individual's loop into the field: fainter, duller and later to the far ear, from `metres` off at `pan`. */
function mix(own: Float32Array, left: Float32Array, right: Float32Array, rate: number, metres: number, pan: number) {
  const size = own.length;
  const gain = (4 / Math.max(4, metres)) ** 0.75;
  const k = 1 - Math.exp((-2 * Math.PI * Math.min(0.45 * rate, 16000 / (1 + metres / 30))) / rate);
  const [gl, gr] = [gain * Math.cos(((pan + 1) * Math.PI) / 4), gain * Math.sin(((pan + 1) * Math.PI) / 4)];
  const late = Math.round(Math.abs(pan) * 0.0006 * rate);
  const [dl, dr] = pan > 0 ? [late, 0] : [0, late];
  let y = 0;
  for (let i = size - 200; i < size; i++) y += k * ((own[Math.max(0, i)] ?? 0) - y);
  for (let i = 0; i < size; i++) {
    y += k * (own[i]! - y);
    left[(i + dl) % size]! += y * gl;
    right[(i + dr) % size]! += y * gr;
  }
}

/** A loop as loud as the ear takes it while it calls, its peaks held. */
function levelled(left: Float32Array, right: Float32Array, rate: number): [Float32Array, Float32Array] {
  // Its loudest tenths of a second (the 90th percentile of their RMS; the ear sums about that long, so a click is
  // quieter than a tone as loud at its peak), not the silences between (a sparse chorus is as loud while it calls as a
  // dense one, only less often). (Its peaks may pass full scale here: a chorus plays at a tenth of it at most.)
  let peak = 0;
  for (let i = 0; i < left.length; i++) peak = Math.max(peak, Math.abs(left[i]!), Math.abs(right[i]!));
  const rms = loudestTenths(left, right, rate);
  const scale = rms > 0 ? Math.min(0.2 / rms, CHORUS_PEAK / peak) : 0;
  for (let i = 0; i < left.length; i++) {
    left[i]! *= scale;
    right[i]! *= scale;
  }
  return [left, right];
}

/** One call written into an individual's loop at `at` (s; wrapping round its end), as its kind makes it. */
function sing(out: Float32Array, rate: number, at: number, kind: Chorus['kind'], call: Call, tune: number, random: () => number) {
  const size = out.length;
  const { pulse } = call;
  /** A body struck: a ring at `f` dying over `cycles`, up in `rise` cycles (a hard thing's at once). */
  const ring = (t: number, f: number, cycles: number, a: number, rise = 0) => {
    if (f > 0.47 * rate || a < 0.002) return;
    const start = Math.round(t * rate);
    const tau = (cycles / f) * rate;
    const n = Math.ceil(5 * tau);
    const w = (2 * Math.PI * f) / rate;
    for (let i = 0; i < n; i++) {
      const k = (((start + i) % size) + size) % size;
      out[k]! += a * Math.exp(-i / tau) * Math.sin(w * i) * (rise > 0 ? Math.min(1, (w * i) / (2 * Math.PI * rise)) : 1);
    }
  };
  /** A held tone: gliding `f` to `to`, in over `rise` of it and dying to its end, with a few harmonics or partials (ratio, share). */
  const tone = (t: number, length: number, f: number, to: number, rise: number, a: number, partials: readonly (readonly [number, number])[]) => {
    const start = Math.round(t * rate);
    const n = Math.max(2, Math.round(rate * length));
    const phases = new Float64Array(partials.length + 1);
    for (let i = 0; i < n; i++) {
      const x = i / (n - 1);
      const pitch = (2 * Math.PI * f * (to / f) ** x) / rate;
      const env = x < rise ? Math.sin((Math.PI / 2) * (x / rise)) ** 2 : Math.cos((Math.PI / 2) * ((x - rise) / (1 - rise))) ** 1.5;
      let v = Math.sin((phases[0]! += pitch));
      partials.forEach(([ratio, share], p) => {
        phases[p + 1]! += pitch * ratio;
        if (ratio * f < 0.47 * rate) v += share * Math.sin(phases[p + 1]!);
      });
      const k = (((start + i) % size) + size) % size;
      out[k]! += a * env * v;
    }
  };
  const body = 1.9 + 0.7 * ((call.pulse.f * 7.31) % 1);
  for (let j = 0; j < call.pulses; j++) {
    const x = call.pulses > 1 ? j / (call.pulses - 1) : 0.5;
    const swell = call.swell > 0 ? Math.sin(Math.PI * Math.min(1, Math.max(0, x))) ** call.swell : 1;
    const a = swell * (0.85 + 0.15 * random());
    const t = at + j / call.pulseRate;
    const f = pulse.f * tune * (call.alternate !== 1 && j % 2 === 1 ? call.alternate : 1);
    switch (kind) {
      case 'crickets':
        // A wing's harp rung by its file: each pulse of a chirp louder than the last, its pitch settling a little.
        tone(t, pulse.length, f * 1.015, f * 0.985, 0.3, a * (call.pulses > 20 ? 1 : 0.55 + 0.45 * x), [[2, 0.05], [3, 0.02]]);
        break;
      case 'katydids': {
        // The file drawn once: its teeth one after the other, harder and harder, then the stop.
        const teeth = Math.max(6, Math.round(pulse.length * 1100));
        for (let i = 0; i < teeth; i++) {
          const hard = a * ((i + 1) / teeth) ** 1.3 * (0.7 + 0.3 * random());
          const when = t + ((i + 0.3 * random()) * pulse.length) / teeth;
          ring(when, f * (0.96 + 0.08 * random()), 4, hard);
          ring(when, f * 1.37, 4, 0.5 * hard);
        }
        break;
      }
      case 'grasshoppers': {
        // A hind leg rubbed down and up: many small teeth, the stroke down the louder.
        const stroke = 0.62 / call.pulseRate;
        const teeth = Math.max(5, Math.round(stroke * 1300));
        const way = j % 2 ? 0.55 : 1;
        for (let i = 0; i < teeth; i++) ring(t + random() * stroke, f * (0.8 + 0.4 * random()), 2.5, a * way * (0.3 + 0.7 * random()) * 0.6);
        break;
      }
      case 'cicadas': {
        // A tymbal's ribs buckling in, then out, a millisecond apart; its song throbbing, sagging at its end.
        const throb = 0.8 + 0.2 * Math.sin(2 * Math.PI * x * call.pulses * 0.045);
        const sag = x > 0.85 ? 1 - 0.25 * ((x - 0.85) / 0.15) : 1;
        const when = t + (0.25 * (random() - 0.5)) / call.pulseRate;
        ring(when, f * sag * (0.98 + 0.04 * random()), 5, a * throb, 0.5);
        ring(when, f * 1.29 * sag, 4, 0.5 * a * throb, 0.5);
        ring(when + 0.0013, f * 0.94 * sag, 5, 0.6 * a * throb, 0.5);
        break;
      }
      case 'frogs':
        if (pulse.kind === 'tone') tone(t, pulse.length, f, pulse.to * tune, 0.35, a, [[2, 0.1], [3, 0.03]]);
        else {
          // A vocal sac full of air rung by each beat of the throat, its pitch climbing as it fills; its body under it.
          const pitch = f * (0.95 + 0.1 * x);
          const beat = t + (0.04 * (random() - 0.5)) / call.pulseRate;
          const cycles = pulse.q / Math.PI;
          ring(beat, pitch, cycles, a, 0.35 * cycles);
          ring(beat, pitch * body, cycles, 0.35 * a * Math.min(1, 900 / f), 0.35 * cycles);
          ring(beat, pitch * body * 1.8, cycles, 0.1 * a * Math.min(1, 900 / f), 0.35 * cycles);
        }
        break;
      case 'clicks':
        // Chitin on chitin: hard plates, three of them ringing, an odd one struck harder.
        ring(t, f, 5, a * (j % 3 === 0 ? 1 : 0.6));
        ring(t, f * 1.73, 5, 0.5 * a);
        ring(t + 0.0004, f * 2.9, 4, 0.3 * a);
        break;
      case 'ticks':
        ring(t, f * (0.9 + 0.2 * random()), 1.6, a);
        ring(t, f * 2.2, 1.5, 0.35 * a);
        break;
      case 'glass':
        // A thin wet membrane: two notes a hair apart beating, a glass's overtone far above.
        tone(t, pulse.length * 1.5, f, f * 0.995, 0.18, 0.7 * a, [[1.006, 0.6], [2.76, 0.1], [5.4, 0.03]]);
        break;
    }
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

// ------------------------------------------------------------------------------------------ drones

/** The drones made as loops: their rate (Hz) and length (s). */
export const DRONE_LOOPS = { bees: { rate: 16000, seconds: 19 }, bladders: { rate: 8000, seconds: 23 } } as const;

/** A drone's loop, stereo: bees over a meadow, or a floater grove's bladders; as loud as every voice. */
export function renderDrone(drone: Extract<Drone, { kind: 'bees' | 'bladders' }>, seed = 1): [Float32Array, Float32Array] {
  const { rate, seconds } = DRONE_LOOPS[drone.kind];
  const length = rate * seconds;
  const left = new Float32Array(length);
  const right = new Float32Array(length);
  const random = seededRandom(seed, 59);
  const between = (lo: number, hi: number) => lo + (hi - lo) * random();
  if (drone.kind === 'bees') {
    // A visit: in from one side, over to a flower, hanging there, down on it (silence), off again; or straight past.
    for (let visit = 0; visit < 11; visit++) {
      const start = Math.floor(random() * length);
      const passes = random() < 0.45;
      const span = between(1.6, 4.2);
      const f0 = drone.pitch * between(0.92, 1.08) * (random() < 0.2 ? 0.62 : 1);
      const near = between(0.5, 3.5);
      const speed = passes ? between(2.5, 5) : between(1, 2);
      const way = random() < 0.5 ? -1 : 1;
      const off = between(-1.5, 1.5);
      let phase = 0;
      let wander = 0;
      for (let i = 0; i < span * rate; i++) {
        const x = i / (span * rate);
        // Along its way (m from its nearest): straight past, or slowing to a flower at two thirds.
        const along = passes ? (x - 0.5) * span * speed : -speed * span * Math.max(0, 0.6 - x) ** 1.5 * 1.5;
        const distance = Math.hypot(along, near);
        const closing = passes ? (speed * along) / distance : 0;
        wander += 0.0008 * (random() * 2 - 1 - wander);
        // Its wings' beat: steady past, bending as it passes; hovering, it hunts up and down; up again as it lands.
        const f = f0 * (1 + 6 * wander) * (1 - closing / 343) * (passes ? 1 : x > 0.55 ? 1 + 0.06 * Math.sin(60 * x) + 0.5 * Math.max(0, x - 0.9) : 1);
        phase += (2 * Math.PI * f) / rate;
        // (Two wings' air: strong low harmonics, a rasp above.)
        const v = Math.sin(phase) + 0.8 * Math.sin(2 * phase + 1) + 0.5 * Math.sin(3 * phase) + 0.32 * Math.sin(4 * phase + 2) + 0.22 * Math.sin(5 * phase) + 0.15 * Math.sin(7 * phase + 1) + 0.1 * Math.sin(9 * phase) + 0.12 * (random() * 2 - 1) * (1 + Math.sin(phase));
        const a = (0.5 / distance) * Math.min(1, x * 12, (1 - x) * (passes ? 12 : 40));
        const pan = Math.max(-1, Math.min(1, (way * along + off) / distance));
        const k = (start + i) % length;
        left[k]! += v * a * Math.cos(((pan + 1) * Math.PI) / 4);
        right[k]! += v * a * Math.sin(((pan + 1) * Math.PI) / 4);
      }
    }
  } else {
    drone.pitches.forEach((pitch, p) => {
      // Gas moving in a bladder: breath ringing it as a bottle's neck, a hum in it, filling and slackening, its valve fluttering.
      const pan = -0.75 + (1.5 * p) / Math.max(1, drone.pitches.length - 1);
      const [gl, gr] = [Math.cos(((pan + 1) * Math.PI) / 4), Math.sin(((pan + 1) * Math.PI) / 4)];
      const turns = [1 + Math.floor(3 * random()), 2 + Math.floor(5 * random())];
      const at = [6.28 * random(), 6.28 * random()];
      const flutter = Math.round(between(5, 11) * seconds);
      const r = Math.exp((-Math.PI * pitch) / 22 / rate);
      const g = Math.sqrt(1 - r);
      let [y1, y2, phase] = [0, 0, 0];
      const noise = Float32Array.from({ length }, () => random() * 2 - 1);
      // (Once round unheard, so its end joins its start.)
      for (let i = -length; i < length; i++) {
        const u = (2 * Math.PI * ((i + length) % length)) / length;
        const full = 0.5 + 0.5 * Math.sin(turns[0]! * u + at[0]!);
        const f = pitch * (0.97 + 0.05 * full + 0.01 * Math.sin(turns[1]! * u + at[1]!));
        const y = g * noise[(i + length) % length]! + 2 * r * Math.cos((2 * Math.PI * f) / rate) * y1 - r * r * y2;
        y2 = y1;
        y1 = y;
        if (i < 0) continue;
        phase += (2 * Math.PI * f) / rate;
        const hum = (Math.sin(phase) + 0.35 * Math.sin(2 * phase) + 0.18 * Math.sin(3 * phase)) * Math.min(1, i / 2000, (length - i) / 2000);
        const a = (0.25 + 0.75 * full ** 1.5) * (1 - 0.35 * full * (0.5 + 0.5 * Math.sin((flutter * u) % 6.283185307)));
        const v = a * (0.5 * y * (pitch / rate) ** -0.5 * 0.2 + 0.45 * hum);
        left[i]! += v * gl;
        right[i]! += v * gr;
      }
    });
  }
  return levelled(left, right, rate);
}
