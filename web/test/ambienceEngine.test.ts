// The soundscape's mixer (lib/ambience/engine.ts) on a fake audio context (Vitest has no Web Audio): a voice is built
// only while it is heard and taken down when it has been silent a while, the hits start at their moment on the audio
// clock, and leaving a planet takes every node down.
import { ATMOSPHERE_PRESETS, deriveEnvironment, type Environment, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { AmbienceEngine, DIP_FLOOR, DIP_MOST, dipCurve, planetPlace } from '../src/lib/ambience/engine.ts';
import { THUNDER_LOUDNESS, figuresOf } from '../src/lib/ambience/voices.ts';
import { THUNDER_TUNING } from '../src/lib/ambience/thunder.ts';
import { conditionsAt, hitsBetween, thunderOf } from '../src/lib/ambience/score.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';

class FakeParam {
  value: number;
  events: { kind: string; value: unknown; at: number }[] = [];
  constructor(value = 0) {
    this.value = value;
  }
  setValueAtTime(value: number, at: number) {
    this.events.push({ kind: 'set', value, at });
    return this;
  }
  setTargetAtTime(value: number, at: number) {
    this.events.push({ kind: 'target', value, at });
    return this;
  }
  linearRampToValueAtTime(value: number, at: number) {
    this.events.push({ kind: 'ramp', value, at });
    return this;
  }
  exponentialRampToValueAtTime(value: number, at: number) {
    this.events.push({ kind: 'exp', value, at });
    return this;
  }
  setValueCurveAtTime(value: Float32Array, at: number) {
    this.events.push({ kind: 'curve', value, at });
    return this;
  }
  cancelScheduledValues() {
    return this;
  }
}

class FakeNode {
  readonly outputs = new Set<FakeNode>();
  disconnected = false;
  constructor(readonly ctx: FakeContext, readonly kind: string) {
    ctx.nodes.push(this);
  }
  connect(node: FakeNode) {
    this.outputs.add(node);
    return node;
  }
  disconnect() {
    this.outputs.clear();
    this.disconnected = true;
  }
}

class FakeSource extends FakeNode {
  startedAt: number | null = null;
  stoppedAt: number | null = null;
  onended: (() => void) | null = null;
  buffer: { duration: number } | null = null;
  loop = false;
  playbackRate = new FakeParam(1);
  frequency = new FakeParam(440);
  type = '';
  start(at: number) {
    this.startedAt = at;
  }
  stop(at: number) {
    this.stoppedAt = at;
  }
}

class FakeContext {
  readonly nodes: FakeNode[] = [];
  currentTime = 100;
  sampleRate = 8000;
  state = 'running';
  destination = new FakeNode(this, 'destination');
  get sources() {
    return this.nodes.filter((n): n is FakeSource => n instanceof FakeSource);
  }
  /** The audio clock moves on: sources stopped by then end. */
  advance(seconds: number) {
    this.currentTime += seconds;
    for (const s of this.sources) {
      if (s.stoppedAt !== null && s.stoppedAt <= this.currentTime && s.onended) {
        const end = s.onended;
        s.onended = null;
        end();
      }
    }
  }
  createGain() {
    return Object.assign(new FakeNode(this, 'gain'), { gain: new FakeParam(1) });
  }
  createBiquadFilter() {
    return Object.assign(new FakeNode(this, 'filter'), { type: 'lowpass', frequency: new FakeParam(350), Q: new FakeParam(1) });
  }
  createStereoPanner() {
    return Object.assign(new FakeNode(this, 'panner'), { pan: new FakeParam(0) });
  }
  createDynamicsCompressor() {
    return Object.assign(new FakeNode(this, 'compressor'), { threshold: new FakeParam(), knee: new FakeParam(), ratio: new FakeParam(), attack: new FakeParam(), release: new FakeParam() });
  }
  createDelay() {
    return Object.assign(new FakeNode(this, 'delay'), { delayTime: new FakeParam(0) });
  }
  createWaveShaper() {
    return Object.assign(new FakeNode(this, 'shaper'), { curve: null, oversample: 'none' });
  }
  createConvolver() {
    return Object.assign(new FakeNode(this, 'convolver'), { buffer: null });
  }
  createBufferSource() {
    return new FakeSource(this, 'buffer');
  }
  createOscillator() {
    return new FakeSource(this, 'oscillator');
  }
  createBuffer(channels: number, length: number, rate: number) {
    return { duration: length / rate, numberOfChannels: channels, copyToChannel() {} };
  }
}

const SEED = 4242;
const ENV: Environment = { ...deriveEnvironment(SEED), biome: 'forest', variant: 'mixed', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };

function setup() {
  const ctx = new FakeContext();
  const timers: { fn: () => void; at: number }[] = [];
  let clock = 1_000_000;
  const out = ctx.createGain();
  const engine = new AmbienceEngine(ctx as unknown as BaseAudioContext, out as unknown as AudioNode, {
    every: () => () => {},
    after: (fn, ms) => void timers.push({ fn, at: clock + ms }),
  });
  /** A second passes on both clocks, and the mixer's tick and any timers due run. */
  const second = (n = 1) => {
    for (let i = 0; i < n; i++) {
      clock += 1000;
      ctx.advance(1);
      for (const t of timers.splice(0).filter((t) => t.at <= clock || (timers.push(t), false))) t.fn();
      engine.tick();
    }
  };
  const place = (weather: WeatherKind, env = ENV, key = 'forest') => planetPlace({ key, now: () => clock, env, seed: SEED, weather });
  return { ctx, engine, second, place, now: () => clock };
}

const live = (ctx: FakeContext) => ctx.sources.filter((s) => s.stoppedAt === null);

describe('the ambience mixer', () => {
  it('builds a bed only while it is heard, and takes it down after a few silent seconds', () => {
    const { ctx, engine, second, place } = setup();
    engine.setPlace(place('clear'));
    // The wind alone: its noises and the slow noises that make it wander.
    expect(engine.report().beds.map((b) => b.id)).toEqual(['wind']);
    const wind = live(ctx).length;
    expect(wind).toBeGreaterThan(2);
    engine.setPlace(place('rain'));
    second();
    const raining = live(ctx).length;
    expect(raining).toBeGreaterThan(wind);
    engine.setPlace(place('clear'));
    second();
    // Silent, still there for a while...
    expect(live(ctx).length).toBe(raining);
    second(5);
    // ... then taken down: its sources stopped and every one of its nodes disconnected once they end.
    expect(live(ctx).length).toBe(wind);
    second();
    const rainSources = ctx.sources.filter((s) => s.stoppedAt !== null);
    expect(rainSources.length).toBe(raining - wind);
    for (const s of rainSources) expect(s.disconnected).toBe(true);
  });

  it('builds nothing on an airless world, and nothing while the context is suspended', () => {
    const { ctx, engine, place } = setup();
    engine.setPlace(place('storm', { ...ENV, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }, 'airless'));
    expect(ctx.sources).toEqual([]);
    const suspended = setup();
    suspended.ctx.state = 'suspended';
    suspended.engine.setPlace(suspended.place('storm'));
    // Only the context's output and the bus.
    expect(suspended.ctx.nodes.length).toBe(2);
  });

  it('starts each thunder at its moment on the audio clock', () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('storm'));
    const world = soundWorld(ENV, SEED);
    const expected: number[] = [];
    for (let i = 0; i < 120; i++) {
      // The next tick, a second on: it schedules from where the last stopped (2.5 s ahead of it) to 2.5 s ahead.
      const at = ctx.currentTime + 1;
      const t = now() + 1000;
      const c = conditionsAt(world, ENV, t, t, { weather: 'storm' });
      for (const hit of hitsBetween(ENV, world, c, t + 1500, t + 2500)) expected.push(at + (hit.at - t) / 1000);
      second();
    }
    expect(expected.length).toBeGreaterThan(3);
    // A thunder: its own rendered buffer, played once (not looped), started at its moment.
    const once = ctx.sources.filter((s) => s.kind === 'buffer' && !s.loop && s.startedAt !== null).map((s) => s.startedAt!);
    for (const at of expected) expect(once.some((s) => Math.abs(s - at) < 1e-6), `${at}`).toBe(true);
    expect(engine.report().hits).toBeGreaterThanOrEqual(expected.length);
  });

  it('fades out and takes everything down on leaving a planet, then builds the next', () => {
    const { ctx, engine, second, place } = setup();
    engine.setPlace(place('rain'));
    second(3);
    const before = ctx.nodes.length;
    engine.setPlace(null);
    second(2);
    for (const s of ctx.sources) expect(s.stoppedAt).not.toBeNull();
    // Every node the planet's soundscape made (all but the context's output and the bus it plays into).
    for (const n of ctx.nodes.slice(2, before)) expect(n.disconnected, n.kind).toBe(true);
    expect(engine.report().on).toBe(false);
    engine.setPlace(place('clear', ENV, 'another'));
    expect(live(ctx).length).toBeGreaterThan(2);
    expect(engine.report().beds.map((b) => b.id)).toEqual(['wind']);
  });

  it('keeps its chain when the same place is given again (the viewer moving its hour)', () => {
    const { ctx, engine, second, place } = setup();
    engine.setPlace(place('clear'));
    second();
    const nodes = ctx.nodes.length;
    engine.setPlace(place('clear'));
    second();
    expect(ctx.nodes.length).toBe(nodes);
  });

  it('dips the rain and the wind under a loud close strike by its loudness over time (a few dB), not under a far one', () => {
    const dipsUnder = (distance: number) => {
      const { ctx, engine, second, place, now } = setup();
      engine.setPlace(place('clear'));
      second();
      const before = ctx.nodes.map((n) => (n as unknown as { gain?: FakeParam }).gain).filter((g): g is FakeParam => g instanceof FakeParam);
      const th = thunderOf(SEED, 1, distance, 343);
      engine.play({ id: 'strike', at: now() + th.delay * 1000, voice: 'thunder', pan: 0, thunder: th });
      const when = ctx.currentTime + th.delay;
      // One of the beds' dips (a gain there before) follows a near one from its moment, back to 1 at its end; a
      // distant one has none (0 dB).
      const dips = before.flatMap((g) => g.events.filter((e) => e.kind === 'curve' && Math.abs(e.at - when) < 1e-6).map((e) => e.value as Float32Array));
      expect(dips.length).toBeLessThanOrEqual(1);
      if (dips.length === 0) return 0;
      expect(dips[0]![dips[0]!.length - 1]).toBe(1);
      return 20 * Math.log10(Math.min(...dips[0]!));
    };
    // Under a loud close strike only: a few dB at its blast; nothing under the distant ones.
    const close = dipsUnder(0.3);
    const mid = dipsUnder(3);
    const far = dipsUnder(12);
    expect(close).toBeGreaterThanOrEqual(-DIP_MOST - 1e-6);
    expect(close).toBeLessThan(-1);
    // Distant (their nearest part beyond DIP_NEAR): no dip at all, however strong.
    expect(mid).toBe(0);
    expect(far).toBe(0);
  });

  it('dips the beds under thunders that overlap as the deepest of them does, not by their sum', () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    const before = ctx.nodes.map((n) => (n as unknown as { gain?: FakeParam }).gain).filter((g): g is FakeParam => g instanceof FakeParam);
    // Two near strikes (the loudest first: it takes the first dip, the other the next), and a distant one.
    const near = thunderOf(SEED, 1, 0.3, 343);
    const nearToo = thunderOf(SEED, 3, 0.6, 343);
    const far = thunderOf(SEED, 2, 6, 343);
    engine.play({ id: 'near', at: now(), voice: 'thunder', pan: 0, thunder: near });
    engine.play({ id: 'nearToo', at: now(), voice: 'thunder', pan: 0, thunder: nearToo });
    engine.play({ id: 'far', at: now(), voice: 'thunder', pan: 0, thunder: far });
    // The distant one dips nothing: two curves, the near ones'.
    const curves = before.flatMap((g) => g.events.filter((e) => e.kind === 'curve').map((e) => ({ at: e.at, curve: e.value as Float32Array })));
    expect(curves.length).toBe(2);
    // Both from the same moment, a point every 0.1 s: together never deeper than the deepest one alone can go.
    const together = Array.from({ length: Math.min(curves[0]!.curve.length, curves[1]!.curve.length) }, (_, k) => curves[0]!.curve[k]! * curves[1]!.curve[k]!);
    expect(20 * Math.log10(Math.min(...together))).toBeGreaterThanOrEqual(-DIP_MOST - 1e-6);
    // Where the first is the deeper, the second's dip adds nothing.
    const deepest = together.indexOf(Math.min(...together));
    if (curves[0]!.curve[deepest]! < 1) expect(curves[1]!.curve[deepest]).toBeCloseTo(1, 6);
  });

  it("makes the dip's curve from the thunder's loudness: at once, deeper the louder, back smoothly", () => {
    const flat = (level: number, n = 20) => new Float32Array(n).fill(level);
    const full = dipCurve(flat(THUNDER_LOUDNESS));
    expect(20 * Math.log10(full[0]!)).toBeCloseTo(-DIP_MOST, 6);
    const half = dipCurve(flat(THUNDER_LOUDNESS / 2));
    expect(20 * Math.log10(half[0]!)).toBeLessThan(-1);
    expect(half[0]).toBeGreaterThan(full[0]!);
    // A tenth of a full blast's loudness (a distant one): none.
    expect(Math.min(...dipCurve(flat(THUNDER_LOUDNESS / 10)))).toBe(1);
    // Under the floor: no dip at all.
    expect(Math.min(...dipCurve(flat(THUNDER_LOUDNESS * 10 ** ((DIP_FLOOR - 1) / 20))))).toBe(1);
    // After the thunder, back up step by step (never a jump of more than 2 dB a tenth of a second), to 1 at the end.
    for (let k = 20; k < full.length; k++) {
      expect(full[k]!).toBeGreaterThanOrEqual(full[k - 1]!);
      expect(20 * Math.log10(full[k]! / full[k - 1]!)).toBeLessThan(2);
    }
    expect(full[full.length - 1]).toBe(1);
  });

  it("echoes a thunder in the open air off the land, late and swelling, never in the place's short room-like echo", () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    // The place's echo and the land's: the two convolvers; what feeds each, before the thunder.
    const convolvers = ctx.nodes.filter((n) => n.kind === 'convolver');
    expect(convolvers.length).toBe(2);
    const feeding = (target: FakeNode) => ctx.nodes.filter((n) => n.outputs.has(target));
    const into = (target: FakeNode) => {
      // The node feeding a convolver (its send's gain), and every node feeding that.
      const send = feeding(target);
      return new Set([...send, ...send.flatMap(feeding)]);
    };
    const before = convolvers.map(into);
    const nodes = ctx.nodes.length;
    engine.play({ id: 'strike', at: now(), voice: 'thunder', pan: 0, thunder: thunderOf(SEED, 1, 0.3, 343) });
    const added = new Set(ctx.nodes.slice(nodes));
    // The thunder's new nodes feed one convolver (the land's), not the other (the place's).
    const fed = convolvers.map((c, i) => [...into(c)].filter((n) => !before[i]!.has(n) && added.has(n)).length);
    expect(fed.filter((n) => n > 0).length).toBe(1);
  });

  it("renders a thunder at the rate and with the figures the sound tuner asks for (its comparisons)", () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    const made: { length: number; rate: number }[] = [];
    const createBuffer = ctx.createBuffer.bind(ctx);
    ctx.createBuffer = (channels: number, length: number, rate: number) => {
      if (channels === 2) made.push({ length, rate });
      return createBuffer(channels, length, rate);
    };
    const th = thunderOf(SEED, 7, 1, 343);
    engine.play({ id: 'as', at: now(), voice: 'thunder', pan: 0, thunder: th });
    engine.play({ id: 'fine', at: now(), voice: 'thunder', pan: 0, thunder: { ...th, rate: 48000 } });
    engine.play({ id: 'crisp', at: now(), voice: 'thunder', pan: 0, thunder: { ...th, tuning: { micro: 0.3 } } });
    expect(made.map((m) => m.rate)).toEqual([24000, 48000, 24000]);
    // The same flash: as long at either rate.
    expect(made[1]!.length / 48000).toBeCloseTo(made[0]!.length / 24000, 2);
  });

  it("plays a thunder with the model's figures, its flash's own over them, and the tuner's over both", () => {
    const th = thunderOf(SEED, 7, 1, 343);
    const own = figuresOf(th);
    expect(own.micro).toBe(th.bolt.micro);
    expect(own.beam).toBe(th.bolt.beam);
    expect(own.echo).toBe(THUNDER_TUNING.echo);
    const tuned = figuresOf({ ...th, tuning: { micro: 0.3, echo: 0 } });
    expect(tuned.micro).toBe(0.3);
    expect(tuned.echo).toBe(0);
    expect(tuned.beam).toBe(th.bolt.beam);
  });

  it('plays thunder on its own track, which the mixer can mute', () => {
    const { ctx, engine, second, place } = setup();
    engine.setPlace(place('storm'));
    second();
    expect(engine.report().tracks.map((t) => t.id)).toEqual(['thunder']);
    const params = ctx.nodes.map((n) => (n as unknown as { gain?: FakeParam }).gain).filter((g): g is FakeParam => g instanceof FakeParam);
    const counts = new Map(params.map((p) => [p, p.events.length]));
    engine.setMuted(['thunder']);
    expect(engine.report().tracks[0]!.muted).toBe(true);
    // The tracks' gains alone are moved (each track's own and its send into the place's echo): the thunder's two to
    // 0, its echo with it, and back to 1 once heard again.
    const moved = params.filter((p) => p.events.length > counts.get(p)!);
    expect(moved.length).toBe(4);
    const thunder = moved.filter((p) => p.events.at(-1)!.value === 0);
    expect(thunder.length).toBe(2);
    engine.setMuted([]);
    for (const p of thunder) expect(p.events.at(-1)).toMatchObject({ kind: 'target', value: 1 });
    expect(engine.report().tracks[0]!.muted).toBe(false);
  });

  it("builds hail's textures for the ground the planet has, and no other", () => {
    const { ctx, engine, now } = setup();
    const world = soundWorld(ENV, SEED);
    const made: number[] = [];
    const createBuffer = ctx.createBuffer.bind(ctx);
    ctx.createBuffer = (channels: number, length: number, rate: number) => {
      if (channels === 2) made.push(length);
      return createBuffer(channels, length, rate);
    };
    const conditions = { ...conditionsAt(world, ENV, now(), now(), { weather: 'storm' }) };
    conditions.weather = { ...conditions.weather, hail: 0.6, rain: 0 };
    engine.setPlace({ key: 'hail', now, at: () => ({ world, env: ENV, conditions }) });
    expect(engine.report().beds.map((b) => b.id)).toContain('hail');
    const present = Object.values(world.ground).filter((share) => share > 0.03).length;
    // One stereo texture (5 s at 24 kHz) for each ground the forest has, three layers each.
    expect(made.filter((length) => length === 5 * 24000).length).toBe(present);
    expect(present).toBeGreaterThan(0);
    expect(present).toBeLessThan(4);
  });

  it('plays the gate room on Earth', () => {
    const { engine } = setup();
    engine.setPlace(planetPlace({ key: 'earth', now: () => 0, env: ENV, seed: 1, earth: true }));
    expect(engine.report().beds.map((b) => b.id)).toEqual(['roomTone', 'hum']);
    expect(engine.report().kind).toBe('gateRoom');
  });
});
