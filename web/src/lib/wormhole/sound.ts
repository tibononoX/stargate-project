// What the wormhole sounds like from inside (the owner's request, 2026-12-13: "make the sound of the new wormhole animation during planet travel", with five clips:
// Atlantis' pilot, the 1994 film, the show's first episode, Continuum, its fourth season; docs/WORMHOLE_PLAN.md, section 11). Nothing recorded: each part is made
// by code from what was measured in the clips. Pure: the parts as samples, made in the sounds' worker (ambience/render.ts); played by tunnelSound.ts.
//
// - the tunnel's own roar, in three loops of unlike lengths so that they never come round together: its rumble, its body (a tube's few notes in it), its air;
// - its glints: thin glassy streaks, as the film, the first episode and Continuum have;
// - a whoosh for each band of light as it passes one, made for that very band (trip.ts bandsOf): in Atlantis' clip each comes 0.2 s after its light, up some 10 dB
//   in a fifth of a second and down as fast, its highs 20 dB, its pitch falling;
// - stepping in: what one saw torn into streaks, a zip, a whoom of low notes going by from left to right, the pull round into the tunnel, a deep swell;
// - half way, the stars closing in (slit.ts): into the dark as the tunnel's mouth goes by, their metallic swell, their sizzle; the bands rushing in, the swish of the last
//   star; between the bands their clouds, ringing and sweeping; the tube closing round one again (the 1994 film's, heard closely: docs/sound-plan/07);
// - all through it, voices far off but loud, as the film's: tones that waver, moans, a whistle falling, given back by a great space;
// - the end: the rush as its light comes, the thump and the crack as all turns white; thrown out through the surface, its water let go of behind one.
import { seededRandom } from '@stargate/shared/random';
import kept from '../../defaults/wormholeSound.ts';
import { fourier } from '../ambience/convolve.ts';
import { impulseResponse } from '../ambience/textures.ts';
import { Field, scaled } from '../ambience/waterDrops.ts';
import { saved } from '../saved.ts';
import { SLIT } from './slit.ts';
import { ARRIVAL, ENTRY, MOUTH, type Band } from './trip.ts';

/** The sound's numbers, as the owner has them (the tool's sliders: src/tuner/wormhole): dB over what they are as made, and how much a whoosh's pitch falls. */
export const WORMHOLE_SOUND_DEFAULTS = {
  whole: 0,
  rumble: 0,
  body: 0,
  air: 0,
  glints: 0,
  bands: 0,
  entry: 0,
  /** The stars closing in half way (into the dark, their swell and sizzle, the bands rushing in, the tube closing again); the clouds between the bands. */
  stars: 0,
  clouds: 0,
  /** The far voices. */
  voices: 0,
  arrival: 0,
  /** How much higher a band's whoosh is as it comes than as it passes, and lower as it goes, %. */
  falls: 13,
};
export type WormholeSound = typeof WORMHOLE_SOUND_DEFAULTS;
export const WORMHOLE_SOUND: WormholeSound = saved(WORMHOLE_SOUND_DEFAULTS, kept);
/** At its slider's bottom a part is off. */
export const OFF_DB = -40;
export const gainOfDb = (db: number) => (db <= OFF_DB ? 0 : 10 ** (db / 20));

/**
 * The loops: their own rates (nothing in them near half of it) and lengths (powers of two: made by one transform each): 16.4, 10.1, 5.9 and 9.7 s, so never round together;
 * the clouds between the bands, 8.7 s; the far voices, 18.7 s.
 */
export const TUNNEL_LOOPS = {
  rumble: { rate: 8000, length: 1 << 17 },
  body: { rate: 13000, length: 1 << 17 },
  air: { rate: 44100, length: 1 << 18 },
  glints: { rate: 27000, length: 1 << 18 },
  clouds: { rate: 30000, length: 1 << 18 },
  voices: { rate: 14000, length: 1 << 18 },
} as const;
export type TunnelLoop = keyof typeof TUNNEL_LOOPS;
type RoarLoop = Exclude<TunnelLoop, 'glints' | 'clouds' | 'voices'>;
export type TunnelPart =
  | { of: TunnelLoop }
  | { of: 'band'; band: Band; seed: number; falls: number }
  | { of: 'entry' }
  | { of: 'arrival' }
  | { of: 'slit'; pace: number; seed: number }
  | { of: 'close' };

type Stereo = [Float32Array, Float32Array];
type Random = () => number;
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a), 0, 1);
  return t * t * (3 - 2 * t);
};

// ------------------------------------------------------------------------------------------ the loops

/**
 * How loud the tunnel is at each pitch, dB a half octave (Atlantis' clip, its whooshes taken off what they light up; the five are within a few dB of one another): as
 * much at every octave from 30 Hz to 6 kHz, a little more at 350, then falling.
 */
const ROAR: readonly (readonly [number, number])[] = [[28, -47], [32, -39], [45, -35.5], [63, -36], [126, -37.5], [252, -38.5], [356, -34.5], [504, -36.5], [1000, -38.5], [2000, -39], [4000, -40.5], [5700, -42.5], [8000, -47.5], [11400, -54.5], [16000, -63], [20000, -80]];
const roarAt = (f: number) => {
  const i = ROAR.findIndex(([at]) => at >= f);
  if (i < 0) return -120;
  if (i === 0) return ROAR[0]![1] - 40 * Math.log2(ROAR[0]![0] / f);
  const [[a, x], [b, y]] = [ROAR[i - 1]!, ROAR[i]!];
  return x + ((y - x) * Math.log(f / a)) / Math.log(b / a);
};
/** The tube's own notes, over the roar: those that stay all through the clips' tunnels (126 Hz is in four of the five), each a narrow band of noise that beats slowly. */
const NOTES: readonly (readonly [hz: number, db: number])[] = [[60, 6], [114, 9], [126, 10], [252, 7], [416, 8], [589, 6], [1116, 6], [1186, 7], [1586, 8]];

/** The bands each loop is made of (Hz), each swelling and sinking by its own: how many times a second, how deep (a share of it). */
const LOOP_BANDS: Record<RoarLoop, readonly { from: number; to: number; swells: number; deep: number }[]> = {
  rumble: [{ from: 28, to: 70, swells: 0.9, deep: 0.6 }, { from: 70, to: 200, swells: 1.7, deep: 0.5 }],
  body: [{ from: 200, to: 560, swells: 1.3, deep: 0.35 }, { from: 560, to: 1250, swells: 2.6, deep: 0.4 }, { from: 1250, to: 2500, swells: 4.5, deep: 0.4 }],
  air: [{ from: 2500, to: 5200, swells: 7, deep: 0.35 }, { from: 5200, to: 18000, swells: 9, deep: 0.4 }],
};

/** Two sides that have so much of their sound in common (0.56: the sides' own 5 to 6 dB under what they share, as in the clips). */
const SHARED = 0.56;

/** Noise between two pitches at the tunnel's own loudness there, looping without a seam: every one of its waves goes round a whole number of times. */
function tunnelNoise(size: number, rate: number, from: number, to: number, random: Random, level: (f: number) => number): Stereo {
  const [re, im] = [new Float64Array(size), new Float64Array(size)];
  const mirror = bitsBack(size);
  const step = rate / size;
  // (A half octave holds as many waves as it is wide: each has its share of its loudness.)
  for (let k = Math.max(1, Math.ceil(from / step)); k < size / 2 && k * step < to; k++) {
    const f = k * step;
    const a = 10 ** (level(f) / 20) / Math.sqrt((0.3466 * f) / step);
    // (The left side in the transform's real half, the right in the other: two sides from one.)
    const [p, q, r] = [random() * 2 * Math.PI, random() * 2 * Math.PI, random() * 2 * Math.PI];
    const own = Math.sqrt(1 - SHARED);
    const both = Math.sqrt(SHARED);
    const [lr, li] = [a * (both * Math.cos(p) + own * Math.cos(q)), a * (both * Math.sin(p) + own * Math.sin(q))];
    const [rr, ri] = [a * (both * Math.cos(p) + own * Math.cos(r)), a * (both * Math.sin(p) + own * Math.sin(r))];
    const [i, j] = [mirror(k), mirror(size - k)];
    re[i] = (lr - ri) / 2;
    im[i] = (li + rr) / 2;
    re[j] = (lr + ri) / 2;
    im[j] = (rr - li) / 2;
  }
  fourier(size).inverse(re, im);
  return [Float32Array.from(re), Float32Array.from(im)];
}
/** Where the transform wants its k-th wave (convolve.ts: in bit-reversed order). */
function bitsBack(size: number): (k: number) => number {
  const bits = Math.log2(size);
  return (k) => {
    let out = 0;
    for (let b = 0; b < bits; b++) out = (out << 1) | ((k >> b) & 1);
    return out;
  };
}

