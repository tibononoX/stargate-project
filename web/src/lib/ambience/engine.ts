// The soundscape's mixer (docs/SOUND_PLAN.md): once a second it asks the score (score.ts) for the beds of the moment
// and the hits of the next seconds; it builds a bed's voice when it becomes audible and takes it down when it has been
// silent a while, follows the levels, and schedules each hit at its exact moment on the audio clock. Everything of a
// planet goes through one chain: the air's dullness and loudness, a limiter, the ambience's volume; leaving a planet
// fades it and takes it all down. A plain timer (the soundscape draws nothing: no frame clock).
import type { Environment, GateState, WeatherKind } from '@stargate/shared';
import { groundWetness, isSeasonal, seasonNow, seasonVariant, systemMs, weatherAt } from '@stargate/shared';
import { AUDIBLE, bedsOf, conditionsAt, hitsBetween, landInWind, landRoll, mixOf, thunderThrough, type Bed, type BedVoice, type Conditions, type Hit } from './score.ts';
import { THUNDER_TUNING, airCutoff } from './thunder.ts';
import { Kit, THUNDER_LOUDNESS, playHit, startBed, type BedPlayer, type Outs } from './voices.ts';
import { soundWorld, type LandEcho, type SoundWorld } from './world.ts';
import { DUCK, alarmSounds, gateEvents, hushOf, kawooshHits, startleHits } from './gate.ts';
import { tweakWeather, type WeatherTweaks } from '../weatherTweaks.ts';

/** A planet to listen to: its world (in its season's look) and conditions at each moment. */
export type Place = {
  /** Changes when the place does (another planet, another look forced): the old one is taken down, the new built. */
  key: string;
  /** The server's time (ms): the hits are its moments. */
  now(): number;
  /** The world and the conditions at `now` (server time, ms). */
  at(now: number): { world: SoundWorld; env: Environment; conditions: Conditions };
};

/**
 * A storm the gate doesn't see (0 to 1): the weather's own lightning a little before and after (a storm coming over
 * the horizon, or gone past it: a few hundredths of its systems' period, minutes to half an hour), or clouds towering
 * now (storms elsewhere on a hot afternoon). Far thunder comes from it.
 */
export function farStormAt(env: Environment, seed: number, moment: number, weather?: WeatherKind, tweaks?: WeatherTweaks): number {
  const period = systemMs(env);
  const at = (t: number) => tweakWeather(weatherAt(env, seed, t, weather), tweaks);
  let storm = 0;
  // Any lightning there means a thunderstorm (most of a planet's own are mild: a tenth or two of full strength).
  for (const k of [-0.06, -0.03, 0.03, 0.06]) storm = Math.max(storm, Math.min(1, 3 * at(moment + k * period).lightning) * (Math.abs(k) < 0.04 ? 0.9 : 0.6));
  const towers = at(moment).layers.convective;
  return Math.min(1, Math.max(storm, 0.6 * Math.min(1, Math.max(0, (towers - 0.5) / 0.4))));
}

/**
 * A planet's place, from its environment through the year (as stored) and its seed: in its season's look as the scene
 * shows it (PlanetScene: shared seasonNow, seasonVariant), its ground (snow, wetness, puddles) and far storms taken
 * every 15 s. `earth`: the SGC's gate room. `weather`, `time`: the scene viewer's forced weather and frozen moment
 * (the wind's gusts and the hits keep the real time); `tweaks`: its weather set by hand (lib/weatherTweaks.ts, the
 * viewer's weather editor), heard as the scene shows it: the rain, the wind, the lightning and its thunder, the far
 * storms (the ground stays the weather's own, as the scene's does).
 */
