// The soundscape's shared parts (docs/SOUND_PLAN.md): the kit of buffers every voice draws on, made by code once per
// audio context (render.ts, in a worker: they come a moment after they are asked for; noise, drops, hailstones; a
// planet's own creatures' choruses, rendered once and kept a while), and the graph a voice is built of (its nodes,
// stopped and taken down together; its parts built only while they are heard). The voices themselves: voices.ts (the
// weather's, the gate room's, thunder), lifeVoices.ts (the planets' life), groundVoices.ts (the water and the ground).
import { HAIL, type BufferName, type Job, type Rendered } from './render.ts';
import { inPlace, type Renderer } from './renderer.ts';
export { HAIL, type BufferName };

/** How many of the planets' own rendered buffers the kit keeps (the last planets' choruses): the oldest go first. */
const RENDERED_KEPT = 24;
/** And how many of the creatures' phrases (a second or three each), and of the plants' loops (4 to 5 MB each: a planet or two's). */
const SONGS_KEPT = 64;
const PLANTS_KEPT = 8;
/** And of the characters' sounds (a strip of takes each, a few hundred kB: a planet's grounds and what is done on them). */
const FOLEY_KEPT = 48;

type Use = (buffer: AudioBuffer) => void;

/** A render's channels as a buffer of the context's. */
export function bufferOf(ctx: BaseAudioContext, { channels, rate }: Rendered): AudioBuffer {
  const buffer = ctx.createBuffer(channels.length, channels[0]!.length, rate);
  channels.forEach((samples, k) => buffer.copyToChannel(samples as Float32Array<ArrayBuffer>, k));
  return buffer;
}

export class Kit {
  private readonly buffers = new Map<string, AudioBuffer>();
  private readonly own = new Map<string, AudioBuffer>();
  private readonly songs = new Map<string, AudioBuffer>();
  private readonly plants = new Map<string, AudioBuffer>();
  private readonly foley = new Map<string, AudioBuffer>();
  /** Being rendered: who waits for each. */
  private readonly asked = new Map<string, Use[]>();
  constructor(readonly ctx: BaseAudioContext, readonly renderer: Renderer = inPlace) {}

  private ask(key: string, job: Job, use: Use, keep: (buffer: AudioBuffer) => void) {
    const waiting = this.asked.get(key);
    if (waiting) {
      waiting.push(use);
      return;
    }
    const uses = [use];
    this.asked.set(key, uses);
    this.renderer.run(job, (out) => {
      this.asked.delete(key);
      const buffer = bufferOf(this.ctx, out);
      keep(buffer);
      for (const each of uses) each(buffer);
    });
  }

  /**
   * A buffer of a planet's own (a species' chorus), rendered by `job` the first time its `key` is asked for and kept
   * while it is among the last RENDERED_KEPT asked for; given to `use` (at once when it is there).
   */
  rendered(key: string, job: Job, use: Use): void {
    const [kept, most] = job.kind === 'song' ? [this.songs, SONGS_KEPT] : job.kind === 'plant' ? [this.plants, PLANTS_KEPT] : job.kind === 'foley' ? [this.foley, FOLEY_KEPT] : [this.own, RENDERED_KEPT];
    const buffer = kept.get(key);
    if (buffer) {
      kept.delete(key);
      kept.set(key, buffer);
      return use(buffer);
    }
    this.ask(key, job, use, (made) => {
      kept.set(key, made);
      if (kept.size > most) kept.delete(kept.keys().next().value!);
    });
  }

  /** A buffer every voice shares, given to `use` (at once when it is there). */
  shared(name: BufferName, use: Use = () => {}): void {
    const buffer = this.buffers.get(name);
    if (buffer) return use(buffer);
    this.ask(name, { kind: 'shared', name, rate: this.ctx.sampleRate }, use, (made) => this.buffers.set(name, made));
  }

  /** What a job makes, kept by no one: a thunder, a place's echo. */
  once(job: Job, use: (out: Rendered, buffer: AudioBuffer) => void): void {
    this.renderer.run(job, (out) => use(out, bufferOf(this.ctx, out)));
  }
}

