// The sound bench (soundBenchMain.ts): what the soundscape costs, and whether a change of its code changes its sound
// (docs/SOUND_PLAN.md, phase 6). The game's own mixer (lib/ambience/engine.ts) on an offline audio context, ticked each
// second of its time as the game ticks it, in scenes made as heavy as each kind of world gets:
//   const b = await import('/src/tuner/soundBench.ts');
//   await b.costs();                        every scene: the audio thread's load (% of one core), the page's work, nodes, memory
//   await b.parts();                        what a filter, a gain, an echo... each cost in this browser
//   await b.compare(other, 'jungle storm'); the same scene by two versions of the code: what is left when one is taken from the other
// soundbench.html runs costs() in a browser of its own and posts them (scripts/bench/sound.mjs).
import { ATMOSPHERE_PRESETS, deriveEnvironment, skyClock, weatherAt, type Biome, type Environment, type GatePhase, type GateState, type Weather } from '@stargate/shared';
import { convolverScale } from '../lib/ambience/convolve.ts';
import { Graph, Kit, bufferOf } from '../lib/ambience/kit.ts';
import { runJob, type Job, type Rendered } from '../lib/ambience/render.ts';
import { pageRenderer } from '../lib/ambience/renderer.ts';
import { figuresOf } from '../lib/ambience/voices.ts';
import * as engine from '../lib/ambience/engine.ts';
import * as score from '../lib/ambience/score.ts';
import * as world from '../lib/ambience/world.ts';

/** A version of the soundscape's code: its mixer, its score, its worlds. */
export type Version = { engine: typeof engine; score: typeof score; world: typeof world };
export const NOW: Version = { engine, score, world };

type Scene = { biome: Biome; variant?: string; seed?: number; earth?: boolean; hour: number; weather: Partial<Weather>; ground?: { snow: number; wet: number; puddles: number }; farStorm?: number; gate?: GatePhase };
const DOWNPOUR: Partial<Weather> = { kind: 'storm', rain: 1, wind: 0.8, lightning: 1, temperature: 24 };
const WET = { snow: 0, wet: 1, puddles: 0.8 };

/** The scenes: a calm world, then the heaviest of each kind. */
export const SCENES: Record<string, Scene> = {
  'plains calm': { biome: 'plains', hour: 13, weather: { wind: 0.2, temperature: 20 } },
  'forest dawn': { biome: 'forest', variant: 'spring', seed: 46, hour: 6, weather: { wind: 0.25, temperature: 16 } },
  'jungle night': { biome: 'jungle', seed: 46, hour: 22, weather: { wind: 0.2, temperature: 26 } },
  'jungle storm': { biome: 'jungle', hour: 6, weather: DOWNPOUR, ground: WET, farStorm: 1 },
  'forest hail': { biome: 'forest', variant: 'summer', hour: 16, weather: { ...DOWNPOUR, hail: 1, sleet: 0.3 }, ground: WET, farStorm: 1 },
  'cliffs storm': { biome: 'beach', variant: 'cliffs', hour: 18, weather: DOWNPOUR, ground: WET, farStorm: 1 },
  'lava rain': { biome: 'volcanic', variant: 'lava', hour: 20, weather: { ...DOWNPOUR, ash: 0.6 }, farStorm: 1 },
  'jungle tempest': { biome: 'jungle', hour: 6, weather: { ...DOWNPOUR, wind: 0.95, power: 5 }, ground: WET, farStorm: 1 },
  'beach tempest': { biome: 'beach', hour: 23, weather: { kind: 'storm', rain: 0.9, wind: 0.84, lightning: 0.8, temperature: 25, power: 5 }, ground: WET, farStorm: 1 },
  'jungle storm x1': { biome: 'jungle', hour: 6, weather: { ...DOWNPOUR, wind: 0.95, power: 1 }, ground: WET, farStorm: 1 },
  'forest gale': { biome: 'forest', variant: 'mixed', hour: 13, weather: { wind: 1, temperature: 16 } },
  'floaters wind': { biome: 'floaters', hour: 21, weather: { wind: 0.6, temperature: 20 } },
  'reef rain': { biome: 'undersea', variant: 'coral', hour: 12, weather: DOWNPOUR },
  'magma cave': { biome: 'cavern', variant: 'magma', hour: 12, weather: DOWNPOUR },
  'moulin': { biome: 'icecave', variant: 'moulin', hour: 12, weather: { ...DOWNPOUR, temperature: 1 } },
  'gate room': { biome: 'plains', earth: true, hour: 12, weather: {} },
};

