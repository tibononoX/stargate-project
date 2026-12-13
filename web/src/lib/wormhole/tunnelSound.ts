// Plays what the wormhole sounds like from inside (sound.ts) in step with a trip through it (trip.ts): its roar rising as one is drawn in, a whoosh for each band of
// light as it passes, leaning as the tunnel bends; half way, the stars closing in, the bands and their clouds, the tube closing round one again; the rise and the blow of
// its end (docs/WORMHOLE_PLAN.md, section 11; docs/sound-plan/07).
// The page is busy while the world there is made, for seconds at a time: so whatever is known ahead is asked for and set on the audio clock long before it is heard
// (each trip's bands are known from its first moment), and what is told late only puts right what hasn't begun.
import { bufferOf } from '../ambience/kit.ts';
import { inPlace, type Renderer } from '../ambience/renderer.ts';
import { ARRIVAL_LANDS, BAND_LANDS, SLIT_LEAD, TUNNEL_LOOPS, WORMHOLE_SOUND, gainOfDb, levelAt, slitLevels, slitSeconds, wallless, type TunnelLoop, type TunnelPart, type WormholeSound } from './sound.ts';
import { ARRIVAL, ENTRY, WORMHOLE, WORMHOLE_DEFAULTS, bandsOf, type Band, type WormholeParams } from './trip.ts';

/**
 * The tunnel's level against the parts as made (at about their clips' own): its roar some 8 dB over the world one leaves, stepping in and the white 12 or 13, as the films have it
 * (the owner, 2026-12-13: "it sounds a bit too quiet"; measured walking through gates); held in by a compressor (which makes up some 6 dB itself), so that its blows stay punchy
 * and nothing clips.
 */
export const TUNNEL_LEVEL = 0.63;
/** So far ahead its bands are asked for and set, s: longer than the page is ever busy. */
export const AHEAD = 20;
/** And so many of a trip's as soon as it is known where the gate leads, s of it. */
const FIRST = 14;
/** A trip's bands are known for so long, s (as they are drawn: trip.ts). */
const KNOWN = 120;
/** Told that far off what was thought, s: what hasn't begun is set again. */
const OFF = 0.03;
/**
 * How loud its roar is through the trip: at each moment (s), on the way in (there at once, half of it: the gate's hum stops as one touches the surface, and nothing low was
 * left for a sixth of a second); and round its end (s from all white).
 */
const COMES_UP: readonly (readonly [at: number, level: number])[] = [[0, 0], [0.03, 0.75], [0.5, 0.85], [1.2, 0.95], [ENTRY.turnsTo, 1]];
const DRAWN_UP = 1.5;
const DIES = 0.16;
/**
 * How loud the gate's sound is as one comes out, into the tunnel's own level: over the tunnel as it flashes white, the exit it is. At the gate's own level, as stepping in,
 * it was 5 to 18 dB under the tunnel there in every band (the owner's saved levels, 2026-12-13): synced, and not heard.
 */
const SURFACE_LIFT = 1;
/** How far to a side the tunnel is heard at most, as it bends. */
const LEANS = 0.55;

type Aim = { seed: number; calm: boolean; params: WormholeParams };
/**
 * `surface`: the sound of passing through the surface as one comes out, recorded, for a trip's `seed` (audio.ts: the gate's own as one steps in, sounds.ts travelWormhole);
 * `gateTrim`: the gate's sounds' trim in the game's mix, a gain (audio.ts; 1: none), over it.
 */
type Options = { surface?: (seed: number) => Promise<AudioBuffer | null>; gateTrim?: () => number };
/** A sound set on the audio clock, beginning at `at`; its own level, to let it go without a click. */
type Sounding = { source: AudioBufferSourceNode; level: GainNode; at: number };
type Whole = TunnelLoop | 'entry' | 'arrival' | 'close';
type Whoosh = { band: Band; buffer: AudioBuffer | null; asked: boolean; sounding: Sounding | null; done: boolean };

const LOOP_NAMES = Object.keys(TUNNEL_LOOPS) as TunnelLoop[];