/** Swells round 1, so many a second, never two alike, joining round the loop: what they are at a sample. */
function swellsOf(size: number, rate: number, perSecond: number, deep: number, random: Random): (i: number) => number {
  const many = Math.max(4, Math.round((perSecond * size) / rate));
  const knots = Float64Array.from({ length: many }, () => 1 + deep * (2 * random() - 1) * 1.15);
  return (i) => {
    const x = (i / size) * many;
    const k = Math.floor(x);
    const t = x - k;
    const s = t * t * (3 - 2 * t);
    return knots[k % many]! * (1 - s) + knots[(k + 1) % many]! * s;
  };
}

function roarLoop(name: RoarLoop): Stereo {
  const { rate, length } = TUNNEL_LOOPS[name];
  const random = seededRandom(0x3a7e, { rumble: 1, body: 2, air: 3 }[name]);
  const out: Stereo = [new Float32Array(length), new Float32Array(length)];
  const level = (f: number) => {
    let db = roarAt(f);
    for (const [at, over] of NOTES) db += over * Math.exp(-(((f - at) / (0.6 + 0.004 * at)) ** 2));
    return db;
  };
  for (const { from, to, swells, deep } of LOOP_BANDS[name]) {
    const made = tunnelNoise(length, rate, from, to, random, level);
    // (Each side swells partly by itself: the tunnel moves round one.)
    const both = swellsOf(length, rate, swells, deep, random);
    made.forEach((side, c) => {
      const own = swellsOf(length, rate, 0.7 * swells, 0.5 * deep, random);
      for (let i = 0; i < length; i++) out[c]![i]! += side[i]! * both(i) * own(i);
    });
  }
  // The body's swoops, about one a second (the film's tunnel: its middle climbing from 1.4 to 2.3 kHz in 0.4 s and back in half a second, 6 to 10 dB up and down).
  if (name === 'body') {
    for (let at = 0.5 * random(); at < length / rate - 0.4; at += 0.8 + 0.45 * random()) {
      const [own, pan] = [0.9 + 0.2 * random(), 0.6 * (random() - 0.5)];
      wrapped(out, rate, at, 1, SWOOP_LOUD * (0.6 + 0.4 * random()), (s) => {
        const hz = (t: number) => own * (t < 0.42 ? 1400 * (2300 / 1400) ** smooth(0, 0.42, t) : 2300 * (1400 / 2300) ** smooth(0.42, 0.95, t));
        layer(s, rate, random, { takes: 'band', q: 1.6, hz, gain: (t) => smooth(0, 0.3, t) * smooth(0.98, 0.55, t), pan: () => pan, shared: 0.5 });
      });
    }
  }
  // The air's jet: given again a tenth to half a millisecond later, that delay sliding slowly down and back, each side its own way (the film's comb, its teeth 0.1 to 0.6 ms apart).
  if (name === 'air') jet(out, rate, (u, side) => 0.00008 * 7 ** (1 - Math.abs(2 * ((u + 0.31 * side) % 1) - 1)), 0.45);
  return out;
}

/** A swoop at its loudest. */
const SWOOP_LOUD = 0.022;

/** A jet's sweep through a loop: each side given again so late (s) at each moment of it (`u`, 0 to 1), round its end; as loud after as before. */
function jet(out: Stereo, rate: number, late: (u: number, side: number) => number, much: number) {
  const n = out[0].length;
  out.forEach((side, c) => {
    const was = Float32Array.from(side);
    let [before, after] = [0, 0];
    for (let i = 0; i < n; i++) {
      const x = i - late(i / n, c) * rate;
      const k = Math.floor(x);
      const a = was[((k % n) + n) % n]!;
      const b = was[(((k + 1) % n) + n) % n]!;
      side[i] = was[i]! + much * (a + (b - a) * (x - k));
      before += was[i]! ** 2;
      after += side[i]! ** 2;
    }
    const g = Math.sqrt(before / (after || 1));
    for (let i = 0; i < n; i++) side[i]! *= g;
  });
}

/** The glints: each a thin streak of two or three close high notes, sliding down a little, or a quick one down and up again, from anywhere round one. */
function glintLoop(): Stereo {
  const { rate, length } = TUNNEL_LOOPS.glints;
  const random = seededRandom(0x3a7e, 4);
  const out: Stereo = [new Float32Array(length), new Float32Array(length)];
  const seconds = length / rate;
  const streak = (at: number, lasts: number, f0: number, course: (u: number) => number, gain: number, pan: number, wide: number) => {
    const n = Math.round(lasts * rate);
    const [left, right] = [Math.cos(((pan + 1) * Math.PI) / 4), Math.sin(((pan + 1) * Math.PI) / 4)];
    let phase = random() * 6.28;
    let wander = 0;
    for (let i = 0; i < n; i++) {
      const u = i / n;
      wander += 0.002 * (random() * 2 - 1 - wander);
      phase += (2 * Math.PI * f0 * course(u) * (1 + wide * wander)) / rate;
      const v = gain * Math.sin(Math.PI * u ** 0.6) ** 2 * Math.sin(phase);
      const at_ = (Math.round(at * rate) + i) % length;
      out[0][at_]! += v * left;
      out[1][at_]! += v * right;
    }
  };
  // Long ones, two or three close notes each, hissing.
  for (let k = 0; k < 9; k++) {
    const [at, f, lasts, pan] = [random() * seconds, 5200 * 1.8 ** random(), 0.9 + 1.6 * random(), 1.8 * random() - 0.9];
    const slides = 0.02 + 0.06 * random();
    for (let j = 0; j < 3; j++) streak(at + 0.08 * random(), lasts * (0.7 + 0.3 * random()), f * (1 + 0.035 * j + 0.01 * random()), (u) => 1 - slides * u, 0.0085, clamp(pan + 0.4 * (random() - 0.5), -1, 1), 0.9);
  }
  // Quick ones: down, and steeply up again.
  for (let k = 0; k < 11; k++) {
    const [at, f, pan, deep] = [random() * seconds, 4800 * 1.45 ** random(), 2 * random() - 1, 0.08 + 0.09 * random()];
    streak(at, 0.16 + 0.1 * random(), f, (u) => (u < 0.62 ? 1 - deep * (u / 0.62) : 1 - deep + 2.2 * deep * ((u - 0.62) / 0.38)), 0.012, pan, 0.15);
  }
  return out;
}

// ------------------------------------------------------------------------------------------ what it is made of, moment by moment

/** A filter whose pitch moves: two sides at once; its band, its low and its high part (a state-variable one, steady however fast it moves). */
class Swept {
  private s1 = 0;
  private s2 = 0;
  private g = 0;
  private a = 1;
  private k = 1;
  low = 0;
  band = 0;
  high = 0;
  constructor(private readonly rate: number) {}
  tune(hz: number, q: number) {
    this.g = Math.tan(Math.PI * Math.min(0.45, Math.max(10, hz) / this.rate));
    this.k = 1 / q;
    this.a = 1 / (1 + this.g * (this.g + this.k));
  }
  run(x: number) {
    const v1 = this.a * (this.s1 + this.g * (x - this.s2));
    const v2 = this.s2 + this.g * v1;
    this.s1 = 2 * v1 - this.s1;
    this.s2 = 2 * v2 - this.s2;
    this.band = v1 * this.k;
    this.low = v2;
    this.high = x - this.k * v1 - v2;
  }
}
/** The filters' pitches are worked out so often, samples. */
const BLOCK = 32;
/** Noise made once, read from anywhere in it: a layer's costs a third of making its own. */
const NOISE = 1 << 17;
let white: Float32Array | null = null;
function whiteNoise(): Float32Array {
  if (white) return white;
  const random = seededRandom(0x3a7e, 7);
  return (white = Float32Array.from({ length: NOISE }, () => random() * 2 - 1));
}

