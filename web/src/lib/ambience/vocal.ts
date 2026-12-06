// Animals' voices, made the ways animals make them (the owner, 2026-12-06: "do a pass on all animals sounds so far, and
// improve them a lot"). Nothing recorded. Pure: a phrase is rendered whole from its species' seed (render.ts, in the
// worker), then played from where the animal is (lifeVoices.ts songHit).
//
// Four ways of making a sound:
// - `tone`: a bird's syrinx, a whistle, an owl's hoot: nearly one pitch, gliding in curves, a little breath on it, a
//   little unsteady, faint harmonics; two at once for a bird's two sides;
// - `throat`: vocal folds driving a mouth: pulses (never quite even, every other one weaker when the voice breaks,
//   wild in a roar) through the throat's resonances, which move as the mouth opens;
// - `pulses`: a train of knocks ringing a body: a wing's file, a swim bladder, a shell, a taut tether;
// - `air`: breath alone, in a band.
// And what is sung is built as song is: a species has its few syllables, repeats them, strings them in its own order;
// each time a little different (its `take`).
import { seededRandom } from '@stargate/shared/random';
import type { SongKind } from './life.ts';

/** Which phrase: a species (its kind, seed and pitch), one of its songs, one of the few takes of it kept; `alarm`: its alarm call. */
export type SongSpec = { kind: SongKind; seed: number; pitch: number; version: number; take: number; alarm?: boolean };
/** How many takes of a song there are. */
export const TAKES = 3;

type Random = () => number;
/** A course over a sound's length: at each share of it (0 to 1) its value, eased between. */
type Course = readonly (readonly [number, number])[];
const between = (random: Random, lo: number, hi: number) => lo + (hi - lo) * random();
const scaled = (random: Random, lo: number, hi: number) => lo * (hi / lo) ** random();
const pick = <T>(random: Random, list: readonly T[]): T => list[Math.floor(random() * list.length)]!;

/** A course's value at `x`: eased along a cosine, by ratio for a pitch (`ratio`). */
function follow(course: Course, x: number, ratio: boolean): number {
  let k = 1;
  while (k < course.length - 1 && course[k]![0] < x) k++;
  const [x0, a] = course[k - 1]!;
  const [x1, b] = course[k] ?? course[k - 1]!;
  const u = x1 > x0 ? Math.min(1, Math.max(0, (x - x0) / (x1 - x0))) : 1;
  const s = 0.5 - 0.5 * Math.cos(Math.PI * u);
  return ratio ? a * (b / a) ** s : a + (b - a) * s;
}

/** How often a moving figure is worked out (samples). */
const STEP = 24;

/** A phrase being sung: what its parts are written into. */
export class Voice {
  constructor(readonly out: Float32Array, readonly rate: number, readonly random: Random) {}

  private noise() {
    return this.random() * 2 - 1;
  }

  /** A whistled note. `h`: its harmonics from the second; `breath`: air on it; `wobble`: how unsteady (a share of its pitch); `fm`, `am`: a warble, a throb (Hz, depth). */
  tone(at: number, length: number, pitch: Course, loud: Course, o: { h?: readonly number[]; breath?: number; wobble?: number; fm?: [number, number]; am?: [number, number] } = {}) {
    const { out, rate } = this;
    const start = Math.round(at * rate);
    const n = Math.round(length * rate);
    const { h = [], breath = 0.05, wobble = 0.004, fm, am } = o;
    let phase = this.random() * 6;
    let [f, df, a, da] = [0, 0, 0, 0];
    let drift = 0;
    let air = 0;
    const value = (i: number) => {
      const x = Math.min(1, i / n);
      const t = i / rate;
      drift += 0.12 * (this.noise() - drift);
      const pitched = follow(pitch, x, true) * (1 + 3 * wobble * drift) * (fm ? 1 + fm[1] * Math.sin(2 * Math.PI * fm[0] * t) : 1);
      return [Math.min(pitched, 0.45 * rate), follow(loud, x, false) * (am ? 1 - am[1] * (0.5 - 0.5 * Math.cos(2 * Math.PI * am[0] * t)) : 1)] as const;
    };
    [f, a] = value(0);
    for (let i = 0; i < n && start + i < out.length; i++) {
      if (i % STEP === 0) {
        const [f1, a1] = value(i + STEP);
        df = (f1 - f) / STEP;
        da = (a1 - a) / STEP;
      }
      f += df;
      a += da;
      phase += (2 * Math.PI * f) / rate;
      // The breath: noise round the note itself, as air whistled through a narrow gap.
      air += 0.08 * (this.noise() - air);
      let v = Math.sin(phase) * (1 + 0.6 * breath * air) + 4 * breath * air * Math.cos(phase);
      for (let k = 0; k < h.length; k++) if ((k + 2) * f < 0.45 * rate) v += h[k]! * Math.sin((k + 2) * phase);
      out[start + i]! += a * v;
    }
  }

  /**
   * A throat: folds beating at `pitch` through a mouth's resonances (Hz, width, share), moved by `open` as it opens.
   * `rough`: how uneven each beat is; `sub`: every other beat weaker (a voice breaking an octave down); `wild`: past all
   * rhythm (a roar); `breath`: air through it.
   */
  throat(at: number, length: number, pitch: Course, loud: Course, o: { mouth: readonly (readonly [number, number, number])[]; open?: Course; rough?: number; sub?: number; wild?: Course; breath?: number; /** A small throat's: its lows taken under this (Hz). */ thin?: number }) {
    const { out, rate } = this;
    const start = Math.round(at * rate);
    const n = Math.round(length * rate);
    const { mouth, open = [[0, 1], [1, 1]], rough = 0.02, sub = 0, wild = [[0, 0], [1, 0]], breath = 0.1 } = o;
    const bands = mouth.map(([f, width, share], k) => ({ f, width, share: k % 2 ? -share : share, y1: 0, y2: 0, a1: 0, a2: 0, g: 0 }));
    let p = 0;
    let beat = 0;
    let period = 1;
    let strength = 1;
    let gone = 1;
    let a = 0;
    const cut = o.thin ? 1 - Math.exp((-2 * Math.PI * o.thin) / rate) : 0;
    let [low1, low2] = [0, 0];
    for (let i = 0; i < n && start + i < out.length; i++) {
      if (i % 48 === 0) {
        const x = i / n;
        a = follow(loud, x, false);
        const opened = follow(open, x, true);
        for (const b of bands) {
          const f = Math.min(b.f * opened, 0.45 * rate);
          const r = Math.exp((-Math.PI * b.width) / rate);
          b.a1 = 2 * r * Math.cos((2 * Math.PI * f) / rate);
          b.a2 = -r * r;
          b.g = (1 - r) * Math.sqrt(1 - 2 * r * Math.cos((4 * Math.PI * f) / rate) + r * r);
        }
      }
      p += 1 / period;
      if (p >= 1 || i === 0) {
        p = 0;
        beat++;
        const x = i / n;
        const w = follow(wild, x, false);
        period = (rate / follow(pitch, x, true)) * (1 + (rough + 0.3 * w) * this.noise());
        strength = (1 - (2 * rough + 0.7 * w) * this.random()) * (beat % 2 ? 1 - sub : 1);
        gone = 1 + 1.5 * w;
      }
      // One beat of the folds: the flow swelling, then snapping shut (what rings the mouth), then a moment closed.
      const beatNow = p < 0.6 ? (Math.exp(3.67 * p) * Math.sin(6.71 * p)) / 7 : -0.97 * Math.exp((0.6 - p) / 0.035);
      const x = beatNow * strength + breath * gone * this.noise() * (p < 0.6 ? 1 : 0.3);
      let v = 0;
      for (const b of bands) {
        const y = b.g * x + b.a1 * b.y1 + b.a2 * b.y2;
        b.y2 = b.y1;
        b.y1 = y;
        v += b.share * y;
      }
      if (cut > 0) {
        low1 += cut * (v - low1);
        v -= low1;
        low2 += cut * (v - low2);
        v -= low2;
      }
      out[start + i]! += a * v * 3;
    }
  }