export class TunnelSound {
  private readonly out: GainNode;
  /** What holds it in: its blows punchy, nothing clipping. */
  private readonly squeeze: DynamicsCompressorNode;
  private readonly surfaceOut: GainNode;
  private readonly lean: StereoPannerNode;
  private readonly gains: Record<TunnelLoop | 'roar' | 'bands' | 'stars' | 'entry' | 'arrival', GainNode>;
  /** Round the stars closing in: the walls' sound (body, air, glints), the whooshes, the clouds between the bands, the rumble, the far voices (sound.ts slitLevels). */
  private readonly walls: GainNode;
  private readonly hush: GainNode;
  private readonly between: GainNode;
  private readonly deep: GainNode;
  private readonly choir: GainNode;
  /** The parts made, by what they are. */
  private readonly buffers = new Map<string, AudioBuffer>();
  /** Who waits for the parts being made. */
  private readonly waiting = new Map<string, ((buffer: AudioBuffer) => void)[]>();
  private aimed: Aim | null = null;
  private key = '';
  private whooshes: Whoosh[] = [];
  private loops: Sounding[] = [];
  private entry: Sounding | null = null;
  private arrival: Sounding | null = null;
  /** The audio clock's time at the trip's first moment; null: none is heard. */
  private zero: number | null = null;
  /** When all is white at the end, the trip's time, once known. */
  private white: number | null = null;
  /** The stars closing in, as last told: when the first comes (the trip's s), when the tube began to close round one again after them; how many times they came before. */
  private first: number | null = null;
  private closes: number | null = null;
  private times = 0;
  private slit: Sounding | null = null;
  private closing: Sounding | null = null;
  /** Out through the surface: its sound, once it is there, how far into it its burst begins (s), and when it is set. */
  private surface: AudioBuffer | null = null;
  private surfaceBurst = 0;
  private surfacing: Sounding | null = null;
  private numbers: WormholeSound;
  /** Which trip is heard: what was asked for one that was stopped since is nobody's. */
  private trip = 0;

  constructor(
    private readonly ctx: BaseAudioContext,
    to: AudioNode,
    private readonly renderer: Renderer = inPlace,
    numbers: WormholeSound = WORMHOLE_SOUND,
    private readonly options: Options = {},
  ) {
    this.numbers = { ...numbers };
    const gain = (into: AudioNode) => {
      const g = ctx.createGain();
      g.connect(into);
      return g;
    };
    const squeeze = (this.squeeze = ctx.createDynamicsCompressor());
    for (const [param, value] of [[squeeze.threshold, -16], [squeeze.knee, 10], [squeeze.ratio, 3], [squeeze.attack, 0.005], [squeeze.release, 0.25]] as const) param.value = value;
    squeeze.connect(to);
    this.out = gain(squeeze);
    // (Through the tunnel's level and its compressor: louder than the gate's own sounds are, and held in with the rest.)
    this.surfaceOut = gain(this.out);
    this.lean = ctx.createStereoPanner();
    this.lean.connect(this.out);
    const roar = gain(this.lean);
    roar.gain.value = 0;
    [this.walls, this.hush, this.between, this.deep, this.choir] = [gain(roar), gain(this.lean), gain(roar), gain(roar), gain(roar)];
    this.between.gain.value = 0;
    const { walls, hush, between, deep, choir } = this;
    this.gains = {
      roar,
      rumble: gain(deep),
      body: gain(walls),
      air: gain(walls),
      glints: gain(walls),
      clouds: gain(between),
      voices: gain(choir),
      bands: gain(hush),
      stars: gain(this.lean),
      entry: gain(this.out),
      arrival: gain(this.out),
    };
    this.mix(this.numbers);
  }

  /** Whether a trip is heard now. */
  get playing(): boolean {
    return this.zero !== null;
  }