export function planetPlace(options: { key: string; now: () => number; env: Environment; seed: number; earth?: boolean; weather?: WeatherKind; time?: number; tweaks?: WeatherTweaks }): Place {
  const { env: yearRound, seed, earth = false, weather, time } = options;
  const tweaks = options.tweaks && Object.keys(options.tweaks).length > 0 ? options.tweaks : undefined;
  let look: { variant: string | undefined; env: Environment; world: SoundWorld } | null = null;
  let ground: { at: number; snow: number; wet: number; puddles: number; farStorm: number } | null = null;
  return {
    key: options.key,
    now: options.now,
    at(now) {
      const moment = time ?? now;
      const variant = isSeasonal(yearRound.biome) ? seasonVariant(yearRound.biome, seasonNow(yearRound, seed, moment)) : yearRound.variant;
      if (!look || look.variant !== variant) {
        const env = variant && variant !== yearRound.variant ? { ...yearRound, variant } : yearRound;
        look = { variant, env, world: soundWorld(env, seed, earth) };
      }
      const { env, world } = look;
      if (world.kind !== 'gateRoom' && (!ground || Math.abs(moment - ground.at) > 15_000)) ground = { at: moment, ...groundWetness(env, seed, moment, weather), farStorm: farStormAt(env, seed, moment, weather, tweaks) };
      const sky = tweaks ? tweakWeather(weatherAt(env, seed, moment, weather), tweaks) : weather;
      const conditions = conditionsAt(world, env, now, moment, { ...(sky ? { weather: sky } : {}), ...(ground ? { ground, farStorm: ground.farStorm } : {}) });
      return { world, env, conditions };
    },
  };
}

/** At most this many beds play, and this many hits at once: the quietest go first. */
export const MAX_BEDS = 10;
export const MAX_HITS = 16;
/** How far ahead the hits are scheduled (ms): a timer a little late still finds them in time. */
const LOOKAHEAD = 2500;
/** How long a bed stays silent before its voice is taken down (ms). */
const LINGER = 4000;
/** The fade in (a time constant, s: about three to full), and out on leaving a planet (s). */
const FADE_IN = 1;
const FADE_OUT = 0.6;
/** Arriving through the gate: the new world comes in after the wormhole's whoosh (s), over a few seconds (a time constant). */
const ARRIVAL_DELAY = 0.8;
const ARRIVAL_FADE = 1.2;

type Playing = { player: BedPlayer; level: number; quietSince: number | null };
/** A dip of the beds under a thunder: its gain, and the curve it follows from `start` (audio time), a point a `step`. */
type Duck = { node: GainNode; busyUntil: number; start: number; step: number; curve: Float32Array | null };

/** Thunders whose dips can overlap (a storm's far rumbles roll on for many seconds). */
const DUCKS = 6;
/** The most the beds dip under a thunder (dB): under a full-strength blast (voices.ts THUNDER_LOUDNESS). */
export const DIP_MOST = 8;
/**
 * The quietest thunder the beds make room for (dB under a full-strength blast): only a heavy, loud one, close (the
 * owner, 2026-12-05: "rain and wind should be damped only by heavier, louder strikes, not distant ones").
 */
export const DIP_FLOOR = -12;
/** The longest a range's echo can take (s): world.ts ECHO_REACH's round trip in the slowest air the game has. */
const LAND_ECHO_MAX = 90;
/** A range's echo comes back from its whole breadth: three parts across the view (pan), each a little apart (its delay's factor). */
export const LAND_PARTS = [[-0.6, 0.97], [0, 1], [0.6, 1.03]] as const;

/**
 * Each part of a range's echo, its gain at the roll's send (a thunder sends THUNDER_TUNING.echo into it), with no
 * wind: the range's strength against the thunder (world.ts landOf), its power split over the parts.
 */
const landGain = (echo: LandEcho) => echo.strength / THUNDER_TUNING.echo / Math.sqrt(LAND_PARTS.length);

/** The farthest a thunder's nearest part can be (km) and still dip the beds. */
export const DIP_NEAR = 2.5;
/** How slowly they come back as it fades (s): smooth, not pumping with every swell of the roar. */
const DIP_RELEASE = 0.7;

/**
 * The beds' gain under a thunder, a point every `step` s from its start, by its loudness then (its RMS every `step`,
 * as played): only a heavy, loud one (within 12 dB of a full-strength blast, DIP_FLOOR), the louder the deeper, up
 * to DIP_MOST (8 dB) at a full-strength close blast, a few dB under a usual close strike, about 1 under a strong one
 * at 1 km, nothing under the distant ones (the owner, 2026-12-05: 15 dB was too much, and the far ones should not
 * dip them at all). It
 * falls at once and comes back over DIP_RELEASE, on past the thunder's end until it is back to 1. Pure.
 */