/** A layer of noise through a filter, added to both sides: its pitch, its width, its loudness and where it comes from (-1 left, 1 right), moment by moment (s). */
type Layer = { takes: 'band' | 'low' | 'high'; q?: number; hz: (t: number) => number; gain: (t: number) => number; pan?: (t: number) => number; shared?: number; from?: number; to?: number };
function layer(out: Stereo, rate: number, random: Random, l: Layer) {
  const [first, last] = [Math.max(0, Math.floor((l.from ?? 0) * rate)), Math.min(out[0].length, Math.ceil((l.to ?? Infinity) * rate))];
  const shared = l.shared ?? SHARED;
  const [own, both] = [Math.sqrt(1 - shared) * 1.7, Math.sqrt(shared) * 1.7];
  const sides = [new Swept(rate), new Swept(rate)] as const;
  // (Two filters in a row where an edge has to be steep.)
  const again = l.takes === 'band' ? null : ([new Swept(rate), new Swept(rate)] as const);
  const noise = whiteNoise();
  const [a, b, c_] = [0, 0, 0].map(() => Math.floor(random() * NOISE)) as [number, number, number];
  let gain = l.gain(first / rate);
  // (What nobody could hear isn't worked out.)
  const NOTHING = 3e-5;
  for (let from = first; from < last; from += BLOCK) {
    const to = Math.min(last, from + BLOCK);
    const t = to / rate;
    const next = l.gain(t);
    if (gain < NOTHING && next < NOTHING) {
      gain = next;
      continue;
    }
    const hz = l.hz(t);
    for (const f of [...sides, ...(again ?? [])]) f.tune(hz, l.q ?? 0.71);
    const pan = l.pan ? clamp(l.pan(t), -1, 1) : 0;
    const way = [Math.min(1, 1 - 0.75 * pan), Math.min(1, 1 + 0.75 * pan)];
    for (let i = from; i < to; i++) {
      const g = gain + ((next - gain) * (i - from + 1)) / (to - from);
      const m = both * noise[(a + i) & (NOISE - 1)]!;
      for (let c = 0; c < 2; c++) {
        const f = sides[c]!;
        f.run(m + own * noise[((c ? b : c_) + i) & (NOISE - 1)]!);
        let v = f[l.takes];
        if (again) {
          again[c]!.run(v);
          v = again[c]![l.takes];
        }
        out[c]![i]! += g * way[c]! * v;
      }
    }
    gain = next;
  }
}
/** Its loudness at its loudest fifth of a second, set. */
function setLoud(out: Stereo, rate: number, rms: number, around?: number) {
  const span = Math.round(0.12 * rate);
  let most = 0;
  const at = around === undefined ? null : Math.round(around * rate);
  for (let from = at === null ? 0 : Math.max(0, at - span); from + span <= out[0].length && (at === null || from <= at + span); from += span >> 1) {
    let e = 0;
    for (const side of out) for (let i = from; i < from + span; i++) e += side[i]! ** 2;
    most = Math.max(most, e / (2 * span));
  }
  const g = rms / Math.sqrt(most || 1);
  for (const side of out) for (let i = 0; i < side.length; i++) side[i]! *= g;
}
/** A part made apart, at its own loudness (`rms` at its loudest), then added to the rest. */
function apart(out: Stereo, rate: number, rms: number, make: (into: Stereo) => void) {
  const own: Stereo = [new Float32Array(out[0].length), new Float32Array(out[0].length)];
  make(own);
  setLoud(own, rate, rms);
  for (let c = 0; c < 2; c++) for (let i = 0; i < own[c]!.length; i++) out[c]![i]! += own[c]![i]!;
}

/**
 * A zip: a buzz on `f0` Hz, its harmonics `lowest` to `highest`, each plunging from `from` times its pitch to it in `plunge` s, then held; the high ones first and gone
 * first, the lowest a little later and lasting `lasts` s (the film's, as one is through: on 780 Hz, 12 % in 50 ms); from `pan` (-1 left, 1 right).
 */
function zip(out: Stereo, rate: number, random: Random, at: number, z: { f0: number; lowest: number; highest: number; from: number; plunge: number; lasts: number; pan: number }) {
  const [left, right] = [Math.cos(((z.pan + 1) * Math.PI) / 4), Math.sin(((z.pan + 1) * Math.PI) / 4)];
  const start = Math.round(at * rate);
  for (let h = z.lowest; h <= z.highest; h++) {
    const f = h * z.f0 * (1 + 0.004 * (random() - 0.5));
    if (f * z.from > 0.45 * rate) break;
    const high = (h - z.lowest) / Math.max(1, z.highest - z.lowest);
    const [late, life, g] = [0.03 * (1 - high), z.lasts * (1 - 0.6 * high), (0.6 + 0.8 * random()) * (1 - 0.35 * high)];
    let phase = random() * 2 * Math.PI;
    const n = Math.min(out[0].length - start, Math.ceil((late + life) * rate));
    for (let i = Math.ceil(late * rate); i < n; i++) {
      const t = i / rate - late;
      phase += (2 * Math.PI * f * (1 + (z.from - 1) * Math.exp((-3 * t) / z.plunge))) / rate;
      const v = g * Math.sin(phase) * smooth(0, 0.004, t) * smooth(life, 0.45 * life, t);
      out[0][start + i]! += v * left;
      out[1][start + i]! += v * right;
    }
  }
}

// ------------------------------------------------------------------------------------------ a band of light passing

/** Heard from so long before its light passes one, s, to so long after it has. */
const BEFORE = 0.8;
const AFTER = 0.65;
/** When in its sound its light's rim passes one, s. */
export const BAND_LANDS = BEFORE;
/** How long a band's sound is, s. */
export const bandSeconds = (b: Band) => BEFORE + AFTER + Math.min(1.2, (1.5 * b.long) / Math.abs(b.goes));
/** A whoosh's own throat: where it sings, how loud each (measured in Atlantis': 1.5, 2 and 3.6 kHz the strongest). */
const THROAT: readonly (readonly [hz: number, db: number, q: number])[] = [[640, -7, 4], [1500, -1, 7], [2030, 0, 8], [2900, -5, 6], [3650, -1, 8], [5050, -5, 7]];
/** The loudness of one as it passes, at its brightest, RMS; the tunnel's roar is at about 0.05. */
const BAND_LOUD = 0.068;

/**
 * How a band's light is heard as it goes by: all along its length (as it is drawn: a rim, crisp, and its light dying away on the side that has the eye behind it;
 * glWormhole.ts), each part of it the fainter the farther, in the tube's own radii: how loud it is in all (1 at most), how loud its highs, which only
 * what is close has, how much of it is ahead (1) or behind (-1).
 */
export function bandHeard(b: Band): (t: number) => { loud: number; near: number; ahead: number } {
  const at = (rim: number) => {
    let [e, n, a] = [0, 0, 0];
    for (let z = -12; z <= 12; z += 0.15) {
      const x = (z - rim) / b.long;
      const light = x > 0 ? Math.exp(-16 * x * x) : Math.exp(1.45 * x);
      const far = 1 + z * z;
      e += light / far;
      n += light / far ** 2;
      a += (light / far) * (z / Math.sqrt(far));
    }
    return [e, n, a / e] as const;
  };
  // (Worked out along its way once, read between.)
  const [from, to, many] = [-14, 14, 280];
  const table = Array.from({ length: many + 1 }, (_, i) => at(from + ((to - from) * i) / many));
  const [mostE, mostN] = [0, 1].map((k) => Math.max(...table.map((v) => v[k as 0 | 1]))) as [number, number];
  return (t) => {
    const x = clamp(((b.goes * t - from) / (to - from)) * many, 0, many - 1e-6);
    const i = Math.floor(x);
    const of = (k: 0 | 1 | 2) => table[i]![k] + (table[i + 1]![k] - table[i]![k]) * (x - i);
    return { loud: Math.sqrt(of(0) / mostE), near: Math.sqrt(of(1) / mostN), ahead: of(2) };
  };
}