const START = 1_800_000_000_000;

function placeOf(version: Version, scene: Scene, now: () => number) {
  const seed = scene.seed ?? 4242;
  const env = { ...deriveEnvironment(seed), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, biome: scene.biome, ...(scene.variant ? { variant: scene.variant } : {}) } as Environment;
  const moment = START + ((((scene.hour - skyClock(env, seed, START).hour) / 24) % 1) + 1) % 1 * env.day.minutes * 60_000;
  const calm = weatherAt(env, seed, moment, 'clear');
  const weather: Weather = { ...calm, snow: 0, sleet: 0, hail: 0, ash: 0, dust: 0, fog: 0, eclipse: 0, front: null, liquid: 'water', ...scene.weather };
  const sound = version.world.soundWorld(env, seed, scene.earth ?? false);
  return {
    key: 'bench',
    now,
    at: (t: number) => ({ world: sound, env, conditions: version.score.conditionsAt(sound, env, t, moment, { weather, ...(scene.ground ? { ground: scene.ground } : {}), farStorm: scene.farStorm ?? 0 }) }),
  };
}

/** The offline context as the mixer takes a live one: running, at `time` (s). Counts the nodes made and the buffers' bytes. */
function live(ctx: OfflineAudioContext, time: () => number, made: Map<string, number>) {
  return new Proxy(ctx, {
    get(target, key) {
      if (key === 'state') return 'running';
      if (key === 'currentTime') return time();
      const value: unknown = Reflect.get(target, key, target);
      if (typeof value !== 'function') return value;
      return (...args: unknown[]) => {
        const name = String(key);
        const result: unknown = (value as (...a: unknown[]) => unknown).apply(target, args);
        if (name.startsWith('create')) made.set(name.slice(6), (made.get(name.slice(6)) ?? 0) + 1);
        // What a delay line holds: its longest, each side its own.
        if (name === 'createDelay') made.set('delayMB', (made.get('delayMB') ?? 0) + (2 * 4 * target.sampleRate * Number(args[0] ?? 1)) / 2 ** 20);
        if (name === 'createBuffer') made.set('bufferMB', (made.get('bufferMB') ?? 0) + (4 * Number(args[0]) * Number(args[1])) / 2 ** 20);
        return result;
      };
    },
  }) as unknown as BaseAudioContext;
}

const gateOf = (phase: GatePhase, since: number): GateState => ({
  planetId: 1, phase, direction: 'outbound', since, until: null, timeoutAt: null, dialed: [], chevrons: 7, litAt: null, peer: null,
  ring: { from: 0, to: 0, startedAt: 0, durationMs: 0 }, iris: null, queued: [], auto: false, autoAt: null, aborting: false,
});

export type Render = { buffer: AudioBuffer; audioMs: number; firstMs: number; ticksMs: number[]; made: Record<string, number> };

/**
 * A scene rendered by a version of the mixer, `seconds` long. `steady`: every loop from the same point (Math.random
 * held), for two versions to be taken from each other. Where the browser can pause an offline context (not Firefox)
 * the mixer ticks at its moments; else all its ticks are scheduled ahead.
 */
