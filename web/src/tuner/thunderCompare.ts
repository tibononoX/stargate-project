// Development helper (the sound tuner's, not built): the thunder model measured as a recording is, to tune it against
// one (lib/ambience/thunder.ts THUNDER_TUNING was matched this way to a close strike the owner chose, 2026-12-05).
// From the blast (the first 10 ms within 10 dB of the loudest): the crackle before it, the blast (0.27 s), the next
// 0.6 s, the roar (to 4.2 s), the tail; each part's loudness against the blast's, overall and in five bands; and how
// alike the two sides are. In the browser (OfflineAudioContext); run it from the console:
//   const c = await import('/src/tuner/thunderCompare.ts'); await c.compare({ spread: 0.8 }, [0.4, 1]);
// And the thunder in the game's own mix, over a heavy rain: await c.mixCheck([0.3, 1, 3, 8, 15]).
import { thunderOf, type BedVoice } from '../lib/ambience/score.ts';
import { AmbienceEngine, planetPlace } from '../lib/ambience/engine.ts';
import { ATMOSPHERE_PRESETS, deriveEnvironment, seededRandom, type Environment, type WeatherKind } from '@stargate/shared';
import { outdoorImpulse } from '../lib/ambience/textures.ts';
import type { TextureId } from '../lib/ambience/ground.ts';
import { THUNDER_RATE, THUNDER_TUNING, renderThunder, type ThunderTuning } from '../lib/ambience/thunder.ts';

/** The samples with the thunder's echo added as the voice adds it (a convolver: the land's and the cloud base's). */
export async function withEcho([left, right]: [Float32Array, Float32Array], rate: number, tuning: ThunderTuning): Promise<[Float32Array, Float32Array]> {
  if (tuning.echo <= 0) return [left, right];
  const tail = Math.round(tuning.echoDecay * rate);
  const ctx = new OfflineAudioContext(2, left.length + tail, rate);
  const buffer = ctx.createBuffer(2, left.length, rate);
  buffer.copyToChannel(left as Float32Array<ArrayBuffer>, 0);
  buffer.copyToChannel(right as Float32Array<ArrayBuffer>, 1);
  const [l, r] = outdoorImpulse(rate, tuning.echoDecay, tuning.echoKnee, seededRandom(7, 1), tuning.echoDelay, tuning.echoSwell);
  const ir = ctx.createBuffer(2, l.length, rate);
  ir.copyToChannel(l as Float32Array<ArrayBuffer>, 0);
  ir.copyToChannel(r as Float32Array<ArrayBuffer>, 1);
  const source = ctx.createBufferSource();
  source.buffer = buffer;
  const convolver = ctx.createConvolver();
  convolver.buffer = ir;
  const wet = ctx.createGain();
  wet.gain.value = tuning.echo;
  source.connect(ctx.destination);
  source.connect(convolver).connect(wet).connect(ctx.destination);
  source.start();
  const out = await ctx.startRendering();
  return [out.getChannelData(0), out.getChannelData(1)];
}

const BANDS: [number, number][] = [
  [20, 100],
  [100, 300],
  [300, 1000],
  [1000, 3000],
  [3000, 8000],
];
const PARTS = { before: [-0.18, 0], blast: [0, 0.27], next: [0.27, 0.87], roar: [0.87, 4.17], tail: [4.17, 5.9] } as const;
type Part = keyof typeof PARTS;
export type Measure = { parts: Record<Part, { all: number; bands: number[] } | null>; lr: number };

