// The soundscape's voices (docs/SOUND_PLAN.md): each a small synthesiser on the browser's own Web Audio nodes. A bed
// plays until stopped and follows its level and figures by AudioParam automation (so between two of the mixer's
// updates it moves on the audio clock, with no JavaScript running); a hit plays once and takes itself down when done.
// What they play (levels, figures, thunder's rolls) is the score's (score.ts); their raw material, the kit's.
import { seededRandom } from '@stargate/shared';
import type { BedVoice, Hit, Thunder } from './score.ts';
import { thunderEnvelope } from './score.ts';
import { drops, impulseResponse, noise } from './textures.ts';

/** The buffers every voice shares, made by code once per audio context (a few seconds each). */
export type BufferName = 'white' | 'pink' | 'brown' | 'patter' | 'plink' | 'hail' | 'ash';

export class Kit {
  private readonly buffers = new Map<BufferName, AudioBuffer>();
  constructor(readonly ctx: BaseAudioContext) {}

  buffer(name: BufferName): AudioBuffer {
    let buffer = this.buffers.get(name);
    if (!buffer) {
      const rate = this.ctx.sampleRate;
      const random = seededRandom(0x5a17, BUFFER_SALT[name]);
      const samples =
        name === 'white' || name === 'pink' || name === 'brown'
          ? noise(name, Math.round(rate * 4), random)
          : drops(name, rate, 4, name === 'patter' ? 260 : name === 'plink' ? 40 : name === 'hail' ? 18 : 30, random);
      buffer = this.ctx.createBuffer(1, samples.length, rate);
      buffer.copyToChannel(samples as Float32Array<ArrayBuffer>, 0);
      this.buffers.set(name, buffer);
    }
    return buffer;
  }

  /** A place's echo (score: world.space): a stereo impulse made from its length and brightness. */
  impulse(decay: number, brightness: number, seed: number): AudioBuffer {
    const rate = this.ctx.sampleRate;
    const [l, r] = impulseResponse(rate, decay, brightness, seededRandom(seed, 227));
    const buffer = this.ctx.createBuffer(2, l.length, rate);
    buffer.copyToChannel(l as Float32Array<ArrayBuffer>, 0);
    buffer.copyToChannel(r as Float32Array<ArrayBuffer>, 1);
    return buffer;
  }
}

const BUFFER_SALT: Record<BufferName, number> = { white: 1, pink: 2, brown: 3, patter: 4, plink: 5, hail: 6, ash: 7 };