export function dipCurve(envelope: Float32Array, step = 0.1): Float32Array {
  const back = Math.exp(-step / DIP_RELEASE);
  const tail = Math.ceil((5 * DIP_RELEASE) / step);
  const curve = new Float32Array(envelope.length + tail + 1);
  let held = 0;
  for (let k = 0; k < curve.length - 1; k++) {
    held = Math.max(envelope[k] ?? 0, held * back);
    const db = 20 * Math.log10(Math.max(1e-9, held / THUNDER_LOUDNESS));
    const share = Math.min(1, Math.max(0, (db - DIP_FLOOR) / -DIP_FLOOR));
    curve[k] = 10 ** ((-DIP_MOST * share ** 1.2) / 20);
  }
  curve[curve.length - 1] = 1;
  return curve;
}

/** One planet's chain: its voices, its echo, its air, its limiter, its volume. */
class Chain {
  readonly beds = new Map<string, Playing>();
  hitsUntil = 0;
  hitsPlaying: number[] = [];
  /** The beds' way in (which dips under a close strike) and the hits'. */
  readonly outs: Outs;
  /** The one-off sounds' tracks: thunder (its long echo with it), the base's far sounds in the gate room, life's phrases, the water's and the ground's events. */
  readonly tracks: Record<HitTrack, GainNode>;
  /** Each track's send into the place's echo: muted with it, so a muted track's echo goes too. */
  private readonly trackEchoes: Record<HitTrack, GainNode>;
  private readonly trackOuts: Record<HitTrack, Outs>;
  private readonly meters = new Map<HitTrack, AnalyserNode>();
  private readonly bedBus: GainNode;
  /** Gains in series after the beds, each one a thunder's dip at a time (so overlapping thunders each have one). */
  private readonly ducks: Duck[];
  private readonly roll: ConvolverNode | null = null;
  /** What a thunder sends to its echoes (the land's and the roll), and the roll's own level (by the enclosure, the wind). */
  private readonly rollIn: GainNode | null = null;
  private readonly rollOut: GainNode | null = null;
  /** The ranges' echoes (world.land): each in three parts across the view, live with the wind and the air. */
  private readonly landTaps: { echo: LandEcho; cutoff: number; parts: { delay: DelayNode; filter: BiquadFilterNode; gain: GainNode; at: number }[]; flutter: GainNode }[] = [];
  private readonly enclosure: number = 0;
  private landSet = false;
  private readonly sources: AudioScheduledSourceNode[] = [];
  private readonly mix: GainNode;
  private readonly air: BiquadFilterNode;
  private readonly level: GainNode;
  private readonly limiter: DynamicsCompressorNode;
  readonly volume: GainNode;
  /** The soundscape dipped under the gate's alarms and its kawoosh (gate.ts DUCK). */
  private readonly duck: GainNode;
  private readonly echo: ConvolverNode;
  private readonly echoIn: GainNode;
  private readonly nodes: AudioNode[];