/** Measures stereo samples at `rate`. */
export async function measure(left: Float32Array, right: Float32Array, rate: number): Promise<Measure> {
  const n = left.length;
  const mono = new Float32Array(n);
  for (let i = 0; i < n; i++) mono[i] = (left[i]! + right[i]!) / 2;
  const w = Math.round(rate * 0.01);
  const fine: number[] = [];
  for (let i = 0; i + w <= n; i += w) {
    let e = 0;
    for (let j = i; j < i + w; j++) e += mono[j]! ** 2;
    fine.push(Math.sqrt(e / w));
  }
  const loudest = Math.max(...fine);
  const onset = fine.findIndex((v) => v > loudest * 0.316) * 0.01;
  const bands: Float32Array[] = [];
  for (const [lo, hi] of BANDS) {
    const ctx = new OfflineAudioContext(1, n, rate);
    const buffer = ctx.createBuffer(1, n, rate);
    buffer.copyToChannel(mono, 0);
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    let node: AudioNode = source;
    for (const [type, f] of [['highpass', lo], ['highpass', lo], ['lowpass', hi], ['lowpass', hi]] as const) {
      const filter = ctx.createBiquadFilter();
      filter.type = type;
      filter.frequency.value = f;
      node.connect(filter);
      node = filter;
    }
    node.connect(ctx.destination);
    source.start();
    bands.push((await ctx.startRendering()).getChannelData(0));
  }
  const energy = (s: Float32Array, a: number, b: number) => {
    let e = 0;
    for (let i = a; i < b; i++) e += s[i]! ** 2;
    return e / Math.max(1, b - a);
  };
  const blast = energy(mono, Math.round(onset * rate), Math.round((onset + 0.27) * rate));
  const db = (e: number) => Math.round(100 * Math.log10(e / blast + 1e-12)) / 10;
  const parts = {} as Measure['parts'];
  for (const [name, [a, b]] of Object.entries(PARTS) as [Part, readonly [number, number]][]) {
    const from = Math.max(0, Math.round((onset + a) * rate));
    const to = Math.min(n, Math.round((onset + b) * rate));
    parts[name] = to > from + 10 ? { all: db(energy(mono, from, to)), bands: bands.map((s) => db(energy(s, from, to))) } : null;
  }
  let l = 0;
  let r = 0;
  let lr = 0;
  for (let i = 0; i < n; i++) {
    l += left[i]! ** 2;
    r += right[i]! ** 2;
    lr += left[i]! * right[i]!;
  }
  return { parts, lr: Math.round((100 * lr) / Math.sqrt(l * r)) / 100 };
}

/** A recording, fetched and decoded, measured. */
export async function measureFile(url: string): Promise<Measure> {
  const buffer = await new OfflineAudioContext(2, 44100, 44100).decodeAudioData(await (await fetch(url)).arrayBuffer());
  return measure(buffer.getChannelData(0), buffer.getChannelData(buffer.numberOfChannels > 1 ? 1 : 0), buffer.sampleRate);
}

/** The model with some figures changed, averaged over five strikes at each distance (km). */
export async function compare(tune: Partial<ThunderTuning> = {}, distances = [0.4, 1]): Promise<Record<string, string>> {
  const tuning = { ...THUNDER_TUNING, ...tune };
  const out: Record<string, string> = {};
  for (const d of distances) {
    const rows: Measure[] = [];
    for (const id of [1, 2, 3, 4, 5]) {
      const th = thunderOf(4242, id * 7 + Math.round(d * 10), d, 343, 0.2);
      const [left, right] = await withEcho(renderThunder(th.bolt, 343, THUNDER_RATE, tuning), THUNDER_RATE, tuning);
      rows.push(await measure(left, right, THUNDER_RATE));
    }
    out[`${d} km`] = summary(average(rows));
  }
  return out;
}

function average(rows: Measure[]): Measure {
  const parts = {} as Measure['parts'];
  for (const name of Object.keys(PARTS) as Part[]) {
    const some = rows.map((r) => r.parts[name]).filter((p): p is { all: number; bands: number[] } => p !== null);
    const mean = (v: number[]) => Math.round((10 * v.reduce((a, b) => a + b, 0)) / v.length) / 10;
    parts[name] = some.length ? { all: mean(some.map((p) => p.all)), bands: BANDS.map((_, k) => mean(some.map((p) => p.bands[k]!))) } : null;
  }
  return { parts, lr: Math.round((100 * rows.reduce((a, r) => a + r.lr, 0)) / rows.length) / 100 };
}

/** One line: each part's loudness, the blast's and the roar's bands, the sides' likeness. */
export function summary(m: Measure): string {
  const p = m.parts;
  return `before ${p.before?.all} | next ${p.next?.all} | roar ${p.roar?.all} | tail ${p.tail?.all} || blast bands ${p.blast?.bands.join(' ')} || roar bands ${p.roar?.bands.join(' ')} || lr ${m.lr}`;
}