  /** Its numbers (the tool's sliders): how loud each part is, heard at once; how far a whoosh's pitch falls, from the next trip aimed. */
  mix(numbers: WormholeSound): void {
    this.numbers = { ...numbers };
    const at = this.ctx.currentTime;
    this.out.gain.setTargetAtTime(TUNNEL_LEVEL * gainOfDb(numbers.whole), at, 0.02);
    this.surfaceOut.gain.setTargetAtTime(this.surfaceLevel(), at, 0.02);
    for (const name of ['rumble', 'body', 'air', 'glints', 'clouds', 'voices', 'bands', 'stars', 'entry', 'arrival'] as const) this.gains[name].gain.setTargetAtTime(gainOfDb(numbers[name]), at, 0.02);
  }

  /** The trip one may take: its sounds made ready meanwhile. The same again: nothing more. */
  aim({ seed, calm = false, params = WORMHOLE }: { seed: number; calm?: boolean; params?: WormholeParams }): void {
    // (Less motion: no band of light passes, so none is heard.)
    const bands = calm ? [] : bandsOf(params, seed, KNOWN);
    // (What else of the tunnel's numbers is changed isn't heard.)
    const key = JSON.stringify([seed, calm, params.speed, this.numbers.falls, bands]);
    if (key === this.key) return;
    this.stop();
    [this.key, this.aimed] = [key, { seed, calm, params: { ...params } }];
    this.whooshes = bands.map((band) => ({ band, buffer: null, asked: false, sounding: null, done: false }));
    const wholes: Whole[] = [...LOOP_NAMES.filter((name) => !calm || name !== 'clouds'), 'entry', 'arrival', ...(calm ? [] : (['close'] as const))];
    for (const name of wholes) this.made(name);
    // (Each trip's own stars' part is kept no longer than it is heard.)
    for (const key of this.buffers.keys()) if (key.includes('"slit"')) this.buffers.delete(key);
    if (!calm) this.part(this.slitPart());
    this.surface = null;
    void this.options.surface?.(seed).then((buffer) => {
      if (key !== this.key) return;
      [this.surface, this.surfaceBurst] = [buffer, buffer ? burstOf(buffer) : 0];
      this.set();
    });
    this.ask(FIRST);
  }

  /** A trip heard from its moment `from` (s) on, that moment being at `at` on the audio clock. */
  play(from: number, at: number): void {
    if (!this.aimed) return;
    this.stop();
    this.zero = at - from;
    const roar = this.gains.roar.gain;
    const { pan } = this.lean;
    // (Never before now: what the picture is ahead by, the sound can't be.)
    const now = this.ctx.currentTime;
    const moment = (t: number) => Math.max(now, this.zero! + t);
    roar.cancelScheduledValues(0);
    roar.setValueAtTime(comesUp(now - this.zero), now);
    for (const [t, level] of COMES_UP) if (moment(t) > now) roar.linearRampToValueAtTime(level, moment(t));
    // (One looks off the tunnel at first, at its wall: it is to one's right, then ahead.)
    const side = this.aimed.calm ? 0 : LEANS;
    pan.cancelScheduledValues(0);
    pan.setValueAtTime(from < ENTRY.turnsFrom ? side : 0, now);
    if (from < ENTRY.turnsFrom) {
      pan.setValueAtTime(side, moment(ENTRY.turnsFrom));
      pan.linearRampToValueAtTime(0, moment(ENTRY.turnsTo));
    }
    const { calm, params, seed } = this.aimed;
    // (Slower, as for who asks for less motion: lower too.)
    const pace = (((calm ? 0.4 : 1) * params.speed) / WORMHOLE_DEFAULTS.speed) ** 0.3;
    for (const name of LOOP_NAMES) if (!calm || name !== 'clouds') this.made(name, (buffer) => this.loops.push(this.start(buffer, this.gains[name], this.ctx.currentTime, { loops: ((seed % 97) / 97) * buffer.duration, pace })!));
    if (!calm) this.made('entry', (buffer) => (this.entry = this.start(buffer, this.gains.entry, this.zero!)));
    this.ask(from + AHEAD);
    this.follow();
    this.set();
  }