  /** A train of knocks at `pace` a second ringing a body (`modes`: Hz, how many cycles, share); `jitter`: how uneven; `slide`: each ring's pitch falling. */
  pulses(at: number, length: number, pace: Course, loud: Course, modes: readonly (readonly [number, number, number])[], o: { jitter?: number; slide?: number; click?: number } = {}) {
    const { out, rate, random } = this;
    const { jitter = 0.05, slide = 0, click = 0 } = o;
    for (let t = 0; t < length; ) {
      const x = t / length;
      const a = follow(loud, x, false) * between(random, 0.8, 1);
      const start = Math.round((at + t) * rate);
      for (const [f0, cycles, share] of modes) {
        const f = f0 * (1 + 0.03 * this.noise());
        const tau = cycles / f;
        const n = Math.ceil(6 * tau * rate);
        let phase = 0;
        for (let i = 0; i < n && start + i < out.length; i++) {
          const u = i / rate / tau;
          phase += (2 * Math.PI * f * (1 - slide * Math.min(1, u / 3))) / rate;
          out[start + i]! += a * share * Math.sin(phase) * Math.exp(-u);
        }
      }
      if (click > 0) for (let i = 0; i < 0.0012 * rate && start + i < out.length; i++) out[start + i]! += a * click * this.noise() * (1 - i / (0.0012 * rate));
      t += (1 / follow(pace, x, true)) * (1 + jitter * this.noise());
    }
  }

  /** Breath alone, in a band `q` sharp round `band`. */
  air(at: number, length: number, band: Course, q: number, loud: Course) {
    const { out, rate } = this;
    const start = Math.round(at * rate);
    const n = Math.round(length * rate);
    let [y1, y2, a1, a2, g, a, da] = [0, 0, 0, 0, 0, 0, 0];
    a = follow(loud, 0, false);
    for (let i = 0; i < n && start + i < out.length; i++) {
      if (i % STEP === 0) {
        const f = Math.min(follow(band, i / n, true), 0.45 * rate);
        const r = Math.exp((-Math.PI * f) / q / rate);
        a1 = 2 * r * Math.cos((2 * Math.PI * f) / rate);
        a2 = -r * r;
        g = Math.sqrt(1 - r) * 1.4;
        da = (follow(loud, Math.min(1, (i + STEP) / n), false) - a) / STEP;
      }
      a += da;
      const y = g * this.noise() + a1 * y1 + a2 * y2;
      y2 = y1;
      y1 = y;
      out[start + i]! += a * y * Math.sqrt(1 - Math.exp(-1 / q)) * 0.5;
    }
  }
}

/** A phrase: how long it is (s), and how it is sung. */
export type Phrase = { length: number; sing(voice: Voice): void };

/** A note's loudness: in over `rise`, out over `fall` (shares of it), swelling a little towards `peak`. */
const swelling = (rise: number, fall: number, level = 1, start = 0.8): Course => [[0, 0], [rise, start * level], [Math.max(rise + 0.01, 0.55), level], [1 - fall, 0.85 * level], [1, 0]];

/** A bird's syllable: its length, its glide (ratios of its pitch), its loudness, a second voice, a buzz. */
type Syllable = { length: number; glide: Course; level: number; second: number; buzz: [number, number] | null };

/** One of a species' syllables, its own for good. */
function syllable(r: Random, lengths: [number, number], range = 1): Syllable {
  const w = (k: number) => 2 ** (k * range);
  const shape = r();
  const glide: Course =
    shape < 0.24 ? [[0, w(between(r, 0.25, 0.7))], [1, w(-between(r, 0.2, 0.6))]] // down
    : shape < 0.4 ? [[0, w(-between(r, 0.2, 0.5))], [1, w(between(r, 0.2, 0.6))]] // up
    : shape < 0.62 ? [[0, w(-between(r, 0.2, 0.5))], [between(r, 0.3, 0.6), w(between(r, 0.2, 0.6))], [1, w(-between(r, 0.1, 0.5))]] // over
    : shape < 0.74 ? [[0, w(between(r, 0.1, 0.5))], [between(r, 0.35, 0.65), w(-between(r, 0.2, 0.5))], [1, w(between(r, 0.1, 0.5))]] // under
    : [[0, w(-0.08)], [0.15, 1], [0.8, w(between(r, -0.06, 0.06))], [1, w(-0.1)]]; // held
  return { length: between(r, ...lengths), glide, level: between(r, 0.6, 1), second: r() < 0.16 ? between(r, 1.2, 1.7) : 0, buzz: r() < 0.14 ? [between(r, 70, 170), between(r, 0.03, 0.08)] : null };
}

