// The soundscape's shared parts (docs/SOUND_PLAN.md): the kit of buffers every voice draws on, made by code once per
// audio context (noise, drops, hailstones; a planet's own creatures' choruses, rendered once and kept a while), and
// the graph a voice is built of (its nodes, stopped and taken down together). The voices themselves: voices.ts
// (the weather's, the gate room's, thunder) and lifeVoices.ts (the planets' life).
import { seededRandom } from '@stargate/shared';
import { drops, hailstones, type HailSurface, impulseResponse, leafDrops, noise, outdoorImpulse } from './textures.ts';

/** The buffers every voice shares, made by code once per audio context (a few seconds each). */
export type BufferName = 'white' | 'pink' | 'brown' | 'patter' | 'plink' | 'ash' | 'leafDrops' | 'hailHard' | 'hailSoft' | 'hailLeaves' | 'hailWater';

const BUFFER_SALT: Record<BufferName, number> = { white: 1, pink: 2, brown: 3, patter: 4, plink: 5, ash: 7, leafDrops: 8, hailHard: 9, hailSoft: 10, hailLeaves: 11, hailWater: 12 };
/** Hail's textures' rate (Hz): nothing in them above about 10 kHz; half the work and memory of 48 kHz. */
const HAIL_RATE = 24000;
/** Each surface's hailstones (textures.ts hailstones): its buffer, and how many fall on it a second in one layer. */
export const HAIL: Record<HailSurface, { buffer: BufferName; perSecond: number }> = {
  hard: { buffer: 'hailHard', perSecond: 280 },
  soft: { buffer: 'hailSoft', perSecond: 240 },
  leaves: { buffer: 'hailLeaves', perSecond: 90 },
  water: { buffer: 'hailWater', perSecond: 100 },
};

/** How many of the planets' own rendered buffers the kit keeps (the last planets' choruses): the oldest go first. */
const RENDERED_KEPT = 24;

export class Kit {
  private readonly buffers = new Map<BufferName, AudioBuffer>();
  private readonly own = new Map<string, AudioBuffer>();
  constructor(readonly ctx: BaseAudioContext) {}

  /**
   * A buffer of a planet's own (a species' chorus), rendered by `make` at `rate` the first time its `key` is asked for
   * and kept while it is among the last RENDERED_KEPT asked for.
   */
  rendered(key: string, rate: number, make: () => Float32Array[]): AudioBuffer {
    let buffer = this.own.get(key);
    if (buffer) {
      this.own.delete(key);
      this.own.set(key, buffer);
      return buffer;
    }
    const channels = make();
    buffer = this.ctx.createBuffer(channels.length, channels[0]!.length, rate);
    channels.forEach((samples, k) => buffer!.copyToChannel(samples as Float32Array<ArrayBuffer>, k));
    this.own.set(key, buffer);
    if (this.own.size > RENDERED_KEPT) this.own.delete(this.own.keys().next().value!);
    return buffer;
  }

  buffer(name: BufferName): AudioBuffer {
    let buffer = this.buffers.get(name);
    if (!buffer) {
      const rate = this.ctx.sampleRate;
      const random = seededRandom(0x5a17, BUFFER_SALT[name]);
      const surface = (Object.keys(HAIL) as HailSurface[]).find((k) => HAIL[k].buffer === name);
      const at = surface ? HAIL_RATE : rate;
      const channels: Float32Array[] = surface
        ? hailstones(surface, HAIL_RATE, 5, HAIL[surface].perSecond, random)
        : [
            name === 'white' || name === 'pink' || name === 'brown'
              ? noise(name, Math.round(rate * 4), random)
              : name === 'leafDrops'
                ? leafDrops(rate, 4, 5, random)
                : drops(name as 'patter' | 'plink' | 'ash', rate, 4, name === 'patter' ? 260 : name === 'plink' ? 40 : 30, random),
          ];
      buffer = this.ctx.createBuffer(channels.length, channels[0]!.length, at);
      channels.forEach((samples, k) => buffer!.copyToChannel(samples as Float32Array<ArrayBuffer>, k));
      this.buffers.set(name, buffer);
    }
    return buffer;
  }

