// Development helper (the sound tuner's, not built): the thunder model measured as a recording is, to tune it against
// one (lib/ambience/thunder.ts THUNDER_TUNING was matched this way to a close strike the owner chose, 2026-12-05).
// From the blast (the first 10 ms within 10 dB of the loudest): the crackle before it, the blast (0.27 s), the next
// 0.6 s, the roar (to 4.2 s), the tail; each part's loudness against the blast's, overall and in five bands; and how
// alike the two sides are. In the browser (OfflineAudioContext); run it from the console:
//   const c = await import('/src/tuner/thunderCompare.ts'); await c.compare({ spread: 0.8 }, [0.4, 1]);
// And the thunder in the game's own mix, over a heavy rain: await c.mixCheck([0.3, 1, 3, 8, 15]).
import { thunderOf } from '../lib/ambience/score.ts';
import { AmbienceEngine, planetPlace } from '../lib/ambience/engine.ts';
import { ATMOSPHERE_PRESETS, deriveEnvironment, seededRandom, type Environment, type WeatherKind } from '@stargate/shared';
import { impulseResponse } from '../lib/ambience/textures.ts';
import { THUNDER_RATE, THUNDER_TUNING, renderThunder, type ThunderTuning } from '../lib/ambience/thunder.ts';

/** The samples with the thunder's echo added as the voice adds it (a convolver: the land's and the cloud base's). */
export async function withEcho([left, right]: [Float32Array, Float32Array], rate: number, tuning: ThunderTuning): Promise<[Float32Array, Float32Array]> {
  if (tuning.echo <= 0) return [left, right];
  const tail = Math.round(tuning.echoDecay * rate);
  const ctx = new OfflineAudioContext(2, left.length + tail, rate);
  const buffer = ctx.createBuffer(2, left.length, rate);
  buffer.copyToChannel(left as Float32Array<ArrayBuffer>, 0);
  buffer.copyToChannel(right as Float32Array<ArrayBuffer>, 1);
  const [l, r] = impulseResponse(rate, tuning.echoDecay, tuning.echoBrightness, seededRandom(7, 1));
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
 * default volume), rendered offline: a forest planet under `weather`, then a strike at each distance (km) 5 s in.
 * Rendered three times: the whole, the beds alone (the thunder's track muted: their dip under it), the thunder alone.
 * Each: the loudness before it, over the thunder's first second, the next three and the next four (dB of full scale,
 * RMS), and the whole's peak; then the same under 150 Hz (a far thunder is heard by its lows under the rain's hiss).
 */
export async function mixCheck(distances = [0.3, 1, 3, 8, 15], weather: WeatherKind = 'rain'): Promise<Record<string, string>> {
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
    engine.play({ id: 'mix', at: now + 5000, voice: 'thunder', pan: 0.2, thunder: thunderOf(seed, 7 + Math.round(d * 10), d, 343) });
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