function bandSound(b: Band, seed: number, falls: number, rate: number): Stereo {
  const random = seededRandom(seed, 4111);
  const seconds = bandSeconds(b);
  const out: Stereo = [new Float32Array(Math.ceil(seconds * rate)), new Float32Array(Math.ceil(seconds * rate))];
  const heard = bandHeard(b);
  const own = 0.84 * 1.42 ** random();
  // (Its ends fade to nothing.)
  const ends = (t: number) => smooth(0, 0.3, t) * smooth(seconds, seconds - 0.3, t);
  // (Coming, whichever way it goes, its pitch is up; going, down.)
  const pitch = (t: number) => own * (1 - (falls / 100) * Math.sign(b.goes) * heard(t - BEFORE).ahead);
  // Torn, as the light is: some fifteen times a second, and harder slower.
  const torn = swellsOf(out[0].length, rate, 15, 0.5, random);
  const tears = swellsOf(out[0].length, rate, 5.5, 0.35, random);
  const tear = (t: number) => Math.max(0.05, torn(Math.round(t * rate) % out[0].length) * tears(Math.round(t * rate) % out[0].length));
  for (const [hz, db, q] of THROAT) {
    const g = 10 ** ((db + 5 * random() - 2.5) / 20) * Math.sqrt(q / 6);
    const off = 0.95 + 0.1 * random();
    layer(out, rate, random, { takes: 'band', q, hz: (t) => hz * off * pitch(t), gain: (t) => 2.1 * g * ends(t) * heard(t - BEFORE).loud ** 2.1 * tear(t) });
  }
  // Its breath under the throat, and its highs, only as it is close: the fewer from behind.
  layer(out, rate, random, { takes: 'band', q: 0.6, hz: (t) => 1900 * pitch(t), gain: (t) => 0.42 * ends(t) * heard(t - BEFORE).loud ** 1.8 * (0.6 + 0.4 * tear(t)) });
  layer(out, rate, random, { takes: 'high', hz: () => 6800, gain: (t) => ((h) => 0.2 * ends(t) * h.near ** 2 * (0.82 + 0.18 * h.ahead) * tear(t))(heard(t - BEFORE)), shared: 0.35 });
  // The air it pushes: low, felt more than heard.
  layer(out, rate, random, { takes: 'low', hz: (t) => 190 * pitch(t), gain: (t) => 0.95 * ends(t) * heard(t - BEFORE).loud ** 2, shared: 0.8 });
  flange(out, rate, (t) => 0.0011 + 0.0017 * (1 - heard(t - BEFORE).near), 0.38);
  setLoud(out, rate, BAND_LOUD * b.bright ** 0.7, BEFORE + (b.goes > 0 ? 0.04 : -0.04));
  return out;
}

/** The tube's other wall gives each sound again a moment later, less and less late as it nears: the sweep of something passing in a tube. */
function flange(out: Stereo, rate: number, late: (t: number) => number, much: number) {
  for (const side of out) {
    const was = Float32Array.from(side);
    for (let i = 0; i < side.length; i++) {
      const x = i - late(i / rate) * rate;
      if (x < 1) continue;
      const k = Math.floor(x);
      side[i] = (was[i]! + much * (was[k]! + (was[k + 1]! - was[k]!) * (x - k))) / (1 + 0.5 * much);
    }
  }
}

// ------------------------------------------------------------------------------------------ stepping in, coming out

/** How long stepping in is heard, s from the trip's first picture. */
export const ENTRY_SECONDS = 3.6;
/** The end: so long before all is white, s, and after. */
export const ARRIVAL_LANDS = ARRIVAL.comes;
export const ARRIVAL_SECONDS = ARRIVAL.comes + 3.8;
/** Its parts, each at its loudest: the rush into the light, the thump and the crack as all is white, out through the surface, its water. */
const ARRIVAL_LOUD = { rise: 0.07, thump: 0.17, crack: 0.06, out: 0.1, water: 0.07, bubbles: 0.045 };

/** What the film has as one is through, each at its loudest: stepping in's own being 0.1. */
const ENTRY_LOUD = { zip: 0.045, whoom: 0.08, deep: 0.09, blow: 0.13, rush: 0.06 };

/**
 * Stepping in, in step with its picture (trip.ts ENTRY): a deep blow at once and the rush that pulls one in; what one saw bursts into streaks under the white, dashes
 * rushing past, thinning out as they go, the film's zip and its whoom of low notes going by from left to right; then the pull into the tunnel as the eye turns to it, from the
 * side it is on; a swell under it all, deepest as the tunnel opens (the film's comes 1.6 s in).
 */
function entrySound(rate: number): Stereo {
  const random = seededRandom(0x3a7e, 5);
  const n = Math.ceil(ENTRY_SECONDS * rate);
  const out: Stereo = [new Float32Array(n), new Float32Array(n)];
  const { back, drawn, gone, turnsFrom, turnsTo } = ENTRY;
  const torn = swellsOf(n, rate, 24, 0.75, random);
  const tear = (t: number) => Math.max(0, torn(Math.min(n - 1, Math.round(t * rate))));
  // The burst: the highs first, gone first.
  layer(out, rate, random, { takes: 'high', hz: (t) => 5200 - 1400 * smooth(0, 1.2, t), gain: (t) => 0.1 * smooth(0, 0.03, t) * Math.exp(-t / 0.36), shared: 0.3, to: 2.4 });
  layer(out, rate, random, { takes: 'band', q: 0.8, hz: (t) => 3300 * Math.exp(-0.42 * t), gain: (t) => 0.16 * smooth(0, 0.02, t) * Math.exp(-t / 0.55), to: 3 });
  // The streaks, torn finely.
  layer(out, rate, random, { takes: 'band', q: 2.2, hz: (t) => 4600 - 2100 * smooth(0, gone, t), gain: (t) => 0.12 * smooth(0.05, back, t) * (1 - smooth(drawn, gone + 0.3, t)) * tear(t), shared: 0.2, to: 2.4 });
  // The pull, from the tunnel's side (the eye looks off it, at its wall, then turns).
  const side = (t: number) => 0.9 * (1 - smooth(turnsFrom, turnsTo, t));
  const pull = (t: number) => Math.exp(-(((t - 1.32) / (t < 1.32 ? 0.5 : 0.62)) ** 2));
  layer(out, rate, random, { takes: 'band', q: 1.5, hz: (t) => 320 + 1500 * smooth(0.3, 1.4, t) - 900 * smooth(1.5, 3, t), gain: (t) => 0.3 * pull(t), pan: side });
  layer(out, rate, random, { takes: 'band', q: 5, hz: (t) => 700 + 1500 * smooth(0.4, 1.5, t) - 700 * smooth(1.5, 2.8, t), gain: (t) => 0.16 * pull(t), pan: side });
  // The swell.
  const swell = (t: number) => smooth(0.1, 1.55, t) ** 1.4 * Math.exp(-Math.max(0, t - 1.65) / 0.55) * smooth(ENTRY_SECONDS, ENTRY_SECONDS - 0.5, t);
  layer(out, rate, random, { takes: 'low', hz: () => 95, gain: (t) => 1.5 * swell(t), shared: 0.9 });
  layer(out, rate, random, { takes: 'band', q: 1.1, hz: (t) => 230 + 90 * swell(t), gain: (t) => 0.22 * swell(t), shared: 0.7 });
  setLoud(out, rate, 0.1);
  // What the film has as one is through (docs/sound-plan/07), each at its own loudness. The zip.
  apart(out, rate, ENTRY_LOUD.zip, (s) => zip(s, rate, random, 0.01, { f0: 780, lowest: 3, highest: 13, from: 1.12, plunge: 0.055, lasts: 0.22, pan: -0.1 }));
  // The whoom: low notes wavering, two drawing together, going by from left to right, highest 0.85 s in.
  apart(out, rate, ENTRY_LOUD.whoom, (s) => {
    const whoom = (t: number) => smooth(0.15, 0.75, t) ** 1.2 * smooth(1.42, 1.12, t);
    const across = (t: number) => -0.9 + 1.65 * smooth(0.3, 1.15, t);
    const waver = (t: number, k: number) => 1 + 0.012 * Math.sin(2 * Math.PI * (4.2 + 1.3 * k) * t + k);
    const notes: readonly (readonly [from: number, to: number, q: number, gain: number])[] = [[410, 305, 10, 1], [255, 288, 10, 0.9], [330, 330, 1.4, 0.8], [820, 765, 7, 0.22]];
    notes.forEach(([from, to, q, gain], k) => {
      layer(s, rate, random, { takes: 'band', q, hz: (t) => (from + (to - from) * smooth(0.25, 0.8, t)) * waver(t, k), gain: (t) => gain * Math.sqrt(q / 6) * whoom(t), pan: across, shared: 0.5, to: 2.3 });
    });
  });
  // The deep swell as the tunnel opens, under the first one (the film's: 30 to 90 Hz, 1.5 to 2.1 s in).
  apart(out, rate, ENTRY_LOUD.deep, (s) => {
    const deep = (t: number) => smooth(1.05, 1.7, t) * Math.exp(-Math.max(0, t - 1.9) / 0.45) * smooth(ENTRY_SECONDS, ENTRY_SECONDS - 0.4, t);
    layer(s, rate, random, { takes: 'low', hz: () => 62, gain: deep, shared: 0.95, from: 0.9 });
  });
  // The punch as one is through: a deep blow at once (the gate's hum stops then, and nothing low would be left), and the rush that pulls one in.
  apart(out, rate, ENTRY_LOUD.blow, (s) => {
    const blow = (t: number) => smooth(0, 0.012, t) * Math.exp(-t / 0.42);
    layer(s, rate, random, { takes: 'low', hz: (t) => 80 - 35 * smooth(0, 0.5, t), gain: blow, shared: 0.95, to: 2.4 });
    layer(s, rate, random, { takes: 'band', q: 1.2, hz: (t) => 180 - 70 * smooth(0, 0.4, t), gain: (t) => 0.45 * blow(t), shared: 0.8, to: 2.4 });
  });
  apart(out, rate, ENTRY_LOUD.rush, (s) => {
    const rush = (t: number) => smooth(0, 0.5, t) ** 1.3 * smooth(0.95, 0.6, t);
    layer(s, rate, random, { takes: 'band', q: 0.8, hz: (t) => 200 * 17 ** smooth(0, 0.7, t), gain: rush, shared: 0.5, to: 1.2 });
  });
  return out;
}