/**
 * The thunder in the mix, as the game plays it (the mixer, its beds, dips, echoes and limiter, at the ambience's
 * default volume), rendered offline: a forest planet under `weather`, then a strike at each distance (km) 5 s in (a
 * usual flash, its energy near the median, unless `usual` is false).
 * Rendered three times: the whole, the beds alone (the thunder's track muted: their dip under it), the thunder alone.
 * Each: the loudness before it, over the thunder's first second, the next three and the next four (dB of full scale,
 * RMS), and the whole's peak; then the same under 150 Hz (a far thunder is heard by its lows under the rain's hiss).
 */
export async function mixCheck(distances = [0.3, 1, 3, 8, 15], weather: WeatherKind = 'rain', usual = true): Promise<Record<string, string>> {
  const rate = 24000;
  const seed = 4242;
  const env: Environment = { ...deriveEnvironment(seed), biome: 'forest', variant: 'mixed', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };
  const render = async (d: number, muted: string[]) => {
    const ctx = new OfflineAudioContext(2, rate * 14, rate);
    // An offline context is 'suspended' until it renders: the mixer schedules only in a running one.
    Object.defineProperty(ctx, 'state', { get: () => 'running' });
    const engine = new AmbienceEngine(ctx, ctx.destination, { every: () => () => {}, after: () => {} });
    engine.setMuted(muted);
    const now = 1_765_000_000_000;
    engine.setPlace(planetPlace({ key: 'mix', now: () => now, env, seed, weather }));
    // A usual flash (its energy near the median, 1.65, not a positive one), so distances compare; or whichever comes.
    let id = 7 + Math.round(d * 10);
    while (usual && (Math.abs(Math.log(thunderOf(seed, id, d, 343).bolt.energy ?? 1) - 0.5) > 0.2 || thunderOf(seed, id, d, 343).bolt.positive)) id++;
    engine.play({ id: 'mix', at: now + 5000, voice: 'thunder', pan: 0.2, thunder: thunderOf(seed, id, d, 343) });
    return ctx.startRendering();
  };
  const line = ([l, r]: [Float32Array, Float32Array], withPeak: boolean) => {
    const db = (a: number, b: number) => {
      let e = 0;
      for (let i = Math.round(a * rate); i < Math.round(b * rate); i++) e += (l[i]! ** 2 + r[i]! ** 2) / 2;
      return Math.round(100 * Math.log10(e / ((b - a) * rate) + 1e-12)) / 10;
    };
    let peak = 0;
    for (let i = 5 * rate; i < l.length; i++) peak = Math.max(peak, Math.abs(l[i]!), Math.abs(r[i]!));
    return `before ${db(3, 5)} | first s ${db(5, 6)} | next 3 ${db(6, 9)} | next 4 ${db(9, 13)}${withPeak ? ` | peak ${Math.round(200 * Math.log10(peak)) / 10}` : ''}`;
  };
  const out: Record<string, string> = {};
  for (const d of distances) {
    for (const [name, muted] of [
      ['whole', []],
      ['beds', ['thunder']],
      ['thunder', ['wind', 'rain', 'drip', 'hail', 'drift', 'ash']],
    ] as const) {
      const buffer = await render(d, [...muted]);
      out[`${d} km, ${name}`] = line([buffer.getChannelData(0), buffer.getChannelData(1)], name === 'whole');
      out[`${d} km, ${name}, lows`] = line(await lowpassed(buffer, 150), false);
    }
  }
  return out;
}

/** A buffer through a steep lowpass at `hz`. */
async function lowpassed(buffer: AudioBuffer, hz: number): Promise<[Float32Array, Float32Array]> {
  const ctx = new OfflineAudioContext(2, buffer.length, buffer.sampleRate);
  const source = ctx.createBufferSource();
  source.buffer = buffer;
  let node: AudioNode = source;
  for (let i = 0; i < 3; i++) {
    const filter = ctx.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.value = hz;
    node.connect(filter);
    node = filter;
  }
  node.connect(ctx.destination);
  source.start();
  const out = await ctx.startRendering();
  return [out.getChannelData(0), out.getChannelData(1)];
}

