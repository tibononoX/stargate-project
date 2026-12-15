// The spatial sound engine (docs/SOUND_PLAN.md, "The spatial sound engine"; the owner's request, 2026-12-11: "a proper 3D spatial sound engine that we
// can build upon"): sounds placed in a 3D world (emitters) heard by one ear, on Web Audio. Each emitter is heard by every way its sound takes
// (paths.ts, land.ts): straight to the ear, as late as its way at the speed of sound (so a moving ear or source hears Doppler's shift by itself), its
// highs taken by the air and by a ridge between, its middle octaves by soft ground under it (never a copy of it off the ground: paths.ts `groundOf`),
// round the head by its HRTF; off the slopes round the ear, late, each from its own side (cheaper panning: an echo is less sharp to the ear); and,
// only where the land closes round, into the place's late echo, more of it the farther it is (none in the open: land.ts `lateOf`). The air where
// the ear is (air.ts) sets the level and the highs of all of it: none out of the air.
//
// Built to grow: an emitter is a node to play into, placed and moved at will (the gate now; a character, a waterfall, a strike of lightning
// next). The ear is set each beat, with the land and the air where it is; the land round it is looked at again only as it moves (`AGAIN`).
// The context's own listener is never moved (browsers differ on it): every way is placed in the ear's frame here.
import type { Renderer } from '../ambience/renderer.ts';
import { bufferOf } from '../ambience/kit.ts';
import { AS_THE_GATE, GROUND_DIP, GROUND_Q, direct, type At, type Ear, type Heard, type Heights, type Medium, type Towards, type Way } from './paths.ts';
import { echoesOf, lateOf, reverberant, surroundings, waysOver, type Answer } from './land.ts';

/** What the ear hears from now: where it is, the land, the air there (its medium, its level and highs: air.ts `airAt`), how soft the ground is (0 rock to 1 grass, snow). */
export type Hearing = { ear: Ear; ground: Heights; medium: Medium; level: number; cutoff: number; soft: number };

/** The longest a way may be (s): its delay line's length. Farther, it is not heard. */
export const LONGEST = 12;
/** How many of the land's echoes each emitter has. */
export const ECHOES = 5;
/** The land is looked at again once the ear has moved this far (m), or the land has changed (another world, the chart moved). */
export const AGAIN = 30;
/** And no more often than this (s), however fast it goes. */
export const LOOKS_EVERY = 0.5;
/**
 * A way whose length changes faster than this (its delay, s, against the time it has to change) is not glided over but faded out and back in at its
 * new length: a slope's echo handed to another slope, the ear sent elsewhere. Slower, it glides (Doppler's shift: half as high or low at most).
 */
export const JUMPS = 0.5;
/** How far behind its way's length a delay follows it (s): longer than between two hearings, so that it never stands still between them. */
export const GLIDE = 0.25;

/** One way of a sound: its delay, the air's highs, the ground's middle octaves, its gain, its side. */
class Tap {
  readonly in: DelayNode;
  private readonly air: BiquadFilterNode;
  private readonly ground: BiquadFilterNode;
  readonly gain: GainNode;
  private readonly panner: PannerNode;
  /** What its delay was last sent to, when that was asked for (audio time) and when it gets there; none while unheard. */
  private last: { value: number; asked: number; end: number } | null = null;
  /** Till when it is faded out for a jump (audio time): its gain held to nothing till then. */
  private mutedTill = 0;
  constructor(ctx: BaseAudioContext, to: AudioNode, head: boolean) {
    this.in = new DelayNode(ctx, { maxDelayTime: LONGEST });
    this.air = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 20000 });
    this.ground = new BiquadFilterNode(ctx, { type: 'peaking', frequency: GROUND_DIP, Q: GROUND_Q, gain: 0 });
    this.gain = new GainNode(ctx, { gain: 0 });
    this.panner = new PannerNode(ctx, { panningModel: head ? 'HRTF' : 'equalpower', distanceModel: 'inverse', rolloffFactor: 0, refDistance: 1 });
    this.in.connect(this.air).connect(this.ground).connect(this.gain).connect(this.panner).connect(to);
  }
  /**
   * Heard by `way` from `at` (audio time) on. Its delay is never cancelled (a ramp cancelled half way is dropped whole by the browser: the
   * delay snaps back, then on): each new length is ramped to `GLIDE` s on, from where the last ramp ends, so the delay changes as fast as the
   * way's length does, a constant moment behind it (Doppler's shift, even). A length too far for that is faded out, set, faded back in.
   */
  set(way: Way | null, at: number, nyquist: number) {
    const [gain, delay] = [this.gain.gain, this.in.delayTime];
    if (!way || way.delay >= LONGEST - 0.05) {
      gain.setTargetAtTime(0, Math.max(at, this.mutedTill), 0.05);
      this.last = null;
      return;
    }
    const l = this.last;
    if (!l || Math.abs(way.delay - l.value) > JUMPS * Math.max(0.1, at - l.asked)) {
      // Out, moved once the last ramp is done, back in (never a swoop through the lengths between).
      const cut = Math.max(at + 0.06, l?.end ?? 0, this.mutedTill);
      if (l) gain.setTargetAtTime(0, Math.max(at, this.mutedTill), 0.015);
      delay.setValueAtTime(way.delay, cut);
      gain.setTargetAtTime(way.gain, cut, 0.03);
      this.mutedTill = cut;
      this.last = { value: way.delay, asked: at, end: cut };
    } else {
      const end = Math.max(at + GLIDE, l.end + 0.005);
      delay.linearRampToValueAtTime(way.delay, end);
      gain.setTargetAtTime(way.gain, Math.max(at, this.mutedTill), 0.08);
      this.last = { value: way.delay, asked: at, end };
    }
    this.air.frequency.setTargetAtTime(Math.min(way.cutoff, nyquist), at, 0.08);
    this.ground.gain.setTargetAtTime(-(way.ground ?? 0), at, 0.15);
    place(this.panner, way.towards, at);
  }
  disconnect() {
    this.panner.disconnect();
  }
}