  constructor(
    private readonly ctx: BaseAudioContext,
    kit: Kit,
    out: AudioNode,
    private readonly world: SoundWorld,
  ) {
    this.mix = ctx.createGain();
    this.air = ctx.createBiquadFilter();
    this.air.type = 'lowpass';
    this.air.frequency.value = Math.min(20000, world.air.cutoff || 20000);
    this.level = ctx.createGain();
    this.level.gain.value = world.air.level;
    this.limiter = ctx.createDynamicsCompressor();
    // A safety limiter: it keeps a storm's peaks from clipping, and leaves the rest alone.
    this.limiter.threshold.value = -1.5;
    this.limiter.knee.value = 2;
    this.limiter.ratio.value = 12;
    this.limiter.attack.value = 0.002;
    this.limiter.release.value = 0.15;
    this.volume = ctx.createGain();
    this.volume.gain.value = 0;
    this.echoIn = ctx.createGain();
    this.echoIn.gain.value = world.space.send * 3;
    this.echo = ctx.createConvolver();
    this.echo.buffer = kit.impulse(world.space.decay, world.space.brightness, world.seed, world.space.predelay);
    this.echoIn.connect(this.echo);
    this.echo.connect(this.mix);
    this.mix.connect(this.air);
    this.air.connect(this.level);
    this.level.connect(this.limiter);
    this.duck = ctx.createGain();
    this.limiter.connect(this.duck);
    this.duck.connect(this.volume);
    this.volume.connect(out);
    this.bedBus = ctx.createGain();
    this.ducks = Array.from({ length: DUCKS }, () => ({ node: ctx.createGain(), busyUntil: 0, start: 0, step: 0.1, curve: null }));
    let tail: AudioNode = this.bedBus;
    for (const duck of this.ducks) {
      tail.connect(duck.node);
      tail = duck.node;
    }
    tail.connect(this.mix);
    this.outs = { dry: this.bedBus, echo: this.echoIn };
    this.tracks = { thunder: ctx.createGain(), base: ctx.createGain(), life: ctx.createGain(), ground: ctx.createGain() };
    for (const track of Object.values(this.tracks)) track.connect(this.mix);
    this.trackEchoes = { thunder: ctx.createGain(), base: ctx.createGain(), life: ctx.createGain(), ground: ctx.createGain() };
    for (const send of Object.values(this.trackEchoes)) send.connect(this.echoIn);
    const landNodes: AudioNode[] = [];
    // In the open air, a thunder's echoes: the long roll off the land and the cloud base, as long and as strong as
    // the land closes round the gate (world.land.enclosure: a valley among cliffs rolls on, the open sea hardly),
    // and each range's own echo, late (twice its distance over the speed of sound) and dull (the air on the way).
    if (world.kind === 'open') {
      this.enclosure = world.land.enclosure;
      this.rollIn = ctx.createGain();
      this.rollOut = ctx.createGain();
      const roll = landRoll(this.enclosure);
      this.rollOut.gain.value = roll.level;
      this.roll = ctx.createConvolver();
      this.roll.buffer = kit.rollImpulse(THUNDER_TUNING.echoDecay * roll.length, THUNDER_TUNING.echoKnee, world.seed + 1, THUNDER_TUNING.echoDelay, THUNDER_TUNING.echoSwell);
      this.rollIn.connect(this.roll);
      this.roll.connect(this.rollOut);
      this.rollOut.connect(this.tracks.thunder);
      landNodes.push(this.rollIn, this.rollOut, this.roll);
      // (None where no air carries a sound: no thunder is heard there.)
      (world.air.level > 0 ? world.land.echoes : []).forEach((echo, n) => {
        const cutoff = Math.min(16000, airCutoff(2 * echo.distance * world.air.absorb));
        // Its flutter in the wind's turbulence: a slow wander of its loudness, as deep as the wind is strong.
        const flutter = ctx.createGain();
        flutter.gain.value = 0;
        const wander = ctx.createBufferSource();
        wander.buffer = kit.buffer('brown');
        wander.loop = true;
        wander.playbackRate.value = 0.015 + 0.005 * n;
        wander.connect(flutter);
        wander.start(ctx.currentTime, (n * 0.37) % 1);
        this.sources.push(wander);
        landNodes.push(flutter);
        // Three parts across the view (the range is broad: its echo comes from its whole width, a little apart).
        const parts = LAND_PARTS.map(([pan, at]) => {
          const delay = ctx.createDelay(LAND_ECHO_MAX);
          delay.delayTime.value = Math.min(LAND_ECHO_MAX, ((2 * echo.distance * 1000) / 343) * at);
          const filter = ctx.createBiquadFilter();
          filter.type = 'lowpass';
          filter.frequency.value = cutoff;
          const gain = ctx.createGain();
          gain.gain.value = landGain(echo);
          const panner = ctx.createStereoPanner();
          panner.pan.value = pan;
          this.rollIn!.connect(delay);
          delay.connect(filter);
          filter.connect(gain);
          gain.connect(panner);
          panner.connect(this.tracks.thunder);
          flutter.connect(gain.gain);
          landNodes.push(delay, filter, gain, panner);
          return { delay, filter, gain, at };
        });
        this.landTaps.push({ echo, cutoff, parts, flutter });
      });
    }
    this.trackOuts = {
      thunder: { dry: this.tracks.thunder, echo: this.trackEchoes.thunder, ...(this.rollIn ? { roll: this.rollIn } : {}) },
      base: { dry: this.tracks.base, echo: this.trackEchoes.base },
      life: { dry: this.tracks.life, echo: this.trackEchoes.life },
      ground: { dry: this.tracks.ground, echo: this.trackEchoes.ground },
    };
    this.nodes = [this.bedBus, ...this.ducks.map((d) => d.node), ...Object.values(this.tracks), ...Object.values(this.trackEchoes), this.mix, this.air, this.level, this.limiter, this.duck, this.volume, this.echo, this.echoIn, ...landNodes];
  }