/** In place: a radix-2 FFT of `re` and `im` (their length a power of two). */
function fft(re: Float64Array, im: Float64Array): void {
  const n = re.length;
  for (let i = 1, j = 0; i < n; i++) {
    let bit = n >> 1;
    for (; j & bit; bit >>= 1) j ^= bit;
    j ^= bit;
    if (i < j) {
      [re[i], re[j]] = [re[j]!, re[i]!];
      [im[i], im[j]] = [im[j]!, im[i]!];
    }
  }
  for (let size = 2; size <= n; size <<= 1) {
    const angle = (-2 * Math.PI) / size;
    for (let start = 0; start < n; start += size) {
      for (let k = 0; k < size / 2; k++) {
        const wr = Math.cos(angle * k);
        const wi = Math.sin(angle * k);
        const a = start + k;
        const b = a + size / 2;
        const tr = re[b]! * wr - im[b]! * wi;
        const ti = re[b]! * wi + im[b]! * wr;
        re[b] = re[a]! - tr;
        im[b] = im[a]! - ti;
        re[a] = re[a]! + tr;
        im[a] = im[a]! + ti;
      }
    }
  }
}

const THIRDS = [31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 2500, 3150, 4000, 5000, 6300, 8000];
export type Texture = { thirds: number[]; centroid: number; kurtosis: number; crackle: number; grain: number; lr: number };

/**
 * How a stretch of sound is made, beyond its loudness: its spectrum in third octaves (dB against its total), its
 * centroid (Hz), how impulsive it is (the mean kurtosis of 20 ms windows: 3 for a smooth noise, more for clicks; and
 * of its highs over 1.5 kHz, the crackle), its grain (how much its 5 ms loudness flickers about its 100 ms one, dB)
 * and how alike its two sides are.
 */
export function texture(left: Float32Array, right: Float32Array, rate: number, from: number, to: number): Texture {
  const a = Math.max(0, Math.round(from * rate));
  const b = Math.min(left.length, Math.round(to * rate));
  const mono = new Float64Array(b - a);
  for (let i = a; i < b; i++) mono[i - a] = (left[i]! + right[i]!) / 2;
  // Welch's spectrum: 8192-point Hann windows, half overlapping.
  const size = 8192;
  const power = new Float64Array(size / 2);
  let windows = 0;
  for (let s = 0; s + size <= mono.length || (s === 0 && mono.length > 0); s += size / 2) {
    const re = new Float64Array(size);
    const im = new Float64Array(size);
    for (let i = 0; i < size; i++) re[i] = (mono[s + i] ?? 0) * (0.5 - 0.5 * Math.cos((2 * Math.PI * i) / size));
    fft(re, im);
    for (let k = 0; k < size / 2; k++) power[k] = power[k]! + re[k]! ** 2 + im[k]! ** 2;
    windows++;
    if (s + size >= mono.length) break;
  }
  const hz = rate / size;
  let total = 0;
  let weighted = 0;
  for (let k = 1; k < size / 2; k++) {
    if (k * hz < 25 || k * hz > 10000) continue;
    total += power[k]!;
    weighted += power[k]! * k * hz;
  }
  const thirds = THIRDS.map((f) => {
    let e = 0;
    for (let k = Math.ceil((f / 2 ** (1 / 6)) / hz); k * hz < f * 2 ** (1 / 6) && k < size / 2; k++) e += power[k]!;
    return Math.round(100 * Math.log10(e / total + 1e-12)) / 10;
  });
  // Impulsiveness: kurtosis in 20 ms windows, of the whole and of its highs.
  const kurt = (x: Float64Array) => {
    const w = Math.round(0.02 * rate);
    let sum = 0;
    let n = 0;
    for (let s = 0; s + w <= x.length; s += w) {
      let m2 = 0;
      let m4 = 0;
      let mean = 0;
      for (let i = s; i < s + w; i++) mean += x[i]!;
      mean /= w;
      for (let i = s; i < s + w; i++) {
        const d = x[i]! - mean;
        m2 += d * d;
        m4 += d ** 4;
      }
      if (m2 <= 0) continue;
      sum += (m4 / w) / (m2 / w) ** 2;
      n++;
    }
    return Math.round((10 * sum) / Math.max(1, n)) / 10;
  };
  const highs = new Float64Array(mono.length);
  const c = Math.exp((-2 * Math.PI * 1500) / rate);
  let lp = 0;
  let lp2 = 0;
  for (let i = 0; i < mono.length; i++) {
    lp = (1 - c) * mono[i]! + c * lp;
    lp2 = (1 - c) * lp + c * lp2;
    highs[i] = mono[i]! - lp2;
  }
  // Grain: the 5 ms loudness's flicker about the 100 ms one (dB, its spread).
  const rmsOf = (x: Float64Array, w: number) => {
    const out: number[] = [];
    for (let s = 0; s + w <= x.length; s += w) {
      let e = 0;
      for (let i = s; i < s + w; i++) e += x[i]! ** 2;
      out.push(Math.sqrt(e / w) + 1e-9);
    }
    return out;
  };
  const fine = rmsOf(mono, Math.round(0.005 * rate));
  const coarse = rmsOf(mono, Math.round(0.1 * rate));
  let g = 0;
  let gn = 0;
  fine.forEach((v, i) => {
    const big = coarse[Math.floor(i / 20)];
    if (!big) return;
    g += (20 * Math.log10(v / big)) ** 2;
    gn++;
  });
  let l = 0;
  let r = 0;
  let lr = 0;
  for (let i = a; i < b; i++) {
    l += left[i]! ** 2;
    r += right[i]! ** 2;
    lr += left[i]! * right[i]!;
  }
  return {
    thirds,
    centroid: Math.round(weighted / total),
    kurtosis: kurt(mono),
    crackle: kurt(highs),
    grain: Math.round(10 * Math.sqrt(g / Math.max(1, gn))) / 10,
    lr: Math.round((100 * lr) / Math.sqrt(l * r)) / 100,
  };
}