function place(panner: PannerNode, [right, up, ahead]: Towards, at: number) {
  // (The context's listener looks along -z, its right +x; only the way matters: the distance is the gain's.)
  const n = Math.hypot(right, up, ahead) || 1;
  panner.positionX.setTargetAtTime(right / n, at, 0.04);
  panner.positionY.setTargetAtTime(up / n, at, 0.04);
  panner.positionZ.setTargetAtTime(-ahead / n, at, 0.04);
}

/** A sound placed in the world: play into `input`; `at` where it is now. */
export class Emitter {
  readonly input: GainNode;
  at: At = { x: 0, y: 0, z: 0 };
  /** The ways it was last heard by (the straight one first), for whoever measures. */
  heard: { direct: Way & { distance: number; over: number }; echoes: Way[] } | null = null;
  /** What stood over its echoes' ways as last looked at, and when (audio time). */
  private over: { answers: readonly Answer[]; when: number; ways: number[] } | null = null;
  private readonly direct: Tap;
  private readonly echoes: Tap[];
  private readonly late: GainNode;
  /** How its recording is heard (paths.ts `Heard`): as it is from so far; off how many of the land's slopes (`ECHOES`). */
  constructor(ctx: BaseAudioContext, to: AudioNode, late: AudioNode, private readonly heardAs: Heard = AS_THE_GATE, echoes = ECHOES) {
    this.input = new GainNode(ctx);
    this.direct = new Tap(ctx, to, true);
    this.echoes = Array.from({ length: echoes }, () => new Tap(ctx, to, false));
    for (const t of [this.direct, ...this.echoes]) this.input.connect(t.in);
    // (Into the late echo as heard from where it is: after its own way.)
    this.late = new GainNode(ctx, { gain: 0 });
    this.direct.in.connect(this.late).connect(late);
  }

  hear(h: Hearing, answers: readonly Answer[], send: number, at: number, nyquist: number) {
    // (Farther than any way heard, `Tap.set`: silent, the land between never gone through. A gate on another world is put 10,000 km off.)
    if (Math.hypot(this.at.x - h.ear.x, this.at.y - h.ear.y, this.at.z - h.ear.z) / Math.max(1, h.medium.speed) >= LONGEST - 0.05) {
      this.heard = null;
      for (const t of [this.direct, ...this.echoes]) t.set(null, at, nyquist);
      this.late.gain.setTargetAtTime(0, at, 0.15);
      return;
    }
    const d = direct(this.at, h.ear, h.ground, h.medium, h.soft, this.heardAs);
    // (What stands over its echoes' ways looked at again at most so often: some 24 places of the land each, for each slope and each sound.)
    if (this.echoes.length > 0 && (this.over?.answers !== answers || at - this.over.when >= LOOKS_EVERY)) this.over = { answers, when: at, ways: waysOver(this.at, h.ear, answers, h.ground) };
    const e = this.echoes.length > 0 ? echoesOf(this.at, h.ear, answers, h.medium, this.echoes.length, this.over!.ways, this.heardAs) : [];
    this.heard = { direct: d, echoes: e };
    this.direct.set(d, at, nyquist);
    this.echoes.forEach((t, i) => t.set(e[i] ?? null, at, nyquist));
    this.late.gain.setTargetAtTime(send > 0 && d.delay < LONGEST ? send * d.gain * reverberant(d.distance) : 0, at, 0.15);
  }

  disconnect() {
    this.input.disconnect();
    this.late.disconnect();
    for (const t of [this.direct, ...this.echoes]) t.disconnect();
  }
}

