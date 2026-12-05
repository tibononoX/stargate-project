// The soundscape's raw material, made by code (never recorded): noise of three colours, textures of many small
// sounds (raindrops on leaves and stone, drops on water, hailstones, falling ash) and the echo of a place (a reverb's
// impulse). Pure: each returns samples from a seeded random, the voices (voices.ts) put them in buffers once.

/** White, pink (equal energy per octave: wind, rain's hiss) or brown (deeper still: rumble, air handling) noise, peak 0.9. */
export function noise(kind: 'white' | 'pink' | 'brown', length: number, random: () => number): Float32Array {
  const out = new Float32Array(length);
  let b0 = 0, b1 = 0, b2 = 0, b3 = 0, b4 = 0, b5 = 0, b6 = 0;
  let brown = 0;
  for (let i = 0; i < length; i++) {
    const w = random() * 2 - 1;
    if (kind === 'white') out[i] = w;
    else if (kind === 'brown') {
      // Integrated white noise, leaking back to the middle so it never wanders off.
      brown = (brown + 0.02 * w) / 1.02;
      out[i] = brown;
    } else {
      // Paul Kellet's filter: white to pink within about half a dB over the audible range.
      b0 = 0.99886 * b0 + w * 0.0555179;
      b1 = 0.99332 * b1 + w * 0.0750759;
      b2 = 0.969 * b2 + w * 0.153852;
      b3 = 0.8665 * b3 + w * 0.3104856;
      b4 = 0.55 * b4 + w * 0.5329522;
      b5 = -0.7616 * b5 - w * 0.016898;
      out[i] = b0 + b1 + b2 + b3 + b4 + b5 + b6 + w * 0.5362;
      b6 = w * 0.115926;
    }
  }
  return normalize(removeDc(out), 0.9);
}

/**
 * A texture of many small sounds, `seconds` long, about `perSecond` of them, looped without a seam (each one that runs
 * past the end goes on at the start):
 * - `patter`: a drop's tick on a leaf or stone, a short burst of noise;
 * - `plink`: a drop on water, the ring of the bubble it traps (a rising whistle, 1 to 5 kHz, gone in tens of ms);
 * - `hail`: a stone's hard click and knock, and its bounces;
 * - `ash`: the faintest ticks.
 * Most are small, a few loud (their loudness cubed), as in the real thing. Peak 0.9.
 */
export function drops(kind: 'patter' | 'plink' | 'hail' | 'ash', sampleRate: number, seconds: number, perSecond: number, random: () => number): Float32Array {
  const length = Math.round(sampleRate * seconds);
  const out = new Float32Array(length);
  const add = (start: number, sample: (t: number) => number, samples: number) => {
    for (let i = 0; i < samples; i++) out[(start + i) % length]! += sample(i / sampleRate);
  };
  const count = Math.round(perSecond * seconds);
  for (let n = 0; n < count; n++) {
    const start = Math.floor(random() * length);
    const amp = 0.12 + 0.88 * random() ** 3;
    if (kind === 'patter' || kind === 'ash') {
      const tau = kind === 'ash' ? 0.0002 + 0.0003 * random() : 0.0005 + 0.0016 * random();
      const a = kind === 'ash' ? amp * 0.4 : amp;
      add(start, (t) => a * (random() * 2 - 1) * Math.exp(-t / tau), Math.ceil(tau * 6 * sampleRate));
    } else if (kind === 'plink') {
      const f = 1200 + 3800 * random();
      const tau = 0.006 + 0.014 * random();
      const life = tau * 5;
      add(start, (t) => amp * (0.25 * (t < 0.0006 ? random() * 2 - 1 : 0) + Math.sin(2 * Math.PI * f * t * (1 + (0.15 * t) / life)) * Math.exp(-t / tau)), Math.ceil(life * sampleRate));
    } else {
      // A hailstone: its click, the knock of what it hits, one or two smaller bounces.
      const f = 900 + 1700 * random();
      const stone = (a: number) => (t: number) => a * ((t < 0.0004 ? random() * 2 - 1 : 0) + 0.7 * Math.sin(2 * Math.PI * f * t) * Math.exp(-t / 0.009));
      add(start, stone(amp), Math.ceil(0.05 * sampleRate));
      const bounces = 1 + Math.floor(random() * 2);
      let at = start;
      let a = amp;
      for (let b = 0; b < bounces; b++) {
        at += Math.floor((0.05 + 0.09 * random()) * sampleRate);
        a *= 0.3 + 0.2 * random();
        add(at, stone(a), Math.ceil(0.05 * sampleRate));
      }
    }
  }
  return normalize(out, 0.9);
}

/**
 * Big drops falling from leaves: each a plop (a drop's bubble ringing low, its pitch dropping fast, 250 to 800 Hz) on a
 * soft splat. Sparse; looped without a seam. Peak 0.9.
 */
