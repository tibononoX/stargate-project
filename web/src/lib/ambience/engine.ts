// The soundscape's mixer (docs/SOUND_PLAN.md): once a second it asks the score (score.ts) for the beds of the moment
// and the hits of the next seconds; it builds a bed's voice when it becomes audible and takes it down when it has been
// silent a while, follows the levels, and schedules each hit at its exact moment on the audio clock. Everything of a
// planet goes through one chain: the air's dullness and loudness, a limiter, the ambience's volume; leaving a planet
// fades it and takes it all down. A plain timer (the soundscape draws nothing: no frame clock).
import type { Environment, GateState, WeatherKind } from '@stargate/shared';
import { groundWetness, isSeasonal, seasonNow, seasonVariant, systemMs, weatherAt } from '@stargate/shared';
import { AUDIBLE, bedsOf, conditionsAt, hitsBetween, landInWind, landRoll, mixOf, stormLoud, thunderThrough, thundersBetween, type Bed, type BedVoice, type Conditions, type Hit, type Through } from './score.ts';
import { THUNDER_TUNING, airCutoff } from './thunder.ts';
import { CEILING_CURVE, Graph, Kit, byBlock, chain, to, type BedPlayer, type Outs } from './kit.ts';
import type { Rendered, Roll } from './render.ts';
import type { Renderer } from './renderer.ts';
import { THUNDER_LOUDNESS, figuresOf, makeThunder, playHit, playThunder, startBed, type Played } from './voices.ts';
import { soundWorld, speedOfSound, type LandEcho, type SoundWorld } from './world.ts';
import { DUCK, alarmSounds, gateEvents, gusts, hushOf, kawooshHits, startleHits, underStorm } from './gate.ts';
import { WHEN } from '../vortex.ts';
import { BODY, foleyOf, loudnessOf, stripKey, stripsFor, type FoleyMoment, type FoleyPiece } from './foley.ts';
import { stripOf, type FoleyStrip } from './foleySounds.ts';
import { tweakWeather, type WeatherTweaks } from '../weatherTweaks.ts';
import type { CharacterCue } from '../character/cues.ts';
import { DRIVE_TRIM, LAYERS, MUFFLE, driveMix, type CraftState } from './craft.ts';
import { CraftVoice } from './craftVoice.ts';
import { CRAFT_SHOTS, SHOT_CLEAR, SHOT_TRIM, type CraftShot } from './craftShots.ts';

/** A planet to listen to: its world (in its season's look) and conditions at each moment. */
export type Place = {
  /** Changes when the place does (another planet, another look forced): the old one is taken down, the new built. */
  key: string;
  /** The server's time (ms): the hits are its moments. */
  now(): number;
  /** The world and the conditions at `now` (server time, ms). */
  at(now: number): { world: SoundWorld; env: Environment; conditions: Conditions };
  /** A page's switch, not a journey (the viewer's, the sound tester's): heard at once, not after the wormhole's whoosh. */
  prompt?: boolean;
  /** The sound tester's: only these layers, and no sound of the place's own but those played by hand (`play`, the gate's). */
  beds?(): Bed[];
  /**
   * In a 3D world (spatial/around.ts): what lives and grows round the ear, each from where it is: its beds, each spread over the sides round the
   * ear (amplitudes), and its hits due in [from, to), each from its way; none of it in `at`'s world. Heard through the sounds round the ear
   * (`placeAround`); without them, all of it here, as the 2D game would have it.
   */
  around?(c: Conditions, from: number, to: number): { beds: Around<Bed>[]; hits: Around<Hit>[] };
};

/** A bed or a hit heard round the ear in a 3D world: its amplitude on each side (spatial/around.ts `Placed`). */
export type Around<T> = { of: T; sides: number[] };