/** Where a voice plays into: the dry mix, the place's echo, and (in the open air) the long echo off the land and the cloud base that rolls a thunder on. */
export type Outs = { dry: AudioNode; echo: AudioNode; roll?: AudioNode; /** A violent storm's way, through the limiter. */ storm?: () => AudioNode };

export interface BedPlayer {
  /** Its level and figures from `at` (audio time, s), reached smoothly. */
  set(level: number, params: Record<string, number>, at: number): void;
  /** Stops it at `at` and takes it down then. */
  stop(at: number): void;
}

/**
 * Each voice is balanced to about -14 dB RMS at level 1 (measured by rendering it offline in the browser), so the
 * score's levels mean the same loudness whatever the voice. The time a bed takes to follow a change (s): smooth over
 * the mixer's second.
 */
export const GLIDE = 0.6;

/**
 * A parameter worked out once every 128 samples (3 ms) instead of at every sample: a filter's coefficients are most of
 * its cost when it moves, and what moves them takes tenths of a second (Firefox always works them out so).
 */
export function byBlock<T extends AudioParam>(param: T): T {
  if ('automationRate' in param) param.automationRate = 'k-rate';
  return param;
}

/** A peak rounded off: itself up to 0.5, then easing to 0.9 at most. */
export const roundOff = (v: number) => (Math.abs(v) <= 0.5 ? v : Math.sign(v) * (0.5 + 0.4 * Math.tanh((Math.abs(v) - 0.5) / 0.4)));
/** The same as a shaper's curve, for peaks of up to `ROUND_FROM`. */
const ROUND_FROM = 4;
const ROUND_CURVE = Float32Array.from({ length: 4097 }, (_, i) => roundOff(ROUND_FROM * (i / 2048 - 1)));

/** A storm's last peaks, past the limiter: as they are up to 0.75 of full scale, then eased under it, so nothing ever clips. (A shaper's curve, for what comes in halved.) */
export const CEILING_CURVE = Float32Array.from({ length: 4097 }, (_, i) => {
  const v = 2 * (i / 2048 - 1);
  return Math.abs(v) <= 0.75 ? v : Math.sign(v) * (0.75 + 0.23 * Math.tanh((Math.abs(v) - 0.75) / 0.23));
});

/** A graph's parts: made here, all stopped and disconnected together. */
export class Graph {
  private readonly sources: AudioScheduledSourceNode[] = [];
  private readonly nodes: AudioNode[] = [];
  private readonly parts: Part<unknown>[] = [];
  private readonly fed: [AudioNode, AudioNode][] = [];
  private waiting = 0;
  private stopped = false;
  /** Called when the last buffer it waited for has come. */
  onReady: (() => void) | null = null;
  constructor(readonly ctx: BaseAudioContext, readonly kit: Kit) {}

  /** Whether every buffer it plays is there (the worker's come a moment after they are asked for). */
  get ready(): boolean {
    return this.waiting === 0;
  }

  private wait(ask: (use: Use) => void, use: Use) {
    this.waiting++;
    let late = false;
    ask((buffer) => {
      this.waiting--;
      if (this.stopped) return;
      use(buffer);
      if (late && this.waiting === 0) this.onReady?.();
    });
    late = true;
  }

  gain(value = 0): GainNode {
    const node = this.ctx.createGain();
    node.gain.value = value;
    this.nodes.push(node);
    return node;
  }

  /** A filter; `fine`: one that glides fast (a hit's chirp), worked out at every sample. */
  filter(type: BiquadFilterType, frequency: number, q = 0.7071, fine = false): BiquadFilterNode {
    const node = this.ctx.createBiquadFilter();
    node.type = type;
    node.frequency.value = frequency;
    node.Q.value = q;
    if (!fine) for (const param of [node.frequency, node.Q]) byBlock(param);
    this.nodes.push(node);
    return node;
  }