export function leafDrops(sampleRate: number, seconds: number, perSecond: number, random: () => number): Float32Array {
  const length = Math.round(sampleRate * seconds);
  const out = new Float32Array(length);
  const count = Math.round(perSecond * seconds);
  for (let n = 0; n < count; n++) {
    const start = Math.floor(random() * length);
    const amp = 0.2 + 0.8 * random() ** 2;
    const f = 250 + 550 * random();
    const tau = 0.012 + 0.025 * random();
    const samples = Math.ceil(tau * 6 * sampleRate);
    let phase = 0;
    for (let i = 0; i < samples; i++) {
      const t = i / sampleRate;
      phase += (2 * Math.PI * f * (1 - 0.45 * Math.min(1, t / (tau * 3)))) / sampleRate;
      const splat = t < 0.003 ? 0.5 * (random() * 2 - 1) * (1 - t / 0.003) : 0;
      const j = (start + i) % length;
      out[j] = out[j]! + amp * (Math.sin(phase) * Math.exp(-t / tau) + splat);
    }
  }
  return normalize(out, 0.9);
}

/**
 * The crack of a close lightning strike: the air torn along the channel. A first snap at full strength (one shock wave,
 * an N-wave about a millisecond long: a sharp rise, a ramp down through zero, a sharp return), a burst of shock waves
 * packed tight over 40 ms, then the tearing: clusters of pulses as the channel's branches and kinks arrive one after
 * another, each a few to 25 ms, the gaps widening, dying over half a second, on a hiss. Peak 0.95.
 */
export function crack(sampleRate: number, seconds: number, random: () => number): Float32Array {
  const length = Math.round(sampleRate * seconds);
  const out = new Float32Array(length);
  const pulse = (at: number, amp: number, width: number) => {
    const start = Math.round(at * sampleRate);
    const w = Math.max(2, Math.round(width * sampleRate));
    for (let i = 0; i < w && start + i < length; i++) out[start + i] = out[start + i]! + amp * (1 - (2 * i) / w);
  };
  // The first shock is the strongest: the burst after it, its pulses overlapping, stays under it.
  pulse(0, 2.2, 0.0012);
  for (let t = 0.0015; t < 0.04; t += 0.0003 + 0.0017 * random()) pulse(t, (0.3 + 0.35 * random()) * (1 - t / 0.08), 0.0003 + 0.0008 * random());
  let t = 0.04;
  while (t < seconds * 0.8) {
    const size = Math.exp(-(t - 0.04) / 0.22) * (0.35 + 0.65 * random());
    const span = 0.004 + 0.021 * random();
    for (let u = 0; u < span; u += 0.0002 + 0.0012 * random()) pulse(t + u, size * (0.4 + 0.6 * random()) * (random() < 0.5 ? 1 : -1), 0.0002 + 0.0009 * random());
    t += span + (0.008 + 0.06 * random()) * (0.5 + 2 * t);
  }
  for (let i = 0; i < length; i++) out[i] = out[i]! + 0.3 * (random() * 2 - 1) * Math.exp(-i / sampleRate / 0.18);
  return normalize(out, 0.95);
}

/**
 * A soft clipper's curve for a WaveShaperNode (tanh, `drive` how hard): a close strike overloads the air and the ear,
 * its peaks rounded into a harsher, louder crack instead of being cut.
 */
export function softClip(drive: number, points = 1025): Float32Array {
  const curve = new Float32Array(points);
  const norm = Math.tanh(drive);
  for (let i = 0; i < points; i++) {
    const x = (i / (points - 1)) * 2 - 1;
    curve[i] = Math.tanh(drive * x) / norm;
  }
  return curve;
}

/**
 * The echo of a place: a stereo impulse response, `decay` seconds to fall 60 dB, its highs dying sooner (`brightness`
 * 0 dull to 1 bright), after a short pre-delay. For a ConvolverNode; each side its own noise, so it is wide.
 */
export function impulseResponse(sampleRate: number, decay: number, brightness: number, random: () => number): [Float32Array, Float32Array] {
  const length = Math.max(1, Math.round(sampleRate * decay));
  const predelay = Math.round(sampleRate * 0.012);
  const side = () => {
    const out = new Float32Array(length);
    let s = 0;
    for (let i = predelay; i < length; i++) {
      const t = (i - predelay) / sampleRate;
      // A one-pole lowpass closing over time: the highs fade first.
      const k = 0.04 + 0.9 * brightness * Math.exp((-3 * t) / decay);
      s += k * (random() * 2 - 1 - s);
      out[i] = s * Math.exp((-6.9 * t) / decay);
    }
    return normalize(out, 0.5);
  };
  return [side(), side()];
}

function removeDc(samples: Float32Array): Float32Array {
  let sum = 0;
  for (const v of samples) sum += v;
  const mean = sum / (samples.length || 1);
  for (let i = 0; i < samples.length; i++) samples[i]! -= mean;
  return samples;
}

function normalize(samples: Float32Array, peak: number): Float32Array {
  let max = 0;
  for (const v of samples) max = Math.max(max, Math.abs(v));
  if (max > 0) for (let i = 0; i < samples.length; i++) samples[i] = (samples[i]! / max) * peak;
  return samples;
}

/** The loudness of samples (root mean square). */
export function rms(samples: Float32Array): number {
  let sum = 0;
  for (const v of samples) sum += v * v;
  return Math.sqrt(sum / (samples.length || 1));
}