  /**
   * The land's echoes live (once a second): the wind's turbulence weakening them, dulling them and making them
   * flutter, more as it blows and gusts (the owner: "shouldn't wind affect the echo too?"); the speed of sound (by
   * the warmth) setting when they come back. (A wind along the way and back cancels on the round trip.)
   */
  setLand(c: Conditions, at: number) {
    if (!this.rollOut) return;
    // The first time at once (a delay that glides bends the pitch of what passes: only slow changes after).
    const first = !this.landSet;
    this.landSet = true;
    const to = (param: AudioParam, value: number, tau: number) => (first ? param.setValueAtTime(value, at) : param.setTargetAtTime(value, at, tau));
    const wind = landInWind(c.wind.speed);
    to(this.rollOut.gain, landRoll(this.enclosure).level * wind.roll, 0.5);
    for (const tap of this.landTaps) {
      const base = landGain(tap.echo) * wind.level;
      to(tap.flutter.gain, base * wind.flutter, 0.5);
      for (const part of tap.parts) {
        to(part.gain.gain, base, 0.5);
        to(part.filter.frequency, tap.cutoff * wind.dull, 0.5);
        to(part.delay.delayTime, Math.min(LAND_ECHO_MAX, ((2 * tap.echo.distance * 1000) / c.speed) * part.at), 4);
      }
    }
  }

  /**
   * The beds (the rain, the wind) make room for a thunder: they dip under it by its loudness over time (dipCurve) and
   * come back as it fades. Each thunder takes a free dip of the six (none free: no dip); thunders that overlap dip the
   * beds as the deepest of them does, not by their sum: each one's dip only adds what the others' don't already.
   */
  duckUnder(at: number, envelope: Float32Array, step = 0.1) {
    const free = this.ducks.find((d) => d.busyUntil <= at);
    if (!free || envelope.length === 0) return;
    const wanted = dipCurve(envelope, step);
    const curve = wanted.map((g, k) => Math.min(1, g / this.dippedAt(at + k * step, free)));
    curve[curve.length - 1] = 1;
    const duration = step * (curve.length - 1);
    free.node.gain.setValueCurveAtTime(curve, at, duration);
    Object.assign(free, { busyUntil: at + duration + 0.01, start: at, step, curve });
  }

  /** How far the other dips hold the beds down at `t` (audio time): their gains together. */
  private dippedAt(t: number, except: Duck): number {
    let gain = 1;
    for (const duck of this.ducks) {
      if (duck === except || !duck.curve) continue;
      const k = (t - duck.start) / duck.step;
      if (k < 0 || k >= duck.curve.length - 1) continue;
      const i = Math.floor(k);
      gain *= duck.curve[i]! + (duck.curve[i + 1]! - duck.curve[i]!) * (k - i);
    }
    return gain;
  }

  /**
   * Plays a hit at `at` (audio time): a thunder through what covers the gate (score.ts thunderThrough: the water, a
   * cave's rock; none under the SGC's mountain), dipping the beds under it.
   */
  playHit(kit: Kit, hit: Hit, at: number) {
    const through = hit.voice === 'thunder' ? thunderThrough(this.world, hit.thunder) : null;
    if (through && through.level <= 0) return;
    const played = playHit(kit, hit, this.trackOuts[trackOf(hit)], at, through);
    this.hitsPlaying.push(played.end);
    // Only a near thunder dips the beds (its nearest part within DIP_NEAR): a distant one never, however strong.
    const near = hit.voice === 'thunder' && (hit.thunder.delay * hit.thunder.speed) / 1000 <= DIP_NEAR;
    if (played.envelope && near) this.duckUnder(at, played.envelope);
  }

