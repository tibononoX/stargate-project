// The AudioManager: Web Audio, every sound fetched and decoded once, one master volume (the player's: every sound of
// the game under it, its slider on an audio taper, lib/volume.ts) over its buses: the gate's sounds, the page's own
// (the chat's bell) and the planets' soundscapes (lib/ambience/, their share of the master). Browsers only let a page
// play sound after the player interacts with it, so the context starts on the first click or key; until then one-off
// sounds are dropped, and loops and the soundscape are remembered, then started.
import type { GateState } from '@stargate/shared';
import { AmbienceEngine, type AmbienceReport, type MixByHand, type Place } from './ambience/engine.ts';
import { GAME_MIX, gameMix } from './ambience/mix.ts';
import { IRIS_MUFFLE, OPEN_GATE, gatePlaceOf, type GatePlace } from './ambience/gate.ts';
import type { Hit } from './ambience/score.ts';
import { bufferOf } from './ambience/kit.ts';
import type { Rendered } from './ambience/render.ts';
import { inPlace, pageRenderer, type Renderer } from './ambience/renderer.ts';
import type { SoundWorld } from './ambience/world.ts';
import { SpatialScene, type Emitter, type Hearing } from './spatial/scene.ts';
import { AS_AT_HAND, type At } from './spatial/paths.ts';
import type { CraftState } from './ambience/craft.ts';
import type { CraftShot } from './ambience/craftShots.ts';
import { AROUND, AROUND_ECHOES, RING, SIDES, sideWay } from './spatial/around.ts';
import { onCue } from './character/cues.ts';
import { KEY_SPAN, strokeOf, type KeyStroke } from './keyboard/clicks.ts';
import { LOOPS, cueSound } from './sounds.ts';
import { startsSooner } from './soundDelay.ts';
import { TunnelSound } from './wormhole/tunnelSound.ts';
import { WORMHOLE_SOUND } from './wormhole/sound.ts';
import { seededRandom } from '@stargate/shared/random';