/** What a phrase is made of: for its species (its kind's shape, from its seed), its song and this take. */
export function phraseOf(spec: SongSpec): Phrase {
  const { kind, seed, pitch, version, take } = spec;
  // The species' own; this song's; this time's.
  const s = seededRandom(seed, 31);
  const r = seededRandom(seed, 47 + version);
  const k = seededRandom(seed ^ Math.imul(take + 1, 0x9e3779b1), 61 + version);
  const parts: ((v: Voice) => void)[] = [];
  let t = 0.02;
  let end = 0;
  const pace = between(k, 0.95, 1.06);
  const wait = (gap: number) => (t += gap * pace * between(k, 0.9, 1.1));
  const put = (length: number, part: (v: Voice, at: number, length: number) => void, after = 0) => {
    const [at, l] = [t, length * pace];
    parts.push((v) => part(v, at, l));
    end = Math.max(end, at + l);
    t += l;
    if (after) wait(after);
  };
  const done = (tail = 0.05): Phrase => ({ length: end + tail, sing: (v) => parts.forEach((part) => part(v)) });
  // A bird's timbre: its harmonics, faint (a low one's stronger), its breath.
  const low = Math.min(1, 1500 / pitch);
  const h = [between(s, 0.02, 0.07) * (1 + 2 * low), between(s, 0.01, 0.03) * (1 + 2 * low)];
  const breath = between(s, 0.03, 0.09);
  const chirp = (y: Syllable, f: number, level = 1, after = 0) =>
    put(y.length, (v, at, l) => {
      const glide = y.glide.map(([x, q]) => [x, f * q] as const);
      const fall = Math.min(0.4, 0.02 / l + 0.12);
      v.tone(at, l, glide, swelling(Math.min(0.35, 0.012 / l + 0.05), fall, y.level * level), { h, breath, wobble: 0.003, ...(y.buzz ? { fm: y.buzz } : {}) });
      if (y.second) v.tone(at, l, glide.map(([x, q]) => [x, q * y.second] as const), swelling(0.2, 0.3, 0.35 * y.level * level), { breath });
    }, after);

  if (spec.alarm) {
    // A scolding: hard dry notes, quick, all alike, or a thin high seep.
    if (s() < 0.7) {
      const note: Syllable = { length: between(s, 0.03, 0.06), glide: [[0, 1.45], [0.4, 1.1], [1, 0.7]], level: 1, second: s() < 0.5 ? 1.37 : 0, buzz: [between(s, 110, 220), 0.1] };
      for (let i = 5 + Math.floor(9 * k()); i > 0; i--) chirp(note, pitch, between(k, 0.7, 1), between(s, 0.05, 0.1) * between(k, 0.8, 1.4));
    } else for (let i = 2 + Math.floor(3 * k()); i > 0; i--) chirp({ length: 0.28, glide: [[0, 1.05], [1, 0.97]], level: 1, second: 0, buzz: [32, 0.015] }, Math.min(7800, pitch * 1.6), 1, 0.2);
    return done();
  }

  switch (kind) {
    case 'whistle': {
      const style = s();
      if (style < 0.4) {
        // Two notes, over and over: a tit's "teacher, teacher".
        const [a, b] = [syllable(s, [0.1, 0.2], 0.25), syllable(s, [0.08, 0.17], 0.25)];
        const step = 2 ** ((r() < 0.5 ? -1 : 1) * between(r, 0.2, 0.55));
        for (let i = 3 + Math.floor(4 * r()) + Math.floor(2 * k()); i > 0; i--) {
          chirp(a, pitch, 0.9, between(s, 0.02, 0.05));
          chirp(b, pitch * step, 1, between(s, 0.05, 0.11));
        }
      } else if (style < 0.75) {
        // A small tune of clear held notes, each scooped into.
        for (let i = 3 + Math.floor(3 * r()); i > 0; i--) chirp({ length: between(r, 0.14, 0.45), glide: [[0, 0.93], [0.12, 1], [0.75, 2 ** between(r, -0.05, 0.05)], [1, 0.95]], level: between(r, 0.7, 1), second: 0, buzz: null }, pitch * 2 ** (pick(r, [-5, -4, -2, 0, 0, 2, 3, 5]) / 12), 1, between(r, 0.04, 0.12));
      } else {
        // Long slurs, one or two of them, then quicker.
        const slur = syllable(s, [0.35, 0.6], 0.8);
        for (let i = 2 + Math.floor(2 * r()); i > 0; i--) chirp(slur, pitch, 1, between(s, 0.08, 0.2));
        const quick = { ...slur, length: slur.length * 0.4 };
        for (let i = Math.floor(5 * r()); i > 0; i--) chirp(quick, pitch * 1.06, 0.8, 0.04);
      }
      return done();
    }
    case 'trill': {
      // One syllable, ten to twenty times a second, swelling; a note or two before it, sometimes a flourish after.
      const beat = syllable(s, [0.03, 0.07], 0.8);
      const every = Math.max(beat.length + 0.012, 1 / between(s, 9, 20));
      for (let i = Math.floor(3 * r()); i > 0; i--) chirp(syllable(r, [0.09, 0.2], 0.4), pitch * 0.85, 0.6, 0.06);
      const n = 9 + Math.floor(15 * r()) + Math.floor(5 * k());
      const bend = between(r, 0.82, 1.1);
      for (let i = 0; i < n; i++) chirp(beat, pitch * bend ** (i / n), 0.45 + 0.55 * Math.min(1, (2.2 * i) / n), every - beat.length);
      if (r() < 0.45) for (let i = 0; i < 3; i++) chirp(syllable(r, [0.04, 0.09]), pitch * between(r, 0.8, 1.2), 0.9, 0.025);
      return done();
    }
    case 'warble': {
      // A thrush's or a warbler's: rich phrases of a few syllables, fluty and low first, then a thin hurried twitter.
      const book = Array.from({ length: 7 }, () => syllable(s, [0.06, 0.19], 0.75));
      for (let i = 3 + Math.floor(4 * r()); i > 0; i--) {
        const y = pick(r, book);
        const f = pitch * 2 ** between(r, -0.75, 0.2);
        for (let n = 1 + Math.floor(2.6 * r()); n > 0; n--) chirp(y, f, 1, between(r, 0.012, 0.04));
        wait(between(r, 0, 0.05));
      }
      const thin = Array.from({ length: 4 }, () => syllable(s, [0.025, 0.06], 1));
      for (let i = 4 + Math.floor(9 * r()); i > 0; i--) chirp(pick(r, thin), Math.min(6500, pitch * between(r, 1.2, 1.9)), between(k, 0.16, 0.36), between(r, 0.008, 0.03));
      return done();
    }
    case 'chirps': {
      // A sparrow's: short notes up and over, one or two sorts, no two gaps alike.
      const book = Array.from({ length: 2 }, () => ({ ...syllable(s, [0.06, 0.12], 0.8), second: s() < 0.5 ? between(s, 1.3, 1.6) : 0 }));
      for (let i = 2 + Math.floor(5 * r()) + Math.floor(2 * k()); i > 0; i--) chirp(pick(k, book), pitch * between(k, 0.95, 1.06), between(k, 0.7, 1), between(k, 0.1, 0.34));
      return done();
    }
    case 'coo': {
      // A dove's: a fixed lilt, one note leaned on, breathy; some purr through theirs.
      const n = 2 + Math.floor(4 * s());
      const lean = Math.floor(n * s());
      const purr = s() < 0.35 ? between(s, 18, 28) : 0;
      const beats = Array.from({ length: n }, () => between(s, 0.16, 0.34));
      for (let bar = 1 + Math.floor(2 * k()); bar > 0; bar--) {
        beats.forEach((beat, i) => {
          const strong = i === lean;
          put(strong ? beat * 1.7 : beat, (v, at, l) => v.tone(at, l, [[0, pitch * 0.94], [0.25, pitch * (strong ? 1.1 : 1)], [0.7, pitch * (strong ? 1.06 : 0.99)], [1, pitch * 0.93]], swelling(0.28, 0.35, strong ? 1 : 0.65, 0.6), { h: [0.1, 0.04], breath: 0.16, wobble: 0.006, ...(purr ? { am: [purr, 0.75] } : {}) }), between(s, 0.05, 0.16));
        });
        wait(0.35);
      }
      return done();
    }
    case 'caw': {
      // A crow's: a throat wide open, hoarse, each caw bent over, two to five alike.
      const f = pitch * 0.62;
      const mouth = [[between(s, 900, 1200), 260, 0.8], [between(s, 1500, 1900), 320, 1], [between(s, 2700, 3400), 500, 0.5]] as const;
      const length = between(s, 0.22, 0.38);
      for (let i = 1 + Math.floor(3 * r()) + Math.floor(2 * k()); i > 0; i--)
        put(length * between(k, 0.9, 1.12), (v, at, l) => v.throat(at, l, [[0, f * 0.85], [0.2, f * 1.12], [0.65, f], [1, f * 0.72]], [[0, 0], [0.08, 0.9], [0.5, 1], [0.8, 0.7], [1, 0]], { mouth, open: [[0, 0.75], [0.25, 1.05], [1, 0.8]], rough: 0.06, sub: 0.25, wild: [[0, 0.1], [0.5, 0.3], [1, 0.5]], breath: 0.3, thin: 1400 }), between(s, 0.14, 0.3));
      return done();
    }
    case 'hoot': {
      const hoot = (length: number, level: number, f: number, gap: number, quaver = 0) =>
        put(length, (v, at, l) => v.tone(at, l, [[0, f * 0.95], [0.2, f * 1.02], [0.75, f], [1, f * 0.93]], swelling(Math.min(0.35, 0.06 / l), 0.3, level, 0.75), { h: [0.06, 0.05], breath: 0.12, wobble: 0.004, ...(quaver ? { am: [quaver, 0.8], fm: [quaver, 0.012] } : {}) }), gap);
      if (s() < 0.5) {
        // A wood owl's: one long, a wait, one short, then the long quavering one.
        hoot(between(s, 0.55, 0.8), 0.9, pitch * 1.05, between(s, 0.9, 1.4));
        hoot(0.1, 0.5, pitch, 0.2);
        hoot(between(s, 1.1, 1.6), 1, pitch, 0, between(s, 11, 15));
      } else {
        // A great owl's: a deep fixed rhythm.
        for (let i = 0, n = 3 + Math.floor(3 * s()); i < n; i++) hoot(i === 1 || i === 2 ? between(s, 0.12, 0.2) : between(s, 0.32, 0.5), i === 0 ? 0.8 : 1, pitch * 0.8, i === 1 ? 0.1 : between(s, 0.22, 0.45));
      }
      return done();
    }
    case 'churr': {
      // A nightjar's: thirty-odd little knocks of sound a second, on and on, dropping to a lower gear and back.
      const f = pitch * 1.6;
      const gear = between(s, 1.15, 1.3);
      for (let i = 3 + Math.floor(2 * k()); i > 0; i--) {
        const quick = i % 2 === 1;
        const beat = between(s, 30, 38) * (quick ? 1 : 0.8);
        put(between(r, 0.6, 1.5), (v, at, l) => v.pulses(at, l, [[0, beat], [1, beat * 1.02]], [[0, 0.5], [0.15, 1], [0.9, 1], [1, 0.6]], [[quick ? f : f / gear, 11, 1], [(quick ? f : f / gear) * 2.02, 9, 0.2]], { jitter: 0.015, slide: 0.06 }));
      }
      return done();
    }
    case 'cry': {
      // A gull's long call: a yelp breaking up then down, again and again, faster and lower.
      const mouth = [[between(s, 1100, 1500), 300, 0.9], [between(s, 2300, 2900), 420, 1], [between(s, 3800, 4600), 700, 0.4]] as const;
      const n = 1 + Math.floor(6 * r());
      for (let i = 0; i < n; i++) {
        const f = pitch * 0.95 ** i;
        put(Math.max(0.14, between(s, 0.36, 0.55) * 0.9 ** i), (v, at, l) => v.throat(at, l, [[0, f * 0.75], [0.16, f * 1.45], [0.5, f * 1.3], [1, f * 0.8]], [[0, 0], [0.07, 0.8], [0.4, 1], [0.8, 0.6], [1, 0]], { mouth, open: [[0, 0.7], [0.25, 1.1], [1, 0.8]], rough: 0.025, sub: 0.08, wild: [[0, 0.15], [0.2, 0], [0.8, 0], [1, 0.2]], breath: 0.16, thin: 900 }), between(s, 0.06, 0.16) * 0.93 ** i);
      }
      return done();
    }
    case 'pipe': {
      if (s() < 0.5) {
        // A redshank's: one high, two lower, quick and clear.
        for (let set = 1 + Math.floor(3 * r()); set > 0; set--) for (let i = 0; i < 3; i++) chirp({ length: i === 0 ? 0.13 : 0.09, glide: [[0, 0.95], [0.2, 1.05], [1, 0.9]], level: 1, second: 0, buzz: null }, pitch * (i === 0 ? 1.12 : 0.95), 1, i === 2 ? between(r, 0.2, 0.4) : 0.035);
      } else {
        // A curlew's: rising whistles that run together into a bubbling.
        for (let i = 0; i < 4; i++) chirp({ length: between(s, 0.28, 0.4) * 0.85 ** i, glide: [[0, 0.62], [0.6, 0.9], [1, 1.15]], level: 0.8, second: 0, buzz: null }, pitch * 0.8, 0.7 + 0.1 * i, 0.07);
        for (let i = 8 + Math.floor(9 * k()); i > 0; i--) chirp({ length: 0.06, glide: [[0, 0.8], [0.5, 1.1], [1, 0.85]], level: 1, second: 0, buzz: null }, pitch * 0.9, 1, 0.022);
      }
      return done();
    }
    case 'howl': {
      // One begins; others join on notes of their own, never the same.
      const pack = 1 + Math.floor(3 * r());
      for (let w = 0; w < pack; w++) {
        const at = w === 0 ? 0.02 : between(k, 0.5, 1.6);
        const top = pitch * between(r, 1.15, 1.75) * (w ? between(k, 0.85, 1.25) : 1);
        const length = between(r, 2.4, 3.9);
        const broken = r() < 0.4;
        parts.push((v) => v.tone(at, length, [[0, top * 0.55], [0.1, top * 0.96], [0.3, top * 1.03], broken ? [0.55, top * 0.98] : [0.6, top], broken ? [0.58, top * 0.8] : [0.75, top * 0.95], [0.85, top * (broken ? 0.76 : 0.88)], [1, top * 0.5]], [[0, 0], [0.08, 0.7], [0.35, 1], [0.8, 0.6], [1, 0]].map(([x, a]) => [x!, a! * (w ? 0.6 : 1)] as const), { h: [0.34, 0.16, 0.07, 0.03], breath: 0.06, wobble: 0.006 }));
        end = Math.max(end, at + length);
      }
      return done();
    }
    case 'roar': {
      // Moans that open into full roars, then the grunts, shorter and shorter: a chest's.
      const f = pitch * 0.75;
      const mouth = [[between(s, 230, 300), 110, 1], [between(s, 560, 720), 180, 0.8], [between(s, 1200, 1500), 320, 0.4], [2400, 600, 0.15]] as const;
      const roar = (length: number, level: number, high: number, gap: number) =>
        put(length, (v, at, l) => v.throat(at, l, [[0, f * 0.7], [0.3, f * high], [0.6, f * high * 0.95], [1, f * 0.6]], [[0, 0], [0.2, 0.7 * level], [0.45, level], [0.75, 0.7 * level], [1, 0]], { mouth, open: [[0, 0.7], [0.4, 1.25], [1, 0.75]], rough: 0.08, sub: 0.35, wild: [[0, 0.2], [0.4, 0.75], [1, 0.35]], breath: 0.22 }), gap);
      roar(between(r, 0.8, 1.2), 0.55, 1.1, 0.25);
      roar(between(r, 1.1, 1.6), 1, 1.35, 0.3);
      for (let i = 0, n = 3 + Math.floor(3 * r()); i < n; i++) roar(0.42 * 0.94 ** i, 0.8 * 0.88 ** i, 1.1, between(r, 0.18, 0.3));
      return done();
    }
    case 'whoop': {
      // A hyena's: a low moan that swings up and breaks high, again.
      const mouth = [[between(s, 500, 650), 160, 1], [between(s, 1200, 1500), 250, 0.6], [2600, 450, 0.3]] as const;
      for (let i = 2 + Math.floor(2 * r()); i > 0; i--) {
        const top = between(r, 2.1, 3);
        put(between(r, 0.9, 1.3), (v, at, l) => v.throat(at, l, [[0, pitch * 0.95], [0.45, pitch * 1.1], [0.8, pitch * top], [1, pitch * top * 0.85]], [[0, 0], [0.12, 0.45], [0.5, 0.6], [0.82, 1], [1, 0]], { mouth, open: [[0, 0.75], [0.8, 1.3], [1, 1.1]], rough: 0.02, sub: 0.1, breath: 0.1 }), between(r, 0.3, 0.6));
      }
      return done();
    }
    case 'bugle': {
      // An elk's: a growl climbing by steps to a thin far whistle, held, let fall; then its grunts.
      const length = between(r, 2, 2.9);
      const growl = pitch * 0.16;
      put(length, (v, at, l) => {
        v.tone(at, l, [[0, pitch * 0.45], [0.1, pitch * 0.5], [0.13, pitch * 0.72], [0.22, pitch * 0.75], [0.26, pitch * 1.05], [0.5, pitch * 1.25], [0.78, pitch * 1.22], [1, pitch * 0.5]], [[0, 0], [0.08, 0.4], [0.3, 0.8], [0.6, 1], [0.8, 0.7], [1, 0]], { h: [0.16, 0.07, 0.03], breath: 0.08, wobble: 0.005 });
        v.throat(at, l, [[0, growl], [0.5, growl * 1.2], [1, growl * 0.8]], [[0, 0], [0.1, 0.5], [0.3, 0.25], [0.8, 0.15], [1, 0]], { mouth: [[480, 150, 1], [1150, 260, 0.6]], rough: 0.08, sub: 0.3, breath: 0.2 });
      }, 0.25);
      for (let i = Math.floor(5 * r()); i > 0; i--) put(0.16, (v, at, l) => v.throat(at, l, [[0, growl * 1.3], [1, growl * 0.9]], [[0, 0], [0.2, 0.8], [1, 0]], { mouth: [[450, 130, 1], [1050, 240, 0.6]], open: [[0, 1.1], [1, 0.8]], rough: 0.08, sub: 0.2, breath: 0.2 }), 0.16);
      return done();
    }
    case 'bellow': {
      // A great reptile's or a river beast's: so low its beats are felt, its throat opening on each.
      const mouth = [[between(s, 130, 190), 70, 1], [between(s, 330, 450), 130, 0.7], [between(s, 800, 1100), 260, 0.25]] as const;
      for (let i = 0, n = 2 + Math.floor(3 * r()); i < n; i++)
        put(between(r, 0.8, 1.3), (v, at, l) => v.throat(at, l, [[0, pitch * 0.8], [0.4, pitch * 1.08], [1, pitch * 0.75]], [[0, 0], [0.25, 0.9], [0.6, 1], [1, 0]].map(([x, a]) => [x!, a! * (0.75 + 0.25 * Math.min(1, i))] as const), { mouth, open: [[0, 0.7], [0.45, 1.2], [1, 0.7]], rough: 0.05, sub: 0.3, wild: [[0, 0.1], [1, 0.25]], breath: 0.08 }), between(r, 0.15, 0.35));
      return done();
    }
    case 'creak': {
      // A tether under load: it sticks and slips, the load's pace wandering; a wood-hard, hollow body.
      const f = between(s, 220, 480);
      const body = [[f, 5, 1], [f * 2.37, 6, 0.7], [f * 4.1, 6, 0.4], [f * 7.2, 6, 0.2]] as const;
      for (let i = 1 + Math.floor(2 * r()); i > 0; i--)
        put(between(r, 0.5, 1.3), (v, at, l) => v.pulses(at, l, [[0, pitch * 0.6], [between(r, 0.3, 0.6), pitch * between(r, 1.2, 2.4)], [1, pitch * 0.5]], [[0, 0.3], [0.3, 1], [0.8, 0.8], [1, 0.2]], body, { jitter: 0.28, click: 0.15 }), between(r, 0.1, 0.4));
      return done();
    }
    case 'rattle': {
      // Dry scales shaken: hard, hollow, dying down.
      const f = between(s, 2300, 4200);
      for (let i = 1 + Math.floor(3 * r()); i > 0; i--)
        put(between(r, 0.3, 0.8), (v, at, l) => v.pulses(at, l, [[0, pitch * 0.7], [0.2, pitch * 1.2], [1, pitch * 0.7]], [[0, 0.2], [0.15, 1], [0.6, 0.7], [1, 0.1]], [[f, 4, 1], [f * 1.53, 4, 0.7], [f * 0.42, 2.5, 0.5]], { jitter: 0.22, click: 0.3 }), between(r, 0.08, 0.3));
      return done();
    }
    case 'clicks': {
      // The spire builders': hard mandibles on stone, in counted bursts, the last one struck harder.
      const f = between(s, 1500, 3000);
      const count = 3 + Math.floor(4 * s());
      for (let i = 1 + Math.floor(3 * r()); i > 0; i--) {
        for (let n = 0; n < count; n++) put(0.004, (v, at) => v.pulses(at, 0.004, [[0, 100], [1, 100]], [[0, 1], [1, 1]], [[f * (n === count - 1 ? 0.75 : 1), 7, n === count - 1 ? 1.2 : 0.7], [f * 2.71, 8, 0.4], [f * 0.31, 1.5, 0.5]], { click: 0.4 }), (1 / pitch) * between(k, 0.85, 1.15));
        wait(between(r, 0.2, 0.6));
      }
      return done();
    }
    case 'puff': {
      // A cap bursting: a small pop, then its breath of spores.
      put(between(r, 0.35, 0.8), (v, at, l) => {
        v.pulses(at, 0.01, [[0, 100], [1, 100]], [[0, 1], [1, 1]], [[pitch * 0.35, 1.2, 1.1]], { click: 0.5 });
        v.air(at + 0.004, l, [[0, pitch * 2.6], [0.2, pitch * 1.4], [1, pitch * 0.7]], 1.1, [[0, 0], [0.03, 1], [0.25, 0.45], [1, 0]]);
      });
      return done();
    }
    case 'bat': {
      // Leathery wings, a dozen beats a second, louder as it passes; its chatter (the calls it steers by are past hearing).
      const beat = between(s, 10, 14);
      const passes = between(r, 1.1, 1.9);
      put(passes, (v, at, l) => {
        for (let t = 0; t < l - 0.08; t += (1 / beat) * between(v.random, 0.85, 1.2)) {
          const near = Math.sin((Math.PI * t) / l) ** 2;
          v.air(at + t, 0.055, [[0, 520], [0.4, 1100], [1, 420]], 0.8, [[0, 0], [0.35, 0.9 * near], [1, 0]]);
        }
      }, -0.75 * passes);
      for (let k = 2 + Math.floor(3 * r()); k > 0; k--)
        for (let i = 3 + Math.floor(5 * r()), f = pitch * between(r, 0.85, 1.15); i > 0; i--) put(between(r, 0.012, 0.03), (v, at, l) => v.tone(at, l, [[0, f * 1.3], [1, f * 0.8]], [[0, 0], [0.2, 0.32], [1, 0]], { h: [0.2] }), i === 1 ? between(r, 0.1, 0.3) : between(r, 0.02, 0.05));
      return done();
    }
    case 'sigh': {
      // A floater letting gas go: a valve that opens, flutters and shuts, a hollow note in its breath.
      put(between(r, 1, 2.4), (v, at, l) => {
        v.air(at, l, [[0, pitch * 0.8], [0.25, pitch * 1.5], [1, pitch * 0.6]], 2.2, [[0, 0], [0.2, 1], [0.6, 0.6], [1, 0]]);
        v.air(at, l, [[0, pitch * 4], [0.3, pitch * 6], [1, pitch * 3]], 1.2, [[0, 0], [0.15, 0.35], [1, 0]]);
        v.tone(at, l, [[0, pitch * 0.4], [0.25, pitch * 0.62], [1, pitch * 0.33]], [[0, 0], [0.25, 0.3], [0.7, 0.15], [1, 0]], { h: [0.3, 0.12], breath: 0.5, wobble: 0.02, am: [between(s, 14, 24), 0.6] });
      });
      return done();
    }
    case 'scrape': {
      // A toothed limb drawn over a ridge, there and back.
      const f = pitch * 0.8;
      for (let i = 2 + Math.floor(3 * r()); i > 0; i--) {
        const there = i % 2 === 0;
        put(between(r, 0.16, 0.4), (v, at, l) => v.pulses(at, l, [[0, there ? 90 : 220], [0.7, there ? 260 : 140], [1, there ? 200 : 70]], [[0, 0.2], [0.6, there ? 1 : 0.6], [1, 0.05]], [[f, 5, 1], [f * 1.62, 5, 0.6], [f * 2.4, 5, 0.3]], { jitter: 0.12, click: 0.2 }), between(r, 0.03, 0.14));
      }
      return done();
    }
    case 'grunt': {
      // A reef fish drumming its swim bladder: each beat a low knock, dead in two cycles.
      const f = between(s, 130, 320);
      for (let i = 1 + Math.floor(4 * r()); i > 0; i--)
        put(between(r, 0.15, 0.45), (v, at, l) => v.pulses(at, l, [[0, pitch * 1.15], [1, pitch * 0.85]], [[0, 0.5], [0.3, 1], [0.8, 0.9], [1, 0.3]], [[f, 1.8, 1], [f * 1.9, 1.6, 0.45], [f * 3.3, 1.5, 0.15]], { jitter: 0.05, slide: 0.15 }), between(r, 0.08, 0.25));
      return done();
    }
    case 'knock': {
      const f = between(s, 420, 900);
      for (let i = 1 + Math.floor(3 * r()); i > 0; i--)
        put(between(r, 0.25, 0.6), (v, at, l) => v.pulses(at, l, [[0, pitch * 1.3], [1, pitch * 0.8]], [[0, 0.7], [0.2, 1], [1, 0.5]], [[f, 2.2, 1], [f * 2.2, 2.5, 0.5], [f * 0.45, 1.2, 0.5]], { jitter: 0.1, click: 0.25 }), between(r, 0.2, 0.5));
      return done();
    }
    case 'moan': {
      // Something large in the deep (the owner, 2026-12-06: "redo the 'something large in the deep'"): a body so big
      // that every part of its call takes seconds, its cavities ringing far under any whale's; its beats felt one by one, what
      // is heard of it the rumble over them. One of three kinds, its theme its own for good: one that sings (a moan climbing,
      // then a long fall), one that groans (slow knocks running together into a note, and apart again), one that sounds a
      // horn (two notes held against each other, throbbing, then a far wail). Where it calls: inTheDeep.
      const size = between(s, 0.8, 1.35);
      const kindOf = s();
      const f = pitch;
      const cavity = [[78 / size, 34, 1], [172 / size, 60, 0.9], [330 / size, 110, 0.5], [610 / size, 190, 0.2], [1050 / size, 320, 0.06]] as const;
      const reach = between(s, 1.45, 2.3);
      const body = (length: number, course: Course, loud: Course, o: { open?: Course; sub?: number; wild?: Course; breath?: number } = {}, after = 0) =>
        put(length, (v, at, l) => {
          // Two sides of one throat, never quite together: a slow beating.
          for (const [side, level] of [[1, 1], [1.011, 0.7]] as const) v.throat(at, l, course.map(([x, q]) => [x, f * q * side] as const), loud.map(([x, a]) => [x, a * level] as const), { mouth: cavity, open: o.open ?? [[0, 0.8], [0.5, 1.15], [1, 0.75]], rough: 0.012, sub: o.sub ?? 0.2, ...(o.wild ? { wild: o.wild } : {}), breath: o.breath ?? 0.05 });
          // The water it moves.
          v.air(at, l, [[0, 90], [0.5, 200], [1, 80]], 1.1, loud.map(([x, a]) => [x, 0.18 * a] as const));
        }, after);
      const some = (lo: number, hi: number) => between(k, lo, hi);
      if (kindOf < 0.4) {
        body(some(3.6, 5), [[0, 0.8], [0.3, 1], [0.85, reach], [1, reach * 0.9]], [[0, 0], [0.35, 0.6], [0.8, 1], [1, 0]], { open: [[0, 0.65], [0.8, 1.35], [1, 0.9]] }, some(0.5, 1.3));
        body(some(5, 7), [[0, reach * 0.95], [0.12, reach * 1.04], [0.6, 1], [1, 0.62]], [[0, 0], [0.1, 0.95], [0.5, 0.8], [1, 0]], { open: [[0, 1.3], [0.5, 0.95], [1, 0.6]], sub: between(s, 0.2, 0.5) });
      } else if (kindOf < 0.7) {
        const slow = between(s, 2.2, 4);
        const fused = between(s, 24, 40);
        const modes = [[70 / size, 1.6, 1], [165 / size, 2.6, 0.9], [340 / size, 3.5, 0.5], [720 / size, 4, 0.18]] as const;
        put(some(7.5, 10.5), (v, at, l) => {
          v.pulses(at, l, [[0, slow], [0.35, slow * 2.2], [0.62, fused], [0.75, fused * 0.9], [1, slow * 1.4]], [[0, 0.5], [0.3, 0.8], [0.62, 0.5], [0.8, 0.55], [1, 0.15]], modes, { jitter: 0.05, slide: 0.12 });
          v.air(at, l, [[0, 80], [0.6, 260], [1, 90]], 1, [[0, 0], [0.6, 0.2], [1, 0]]);
        }, some(0.2, 0.7));
        if (r() < 0.6) body(some(2.6, 4), [[0, 1.05], [0.3, 1.2], [1, 0.6]], [[0, 0], [0.2, 0.7], [1, 0]], { sub: 0.5, wild: [[0, 0.05], [1, 0.3]] });
      } else {
        const apart = pick(s, [1.335, 1.5, 1.19]);
        const hold = some(4.5, 6.5);
        const held = t;
        body(hold, [[0, 0.97], [0.15, 1], [0.85, 1], [1, 0.9]], [[0, 0], [0.22, 0.9], [0.75, 1], [1, 0]], { sub: 0.35 });
        // The second note joins the first partway.
        t = held + 0.3 * hold;
        body(0.75 * hold, [[0, apart * 0.96], [0.2, apart], [1, apart * 0.97]], [[0, 0], [0.3, 0.7], [0.75, 0.7], [1, 0]], {}, some(0.3, 0.9));
        put(some(3.5, 5), (v, at, l) => v.tone(at, l, [[0, f * 2.6], [0.45, f * 4.4 * reach * 0.6], [0.75, f * 4.1 * reach * 0.6], [1, f * 2.8]], [[0, 0], [0.4, 0.2], [0.7, 0.24], [1, 0]], { h: [0.35, 0.16, 0.06], breath: 0.12, wobble: 0.01, am: [between(s, 4, 7), 0.25] }));
      }
      return done(DEEP_TAIL);
    }
  }
}