  /** A track heard or muted (the viewer's and the tuner's mixer). */
  muteTrack(track: HitTrack, muted: boolean) {
    for (const node of [this.tracks[track], this.trackEchoes[track]]) node.gain.setTargetAtTime(muted ? 0 : 1, this.ctx.currentTime, 0.02);
  }

  /** A track's loudness now (dB of full scale, its RMS over the last 43 ms), measured from the first time it is asked. */
  trackLevel(track: HitTrack): number {
    let meter = this.meters.get(track);
    if (!meter && 'createAnalyser' in this.ctx) {
      meter = (this.ctx as AudioContext).createAnalyser();
      meter.fftSize = 2048;
      this.tracks[track].connect(meter);
      this.meters.set(track, meter);
      this.nodes.push(meter);
    }
    if (!meter) return -Infinity;
    const samples = new Float32Array(meter.fftSize);
    meter.getFloatTimeDomainData(samples);
    let e = 0;
    for (const v of samples) e += v * v;
    return e > 0 ? 10 * Math.log10(e / samples.length) : -Infinity;
  }

  setMix(level: number, cutoff: number, at: number) {
    this.level.gain.setTargetAtTime(level, at, 0.5);
    this.air.frequency.setTargetAtTime(Math.min(20000, cutoff), at, 0.5);
  }

  /**
   * The soundscape under the gate: held at `level` (an alarm sounding: DUCK.alarm, else 1), or dipped at `at` for
   * a moment (the kawoosh) and back.
   */
  setDuck(level: number, at: number) {
    if (this.dipUntil > at) return;
    this.duck.gain.setTargetAtTime(level, at, 0.4);
  }

  dip(level: number, seconds: number, at: number, back: number) {
    this.duck.gain.cancelScheduledValues(at);
    this.duck.gain.setTargetAtTime(level, at, 0.08);
    this.duck.gain.setTargetAtTime(back, at + seconds, 0.6);
    this.dipUntil = at + seconds;
  }

  private dipUntil = 0;

  /** Fades out and takes everything down. */
  close(at: number, after: (fn: () => void, ms: number) => void) {
    this.volume.gain.cancelScheduledValues(at);
    this.volume.gain.setTargetAtTime(0, at, FADE_OUT / 3);
    for (const bed of this.beds.values()) bed.player.stop(at + FADE_OUT + 0.1);
    this.beds.clear();
    for (const source of this.sources) source.stop(at + FADE_OUT + 0.1);
    after(() => {
      for (const node of [...this.nodes, ...this.sources]) node.disconnect();
    }, (FADE_OUT + 0.3) * 1000);
  }
}

/** The one-off sounds' tracks in the mixer. */
export type HitTrack = 'thunder' | 'base' | 'life' | 'ground';
const trackOf = (hit: Hit): HitTrack => (hit.voice === 'thunder' ? 'thunder' : hit.voice === 'song' ? 'life' : hit.voice === 'strike' ? 'ground' : 'base');

/** What the mixer reports (the performance log, the viewer's mixer). */
export type AmbienceReport = {
  on: boolean;
  place: string | null;
  kind: string | null;
  beds: { id: string; voice: BedVoice; level: number; playing: boolean }[];
  /** The one-off sounds' tracks this place has (thunder in the open air, the base's sounds in the gate room): their loudness now (dB), muted or not. */
  tracks: { id: HitTrack; level: number; muted: boolean }[];
  hits: number;
  lastHits: { id: string; voice: string; at: number }[];
};

export type EngineOptions = {
  /** Timers (the tests' fake ones); default setInterval and setTimeout. */
  every?: (fn: () => void, ms: number) => () => void;
  after?: (fn: () => void, ms: number) => void;
};

