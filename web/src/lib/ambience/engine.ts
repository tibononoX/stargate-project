// The soundscape's mixer (docs/SOUND_PLAN.md): once a second it asks the score (score.ts) for the beds of the moment
// and the hits of the next seconds; it builds a bed's voice when it becomes audible and takes it down when it has been
// silent a while, follows the levels, and schedules each hit at its exact moment on the audio clock. Everything of a
// planet goes through one chain: the air's dullness and loudness, a limiter, the ambience's volume; leaving a planet
// fades it and takes it all down. A plain timer (the soundscape draws nothing: no frame clock).
import type { Environment, WeatherKind } from '@stargate/shared';
import { groundWetness, isSeasonal, seasonNow, seasonVariant, systemMs, weatherAt } from '@stargate/shared';
import { AUDIBLE, bedsOf, conditionsAt, hitsBetween, mixOf, type Bed, type BedVoice, type Conditions, type Hit } from './score.ts';
import { Kit, playHit, startBed, type BedPlayer, type Outs } from './voices.ts';
import { soundWorld, type SoundWorld } from './world.ts';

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
export function farStormAt(env: Environment, seed: number, moment: number, weather?: WeatherKind): number {
  const period = systemMs(env);
  let storm = 0;
  // Any lightning there means a thunderstorm (most of a planet's own are mild: a tenth or two of full strength).
  for (const k of [-0.06, -0.03, 0.03, 0.06]) storm = Math.max(storm, Math.min(1, 3 * weatherAt(env, seed, moment + k * period, weather).lightning) * (Math.abs(k) < 0.04 ? 0.9 : 0.6));
  const towers = weatherAt(env, seed, moment, weather).layers.convective;
  return Math.min(1, Math.max(storm, 0.6 * Math.min(1, Math.max(0, (towers - 0.5) / 0.4))));
}

/**
 * A planet's place, from its environment through the year (as stored) and its seed: in its season's look as the scene
 * shows it (PlanetScene: shared seasonNow, seasonVariant), its ground (snow, wetness, puddles) and far storms taken
 * every 15 s. `earth`: the SGC's gate room. `weather`, `time`: the scene viewer's forced weather and frozen moment
 * (the wind's gusts and the hits keep the real time).
 */
export function planetPlace(options: { key: string; now: () => number; env: Environment; seed: number; earth?: boolean; weather?: WeatherKind; time?: number }): Place {
  const { env: yearRound, seed, earth = false, weather, time } = options;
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
      if (world.kind === 'open' && (!ground || Math.abs(moment - ground.at) > 15_000)) ground = { at: moment, ...groundWetness(env, seed, moment, weather), farStorm: farStormAt(env, seed, moment, weather) };
      const conditions = conditionsAt(world, env, now, moment, { ...(weather ? { weather } : {}), ...(ground ? { ground, farStorm: ground.farStorm } : {}) });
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

type Playing = { player: BedPlayer; level: number; quietSince: number | null };

/** One planet's chain: its voices, its echo, its air, its limiter, its volume. */
class Chain {
  readonly beds = new Map<string, Playing>();
  hitsUntil = 0;
  hitsPlaying: number[] = [];
  /** The beds' way in (which dips under a close strike) and the hits'. */
  readonly outs: Outs;
  readonly hitOuts: Outs;
  private readonly bedBus: GainNode;
  private readonly mix: GainNode;
  private readonly air: BiquadFilterNode;
  private readonly level: GainNode;
  private readonly limiter: DynamicsCompressorNode;
  readonly volume: GainNode;
  private readonly echo: ConvolverNode;
  private readonly echoIn: GainNode;
  private readonly nodes: AudioNode[];

  constructor(
    private readonly ctx: BaseAudioContext,
    kit: Kit,
    out: AudioNode,
    world: SoundWorld,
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
    this.echo.buffer = kit.impulse(world.space.decay, world.space.brightness, world.seed);
    this.echoIn.connect(this.echo);
    this.echo.connect(this.mix);
    this.mix.connect(this.air);
    this.air.connect(this.level);
    this.level.connect(this.limiter);
    this.limiter.connect(this.volume);
    this.volume.connect(out);
    this.bedBus = ctx.createGain();
    this.bedBus.connect(this.mix);
    this.outs = { dry: this.bedBus, echo: this.echoIn };
    this.hitOuts = { dry: this.mix, echo: this.echoIn };
    this.nodes = [this.bedBus, this.mix, this.air, this.level, this.limiter, this.volume, this.echo, this.echoIn];
  }

  /**
   * A close strike's crack stands out: everything else dips under it (by up to 12 dB for one overhead) and comes back
   * over a second or so, as the ear does after a bang.
   */
  duck(at: number, crack: number) {
    const gain = this.bedBus.gain;
    gain.setTargetAtTime(1 - 0.75 * crack, at, 0.004);
    gain.setTargetAtTime(1, at + 0.2 + 0.25 * crack, 0.5);
  }

  /** Plays a hit at `at` (audio time): a close strike ducks the rest. */
  playHit(kit: Kit, hit: Hit, at: number) {
    if (hit.voice === 'thunder' && hit.thunder.crack > 0) this.duck(at, hit.thunder.crack);
    this.hitsPlaying.push(playHit(kit, hit, this.hitOuts, at));
  }

  setMix(level: number, cutoff: number, at: number) {
    this.level.gain.setTargetAtTime(level, at, 0.5);
    this.air.frequency.setTargetAtTime(Math.min(20000, cutoff), at, 0.5);
  }

  /** Fades out and takes everything down. */
  close(at: number, after: (fn: () => void, ms: number) => void) {
    this.volume.gain.cancelScheduledValues(at);
    this.volume.gain.setTargetAtTime(0, at, FADE_OUT / 3);
    for (const bed of this.beds.values()) bed.player.stop(at + FADE_OUT + 0.1);
    this.beds.clear();
    after(() => {
      for (const node of this.nodes) node.disconnect();
    }, (FADE_OUT + 0.3) * 1000);
  }
}

/** What the mixer reports (the performance log, the viewer's mixer). */
export type AmbienceReport = {
  on: boolean;
  place: string | null;
  kind: string | null;
  beds: { id: string; voice: BedVoice; level: number; playing: boolean }[];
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
    this.chain?.close(this.ctx.currentTime, this.after);
    this.chain = null;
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
  }

  /** Once a second: the beds of the moment, the hits of the next seconds. */
  tick() {
    const place = this.place;
    // A context suspended (Safari after a call, before the first click) holds its clock: nothing is scheduled.
    if (!place || this.ctx.state !== 'running') return;
    const now = place.now();
    const { world, env, conditions } = place.at(now);
    this.lastKind = world.kind;
    const at = this.ctx.currentTime;
    if (!this.chain) {
      this.chain = new Chain(this.ctx, this.kit, this.out, world);
      this.chain.volume.gain.setTargetAtTime(this.volume, at, FADE_IN);
      this.chain.hitsUntil = now;
    }
    const chain = this.chain;
    const mix = mixOf(world, conditions);
    chain.setMix(mix.level, mix.cutoff, at);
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
        playing = { player: startBed(this.kit, bed.voice, chain.outs, at), level: 0, quietSince: null };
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
      hits: this.hitCount,
      lastHits: this.lastHits.map((h) => ({ id: h.id, voice: h.voice, at: h.at })),
    };
  }
}