/** How long the deep goes on answering a call (s). */
const DEEP_TAIL = 5.5;

/**
 * A call as the deep carries it: straight, then off the surface a mile up (a second behind it, at water's
 * 1480 m/s) and off the floor, each time fainter and duller, and
 * all of it smeared by the water into a long dark roll, each ear its own. In place of `samples`; returns both sides.
 */
function inTheDeep(samples: Float32Array, rate: number): [Float32Array, Float32Array] {
  return [0, 1].map((ear) => {
    const out = new Float32Array(samples.length);
    const dulled = new Float32Array(samples.length);
    let low = 0;
    for (let i = 0; i < samples.length; i++) dulled[i] = low += 0.28 * (samples[i]! - low);
    // (Its bounces: s, share.)
    const arrivals = [[0, 1], [1.07 + 0.013 * ear, 0.42], [2.02 - 0.021 * ear, 0.3], [3.16 + 0.017 * ear, 0.18]].map(([t, a]) => [Math.round(t! * rate), a!] as const);
    // The roll: delays feeding each other back, the highs lost on each turn.
    const loops = [0.0971, 0.1313, 0.1637, 0.2011, 0.2389, 0.2903].map((t, k) => {
      const size = Math.round((t + 0.0017 * ear * (k % 2 ? 1 : -1)) * rate);
      return { line: new Float32Array(size), at: 0, keep: 10 ** ((-3 * size) / rate / 5), low: 0 };
    });
    for (let i = 0; i < out.length; i++) {
      let x = 0;
      for (const [late, share] of arrivals) if (i >= late) x += share * (late === 0 ? samples[i]! : dulled[i - late]!);
      let roll = 0;
      for (const loop of loops) roll += loop.line[loop.at]!;
      // (Householder: each fed by all, losing nothing but what `keep` and the dulling take.)
      for (const loop of loops) {
        const back = loop.line[loop.at]! - roll / 3;
        loop.low += 0.45 * (back - loop.low);
        loop.line[loop.at] = 0.3 * x + loop.keep * loop.low;
        if (++loop.at === loop.line.length) loop.at = 0;
      }
      out[i] = 0.75 * x + 0.5 * roll;
    }
    // Gone by the end.
    const fade = Math.round(1.5 * rate);
    for (let i = 0; i < fade; i++) out[out.length - 1 - i]! *= i / fade;
    return out;
  }) as [Float32Array, Float32Array];
}