/**
 * The end: the roar drawn up and up as its light nears, a rush climbing as it floods the view, the deep swelling under it; as all is white a deep thump and a crack, then the
 * low blow spread over half a second as the clips' are; then thrown out through the surface as the world shows, the tunnel falling away behind, its water splashing and
 * bubbling.
 */
function arrivalSound(rate: number): Stereo {
  const random = seededRandom(0x3a7e, 6);
  const n = Math.ceil(ARRIVAL_SECONDS * rate);
  const out: Stereo = [new Float32Array(n), new Float32Array(n)];
  const at = ARRIVAL_LANDS;
  const ends = (t: number) => smooth(ARRIVAL_SECONDS, ARRIVAL_SECONDS - 0.6, t);
  const rise = (t: number, tau: number) => smooth(0, 0.5, t) * Math.exp(Math.min(0, t - at) / tau) * (t > at ? Math.exp(-(t - at) / 0.16) : 1);
  const climb = (t: number) => Math.min(1, t / at) ** 1.7;
  layer(out, rate, random, { takes: 'band', q: 1.4, hz: (t) => 260 * 9 ** climb(t), gain: (t) => 0.2 * rise(t, 0.75), to: at + 1 });
  layer(out, rate, random, { takes: 'band', q: 6, hz: (t) => 420 * 7 ** climb(t), gain: (t) => 0.17 * rise(t, 0.6), to: at + 1 });
  layer(out, rate, random, { takes: 'high', hz: () => 5600, gain: (t) => 0.034 * rise(t, 0.3), shared: 0.25, to: at + 1 });
  // The blow.
  const blow = (t: number, up: number, down: number) => (t < at ? 0 : smooth(0, up, t - at) * Math.exp(-Math.max(0, t - at - up) / down) * ends(t));
  layer(out, rate, random, { takes: 'low', hz: (t) => 130 - 45 * smooth(at, at + 1.2, t), gain: (t) => 3.6 * blow(t, 0.09, 0.62), shared: 0.9, from: at });
  layer(out, rate, random, { takes: 'band', q: 0.9, hz: (t) => 420 - 170 * smooth(at, at + 1, t), gain: (t) => 0.95 * blow(t, 0.03, 0.42), shared: 0.6, from: at });
  // The surface let go of: water and air, falling away.
  layer(out, rate, random, { takes: 'band', q: 0.7, hz: (t) => 2600 * Math.exp(-0.8 * (t - at)), gain: (t) => 0.23 * blow(t, 0.02, 0.36), shared: 0.35, from: at });
  layer(out, rate, random, { takes: 'high', hz: () => 5200, gain: (t) => 0.038 * blow(t, 0.02, 0.2), shared: 0.25, from: at });
  // (Some 5 dB over the tunnel: the clips' are 2 to 5.)
  setLoud(out, rate, 0.115);
  // The rush as its light floods the view, the deep swelling under it.
  apart(out, rate, ARRIVAL_LOUD.rise, (s) => {
    const up = (t: number) => (t < at ? smooth(0.4, at, t) ** 2.2 : Math.exp(-(t - at) / 0.06));
    layer(s, rate, random, { takes: 'band', q: 0.7, hz: (t) => 300 * 15 ** smooth(0.4, at, t), gain: up, shared: 0.45, to: at + 0.6 });
    layer(s, rate, random, { takes: 'low', hz: () => 70, gain: (t) => 0.8 * up(t), shared: 0.9, to: at + 0.6 });
  });
  // As all is white: a deep thump at once, a crack over it.
  apart(out, rate, ARRIVAL_LOUD.thump, (s) => {
    const thump = (t: number) => (t < at ? 0 : smooth(0, 0.015, t - at) * Math.exp(-(t - at) / 0.7));
    layer(s, rate, random, { takes: 'low', hz: (t) => 60 - 20 * smooth(at, at + 0.8, t), gain: thump, shared: 0.95, from: at - 0.05 });
  });
  apart(out, rate, ARRIVAL_LOUD.crack, (s) => {
    const crack = (t: number) => (t < at ? 0 : smooth(0, 0.004, t - at) * Math.exp(-(t - at) / 0.22));
    layer(s, rate, random, { takes: 'high', hz: () => 1800, gain: crack, shared: 0.3, from: at - 0.05 });
  });
  // Out through the surface as the world shows: thrown out with a rush, the tunnel falling away behind; its water let go of, splashing and bubbling.
  const through = at + ARRIVAL.held + 0.1;
  apart(out, rate, ARRIVAL_LOUD.out, (s) => {
    const rush = (t: number) => smooth(through - 0.25, through, t) * Math.exp(-Math.max(0, t - through) / 0.45);
    const hz = (t: number) => (t < through ? 500 * 6.4 ** smooth(through - 0.25, through, t) : 3200 * (400 / 3200) ** smooth(through, through + 1.2, t));
    layer(s, rate, random, { takes: 'band', q: 0.9, hz, gain: rush, shared: 0.45, from: through - 0.3 });
  });
  const [water, bubbles] = [new Field(rate, ARRIVAL_SECONDS, random), new Field(rate, ARRIVAL_SECONDS, random)];
  water.burst(through + 0.02, 1, 0, 0.11, 350, 7500, 0.004);
  water.burst(through + 0.12, 0.5, -0.4, 0.07, 500, 8000, 0.003);
  water.burst(through + 0.2, 0.4, 0.45, 0.06, 500, 8000, 0.003);
  for (let k = 0; k < 18; k++) bubbles.bubble(through + 0.12 + 0.8 * random() ** 1.5, 0.3 + 0.7 * random(), 1.6 * (random() - 0.5), scaled(random, 0.0012, 0.005), 0.1 * random());
  for (const [field, loud] of [[water, ARRIVAL_LOUD.water], [bubbles, ARRIVAL_LOUD.bubbles]] as const) {
    apart(out, rate, loud, (s) => {
      s[0].set(field.left.subarray(0, n));
      s[1].set(field.right.subarray(0, n));
    });
  }
  return out;
}


// ------------------------------------------------------------------------------------------ the far voices

/** Their loudness at their loudest: the tunnel's roar is at about 0.05, and they are loud, as the film's. */
const VOICES_LOUD = 0.045;
/**
 * The voices heard far off all through it (the owner, 2026-12-13: "there's like eerie voices far away but still loud etc, it gives presence and feels like you're actually
 * traveling through space"; the 1994 film's, measured: docs/sound-plan/07): single tones from 450 Hz to 1.6 kHz, a few higher, wavering six to eight times a second by 1 or 2 %
 * (some held steady), half of them with their octave, well to a side, some gliding up into their pitch, each for a second or two; twice, the moan, two tones a whole tone apart
 * warbling against each other; now and then a whistle falling, as another of the shows has. Far: given back by a great space, its echo three seconds long and louder than what
 * comes straight; round the loop's end, so that it joins.
 */