/** Where a voice plays into: the dry mix, and the place's echo. */
export type Outs = { dry: AudioNode; echo: AudioNode };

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

  /** A buffer played (looped, from a random point), started at `at`. */
  loop(name: BufferName, at: number, rate = 1, loop = true): AudioBufferSourceNode {
    const source = this.ctx.createBufferSource();
    source.buffer = this.kit.buffer(name);
    source.loop = loop;
    source.playbackRate.value = rate;
    source.start(at, Math.random() * source.buffer.duration);
    this.sources.push(source);
    return source;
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

/**
 * The wind: the air's own rush (brown noise in a band that rises with its speed), and what it blows through: leaves'
 * rustle (higher, growing faster than the wind), needles' sough, grass's swish, and the whistle of rock edges in a
 * strong wind (a narrow band at the planet's own pitch).
 */
function wind(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const rush = g.filter('bandpass', 300, 0.8);
  const rushGain = g.gain();
  chain(g.loop('brown', at), rush, rushGain, out);
  const a = g.loop('pink', at);
  const b = g.loop('pink', at, 0.97);
  const rustleHigh = g.filter('highpass', 1800);
  const rustle = g.filter('bandpass', 4000, 0.6);
  const rustleGain = g.gain();
  chain(a, rustleHigh, rustle, rustleGain, g.panner(-0.35), out);
  const sough = g.filter('bandpass', 900, 1.1);
  const soughGain = g.gain();
  chain(b, sough, soughGain, g.panner(0.3), out);
  const swish = g.filter('bandpass', 2600, 0.8);
  const swishGain = g.gain();
  chain(a, swish, swishGain, out);
  const whistle = g.filter('bandpass', 900, 30);
  const whistleGain = g.gain();
  chain(b, whistle, whistleGain, out);
  return {
    set(level, p, t) {
      const s = p.speed ?? 0;
      to(out.gain, level * 1.3, t);
      to(rush.frequency, 180 + 520 * s, t);
      to(rushGain.gain, 2.2 * (0.6 + 0.4 * (p.open ?? 0)), t);
      to(rustle.frequency, p.tone ?? 4000, t);
      to(rustleGain.gain, (p.leaves ?? 0) * (0.15 + 1.6 * s ** 1.5), t);
      to(soughGain.gain, (p.needles ?? 0) * 1.6 * (0.2 + 1.4 * s ** 1.3), t);
      to(swishGain.gain, (p.grass ?? 0) * 1.2 * (0.2 + 1.3 * s ** 1.4), t);
      to(whistle.frequency, (p.whistle ?? 900) * (0.9 + 0.3 * s), t);
      to(whistleGain.gain, (p.open ?? 0) * 6 * Math.max(0, s - 0.5) * 2, t);
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * Rain: the far rain's hiss, the near drops coloured by what they fall on (leaves patter, stone ticks, soil is dull,
 * snow takes them), two layers of drops as it grows heavy, drops ringing on water, sleet's ticks. Methane rain: big
 * drops falling slow (the textures played slower: lower and sparser).
 */
function rain(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const hissLow = g.filter('highpass', 500);
  const hissHigh = g.filter('lowpass', 8000);
  const hiss = g.gain();
  chain(g.loop('pink', at), hissLow, hissHigh, hiss, out);
  const p1 = g.loop('patter', at);
  const p2 = g.loop('patter', at, 1.13);
  const tone1 = g.filter('bandpass', 2600, 0.7);
  const tone2 = g.filter('bandpass', 2600, 0.7);
  const drops1 = g.gain();
  const drops2 = g.gain();
  chain(p1, tone1, drops1, g.panner(-0.3), out);
  chain(p2, tone2, drops2, g.panner(0.3), out);
  const plinks = g.loop('plink', at);
  const plinkGain = g.gain();
  chain(plinks, plinkGain, out);
  const ticks = g.loop('patter', at, 1.7);
  const tickHigh = g.filter('highpass', 4500);
  const tickGain = g.gain();
  chain(ticks, tickHigh, tickGain, out);
  return {
    set(level, p, t) {
      const r = p.rain ?? 0;
      const methane = (p.methane ?? 0) > 0;
      const leaves = p.leaves ?? 0, hard = p.hard ?? 0, soft = p.soft ?? 0, water = p.water ?? 0;
      const solid = leaves + hard + soft || 1;
      const centre = (leaves * 2600 + hard * 3400 + soft * 1100) / solid;
      const muffled = 1 - 0.85 * (p.snow ?? 0);
      const dropsOn = (leaves + hard + 0.6 * soft) * muffled;
      to(out.gain, level * 2.2, t);
      for (const source of [p1, p2, plinks]) to(source.playbackRate, methane ? 0.55 : source === p2 ? 1.13 : 1, t);
      to(hissHigh.frequency, methane ? 3000 : 8000, t);
      to(hiss.gain, 0.5 * (0.25 + 0.75 * r), t);
      to(tone1.frequency, centre * (methane ? 0.6 : 1), t);
      to(tone2.frequency, centre * (methane ? 0.55 : 1.08), t);
      to(drops1.gain, 2.4 * dropsOn * Math.min(1, r * 3), t);
      to(drops2.gain, 2.4 * dropsOn * Math.min(1, Math.max(0, (r - 0.35) / 0.4)), t);
      to(plinkGain.gain, 1.1 * water * (0.3 + 0.7 * r), t);
      to(tickGain.gain, 1.5 * (p.sleet ?? 0), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** Hail: hard clicks and knocks, their pitch by what they hit; two layers as it thickens. */
function hail(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const tone = g.filter('bandpass', 2400, 0.6);
  const a = g.gain();
  const b = g.gain();
  chain(g.loop('hail', at), a, tone);
  chain(g.loop('hail', at, 1.21), b, tone);
  tone.connect(out);
  return {
    set(level, p, t) {
      const leaves = p.leaves ?? 0, hard = p.hard ?? 0, soft = p.soft ?? 0, water = p.water ?? 0;
      const sum = leaves + hard + soft + water || 1;
      to(out.gain, level * 4.5, t);
      to(tone.frequency, (leaves * 1800 + hard * 2800 + soft * 900 + water * 1500) / sum, t);
      to(a.gain, 1, t);
      to(b.gain, Math.min(1, Math.max(0, ((p.hail ?? 0) - 0.3) / 0.4)), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** Blown grains: the hiss of sand hopping over the ground (saltation), or of snow, higher and softer. */
function drift(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const high = g.filter('highpass', 2500);
  const band = g.filter('bandpass', 6000, 0.5);
  chain(g.loop('white', at), high, band, out);
  return {
    set(level, p, t) {
      const snow = (p.snow ?? 0) > 0;
      to(out.gain, level * 0.56, t);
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

const BEDS: Record<BedVoice, (g: Graph, outs: Outs, at: number) => BedPlayer> = { wind, rain, hail, drift, ash, roomTone, hum };

/** A bed's voice, started silent at `at`. */
export function startBed(kit: Kit, voice: BedVoice, outs: Outs, at: number): BedPlayer {
  return BEDS[voice](new Graph(kit.ctx, kit), outs, at);
}

/**
 * Thunder: a close one's crack (a tearing burst of high noise) and its thump, then the rumble: deep noise under a
 * lowpass at its distance's dullness, its loudness the rolls' envelope (score.ts thunderEnvelope); from where its
 * flash was, and a good share into the place's echo.
 */
function thunder(g: Graph, outs: Outs, at: number, pan: number, th: Thunder): number {
  const panner = g.panner(pan);
  panner.connect(outs.dry);
  const echo = g.gain(0.6);
  panner.connect(echo);
  echo.connect(outs.echo);
  const rumble = g.loop('brown', at, 0.9 + 0.2 * Math.random());
  const low = g.filter('lowpass', th.cutoff, 0.9);
  const low2 = g.filter('lowpass', th.cutoff * 1.3);
  const body = g.gain(0);
  const curve = thunderEnvelope(th);
  for (let i = 0; i < curve.length; i++) curve[i] = curve[i]! * th.level * 1.8;
  body.gain.setValueCurveAtTime(curve, at, th.duration);
  chain(rumble, low, low2, body, panner);
  const end = at + th.duration + 0.05;
  if (th.crack > 0) {
    const crack = g.loop('white', at, 1, true);
    const high = g.filter('highpass', 1200);
    const crackGain = g.gain(0);
    const peak = th.crack * th.level * 1.2;
    crackGain.gain.setValueAtTime(0, at);
    crackGain.gain.linearRampToValueAtTime(peak, at + 0.005);
    crackGain.gain.setTargetAtTime(0, at + 0.01, 0.08 + 0.1 * Math.random());
    chain(crack, high, crackGain, panner);
    const thump = g.oscillator('sine', 48, at);
    const thumpGain = g.gain(0);
    thumpGain.gain.setValueAtTime(0, at);
    thumpGain.gain.linearRampToValueAtTime(peak * 0.8, at + 0.01);
    thumpGain.gain.setTargetAtTime(0, at + 0.02, 0.12);
    chain(thump, thumpGain, panner);
  }
  g.stop(end);
  return end;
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

/** Plays a hit at `at` (audio time, s): it takes itself down when done. Returns when it ends. */
export function playHit(kit: Kit, hit: Hit, outs: Outs, at: number): number {
  const g = new Graph(kit.ctx, kit);
  if (hit.voice === 'thunder') return thunder(g, outs, at, hit.pan, hit.thunder);
  if (hit.voice === 'clank') return clank(g, outs, at, hit.pan, hit.level, hit.pitch);
  return door(g, outs, at, hit.pan, hit.level);
}