/** A phrase's rate (Hz): a far animal's highs never reach here. */
const FAR: readonly SongKind[] = ['howl', 'roar', 'whoop', 'bugle', 'bellow', 'moan'];
// (The deep's creature: nothing of it over a kilohertz or two, and its calls are long.)
export const songRate = (kind: SongKind) => (kind === 'moan' ? 8000 : FAR.includes(kind) ? 16000 : 32000);

/**
 * A phrase rendered: as loud while it sounds as every voice at level 1 (its loudest twentieths of a second 0.25 RMS, a
 * far animal's 0.32: so deep, the ear takes less of it).
 */
export function renderSong(spec: SongSpec): { samples: Float32Array; rate: number; right?: Float32Array } {
  const rate = songRate(spec.kind);
  const phrase = phraseOf(spec);
  let samples = new Float32Array(Math.ceil(phrase.length * rate));
  phrase.sing(new Voice(samples, rate, seededRandom(spec.seed ^ Math.imul(spec.take + 3, 0x165667b1), 67 + spec.version)));
  // No lows a throat's beats would leave under the voice.
  let low = 0;
  for (let i = 0; i < samples.length; i++) {
    low += 0.004 * (samples[i]! - low);
    samples[i]! -= low;
  }
  let right: Float32Array | undefined;
  if (spec.kind === 'moan') [samples, right] = inTheDeep(samples, rate) as [Float32Array<ArrayBuffer>, Float32Array<ArrayBuffer>];
  const size = Math.round(rate / 20);
  const pieces: number[] = [];
  for (let from = 0; from < samples.length; from += size) {
    let e = 0;
    for (let i = from; i < Math.min(samples.length, from + size); i++) e += samples[i]! ** 2;
    pieces.push(Math.sqrt(e / size));
  }
  pieces.sort((a, b) => b - a);
  const loud = pieces[Math.floor(pieces.length * 0.08)] ?? 0;
  const k = loud > 0 ? (FAR.includes(spec.kind) ? 0.32 : 0.25) / loud : 0;
  for (const side of right ? [samples, right] : [samples]) for (let i = 0; i < side.length; i++) side[i]! *= k;
  return { samples, rate, ...(right ? { right } : {}) };
}