/** The mix by hand (mix.ts): the one saved for the game, or the sound tester's. */
export type MixByHand = {
  /** How many dB over what the game plays: a layer, a one-off sound. */
  bed(bed: Bed): number;
  hit(hit: Hit): number;
  /** One of the characters' sounds, by what it is of. */
  foley?(strip: FoleyStrip): number;
  /** How much of the game's dips (1: as they are, 0: none): the beds' under a close thunder, the soundscape's under the gate's alarms and kawoosh. */
  dip: number;
  gateDip: number;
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
 * every 15 s. `earth`: the SGC's gate room. `weather`, `time`: the scene viewer's forced weather and frozen moment (or Play in 3D's moment, as its clock goes)
 * (the wind's gusts and the hits keep the real time); `tweaks`: its weather set by hand (lib/weatherTweaks.ts, the
 * viewer's weather editor), heard as the scene shows it: the rain, the wind, the lightning and its thunder, the far
 * storms (the ground stays the weather's own, as the scene's does).
 */
export function planetPlace(options: { key: string; now: () => number; env: Environment; seed: number; earth?: boolean; weather?: WeatherKind; time?: number | (() => number); tweaks?: WeatherTweaks; prompt?: boolean }): Place {
  const { env: yearRound, seed, earth = false, weather, time } = options;
  const tweaks = options.tweaks && Object.keys(options.tweaks).length > 0 ? options.tweaks : undefined;
  let look: { variant: string | undefined; env: Environment; world: SoundWorld } | null = null;
  let ground: { at: number; snow: number; wet: number; puddles: number; farStorm: number } | null = null;
  return {
    key: options.key,
    now: options.now,
    ...(options.prompt ? { prompt: true } : {}),
    at(now) {
      const moment = typeof time === 'function' ? time() : (time ?? now);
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

/** At most this many beds play (a violent storm's two with them), and this many hits at once: the quietest go first. */
export const MAX_BEDS = 12;
export const MAX_HITS = 32;
/** At most this many of the characters' sounds at once, the other players' this many of them: a quieter one gives way to a louder. */
export const MAX_FOLEY = 30;
export const MAX_OTHERS = 14;
/** A character's sound whose strip of takes was still being made is dropped when it comes later than this (s): a step out of step is worse than none. */
const FOLEY_LATE = 0.07;
/** Under this one is not played at all (about -76 dB). */
const FOLEY_FAINT = 0.00015;
/** How far ahead the hits are scheduled (ms): a timer a little late still finds them in time. */
const LOOKAHEAD = 2500;
/**
 * How far ahead the thunders are made (ms), and how many wait ready at most: when a cell breaks out several come within
 * a second or two, and one made late would lose its crack.
 */
const THUNDER_AHEAD = 10_000;
const THUNDERS_READY = 6;
/** How long a bed stays silent before its voice is taken down (ms). */
const LINGER = 4000;
/** The fade in (a time constant, s: about three to full), and out on leaving a planet (s). */
const FADE_IN = 1;
const PROMPT_FADE = 0.25;
const FADE_OUT = 0.6;
/** Arriving through the gate: the new world comes in after the wormhole's whoosh (s), over a few seconds (a time constant). */
const ARRIVAL_DELAY = 0.8;
const ARRIVAL_FADE = 1.2;

type Playing = { player: BedPlayer; level: number; quietSince: number | null };
/** The beds' gain under the thunders now: the curve it follows from `start` (audio time), a point a `step`; 1 before and after. */
type Dip = { start: number; step: number; values: Float32Array };

/** The most the beds dip under a thunder (dB): under a full-strength blast (voices.ts THUNDER_LOUDNESS). */
export const DIP_MOST = 8;
/**
 * The quietest thunder the beds make room for (dB under a full-strength blast): only a heavy, loud one, close (the
 * owner, 2026-12-05: "rain and wind should be damped only by heavier, louder strikes, not distant ones").
 */
export const DIP_FLOOR = -12;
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
export function dipCurve(envelope: Float32Array, step = 0.1, most = DIP_MOST): Float32Array {
  const back = Math.exp(-step / DIP_RELEASE);
  const tail = Math.ceil((5 * DIP_RELEASE) / step);
  const curve = new Float32Array(envelope.length + tail + 1);
  let held = 0;
  for (let k = 0; k < curve.length - 1; k++) {
    held = Math.max(envelope[k] ?? 0, held * back);
    const db = 20 * Math.log10(Math.max(1e-9, held / THUNDER_LOUDNESS));
    const share = Math.min(1, Math.max(0, (db - DIP_FLOOR) / -DIP_FLOOR));
    curve[k] = 10 ** ((-most * share ** 1.2) / 20);
  }
  curve[curve.length - 1] = 1;
  return curve;
}

/** A range that answers a thunder: its nodes while an echo of its sounds (three parts across the view, live with the wind), and those echoes. */
type LandTap = { echo: LandEcho; cutoff: number; n: number; playing: { end: number; stop(at: number): void }[]; live: { graph: Graph; parts: { filter: BiquadFilterNode; gain: GainNode }[]; flutter: GainNode } | null };
/** A range's echo to come: a thunder's own sound again, from one part of the range, at `at` (audio time). */
type LandReply = { at: number; tap: LandTap; part: number; buffer: AudioBuffer; gain: number };

/**
 * The limiter's own gain, under its threshold (Web Audio's compressor makes up for what it may take: measured the same
 * at every level, in Chrome and Firefox): what doesn't go through it plays at it too.
 */
export const LIMITER_GAIN = 1.05669;
/** The tracks that can come near full scale (a close strike, a far volcano's boom): through the limiter, which sleeps while they are silent. */
const LOUD: readonly HitTrack[] = ['thunder', 'ground'];

/** One planet's chain: its voices, its echo, its air, its limiter, its volume. */
class Chain {
  readonly beds = new Map<string, Playing>();
  hitsUntil = 0;
  hitsPlaying: { end: number; stop?: (at: number) => void }[] = [];
  private closed = false;
  /** The beds' way in (which dips under a close strike) and the hits'. */
  readonly outs: Outs;
  /** The one-off sounds' tracks: thunder (its long echo with it), the base's far sounds in the gate room, life's phrases, the water's and the ground's events. */
  readonly tracks: Partial<Record<HitTrack, GainNode>> = {};
  /** Each track's send into the place's echo: muted with it, so a muted track's echo goes too. */
  private readonly trackEchoes: Partial<Record<HitTrack, GainNode>> = {};
  private readonly meters = new Map<HitTrack, AnalyserNode>();
  private readonly bedBus: GainNode;
  /** A violent storm's beds (tempest.ts), through the limiter: they can come near full scale. Built at the first. */
  private stormBus: GainNode | null = null;
  /** The beds' dip under the thunders (bedBus's gain, and stormBus's). */
  private dipped: Dip | null = null;
  /** A thunder's roll off the land and the cloud base (rendered with it): its figures, and its level live (by the enclosure, the wind). */
  private readonly roll: Roll | null = null;
  private readonly rollOut: GainNode | null = null;
  /** The ranges' echoes (world.land): each in three parts across the view, live with the wind and the air. */
  private readonly landTaps: LandTap[] = [];
  private replies: LandReply[] = [];
  /** The wind on the echoes and the speed of sound, as last set (setLand). */
  private land = { wind: landInWind(0), speed: 343 };
  private readonly enclosure: number = 0;
  private landSet = false;
  /** Through the planet's air (the highs it lets through, its loudness): the mix, and the loud tracks on their way to the limiter. */
  private readonly mix: { air: BiquadFilterNode; level: GainNode; water: BiquadFilterNode | null };
  private readonly loud: { air: BiquadFilterNode; level: GainNode; water: BiquadFilterNode | null };
  readonly volume: GainNode;
  /** The characters' sounds (built at the first): through the same air and water as everything, but there at once on arriving, as the player steps out of the gate. */
  private foley: { through: ReturnType<Chain['throughAir']>; volume: GainNode; placed: GainNode; body: BiquadFilterNode; bones: GainNode } | null = null;
  /** In a 3D world, where the characters' sounds go out through the air: the sound placed there (spatial/scene.ts), which carries them to the ear. */
  private foleyTo: AudioNode | null = null;
  private foleyPlaying: { end: number; loud: number; own: boolean; gain: AudioParam; stop(at: number): void }[] = [];
  /** The soundscape dipped under the gate's alarms and its kawoosh (gate.ts DUCK). */
  private readonly duck: GainNode;
  /**
   * In a 3D world, the sounds round the ear (spatial/around.ts): each side's way through the air (as the mix's), under the gate (as `duck`), at the
   * volume (as `volume`), into its sound; built as they are first given.
   */
  private lanes: { in: GainNode; through: ReturnType<Chain['throughAir']>; duck: GainNode; volume: GainNode }[] | null = null;
  /** The beds round the ear playing, each into its share of each side (`spread`). */
  readonly around = new Map<string, Playing & { in: GainNode; spread: GainNode[] }>();
  /** What carried a hit or a bed round the ear, taken down once it is over. */
  private aroundDone: { end: number; nodes: AudioNode[] }[] = [];
  /** What the volume was last sent to. */
  private volumeTo = 0;
  private readonly echo: ConvolverNode;
  private readonly echoIn: GainNode;
  private readonly nodes: AudioNode[];

  constructor(
    private readonly ctx: BaseAudioContext,
    private readonly kit: Kit,
    private readonly out: AudioNode,
    private readonly world: SoundWorld,
  ) {
    this.mix = this.throughAir(LIMITER_GAIN);
    this.loud = this.throughAir(1);
    // A safety limiter: it keeps a storm's peaks from clipping, and leaves the rest alone.
    const limiter = ctx.createDynamicsCompressor();
    limiter.threshold.value = -1.5;
    limiter.knee.value = 2;
    limiter.ratio.value = 12;
    limiter.attack.value = 0.002;
    limiter.release.value = 0.15;
    this.volume = ctx.createGain();
    this.volume.gain.value = 0;
    this.echoIn = ctx.createGain();
    this.echoIn.gain.value = world.space.send * 3;
    this.echo = ctx.createConvolver();
    const { decay, brightness, predelay } = world.space;
    kit.once({ kind: 'echo', rate: ctx.sampleRate, decay, brightness, seed: world.seed, salt: 227, ...(predelay === undefined ? {} : { predelay }) }, (_, buffer) => {
      if (!this.closed) this.echo.buffer = buffer;
    });
    this.echoIn.connect(this.echo);
    this.echo.connect(this.mix.air);
    this.duck = ctx.createGain();
    this.mix.level.connect(this.duck);
    this.loud.level.connect(limiter);
    limiter.connect(this.duck);
    this.duck.connect(this.volume);
    this.volume.connect(out);
    this.bedBus = ctx.createGain();
    this.bedBus.connect(this.mix.air);
    this.outs = {
      dry: this.bedBus,
      echo: this.echoIn,
      storm: () => {
        if (!this.stormBus) {
          this.stormBus = ctx.createGain();
          this.stormBus.connect(this.loud.air);
          // (All of it through the limiter from now on: together they come near full scale.)
          this.mix.level.disconnect(this.duck);
          this.mix.level.connect(limiter);
          const half = ctx.createGain();
          half.gain.value = 0.5;
          const ceiling = ctx.createWaveShaper();
          ceiling.curve = CEILING_CURVE;
          limiter.disconnect(this.duck);
          limiter.connect(half);
          half.connect(ceiling);
          ceiling.connect(this.duck);
          this.nodes.push(this.stormBus, half, ceiling);
        }
        return this.stormBus;
      },
    };
    for (const track of world.kind === 'gateRoom' ? (['base'] as const) : (['thunder', 'life', 'ground'] as const)) {
      (this.tracks[track] = ctx.createGain()).connect(LOUD.includes(track) ? this.loud.air : this.mix.air);
      (this.trackEchoes[track] = ctx.createGain()).connect(this.echoIn);
    }
    // In the open air, a thunder's echoes: the long roll off the land and the cloud base, as long and as strong as
    // the land closes round the gate (world.land.enclosure: a valley among cliffs rolls on, the open sea hardly),
    // and each range's own echo, late (twice its distance over the speed of sound) and dull (the air on the way).
    if (world.kind === 'open') {
      this.enclosure = world.land.enclosure;
      this.rollOut = ctx.createGain();
      const roll = landRoll(this.enclosure);
      this.rollOut.gain.value = roll.level;
      const { echoDecay, echoKnee, echoDelay, echoSwell } = THUNDER_TUNING;
      this.roll = { decay: echoDecay * roll.length, knee: echoKnee, seed: world.seed + 1, predelay: echoDelay, swell: echoSwell };
      this.rollOut.connect(this.tracks.thunder!);
      // (None where no air carries a sound: no thunder is heard there.)
      (world.air.level > 0 ? world.land.echoes : []).forEach((echo, n) => {
        this.landTaps.push({ echo, cutoff: Math.min(16000, airCutoff(2 * echo.distance * world.air.absorb)), n, playing: [], live: null });
      });
    }
    this.nodes = [this.bedBus, ...Object.values(this.tracks), ...Object.values(this.trackEchoes), this.mix.air, this.mix.level, this.loud.air, this.loud.level, limiter, this.duck, this.volume, this.echo, this.echoIn, ...(this.rollOut ? [this.rollOut] : []), ...[this.mix.water, this.loud.water].filter((n) => n !== null)];
  }

  /** A way through the planet's air, or its sea: the highs it lets through, its loudness. */
  private throughAir(gain: number) {
    const { ctx, world } = this;
    const air = ctx.createBiquadFilter();
    air.type = 'lowpass';
    air.frequency.value = Math.min(20000, world.air.cutoff || 20000);
    byBlock(air.frequency);
    const level = ctx.createGain();
    level.gain.value = world.air.level * gain;
    // Under the sea, twice over: water muffles far more steeply than any air.
    const water = world.kind === 'undersea' ? ctx.createBiquadFilter() : null;
    if (water) {
      water.type = 'lowpass';
      water.frequency.value = air.frequency.value;
      air.connect(water);
      water.connect(level);
    } else air.connect(level);
    return { air, level, water };
  }

  /** The characters' way out. */
  private footsteps() {
    if (this.foley) return this.foley;
    const { ctx } = this;
    const heard = this.muted.has('character') ? 0 : 1;
    const gain = (value: number) => {
      const node = ctx.createGain();
      node.gain.value = value;
      return node;
    };
    const through = this.throughAir(LIMITER_GAIN);
    const volume = gain(this.foleyVolume);
    // (Through the air into a 3D world's sound, at the same volume: `placeFoley`.)
    const placed = gain(this.foleyVolume);
    const track = (this.tracks.character = gain(heard));
    const echo = (this.trackEchoes.character = gain(heard));
    chain(track, through.air);
    through.level.connect(this.foleyTo ? placed : volume);
    if (this.foleyTo) placed.connect(this.foleyTo);
    volume.connect(this.out);
    chain(echo, this.echoIn);
    // Through his own boots and bones: whatever the air, next to nothing but the blow itself.
    const body = ctx.createBiquadFilter();
    body.type = 'lowpass';
    body.frequency.value = BODY.cutoff;
    const bones = gain(heard);
    chain(body, bones, volume);
    this.nodes.push(track, echo, volume, placed, body, bones, through.air, through.level, ...(through.water ? [through.water] : []));
    this.foley = { through, volume, placed, body, bones };
    return this.foley;
  }

  /**
   * Where the characters' sounds go out through the air: into a 3D world's sound placed where they are (spatial/scene.ts: as far, as late, from
   * where they are), or out as the 2D game has them (none). What comes through their bodies stays theirs.
   */
  placeFoley(to: AudioNode | null) {
    if (to === this.foleyTo) return;
    this.foleyTo = to;
    const f = this.foley;
    if (!f) return;
    f.through.level.disconnect();
    f.through.level.connect(to ? f.placed : f.volume);
    f.placed.disconnect();
    if (to) f.placed.connect(to);
  }

  /** The other players' steps under the cap, and the player's own: whether this one can play, the quietest of the others' stopped for it if need be. */
  private room(own: boolean, loud: number, now: number): boolean {
    this.foleyPlaying = this.foleyPlaying.filter((p) => p.end > now);
    const others = this.foleyPlaying.filter((p) => !p.own);
    if (this.foleyPlaying.length < MAX_FOLEY && (own || others.length < MAX_OTHERS)) return true;
    const least = others.reduce<(typeof others)[number] | null>((a, b) => (a && a.loud <= b.loud ? a : b), null);
    if (!least || (!own && least.loud >= 0.8 * loud)) return false;
    least.gain.setTargetAtTime(0, now, 0.006);
    least.stop(now + 0.03);
    this.foleyPlaying = this.foleyPlaying.filter((p) => p !== least);
    return true;
  }

  /** One of a character's sounds, now: a take cut out of its strip, once the strip is made. */
  playFoley(piece: FoleyPiece, own: boolean) {
    const loud = loudnessOf(piece) * Math.max(this.world.air.level, piece.body);
    if (loud < FOLEY_FAINT) return;
    const at = this.ctx.currentTime + piece.after;
    // (Never the same take twice running.)
    const key = stripKey(piece.strip);
    const { takes } = stripOf(piece.strip);
    const take = takes > 1 && this.lastTake.get(key) === piece.take ? (piece.take + 1) % takes : piece.take;
    this.lastTake.set(key, take);
    this.kit.rendered(key, { kind: 'foley', strip: piece.strip }, (buffer) => {
      const now = this.ctx.currentTime;
      if (this.closed || now - at > FOLEY_LATE || !this.room(own, loud, now)) return;
      const { body } = this.footsteps();
      const g = new Graph(this.ctx, this.kit);
      const gain = g.gain(piece.level);
      const start = Math.max(at, now);
      const end = start + piece.seconds;
      const whole = stripOf(piece.strip).seconds;
      g.slice(buffer, start, take * whole, piece.seconds * piece.pace, piece.pace).connect(gain);
      // (Cut short, a skid: faded, not chopped.)
      if (piece.seconds * piece.pace < whole - 0.01) gain.gain.setTargetAtTime(0, end - 0.08, 0.025);
      let last: AudioNode = gain;
      if (piece.cutoff < 15000) chain(gain, (last = g.filter('lowpass', piece.cutoff)));
      const panner = g.panner(piece.pan);
      const wet = g.gain(piece.echo);
      chain(last, panner, this.tracks.character!);
      chain(panner, wet, this.trackEchoes.character!);
      if (piece.body > 0) chain(panner, g.gain(piece.body), body);
      g.stop(end);
      this.foleyPlaying.push({ end, loud, own, gain: gain.gain, stop: (t) => g.stop(t) });
    });
  }

  /** The strips a ground needs, made ready as someone first stands on it. */
  readyFoley(strips: FoleyStrip[], key: string) {
    if (this.foleyReady.has(key)) return;
    this.foleyReady.add(key);
    for (const strip of strips) this.kit.rendered(stripKey(strip), { kind: 'foley', strip }, () => {});
  }

  private readonly foleyReady = new Set<string>();
  private readonly lastTake = new Map<string, number>();
  private readonly muted = new Set<HitTrack>();
  private foleyVolume = 0;

  /** The characters' sounds playing now. */
  get foleySounding(): number {
    return this.foleyPlaying.filter((p) => p.end > this.ctx.currentTime).length;
  }

  /** The soundscape's volume, for the characters' sounds: theirs at once. */
  setFoleyVolume(volume: number) {
    this.foleyVolume = volume;
    for (const node of [this.foley?.volume, this.foley?.placed]) node?.gain.setTargetAtTime(volume, this.ctx.currentTime, 0.05);
  }

  /**
   * The land's echoes live (once a second): the wind's turbulence weakening them, dulling them and making them
   * flutter, more as it blows and gusts (the owner: "shouldn't wind affect the echo too?"); the speed of sound (by
   * the warmth) setting when they come back. (A wind along the way and back cancels on the round trip.)
   */
  setLand(c: Conditions, at: number) {
    if (!this.rollOut) return;
    this.land = { wind: landInWind(c.wind.speed), speed: c.speed };
    const loudness = landRoll(this.enclosure).level * this.land.wind.roll;
    // The first time at once.
    if (!this.landSet) this.rollOut.gain.setValueAtTime(loudness, at);
    else to(this.rollOut.gain, loudness, at, 1.5);
    this.landSet = true;
    for (const tap of this.landTaps) this.setTap(tap, (param, value) => to(param, value, at, 1.5));
  }

  private setTap(tap: LandTap, set: (param: AudioParam, value: number) => void) {
    if (!tap.live) return;
    const { wind } = this.land;
    const base = landGain(tap.echo) * wind.level;
    set(tap.live.flutter.gain, base * wind.flutter);
    for (const part of tap.live.parts) {
      set(part.gain.gain, base);
      set(part.filter.frequency, tap.cutoff * wind.dull);
    }
  }

  /**
   * The ranges' echoes of a thunder played at `at`: its own sound again from each part of each range, after twice the
   * range's distance over the speed of sound (held until it is due: a range at 9 km answers 50 s later).
   */
  private answer(at: number, played: Played, send: number) {
    for (const tap of this.landTaps) {
      LAND_PARTS.forEach(([, late], part) => {
        this.replies.push({ at: at + ((2 * tap.echo.distance * 1000) / this.land.speed) * late, tap, part, buffer: played.buffer!, gain: played.gain! * send });
      });
    }
    this.playReplies(this.ctx.currentTime);
  }

  /** Starts the echoes due in the next seconds, each range's nodes built for them and taken down after. */
  playReplies(now: number) {
    const due = this.replies.filter((r) => r.at < now + LOOKAHEAD / 1000);
    if (due.length > 0) this.replies = this.replies.filter((r) => !due.includes(r));
    for (const { at, tap, part, buffer, gain } of due) {
      tap.live ??= this.buildTap(tap, now);
      // (Each its own graph: gone with its thunder's buffer when it ends, however long the storm.)
      const graph = new Graph(this.ctx, this.kit);
      chain(graph.once(buffer, at), graph.gain(gain), tap.live.parts[part]!.filter);
      const end = at + buffer.duration + 0.05;
      graph.stop(end);
      tap.playing.push({ end, stop: (t) => graph.stop(t) });
    }
    for (const tap of this.landTaps) {
      tap.playing = tap.playing.filter((reply) => reply.end + 0.5 > now);
      if (!tap.live || tap.playing.length > 0) continue;
      tap.live.graph.stop(now);
      tap.live = null;
    }
  }

  private buildTap(tap: LandTap, now: number): NonNullable<LandTap['live']> {
    const graph = new Graph(this.ctx, this.kit);
    // Its flutter in the wind's turbulence: a slow wander of its loudness, as deep as the wind is strong.
    const flutter = graph.gain();
    graph.loop('brown', now, 0.015 + 0.005 * tap.n).connect(flutter);
    // Three parts across the view (the range is broad: its echo comes from its whole width, a little apart).
    const parts = LAND_PARTS.map(([pan]) => {
      const filter = graph.filter('lowpass', tap.cutoff);
      const gain = graph.gain();
      chain(filter, gain, graph.panner(pan), this.tracks.thunder!);
      flutter.connect(gain.gain);
      return { filter, gain };
    });
    tap.live = { graph, parts, flutter };
    this.setTap(tap, (param, value) => (param.value = value));
    return tap.live;
  }

  /**
   * The beds (the rain, the wind) make room for a thunder: they dip under it by its loudness over time (dipCurve) and
   * come back as it fades. Thunders that overlap dip the beds as the deepest of them does, not by their sum.
   */
  duckUnder(at: number, envelope: Float32Array, step = 0.1) {
    // (One come late, its sound begun: from where it is.)
    const now = this.ctx.currentTime;
    const gone = Math.max(0, Math.ceil((now - at) / step - 1e-6));
    if (gone >= envelope.length) return;
    const dip = { start: at + gone * step, step, values: dipCurve(envelope.subarray(gone), step, DIP_MOST * this.dipShare) };
    const before = this.dipped;
    if (before && dip.start < before.start) {
      // One that comes before those already written: they are laid over it, each falling at its own moment.
      for (const bus of this.beddings) bus.gain.cancelScheduledValues(dip.start);
      this.dipped = null;
      this.lay(dip);
      this.lay(before);
    } else this.lay(dip);
  }

  private get beddings(): GainNode[] {
    return this.stormBus ? [this.bedBus, this.stormBus] : [this.bedBus];
  }

  /** Lays a dip over those that began before it: the deepest at each moment. */
  private lay({ start, step, values: wanted }: Dip) {
    const before = this.dipped;
    const until = before ? before.start + before.step * (before.values.length - 1) : 0;
    const values = new Float32Array(Math.max(wanted.length, Math.ceil((until - start) / step) + 1));
    for (let k = 0; k < values.length; k++) values[k] = Math.min(wanted[k] ?? 1, dippedAt(before, start + k * step));
    values[values.length - 1] = 1;
    for (const { gain } of this.beddings) {
      // Whatever was to come from here on written again with this one's, from where it is then.
      gain.cancelScheduledValues(start);
      if (before && start > before.start && start < until) gain.linearRampToValueAtTime(dippedAt(before, start), start);
      gain.setValueAtTime(values[0]!, start);
      for (let k = 1; k < values.length; k++) {
        // (Nothing to say while it stays at 1.)
        if (values[k] === 1 && values[k - 1] === 1 && (values[k + 1] ?? 1) === 1) continue;
        gain.linearRampToValueAtTime(values[k]!, start + k * step);
      }
    }
    this.dipped = { start, step, values };
  }

  /**
   * Plays a hit at `at` (audio time): a thunder, once rendered, through what covers the gate (score.ts thunderThrough:
   * the water, a cave's rock; none under the SGC's mountain), dipping the beds under it, answered by the ranges.
   */
  playHit(hit: Hit, at: number) {
    const track = trackOf(hit);
    const [dry, echo] = [this.tracks[track], this.trackEchoes[track]];
    if (!dry || !echo) return;
    if (hit.voice !== 'thunder') {
      this.hitsPlaying.push(playHit(this.kit, hit, { dry, echo }, at));
      return;
    }
    const th = hit.thunder;
    const through = thunderThrough(this.world, th);
    if (through && through.level <= 0) return;
    const playing: { end: number; stop?: (at: number) => void } = { end: at + 10 };
    this.hitsPlaying.push(playing);
    this.made(hit, through, (made, buffer) => {
      if (this.closed) return;
      const played = playThunder(this.kit, { dry, echo, ...(this.rollOut ? { roll: this.rollOut } : {}) }, at, th, through, made, buffer);
      Object.assign(playing, played);
      // Only a near thunder dips the beds (its nearest part within DIP_NEAR): a distant one never, however strong.
      if ((th.water ? th.distance : (th.delay * th.speed) / 1000) <= DIP_NEAR) this.duckUnder(at, played.envelope!);
      if (this.roll) this.answer(at, played, figuresOf(th).echo);
    });
  }

  /** The thunders made ahead, by their flash and where it struck: made, or whoever waits for it. */
  private readonly ready = new Map<string, { until: number; out?: [Rendered, AudioBuffer]; use?: (out: Rendered, buffer: AudioBuffer) => void }>();

  /** Makes a thunder ahead of its moment `at` (audio time). */
  prepare(hit: ThunderHit, at: number) {
    for (const [key, kept] of this.ready) if (kept.until < this.ctx.currentTime) this.ready.delete(key);
    const key = flashKey(hit);
    const through = thunderThrough(this.world, hit.thunder);
    if (this.ready.has(key) || this.ready.size >= THUNDERS_READY || (through && through.level <= 0)) return;
    const kept: { until: number; out?: [Rendered, AudioBuffer]; use?: (out: Rendered, buffer: AudioBuffer) => void } = { until: at + 1 };
    this.ready.set(key, kept);
    makeThunder(this.kit, hit.thunder, through, this.roll, (out, buffer) => (kept.use ? kept.use(out, buffer) : (kept.out = [out, buffer])));
  }

  /** A thunder for `use`: the one made ahead, or made now. */
  private made(hit: ThunderHit, through: Through | null, use: (out: Rendered, buffer: AudioBuffer) => void) {
    const kept = this.ready.get(flashKey(hit));
    if (!kept) return makeThunder(this.kit, hit.thunder, through, this.roll, use);
    this.ready.delete(flashKey(hit));
    if (kept.out) use(...kept.out);
    else kept.use = use;
  }

  /** A track heard or muted (the viewer's and the tuner's mixer). */
  muteTrack(track: HitTrack, muted: boolean) {
    this.muted[muted ? 'add' : 'delete'](track);
    for (const node of [this.tracks[track], this.trackEchoes[track], track === 'character' ? this.foley?.bones : undefined]) node?.gain.setTargetAtTime(muted ? 0 : 1, this.ctx.currentTime, 0.02);
  }

  /** A track's loudness now (dB of full scale, its RMS over the last 43 ms), measured from the first time it is asked. */
  trackLevel(track: HitTrack): number {
    const from = this.tracks[track];
    if (!from) return -Infinity;
    let meter = this.meters.get(track);
    if (!meter && 'createAnalyser' in this.ctx) {
      meter = (this.ctx as AudioContext).createAnalyser();
      meter.fftSize = 2048;
      from.connect(meter);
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

  setMix(level: number, cutoff: number, at: number, hush = 0) {
    if (this.foley) {
      // (Snow hushes what is near far less.)
      to(this.foley.through.level.gain, this.world.air.level * LIMITER_GAIN * (1 - 0.1 * hush), at, 1.5);
      to(this.foley.through.air.frequency, Math.min(20000, Math.max(300, this.world.air.cutoff) * (1 - 0.2 * hush)), at, 1.5);
    }
    to(this.mix.level.gain, level * LIMITER_GAIN, at, 1.5);
    to(this.loud.level.gain, level, at, 1.5);
    for (const { air } of [this.mix, this.loud, ...(this.lanes ?? []).map((l) => l.through)]) to(air.frequency, Math.min(20000, cutoff), at, 1.5);
    for (const lane of this.lanes ?? []) to(lane.through.level.gain, level * LIMITER_GAIN, at, 1.5);
  }

  /** The soundscape's volume, sent to `volume` from `at` (audio time), so fast (s): its way out's and its sides'. */
  fadeTo(volume: number, at: number, seconds: number) {
    this.volumeTo = volume;
    for (const node of [this.volume, ...(this.lanes ?? []).map((l) => l.volume)]) node.gain.setTargetAtTime(volume, at, seconds);
  }

  /** Its level under the gate: its way out's and its sides'. */
  private get ducks(): AudioParam[] {
    return [this.duck.gain, ...(this.lanes ?? []).map((l) => l.duck.gain)];
  }

  /**
   * Where what is round the ear goes out in a 3D world (spatial/around.ts): into the sounds round it (spatial/scene.ts emitters, side by side as
   * around.ts `sideWay` has them), each through the air as the rest; none: nowhere (the engine plays it all here).
   */
  placeAround(to: readonly AudioNode[] | null) {
    const { ctx } = this;
    if (this.lanes) for (const lane of this.lanes) lane.volume.disconnect();
    if (!to) return;
    if (!this.lanes || this.lanes.length !== to.length) {
      const at = ctx.currentTime;
      this.lanes = to.map(() => {
        const lane = { in: ctx.createGain(), through: this.throughAir(LIMITER_GAIN), duck: ctx.createGain(), volume: ctx.createGain() };
        lane.through.level.gain.value = this.mix.level.gain.value;
        lane.through.air.frequency.value = this.mix.air.frequency.value;
        lane.duck.gain.value = this.duck.gain.value;
        lane.duck.gain.setTargetAtTime(this.duckedTo, at, 0.1);
        lane.volume.gain.value = this.volume.gain.value;
        lane.volume.gain.setTargetAtTime(this.volumeTo, at, 0.1);
        chain(lane.in, lane.through.air);
        chain(lane.through.level, lane.duck, lane.volume);
        this.nodes.push(lane.in, lane.through.air, lane.through.level, lane.duck, lane.volume, ...(lane.through.water ? [lane.through.water] : []));
        return lane;
      });
    }
    this.lanes.forEach((lane, k) => lane.volume.connect(to[k]!));
  }

  /** Whether what is round the ear has its sounds. */
  get placing(): boolean {
    return this.lanes !== null;
  }

  /** The beds round the ear now (`Place.around`), each into its share of each side: built as they are heard, taken down once silent a while. */
  playAround(beds: readonly Around<Bed>[], now: number, at: number) {
    this.aroundDone = this.aroundDone.filter((d) => {
      if (d.end > at) return true;
      for (const node of d.nodes) node.disconnect();
      return false;
    });
    const lanes = this.lanes;
    const wanted = new Set<string>();
    if (lanes)
      for (const { of: bed, sides } of beds) {
        wanted.add(bed.id);
        let playing = this.around.get(bed.id);
        if (!playing) {
          const input = this.ctx.createGain();
          const spread = lanes.map((lane) => {
            const g = this.ctx.createGain();
            g.gain.value = 0;
            chain(input, g, lane.in);
            return g;
          });
          playing = { player: startBed(this.kit, bed.voice, { dry: input, echo: this.echoIn }, at, bed), level: 0, quietSince: null, in: input, spread };
          this.around.set(bed.id, playing);
        }
        playing.player.set(bed.level, bed.params, at);
        playing.spread.forEach((g, k) => to(g.gain, sides[k] ?? 0, at, 0.6));
        playing.level = bed.level;
        playing.quietSince = null;
      }
    for (const [id, playing] of this.around) {
      if (wanted.has(id)) continue;
      if (playing.quietSince === null) {
        playing.quietSince = now;
        playing.player.set(0, {}, at);
        playing.level = 0;
      } else if (now - playing.quietSince >= LINGER) {
        playing.player.stop(at);
        this.around.delete(id);
        this.aroundDone.push({ end: at + 1, nodes: [playing.in, ...playing.spread] });
      }
    }
  }

  /** A hit round the ear (`Place.around`) at `at` (audio time), into its share of each side. */
  playPlaced(hit: Hit, sides: readonly number[], at: number) {
    const lanes = this.lanes;
    if (!lanes || hit.voice === 'thunder') return;
    const input = this.ctx.createGain();
    const nodes: AudioNode[] = [input];
    sides.forEach((share, k) => {
      if (share < 0.001) return;
      const g = this.ctx.createGain();
      g.gain.value = share;
      chain(input, g, lanes[k]!.in);
      nodes.push(g);
    });
    const played = playHit(this.kit, hit, { dry: input, echo: this.trackEchoes[trackOf(hit)] ?? this.echoIn }, at);
    this.hitsPlaying.push(played);
    this.aroundDone.push({ end: played.end + 0.5, nodes });
  }

  /**
   * The soundscape under the gate: held at `level` (an alarm sounding: DUCK.alarm, else 1), or dipped at `at` for
   * a moment (the kawoosh) and back.
   */
  setDuck(level: number, at: number) {
    if (this.dipUntil > at || level === this.duckedTo) return;
    this.duckedTo = level;
    for (const duck of this.ducks) duck.setTargetAtTime(level, at, 0.4);
  }

  dip(level: number, seconds: number, at: number, back: number) {
    for (const duck of this.ducks) {
      duck.cancelScheduledValues(at);
      duck.setTargetAtTime(level, at, 0.08);
      duck.setTargetAtTime(back, at + seconds, 0.6);
    }
    this.dipUntil = at + seconds;
    this.duckedTo = back;
  }

  /** How much of the beds' dip under a thunder (MixByHand). */
  dipShare = 1;
  private dipUntil = 0;
  private duckedTo = 1;

  /** Fades out and takes everything down. */
  close(at: number, after: (fn: () => void, ms: number) => void) {
    for (const volume of [this.volume, ...(this.lanes ?? []).map((l) => l.volume)]) {
      volume.gain.cancelScheduledValues(at);
      volume.gain.setTargetAtTime(0, at, FADE_OUT / 3);
    }
    for (const node of [this.foley?.volume, this.foley?.placed]) node?.gain.setTargetAtTime(0, at, FADE_OUT / 6);
    for (const step of this.foleyPlaying) if (step.end > at + FADE_OUT) step.stop(at + FADE_OUT);
    for (const bed of [...this.beds.values(), ...this.around.values()]) bed.player.stop(at + FADE_OUT + 0.1);
    this.beds.clear();
    for (const bed of this.around.values()) this.aroundDone.push({ end: 0, nodes: [bed.in, ...bed.spread] });
    this.around.clear();
    // What is still sounding too (a thunder rolls on for most of a minute: its buffer let go).
    for (const hit of this.hitsPlaying) if (hit.end > at) hit.stop?.(at + FADE_OUT + 0.1);
    for (const tap of this.landTaps) {
      for (const reply of tap.playing) if (reply.end > at) reply.stop(at + FADE_OUT + 0.1);
      tap.live?.graph.stop(at + FADE_OUT + 0.1);
    }
    this.replies = [];
    this.closed = true;
    after(() => {
      for (const node of [...this.nodes, ...this.aroundDone.flatMap((d) => d.nodes)]) node.disconnect();
    }, (FADE_OUT + 0.3) * 1000);
  }
}

/** How far a dip holds the beds down at `t` (audio time). */
function dippedAt(dip: Dip | null, t: number): number {
  if (!dip) return 1;
  const k = (t - dip.start) / dip.step;
  if (k < 0 || k >= dip.values.length - 1) return 1;
  const i = Math.floor(k);
  return dip.values[i]! + (dip.values[i + 1]! - dip.values[i]!) * (k - i);
}

/** The one-off sounds' tracks in the mixer. */
export type HitTrack = 'thunder' | 'base' | 'life' | 'ground' | 'character';
type ThunderHit = Extract<Hit, { voice: 'thunder' }>;
/** A thunder made ahead: its flash and, to the kilometre, where it struck (the air and the cloud drift a little from one second to the next: no reason to make it again). */
const flashKey = ({ id, thunder }: ThunderHit) => `${id}:${Math.round(thunder.distance)}`;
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
  /** How many of them sound now, and how many of the characters' sounds. */
  sounding: number;
  steps: number;
  lastHits: { id: string; voice: string; at: number; hit: Hit }[];
};

export type EngineOptions = {
  /** Timers (the tests' fake ones); default setInterval and setTimeout. */
  every?: (fn: () => void, ms: number) => () => void;
  after?: (fn: () => void, ms: number) => void;
  /** Who renders the buffers (renderer.ts): the page's worker, or in place (the tests, the offline checks). */
  renderer?: Renderer;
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
  private byHand: MixByHand | null = null;
  private readonly every: (fn: () => void, ms: number) => () => void;
  private readonly after: (fn: () => void, ms: number) => void;

  constructor(
    private readonly ctx: BaseAudioContext,
    private readonly out: AudioNode,
    options: EngineOptions = {},
  ) {
    this.kit = new Kit(ctx, options.renderer);
    this.every =
      options.every ??
      ((fn, ms) => {
        const id = setInterval(fn, ms);
        return () => clearInterval(id);
      });
    this.after = options.after ?? ((fn, ms) => void setTimeout(fn, ms));
  }

  /** The place it plays (its key), or none. */
  get playing(): string | null {
    return this.place?.key ?? null;
  }

  /** The planet to listen to, or none: a new key takes the old one down and builds the new. */
  setPlace(place: Place | null) {
    if (place?.key === this.place?.key) {
      // (The sound tester's layers by hand: heard at once, not at the next tick.)
      const now = place?.beds !== this.place?.beds;
      if (place) this.place = place;
      if (now) this.tick();
      return;
    }
    this.arriving = this.chain !== null && place !== null && !place.prompt;
    this.chain?.close(this.ctx.currentTime, this.after);
    this.chain = null;
    this.lastWorld = null;
    this.me = null;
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
    this.chain?.fadeTo(volume, this.ctx.currentTime, FADE_IN / 3);
    this.chain?.setFoleyVolume(volume);
    this.craftBus?.volume.gain.setTargetAtTime(volume, this.ctx.currentTime, 0.05);
  }

  /** The viewer's mixer: beds muted by id. */
  setMuted(ids: Iterable<string>) {
    this.muted = new Set(ids);
    this.applyMutes();
  }

  /** The sound tester's mix by hand, or the game's own again (null): heard at once, a thunder's dip from the next one. */
  setByHand(mix: MixByHand | null) {
    this.byHand = mix;
    if (this.chain && this.place) this.tick();
  }

  /** The soundscape's level under the gate's sounds (gate.ts DUCK), as much of it as the mix by hand wants. */
  private under(level: number): number {
    return level ** (this.byHand?.gateDip ?? 1);
  }

  /** How loud the storm is (score.ts stormLoud), as of the last tick. */
  private stormy = 0;
  /** Where the soundscape is held under the gate: an alarm's, a dialling's in a storm. */
  private held(gate: GateState | null, world: SoundWorld): number {
    return this.under((alarmSounds(gate, world.kind === 'gateRoom') ? DUCK.alarm : 1) * underStorm(gate, this.stormy));
  }

  /** A hit as the mix by hand has it. */
  private mixed(hit: Hit): Hit {
    const k = 10 ** ((this.byHand?.hit(hit) ?? 0) / 20);
    if (k === 1) return hit;
    return hit.voice === 'thunder' ? { ...hit, thunder: { ...hit.thunder, level: hit.thunder.level * k } } : { ...hit, level: hit.level * k };
  }

  private applyMutes() {
    if (!this.chain) return;
    for (const track of ['thunder', 'base', 'life', 'ground', 'character'] as const) this.chain.muteTrack(track, this.muted.has(track));
  }

  /** The mixer's own work on the page's thread so far (ms), and its longest (the performance log). */
  readonly work = { ticks: 0, ms: 0, longest: 0 };

  /** Once a second: the beds of the moment, the hits of the next seconds. */
  tick() {
    const start = performance.now();
    this.mixNow();
    const ms = performance.now() - start;
    this.work.ticks++;
    this.work.ms += ms;
    this.work.longest = Math.max(this.work.longest, ms);
  }

  private mixNow() {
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
      if (this.arriving) this.chain.fadeTo(this.volume, at + ARRIVAL_DELAY, ARRIVAL_FADE);
      else this.chain.fadeTo(this.volume, at, place.prompt ? PROMPT_FADE : FADE_IN);
      this.arriving = false;
      this.chain.setFoleyVolume(this.volume);
      this.chain.placeFoley(this.foleyTo);
      this.chain.placeAround(this.aroundTo);
      this.chain.hitsUntil = now;
      this.applyMutes();
    }
    const chain = this.chain;
    chain.dipShare = this.byHand?.dip ?? 1;
    this.stormy = world.kind === 'open' ? stormLoud(conditions) : 0;
    chain.setDuck(this.held(this.gate, world), at);
    const mix = mixOf(world, conditions);
    chain.setMix(mix.level, mix.cutoff, at, mix.hush);
    // What a throat sounds like by the gas in it, at a body's warmth.
    this.foleyNow = { celsius: conditions.weather.temperature, breath: world.air.level > 0 ? Math.min(1.35, Math.max(0.75, speedOfSound(env.atmosphere, 37) / 353)) : 1 };
    chain.setLand(conditions, at);
    const byHand = this.byHand;
    const handed = (bed: Bed) => (byHand ? { ...bed, level: bed.level * 10 ** (byHand.bed(bed) / 20) } : bed);
    // A timer come late (a busy page) skips past the hits it missed rather than play them all at once.
    const from = Math.max(chain.hitsUntil, now);
    const to = now + LOOKAHEAD;
    // What is round the ear in a 3D world: from where it is, through the sounds round the ear; without them, here (each as loud as all its sides).
    const round = place.around && !place.beds ? place.around(conditions, from, to) : null;
    const placed = round && chain.placing ? round : null;
    const whole = (p: Around<Bed>): Bed => ({ ...p.of, level: p.of.level * Math.hypot(...p.sides) });
    const wholeHit = (p: Around<Hit>): Hit => (p.of.voice === 'thunder' ? p.of : { ...p.of, level: p.of.level * Math.hypot(...p.sides) });
    const beds = [...(place.beds?.() ?? bedsOf(world, conditions)), ...(round && !placed ? round.beds.map(whole) : [])];
    const heard = beds.map(handed);
    this.playBeds(chain, heard, now, at, world.air.level);
    const aroundBeds = (placed?.beds ?? []).map((p) => ({ ...p, of: handed(p.of) })).filter((p) => p.of.level * Math.hypot(...p.sides) * world.air.level >= AUDIBLE && !this.muted.has(p.of.id));
    chain.playAround(aroundBeds, now, at);
    this.lastBeds = [...heard, ...aroundBeds.map((p) => p.of)];
    const hits = place.beds ? [] : [...hitsBetween(env, world, conditions, from, to), ...(round && !placed ? round.hits.map(wholeHit) : [])].sort((a, b) => a.at - b.at);
    chain.hitsUntil = to;
    chain.playReplies(at);
    chain.hitsPlaying = chain.hitsPlaying.filter((hit) => hit.end > at);
    for (const hit of hits) {
      if (chain.hitsPlaying.length >= MAX_HITS) break;
      const when = at + (hit.at - now) / 1000;
      chain.playHit(this.mixed(hit), when);
      this.hitCount++;
      this.lastHits = [...this.lastHits.slice(-9), hit];
    }
    for (const { of: hit, sides } of placed?.hits ?? []) {
      if (chain.hitsPlaying.length >= MAX_HITS) break;
      chain.playPlaced(this.mixed(hit), sides, at + (hit.at - now) / 1000);
      this.hitCount++;
      this.lastHits = [...this.lastHits.slice(-9), hit];
    }
    if (!place.beds) for (const hit of thundersBetween(env, world, conditions, to, now + THUNDER_AHEAD)) chain.prepare(hit, at + (hit.at - now) / 1000);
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
      const hits = event === 'startle' ? startleHits(world, now) : gusts(gate) ? kawooshHits(world, now) : [];
      for (const hit of hits) this.play(hit);
      if (event === 'kawoosh') chain.dip(this.under(DUCK.kawoosh * 10 ** (-this.stormy / 20)), DUCK.kawooshSeconds, this.ctx.currentTime + WHEN.sound / 1000, this.held(gate, world));
    }
  }

  /** Where the player's own character was last heard, and the moment as the characters' sounds need it. */
  private me: { x: number; y: number; z: number } | null = null;
  private foleyNow: FoleyMoment = { celsius: 15, breath: 1 };

  /** Where the characters' sounds go out in a 3D world (Chain `placeFoley`), or none: the 2D game's ear. */
  private foleyTo: AudioNode | null = null;
  placeFoley(to: AudioNode | null) {
    this.foleyTo = to;
    this.chain?.placeFoley(to);
  }

  /**
   * A craft's drive (craft.ts, craftVoice.ts), at the soundscape's volume; none: taken down. The one sound not through the place: the same wherever the ear
   * is, whatever the air, near or far (the owner, 2026-12-14: "The jumper's sound can ignore atmosphere density and spread, make it a static sound it
   * plays all the time ... because spaceship needs sound to sound cool").
   */
  private craftVoice: CraftVoice | null = null;
  /**
   * Where all of it goes: muffled from inside it, its highs cut (MUFFLE: "make a "muffled" effect letting mostly the lows in when in cockpit view, full
   * sounds for when you're outside"), at the soundscape's volume, out.
   */
  private craftBus: { input: GainNode; muffle: BiquadFilterNode[]; volume: GainNode } | null = null;
  private busForCraft() {
    if (this.craftBus) return this.craftBus;
    const input = this.ctx.createGain();
    const muffle = [0, 1].map(() => Object.assign(this.ctx.createBiquadFilter(), { type: 'lowpass' as const }));
    for (const f of muffle) (f.frequency.value = MUFFLE.open), (f.Q.value = MUFFLE.q);
    const volume = this.ctx.createGain();
    volume.gain.value = this.volume;
    input.connect(muffle[0]!).connect(muffle[1]!).connect(volume).connect(this.out);
    return (this.craftBus = { input, muffle, volume });
  }
  craft(state: CraftState | null) {
    const at = this.ctx.currentTime;
    if (state) {
      this.readyCraft();
      for (const f of this.busForCraft().muffle) f.frequency.setTargetAtTime(state.inside ? MUFFLE.cutoff : MUFFLE.open, at, MUFFLE.glide);
    }
    if (!state?.on) {
      this.craftVoice?.stop(at);
      this.craftVoice = null;
      return;
    }
    if (!this.craftVoice) {
      this.craftVoice = new CraftVoice(this.ctx, this.kit, LAYERS, at);
      this.craftVoice.out.connect(this.busForCraft().input);
    }
    this.craftVoice.set(driveMix(state), at);
  }

  /** A moment of a craft (craftShots.ts: powered on or off, its pods or its ramp moving), played as its drive is, through the same muffle but its ramp's (SHOT_CLEAR), not through the place. */
  craftPlay(shot: CraftShot) {
    const at = this.ctx.currentTime;
    const made = CRAFT_SHOTS[shot];
    const g = new Graph(this.ctx, this.kit);
    const trim = g.gain(10 ** ((DRIVE_TRIM + SHOT_TRIM[shot]) / 20));
    const bus = this.busForCraft();
    trim.connect(SHOT_CLEAR.has(shot) ? bus.volume : bus.input);
    g.made(`craft:${shot}`, { kind: 'made', made, rate: this.ctx.sampleRate, seed: 1 }, at, 1, () => g.stop(Math.max(at, this.ctx.currentTime) + made.length + 0.2)).connect(trim);
  }
  /** Its moments made ahead, once a craft is there: heard on time the first time. */
  private craftReady = false;
  private readyCraft() {
    if (this.craftReady) return;
    this.craftReady = true;
    for (const [shot, made] of Object.entries(CRAFT_SHOTS)) this.kit.rendered(`craft:${shot}`, { kind: 'made', made, rate: this.ctx.sampleRate, seed: 1 }, () => {});
  }

  /** Where what is round the ear goes out in a 3D world (Chain `placeAround`), or none. */
  private aroundTo: readonly AudioNode[] | null = null;
  placeAround(to: readonly AudioNode[] | null) {
    this.aroundTo = to;
    this.chain?.placeAround(to);
  }

  /** What a character does (lib/character/cues.ts), heard now. */
  cue(cue: CharacterCue) {
    const { chain, lastWorld: world } = this;
    if (!chain || !world || this.ctx.state !== 'running' || this.volume === 0) return;
    const own = cue.who === '';
    if (own) this.me = { x: cue.x, y: cue.y, z: cue.z };
    for (const piece of foleyOf(cue, world, this.foleyNow, this.me, this.foleyTo !== null)) {
      const byHand = this.byHand?.foley?.(piece.strip) ?? 0;
      chain.playFoley(byHand ? { ...piece, level: piece.level * 10 ** (byHand / 20) } : piece, own);
    }
    if (own) {
      const strips = stripsFor(cue.surface, cue.wet, this.foleyNow.celsius);
      chain.readyFoley(strips, strips.map(stripKey).join());
    }
  }

  /** Plays a hit at its moment (`hit.at`, server time; now if past): the sound tuner's thunder on demand. */
  play(hit: Hit) {
    const chain = this.chain;
    const place = this.place;
    if (!chain || !place || this.ctx.state !== 'running') return;
    const at = this.ctx.currentTime + Math.max(0, (hit.at - place.now()) / 1000);
    chain.playHit(this.mixed(hit), at);
    this.hitCount++;
    this.lastHits = [...this.lastHits.slice(-9), hit];
  }

  /** Takes everything down (the ambience turned off, the page left). */
  dispose() {
    this.craft(null);
    this.setPlace(null);
  }

  report(metered = true): AmbienceReport {
    const playing = this.chain?.beds;
    return {
      on: this.place !== null,
      place: this.place?.key ?? null,
      kind: this.place ? this.lastKind : null,
      beds: this.lastBeds.map((b) => ({ id: b.id, voice: b.voice, level: Math.round(b.level * 1000) / 1000, playing: Boolean(((p) => p && p.level > 0)(playing?.get(b.id) ?? this.chain?.around.get(b.id))) })),
      tracks: ([...(this.lastKind === 'gateRoom' ? (['base'] as const) : this.lastKind === null ? [] : (['thunder', 'life', 'ground'] as const)), ...(this.chain?.tracks.character ? (['character'] as const) : [])]).map((id) => ({
        id,
        level: this.chain && metered ? Math.round(10 * this.chain.trackLevel(id)) / 10 : -Infinity,
        muted: this.muted.has(id),
      })),
      hits: this.hitCount,
      sounding: this.chain?.hitsPlaying.length ?? 0,
      steps: this.chain?.foleySounding ?? 0,
      lastHits: this.lastHits.map((h) => ({ id: h.id, voice: h.voice, at: h.at, hit: h })),
    };
  }
}
