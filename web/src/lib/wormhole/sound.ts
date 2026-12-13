// What the wormhole sounds like from inside (the owner's request, 2026-12-13: "make the sound of the new wormhole animation during planet travel", with five clips:
// Atlantis' pilot, the 1994 film, the show's first episode, Continuum, its fourth season; docs/WORMHOLE_PLAN.md, section 10). Nothing recorded: each part is made
// by code from what was measured in the clips. Pure: the parts as samples, made in the sounds' worker (ambience/render.ts); played by tunnelSound.ts.
//
// - the tunnel's own roar, in three loops of unlike lengths so that they never come round together: its rumble, its body (a tube's few notes in it), its air;
// - its glints: thin glassy streaks, as the film, the first episode and Continuum have;
// - a whoosh for each band of light as it passes one, made for that very band (trip.ts bandsOf): in Atlantis' clip each comes 0.2 s after its light, up some 10 dB
//   in a fifth of a second and down as fast, its highs 20 dB, its pitch falling;
// - stepping in: what one saw torn into streaks, the pull round into the tunnel, a low swell;
// - the end: the rise as its light comes, the blow as all turns white, its tail over the world one comes out on.
import { seededRandom } from '@stargate/shared/random';
import kept from '../../defaults/wormholeSound.ts';
import { fourier } from '../ambience/convolve.ts';
import { saved } from '../saved.ts';
import { ARRIVAL, ENTRY, type Band } from './trip.ts';

/** The sound's numbers, as the owner has them (the tool's sliders: src/tuner/wormhole): dB over what they are as made, and how much a whoosh's pitch falls. */
export const WORMHOLE_SOUND_DEFAULTS = {
  whole: 0,
  rumble: 0,
  body: 0,
  air: 0,
  glints: 0,
  bands: 0,
  entry: 0,
  arrival: 0,
  /** How much higher a band's whoosh is as it comes than as it passes, and lower as it goes, %. */
  falls: 13,
};
export type WormholeSound = typeof WORMHOLE_SOUND_DEFAULTS;
export const WORMHOLE_SOUND: WormholeSound = saved(WORMHOLE_SOUND_DEFAULTS, kept);
/** At its slider's bottom a part is off. */
export const OFF_DB = -40;
export const gainOfDb = (db: number) => (db <= OFF_DB ? 0 : 10 ** (db / 20));

/** The loops: their own rates (nothing in them near half of it) and lengths (powers of two: made by one transform each): 16.4, 10.1, 5.9 and 9.7 s, so never round together. */
export const TUNNEL_LOOPS = { rumble: { rate: 8000, length: 1 << 17 }, body: { rate: 13000, length: 1 << 17 }, air: { rate: 44100, length: 1 << 18 }, glints: { rate: 27000, length: 1 << 18 } } as const;
export type TunnelLoop = keyof typeof TUNNEL_LOOPS;
export type TunnelPart = { of: TunnelLoop } | { of: 'band'; band: Band; seed: number; falls: number } | { of: 'entry' } | { of: 'arrival' };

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
const LOOP_BANDS: Record<Exclude<TunnelLoop, 'glints'>, readonly { from: number; to: number; swells: number; deep: number }[]> = {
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

function roarLoop(name: Exclude<TunnelLoop, 'glints'>): Stereo {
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
  return out;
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
export const ARRIVAL_SECONDS = ARRIVAL.comes + 2.8;

/**
 * Stepping in, in step with its picture (trip.ts ENTRY): what one saw bursts into streaks under the white, dashes rushing past, thinning out as they go; then the pull
 * into the tunnel as the eye turns to it, from the side it is on; a swell under it all, deepest as the tunnel opens (the film's comes 1.6 s in).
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
  layer(out, rate, random, { takes: 'band', q: 2.2, hz: (t) => 4600 - 2100 * smooth(0, gone, t), gain: (t) => 0.17 * smooth(0.05, back, t) * (1 - smooth(drawn, gone + 0.3, t)) * tear(t), shared: 0.2, to: 2.4 });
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
  return out;
}

/**
 * The end: the roar drawn up and up as its light nears, high as it floods the view; the blow as all is white, a low one, spread over half a second as the clips' are; then
 * the surface let go of, its highs first, over the world there.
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
  return out;
}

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
    case 'band':
      return { channels: bandSound(part.band, part.seed, part.falls, rate), rate };
    case 'entry':
      return { channels: entrySound(rate), rate };
    case 'arrival':
      return { channels: arrivalSound(rate), rate };
  }
}