/** A bird or a few taking off (s). */
export const WINGS_SECONDS = 2.4;

/**
 * Birds startled up: one, or a handful together; each wingbeat a rush of air as the wing comes down, a softer one as it
 * goes up, quick at first, easing as it climbs away, fainter and duller; a pigeon's wings clap.
 */
export function wings(seed: number, rate: number): [Float32Array, Float32Array] {
  const random = seededRandom(seed, 73);
  const sides: [Float32Array, Float32Array] = [new Float32Array(Math.ceil(WINGS_SECONDS * rate)), new Float32Array(Math.ceil(WINGS_SECONDS * rate))];
  const big = random() < 0.4;
  const birds = random() < 0.4 ? 1 : 2 + Math.floor(5 * random());
  const way = random() < 0.5 ? -1 : 1;
  for (let b = 0; b < birds; b++) {
    const from = b === 0 ? 0 : 0.5 * random();
    const beat = big ? between(random, 8, 11) : between(random, 15, 24);
    const pan = between(random, -0.5, 0.5);
    const loud = between(random, 0.6, 1) / Math.sqrt(birds);
    const own = new Float32Array(sides[0].length);
    const voice = new Voice(own, rate, random);
    const centre = scaled(random, big ? 450 : 900, big ? 900 : 1900);
    for (let t = from, i = 0; t < WINGS_SECONDS - 0.15; i++) {
      const gone = (t - from) / 2;
      const a = Math.max(0, 1 - gone) ** 1.6;
      const period = (1 + 0.25 * gone) / beat;
      voice.air(t, period * 0.62, [[0, centre * 0.7], [0.5, centre * 1.5], [1, centre * 0.6]], 0.8, [[0, 0], [0.45, a], [1, 0]]);
      voice.air(t + period * 0.55, period * 0.45, [[0, centre * 1.2], [1, centre * 1.7]], 1, [[0, 0], [0.5, 0.35 * a], [1, 0]]);
      if (big && i < 6 && random() < 0.75) voice.pulses(t + period * 0.5, 0.004, [[0, 100], [1, 100]], [[0, a], [1, a]], [[between(random, 700, 1100), 1.5, 0.5]], { click: 0.5 });
      t += period * between(random, 0.94, 1.06);
    }
    let l = 0;
    let r = 0;
    for (let i = 0; i < own.length; i++) {
      // Away to one side, duller the farther.
      const x = i / own.length;
      const p = Math.max(-1, Math.min(1, pan + way * 0.8 * x));
      const k = 0.9 - 0.65 * x;
      l += k * (own[i]! * loud * Math.cos(((p + 1) * Math.PI) / 4) - l);
      r += k * (own[i]! * loud * Math.sin(((p + 1) * Math.PI) / 4) - r);
      sides[0][i]! += l;
      sides[1][i]! += r;
    }
  }
  return sides;
}