  /** The trip is at its moment `now` (s) at `at` on the audio clock; its tunnel goes off so far to a side ahead (-1 to 1, the view's right). */
  at(now: number, at: number, leans = 0): void {
    if (this.zero === null) return;
    const zero = at - now;
    if (Math.abs(zero - this.zero) > OFF) {
      // (A trip that began later than thought, all white till then: stepping in is heard again from there.)
      if (now < 1 && Math.abs(zero - this.zero) > 0.12) return this.play(now, at);
      this.zero = zero;
      const soon = this.ctx.currentTime + 0.01;
      for (const w of this.whooshes) if (w.sounding && w.sounding.at > soon) w.sounding = end(w.sounding);
      if (this.arrival && this.arrival.at > soon) this.arrival = end(this.arrival);
      if (this.slit && this.slit.at > soon) this.slit = end(this.slit);
      if (this.closing && this.closing.at > soon) this.closing = end(this.closing);
      if (this.surfacing && this.surfacing.at > soon) this.surfacing = end(this.surfacing);
      this.follow();
    }
    if (now > ENTRY.turnsTo) this.lean.pan.setTargetAtTime(LEANS * Math.max(-1, Math.min(1, leans)), this.ctx.currentTime, 0.12);
    this.ask(now + AHEAD);
    this.set();
  }

  /** All turns white at the trip's moment `white` (s): its end is heard coming. */
  comes(white: number): void {
    if (this.zero === null || (this.white !== null && Math.abs(white - this.white) < OFF)) return;
    const soon = this.ctx.currentTime + 0.01;
    if (this.arrival && this.arrival.at <= soon) return;
    if (this.arrival) this.arrival = end(this.arrival);
    if (this.surfacing && this.surfacing.at > soon) this.surfacing = end(this.surfacing);
    this.white = white;
    const { gain } = this.gains.roar;
    const [from, all] = [Math.max(soon, this.zero + white - ARRIVAL.comes), Math.max(soon + 0.05, this.zero + white)];
    gain.cancelScheduledValues(from);
    gain.setValueAtTime(1, from);
    gain.linearRampToValueAtTime(DRAWN_UP, all);
    gain.setTargetAtTime(0, all, DIES);
    // (No band passes once all is white.)
    for (const w of this.whooshes) if (w.sounding && w.band.at > white && w.sounding.at > soon) w.sounding = end(w.sounding);
    this.set();
  }

  /**
   * The stars close in, the first at the trip's moment `first` (s; null: none sure to come), and the tube began to close round one again after them at `closes` (null: not):
   * heard from just before the first, the walls' sound and the whooshes gone once the tunnel's mouth goes by, back with the bands, the clouds between them.
   */
  closingIn(first: number | null, closes: number | null): void {
    if (this.zero === null || !this.aimed || this.aimed.calm) return;
    const same = (a: number | null, b: number | null) => (a === null ? b === null : b !== null && Math.abs(a - b) < OFF);
    if (same(first, this.first) && same(closes, this.closes)) return;
    const soon = this.ctx.currentTime + 0.01;
    if (!same(first, this.first)) {
      // (Moved, or no longer to come, before it was heard: what was set for it goes. Over, the tube round again: what is heard of it is heard out.)
      if (this.slit && this.slit.at > soon) this.slit = end(this.slit);
      if (this.first !== null && first === null) this.times++;
      [this.first, this.slit] = [first, null];
      if (first !== null) this.part(this.slitPart());
    }
    if (!same(closes, this.closes)) {
      if (this.closing && this.closing.at > soon) this.closing = end(this.closing);
      [this.closes, this.closing] = [closes, null];
    }
    // (No band passes where the tunnel has no wall.)
    for (const w of this.whooshes) if (w.sounding && w.sounding.at > soon && this.wallless(w.band.at)) w.sounding = end(w.sounding);
    this.follow();
    this.set();
  }

  /** Nothing of it is heard any more (a trip that is over, or held). */
  stop(): void {
    this.trip++;
    for (const s of [this.entry, this.arrival, this.slit, this.closing, this.surfacing, ...this.loops, ...this.whooshes.map((w) => w.sounding)]) if (s) end(s);
    this.surfacing = null;
    [this.entry, this.arrival, this.loops, this.zero, this.white] = [null, null, [], null, null];
    [this.first, this.closes, this.times, this.slit, this.closing] = [null, null, 0, null, null];
    for (const w of this.whooshes) [w.sounding, w.done] = [null, false];
    this.follow();
  }