function voiceLoop(): Stereo {
  const { rate, length: n } = TUNNEL_LOOPS.voices;
  const random = seededRandom(0x3a7e, 10);
  const seconds = n / rate;
  const dry: Stereo = [new Float32Array(n), new Float32Array(n)];
  /** A voice: `glide`, how far below its pitch it begins (above it, below 0). */
  const sing = (at: number, f: number, lasts: number, v: { waver: number; deep: number; octave: number; pan: number; glide: number; gain: number }) => {
    const m = Math.round(lasts * rate);
    const start = Math.round(at * rate);
    const [left, right] = [Math.cos(((v.pan + 1) * Math.PI) / 4), Math.sin(((v.pan + 1) * Math.PI) / 4)];
    const [rise, fall] = [Math.min(0.5, 0.3 * lasts), Math.min(0.9, 0.45 * lasts)];
    let [low, high, beat, drift] = [random() * 2 * Math.PI, random() * 2 * Math.PI, random() * 2 * Math.PI, 0];
    for (let i = 0; i < m; i++) {
      const t = i / rate;
      drift += 0.0004 * (random() * 2 - 1 - drift);
      beat += (2 * Math.PI * v.waver) / rate;
      const now = f * (1 - v.glide * (1 - smooth(0, 0.6 * lasts, t))) * (1 + v.deep * Math.sin(beat) * smooth(0.05, 0.4, t) + 0.15 * drift);
      low += (2 * Math.PI * now) / rate;
      high += (4 * Math.PI * now) / rate;
      const octave = 2 * now < 0.45 * rate ? v.octave * Math.sin(high) : 0;
      const s = v.gain * smooth(0, rise, t) * smooth(lasts, lasts - fall, t) * (Math.sin(low) + octave);
      const j = (start + i) % n;
      dry[0][j]! += s * left;
      dry[1][j]! += s * right;
    }
  };
  // (To the left and to the right in turn, now and then in the middle.)
  let turn = random() < 0.5 ? -1 : 1;
  const side = () => (random() < 0.2 ? 0.3 * (random() - 0.5) : (turn = -turn) * (0.35 + 0.55 * random()));
  for (let k = 0; k < 16; k++) {
    const high = random() < 0.18;
    const f = high ? 1600 * 1.5 ** random() : 450 * 3.55 ** (random() ** 1.3);
    const steady = random() < 0.25;
    sing(seconds * random(), f, 0.8 + 1.4 * random(), {
      waver: 5.5 + 2.5 * random(),
      deep: steady ? 0.002 : 0.006 + 0.012 * random(),
      octave: random() < 0.5 ? 0.3 + 0.3 * random() : 0,
      pan: side(),
      glide: random() < 0.4 ? 0.01 + 0.02 * random() : 0,
      gain: 0.6 + 0.4 * random(),
    });
  }
  for (let k = 0; k < 2; k++) {
    const [at, f, lasts, pan] = [(k + 0.6 * random()) * (seconds / 2), 835 * (1 + 0.08 * (random() - 0.5)), 1.1 + 0.5 * random(), (k ? 1 : -1) * (0.55 + 0.35 * random())];
    for (const over of [1, 1.138]) sing(at, f * over, lasts, { waver: 7.5 + random(), deep: 0.03, octave: 0, pan, glide: 0, gain: 1.3 });
  }
  for (let k = 0; k < 3; k++) {
    const [to, from] = [1300 + 500 * random(), 2600 + 600 * random()];
    sing(seconds * random(), to, 0.6 + 0.4 * random(), { waver: 6, deep: 0.003, octave: 0, pan: side(), glide: 1 - from / to, gain: 0.35 });
  }
  const wet = roundEcho(dry, impulseResponse(rate, 3.2, 0.5, random, 0.05));
  const rms = (x: Stereo) => Math.sqrt(x.reduce((s, side) => s + side.reduce((e, v) => e + v * v, 0), 0) / (2 * n));
  const more = (1.6 * rms(dry)) / (rms(wet) || 1);
  const out: Stereo = [new Float32Array(n), new Float32Array(n)];
  for (let c = 0; c < 2; c++) for (let i = 0; i < n; i++) out[c]![i] = 0.45 * dry[c]![i]! + more * wet[c]![i]!;
  // (As much of them on either side, over the loop.)
  const [l, r] = out.map((side) => Math.sqrt(side.reduce((e, v) => e + v * v, 0))) as [number, number];
  out.forEach((side, c) => side.forEach((v, i) => (side[i] = v * Math.sqrt((l * r) / (c ? r * r : l * l)))));
  setLoud(out, rate, VOICES_LOUD);
  return out;
}

/** A loop given back by a space: each side through its own echo, round the loop's end, so that it joins (its length a power of two). */
function roundEcho(loop: Stereo, echo: [Float32Array, Float32Array]): Stereo {
  const n = loop[0].length;
  const transform = fourier(n);
  return loop.map((side, c) => {
    const [re, im, hr, hi] = [Float64Array.from(side), new Float64Array(n), new Float64Array(n), new Float64Array(n)];
    const h = echo[c]!;
    for (let i = 0; i < Math.min(n, h.length); i++) hr[i] = h[i]!;
    transform.forward(re, im);
    transform.forward(hr, hi);
    for (let k = 0; k < n; k++) [re[k], im[k]] = [re[k]! * hr[k]! - im[k]! * hi[k]!, re[k]! * hi[k]! + im[k]! * hr[k]!];
    transform.inverse(re, im);
    return Float32Array.from(re, (v) => v / n);
  }) as Stereo;
}

// ------------------------------------------------------------------------------------------ half way: the stars closing in, the bands, their clouds

/** The stars' part begins so long before the first of them, s of the trip; it lasts so long after it, s at the show's pace (slit.ts SLIT: the last is gone at 4.9). */
export const SLIT_LEAD = 0.4;
const SLIT_TAIL = 5.6;
export const slitSeconds = (pace: number) => SLIT_LEAD + SLIT_TAIL / pace;
/** Their loudness, each at its loudest: the tunnel's roar is at about 0.05 (against the film's, docs/sound-plan/07). */
const SLIT_LOUD = { dark: 0.08, swell: 0.05, sizzle: 0.024, hum: 0.018, rush: 0.055, swish: 0.03 };

/**
 * A tone of `f` Hz from `at` s, `lasts` long, swelling as a cymbal played backwards and cut short, gliding up by `glides` (a share of it), never quite steady (the film's are
 * blurred, some 50 Hz wide, and flutter); from `pan`.
 */
function tone(out: Stereo, rate: number, random: Random, at: number, lasts: number, f: number, glides: number, gain: number, pan: number) {
  const [left, right] = [Math.cos(((pan + 1) * Math.PI) / 4), Math.sin(((pan + 1) * Math.PI) / 4)];
  const start = Math.round(at * rate);
  const n = Math.min(out[0].length - start, Math.ceil(lasts * rate));
  const [flutter, deep] = [9 + 12 * random(), 0.2 + 0.25 * random()];
  let [phase, wander, beat] = [random() * 2 * Math.PI, 0, random() * 2 * Math.PI];
  for (let i = 0; i < n; i++) {
    const u = i / n;
    wander += 0.004 * (random() * 2 - 1 - wander);
    phase += (2 * Math.PI * f * (1 + glides * u + 0.05 * wander)) / rate;
    beat += (2 * Math.PI * flutter) / rate;
    const v = gain * (u < 0.72 ? (u / 0.72) ** 2.2 : smooth(1, 0.72, u)) * (1 - deep + deep * Math.sin(beat)) * Math.sin(phase);
    out[0][start + i]! += v * left;
    out[1][start + i]! += v * right;
  }
}

/**
 * The stars closing in, from just before the first of them (`SLIT_LEAD`) to the last gone, at their pace (`pace`, of the show's): into the dark as the tunnel's mouth goes by,
 * the lows up for half a second (its walls' sound goes meanwhile: `slitLevels`); their metallic swell, some twenty tones that make no chord, as a cymbal played backwards, the
 * higher the later; their sizzle, as long as there are stars, a hum under it; the bands rushing in over the last of them, the swish as the last goes. `seed`: other tones each time.
 */
