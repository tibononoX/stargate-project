// The soundscape's voices (docs/SOUND_PLAN.md): each a small synthesiser on the browser's own Web Audio nodes. A bed
// plays until stopped and follows its level and figures by AudioParam automation (so between two of the mixer's
// updates it moves on the audio clock, with no JavaScript running); a hit plays once and takes itself down when done.
// What they play (levels, figures, thunder's rolls) is the score's (score.ts); their raw material, the kit's. Slow
// noise played very slowly into a parameter makes it wander (the leaves' flutter, the rain's unevenness): organic
// variation on the audio clock, at no cost to the page.
import { seededRandom } from '@stargate/shared';
import type { BedVoice, Hit, Thunder, Through } from './score.ts';
import { GALE } from './score.ts';
import { drops, hailstones, type HailSurface, impulseResponse, leafDrops, noise, outdoorImpulse } from './textures.ts';
import { THUNDER_RATE, THUNDER_TUNING, limitThunder, renderThunder, thunderEnvelope, thunderLoudness, type ThunderTuning } from './thunder.ts';

/** The buffers every voice shares, made by code once per audio context (a few seconds each). */
export type BufferName = 'white' | 'pink' | 'brown' | 'patter' | 'plink' | 'ash' | 'leafDrops' | 'hailHard' | 'hailSoft' | 'hailLeaves' | 'hailWater';

const BUFFER_SALT: Record<BufferName, number> = { white: 1, pink: 2, brown: 3, patter: 4, plink: 5, ash: 7, leafDrops: 8, hailHard: 9, hailSoft: 10, hailLeaves: 11, hailWater: 12 };
/** Hail's textures' rate (Hz): nothing in them above about 10 kHz; half the work and memory of 48 kHz. */
const HAIL_RATE = 24000;
/** Each surface's hailstones (textures.ts hailstones): its buffer, and how many fall on it a second in one layer. */
const HAIL: Record<HailSurface, { buffer: BufferName; perSecond: number }> = {
  hard: { buffer: 'hailHard', perSecond: 280 },
  soft: { buffer: 'hailSoft', perSecond: 240 },
  leaves: { buffer: 'hailLeaves', perSecond: 90 },
  water: { buffer: 'hailWater', perSecond: 100 },
};

