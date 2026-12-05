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
 * - `ash`: the faintest ticks.
 * (Hail has its own: hailstones.)
 * Most are small, a few loud (their loudness cubed), as in the real thing. Peak 0.9.
 */
export function drops(kind: 'patter' | 'plink' | 'ash', sampleRate: number, seconds: number, perSecond: number, random: () => number): Float32Array {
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
    } else {
      const f = 1200 + 3800 * random();
      const tau = 0.006 + 0.014 * random();
      const life = tau * 5;
      add(start, (t) => amp * (0.25 * (t < 0.0006 ? random() * 2 - 1 : 0) + Math.sin(2 * Math.PI * f * t * (1 + (0.15 * t) / life)) * Math.exp(-t / tau)), Math.ceil(life * sampleRate));
    }
  }
  return normalize(out, 0.9);
}

/** What a hailstone lands on. */
export type HailSurface = 'hard' | 'soft' | 'leaves' | 'water';

/**
 * Hailstones landing on `surface`: stereo, `seconds` long, about `perSecond` of them, looped without a seam. Heard as
 * rain is, a dense patter, but harder and fuller (the owner: "hail basically sounds like rain but a bit more solid"):
 * a raindrop's tap is a burst of noise; a stone's is the click of its contact and a short, heavily damped knock of
 * what it hits (a stone of ice itself rings far above hearing). Each 5 to 25 mm, most of them small, its loudness by
 * its energy (eased: the small ones are its texture); each its own place left to right, the nearer brighter.
 * - `hard` (rock): a click, a bright tick (2.5 to 7 kHz) and under it a stone's "tock" (600 Hz to 2 kHz), a few cycles
 *   each, and the grit it throws (a few ms); now and then a small rebound tens of ms later;
 * - `soft` (soil, grass): a click with a thud under it (150 to 400 Hz), the soil it sprays, the grass's tick;
 * - `leaves`: a slap (a struck leaf, 1.5 to 5 kHz) over a low knock, often a second tap as it falls through;
 * - `water`: a splash (a bright hiss of a few ms, a droplet or two falling back), now and then the plunk of the
 *   bubble it traps (Minnaert: 3.26 over its radius, 2 to 6 mm, so 550 to 1600 Hz).
 * Its loudness set by its RMS (0.08), so the four sit alike in a mix, its rarest peaks rounded off.
 */