/** The onset (s): the first 10 ms within 10 dB of the loudest. */
function onsetOf(left: Float32Array, right: Float32Array, rate: number): number {
  const w = Math.round(rate * 0.01);
  const fine: number[] = [];
  for (let i = 0; i + w <= left.length; i += w) {
    let e = 0;
    for (let j = i; j < i + w; j++) e += ((left[j]! + right[j]!) / 2) ** 2;
    fine.push(Math.sqrt(e / w));
  }
  const loudest = Math.max(...fine);
  return fine.findIndex((v) => v > loudest * 0.316) * 0.01;
}

const TEXTURE_PARTS = { blast: [0, 0.27], next: [0.27, 0.87], roar: [0.87, 4.17] } as const;

/** A recording's texture, part by part from its onset. */
export async function textureOfFile(url: string): Promise<Record<string, Texture>> {
  const buffer = await new OfflineAudioContext(2, 44100, 44100).decodeAudioData(await (await fetch(url)).arrayBuffer());
  const left = buffer.getChannelData(0);
  const right = buffer.getChannelData(buffer.numberOfChannels > 1 ? 1 : 0);
  const onset = onsetOf(left, right, buffer.sampleRate);
  return Object.fromEntries(Object.entries(TEXTURE_PARTS).map(([name, [a, b]]) => [name, texture(left, right, buffer.sampleRate, onset + a, onset + b)]));
}

/** The model's texture as the game plays it (limited, with its echoes), part by part, averaged over five strikes at `distance` km. */
export async function textureOfModel(distance = 0.4, tune: Partial<ThunderTuning> = {}, crest = 12): Promise<Record<string, Texture>> {
  const { limitThunder } = await import('../lib/ambience/thunder.ts');
  const tuning = { ...THUNDER_TUNING, ...tune };
  const all: Record<string, Texture[]> = {};
  for (const id of [1, 2, 3, 4, 5]) {
    const th = thunderOf(4242, id * 7 + Math.round(distance * 10), distance, 343, 0.2);
    const samples = renderThunder(th.bolt, 343, THUNDER_RATE, tuning);
    limitThunder(samples, THUNDER_RATE, crest);
    const [left, right] = await withEcho(samples, THUNDER_RATE, tuning);
    const onset = onsetOf(left, right, THUNDER_RATE);
    for (const [name, [a, b]] of Object.entries(TEXTURE_PARTS)) (all[name] ??= []).push(texture(left, right, THUNDER_RATE, onset + a, onset + b));
  }
  const mean = (v: number[]) => Math.round((10 * v.reduce((p, q) => p + q, 0)) / v.length) / 10;
  return Object.fromEntries(
    Object.entries(all).map(([name, list]) => [
      name,
      {
        thirds: THIRDS.map((_, k) => mean(list.map((t) => t.thirds[k]!))),
        centroid: Math.round(mean(list.map((t) => t.centroid))),
        kurtosis: mean(list.map((t) => t.kurtosis)),
        crackle: mean(list.map((t) => t.crackle)),
        grain: mean(list.map((t) => t.grain)),
        lr: mean(list.map((t) => t.lr)),
      },
    ]),
  );
}