export class Kit {
  private readonly buffers = new Map<BufferName, AudioBuffer>();
  constructor(readonly ctx: BaseAudioContext) {}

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
const GLIDE = 0.6;

/** A graph's parts: made here, all stopped and disconnected together. */
class Graph {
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
function chain(...nodes: AudioNode[]): void {
  for (let i = 0; i < nodes.length - 1; i++) nodes[i]!.connect(nodes[i + 1]!);
}

const to = (param: AudioParam, value: number, at: number, glide = GLIDE) => param.setTargetAtTime(value, at, glide / 3);
const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/**
 * The wind, from its speed (m/s, shared windAt: the weather's wind with its gusts):
 * - the air's own rush, its band rising and widening with the speed, wandering;
 * - what it blows through: the leaves' rustle (growing faster than the wind, fluttering), the needles' sough, the
 *   grass's swish;
 * - the trees upwind, a little farther and duller, hearing each gust 1.5 s before the near ones (`ahead`): a gust is
 *   heard coming from its side and sweeping past;
 * - over about 9 m/s, the whistle of edges and twigs: aeolian tones at 0.2 times the speed over their thickness
 *   (Strouhal), so they rise and fall with the gusts.
 */
function wind(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const rush = g.filter('bandpass', 300, 0.8);
  const rushGain = g.gain();
  chain(g.loop('brown', at), rush, rushGain, out);
  g.wander(rush.frequency, 0.004, 120, at);
  // The whole rush breathes a little too.
  g.wander(rushGain.gain, 0.003, 0.9, at);
  const a = g.loop('pink', at);
  const b = g.loop('pink', at, 0.97);
  // The near leaves, fluttering.
  const rustle = g.filter('bandpass', 4000, 0.6);
  const rustleGain = g.gain();
  chain(a, g.filter('highpass', 1800), rustle, rustleGain, g.panner(-0.15), out);
  const flutter = g.wander(rustleGain.gain, 0.05, 0, at);
  // The trees upwind, the gust there first.
  const farLeaves = g.filter('bandpass', 3200, 0.6);
  const farPan = g.panner(0);
  const farGain = g.gain();
  chain(b, g.filter('highpass', 1400), farLeaves, g.filter('lowpass', 3200), farGain, farPan, out);
  const sough = g.filter('bandpass', 900, 1.1);
  const soughGain = g.gain();
  chain(b, sough, soughGain, g.panner(0.3), out);
  const swish = g.filter('bandpass', 2600, 0.8);
  const swishGain = g.gain();
  chain(a, swish, swishGain, out);
  const swishFlutter = g.wander(swishGain.gain, 0.03, 0, at);
  // Two whistles, two edges' thickness.
  const whistles = [g.filter('bandpass', 400, 35), g.filter('bandpass', 250, 25)];
  const whistleGains = [g.gain(), g.gain()];
  const whistleWander = whistles.map((w, i) => {
    chain(i === 0 ? b : a, w, whistleGains[i]!, g.panner(i === 0 ? 0.4 : -0.4), out);
    return g.wander(w.frequency, 0.01, 0, at);
  });
  return {
    set(level, p, t) {
      const v = p.speed ?? 0;
      const s = clamp01(v / GALE);
      const ahead = clamp01((p.ahead ?? v) / GALE);
      const leaves = p.leaves ?? 0, needles = p.needles ?? 0, grass = p.grass ?? 0, open = p.open ?? 0;
      to(out.gain, level * 1.3, t);
      to(rush.frequency, 160 + 26 * v, t);
      to(rush.Q, 0.9 - 0.4 * s, t);
      to(rushGain.gain, 2.2 * (0.6 + 0.4 * open), t);
      to(rustle.frequency, p.tone ?? 4000, t);
      const near = leaves * (0.15 + 1.6 * s ** 1.5);
      to(rustleGain.gain, near, t);
      to(flutter.gain, 1.6 * near, t);
      to(farLeaves.frequency, 0.8 * (p.tone ?? 4000), t);
      to(farGain.gain, (leaves + needles) * 0.8 * (0.15 + 1.6 * ahead ** 1.5), t);
      to(farPan.pan, 0.8 * Math.max(-1, Math.min(1, p.upwind ?? 0)), t);
      to(soughGain.gain, needles * 1.6 * (0.2 + 1.4 * s ** 1.3), t);
      const swishOn = grass * 1.2 * (0.2 + 1.3 * s ** 1.4);
      to(swishGain.gain, swishOn, t);
      to(swishFlutter.gain, 1.2 * swishOn, t);
      const whistling = (open + 0.4 * leaves + 0.3 * needles) * 9 * clamp01((v - 9) / 12) ** 1.5;
      [p.edge1 ?? 6, p.edge2 ?? 15].forEach((edge, i) => {
        const f = Math.min(2500, Math.max(120, (0.2 * v) / (edge / 1000)));
        to(whistles[i]!.frequency, f, t);
        to(whistleWander[i]!.gain, 0.04 * f, t);
        to(whistleGains[i]!.gain, whistling * (i === 0 ? 1 : 0.7), t);
      });
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * Rain: the far rain's hiss (driven in sheets by the gusts), the near drops in three layers (left, right, middle,
 * joining as it pours, each wandering on its own), coloured by what they fall on (leaves patter, hard ground ticks,
 * soft ground thuds; snow on the ground takes them), drops ringing on water and puddles, sleet's ticks. Methane rain:
 * big drops falling slow (the textures played slower: lower and sparser). Matched to two recordings the owner chose
 * (2026-12-05): a rain's energy about alike in every third octave from 63 Hz to 8 kHz (the hiss reaching down to its
 * body: the many drops' thrum), wide (each side its own hiss, the layers spread).
 */
function rain(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const hissHigh = g.filter('lowpass', 8000);
  const hiss = g.gain();
  chain(hissHigh, hiss, out);
  // Each side its own hiss: wide, as a rain all round is.
  for (const [rate, pan] of [[1, -1], [0.97, 1]] as const) chain(g.loop('pink', at, rate), g.filter('highpass', 60), g.panner(pan), hissHigh);
  const all = g.gain(1);
  const layers = ([
    [1, -0.8],
    [1.13, 0.8],
    [0.91, 0],
  ] as const).map(([rate, pan]) => {
    const source = g.loop('patter', at, rate);
    const gain = g.gain();
    chain(source, gain, g.panner(pan), all);
    return { source, rate, gain, wander: g.wander(gain.gain, 0.006, 0, at) };
  });
  const leafBand = g.filter('bandpass', 2600, 0.7);
  const leafGain = g.gain();
  const hardHigh = g.filter('highpass', 2800);
  const hardGain = g.gain();
  const softLow = g.filter('lowpass', 1100);
  const softGain = g.gain();
  chain(all, leafBand, leafGain, out);
  chain(all, hardHigh, hardGain, out);
  chain(all, softLow, softGain, out);
  const plinks = g.loop('plink', at);
  const plinkGain = g.gain();
  chain(plinks, plinkGain, g.panner(0.2), out);
  const tickGain = g.gain();
  chain(g.loop('patter', at, 1.7), g.filter('highpass', 4500), tickGain, out);
  return {
    set(level, p, t) {
      const r = p.rain ?? 0;
      const methane = (p.methane ?? 0) > 0;
      const slow = methane ? 0.55 : 1;
      const muffled = 1 - 0.85 * (p.snow ?? 0);
      const gust = p.gust ?? 1;
      to(out.gain, level * 2.2, t);
      to(hissHigh.frequency, methane ? 3000 : 8000, t);
      to(hiss.gain, 0.5 * (0.25 + 0.75 * r) * Math.max(0.5, 0.8 + 0.35 * (gust - 1)), t);
      const density = [Math.min(1, r * 3), clamp01((r - 0.3) / 0.35), clamp01((r - 0.6) / 0.3)];
      layers.forEach((layer, i) => {
        to(layer.source.playbackRate, layer.rate * slow, t);
        const on = 2.4 * muffled * density[i]!;
        to(layer.gain.gain, on, t);
        to(layer.wander.gain, 1.1 * on, t);
      });
      to(leafBand.frequency, 2600 * slow, t);
      to(hardHigh.frequency, 2800 * slow, t);
      to(softLow.frequency, 1100 * slow, t);
      to(leafGain.gain, p.leaves ?? 0, t);
      to(hardGain.gain, 0.45 * (p.hard ?? 0), t);
      to(softGain.gain, 0.8 * (p.soft ?? 0), t);
      to(plinks.playbackRate, slow, t);
      to(plinkGain.gain, 1.1 * (p.water ?? 0) * (0.3 + 0.7 * r), t);
      to(tickGain.gain, 1.5 * (p.sleet ?? 0), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** Big drops from the leaves: plops on both sides, more as they drip faster (`rate`), shaken out by the wind. */
function drip(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const second = g.gain();
  chain(g.loop('leafDrops', at), g.panner(-0.5), out);
  chain(g.loop('leafDrops', at, 0.83), second, g.panner(0.5), out);
  return {
    set(level, p, t) {
      to(out.gain, level * 2.5, t);
      to(second.gain, clamp01((p.rate ?? 0) * 1.5 + (p.wind ?? 0)), t);
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * Hail: as the rain is made, but harder and fuller (the owner: "like rain but a bit more solid"). Its stones' patter on
 * what is there (textures.ts hailstones: rock's taps, the ground's thuds, the leaves' slaps, the water's splashes),
 * each surface by its share of the ground (built when first heard); three layers as it thickens (one from the first
 * stones, a second from 0.3, a third from 0.6, each from its own point in the texture, a shade faster or slower);
 * over a hiss of the countless far ones, fuller than the rain's. Lying snow takes the rock under it and muffles all.
 */
function hail(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const muffle = g.filter('lowpass', 16000);
  muffle.connect(out);
  const surfaces = new Map<HailSurface, { share: GainNode; layers: GainNode[] }>();
  const hissBand = g.filter('lowpass', 6000);
  const hiss = g.gain();
  chain(hissBand, hiss, muffle);
  // Each side its own hiss, down to the many stones' thrum, as the rain's.
  for (const [rate, pan] of [[0.93, -1], [0.9, 1]] as const) chain(g.loop('pink', at, rate), g.filter('highpass', 60), g.panner(pan), hissBand);
  // The hiss swells and eases as the cells pass.
  const hissWander = g.wander(hiss.gain, 0.006, 0, at);
  return {
    set(level, p, t) {
      const snow = clamp01(p.snow ?? 0);
      const shares: Record<HailSurface, number> = { hard: (p.hard ?? 0) * (1 - snow), soft: (p.soft ?? 0) + (p.hard ?? 0) * snow, leaves: p.leaves ?? 0, water: p.water ?? 0 };
      const sum = Object.values(shares).reduce((a, b) => a + b, 0) || 1;
      const thick = clamp01(p.hail ?? 0);
      const layers = [Math.min(1, thick * 3), clamp01((thick - 0.3) / 0.35), clamp01((thick - 0.6) / 0.3)];
      for (const surface of Object.keys(shares) as HailSurface[]) {
        const share = shares[surface] / sum;
        let playing = surfaces.get(surface);
        if (!playing && share > 0.03) {
          playing = { share: g.gain(), layers: [] };
          playing.share.connect(muffle);
          for (const rate of [1, 1.06, 0.95]) {
            const layer = g.gain();
            chain(g.loop(HAIL[surface].buffer, t, rate), layer, playing.share);
            playing.layers.push(layer);
          }
          surfaces.set(surface, playing);
        }
        if (!playing) continue;
        // By power: the surfaces' stones are each their own, so their shares add as energies.
        to(playing.share.gain, Math.sqrt(share), t);
        playing.layers.forEach((layer, k) => to(layer.gain, layers[k]!, t));
      }
      to(out.gain, level * 1.6, t);
      to(hissBand.frequency, (shares.hard * 7000 + shares.leaves * 6000 + shares.soft * 4000 + shares.water * 5000) / sum, t);
      const hissLevel = 0.3 * (0.25 + 0.75 * thick);
      to(hiss.gain, hissLevel, t);
      to(hissWander.gain, 0.4 * hissLevel, t);
      to(muffle.frequency, 16000 * (1 - snow) + 2500 * snow, t);
    },
    stop: (t) => g.stop(t),
  };
}

/** Blown grains: the hiss of sand hopping over the ground (saltation), or of snow, higher and softer, in gusts. */
function drift(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const high = g.filter('highpass', 2500);
  const band = g.filter('bandpass', 6000, 0.5);
  chain(g.loop('white', at), high, band, out);
  const swirl = g.wander(out.gain, 0.008, 0, at);
  return {
    set(level, p, t) {
      const snow = (p.snow ?? 0) > 0;
      to(out.gain, level * 0.56, t);
      to(swirl.gain, level * 0.25, t);
      to(high.frequency, snow ? 4000 : 2500, t);
      to(band.frequency, (snow ? 7500 : 5500) * (0.85 + 0.3 * (p.speed ?? 0)), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** Ash falling: the faintest ticks, dulled. */
function ash(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  chain(g.loop('ash', at, 0.9), g.filter('lowpass', 3000), out);
  return {
    set(level, _p, t) {
      to(out.gain, level * 5, t);
    },
    stop: (t) => g.stop(t),
  };
}

/** The gate room's air handling: a steady low rush, and the vents' softer hiss above it. */
function roomTone(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  chain(g.loop('brown', at), g.filter('lowpass', 220), out);
  const vent = g.gain(0.12);
  chain(g.loop('pink', at), g.filter('bandpass', 1100, 0.5), vent, out);
  return {
    set(level, _p, t) {
      to(out.gain, level * 1.25, t, 2);
    },
    stop: (t) => g.stop(t),
  };
}

/** The mains' hum: its frequency and two harmonics, and a light's buzz (twice the mains, its highs only). */
function hum(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const parts: [number, number][] = [
    [1, 1],
    [2, 0.5],
    [3, 0.3],
  ];
  const oscillators = parts.map(([k, a]) => {
    const o = g.oscillator('sine', 60 * k, at);
    const gain = g.gain(a);
    chain(o, gain, out);
    return [o, k] as const;
  });
  const buzz = g.oscillator('sawtooth', 120, at);
  const buzzGain = g.gain();
  chain(buzz, g.filter('highpass', 1500), buzzGain, out);
  return {
    set(level, p, t) {
      const mains = p.mains ?? 60;
      for (const [o, k] of oscillators) o.frequency.setValueAtTime(mains * k, t);
      buzz.frequency.setValueAtTime(2 * mains, t);
      to(out.gain, level * 0.26, t, 2);
      to(buzzGain.gain, 0.12 * (p.buzz ?? 0), t, 2);
    },
    stop: (t) => g.stop(t),
  };
}

const BEDS: Record<BedVoice, (g: Graph, outs: Outs, at: number) => BedPlayer> = { wind, rain, drip, hail, drift, ash, roomTone, hum };

/** A bed's voice, started silent at `at`. */
export function startBed(kit: Kit, voice: BedVoice, outs: Outs, at: number): BedPlayer {
  return BEDS[voice](new Graph(kit.ctx, kit), outs, at);
}

/**
 * A full-strength thunder's blast loudness (RMS, 100 dB SPL in the game's scale): -7 dB of full scale; its peaks held
 * 12 dB over it (matched to the owner's recording of a close strike: denser and the roar drowns the blast, sparser and
 * it is all clicks). The mixer's limiter takes what is left over full scale.
 */
export const THUNDER_LOUDNESS = 0.45;
export const THUNDER_CREST = 12;

/** What a hit played: when it ends, and a thunder's loudness over time (RMS every 0.1 s, as played) for the beds to dip under. */
export type Played = { end: number; envelope?: Float32Array };

/**
 * Thunder: its bolt's channel rendered (thunder.ts: every piece's shock wave arriving after its own distance, left or
 * right where it is), made dense (its peaks limited to 12 dB over its blast, as the ear hears one and recordings keep
 * it), its loudness set by its blast's (not its sharpest peak's: a crack is nearly all peak, and the rest came out
 * quiet under the rain), a share into the place's echo, and in the open air into the long echo off the land and the
 * cloud base that rolls it on.
 */
/**
 * A thunder's figures: the model's (THUNDER_TUNING), its flash's own (how crisp its hits, how distinct its peals:
 * score.ts thunderOf), and over them the sound tuner's (its comparisons and sliders).
 */
export function figuresOf(th: Thunder): ThunderTuning {
  const own: Partial<ThunderTuning> = {};
  if (th.bolt.micro !== undefined) own.micro = th.bolt.micro;
  if (th.bolt.beam !== undefined) own.beam = th.bolt.beam;
  if (th.bolt.along !== undefined) own.along = th.bolt.along;
  return { ...THUNDER_TUNING, ...own, ...th.tuning };
}

function thunder(g: Graph, outs: Outs, at: number, th: Thunder, through: Through | null): Played {
  // (The tuner may ask for the same flash with some figures changed, or at another rate.)
  const rate = th.rate ?? THUNDER_RATE;
  const figures = figuresOf(th);
  const samples = renderThunder(th.bolt, th.speed, rate, figures);
  // A close one's crack stands higher over the rest (up to 6 dB more within about 300 m of its nearest part, nothing
  // beyond 1.2 km): a ground strike near the gate, or a flash low overhead. Not through water or rock: no crack there.
  const nearest = (th.delay * th.speed) / 1000;
  const close = through ? 0 : Math.min(1, Math.max(0, (1.2 - nearest) / 0.9));
  limitThunder(samples, rate, THUNDER_CREST + 6 * close);
  // Through water or rock it comes from nowhere in particular, or from the cave's opening: its spread narrowed.
  if (through && through.width < 1) narrow(samples, through.width);
  const buffer = g.ctx.createBuffer(2, samples[0].length, rate);
  buffer.copyToChannel(samples[0] as Float32Array<ArrayBuffer>, 0);
  buffer.copyToChannel(samples[1] as Float32Array<ArrayBuffer>, 1);
  const k = (THUNDER_LOUDNESS * th.level * (through?.level ?? 1)) / (thunderLoudness(samples, rate) || 1);
  const out = g.gain(k);
  out.connect(outs.dry);
  // In the open air its echo is the land's and the cloud base's (the roll, tens to hundreds of ms on), never a
  // room's: the place's short echo made a close crack sound "reverby and tin can" (the owner, 2026-12-05). Under the
  // sea and in a cave, the place's own (the water's, the cave's), as much as what came through gives it.
  if (through || !outs.roll) {
    const echo = g.gain(through?.echo ?? 0.35);
    out.connect(echo);
    echo.connect(outs.echo);
  } else {
    const roll = g.gain(figures.echo);
    out.connect(roll);
    roll.connect(outs.roll);
  }
  // Its highs as the water or the rock leaves them: two lowpasses in a row (steep: the crack gone, not just dulled).
  let head: AudioNode = out;
  if (through) {
    const first = g.filter('lowpass', through.cutoff);
    const second = g.filter('lowpass', through.cutoff);
    first.connect(second);
    second.connect(out);
    head = first;
  }
  g.once(buffer, at).connect(head);
  const end = at + buffer.duration + 0.05;
  g.stop(end);
  return { end, envelope: thunderEnvelope(samples, rate).map((v) => v * k) };
}

/** A clank of metal far off in the base: a few inharmonic partials (a struck bar's), dulled, mostly echo. */
function clank(g: Graph, outs: Outs, at: number, pan: number, level: number, pitch: number): number {
  const panner = g.panner(pan);
  const dull = g.filter('lowpass', 2200);
  chain(dull, panner);
  const dry = g.gain(0.35);
  const wet = g.gain(1);
  chain(panner, dry, outs.dry);
  chain(panner, wet, outs.echo);
  let end = at;
  for (const [ratio, amp, decay] of [
    [1, 1, 0.9],
    [2.76, 0.6, 0.5],
    [5.4, 0.35, 0.3],
    [8.93, 0.2, 0.18],
  ] as const) {
    const o = g.oscillator('sine', pitch * ratio, at);
    const env = g.gain(0);
    env.gain.setValueAtTime(level * amp, at);
    env.gain.setTargetAtTime(0, at + 0.002, decay / 4);
    chain(o, env, dull);
    end = Math.max(end, at + decay * 1.6);
  }
  g.stop(end);
  return end;
}

/** A heavy door closing far off: a deep thud and its latch, mostly echo. */
function door(g: Graph, outs: Outs, at: number, pan: number, level: number): number {
  const panner = g.panner(pan);
  const dry = g.gain(0.35);
  const wet = g.gain(1);
  chain(panner, dry, outs.dry);
  chain(panner, wet, outs.echo);
  const thud = g.gain(0);
  thud.gain.setValueAtTime(0, at);
  thud.gain.linearRampToValueAtTime(level * 3, at + 0.01);
  thud.gain.setTargetAtTime(0, at + 0.02, 0.09);
  chain(g.loop('brown', at), g.filter('lowpass', 180), thud, panner);
  const latch = g.gain(0);
  const click = at + 0.12;
  latch.gain.setValueAtTime(0, click);
  latch.gain.linearRampToValueAtTime(level * 0.6, click + 0.002);
  latch.gain.setTargetAtTime(0, click + 0.003, 0.004);
  chain(g.loop('white', at), g.filter('bandpass', 3000, 2), latch, panner);
  const end = at + 0.7;
  g.stop(end);
  return end;
}

/** Plays a hit at `at` (audio time, s): it takes itself down when done. */
/**
 * A stereo sound's spread narrowed, in place: `width` 1 as it is, 0 the same in both ears (each side keeps its own
 * share, the rest the other's).
 */
export function narrow([left, right]: [Float32Array, Float32Array], width: number): void {
  const own = (1 + width) / 2;
  const other = (1 - width) / 2;
  for (let i = 0; i < left.length; i++) {
    const l = left[i]!;
    const r = right[i]!;
    left[i] = own * l + other * r;
    right[i] = own * r + other * l;
  }
}

/** Plays a hit at `at`; a thunder through what covers the gate (score.ts thunderThrough), null in the open air. */
export function playHit(kit: Kit, hit: Hit, outs: Outs, at: number, through: Through | null = null): Played {
  const g = new Graph(kit.ctx, kit);
  if (hit.voice === 'thunder') return thunder(g, outs, at, hit.thunder, through);
  if (hit.voice === 'clank') return { end: clank(g, outs, at, hit.pan, hit.level, hit.pitch) };
  return { end: door(g, outs, at, hit.pan, hit.level) };
}