  /** The trip is over: its end's last is heard out, then no more. */
  over(): void {
    if (!this.arrival) this.stop();
  }

  /** What is known of it set on the audio clock: whatever is made, not begun, and not past. */
  private set(): void {
    const { zero, white } = this;
    if (zero === null) return;
    const now = this.ctx.currentTime;
    for (const w of this.whooshes) {
      if (!w.buffer || w.sounding || w.done) continue;
      if ((white !== null && w.band.at > white) || this.wallless(w.band.at)) continue;
      // (One that has passed before its sound was there is let go by.)
      if (zero + w.band.at < now) {
        w.done = true;
        continue;
      }
      w.sounding = this.start(w.buffer, this.gains.bands, zero + w.band.at - BAND_LANDS, { ended: () => ([w.sounding, w.done, w.asked, w.buffer] = [null, true, false, null]) });
    }
    if (white !== null && !this.arrival) {
      this.made('arrival', (buffer) => (this.arrival ??= this.start(buffer, this.gains.arrival, this.zero! + this.white! - ARRIVAL_LANDS, { ended: () => this.stop() })));
    }
    // Out through the arrival gate's surface as all flashes white (the owner, 2026-12-13: "The white flash at the end is supposed to be when you exit the arrival gate, synced"):
    // the gate's own sound as one steps in, its burst on the flash (each of them is quiet for a fifth of a second first).
    if (white !== null && this.surface && !this.surfacing) {
      this.surfaceOut.gain.setTargetAtTime(this.surfaceLevel(), now, 0.02);
      this.surfacing = this.start(this.surface, this.surfaceOut, zero + white - this.surfaceBurst);
    }
    // The stars closing in, once sure (none heard after the end has begun); the tube closing round one again.
    const { first, closes } = this;
    const pace = this.aimed!.params.slitPace;
    if (first !== null && !this.slit && zero + first - SLIT_LEAD + slitSeconds(pace) > now && (white === null || first < white)) {
      this.part(this.slitPart(), (buffer) => (this.slit ??= this.first === first ? this.start(buffer, this.gains.stars, this.zero! + first - SLIT_LEAD) : null));
    }
    if (closes !== null && !this.closing && (white === null || closes < white)) {
      this.made('close', (buffer) => (this.closing ??= this.closes === closes ? this.start(buffer, this.gains.stars, this.zero! + closes) : null));
    }
  }

  /** How loud the surface's sound is, under the slider of coming out (and the whole's, as all the tunnel is). */
  private surfaceLevel(): number {
    return SURFACE_LIFT * (this.options.gateTrim?.() ?? 1) * gainOfDb(this.numbers.arrival);
  }
  /** The stars' part for this trip, the `times`-th time they come. */
  private slitPart(): TunnelPart {
    const { seed, params } = this.aimed!;
    return { of: 'slit', pace: params.slitPace, seed: (seed + 7919 * this.times) >>> 0 };
  }
  /** Whether the band passing at `at` passes where the tunnel has no wall. */
  private wallless(at: number): boolean {
    return wallless(at, this.first, this.aimed?.params.slitPace ?? 1);
  }
  /** Round the stars closing in, the walls' sound, the whooshes and the clouds set on the audio clock as they are told now. */
  private follow(): void {
    const now = this.ctx.currentTime;
    const { zero } = this;
    const levels = slitLevels(zero === null ? null : this.first, this.closes, this.aimed?.params.slitPace ?? 1);
    const at = levelAt(levels, zero === null ? 0 : now - zero);
    [this.walls, this.hush, this.between, this.deep, this.choir].forEach(({ gain }, k) => {
      gain.cancelScheduledValues(now);
      gain.setValueAtTime(at[k]!, now);
      if (zero !== null) for (const l of levels) if (zero + l[0] > now) gain.linearRampToValueAtTime(l[k + 1]!, zero + l[0]);
    });
  }