  /** Between the two: peaks over half of full scale rounded off one by one, under it all as it is (roundOff). What cracks keeps its strength, where a limiter would pull down everything round each crack. */
  rounded(from: AudioNode, into: AudioNode): void {
    const shaper = this.ctx.createWaveShaper();
    shaper.curve = ROUND_CURVE;
    this.nodes.push(shaper);
    chain(from, this.gain(1 / ROUND_FROM), shaper, into);
  }

  panner(pan: number): StereoPannerNode {
    const node = this.ctx.createStereoPanner();
    node.pan.value = pan;
    this.nodes.push(node);
    return node;
  }

  /** Feeds a node of this graph from a source of the voice's that outlives it: let go of when this is taken down. */
  feed(from: AudioNode, into: AudioNode): void {
    from.connect(into);
    this.fed.push([from, into]);
  }

  /** A part of the voice built only while it is heard (Part). */
  part<T>(build: (g: Graph, at: number) => T): Part<T> {
    const part = new Part(this, build);
    this.parts.push(part);
    return part;
  }

  /** A buffer of its own played once, from its start, at `at` (from where it would be by now, if that has passed). */
  once(buffer: AudioBuffer, at: number): AudioBufferSourceNode {
    const source = this.ctx.createBufferSource();
    source.buffer = buffer;
    const late = this.ctx.currentTime - at;
    if (late > 0) source.start(this.ctx.currentTime, late);
    else source.start(at);
    this.sources.push(source);
    return source;
  }

  /** A part of a buffer (from `offset`, `seconds` of it) played once at `at`, at `rate`. */
  slice(buffer: AudioBuffer, at: number, offset: number, seconds: number, rate: number): AudioBufferSourceNode {
    const source = this.ctx.createBufferSource();
    source.buffer = buffer;
    source.playbackRate.value = rate;
    source.start(at, offset, seconds);
    this.sources.push(source);
    return source;
  }

  /** A planet's own buffer (Kit.rendered) played once at `at` and `pace`, when it comes (from where it would be by then); `then`, once it is there. */
  made(key: string, job: Job, at: number, pace: number, then: () => void): GainNode {
    const out = this.gain(1);
    this.wait(
      (use) => this.kit.rendered(key, job, use),
      (buffer) => {
        const source = this.once(buffer, at);
        source.playbackRate.value = pace;
        source.connect(out);
        then();
      },
    );
    return out;
  }

  /** A buffer looped from a random point, started at `at` (or when it comes). */
  private looped(ask: (use: Use) => void, at: number, rate: number): AudioBufferSourceNode {
    const source = this.ctx.createBufferSource();
    source.loop = true;
    source.playbackRate.value = rate;
    this.nodes.push(source);
    this.wait(ask, (buffer) => {
      source.buffer = buffer;
      source.start(Math.max(at, this.ctx.currentTime), Math.random() * buffer.duration);
      this.sources.push(source);
    });
    return source;
  }

  /** A buffer of a planet's own (Kit.rendered) looped. */
  play(key: string, job: Job, at: number, rate = 1): AudioBufferSourceNode {
    return this.looped((use) => this.kit.rendered(key, job, use), at, rate);
  }

  /** A shared buffer looped. */
  loop(name: BufferName, at: number, rate = 1): AudioBufferSourceNode {
    return this.looped((use) => this.kit.shared(name, use), at, rate);
  }

  /**
   * A slow random wander, -depth to +depth about 0, into a parameter (added to what it is set to):
   * brown noise played `slow` times its speed (0.004: changes over a quarter of a second; 0.05: a flutter of a few
   * hertz). (Not written ahead as value curves, which cost far less: some lengths hang Firefox's sound for good.)
   */
  wander(param: AudioParam, slow: number, depth: number, at: number): GainNode {
    const amount = this.gain(depth);
    this.loop('brown', at, slow).connect(amount);
    amount.connect(param);
    return amount;
  }