/** Two textures side by side, one line a part: the third-octave spectra's differences (b - a) and the rest. */
export function textureDiff(a: Record<string, Texture>, b: Record<string, Texture>): Record<string, string> {
  return Object.fromEntries(
    Object.keys(a).map((name) => {
      const x = a[name]!;
      const y = b[name]!;
      const diff = THIRDS.map((f, k) => `${f}:${Math.round(10 * (y.thirds[k]! - x.thirds[k]!)) / 10}`).join(' ');
      return [name, `centroid ${x.centroid}/${y.centroid} kurt ${x.kurtosis}/${y.kurtosis} crackle ${x.crackle}/${y.crackle} grain ${x.grain}/${y.grain} lr ${x.lr}/${y.lr} || ${diff}`];
    }),
  );
}

/**
 * How far a model's texture is from a recording's: the squared differences of their third-octave spectra (40 Hz to
 * 6.3 kHz; under 80 Hz up to 6 dB more bass is free, the owner wanting more than the recording has), of their sides'
 * likeness, and of how impulsive they are (clicks where the recording is a smooth roar sound made by a computer), the
 * roar weighing half again as much as the blast and what follows it.
 */
export function textureError(ref: Record<string, Texture>, model: Record<string, Texture>): number {
  let e = 0;
  for (const [part, w] of [['blast', 1], ['next', 1], ['roar', 1.5]] as const) {
    THIRDS.forEach((f, k) => {
      if (f < 40 || f > 6300) return;
      let d = model[part]!.thirds[k]! - ref[part]!.thirds[k]!;
      if (f <= 80) d = d < 0 ? d : Math.max(0, d - 6);
      e += w * d * d;
    });
    e += w * 100 * (model[part]!.lr - ref[part]!.lr) ** 2;
    e += w * 200 * (Math.max(0, model[part]!.kurtosis - ref[part]!.kurtosis) ** 2 + Math.max(0, model[part]!.crackle - ref[part]!.crackle) ** 2);
  }
  return Math.round(e);
}

/**
 * A search for the figures nearest a recording: each figure's candidates tried in turn from `start`, a better one
 * kept, for at most `budget` ms (the console's patience): run it again from its `best` to go on.
 */
export async function fitTexture(url: string, start: Partial<ThunderTuning>, candidates: Partial<Record<keyof ThunderTuning, number[]>>, distance = 0.4, budget = 45000) {
  const began = performance.now();
  const ref = await textureOfFile(url);
  let best = { ...start };
  let bestErr = textureError(ref, await textureOfModel(distance, best));
  const log = [`from ${bestErr}`];
  for (const [name, values] of Object.entries(candidates) as [keyof ThunderTuning, number[]][]) {
    for (const value of values) {
      if (performance.now() - began > budget) return { best, bestErr, log: [...log, 'out of time'] };
      if (best[name] === value) continue;
      const tune = { ...best, [name]: value };
      const err = textureError(ref, await textureOfModel(distance, tune));
      log.push(`${name}=${value}: ${err}`);
      if (err < bestErr) {
        bestErr = err;
        best = tune;
      }
    }
  }
  return { best, bestErr, log };
}

/**
 * A steady sound's texture (rain, hail, wind): from its steadiest stretches, 2 s each whose loudness is within 3 dB
 * under to 1.5 dB over its median (so a thunder or a gust in the recording is left out), averaged.
 */