export async function render(name: string, seconds = 30, version: Version = NOW, steady = false): Promise<Render> {
  const scene = SCENES[name];
  if (!scene) throw new Error(`no scene ${name}`);
  const rate = 48000;
  const ctx = new OfflineAudioContext(2, rate * seconds, rate);
  const made = new Map<string, number>();
  let time = 0;
  const random = Math.random;
  if (steady) Math.random = () => 0.37;
  const ticksMs: number[] = [];
  try {
    const mixer = new version.engine.AmbienceEngine(live(ctx, () => time, made), ctx.destination, { every: () => () => {}, after: () => {} });
    mixer.setVolume(1);
    const t0 = performance.now();
    mixer.setPlace(placeOf(version, scene, () => START + time * 1000));
    const firstMs = performance.now() - t0;
    if (scene.gate) mixer.setGate(gateOf(scene.gate, START), false);
    const tick = (at: number) => {
      time = at;
      const t = performance.now();
      mixer.tick();
      ticksMs.push(performance.now() - t);
    };
    let paused = 0;
    if ('suspend' in OfflineAudioContext.prototype) {
      for (let s = 1; s < seconds; s++) {
        void ctx.suspend(s).then(() => {
          const t = performance.now();
          tick(s);
          paused += performance.now() - t;
          void ctx.resume();
        });
      }
    } else {
      for (let s = 1; s < seconds; s++) tick(s);
    }
    const t1 = performance.now();
    const buffer = await ctx.startRendering();
    const audioMs = performance.now() - t1 - paused;
    return { buffer, audioMs, firstMs, ticksMs, made: Object.fromEntries([...made].map(([k, v]) => [k, Math.round(v * 10) / 10])) };
  } finally {
    Math.random = random;
  }
}

const round = (v: number, k = 10) => Math.round(v * k) / k;

/** Each scene's cost: the best of `runs`. */
export async function costs(names = Object.keys(SCENES), version: Version = NOW, seconds = 30, runs = 3) {
  const out: Record<string, { core: number; first: number; worstTick: number; meanTick: number; nodes: number; delayMB: number; bufferMB: number }> = {};
  for (const name of names) {
    let best: Render | null = null;
    for (let i = 0; i < runs; i++) {
      const r = await render(name, seconds, version);
      if (!best || r.audioMs < best.audioMs) best = r;
    }
    const { delayMB = 0, bufferMB = 0, ...nodes } = best!.made;
    out[name] = {
      core: round((best!.audioMs / (seconds * 1000)) * 100, 100),
      first: round(best!.firstMs),
      worstTick: round(Math.max(...best!.ticksMs)),
      meanTick: round(best!.ticksMs.reduce((a, b) => a + b, 0) / best!.ticksMs.length, 100),
      nodes: Object.values(nodes).reduce((a, b) => a + b, 0),
      delayMB: round(delayMB),
      bufferMB: round(bufferMB),
    };
  }
  return out;
}

/** Two renders' difference: each one's loudness (dB), and what is left when one is taken from the other, against it (dB; -Infinity: the same). */
export function residual(a: AudioBuffer, b: AudioBuffer) {
  let ea = 0, eb = 0, ed = 0, peak = 0;
  for (let c = 0; c < 2; c++) {
    const x = a.getChannelData(c), y = b.getChannelData(c);
    for (let i = 0; i < x.length; i++) {
      const d = x[i]! - y[i]!;
      ea += x[i]! ** 2;
      eb += y[i]! ** 2;
      ed += d * d;
      peak = Math.max(peak, Math.abs(d));
    }
  }
  const db = (e: number) => round(10 * Math.log10(e / (2 * a.length)), 100);
  return { before: db(ea), after: db(eb), left: round(10 * Math.log10(ed / ea)), peak: round(20 * Math.log10(peak)) };
}

export async function compare(other: Version, name: string, seconds = 20) {
  return residual((await render(name, seconds, other, true)).buffer, (await render(name, seconds, NOW, true)).buffer);
}

