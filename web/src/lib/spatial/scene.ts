// The spatial sound engine (docs/SOUND_PLAN.md, "The spatial sound engine"; the owner's request, 2026-12-11: "a proper 3D spatial sound engine that we
// can build upon"): sounds placed in a 3D world (emitters) heard by one ear, on Web Audio. Each emitter is heard by every way its sound takes
// (paths.ts, land.ts): straight to the ear, as late as its way at the speed of sound (so a moving ear or source hears Doppler's shift by itself), its
// highs taken by the air and by a ridge between, round the head by its HRTF; off the ground just after; off the slopes round the ear, late, each
// from its own side (cheaper panning: an echo is less sharp to the ear); and into the place's late echo, more of it the farther it is. The air
// where the ear is (air.ts) sets the level and the highs of all of it: none out of the air.
//
// Built to grow: an emitter is a node to play into, placed and moved at will (the gate now; a character, a waterfall, a strike of lightning
// next). The ear is set each beat, with the land and the air where it is; the land round it is looked at again only as it moves (`AGAIN`).
// The context's own listener is never moved (browsers differ on it): every way is placed in the ear's frame here.
import type { Renderer } from '../ambience/renderer.ts';
import { bufferOf } from '../ambience/kit.ts';
import { bounce, direct, type At, type Ear, type Heights, type Medium, type Towards, type Way } from './paths.ts';
import { echoesOf, lateOf, reverberant, surroundings, type Answer } from './land.ts';

/** What the ear hears from now: where it is, the land, the air there (its medium, its level and highs: air.ts `airAt`), how soft the ground is (0 rock to 1 grass, snow). */
export type Hearing = { ear: Ear; ground: Heights; medium: Medium; level: number; cutoff: number; soft: number };

/** The longest a way may be (s): its delay line's length. Farther, it is not heard. */
export const LONGEST = 12;
/** How many of the land's echoes each emitter has. */
export const ECHOES = 5;
/** The land is looked at again once the ear has moved this far (m), or the land has changed (another world, the chart moved). */
export const AGAIN = 30;

/** One way of a sound: its delay, the air's highs, its gain, its side. */
class Tap {
  readonly in: DelayNode;
  private readonly air: BiquadFilterNode;
  readonly gain: GainNode;
  private readonly panner: PannerNode;
  constructor(ctx: BaseAudioContext, to: AudioNode, head: boolean) {
    this.in = new DelayNode(ctx, { maxDelayTime: LONGEST });
    this.air = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 20000 });
    this.gain = new GainNode(ctx, { gain: 0 });
    this.panner = new PannerNode(ctx, { panningModel: head ? 'HRTF' : 'equalpower', distanceModel: 'inverse', rolloffFactor: 0, refDistance: 1 });
    this.in.connect(this.air).connect(this.gain).connect(this.panner).connect(to);
  }
  set(way: Way | null, at: number, nyquist: number) {
    const heard = way && way.delay < LONGEST - 0.05;
    this.gain.gain.setTargetAtTime(heard ? way.gain : 0, at, 0.08);
    if (!heard) return;
    // (Its way's length changes smoothly: no click, its pitch moving as it would.)
    this.in.delayTime.setTargetAtTime(way.delay, at, 0.2);
    this.air.frequency.setTargetAtTime(Math.min(way.cutoff, nyquist), at, 0.08);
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
  heard: { direct: Way & { distance: number; over: number }; bounce: Way | null; echoes: Way[] } | null = null;
  private readonly direct: Tap;
  private readonly bounce: Tap;
  private readonly echoes: Tap[];
  private readonly late: GainNode;
  constructor(ctx: BaseAudioContext, to: AudioNode, late: AudioNode) {
    this.input = new GainNode(ctx);
    this.direct = new Tap(ctx, to, true);
    this.bounce = new Tap(ctx, to, false);
    this.echoes = Array.from({ length: ECHOES }, () => new Tap(ctx, to, false));
    for (const t of [this.direct, this.bounce, ...this.echoes]) this.input.connect(t.in);
    // (Into the late echo as heard from where it is: after its own way.)
    this.late = new GainNode(ctx, { gain: 0 });
    this.direct.in.connect(this.late).connect(late);
  }

  hear(h: Hearing, answers: readonly Answer[], send: number, at: number, nyquist: number) {
    const d = direct(this.at, h.ear, h.ground, h.medium);
    const b = bounce(this.at, h.ear, h.ground, h.medium, h.soft);
    const e = echoesOf(this.at, h.ear, answers, h.medium, ECHOES);
    this.heard = { direct: d, bounce: b, echoes: e };
    this.direct.set(d, at, nyquist);
    this.bounce.set(b, at, nyquist);
    this.echoes.forEach((t, i) => t.set(e[i] ?? null, at, nyquist));
    this.late.gain.setTargetAtTime(d.delay < LONGEST ? send * d.gain * reverberant(d.distance) : 0, at, 0.15);
  }

  disconnect() {
    this.input.disconnect();
    this.late.disconnect();
    for (const t of [this.direct, this.bounce, ...this.echoes]) t.disconnect();
  }
}

/** The scene: its emitters, the ear, the land's answers, the late echo, and the air at the ear over all of it. */
export class SpatialScene {
  private readonly out: GainNode;
  private readonly air: BiquadFilterNode;
  private readonly lates: { send: GainNode; echo: ConvolverNode }[];
  private live = 0;
  private readonly emitters = new Set<Emitter>();
  private answers: Answer[] = [];
  private lookedFrom: { at: At; ground: Heights } | null = null;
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
    this.lates = [0, 1].map(() => {
      const send = new GainNode(ctx, { gain: 0 });
      const echo = new ConvolverNode(ctx);
      send.connect(echo).connect(this.air);
      return { send, echo };
    });
  }

  /** A new sound in the scene, played into its `input`. */
  emitter(): Emitter {
    const into = new GainNode(this.ctx);
    into.connect(this.lates[0]!.send);
    into.connect(this.lates[1]!.send);
    const e = new Emitter(this.ctx, this.air, into);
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
    const was = this.lookedFrom;
    if (!was || was.ground !== h.ground || Math.hypot(h.ear.x - was.at.x, h.ear.y - was.at.y, h.ear.z - was.at.z) > AGAIN) {
      this.answers = surroundings(h.ear, h.ground);
      this.lookedFrom = { at: { x: h.ear.x, y: h.ear.y, z: h.ear.z }, ground: h.ground };
      this.lateFor(lateOf(this.answers), at);
    }
    const nyquist = this.ctx.sampleRate / 2 - 100;
    this.out.gain.setTargetAtTime(h.level, at, 0.3);
    this.air.frequency.setTargetAtTime(Math.min(nyquist, Math.max(200, h.cutoff || 200)), at, 0.3);
    for (const e of this.emitters) e.hear(h, this.answers, this.late.send, at, nyquist);
  }

  /** The late echo for a place, made off the page's thread (renderer.ts), crossfaded in; only when it changes enough to be heard. */
  private lateFor(late: { decay: number; predelay: number; brightness: number; send: number }, at: number) {
    if (Math.abs(late.decay - this.late.decay) < 0.25 && Math.abs(late.send - this.late.send) < 0.03) return;
    this.late = late;
    const asked = ++this.asked;
    this.renderer.run({ kind: 'echo', rate: this.ctx.sampleRate, decay: late.decay, brightness: late.brightness, seed: 7, salt: 233, predelay: late.predelay }, (made) => {
      if (asked !== this.asked) return;
      const t = Math.max(at, this.ctx.currentTime);
      const next = 1 - this.live;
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