export class AmbienceEngine {
  private place: Place | null = null;
  private chain: Chain | null = null;
  private kit: Kit;
  private volume = 0.7;
  private stopTimer: (() => void) | null = null;
  private lastBeds: Bed[] = [];
  private lastHits: Hit[] = [];
  private lastKind: string | null = null;
  /** The gate where the player stands (the store's), for its hush, its events and the ducking (gate.ts). */
  private gate: GateState | null = null;
  private lastWorld: SoundWorld | null = null;
  /** A place come after another (travel): the new one fades in after the wormhole's whoosh. */
  private arriving = false;
  private hitCount = 0;
  private muted = new Set<string>();
  private readonly every: (fn: () => void, ms: number) => () => void;
  private readonly after: (fn: () => void, ms: number) => void;

  constructor(
    private readonly ctx: BaseAudioContext,
    private readonly out: AudioNode,
    options: EngineOptions = {},
  ) {
    this.kit = new Kit(ctx);
    this.every =
      options.every ??
      ((fn, ms) => {
        const id = setInterval(fn, ms);
        return () => clearInterval(id);
      });
    this.after = options.after ?? ((fn, ms) => void setTimeout(fn, ms));
  }

  /** The planet to listen to, or none: a new key takes the old one down and builds the new. */
  setPlace(place: Place | null) {
    if (place?.key === this.place?.key) {
      if (place) this.place = place;
      return;
    }
    this.arriving = this.chain !== null && place !== null;
    this.chain?.close(this.ctx.currentTime, this.after);
    this.chain = null;
    this.lastWorld = null;
    this.place = place;
    this.lastBeds = [];
    this.lastHits = [];
    this.hitCount = 0;
    if (place) {
      this.tick();
      this.stopTimer ??= this.every(() => this.tick(), 1000);
    } else {
      this.stopTimer?.();
      this.stopTimer = null;
    }
  }

  setVolume(volume: number) {
    this.volume = volume;
    this.chain?.volume.gain.setTargetAtTime(volume, this.ctx.currentTime, FADE_IN / 3);
  }

  /** The viewer's mixer: beds muted by id. */
  setMuted(ids: Iterable<string>) {
    this.muted = new Set(ids);
    this.applyMutes();
  }

  private applyMutes() {
    if (!this.chain) return;
    for (const track of ['thunder', 'base', 'life', 'ground'] as const) this.chain.muteTrack(track, this.muted.has(track));
  }

  /** Once a second: the beds of the moment, the hits of the next seconds. */
  tick() {
    const place = this.place;
    // A context suspended (Safari after a call, before the first click) holds its clock: nothing is scheduled.
    if (!place || this.ctx.state !== 'running') return;
    const now = place.now();
    const { world, env, conditions: weather } = place.at(now);
    // The wildlife hushed by the gate (gate.ts hushOf): from its first chevron, back a minute or two after it is idle.
    const conditions = { ...weather, hush: hushOf(this.gate, now) };
    this.lastKind = world.kind;
    this.lastWorld = world;
    const at = this.ctx.currentTime;
    if (!this.chain) {
      this.chain = new Chain(this.ctx, this.kit, this.out, world);
      // Arriving through the gate: the new world fades in after the wormhole's whoosh, over a few seconds.
      if (this.arriving) this.chain.volume.gain.setTargetAtTime(this.volume, at + ARRIVAL_DELAY, ARRIVAL_FADE);
      else this.chain.volume.gain.setTargetAtTime(this.volume, at, FADE_IN);
      this.arriving = false;
      this.chain.hitsUntil = now;
      this.applyMutes();
    }
    const chain = this.chain;
    chain.setDuck(alarmSounds(this.gate, world.kind === 'gateRoom') ? DUCK.alarm : 1, at);
    const mix = mixOf(world, conditions);
    chain.setMix(mix.level, mix.cutoff, at);
    chain.setLand(conditions, at);
    this.playBeds(chain, bedsOf(world, conditions), now, at, world.air.level);
    // A timer come late (a busy page) skips past the hits it missed rather than play them all at once.
    const from = Math.max(chain.hitsUntil, now);
    const to = now + LOOKAHEAD;
    const hits = hitsBetween(env, world, conditions, from, to);
    chain.hitsUntil = to;
    chain.hitsPlaying = chain.hitsPlaying.filter((end) => end > at);
    for (const hit of hits) {
      if (chain.hitsPlaying.length >= MAX_HITS) break;
      const when = at + (hit.at - now) / 1000;
      chain.playHit(this.kit, hit, when);
      this.hitCount++;
      this.lastHits = [...this.lastHits.slice(-9), hit];
    }
  }

