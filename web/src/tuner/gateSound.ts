// The gate's opening and closing sounds as the event horizon's tool plays them: each file read once and played from memory (a
// new <audio> each time sometimes never started, replayed fast), from any moment. Replayed slower, it is drawn out here, its
// pitch kept, in step with the picture (the browser's own player ran up to 60 ms late, half a second the first time).
import closeSound from '../assets/sounds/stargate/gateClose.mp3';
import openSound from '../assets/sounds/stargate/gateOpen.mp3';
import { startsSooner } from '../lib/soundDelay.ts';
import type { Passage } from '../lib/vortex.ts';

type Kind = Passage['kind'];
const FILES: Record<Kind, string> = { opening: openSound, closing: closeSound };
/** How loud it is played along. */
const LOUD = 0.35;
/** Cut off, it fades in about this long, s (no click). */
const CUT = 0.01;

const files = new Map<Kind, Promise<ArrayBuffer>>();
/** A sound's file, read once (again if it could not be), each time a copy: decoding one uses it up. */
export function fileOf(kind: Kind): Promise<ArrayBuffer> {
  let file = files.get(kind);
  if (!file) {
    file = fetch(FILES[kind]).then((r) => {
      if (!r.ok) throw new Error(`${r.status}`);
      return r.arrayBuffer();
    });
    files.set(kind, file);
    file.catch(() => files.delete(kind));
  }
  return file.then((bytes) => bytes.slice(0));
}

/** Half a grain, s, and how far a grain may be moved to join the last one smoothly. */
const HALF = 0.02;
const SEEK = 0.008;
/**
 * A sound drawn out to 1 / `pace` of its length, its pitch kept: laid again in short grains that fade into one another, each
 * taken from where the sound should be by then, give or take SEEK, where it best goes on from the last (WSOLA).
 */
export function drawnOut(sides: readonly Float32Array[], pace: number, rate: number): Float32Array<ArrayBuffer>[] {
  const half = Math.round(HALF * rate);
  const seek = Math.round(SEEK * rate);
  const first = sides[0]!;
  const length = Math.ceil(first.length / pace);
  const out = sides.map(() => new Float32Array(length));
  const fade = Float32Array.from({ length: 2 * half }, (_, i) => 0.5 - 0.5 * Math.cos((Math.PI * i) / half));
  let last: number | null = null;
  for (let to = 0; to < length + half; to += half) {
    const due = Math.round(to * pace);
    let from = due;
    if (last !== null) {
      let best = -Infinity;
      for (let by = -seek; by <= seek; by += 4) {
        let alike = 0;
        let loud = 1e-9;
        for (let i = 0; i < half; i += 8) {
          const v = first[due + by - half + i] ?? 0;
          alike += v * (first[last + i] ?? 0);
          loud += v * v;
        }
        const score = alike / Math.sqrt(loud);
        if (score > best) [best, from] = [score, due + by];
      }
    }
    sides.forEach((side, s) => {
      for (let i = Math.max(0, half - to); i < 2 * half && to - half + i < length; i++) out[s]![to - half + i]! += fade[i]! * (side[from - half + i] ?? 0);
    });
    last = from;
  }
  return out;
}

export class GateSound {
  private ctx: AudioContext | null = null;
  private buffers = new Map<Kind, Promise<AudioBuffer>>();
  /** The last one drawn out. */
  private slow: { kind: Kind; pace: number; buffer: AudioBuffer } | null = null;
  /** Counts what was asked for: one still being read gives way to the next. */
  private turn = 0;
  private end: (() => void) | null = null;

  private buffer(ctx: AudioContext, kind: Kind): Promise<AudioBuffer> {
    let found = this.buffers.get(kind);
    if (!found) {
      found = fileOf(kind).then((bytes) => ctx.decodeAudioData(bytes));
      this.buffers.set(kind, found);
      found.catch(() => this.buffers.delete(kind));
    }
    return found;
  }

  private slowed(ctx: AudioContext, kind: Kind, whole: AudioBuffer, pace: number): AudioBuffer {
    if (pace >= 1) return whole;
    if (this.slow?.kind !== kind || this.slow.pace !== pace) {
      const sides = drawnOut(Array.from({ length: whole.numberOfChannels }, (_, c) => whole.getChannelData(c)), pace, whole.sampleRate);
      const buffer = ctx.createBuffer(sides.length, sides[0]!.length, whole.sampleRate);
      sides.forEach((side, c) => buffer.copyToChannel(side, c));
      this.slow = { kind, pace, buffer };
    }
    return this.slow.buffer;
  }

  /** Plays it on from `into` it (ms of the sound's own time; under 0, it is still to come) at `pace`, whatever played before cut off. */
  async play(kind: Kind, into: number, pace: number) {
    this.stop();
    const turn = this.turn;
    const asked = performance.now();
    this.ctx ??= new AudioContext();
    const ctx = this.ctx;
    try {
      const [whole] = await Promise.all([this.buffer(ctx, kind), ctx.state === 'running' ? null : ctx.resume()]);
      if (turn !== this.turn) return;
      const buffer = this.slowed(ctx, kind, whole, pace);
      // (Ready late, it joins in where the picture is; heard with it, as in the game.)
      const at = into / pace + performance.now() - asked + 1000 * startsSooner(ctx);
      if (at / 1000 >= buffer.duration) return;
      const source = new AudioBufferSourceNode(ctx, { buffer });
      const level = new GainNode(ctx, { gain: LOUD });
      source.connect(level).connect(ctx.destination);
      source.start(ctx.currentTime + Math.max(0, -at) / 1000, Math.max(0, at) / 1000);
      this.end = () => {
        level.gain.setTargetAtTime(0, ctx.currentTime, CUT / 3);
        source.stop(ctx.currentTime + CUT * 2);
      };
    } catch {
      // Not read, or the browser wants a click first: the next play tries again.
    }
  }

  stop() {
    this.turn++;
    this.end?.();
    this.end = null;
  }

  close() {
    this.stop();
    void this.ctx?.close();
    this.ctx = null;
    this.slow = null;
    this.buffers.clear();
  }
}