  /** A place's echo (score: world.space): a stereo impulse made from its length and brightness. */
  impulse(decay: number, brightness: number, seed: number, predelay?: number): AudioBuffer {
    return this.stereo(impulseResponse(this.ctx.sampleRate, decay, brightness, seededRandom(seed, 227), predelay));
  }

  /** A thunder's roll off the land and the cloud base: each octave dying at its own pace, the highs first (textures.ts outdoorImpulse). */
  rollImpulse(decay: number, knee: number, seed: number, predelay: number, swell: number): AudioBuffer {
    return this.stereo(outdoorImpulse(this.ctx.sampleRate, decay, knee, seededRandom(seed, 227), predelay, swell));
  }

  private stereo([l, r]: [Float32Array, Float32Array]): AudioBuffer {
    const buffer = this.ctx.createBuffer(2, l.length, this.ctx.sampleRate);
    buffer.copyToChannel(l as Float32Array<ArrayBuffer>, 0);
    buffer.copyToChannel(r as Float32Array<ArrayBuffer>, 1);
    return buffer;
  }
}

/** Where a voice plays into: the dry mix, the place's echo, and (in the open air) the long echo off the land and the cloud base that rolls a thunder on. */
export type Outs = { dry: AudioNode; echo: AudioNode; roll?: AudioNode };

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

/** A graph's parts: made here, all stopped and disconnected together. */
export class Graph {
  private readonly sources: AudioScheduledSourceNode[] = [];
  private readonly nodes: AudioNode[] = [];
  constructor(readonly ctx: BaseAudioContext, readonly kit: Kit) {}

  gain(value = 0): GainNode {
    const node = this.ctx.createGain();
    node.gain.value = value;
    this.nodes.push(node);
    return node;
  }

  filter(type: BiquadFilterType, frequency: number, q = 0.7071): BiquadFilterNode {
    const node = this.ctx.createBiquadFilter();
    node.type = type;
    node.frequency.value = frequency;
    node.Q.value = q;
    this.nodes.push(node);
    return node;
  }

  panner(pan: number): StereoPannerNode {
    const node = this.ctx.createStereoPanner();
    node.pan.value = pan;
    this.nodes.push(node);
    return node;
  }

  /** A buffer of its own played once, from its start, at `at`. */
  once(buffer: AudioBuffer, at: number): AudioBufferSourceNode {
    const source = this.ctx.createBufferSource();
    source.buffer = buffer;
    source.start(at);
    this.sources.push(source);
    return source;
  }

  /** A buffer of a planet's own (Kit.rendered) looped from a random point, started at `at`. */
  play(buffer: AudioBuffer, at: number, rate = 1): AudioBufferSourceNode {
    const source = this.ctx.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    source.playbackRate.value = rate;
    source.start(at, Math.random() * buffer.duration);
    this.sources.push(source);
    return source;
  }

  /** A buffer played (looped, from a random point), started at `at`. */
  loop(name: BufferName, at: number, rate = 1, loop = true): AudioBufferSourceNode {
    const source = this.ctx.createBufferSource();
    source.buffer = this.kit.buffer(name);
    source.loop = loop;
    source.playbackRate.value = rate;
    source.start(at, loop ? Math.random() * source.buffer.duration : 0);
    this.sources.push(source);
    return source;
  }

  /**
   * A slow random wander, -depth to +depth about 0, into a parameter (added to what it is set to): brown noise played
   * `slow` times its speed (0.004: changes over a quarter of a second; 0.05: a flutter of a few hertz).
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

  /** Stops every source at `at`; takes every node down once the last has ended. */
  stop(at: number): void {
    let left = this.sources.length;
    const down = () => {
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

/** a -> b -> c... */
export function chain(...nodes: AudioNode[]): void {
  for (let i = 0; i < nodes.length - 1; i++) nodes[i]!.connect(nodes[i + 1]!);
}

export const to = (param: AudioParam, value: number, at: number, glide = GLIDE) => param.setTargetAtTime(value, at, glide / 3);
export const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
