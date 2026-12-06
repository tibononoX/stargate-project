// The AudioManager: Web Audio, every sound fetched and decoded once, one master volume (the player's: every sound of
// the game under it, its slider on an audio taper, lib/volume.ts) over its buses: the gate's sounds, the page's own
// (the chat's bell) and the planets' soundscapes (lib/ambience/, their share of the master). Browsers only let a page
// play sound after the player interacts with it, so the context starts on the first click or key; until then one-off
// sounds are dropped, and loops and the soundscape are remembered, then started.
import { AmbienceEngine, type AmbienceReport, type Place } from './ambience/engine.ts';
import type { Hit } from './ambience/score.ts';

const FILES = import.meta.glob('../assets/sounds/**/*.mp3', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;
const urlOf = (key: string) => FILES[`../assets/sounds/${key}.mp3`];

/** A one-off sound more than this late (still loading) is skipped rather than played out of step. */
const MAX_LATE_MS = 400;

/**
 * The gate's sounds' level (the gate, the DHD, the alarms) against the files as recorded: 0.2, about 14 dB down (the
 * owner, 2026-12-05: "the gate's sounds are too loud, halve their volume at least": 0.4; 2026-12-06: "lower the base
 * gate sound by half again"). The page's own (the chat's bell, ui/) keep theirs.
 */
export const GATE_LEVEL = 0.2;
/** Which bus a sound plays on: the page's own (ui/: the chat's bell) or the gate's (the gate, the DHD, the alarms). */
export const busOf = (key: string): 'gate' | 'ui' => (key.startsWith('ui/') ? 'ui' : 'gate');

type Playing = { source: AudioBufferSourceNode };

class AudioManager {
  private ctx: AudioContext | null = null;
  private master: GainNode | null = null;
  /** The gate's sounds (the gate, the DHD, the alarms: GATE_LEVEL), and the page's own (the chat's bell). */
  private gateBus: GainNode | null = null;
  private uiBus: GainNode | null = null;
  /** The soundscape, its mixer and what it is asked to play. */
  private ambienceBus: GainNode | null = null;
  private ambience: AmbienceEngine | null = null;
  private place: Place | null = null;
  private ambienceVolume = 0.7;
  private meter: AnalyserNode | null = null;
  private volume = 0.5;
  private readonly buffers = new Map<string, Promise<AudioBuffer | null>>();
  private readonly wanted = new Set<string>();
  private readonly loops = new Map<string, Playing | 'loading'>();
  private roll: { id: string; playing: Playing | null; cancelled: boolean } | null = null;

  constructor() {
    if (typeof window === 'undefined') return;
    // Kept for the page's life: a browser may suspend the context again (Safari after an interruption).
    for (const type of ['pointerdown', 'click', 'keydown']) window.addEventListener(type, () => this.unlock(), { capture: true });
  }

  private unlock() {
    if (!this.ctx) {
      this.ctx = new AudioContext();
      this.master = this.ctx.createGain();
      this.master.gain.value = this.volume;
      this.master.connect(this.ctx.destination);
      this.gateBus = this.ctx.createGain();
      this.gateBus.gain.value = GATE_LEVEL;
      this.gateBus.connect(this.master);
      this.uiBus = this.ctx.createGain();
      this.uiBus.connect(this.master);
      this.ambienceBus = this.ctx.createGain();
      this.ambienceBus.connect(this.master);
      for (const key of Object.keys(FILES)) void this.load(key.slice('../assets/sounds/'.length, -'.mp3'.length));
    }
    // A context made during a click starts running; one made earlier, or suspended since, needs resume().
    if (this.ctx.state === 'running') this.synced();
    else void this.ctx.resume().then(() => this.synced());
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
    ambience: { volume: number; beds: string[]; hits: number } | null;
  } {
    const ctx = this.ctx;
    const report = this.ambience?.report();
    return {
      state: ctx?.state ?? 'not started',
      sampleRate: ctx?.sampleRate ?? null,
      baseLatency: ctx?.baseLatency ?? null,
      outputLatency: ctx && 'outputLatency' in ctx ? ctx.outputLatency : null,
      loops: [...this.loops.keys()],
      loaded: this.buffers.size,
      volume: this.volume,
      ambience: report?.on ? { volume: this.ambienceVolume, beds: report.beds.filter((b) => b.playing).map((b) => b.id), hits: report.hits } : null,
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
  }

  /** The viewer's mixer: what the soundscape plays, and the beds it mutes. */
  ambienceReport(): AmbienceReport | null {
    return this.ambience?.report() ?? null;
  }

  /** Plays one of the soundscape's hits at its moment (the sound tuner's thunder on demand). */
  ambiencePlay(hit: Hit) {
    this.ambience?.play(hit);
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
    if (!this.running || !this.ctx || !this.ambienceBus) return;
    if (!this.place) {
      this.ambience?.setPlace(null);
      return;
    }
    this.ambience ??= new AmbienceEngine(this.ctx, this.ambienceBus);
    this.ambience.setVolume(this.ambienceVolume);
    this.ambience.setPlace(this.place);
  }

  setVolume(volume: number) {
    this.volume = volume;
    if (this.master && this.ctx) this.master.gain.setValueAtTime(volume, this.ctx.currentTime);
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
    const bus = busOf(key) === 'ui' ? this.uiBus : this.gateBus;
    if (!this.ctx || !bus) return null;
    const source = this.ctx.createBufferSource();
    source.buffer = buffer;
    source.loop = loop;
    source.connect(bus);
    source.start(when);
    return { source };
  }

  /** Plays a sound once, `delayMs` from now. */
  play(key: string, delayMs = 0) {
    if (!this.running) return;
    const due = performance.now() + delayMs;
    void this.load(key).then((buffer) => {
      if (!buffer || !this.ctx) return;
      const wait = due - performance.now();
      if (wait < -MAX_LATE_MS) return;
      this.start(key, buffer, this.ctx.currentTime + Math.max(0, wait) / 1000);
    });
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