export function steadyTexture(left: Float32Array, right: Float32Array, rate: number, most = 10): Texture & { stretches: number } {
  const w = Math.round(2 * rate);
  const levels: { at: number; db: number }[] = [];
  for (let s = 0; s + w <= left.length; s += w) {
    let e = 0;
    for (let i = s; i < s + w; i++) e += (left[i]! ** 2 + right[i]! ** 2) / 2;
    levels.push({ at: s, db: 10 * Math.log10(e / w + 1e-12) });
  }
  const median = [...levels].sort((a, b) => a.db - b.db)[Math.floor(levels.length / 2)]!.db;
  const chosen = levels.filter((l) => l.db > median - 3 && l.db < median + 1.5).slice(0, most);
  const list = chosen.map((l) => texture(left, right, rate, l.at / rate, (l.at + w) / rate));
  const mean = (v: number[]) => Math.round((10 * v.reduce((p, q) => p + q, 0)) / v.length) / 10;
  return {
    thirds: THIRDS.map((_, k) => mean(list.map((t) => t.thirds[k]!))),
    centroid: Math.round(mean(list.map((t) => t.centroid))),
    kurtosis: mean(list.map((t) => t.kurtosis)),
    crackle: mean(list.map((t) => t.crackle)),
    grain: mean(list.map((t) => t.grain)),
    lr: mean(list.map((t) => t.lr)),
    stretches: list.length,
  };
}

/** A recording's steady texture. */
export async function steadyTextureOfFile(url: string): Promise<Texture & { stretches: number; seconds: number }> {
  const buffer = await new OfflineAudioContext(2, 44100, 44100).decodeAudioData(await (await fetch(url)).arrayBuffer());
  const t = steadyTexture(buffer.getChannelData(0), buffer.getChannelData(buffer.numberOfChannels > 1 ? 1 : 0), buffer.sampleRate);
  return { ...t, seconds: Math.round(buffer.duration) };
}

/** A bed voice's steady texture as the mixer plays it (no echo), at level 1 with `params`, over 12 s. */
export async function steadyTextureOfBed(voice: BedVoice, params: Record<string, number>): Promise<Texture & { stretches: number }> {
  const { Kit } = await import('../lib/ambience/kit.ts');
  const { startBed } = await import('../lib/ambience/voices.ts');
  const rate = 48000;
  const ctx = new OfflineAudioContext(2, rate * 14, rate);
  const echo = ctx.createGain();
  echo.gain.value = 0;
  startBed(new Kit(ctx), voice, { dry: ctx.destination, echo }, 0).set(1, params, 0);
  const buffer = await ctx.startRendering();
  return steadyTexture(buffer.getChannelData(0).subarray(rate * 2), buffer.getChannelData(1).subarray(rate * 2), rate);
}

/** One line: a steady texture's figures and its third octaves from 63 Hz to 8 kHz. */
export function steadyLine(t: Texture): string {
  return `centroid ${t.centroid} kurt ${t.kurtosis} crackle ${t.crackle} grain ${t.grain} lr ${t.lr} || ${t.thirds.slice(3).map((v) => Math.round(v)).join(' ')}`;
}

/**
 * How a thunder's start rips (a close strike's tearing: a quick train of sharp pulses): over its first `seconds` from
 * its onset, its highs over 1.5 kHz: the sharp pulses a second (2 ms peaks standing 4 times over the 50 ms around
 * them), how spiky they are (their kurtosis in 20 ms windows), their share of the energy; and how sudden its onset
 * is (ms from a tenth to the whole of its first 100 ms's loudest).
 */
