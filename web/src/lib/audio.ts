// The AudioManager: Web Audio, every sound fetched and decoded once, one master volume. Browsers only
// let a page play sound after the player interacts with it, so the context starts on the first click or
// key; until then one-off sounds are dropped and loops are remembered, then started.
const FILES = import.meta.glob('../assets/sounds/**/*.mp3', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;
const urlOf = (key: string) => FILES[`../assets/sounds/${key}.mp3`];

/** A one-off sound more than this late (still loading) is skipped rather than played out of step. */
const MAX_LATE_MS = 400;

type Playing = { source: AudioBufferSourceNode };

class AudioManager {
  private ctx: AudioContext | null = null;
  private master: GainNode | null = null;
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
      for (const key of Object.keys(FILES)) void this.load(key.slice('../assets/sounds/'.length, -'.mp3'.length));
    }
    // A context made during a click starts running; one made earlier, or suspended since, needs resume().
    if (this.ctx.state === 'running') this.syncLoops();
    else void this.ctx.resume().then(() => this.syncLoops());
  }

  private get running(): boolean {
    return this.ctx?.state === 'running';
  }

  /** How the sound runs, for the session log: the context's state and timing, the loops on, the sounds loaded. */
  describe(): { state: string; sampleRate: number | null; baseLatency: number | null; outputLatency: number | null; loops: string[]; loaded: number; volume: number } {
    const ctx = this.ctx;
    return {
      state: ctx?.state ?? 'not started',
      sampleRate: ctx?.sampleRate ?? null,
      baseLatency: ctx?.baseLatency ?? null,
      outputLatency: ctx && 'outputLatency' in ctx ? ctx.outputLatency : null,
      loops: [...this.loops.keys()],
      loaded: this.buffers.size,
      volume: this.volume,
    };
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

  private start(buffer: AudioBuffer, when: number, loop = false): Playing | null {
    if (!this.ctx || !this.master) return null;
    const source = this.ctx.createBufferSource();
    source.buffer = buffer;
    source.loop = loop;
    source.connect(this.master);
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
      this.start(buffer, this.ctx.currentTime + Math.max(0, wait) / 1000);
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
      roll.playing = this.start(buffer, this.ctx.currentTime);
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
        const playing = buffer && this.ctx ? this.start(buffer, this.ctx.currentTime, true) : null;
        if (playing) this.loops.set(key, playing);
        else this.loops.delete(key);
      });
    }
  }
}

export const audio = new AudioManager();