export function hailstones(surface: HailSurface, sampleRate: number, seconds: number, perSecond: number, random: () => number): [Float32Array, Float32Array] {
  const length = Math.round(sampleRate * seconds);
  const left = new Float32Array(length);
  const right = new Float32Array(length);
  const n = (s: number) => Math.max(2, Math.round(s * sampleRate));
  const put = (start: number, wave: Float32Array, a: number, pan: number) => {
    const p = Math.max(-1, Math.min(1, pan));
    const gl = Math.cos(((p + 1) * Math.PI) / 4) * a;
    const gr = Math.sin(((p + 1) * Math.PI) / 4) * a;
    let j = start % length;
    for (let i = 0; i < wave.length; i++, j++) {
      if (j >= length) j -= length;
      left[j] = left[j]! + wave[i]! * gl;
      right[j] = right[j]! + wave[i]! * gr;
    }
  };
  /** A burst of noise under a smooth window. */
  const burst = (s: number) => {
    const out = new Float32Array(n(s));
    for (let i = 0; i < out.length; i++) out[i] = (random() * 2 - 1) * Math.sin((Math.PI * (i + 0.5)) / out.length) ** 2;
    return out;
  };
  /**
   * Damped modes struck at once: what a body rings with when hit (each its pitch, its decay, its share). Each a
   * damped sine from its own phase, by the recurrence of a two-pole resonator (no sine or exponential per sample).
   */
  const modes = (list: [number, number, number][]) => {
    const out = new Float32Array(n(Math.max(...list.map(([, tau]) => tau)) * 5));
    for (const [f, tau, a] of list) {
      // Under the Nyquist frequency, whatever the rate (a resonator above it would not hold).
      const w = (2 * Math.PI * Math.min(f, 0.45 * sampleRate)) / sampleRate;
      const r = Math.exp(-1 / (sampleRate * tau));
      const c = 2 * r * Math.cos(w);
      const phase = random() * Math.PI * 2;
      let y2 = a * Math.sin(phase - w) / r;
      let y1 = a * Math.sin(phase);
      for (let i = 0; i < out.length; i++) {
        out[i] = out[i]! + y1;
        const y = c * y1 - r * r * y2;
        y2 = y1;
        y1 = y;
      }
    }
    return out;
  };
  /** Noise decaying over `tau` through a resonance at `f` (a two-pole bandpass, `q`): a slap, a splash, a brush. */
  const ringing = (f: number, q: number, tau: number) => {
    const out = new Float32Array(n(tau * 4.5));
    const w = (2 * Math.PI * Math.min(f, 0.45 * sampleRate)) / sampleRate;
    const alpha = Math.sin(w) / (2 * q);
    const b0 = alpha / (1 + alpha);
    const a1 = (-2 * Math.cos(w)) / (1 + alpha);
    const a2 = (1 - alpha) / (1 + alpha);
    let x1 = 0;
    let x2 = 0;
    let y1 = 0;
    let y2 = 0;
    const fall = Math.exp(-1 / (sampleRate * tau));
    let env = 1;
    for (let i = 0; i < out.length; i++) {
      const x = (random() * 2 - 1) * env;
      env *= fall;
      const y = b0 * x - b0 * x2 - a1 * y1 - a2 * y2;
      x2 = x1;
      x1 = x;
      y2 = y1;
      y1 = y;
      out[i] = y;
    }
    return out;
  };
  /** Together, each scaled; the longest's length. */
  const mix = (...parts: [Float32Array, number, number?][]) => {
    const out = new Float32Array(Math.max(...parts.map(([w, , at]) => w.length + (at ?? 0))));
    for (const [w, a, at] of parts) for (let i = 0; i < w.length; i++) out[i + (at ?? 0)] = out[i + (at ?? 0)]! + w[i]! * a;
    return out;
  };
  /** Its highs dulled by distance: a one-pole lowpass at `f`. */
  const dull = (wave: Float32Array, f: number) => {
    const k = 1 - Math.exp((-2 * Math.PI * Math.min(f, 0.45 * sampleRate)) / sampleRate);
    let y = 0;
    for (let i = 0; i < wave.length; i++) wave[i] = y += k * (wave[i]! - y);
    return wave;
  };
  /** A mode damped `q` cycles' worth (a solid's knock, never a ping), struck with `a`. */
  const knockOf = (f: number, q: number, a: number): [number, number, number] => [f, q / (Math.PI * f), a];
  const count = Math.round(perSecond * seconds);
  for (let k = 0; k < count; k++) {
    const start = Math.floor(random() * length);
    const size = 5 + 20 * random() ** 2.5;
    const near = random();
    const amp = ((size / 25) ** 1.5 * (0.3 + 0.7 * near)) ** 0.55;
    const bright = 2500 + 14000 * near * near;
    // The bigger, the lower its knock.
    const low = 1.3 - 0.6 * ((size - 5) / 20);
    const pan = random() * 2 - 1;
    if (surface === 'hard') {
      const tap = () =>
        mix(
          [burst(0.00015 + 0.00025 * random()), 1],
          [modes([knockOf((600 + 1400 * random()) * low, 3 + 5 * random(), 0.45), knockOf(2500 + 4500 * random(), 4 + 6 * random(), 1)]), 0.7],
          // The ice's crumbs and the grit it throws: a gritty tail of a few ms, as a raindrop's tap has.
          [ringing(3500 + 3000 * random(), 0.7, 0.0008 + 0.0012 * random()), 0.6],
        );
      put(start, dull(tap(), bright), amp, pan);
      if (random() < 0.25) put(start + Math.round((0.03 + 0.09 * random()) * sampleRate), dull(tap(), bright * 0.8), amp * (0.15 + 0.15 * random()), pan);
    } else if (surface === 'soft') {
      put(start, dull(mix([modes([knockOf((150 + 250 * random()) * low, 1.5 + 2 * random(), 1)]), 0.3], [dull(burst(0.0004 + 0.0006 * random()), 5000), 1], [ringing(1500 + 1000 * random(), 0.7, 0.001 + 0.0015 * random()), 0.6]), bright), amp, pan * 0.8);
      put(start, dull(ringing(3000 + 2000 * random(), 0.8, 0.0025), bright), amp * (0.2 + 0.3 * random()), pan * 0.8);
    } else if (surface === 'leaves') {
      const tap = () => mix([ringing(1500 + 3500 * random(), 1.5, 0.0015 + 0.0025 * random()), 1], [modes([knockOf((400 + 500 * random()) * low, 2 + 2 * random(), 1)]), 0.25]);
      put(start, dull(tap(), bright), amp, pan);
      if (random() < 0.5) put(start + Math.round((0.03 + 0.06 * random()) * sampleRate), dull(tap(), bright * 0.8), amp * (0.3 + 0.2 * random()), pan + (random() - 0.5) * 0.1);
    } else {
      put(start, dull(ringing(2500 + 2500 * random(), 0.6, 0.002 + 0.005 * random()), bright), amp, pan);
      const droplets = Math.floor(random() * 3);
      for (let d = 0; d < droplets; d++) put(start + Math.round((0.02 + 0.06 * random()) * sampleRate), dull(burst(0.0003 + 0.0003 * random()), bright), amp * 0.15 * random(), pan + (random() - 0.5) * 0.1);
      if (random() < 0.3) {
        const radius = 0.002 + 0.004 * random();
        const f0 = 3.26 / radius;
        const tau = 0.006 + 0.012 * random();
        const bubble = new Float32Array(n(tau * 5));
        let phase = 0;
        for (let i = 0; i < bubble.length; i++) {
          const t = i / sampleRate;
          phase += (2 * Math.PI * f0 * (1 + (0.15 * t) / (tau * 5))) / sampleRate;
          bubble[i] = Math.sin(phase) * Math.exp(-t / tau);
        }
        put(start + Math.round((0.002 + 0.004 * random()) * sampleRate), dull(bubble, bright), amp * 0.4, pan);
      }
    }
  }
  // Its loudness by its RMS; the rarest peaks, over 18 dB above it (a few big stones' first tenth of a ms), rounded
  // off smoothly, as an ear or a microphone takes them.
  let e = 0;
  for (let i = 0; i < length; i++) e += (left[i]! ** 2 + right[i]! ** 2) / 2;
  const scale = 0.08 / (Math.sqrt(e / length) || 1);
  const ceiling = 0.08 * 10 ** (18 / 20);
  const round = (v: number) => {
    const x = Math.abs(v * scale);
    return Math.sign(v) * (x <= ceiling ? x : ceiling * (1 + Math.log(x / ceiling) / 2));
  };
  for (let i = 0; i < length; i++) {
    left[i] = round(left[i]!);
    right[i] = round(right[i]!);
  }
  return [left, right];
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
 * The echo of a place: a stereo impulse response, `decay` seconds to fall 60 dB, its highs dying sooner (`brightness`
 * 0 dull to 1 bright), after `predelay` s (a room's or a forest's 12 ms; the land's echo of a thunder later), building
 * up over `swell` s (none: at once). For a ConvolverNode; each side its own noise, so it is wide.
 */
export function impulseResponse(sampleRate: number, decay: number, brightness: number, random: () => number, predelay = 0.012, swell = 0): [Float32Array, Float32Array] {
  const start = Math.round(sampleRate * predelay);
  const length = Math.max(1, start + Math.round(sampleRate * decay));
  const side = () => {
    const out = new Float32Array(length);
    let s = 0;
    for (let i = start; i < length; i++) {
      const t = (i - start) / sampleRate;
      // A one-pole lowpass closing over time: the highs fade first.
      const k = 0.04 + 0.9 * brightness * Math.exp((-3 * t) / decay);
      s += k * (random() * 2 - 1 - s);
      // Building up over `swell` s (the land's echoes, more and more as they come from farther), then dying away.
      out[i] = s * Math.exp((-6.9 * t) / decay) * (swell > 0 ? 1 - Math.exp(-t / swell) : 1);
    }
    return normalize(out, 0.5);
  };
  return [side(), side()];
}

/** The octave bands an outdoor echo dies in, each at its own pace (Hz, their middles). */
export const ECHO_BANDS = [63, 125, 250, 500, 1000, 2000, 4000, 8000] as const;

/**
 * How long an outdoor echo takes to fall 60 dB at `f` Hz: `decay` s for the deep lows, shorter as it rises past
 * `knee` Hz, the highs dying first (the air takes them on the long way back, ISO 9613-1, and the ground and the leaves
 * they graze): with a 3.2 s decay and a 700 Hz knee, 3 s at 63 Hz, 1.9 at 500, 1.3 at 1 kHz, half a second at 4 kHz.
 */
export const echoDecayAt = (f: number, decay: number, knee: number) => decay / (1 + (f / knee) ** 1.1);

/**
 * The land's and the cloud base's echo of a thunder: a stereo impulse response whose every octave (ECHO_BANDS) dies
 * at its own pace (echoDecayAt), after `predelay` s, building up over `swell` s: a crack's highs gone at once, its
 * lows rolling on. Each side its own noise, so it is wide.
 */
export function outdoorImpulse(sampleRate: number, decay: number, knee: number, random: () => number, predelay = 0.15, swell = 0.35): [Float32Array, Float32Array] {
  const start = Math.round(sampleRate * predelay);
  const length = Math.max(1, start + Math.round(sampleRate * decay));
  const side = () => {
    const noise = new Float32Array(length - start);
    for (let i = 0; i < noise.length; i++) noise[i] = random() * 2 - 1;
    const out = new Float32Array(length);
    for (const f of ECHO_BANDS) {
      if (f > 0.45 * sampleRate) continue;
      // The octave around f: two two-pole bandpasses in a row (steep: a long-lived low band's skirt must not leak
      // into the highs after they have died), its own decay.
      const w = (2 * Math.PI * f) / sampleRate;
      const alpha = Math.sin(w) / (2 * 0.9);
      const b0 = alpha / (1 + alpha);
      const a1 = (-2 * Math.cos(w)) / (1 + alpha);
      const a2 = (1 - alpha) / (1 + alpha);
      const fall = Math.exp(-6.9 / (echoDecayAt(f, decay, knee) * sampleRate));
      const rise = swell > 0 ? Math.exp(-1 / (swell * sampleRate)) : 0;
      const s1 = [0, 0, 0, 0];
      const s2 = [0, 0, 0, 0];
      const stage = (st: number[], x: number) => {
        const y = b0 * x - b0 * st[1]! - a1 * st[2]! - a2 * st[3]!;
        st[1] = st[0]!;
        st[0] = x;
        st[3] = st[2]!;
        st[2] = y;
        return y;
      };
      let env = 1;
      let grow = 1;
      for (let i = 0; i < noise.length; i++) {
        const y = stage(s2, stage(s1, noise[i]!));
        out[start + i] = out[start + i]! + y * env * (1 - grow);
        env *= fall;
        grow *= rise;
      }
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