const FILES = import.meta.glob('../assets/sounds/**/*.mp3', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;
const urlOf = (key: string) => FILES[`../assets/sounds/${key}.mp3`];

/** A one-off sound more than this late (still loading) is skipped rather than played out of step. */
const MAX_LATE_MS = 400;
/** A key's click more than this after the finger is left out. */
const KEY_LATE_MS = 120;
/** Every recorded sound's key (the sound tester's library). */
export const SOUND_KEYS: readonly string[] = Object.keys(FILES).map((path) => path.slice('../assets/sounds/'.length, -'.mp3'.length));
/** How long at volume 0 before the soundscape is taken down (ms): a slider dragged through it changes nothing. */
const SILENT_MS = 5000;

/**
 * The gate's sounds' level (the gate, the DHD, the alarms) against the files as recorded: 0.2, about 14 dB down (the
 * owner, 2026-12-05: "the gate's sounds are too loud, halve their volume at least": 0.4; 2026-12-06: "lower the base
 * gate sound by half again"). The page's own (the chat's bell, ui/) keep theirs.
 */
export const GATE_LEVEL = 0.2;
/** Which bus a sound plays on: the page's own (ui/: the chat's bell) or the gate's (the gate, the DHD, the alarms). */
export const busOf = (key: string): 'gate' | 'ui' => (key.startsWith('ui/') ? 'ui' : 'gate');

/** How much less of the place's echo what is at hand has than the gate. */
const NEAR_ECHO = 0.4;
/** Where a 3D world's sound is when it is nowhere (no DHD on the chart, nobody walking): beyond any sound's way. */
const NOWHERE: At = { x: 1e7, y: 0, z: 0 };
/**
 * How much of its place's own echo the gate keeps in a 3D world: none in the open air, where the land heard round the ear is its echo (spatial/;
 * the owner, 2026-12-11: the 2D game's echo there "absurdly reverberated"); all of it under the sea, in a cave or a room, whose walls the 3D world
 * does not have yet.
 */
export const diffuseIn3d = (world: SoundWorld | null) => (!world || world.kind === 'open' ? 0 : 1);

type Playing = { source: AudioBufferSourceNode };
/** What lets the page sound: the browser waits for one of them. */
const GESTURES = ['pointerdown', 'click', 'keydown'] as const;

/**
 * The gate's sounds through the place (docs/SOUND_PLAN.md, phase 5; ambience/gate.ts gatePlaceOf), from its bus (`from`)
 * to the master (`to`): straight out at the place's level and through its air (the highs it keeps), and a share into
 * the place's own echo, through two echoes crossfaded when the place changes (a new one is never swapped in under a
 * sound still ringing); and the wormhole's hum through the iris on its way in (`wormhole`), dull and faint while it is
 * shut (IRIS_MUFFLE). What is at hand (`near`: the SGC's keyboard) goes the same way, with less of the echo.
 */
export class GatePath {
  /** Where the wormhole's hum goes in: through the iris, then the place. */
  readonly wormhole: BiquadFilterNode;
  /** Where what is at hand goes in. */
  readonly near: GainNode;
  private readonly irisGain: GainNode;
  private readonly level: GainNode;
  private readonly air: BiquadFilterNode[];
  private readonly echoes: { send: GainNode; echo: ConvolverNode }[];
  private live = 0;
  private asked = 0;
  private send = 0;
  private diffuse = 1;
  private readonly to: AudioNode;

  constructor(
    private readonly ctx: BaseAudioContext,
    from: AudioNode,
    to: AudioNode,
    private readonly renderer: Renderer = inPlace,
  ) {
    this.level = ctx.createGain();
    this.air = [ctx.createBiquadFilter(), ctx.createBiquadFilter()];
    for (const filter of this.air) {
      filter.type = 'lowpass';
      filter.frequency.value = this.highest(20000);
    }
    from.connect(this.air[0]!);
    this.air[0]!.connect(this.air[1]!);
    this.air[1]!.connect(this.level);
    this.level.connect(to);
    this.to = to;
    this.echoes = [0, 1].map(() => {
      const send = ctx.createGain();
      send.gain.value = 0;
      const echo = ctx.createConvolver();
      from.connect(send);
      send.connect(echo);
      echo.connect(this.air[0]!);
      return { send, echo };
    });
    this.near = ctx.createGain();
    this.near.connect(this.air[0]!);
    const faint = ctx.createGain();
    faint.gain.value = NEAR_ECHO;
    this.near.connect(faint);
    for (const { send } of this.echoes) faint.connect(send);
    this.wormhole = ctx.createBiquadFilter();
    this.wormhole.type = 'lowpass';
    this.wormhole.frequency.value = this.highest(20000);
    this.irisGain = ctx.createGain();
    this.wormhole.connect(this.irisGain);
    this.irisGain.connect(from);
  }

  /**
   * Where the gate's sounds go out: to the master as recorded (the 2D game's ear), or into a 3D world's emitter (spatial/scene.ts), the place's own
   * echo kept as `diffuse` of it (the land's own echoes take over there).
   */
  attach(into: AudioNode | null, diffuse: number, at: number) {
    this.level.disconnect();
    this.level.connect(into ?? this.to);
    this.diffuseTo(into ? diffuse : 1, at);
  }

  /** How much of its place's own echo it keeps (`attach`), from `at`: what goes out left as it is. */
  diffuseTo(diffuse: number, at: number) {
    this.diffuse = diffuse;
    this.echoes[this.live]!.send.gain.setTargetAtTime(this.send * diffuse, at, 0.2);
  }

  /** A filter's frequency the context can play (under its Nyquist). */
  private highest(hz: number) {
    return Math.min(hz, this.ctx.sampleRate / 2 - 100);
  }

  /** The place the gate stands in (its sound world), or none (the open air, as recorded), from `at` (audio time). */
  place(world: SoundWorld | null, at: number) {
    const place: GatePlace = world ? gatePlaceOf(world) : OPEN_GATE;
    this.level.gain.setTargetAtTime(place.level, at, 0.2);
    for (const filter of this.air) filter.frequency.setTargetAtTime(this.highest(place.cutoff), at, 0.2);
    // The new echo, once made (renderer.ts), into the idle one, crossfaded in over half a second.
    const asked = ++this.asked;
    this.renderer.run({ kind: 'echo', rate: this.ctx.sampleRate, decay: place.decay, brightness: place.brightness, seed: world?.seed ?? 1, salt: 229, predelay: place.predelay }, (out) => {
      // (Another place since: its own is coming.)
      if (asked !== this.asked) return;
      const t = Math.max(at, this.ctx.currentTime);
      const next = 1 - this.live;
      this.echoes[next]!.echo.buffer = bufferOf(this.ctx, out);
      this.echoes[this.live]!.send.gain.setTargetAtTime(0, t, 0.15);
      this.echoes[next]!.send.gain.setTargetAtTime(place.send * this.diffuse, t, 0.15);
      this.send = place.send;
      this.live = next;
    });
  }

  /** The iris shut or open, from `at` (audio time), over about its own closing or opening, a couple of seconds. */
  iris(closed: boolean, at: number) {
    this.wormhole.frequency.setTargetAtTime(this.highest(closed ? IRIS_MUFFLE.cutoff : 20000), at, 0.5);
    this.irisGain.gain.setTargetAtTime(closed ? IRIS_MUFFLE.level : 1, at, 0.5);
  }
}

export class AudioManager {
  private ctx: AudioContext | null = null;
  private master: GainNode | null = null;
  /** The gate's sounds (the gate, the DHD, the alarms: GATE_LEVEL), and the page's own (the chat's bell). */
  private gateBus: GainNode | null = null;
  /** The DHD's own (dhd/): into the gate's bus, or in a 3D world from where the DHD stands (`hear3d`). */
  private dhdBus: GainNode | null = null;
  private uiBus: GainNode | null = null;
  /** The soundscape, its mixer and what it is asked to play. */
  private ambienceBus: GainNode | null = null;
  private ambience: AmbienceEngine | null = null;
  private place: Place | null = null;
  private ambienceVolume = 0.7;
  private meter: AnalyserNode | null = null;
  private output: AnalyserNode | null = null;
  /** The mix (ambience/mix.ts): the game's, or the sound tester's; and the gate's own level. */
  private byHand: MixByHand | null = gameMix();
  private gateLevel = GATE_LEVEL * 10 ** ((GAME_MIX.families.gate ?? 0) / 20);
  /** Who makes the soundscape's buffers and the places' echoes: a worker, off the page's thread. */
  private readonly renderer = pageRenderer();
  private silence: ReturnType<typeof setTimeout> | null = null;
  private volume = 0.5;
  private held = false;
  private readonly buffers = new Map<string, Promise<AudioBuffer | null>>();
  private readonly wanted = new Set<string>();
  private readonly loops = new Map<string, Playing | 'loading'>();
  /** The sounds played once that still sound, and how many times they were all stopped (one still loading then never starts). */
  private readonly once = new Set<AudioBufferSourceNode>();
  private stops = 0;
  private roll: { id: string; playing: Playing | null; cancelled: boolean } | null = null;
  /** The place the gate's sounds are heard in, and the gate's state (its hush, its events, its iris). */
  private gatePath: GatePath | null = null;
  private gateWorld: SoundWorld | null = null;
  /** The SGC's keyboard's clicks: made once, the first time a keyboard is there. */
  private keys: Promise<Rendered> | null = null;
  private keyBuffer: AudioBuffer | null = null;
  private gate: GateState | null = null;
  /** What the characters do is part of the place's sound (ambience/foley.ts): heard with the soundscape, at its volume. */
  private readonly deaf = onCue((cue) => this.ambience?.cue(cue));

  constructor() {
    if (typeof window === 'undefined') return;
    // Kept for the page's life: a browser may suspend the context again (Safari after an interruption).
    for (const type of GESTURES) window.addEventListener(type, this.unlock, { capture: true });
  }

  /** Takes over from the manager a hot reload leaves behind (development only): that one closed, this one sounding at once if it was. */
  replace(before: AudioManager) {
    const sounding = before.running;
    before.close();
    if (sounding) this.unlock();
  }

  /** Silent for good: nothing starts it again. */
  close() {
    if (typeof window !== 'undefined') for (const type of GESTURES) window.removeEventListener(type, this.unlock, { capture: true });
    if (this.silence !== null) clearTimeout(this.silence);
    this.deaf();
    this.setLoops([]);
    this.stopRoll();
    this.stopOnce();
    this.tunnelSound?.stop();
    this.setAmbience(null);
    if (this.ctx && this.ctx.state !== 'closed') void this.ctx.close();
  }

  private readonly unlock = () => {
    if (!this.ctx) {
      this.ctx = new AudioContext();
      // (One the browser paused and starts again by itself: what is wanted may have changed meanwhile.)
      this.ctx.addEventListener('statechange', () => this.running && this.synced());
      this.master = this.ctx.createGain();
      this.master.gain.value = this.held ? 0 : this.volume;
      this.master.connect(this.ctx.destination);
      this.gateBus = this.ctx.createGain();
      this.gateBus.gain.value = this.gateLevel;
      this.gatePath = new GatePath(this.ctx, this.gateBus, this.master, this.renderer);
      this.gatePath.near.gain.value = this.gateLevel;
      this.gatePath.place(this.gateWorld, 0);
      this.gatePath.iris(this.gate?.iris?.closed ?? false, 0);
      this.dhdBus = this.ctx.createGain();
      this.dhdBus.connect(this.gateBus);
      this.uiBus = this.ctx.createGain();
      this.uiBus.connect(this.master);
      this.ambienceBus = this.ctx.createGain();
      this.ambienceBus.connect(this.master);
      for (const key of Object.keys(FILES)) void this.load(key.slice('../assets/sounds/'.length, -'.mp3'.length));
    }
    // A context made during a click starts running; one made earlier, or suspended since, needs resume().
    if (this.ctx.state === 'running') this.synced();
    else void this.ctx.resume().then(() => this.synced());
  };

  /** A 3D world's sounds (spatial/scene.ts), its gate's among them: made the first time it is heard in 3D. */
  private spatial: { scene: SpatialScene; gate: Emitter; dhd: { emitter: Emitter; input: GainNode; path: GatePath }; me: Emitter; around: Emitter[] } | null = null;

  /**
   * Where the ear is in a 3D world (Play in 3D), where its gate and its DHD stand, where the player's character is (`me`: his steps, his breath);
   * none of it: the 2D game's ear, in front of the gate, its sounds as recorded. Set each beat or so.
   */
  hear3d(h: (Hearing & { gate: At; dhd?: At | null; me?: At | null }) | null) {
    const { ctx, master, gatePath, gateBus, dhdBus } = this;
    if (!ctx || !master || !gatePath || !gateBus || !dhdBus) return;
    const at = ctx.currentTime;
    if (!h) {
      if (!this.spatial) return;
      gatePath.attach(null, 1, at);
      dhdBus.disconnect();
      dhdBus.connect(gateBus);
      this.spatial.dhd.input.disconnect();
      this.ambience?.placeFoley(null);
      this.ambience?.placeAround(null);
      this.spatial.scene.close();
      this.spatial = null;
      return;
    }
    if (!this.spatial) {
      const scene = new SpatialScene(ctx, master, this.renderer);
      const gate = scene.emitter();
      gatePath.attach(gate.input, diffuseIn3d(this.gateWorld), at);
      // The DHD's presses from where it stands, through the place as the gate's are (a path of their own, into a sound of their own).
      const emitter = scene.emitter(AS_AT_HAND);
      const input = ctx.createGain();
      input.gain.value = this.gateLevel;
      const path = new GatePath(ctx, input, master, this.renderer);
      path.place(this.gateWorld, at);
      path.attach(emitter.input, diffuseIn3d(this.gateWorld), at);
      dhdBus.disconnect();
      dhdBus.connect(input);
      // His steps and breath from where he is (the soundscape's: engine.ts placeFoley).
      const me = scene.emitter(AS_AT_HAND);
      this.ambience?.placeFoley(me.input);
      // What lives and grows round him from where it is (the soundscape's: spatial/around.ts), through a ring of sounds round the ear.
      const around = Array.from({ length: SIDES }, () => scene.emitter(AROUND, AROUND_ECHOES));
      this.ambience?.placeAround(around.map((e) => e.input));
      this.spatial = { scene, gate, dhd: { emitter, input, path }, me, around };
    }
    const { ear } = h;
    this.spatial.around.forEach((e, k) => (e.at = { x: ear.x + RING * Math.cos(sideWay(k)), y: ear.y, z: ear.z + RING * Math.sin(sideWay(k)) }));
    this.spatial.gate.at = h.gate;
    this.spatial.dhd.emitter.at = h.dhd ?? NOWHERE;
    this.spatial.me.at = h.me ?? NOWHERE;
    this.spatial.scene.hear(h, at);
  }

  /** A craft of Play in 3D's (its jumper), how it runs (lib/ambience/craft.ts): its drive heard, the same wherever the ear is (engine.ts craft); none: not heard. */
  setCraft(state: CraftState | null) {
    this.ambience?.craft(state);
  }

  /** A moment of its drive heard now (lib/ambience/craftShots.ts: powered on, its pods setting off), as its drive is. */
  craftPlay(shot: CraftShot) {
    this.ambience?.craftPlay(shot);
  }

  /** What the 3D world's sounds were last heard by: the gate's, the DHD's and the character's ways, the land's answers (Play in 3D's debug, the tests). */
  heard3d() {
    const s = this.spatial;
    return s ? { gate: s.gate.heard, dhd: s.dhd.emitter.heard, me: s.me.heard, land: s.scene.land } : null;
  }

  /** The place the gate's sounds are heard in (the current planet's sound world), or none (the open air, as recorded). */
  setGatePlace(world: SoundWorld | null) {
    if (world === this.gateWorld) return;
    this.gateWorld = world;
    if (this.ctx && this.spatial) for (const path of [this.gatePath, this.spatial.dhd.path]) path?.diffuseTo(diffuseIn3d(world), this.ctx.currentTime);
    if (this.ctx) this.gatePath?.place(world, this.ctx.currentTime);
    if (this.ctx) this.spatial?.dhd.path.place(world, this.ctx.currentTime);
  }

  /**
   * The gate where the player stands, as the store has it: the soundscape hears its hush and its events (ambience/gate.ts),
   * the wormhole's hum its iris.
   */
  setGate(gate: GateState | null) {
    const changed = (gate?.iris?.closed ?? false) !== (this.gate?.iris?.closed ?? false);
    this.gate = gate;
    this.ambience?.setGate(gate);
    if (changed && this.ctx) this.gatePath?.iris(gate?.iris?.closed ?? false, this.ctx.currentTime);
  }

  private synced() {
    this.syncLoops();
    this.syncAmbience();
  }

  private get running(): boolean {
    return this.ctx?.state === 'running';
  }

  /** How the sound runs, for the session log: the context's state and timing, the loops on, the sounds loaded. */
  describe(): {
    state: string;
    sampleRate: number | null;
    baseLatency: number | null;
    outputLatency: number | null;
    loops: string[];
    loaded: number;
    volume: number;
    /** The soundscape: what plays, the mixer's work on the page's thread (ms in all, its longest), and the buffers made for it (in the worker, but for `onPage` of them). */
    ambience: { volume: number; beds: string[]; hits: number; sounding: number; mixer: { ticks: number; ms: number; longest: number }; rendered: { jobs: number; ms: number; onPage: number } | null } | null;
  } {
    const ctx = this.ctx;
    const report = this.ambience?.report(false);
    const { work } = this.renderer;
    return {
      state: ctx?.state ?? 'not started',
      sampleRate: ctx?.sampleRate ?? null,
      baseLatency: ctx?.baseLatency ?? null,
      outputLatency: ctx && 'outputLatency' in ctx ? ctx.outputLatency : null,
      loops: [...this.loops.keys()],
      loaded: this.buffers.size,
      volume: this.volume,
      ambience: report?.on ? { volume: this.ambienceVolume, beds: report.beds.filter((b) => b.playing).map((b) => b.id), hits: report.hits, sounding: report.sounding, mixer: { ...this.ambience!.work }, rendered: work ? { ...work } : null } : null,
    };
  }

  /** The planet whose soundscape plays (lib/ambience/engine.ts planetPlace), or none (off, or no planet). */
  setAmbience(place: Place | null) {
    this.place = place;
    this.syncAmbience();
  }

  /** The soundscape's volume, a share of the player's. */
  setAmbienceVolume(volume: number) {
    this.ambienceVolume = volume;
    this.ambience?.setVolume(volume);
    this.heard();
  }

  /** The viewer's mixer: what the soundscape plays, and the beds it mutes. */
  ambienceReport(): AmbienceReport | null {
    return this.ambience?.report() ?? null;
  }

  /** Plays one of the soundscape's hits at its moment (the sound tuner's thunder on demand). */
  ambiencePlay(hit: Hit) {
    this.ambience?.play(hit);
  }

  /** The sound tester's mix by hand: the soundscape's (engine.ts MixByHand), and the gate's own sounds so many dB over what they are. */
  setByHand(mix: MixByHand | null, gate = 0) {
    this.byHand = mix;
    this.gateLevel = GATE_LEVEL * 10 ** (gate / 20);
    this.ambience?.setByHand(mix);
    if (this.ctx) for (const bus of [this.gateBus, this.gatePath?.near, this.spatial?.dhd.input]) bus?.gain.setTargetAtTime(this.gateLevel, this.ctx.currentTime, 0.02);
  }

  /** What comes out, for the sound tester's meter and spectrum: made the first time it is asked for. */
  listen(): AnalyserNode | null {
    if (!this.output && this.ctx && this.master) {
      this.output = this.ctx.createAnalyser();
      this.output.fftSize = 4096;
      this.output.smoothingTimeConstant = 0.7;
      this.master.connect(this.output);
    }
    return this.output;
  }

  /**
   * What the wormhole one travels through sounds like from inside (lib/wormhole/tunnelSound.ts): under the master alone, the tunnel being a place of its own, whatever
   * world one leaves. None while the page has no sound yet.
   */
  tunnel(): TunnelSound | null {
    if (!this.ctx || !this.master) return null;
    // (Out through the arrival gate at its end, as it flashes white, the gate's own sound as one steps in: one of them for each trip.)
    const surface = (seed: number) => this.load(cueSound('travelWormhole', undefined, seededRandom(seed, 3)));
    return (this.tunnelSound ??= new TunnelSound(this.ctx, this.master, this.renderer, WORMHOLE_SOUND, { surface, gateTrim: () => this.gateLevel / GATE_LEVEL }));
  }
  private tunnelSound: TunnelSound | null = null;

  /** The audio clock's time for what is drawn at `when` (ms, on the computer's clock: performance.timeOrigin + a beat's), the sound heard with it as it is seen. */
  clockAt(when: number): number {
    const { ctx } = this;
    return ctx ? ctx.currentTime + (when - performance.timeOrigin - performance.now()) / 1000 - startsSooner(ctx) : 0;
  }

  setAmbienceMuted(ids: Iterable<string>) {
    this.ambience?.setMuted(ids);
  }

  /** The soundscape's loudness now (dB of full scale, its peak over the last 40 ms), or null: the viewer's meter. */
  ambienceLevel(): number | null {
    if (!this.ctx || !this.ambienceBus) return null;
    if (!this.meter) {
      this.meter = this.ctx.createAnalyser();
      this.meter.fftSize = 2048;
      this.ambienceBus.connect(this.meter);
    }
    const samples = new Float32Array(this.meter.fftSize);
    this.meter.getFloatTimeDomainData(samples);
    let peak = 0;
    for (const v of samples) peak = Math.max(peak, Math.abs(v));
    return peak > 0 ? 20 * Math.log10(peak) : -Infinity;
  }

  private syncAmbience() {
    if (!this.running || !this.ctx || !this.ambienceBus || !this.place || this.volume * this.ambienceVolume === 0) {
      // Not heard now: a place left is taken down all the same, never to come back with the sound.
      if (this.ambience && this.ambience.playing !== (this.place?.key ?? null)) this.ambience.setPlace(null);
      return;
    }
    if (!this.ambience) {
      this.ambience = new AmbienceEngine(this.ctx, this.ambienceBus, { renderer: this.renderer });
      // The gate as it is when the soundscape starts: no startle nor kawoosh for what was already under way.
      this.ambience.setGate(this.gate, false);
      this.ambience.setByHand(this.byHand);
      if (this.spatial) this.ambience.placeFoley(this.spatial.me.input);
      if (this.spatial) this.ambience.placeAround(this.spatial.around.map((e) => e.input));
    }
    this.ambience.setVolume(this.ambienceVolume);
    this.ambience.setPlace(this.place);
  }

  /** At volume 0 (the game's, or the soundscape's) for a few seconds, nothing of the soundscape plays; back as soon as it is heard. */
  private heard() {
    const silent = this.volume * this.ambienceVolume === 0;
    if (silent === (this.silence !== null)) return;
    if (silent) {
      this.silence = setTimeout(() => this.ambience?.setPlace(null), SILENT_MS);
      return;
    }
    clearTimeout(this.silence!);
    this.silence = null;
    this.syncAmbience();
  }

  setVolume(volume: number) {
    this.volume = volume;
    if (this.master && this.ctx && !this.held) this.master.gain.setValueAtTime(volume, this.ctx.currentTime);
    this.heard();
  }

  /**
   * Held: all of it plays, none of it is heard; let go, it rises over a second. The world at the end of a wormhole, still hidden by it (Play in 3D:
   * tuner/camera/voyage.ts): its page is opened by one that already sounds, so it starts at once where the browser lets it, else at the next click or key.
   */
  hold(on: boolean) {
    if (on === this.held) return;
    this.held = on;
    if (on) this.unlock();
    if (this.master && this.ctx) this.master.gain.setTargetAtTime(on ? 0 : this.volume, this.ctx.currentTime, on ? 0.01 : 0.3);
  }

  private load(key: string): Promise<AudioBuffer | null> {
    let buffer = this.buffers.get(key);
    if (!buffer) {
      const url = urlOf(key);
      const ctx = this.ctx;
      buffer =
        url && ctx
          ? fetch(url)
              .then((r) => (r.ok ? r.arrayBuffer() : Promise.reject(new Error(String(r.status)))))
              .then((data) => ctx.decodeAudioData(data))
              .catch(() => null)
          : Promise.resolve(null);
      if (ctx) this.buffers.set(key, buffer);
    }
    return buffer;
  }

  private start(key: string, buffer: AudioBuffer, when: number, loop = false): Playing | null {
    const bus = busOf(key) === 'ui' ? this.uiBus : key.startsWith('dhd/') ? this.dhdBus : this.gateBus;
    if (!this.ctx || !bus) return null;
    const source = this.ctx.createBufferSource();
    source.buffer = buffer;
    source.loop = loop;
    // The wormhole's hum through the iris.
    source.connect(key === LOOPS.wormhole && this.gatePath ? this.gatePath.wormhole : bus);
    source.start(when);
    return { source };
  }

  /** Plays a sound once, heard `delayMs` from now (lib/soundDelay.ts). */
  play(key: string, delayMs = 0) {
    if (!this.running) return;
    const due = performance.now() + delayMs;
    const stops = this.stops;
    void this.load(key).then((buffer) => {
      if (!buffer || !this.ctx || stops !== this.stops) return;
      const wait = due - performance.now();
      if (wait < -MAX_LATE_MS) return;
      const source = this.start(key, buffer, this.ctx.currentTime + Math.max(0, wait / 1000 - startsSooner(this.ctx)))?.source;
      if (!source) return;
      this.once.add(source);
      source.onended = () => this.once.delete(source);
    });
  }

  /** The SGC's keyboard's clicks made ready: a keyboard is there. */
  readyKeys(): Promise<Rendered> {
    return (this.keys ??= new Promise((done) => this.renderer.run({ kind: 'keys' }, done)));
  }

  /** A key of the SGC's keyboard going down or up (keyboard/clicks.ts), at once. (The page's first click may be a key: heard as the sound starts.) */
  keyStroke(stroke: KeyStroke) {
    const ctx = this.ctx;
    if (!ctx) return;
    const due = performance.now() + (stroke.after ?? 0);
    void Promise.all([this.readyKeys(), ctx.state === 'running' ? null : ctx.resume()]).then(([made]) => {
      const wait = due - performance.now();
      if (!this.running || !this.gatePath || wait < -KEY_LATE_MS) return;
      this.keyBuffer ??= bufferOf(ctx, made);
      const { at, pace, level, pan } = strokeOf(stroke, Math.random);
      const source = ctx.createBufferSource();
      source.buffer = this.keyBuffer;
      source.playbackRate.value = pace;
      const gain = ctx.createGain();
      gain.gain.value = level;
      const side = ctx.createStereoPanner();
      side.pan.value = pan;
      source.connect(gain);
      gain.connect(side);
      side.connect(this.gatePath.near);
      source.start(ctx.currentTime + Math.max(0, wait / 1000), at, KEY_SPAN);
    });
  }

  /** Stops every sound played once (the sound tester's Stop: the ring's whole roll lasts many seconds). */
  stopOnce() {
    this.stops++;
    for (const source of this.once) source.stop();
    this.once.clear();
  }

  /** The ring roll: plays for `durationMs` then stops, as the live Ring did. A new roll replaces it. */
  playRoll(id: string, key: string, durationMs: number) {
    if (this.roll?.id === id) return;
    this.stopRoll();
    if (!this.running) return;
    const roll: { id: string; playing: Playing | null; cancelled: boolean } = { id, playing: null, cancelled: false };
    this.roll = roll;
    const until = performance.now() + durationMs;
    void this.load(key).then((buffer) => {
      if (!buffer || !this.ctx || roll.cancelled) return;
      const left = until - performance.now();
      if (left <= 0) return;
      roll.playing = this.start(key, buffer, this.ctx.currentTime);
      roll.playing?.source.stop(this.ctx.currentTime + left / 1000);
    });
  }

  stopRoll() {
    if (!this.roll) return;
    this.roll.cancelled = true;
    try {
      this.roll.playing?.source.stop();
    } catch {
      // already stopped
    }
    this.roll = null;
  }

  /** The looped sounds that should be playing now; others stop. */
  setLoops(keys: readonly string[]) {
    this.wanted.clear();
    for (const key of keys) this.wanted.add(key);
    this.syncLoops();
  }

  private syncLoops() {
    for (const [key, playing] of this.loops) {
      if (this.wanted.has(key)) continue;
      if (playing !== 'loading') playing.source.stop();
      this.loops.delete(key);
    }
    if (!this.running) return;
    for (const key of this.wanted) {
      if (this.loops.has(key)) continue;
      this.loops.set(key, 'loading');
      void this.load(key).then((buffer) => {
        if (this.loops.get(key) !== 'loading') return;
        const playing = buffer && this.ctx ? this.start(key, buffer, this.ctx.currentTime, true) : null;
        if (playing) this.loops.set(key, playing);
        else this.loops.delete(key);
      });
    }
  }
}

export const audio = new AudioManager();

// In development, a file of the sound saved while the page is open runs this one again: the manager it replaces would
// play its last scene on, out of reach, under the new one.
if (import.meta.hot) {
  const before = import.meta.hot.data.audio as AudioManager | undefined;
  import.meta.hot.data.audio = audio;
  if (before) audio.replace(before);
}