  /** The whooshes of the bands that pass before the trip's moment `until`, made if they aren't. */
  private ask(until: number): void {
    const { aimed, key } = this;
    if (!aimed) return;
    this.whooshes.forEach((w, k) => {
      if (w.asked || w.done || w.band.at > until) return;
      w.asked = true;
      this.renderer.run({ kind: 'tunnel', part: { of: 'band', band: w.band, seed: (aimed.seed + 7919 * k) >>> 0, falls: this.numbers.falls }, rate: this.ctx.sampleRate }, (out) => {
        if (key !== this.key) return;
        w.buffer = bufferOf(this.ctx, out);
        this.set();
      });
    });
  }

  /** A part that is the same for every trip, made once and kept; given to `use` as it is there, if this trip is still the one heard. */
  private made(of: Whole, use?: (buffer: AudioBuffer) => void): void {
    this.part({ of } as TunnelPart, use);
  }
  /** Any part, made once and kept. */
  private part(part: TunnelPart, use?: (buffer: AudioBuffer) => void): void {
    const { trip } = this;
    const key = JSON.stringify(part);
    const mine = (buffer: AudioBuffer) => void (trip === this.trip && use?.(buffer));
    const buffer = this.buffers.get(key);
    if (buffer) return mine(buffer);
    const waiting = this.waiting.get(key);
    if (waiting) return void waiting.push(mine);
    const all = [mine];
    this.waiting.set(key, all);
    this.renderer.run({ kind: 'tunnel', part, rate: this.ctx.sampleRate }, (out) => {
      const made = bufferOf(this.ctx, out);
      this.buffers.set(key, made);
      this.waiting.delete(key);
      for (const each of all) each(made);
    });
  }

  /** A sound that begins at `at` on the audio clock (past already: from where it should be by now; all past: none); one that goes round, from its moment `loops` on. */
  private start(buffer: AudioBuffer, into: AudioNode, at: number, { loops, pace = 1, ended }: { loops?: number; pace?: number; ended?: () => void } = {}): Sounding | null {
    const now = this.ctx.currentTime;
    const late = loops === undefined ? Math.max(0, now - at) : 0;
    if (late >= buffer.duration) return null;
    const source = this.ctx.createBufferSource();
    const level = this.ctx.createGain();
    source.buffer = buffer;
    source.loop = loops !== undefined;
    source.playbackRate.value = pace;
    // (Cut into: eased in, or it would click.)
    if (late > 0) {
      level.gain.setValueAtTime(0, now);
      level.gain.linearRampToValueAtTime(1, now + 0.015);
    }
    source.connect(level);
    level.connect(into);
    source.onended = () => {
      level.disconnect();
      ended?.();
    };
    source.start(Math.max(now, at), loops ?? late);
    return { source, level, at };
  }
}

const comesUp = (t: number) => {
  const k = COMES_UP.findIndex(([at]) => at > t);
  if (k < 0) return 1;
  if (k === 0) return 0;
  const [[a, x], [b, y]] = [COMES_UP[k - 1]!, COMES_UP[k]!];
  return x + ((y - x) * (t - a)) / (b - a);
};

/** How far into a recorded sound its burst begins, s: the first five thousandths of a second where it reaches a quarter of its loudest. */
export function burstOf(buffer: AudioBuffer): number {
  const sides = Array.from({ length: buffer.numberOfChannels }, (_, c) => buffer.getChannelData(c));
  const step = Math.max(1, Math.round(buffer.sampleRate * 0.005));
  const loudest = (from: number) => sides.reduce((m, side) => side.subarray(from, from + step).reduce((n, v) => Math.max(n, Math.abs(v)), m), 0);
  let most = 0;
  for (let i = 0; i < buffer.length; i += step) most = Math.max(most, loudest(i));
  for (let i = 0; i < buffer.length; i += step) if (loudest(i) > 0.25 * most) return i / buffer.sampleRate;
  return 0;
}

/** Let go of at once, without a click. */
function end({ source, level }: Sounding): null {
  const now = level.context.currentTime;
  source.onended = () => level.disconnect();
  level.gain.cancelScheduledValues(now);
  level.gain.setTargetAtTime(0, now, 0.006);
  source.stop(now + 0.04);
  return null;
}