/** What the graph's parts cost in this browser (% of one core each): what an optimisation is worth, before making it. */
export async function parts(seconds = 10): Promise<Record<string, number>> {
  const run = async (build: (g: Graph, out: AudioNode) => void, n = 20) => {
    let best = Infinity;
    for (let r = 0; r < 3; r++) {
      const ctx = new OfflineAudioContext(2, 48000 * seconds, 48000);
      const kit = new Kit(ctx);
      for (const name of ['pink', 'brown'] as const) kit.shared(name);
      const sink = ctx.createGain();
      sink.connect(ctx.destination);
      for (let i = 0; i < n; i++) build(new Graph(ctx, kit), sink);
      const t = performance.now();
      await ctx.startRendering();
      best = Math.min(best, performance.now() - t);
    }
    return (best / n / (seconds * 1000)) * 100;
  };
  const loop = await run((g, out) => g.loop('pink', 0).connect(out));
  const via = async (make: (g: Graph) => AudioNode, n = 20) =>
    (await run((g, out) => {
      const node = make(g);
      g.loop('pink', 0).connect(node);
      node.connect(out);
    }, n)) - loop;
  const moved = (param: AudioParam, from: number, step: number) => {
    for (let t = 0; t < seconds; t++) param.setTargetAtTime(from + step * t, t, 0.2);
  };
  const echo = (decay: number) => via((g) => { const node = g.ctx.createConvolver(); g.kit.once({ kind: 'echo', rate: 48000, decay, brightness: 0.5, seed: 1, salt: 227 }, (_, buffer) => (node.buffer = buffer)); return node; }, 4);
  const out: Record<string, number> = {
    loop,
    'loop at 0.97': await run((g, o) => g.loop('pink', 0, 0.97).connect(o)),
    'loop at 0.004': await run((g, o) => g.loop('brown', 0, 0.004).connect(o)),
    'loop of 24 kHz': await run((g, o) => g.loop('hailHard', 0).connect(o), 6),
    oscillator: await run((g, o) => g.oscillator('sine', 300, 0).connect(o)),
    gain: await via((g) => g.gain(0.5)),
    'gain moved': await via((g) => { const x = g.gain(0.5); moved(x.gain, 0.5, 0.01); return x; }),
    'gain wandering': await via((g) => { const x = g.gain(0.5); g.wander(x.gain, 0.004, 0.1, 0); return x; }),
    filter: await via((g) => g.filter('bandpass', 500, 1)),
    'filter set the same': await via((g) => { const x = g.filter('bandpass', 500, 1, true); moved(x.frequency, 500, 0); return x; }),
    'filter moved': await via((g) => { const x = g.filter('bandpass', 500, 1, true); moved(x.frequency, 500, 1); return x; }),
    'filter moved, by block': await via((g) => { const x = g.filter('bandpass', 500, 1); moved(x.frequency, 500, 1); return x; }),
    'filter wandering': await via((g) => { const x = g.filter('bandpass', 500, 1, true); g.wander(x.frequency, 0.004, 100, 0); return x; }),
    'filter wandering, by block': await via((g) => { const x = g.filter('bandpass', 500, 1); g.wander(x.frequency, 0.004, 100, 0); return x; }),
    panner: await via((g) => g.panner(0.3)),
    'panner moved': await via((g) => { const x = g.panner(0.3); moved(x.pan, 0.3, 0.01); return x; }),
    'echo 0.8 s': await echo(0.8),
    'echo 2.2 s': await echo(2.2),
    'echo 3.5 s': await echo(3.5),
    limiter: await via((g) => g.ctx.createDynamicsCompressor(), 4),
    'delay, silent': await run((g, o) => { const x = g.ctx.createDelay(20); x.delayTime.value = 15; g.gain(1).connect(x); x.connect(o); }),
  };
  out["the convolver's scale"] = await convolverCheck();
  return Object.fromEntries(Object.entries(out).map(([k, v]) => [k, round(v, 10000)]));
}

/** The factor this browser's ConvolverNode puts on an impulse response, against the one worked out ahead (convolve.ts convolverScale): 1 if alike. */
export async function convolverCheck(rate = 48000): Promise<number> {
  const ctx = new OfflineAudioContext(2, 8192, rate);
  const sides = [1, 2].map((k) => Float32Array.from({ length: 4000 }, (_, i) => Math.sin(i * i * k * 0.001)));
  const node = ctx.createConvolver();
  node.buffer = bufferOf(ctx, { channels: sides, rate });
  const click = ctx.createBufferSource();
  click.buffer = bufferOf(ctx, { channels: [new Float32Array([1])], rate });
  click.connect(node).connect(ctx.destination);
  click.start();
  const heard = (await ctx.startRendering()).getChannelData(0);
  let along = 0, power = 0;
  for (let i = 0; i < 4000; i++) {
    along += heard[i]! * sides[0]![i]!;
    power += sides[0]![i]! ** 2;
  }
  return along / power / convolverScale(sides, rate);
}