export function ripOf(left: Float32Array, right: Float32Array, rate: number, seconds = 0.8): { pulses: number; spiky: number; highs: number; onsetMs: number } {
  const onset = onsetOf(left, right, rate);
  const a = Math.max(0, Math.round((onset - 0.1) * rate));
  const b = Math.min(left.length, Math.round((onset + seconds) * rate));
  const mono = new Float64Array(b - a);
  for (let i = a; i < b; i++) mono[i - a] = (left[i]! + right[i]!) / 2;
  const high = new Float64Array(mono.length);
  const c = Math.exp((-2 * Math.PI * 1500) / rate);
  let lp = 0;
  let lp2 = 0;
  let eAll = 0;
  let eHigh = 0;
  for (let i = 0; i < mono.length; i++) {
    lp = (1 - c) * mono[i]! + c * lp;
    lp2 = (1 - c) * lp + c * lp2;
    high[i] = mono[i]! - lp2;
    eAll += mono[i]! ** 2;
    eHigh += high[i]! ** 2;
  }
  const w = Math.round(0.002 * rate);
  const around = Math.round(0.025 * rate);
  let pulses = 0;
  for (let s = around; s + w + around <= high.length; s += w) {
    let peak = 0;
    for (let i = s; i < s + w; i++) peak = Math.max(peak, Math.abs(high[i]!));
    let e = 0;
    for (let i = s - around; i < s + w + around; i++) e += high[i]! ** 2;
    if (peak > 4 * Math.sqrt(e / (w + 2 * around))) pulses++;
  }
  const kw = Math.round(0.02 * rate);
  let k = 0;
  let kn = 0;
  for (let s = 0; s + kw <= high.length; s += kw) {
    let m2 = 0;
    let m4 = 0;
    for (let i = s; i < s + kw; i++) {
      m2 += high[i]! ** 2;
      m4 += high[i]! ** 4;
    }
    if (m2 > 0) {
      k += m4 / kw / (m2 / kw) ** 2;
      kn++;
    }
  }
  // The onset: from a tenth to the loudest of its 1 ms loudness in the first 100 ms.
  const ms = Math.round(0.001 * rate);
  const fine: number[] = [];
  for (let s = 0; s + ms <= Math.min(mono.length, Math.round(0.2 * rate)); s += ms) {
    let e = 0;
    for (let i = s; i < s + ms; i++) e += mono[i]! ** 2;
    fine.push(Math.sqrt(e / ms));
  }
  const top = Math.max(...fine);
  const first = fine.findIndex((v) => v > top * 0.1);
  const peakAt = fine.indexOf(top);
  return {
    pulses: Math.round(pulses / (seconds + 0.1)),
    spiky: Math.round((10 * k) / Math.max(1, kn)) / 10,
    highs: Math.round((100 * eHigh) / (eAll || 1)),
    onsetMs: Math.max(0, peakAt - first),
  };
}

/**
 * A steady sound's make as the reference recordings' were measured (the owner's lava, 2026-12-06): its texture
 * (steadyTexture) and its bursts, the 20 ms loudness peaks standing 6 dB over the second round them (how many a
 * second, how far over on average).
 */
export function bursty(left: Float32Array, right: Float32Array, rate: number) {
  const t = steadyTexture(left, right, rate);
  const w = Math.round(rate * 0.02);
  const env: number[] = [];
  for (let s = 0; s + w <= left.length; s += w) {
    let e = 0;
    for (let i = s; i < s + w; i++) e += (left[i]! ** 2 + right[i]! ** 2) / 2;
    env.push(10 * Math.log10(e / w + 1e-12));
  }
  const over: number[] = [];
  for (let k = 25; k < env.length - 25; k++) {
    const med = env.slice(k - 25, k + 25).sort((a, b) => a - b)[25]!;
    if (env[k]! > med + 6 && env[k]! >= env[k - 1]! && env[k]! > env[k + 1]!) over.push(env[k]! - med);
  }
  const seconds = left.length / rate;
  return {
    centroid: Math.round(t.centroid),
    kurtosis: Math.round(t.kurtosis * 10) / 10,
    crackle: Math.round(t.crackle * 10) / 10,
    grain: Math.round(t.grain * 10) / 10,
    lr: Math.round(t.lr * 100) / 100,
    bursts: Math.round((over.length / seconds) * 100) / 100,
    over: over.length ? Math.round((over.reduce((a, b) => a + b, 0) / over.length) * 10) / 10 : 0,
    thirds: t.thirds.map((v) => Math.round(v)),
  };
}

/** A ground texture (ground.ts textureOf) as the mixer plays it at level 1, measured as bursty does, over 24 s. */
export async function groundTextureCheck(id: TextureId, seed: number, params: Record<string, number> = {}) {
  const { Kit } = await import('../lib/ambience/kit.ts');
  const { startBed } = await import('../lib/ambience/voices.ts');
  const { textureOf } = await import('../lib/ambience/ground.ts');
  const rate = 44100;
  const ctx = new OfflineAudioContext(2, rate * 26, rate);
  const echo = ctx.createGain();
  echo.gain.value = 0;
  startBed(new Kit(ctx), 'texture', { dry: ctx.destination, echo }, 0, { texture: textureOf(id, seed) }).set(1, params, 0);
  const buffer = await ctx.startRendering();
  return bursty(buffer.getChannelData(0).subarray(rate * 2), buffer.getChannelData(1).subarray(rate * 2), rate);
}