  oscillator(type: OscillatorType, frequency: number, at: number): OscillatorNode {
    const node = this.ctx.createOscillator();
    node.type = type;
    node.frequency.value = frequency;
    node.start(at);
    this.sources.push(node);
    return node;
  }

  /** Whether it has sources of its own (a part fed from its voice's has none). */
  get sounding(): boolean {
    return this.sources.length > 0;
  }

  /** Stops every source at `at`; takes every node down once the last has ended (with them the parts they feed: not before, or they would be cut off as the voice fades). */
  stop(at: number): void {
    this.stopped = true;
    // (A part's buffer come as it fades must not set it again: what that built would never be taken down.)
    this.onReady = null;
    const fed = this.parts.filter((part) => !part.stop(at, true));
    let left = this.sources.length;
    const down = () => {
      for (const part of fed) part.stop(at);
      for (const [from, into] of this.fed) {
        try {
          from.disconnect(into);
        } catch {
          // The voice itself is down already.
        }
      }
      for (const node of [...this.sources, ...this.nodes]) node.disconnect();
    };
    if (left === 0) down();
    for (const source of this.sources) {
      source.onended = () => {
        if (--left === 0) down();
      };
      try {
        source.stop(at);
      } catch {
        // Already stopped.
      }
    }
  }
}

/** How long a part stays silent before it is taken down (s): its gain long gone (it glides there in under a second). */
const PART_LINGER = 4;

/**
 * A part of a voice (the needles' sough, a gale's whistles, the third layer of a downpour) built only while it is
 * heard: a branch at zero costs as much as one at full. `build` makes it, its gains at 0; the voice then sets it.
 */
export class Part<T> {
  private live: { graph: Graph; made: T } | null = null;
  private quiet: number | null = null;
  constructor(private readonly g: Graph, private readonly build: (g: Graph, at: number) => T) {}

  /** The part, to be set, if it is there: built when `heard`, taken down once it has not been for a while. */
  on(heard: boolean, at: number): T | null {
    if (heard) {
      this.quiet = null;
      if (!this.live) {
        const graph = new Graph(this.g.ctx, this.g.kit);
        this.live = { graph, made: this.build(graph, at) };
        // (Its buffers come later: the voice is set again then.)
        graph.onReady = () => this.g.onReady?.();
      }
      return this.live.graph.ready ? this.live.made : null;
    }
    if (!this.live) return null;
    this.quiet ??= at;
    if (at - this.quiet < PART_LINGER) return this.live.made;
    this.stop(at);
    return null;
  }

  /** Takes it down at `at`; `sounding`: only if it has sources of its own. Whether it did. */
  stop(at: number, sounding = false): boolean {
    if (sounding && this.live && !this.live.graph.sounding) return false;
    this.live?.graph.stop(at);
    this.live = null;
    this.quiet = null;
    return true;
  }
}

/** A voice that waits for its buffers: silent until they are all there, then set as it was last asked. */
export function held(g: Graph, player: BedPlayer): BedPlayer {
  let last: { level: number; params: Record<string, number> } | null = null;
  g.onReady = () => {
    if (last && g.ready) player.set(last.level, last.params, g.ctx.currentTime);
  };
  return {
    set(level, params, at) {
      last = { level, params };
      if (g.ready) player.set(level, params, at);
    },
    stop: (at) => player.stop(at),
  };
}

/** a -> b -> c... */
export function chain(...nodes: AudioNode[]): void {
  for (let i = 0; i < nodes.length - 1; i++) nodes[i]!.connect(nodes[i + 1]!);
}

/** What each parameter was last sent to: sent there again, it would only be worked out at every sample for nothing. */
const sent = new WeakMap<AudioParam, { value: number; glide: number }>();

export const to = (param: AudioParam, value: number, at: number, glide = GLIDE) => {
  const was = sent.get(param);
  if (was ? was.value === value && was.glide === glide : param.value === Math.fround(value)) return;
  sent.set(param, { value, glide });
  param.setTargetAtTime(value, at, glide / 3);
};
export const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