/** A thunder made by the page's worker in this browser: how long it takes to come (ms, the worker's start with it), and whether it is the one made in place. */
export async function workerCheck(): Promise<{ ms: number; same: boolean; inWorker: boolean }> {
  const th = score.thunderOf(7, 3, 2, 343);
  const job: Job = { kind: 'thunder', bolt: th.bolt, speed: 343, rate: 24000, figures: figuresOf(th), crest: 12, width: 1, roll: { decay: 2, knee: 700, seed: 1, predelay: 0.15, swell: 0.35 } };
  const renderer = pageRenderer();
  const start = performance.now();
  const out = await new Promise<Rendered>((done) => renderer.run(job, done));
  const ms = Math.round(performance.now() - start);
  const here = runJob(job);
  const same = [...out.channels, ...out.roll!].every((side, k) => side.every((v, i) => v === [...here.channels, ...here.roll!][k]![i]));
  return { ms, same, inWorker: renderer.work?.onPage === 0 };
}

const OCTAVES = [[20, 60], [60, 120], [120, 250], [250, 500], [500, 1000], [1000, 2000], [2000, 4000], [4000, 8000], [8000, 16000]] as const;
/**
 * How loud a render is over time and in each octave (dB of full scale), a line every `every` s: its moment, its RMS, its peak, then the octaves from 40 Hz to 11 kHz. What the
 * storms were measured with against the owner's references (docs/SOUND_PLAN.md).
 */
export async function octaves(buffer: AudioBuffer, every = 2): Promise<string> {
  const ctx = new OfflineAudioContext(OCTAVES.length, buffer.length, buffer.sampleRate);
  const source = ctx.createBufferSource();
  source.buffer = buffer;
  const merge = ctx.createChannelMerger(OCTAVES.length);
  merge.connect(ctx.destination);
  OCTAVES.forEach(([low, high], i) => {
    let from: AudioNode = source;
    for (const [type, frequency] of [['highpass', low], ['lowpass', high], ['highpass', low], ['lowpass', high]] as const) {
      const filter = ctx.createBiquadFilter();
      filter.type = type;
      filter.frequency.value = frequency;
      from.connect(filter);
      from = filter;
    }
    const mono = ctx.createGain();
    mono.channelCount = 1;
    mono.channelCountMode = 'explicit';
    from.connect(mono);
    mono.connect(merge, 0, i);
  });
  source.start();
  const bands = await ctx.startRendering();
  const [left, right] = [buffer.getChannelData(0), buffer.getChannelData(1)];
  const n = Math.round(every * buffer.sampleRate);
  const power = (x: Float32Array, from: number) => x.subarray(from, from + n).reduce((a, v) => a + v * v, 0) / n;
  const dB = (v: number) => Math.round(10 * Math.log10(v + 1e-12));
  const lines: string[] = [];
  for (let at = 0; at + n <= buffer.length; at += n) {
    const peak = Math.max(...[left, right].map((x) => x.subarray(at, at + n).reduce((a, v) => Math.max(a, Math.abs(v)), 0)));
    lines.push([Math.round(at / buffer.sampleRate), dB((power(left, at) + power(right, at)) / 2), dB(peak * peak), '|', ...OCTAVES.map((_, i) => dB(power(bands.getChannelData(i), at)))].join(' '));
  }
  return lines.join('\n');
}

/** A scene with only some of its sounds: the beds and the one-off sounds that `bed` and `hit` let through. */
export async function only(name: string, seconds: number, bed: (b: score.Bed) => boolean, hit: (h: score.Hit) => boolean): Promise<AudioBuffer> {
  class Only extends engine.AmbienceEngine {
    override setPlace(place: engine.Place | null) {
      this.setByHand({ bed: (b) => (bed(b) ? 0 : -120), hit: (h) => (hit(h) ? 0 : -120), foley: () => 0, dip: 1, gateDip: 1 });
      super.setPlace(place);
    }
  }
  return (await render(name, seconds, { ...NOW, engine: { ...engine, AmbienceEngine: Only } })).buffer;
}