/** The scene: its emitters, the ear, the land's answers, the late echo, and the air at the ear over all of it. */
export class SpatialScene {
  private readonly out: GainNode;
  private readonly air: BiquadFilterNode;
  private readonly lates: { send: GainNode; echo: ConvolverNode }[];
  /** How late the late echo starts (its way to the nearest slope and back): before the convolver, so its impulse holds no silence (the browser's normalizing would make a longer one louder). */
  private readonly lateStart: DelayNode;
  private live = 0;
  private readonly emitters = new Set<Emitter>();
  private answers: Answer[] = [];
  private lookedFrom: { at: At; ground: Heights; when: number } | null = null;
  private late = { decay: 0, predelay: 0, brightness: 0, send: 0 };
  private asked = 0;

  constructor(
    private readonly ctx: BaseAudioContext,
    to: AudioNode,
    private readonly renderer: Renderer,
  ) {
    this.air = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 20000 });
    this.out = new GainNode(ctx, { gain: 0 });
    this.air.connect(this.out).connect(to);
    // Two late echoes, the new one crossfaded in when the place changes (never swapped under a sound still ringing).
    this.lateStart = new DelayNode(ctx, { maxDelayTime: LONGEST });
    this.lates = [0, 1].map(() => {
      const send = new GainNode(ctx, { gain: 0 });
      const echo = new ConvolverNode(ctx);
      this.lateStart.connect(send).connect(echo).connect(this.air);
      return { send, echo };
    });
  }

  /** A new sound in the scene, played into its `input`, its recording heard as it is from `heard.reference` m (the gate's by default), off `echoes` of the land's slopes. */
  emitter(heard: Heard = AS_THE_GATE, echoes = ECHOES): Emitter {
    const e = new Emitter(this.ctx, this.air, this.lateStart, heard, echoes);
    this.emitters.add(e);
    return e;
  }

  remove(e: Emitter) {
    e.disconnect();
    this.emitters.delete(e);
  }

  /** The slopes answering the ear now (land.ts), for whoever measures. */
  get land(): readonly Answer[] {
    return this.answers;
  }

  /** The ear, the land and the air now, at `at` (audio time): every emitter heard again. */
  hear(h: Hearing, at = this.ctx.currentTime) {
    const nyquist = this.ctx.sampleRate / 2 - 100;
    this.out.gain.setTargetAtTime(h.level, at, 0.3);
    this.air.frequency.setTargetAtTime(Math.min(nyquist, Math.max(200, h.cutoff || 200)), at, 0.3);
    // (No air: nothing heard, the land round not looked at either.)
    if (h.level <= 0) {
      this.answers = [];
      this.lookedFrom = null;
      return;
    }
    const was = this.lookedFrom;
    // (Flying, looked at again at most so often: each look is a thousand places of the land.)
    const moved = was ? Math.hypot(h.ear.x - was.at.x, h.ear.y - was.at.y, h.ear.z - was.at.z) : Infinity;
    if (was && was.ground === h.ground && moved < AGAIN * 20 && at - was.when < LOOKS_EVERY) {
      for (const e of this.emitters) e.hear(h, this.answers, this.late.send, at, nyquist);
      return;
    }
    if (!was || was.ground !== h.ground || moved > AGAIN) {
      this.answers = surroundings(h.ear, h.ground);
      this.lookedFrom = { at: { x: h.ear.x, y: h.ear.y, z: h.ear.z }, ground: h.ground, when: at };
      this.lateFor(lateOf(this.answers), at);
    }
    for (const e of this.emitters) e.hear(h, this.answers, this.late.send, at, nyquist);
  }

  /** The late echo for a place, made off the page's thread (renderer.ts), crossfaded in; only when it changes enough to be heard; none in the open. */
  private lateFor(late: { decay: number; predelay: number; brightness: number; send: number }, at: number) {
    if (late.send <= 0) {
      if (this.late.send <= 0) return;
      this.late = late;
      ++this.asked;
      // (What still rings in it rings out: the emitters send it nothing more.)
      return;
    }
    if (Math.abs(late.decay - this.late.decay) < 0.25 && Math.abs(late.send - this.late.send) < 0.03) return;
    this.late = late;
    const asked = ++this.asked;
    this.renderer.run({ kind: 'echo', rate: this.ctx.sampleRate, decay: late.decay, brightness: late.brightness, seed: 7, salt: 233, predelay: 0.01 }, (made) => {
      if (asked !== this.asked) return;
      const t = Math.max(at, this.ctx.currentTime);
      const next = 1 - this.live;
      this.lateStart.delayTime.setTargetAtTime(Math.min(LONGEST - 0.05, late.predelay), t, 0.05);
      this.lates[next]!.echo.buffer = bufferOf(this.ctx, made);
      this.lates[this.live]!.send.gain.setTargetAtTime(0, t, 0.2);
      this.lates[next]!.send.gain.setTargetAtTime(1, t, 0.2);
      this.live = next;
    });
  }

  close() {
    for (const e of this.emitters) e.disconnect();
    this.emitters.clear();
    this.out.disconnect();
  }
}