function slitSound(pace: number, seed: number, rate: number): Stereo {
  const random = seededRandom(seed, 4127);
  const n = Math.ceil(slitSeconds(pace) * rate);
  const out: Stereo = [new Float32Array(n), new Float32Array(n)];
  // (Its moments, in the show's seconds from the first star.)
  const show = (t: number) => (t - SLIT_LEAD) * pace;
  const rim = SLIT_LEAD + MOUTH.goes;
  apart(out, rate, SLIT_LOUD.dark, (s) => {
    const dark = (t: number) => smooth(rim - 0.14, rim + 0.05, t) * Math.exp(-Math.max(0, t - rim - 0.1) / 0.3);
    layer(s, rate, random, { takes: 'low', hz: (t) => 150 - 70 * smooth(rim, rim + 0.6, t), gain: dark, shared: 0.85, to: rim + 2.2 });
    layer(s, rate, random, { takes: 'band', q: 1.1, hz: () => 200, gain: (t) => 0.3 * dark(t), shared: 0.7, to: rim + 2.2 });
  });
  apart(out, rate, SLIT_LOUD.swell, (s) => {
    const many = 40 + Math.floor(15 * random());
    for (let k = 0; k < many; k++) {
      // (More of them low: the film's are thickest from 3 to 5 kHz.)
      const up = random() ** 1.2;
      const f = 2450 * 4.4 ** up;
      const on = 0.1 + 0.6 * up ** 1.2 * (0.45 + 0.55 * random()) + 0.12 * random();
      const lasts = (0.2 + 0.38 * random()) * (1.15 - 0.45 * up);
      const glides = random() < 0.3 ? 0.005 + 0.015 * random() : 0;
      const pan = random() < 0.8 ? 0.7 * (random() - 0.5) : 1.4 * (random() - 0.5);
      tone(s, rate, random, SLIT_LEAD + on / pace, lasts / pace, f, glides, 0.5 + 0.5 * random(), pan);
    }
    // (A breath of hiss under them, as bright.)
    const swell = (t: number) => smooth(0.1, 0.75, show(t)) * smooth(1.05, 0.7, show(t));
    layer(s, rate, random, { takes: 'band', q: 0.9, hz: (t) => 3600 + 2400 * smooth(0.1, 1, show(t)), gain: (t) => 0.16 * swell(t), shared: 0.4 });
  });
  apart(out, rate, SLIT_LOUD.sizzle, (s) => {
    const sizzle = (t: number) => smooth(0.6, 1.4, show(t)) * (0.85 + 0.15 * smooth(1.4, SLIT.lit, show(t))) * smooth(SLIT.gone + 0.2, SLIT.gone - 0.45, show(t));
    layer(s, rate, random, { takes: 'band', q: 0.9, hz: () => 5000, gain: sizzle, shared: 0.4 });
    layer(s, rate, random, { takes: 'band', q: 1.3, hz: () => 10500, gain: (t) => 0.15 * sizzle(t) * smooth(0.7, 1.3, show(t)), shared: 0.3 });
  });
  apart(out, rate, SLIT_LOUD.hum, (s) => {
    const hum = (t: number) => smooth(0.2, 0.9, show(t)) * smooth(SLIT.gone + 0.3, SLIT.gone - 0.5, show(t));
    layer(s, rate, random, { takes: 'band', q: 2.2, hz: () => 118, gain: hum, shared: 0.85 });
    layer(s, rate, random, { takes: 'band', q: 3, hz: () => 92, gain: (t) => 0.7 * hum(t), shared: 0.85 });
  });
  apart(out, rate, SLIT_LOUD.rush, (s) => {
    const rush = (t: number) => smooth(3.7, 4.75, show(t)) ** 2 * smooth(4.98, 4.82, show(t));
    layer(s, rate, random, { takes: 'band', q: 0.9, hz: (t) => 1000 * 3.5 ** smooth(3.7, 4.85, show(t)), gain: rush, shared: 0.45 });
    layer(s, rate, random, { takes: 'band', q: 2.5, hz: (t) => 1600 * 2.6 ** smooth(3.8, 4.85, show(t)), gain: (t) => 0.5 * rush(t), shared: 0.35 });
  });
  apart(out, rate, SLIT_LOUD.swish, (s) => {
    const at = SLIT.gone - 0.02;
    const swish = (t: number) => smooth(at, at + 0.03, show(t)) * smooth(at + 0.26, at + 0.08, show(t));
    layer(s, rate, random, { takes: 'band', q: 3, hz: (t) => 9500 * (6500 / 9500) ** smooth(at, at + 0.22, show(t)), gain: swish, shared: 0.4 });
    layer(s, rate, random, { takes: 'band', q: 4, hz: () => 4100, gain: (t) => 0.5 * swish(t), shared: 0.4 });
  });
  return out;
}

/** A sound made apart, `seconds` long, at its own loudness (`rms` at its loudest), added into a loop from `at` s on, round its end. */
function wrapped(loop: Stereo, rate: number, at: number, seconds: number, rms: number, make: (into: Stereo) => void) {
  const m = Math.ceil(seconds * rate);
  const own: Stereo = [new Float32Array(m), new Float32Array(m)];
  make(own);
  setLoud(own, rate, rms);
  const n = loop[0].length;
  const from = Math.round(at * rate);
  for (let c = 0; c < 2; c++) for (let i = 0; i < m; i++) loop[c]![(from + i) % n]! += own[c]![i]!;
}
/** Where the clouds ring, Hz, and how often each (the film's, held a second at most; those from 5.9 to 8 kHz the most, and the strongest). */
const GLASS: readonly (readonly [hz: number, often: number])[] = [[5920, 3], [6470, 3], [6680, 3], [7250, 2], [7900, 2], [10200, 1], [10700, 1], [11300, 1], [13100, 0.5], [14400, 0.5]];
const OFTEN = GLASS.reduce((all, [, often]) => all + often, 0);
const glassOf = (u: number) => {
  let left = u * OFTEN;
  for (const [hz, often] of GLASS) if ((left -= often) < 0) return hz;
  return GLASS[0]![0];
};
const CLOUDS_LOUD = { bed: 0.03, whoosh: 0.06, glass: 0.018, buzz: 0.012 };

/**
 * The clouds between the bands (TUNNEL_LOOPS.clouds), each thing in it wrapped round its end: their bed, the tunnel's roar brighter (the stars still streaming past),
 * swelling and sinking two or three times slower than its own; their big whooshes, every half second to second, from about 1 kHz up to 4 to 9 kHz and back, some sharp;
 * their glassy ringing, narrow bands that slide into place and hold, two or three at a time, now and then from the right; once, a buzz like the zip as one stepped in.
 */