  private playBeds(chain: Chain, beds: Bed[], now: number, at: number, air: number) {
    this.lastBeds = beds;
    const heard = beds
      .filter((b) => b.level * air >= AUDIBLE && !this.muted.has(b.id))
      .sort((a, b) => b.level - a.level)
      .slice(0, MAX_BEDS);
    const wanted = new Map(heard.map((b) => [b.id, b]));
    for (const bed of heard) {
      let playing = chain.beds.get(bed.id);
      if (!playing) {
        playing = { player: startBed(this.kit, bed.voice, chain.outs, at, bed), level: 0, quietSince: null };
        chain.beds.set(bed.id, playing);
      }
      playing.player.set(bed.level, bed.params, at);
      playing.level = bed.level;
      playing.quietSince = null;
    }
    for (const [id, playing] of chain.beds) {
      if (wanted.has(id)) continue;
      if (playing.quietSince === null) {
        playing.quietSince = now;
        playing.player.set(0, {}, at);
        playing.level = 0;
      } else if (now - playing.quietSince >= LINGER) {
        playing.player.stop(at);
        chain.beds.delete(id);
      }
    }
  }

  /**
   * The gate where the player stands (the store's, as it changes): its stir startles the wildlife (a flurry of wings
   * and alarm calls), its opening is the kawoosh (its gust, the soundscape dipped under it); its state hushes the
   * wildlife on each tick.
   */
  setGate(gate: GateState | null, heard = true) {
    const events = heard ? gateEvents(this.gate, gate) : [];
    this.gate = gate;
    const chain = this.chain;
    const place = this.place;
    const world = this.lastWorld;
    if (!chain || !place || !world || this.ctx.state !== 'running' || events.length === 0) return;
    const now = place.now();
    for (const event of events) {
      const hits = event === 'startle' ? startleHits(world, now) : kawooshHits(world, now);
      for (const hit of hits) this.play(hit);
      if (event === 'kawoosh') chain.dip(DUCK.kawoosh, DUCK.kawooshSeconds, this.ctx.currentTime, alarmSounds(gate, world.kind === 'gateRoom') ? DUCK.alarm : 1);
    }
  }

  /** Plays a hit at its moment (`hit.at`, server time; now if past): the sound tuner's thunder on demand. */
  play(hit: Hit) {
    const chain = this.chain;
    const place = this.place;
    if (!chain || !place || this.ctx.state !== 'running') return;
    const at = this.ctx.currentTime + Math.max(0, (hit.at - place.now()) / 1000);
    chain.playHit(this.kit, hit, at);
    this.hitCount++;
    this.lastHits = [...this.lastHits.slice(-9), hit];
  }

  /** Takes everything down (the ambience turned off, the page left). */
  dispose() {
    this.setPlace(null);
  }

  report(): AmbienceReport {
    const playing = this.chain?.beds;
    return {
      on: this.place !== null,
      place: this.place?.key ?? null,
      kind: this.place ? this.lastKind : null,
      beds: this.lastBeds.map((b) => ({ id: b.id, voice: b.voice, level: Math.round(b.level * 1000) / 1000, playing: Boolean(playing?.get(b.id) && playing.get(b.id)!.level > 0) })),
      tracks: (this.lastKind === 'gateRoom' ? (['base'] as const) : this.lastKind === null ? [] : (['thunder', 'life', 'ground'] as const)).map((id) => ({
        id,
        level: this.chain ? Math.round(10 * this.chain.trackLevel(id)) / 10 : -Infinity,
        muted: this.muted.has(id),
      })),
      hits: this.hitCount,
      lastHits: this.lastHits.map((h) => ({ id: h.id, voice: h.voice, at: h.at })),
    };
  }
}