function cloudLoop(): Stereo {
  const { rate, length: n } = TUNNEL_LOOPS.clouds;
  const random = seededRandom(0x3a7e, 8);
  const seconds = n / rate;
  const out: Stereo = [new Float32Array(n), new Float32Array(n)];
  apart(out, rate, CLOUDS_LOUD.bed, (s) => {
    const [l, r] = tunnelNoise(n, rate, 150, 13000, random, (f) => roarAt(f) + 1.5 * smooth(3500, 7000, f));
    const both = swellsOf(n, rate, 0.75, 0.55, random);
    const [ownL, ownR] = [swellsOf(n, rate, 0.5, 0.3, random), swellsOf(n, rate, 0.5, 0.3, random)];
    for (let i = 0; i < n; i++) [s[0][i], s[1][i]] = [l[i]! * both(i) * ownL(i), r[i]! * both(i) * ownR(i)];
  });
  for (let at = 0.5 * random(); at < seconds - 0.25; at += 0.5 + 0.7 * random()) {
    const sharp = random() < 0.2;
    const [lo, hi] = [900 + 600 * random(), sharp ? 9000 + 4000 * random() : 4000 + 5000 * random()];
    const [up, down] = [0.18 + 0.15 * random(), 0.25 + 0.25 * random()];
    const [p0, p1, q] = [1.2 * (random() - 0.5), 1.2 * (random() - 0.5), 1.3 + 1.2 * random()];
    wrapped(out, rate, at, up + down + 0.1, CLOUDS_LOUD.whoosh * (0.55 + 0.45 * random()), (s) => {
      const hz = (t: number) => (t < up ? lo * (hi / lo) ** smooth(0, up, t) : hi * ((1.3 * lo) / hi) ** smooth(up, up + down, t));
      const gain = (t: number) => smooth(0, 0.8 * up, t) * smooth(up + down, up + 0.04, t);
      const pan = (t: number) => p0 + (p1 - p0) * smooth(0, up + down, t);
      layer(s, rate, random, { takes: 'band', q, hz, gain, pan, shared: 0.4 });
      if (sharp) layer(s, rate, random, { takes: 'high', hz: () => 6500, gain: (t) => 0.5 * gain(t) * smooth(0.5 * up, up, t), pan, shared: 0.3 });
    });
  }
  for (let at = 0.6 * random(); at < seconds - 0.3; at += 0.6 + 0.6 * random()) {
    const right = random() < 0.2;
    for (let k = 2 + Math.floor(3 * random()); k > 0; k--) {
      const f = glassOf(random()) * (1 + 0.012 * (random() - 0.5));
      const loud = (f < 9000 ? 1 : 0.55) * (0.5 + 0.5 * random());
      const [slide, hold, fade] = [0.2 + 0.1 * random(), 0.35 + 0.65 * random(), 0.25 + 0.15 * random()];
      const off = (random() < 0.5 ? -1 : 1) * (0.02 + 0.02 * random());
      const p = right ? 0.8 : random() - 0.5;
      wrapped(out, rate, at + 0.15 * random(), slide + hold + fade, CLOUDS_LOUD.glass * loud, (s) => {
        layer(s, rate, random, {
          takes: 'band',
          q: 12,
          hz: (t) => f * (1 + off * (1 - smooth(0, slide, t))),
          gain: (t) => smooth(0, 0.7 * slide, t) * smooth(slide + hold + fade, slide + hold, t),
          pan: (t) => (right ? p * (1 - smooth(0, slide + hold, t)) : p),
          shared: 0.5,
        });
      });
    }
  }
  wrapped(out, rate, seconds * random(), 0.4, CLOUDS_LOUD.buzz, (s) => zip(s, rate, random, 0.02, { f0: 837, lowest: 5, highest: 14, from: 1.03, plunge: 0.06, lasts: 0.27, pan: 0.15 }));
  return out;
}

/** The tube closing round one again after the bands (trip.ts MOUTH.closes): their clouds swept together, high to low; a soft blow as it is round. */
export const CLOSE_SECONDS = MOUTH.closes + 1.15;
function closeSound(rate: number): Stereo {
  const random = seededRandom(0x3a7e, 9);
  const n = Math.ceil(CLOSE_SECONDS * rate);
  const out: Stereo = [new Float32Array(n), new Float32Array(n)];
  const { closes } = MOUTH;
  apart(out, rate, 0.06, (s) => {
    const sweep = (t: number) => smooth(0, 0.85 * closes, t) ** 1.6 * Math.exp(-Math.max(0, t - 0.9 * closes) / 0.22);
    layer(s, rate, random, { takes: 'band', q: 1, hz: (t) => 5200 * (1300 / 5200) ** smooth(0, closes, t), gain: sweep, shared: 0.4 });
    layer(s, rate, random, { takes: 'band', q: 3, hz: (t) => 7000 * (2000 / 7000) ** smooth(0.1, closes, t), gain: (t) => 0.35 * sweep(t), shared: 0.3 });
  });
  apart(out, rate, 0.05, (s) => {
    const blow = (t: number) => smooth(closes - 0.12, closes + 0.02, t) * Math.exp(-Math.max(0, t - closes) / 0.3);
    layer(s, rate, random, { takes: 'low', hz: () => 120, gain: blow, shared: 0.85, from: closes - 0.2 });
  });
  return out;
}

/**
 * How loud the walls' sound (body, air, glints), the whooshes, the clouds, the rumble and the far voices are round the stars closing in: at these moments (the trip's s), and in a
 * straight line between.
 */
export type SlitLevel = readonly [at: number, walls: number, whooshes: number, clouds: number, rumble: number, voices: number];
/** The far voices in the tunnel, of what they are round the stars and between the bands (the film's are loudest there). */
export const VOICES_TUNNEL = 0.55;
/** The walls' sound where the tunnel has none, and between the bands; its rumble meanwhile (the film's lows are 5 to 10 dB under its tunnel's then). */
const WALLS = { gone: 0.4, bands: 0.8, deep: 0.55 };
/** Its levels, the first star at `first` (null: none to come), the tube closing round one again from `closes` (null: not), at their `pace`: nothing of its walls once its mouth goes by, they come back with the bands, the clouds between them. */
export function slitLevels(first: number | null, closes: number | null, pace: number): SlitLevel[] {
  const v = VOICES_TUNNEL;
  if (first === null) return [[0, 1, 1, 0, 1, v]];
  const show = (s: number) => first + s / pace;
  const { gone, bands, deep } = WALLS;
  const all: SlitLevel[] = [
    [first - 0.8, 1, 1, 0, 1, v],
    [first + MOUTH.goes - 0.3, 1, 1, 0, 1, v + (1 - v) * (0.5 / 0.9)],
    [first + MOUTH.goes + 0.1, gone, 0, 0, deep, 1],
    [show(SLIT.bands + 0.05), gone, 0, 0, deep, 1],
    [show(SLIT.bands + 0.4), 0.5, 1, 0, deep, 1],
    [show(SLIT.bands + 1.2), bands, 1, 0, deep, 1],
    [show(4.4), bands, 1, 0, deep, 1],
    [show(5), bands, 1, 1, deep, 1],
  ];
  if (closes === null) return all;
  const [walls, whooshes, clouds, rumble, voices] = levelAt(all, closes);
  const back = Math.min(1, 1.2 / MOUTH.closes);
  return [
    ...all.filter(([at]) => at < closes),
    [closes, walls, whooshes, clouds, rumble, voices],
    [closes + 1.2, walls + (1 - walls) * back, 1, 0, rumble + (1 - rumble) * back, voices + (v - voices) * back],
    [closes + MOUTH.closes, 1, 1, 0, 1, v],
  ];
}
/** What they are at the trip's moment `t`. */
export function levelAt(levels: readonly SlitLevel[], t: number): [walls: number, whooshes: number, clouds: number, rumble: number, voices: number] {
  const k = levels.findIndex(([at]) => at > t);
  const [a, b] = k < 0 ? [levels.at(-1)!, levels.at(-1)!] : k === 0 ? [levels[0]!, levels[0]!] : [levels[k - 1]!, levels[k]!];
  const u = b[0] > a[0] ? (t - a[0]) / (b[0] - a[0]) : 0;
  return [1, 2, 3, 4, 5].map((j) => a[j]! + (b[j]! - a[j]!) * u) as [number, number, number, number, number];
}
/** Whether a band of light passes the eye (at the trip's `at`) where the tunnel has no wall, round the stars closing in: not drawn, so not heard. */
export const wallless = (at: number, first: number | null, pace: number) => first !== null && at > first + MOUTH.goes - 0.3 && at < first + (SLIT.bands + 0.25) / pace;

// ------------------------------------------------------------------------------------------

/** One of the tunnel's sounds: a loop at its own rate, the others at the context's. */
export function tunnelPart(part: TunnelPart, rate: number): { channels: Stereo; rate: number } {
  switch (part.of) {
    case 'rumble':
    case 'body':
    case 'air':
      return { channels: roarLoop(part.of), rate: TUNNEL_LOOPS[part.of].rate };
    case 'glints':
      return { channels: glintLoop(), rate: TUNNEL_LOOPS.glints.rate };
    case 'clouds':
      return { channels: cloudLoop(), rate: TUNNEL_LOOPS.clouds.rate };
    case 'voices':
      return { channels: voiceLoop(), rate: TUNNEL_LOOPS.voices.rate };
    case 'slit':
      return { channels: slitSound(part.pace, part.seed, rate), rate };
    case 'close':
      return { channels: closeSound(rate), rate };
    case 'band':
      return { channels: bandSound(part.band, part.seed, part.falls, rate), rate };
    case 'entry':
      return { channels: entrySound(rate), rate };
    case 'arrival':
      return { channels: arrivalSound(rate), rate };
  }
}
