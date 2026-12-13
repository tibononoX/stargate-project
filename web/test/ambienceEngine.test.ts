// The soundscape's mixer (lib/ambience/engine.ts) on a fake audio context (Vitest has no Web Audio): a voice is built
// only while it is heard and taken down when it has been silent a while, the hits start at their moment on the audio
// clock, and leaving a planet takes every node down.
import { ATMOSPHERE_PRESETS, deriveEnvironment, type Environment, type GatePhase, type GateState, type WeatherKind } from '@stargate/shared';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { AmbienceEngine, DIP_FLOOR, DIP_MOST, LAND_PARTS, MAX_FOLEY, MAX_OTHERS, dipCurve, planetPlace } from '../src/lib/ambience/engine.ts';
import { sayCue, type CharacterCue } from '../src/lib/character/cues.ts';
import { Graph, Kit, held, to, type Outs } from '../src/lib/ambience/kit.ts';
import { runJob } from '../src/lib/ambience/render.ts';
import type { Renderer } from '../src/lib/ambience/renderer.ts';
import { THUNDER_LOUDNESS, figuresOf, startBed } from '../src/lib/ambience/voices.ts';
import { lifeOf, songOf } from '../src/lib/ambience/life.ts';
import { boomStrike, textureOf, waveStrike } from '../src/lib/ambience/ground.ts';
import { THUNDER_TUNING, airCutoff } from '../src/lib/ambience/thunder.ts';
import { bedsOf, conditionsAt, hitsBetween, landInWind, landRoll, thunderOf, thunderThrough, thundersBetween } from '../src/lib/ambience/score.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';
import { DUCK, HUSH_BACK, IRIS_MUFFLE, gatePlaceOf, startleHits } from '../src/lib/ambience/gate.ts';
import { AudioManager, GatePath, diffuseIn3d } from '../src/lib/audio.ts';
import { WHEN } from '../src/lib/vortex.ts';
import { lifeBeds } from '../src/lib/ambience/score.ts';

// A job's buffers made once for the whole file (render.ts is pure: the same job gives the same samples, ambienceRender.test.ts),
// shared by every mixer set up here: each used to make the same noises and choruses again, most of this file's time.
vi.mock('../src/lib/ambience/render.ts', async (original) => {
  const render = await original<typeof import('../src/lib/ambience/render.ts')>();
  const made = new Map<string, ReturnType<typeof render.runJob>>();
  return {
    ...render,
    runJob: (job: Parameters<typeof render.runJob>[0]) => {
      const key = JSON.stringify(job);
      if (!made.has(key)) made.set(key, render.runJob(job));
      return made.get(key)!;
    },
  };
});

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
  cancelScheduledValues(at: number) {
    this.events = this.events.filter((e) => e.at < at);
    return this;
  }
  /** Its value at `t` from its sets and ramps. */
  at(t: number): number {
    let [value, from] = [this.value, 0];
    for (const e of this.events) {
      const next = e.value as number;
      if (e.at > t) return e.kind === 'ramp' ? value + ((next - value) * (t - from)) / (e.at - from) : value;
      [value, from] = [next, e.at];
    }
    return value;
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
  disconnect(from?: FakeNode) {
    if (from) {
      this.outputs.delete(from);
      return;
    }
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
  offset = 0;
  start(at: number, offset = 0) {
    this.startedAt = at;
    this.offset = offset;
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
/** Nothing grows there: the wind itself, alone. */
const BARE: Environment = { ...deriveEnvironment(SEED), biome: 'saltflat', variant: 'mirror', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };
const ENV: Environment = { ...deriveEnvironment(SEED), biome: 'forest', variant: 'mixed', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };

/** Thunders that are a moment of silence (a storm's, where only when they start matters: each real one takes a while to make). */
const quietThunders: Renderer = {
  run: (job, done) => done(job.kind === 'thunder' ? { channels: [new Float32Array(100), new Float32Array(100)], rate: job.rate, loudness: 1, envelope: new Float32Array(1), roll: [new Float32Array(200), new Float32Array(200)] } : runJob(job)),
};

function setup(renderer?: Renderer) {
  const ctx = new FakeContext();
  const timers: { fn: () => void; at: number }[] = [];
  let clock = 1_000_000;
  const out = ctx.createGain();
  const engine = new AmbienceEngine(ctx as unknown as BaseAudioContext, out as unknown as AudioNode, {
    every: () => () => {},
    ...(renderer ? { renderer } : {}),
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
  return { ctx, engine, second, place, out, now: () => clock };
}

const live = (ctx: FakeContext) => ctx.sources.filter((s) => s.stoppedAt === null);
/** The node a node plays into (its first). */
const only = (n: FakeNode) => [...n.outputs][0] as FakeNode;

describe('the ambience mixer', () => {
  it('builds a bed only while it is heard, and takes it down after a few silent seconds', () => {
    const { ctx, engine, second, place } = setup();
    engine.setPlace(place('clear', BARE));
    expect(engine.report().beds.map((b) => b.id)).toContain('wind');
    const wind = live(ctx).length;
    expect(wind).toBeGreaterThan(0);
    engine.setPlace(place('rain', BARE));
    second();
    const raining = live(ctx).length;
    expect(raining).toBeGreaterThan(wind);
    engine.setPlace(place('clear', BARE));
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
    const { ctx, engine, second, place, now } = setup(quietThunders);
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

  it("makes each thunder once, seconds ahead, and loses none when a whole cell breaks out", () => {
    // Each job finishes when told: what is asked for, and when.
    const asked: { at: number; done: () => void }[] = [];
    const slow: Renderer = { run: (job, done) => (job.kind === 'thunder' ? void asked.push({ at: ctx.currentTime, done: () => quietThunders.run(job, done) }) : quietThunders.run(job, done)) };
    const { ctx, engine, second, place, now } = setup(slow);
    // A forced storm at full strength over the gate.
    const storm = place('storm');
    const full: typeof storm = { ...storm, at: (t) => ({ ...storm.at(t), conditions: { ...storm.at(t).conditions, lightning: 1 } }) };
    engine.setPlace(full);
    const { world, env, conditions } = full.at(now());
    const from = now() + 15_000;
    const due = thundersBetween(env, world, conditions, from, from + 300_000);
    expect(due.length).toBeGreaterThan(30);
    // A cell's: several due within ten seconds.
    expect(Math.max(...due.map((h) => due.filter((o) => o.at >= h.at && o.at < h.at + 10_000).length))).toBeGreaterThan(4);
    for (let s = 0; s < 330; s++) {
      second();
      for (const job of asked) if (job.at <= ctx.currentTime - 2) job.done();
      asked.splice(0, asked.length, ...asked.filter((job) => job.at > ctx.currentTime - 2));
    }
    const started = ctx.sources.filter((s) => s.kind === 'buffer' && !s.loop && s.startedAt !== null);
    const begins = due.map((h) => 100 + (h.at - 1_000_000) / 1000);
    for (const at of begins) {
      const mine = started.filter((s) => Math.abs(s.startedAt! - at) < 0.02);
      expect(mine.length, `${at}`).toBeGreaterThan(0);
      // Made two seconds after it was asked for, and still from its start: its crack is there.
      for (const s of mine) expect(s.offset).toBe(0);
    }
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
    expect(live(ctx).length).toBeGreaterThan(0);
    expect(engine.report().beds.map((b) => b.id)).toContain('wind');
  });

  it("leaves nothing behind however fast one moves from planet to planet, in a storm, its thunders still rolling", () => {
    const { ctx, engine, second, place } = setup(quietThunders);
    for (let i = 0; i < 12; i++) {
      engine.setPlace(place(i % 2 ? 'storm' : 'rain', i % 3 ? ENV : BARE, `planet ${i}`));
      second(i % 4);
    }
    engine.setPlace(null);
    const made = ctx.nodes.length;
    second(2);
    for (const s of ctx.sources) if (s.startedAt !== null) expect(s.stoppedAt).not.toBeNull();
    for (const n of ctx.nodes.slice(2)) expect(n.disconnected, n.kind).toBe(true);
    expect(ctx.nodes.length).toBe(made);
  });

  it('comes in after the whoosh on a journey, at once when a page switches', () => {
    const starts = (prompt: boolean) => {
      const { ctx, engine, second, place, out } = setup();
      engine.setPlace(place('clear'));
      second(2);
      engine.setPlace({ ...place('clear', ENV, 'next'), prompt });
      const volumes = ctx.nodes.filter((n) => n.outputs.has(out)) as unknown as { gain: FakeParam }[];
      return volumes.at(-1)!.gain.events[0]!.at - ctx.currentTime;
    };
    expect(starts(false)).toBeGreaterThan(0.5);
    expect(starts(true)).toBe(0);
  });

  it('builds nothing more of a voice taken down, though a buffer it waited for comes as it fades', () => {
    const ctx = new FakeContext();
    const waiting: (() => void)[] = [];
    const late: Renderer = { run: (job, done) => void (job.kind === 'shared' && job.name === 'brown' ? waiting.push(() => done(runJob(job))) : done(runJob(job))) };
    const graph = new Graph(ctx as unknown as BaseAudioContext, new Kit(ctx as unknown as BaseAudioContext, late));
    graph.oscillator('sine', 100, 0);
    // One part waits for its buffer; the other is built as soon as the voice is set.
    const [slow, quick] = [graph.part((g, at) => g.loop('brown', at)), graph.part((g, at) => g.oscillator('sine', 200, at))];
    const voice = held(graph, {
      set(level, _, at) {
        slow.on(level > 0, at);
        quick.on(level > 0, at);
      },
      stop: (at) => graph.stop(at),
    });
    voice.set(1, {}, 100);
    voice.stop(100.7);
    for (const come of waiting) come();
    ctx.advance(2);
    for (const s of ctx.sources) if (s.startedAt !== null) expect(s.stoppedAt).not.toBeNull();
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

  /** The beds' dip: the one gain that ramps. */
  const dipOf = (ctx: FakeContext) => {
    const ramped = ctx.nodes.map((n) => (n as unknown as { gain?: FakeParam }).gain).filter((g): g is FakeParam => g instanceof FakeParam && g.events.some((e) => e.kind === 'ramp'));
    expect(ramped.length).toBeLessThanOrEqual(1);
    return ramped[0] ?? null;
  };
  const deepest = (dip: FakeParam, from: number) => Math.min(...Array.from({ length: 600 }, (_, k) => dip.at(from + k * 0.1)));

  it('dips the rain and the wind under a loud close strike by its loudness over time (a few dB), not under a far one', () => {
    const dipsUnder = (distance: number) => {
      const { ctx, engine, second, place, now } = setup();
      engine.setPlace(place('clear'));
      second();
      const th = thunderOf(SEED, 1, distance, 343);
      engine.play({ id: 'strike', at: now() + th.delay * 1000, voice: 'thunder', pan: 0, thunder: th });
      const when = ctx.currentTime + th.delay;
      // The beds' gain follows a near one from its moment, back to 1 at its end; a distant one leaves it alone (0 dB).
      const dip = dipOf(ctx);
      if (!dip) return 0;
      expect(dip.at(when - 0.01)).toBe(1);
      expect(dip.at(when + 60)).toBe(1);
      return 20 * Math.log10(deepest(dip, when));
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

  it("plays the sound tester's mix by hand: each layer and one-off sound at its own level, as much of the dips as it wants, then the game's again", () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('rain'));
    second();
    const levels = () => Object.fromEntries(engine.report().beds.map((b) => [b.id, b.level]));
    const game = levels();
    const half = 20 * Math.log10(0.5);
    const mix = { bed: (bed: { id: string }) => (bed.id === 'rain' ? half : 0), hit: () => half, dip: 0, gateDip: 1 };
    engine.setByHand(mix);
    expect(levels().rain).toBeCloseTo(game.rain! / 2, 6);
    expect(levels().wind).toBeCloseTo(game.wind!, 6);
    const th = thunderOf(SEED, 1, 0.3, 343);
    const strike = (id: string) => engine.play({ id, at: now(), voice: 'thunder', pan: 0, thunder: th });
    // No dip under a close strike: the beds' gain stays at 1.
    strike('flat');
    const flat = dipOf(ctx);
    expect(flat ? deepest(flat, ctx.currentTime) : 1).toBe(1);
    // (What it reports is the sound as the game has it, to play again.)
    expect(engine.report().lastHits.at(-1)!.hit).toMatchObject({ thunder: { level: th.level } });
    engine.setByHand(null);
    expect(levels().rain).toBeCloseTo(game.rain!, 6);
    second(60);
    strike('game');
    expect(deepest(dipOf(ctx)!, ctx.currentTime)).toBeLessThan(0.9);
  });

  it("plays only the layers the sound tester asks for, at once, and nothing of the place's own", () => {
    const { engine, second, place, now } = setup(quietThunders);
    const storm = place('storm');
    engine.setPlace(storm);
    second(120);
    const hits = engine.report().hits;
    expect(hits).toBeGreaterThan(0);
    const { world, conditions } = storm.at(now());
    const rain = bedsOf(world, conditions).find((b) => b.id === 'rain')!;
    engine.setPlace({ ...storm, beds: () => [rain] });
    expect(engine.report().beds.filter((b) => b.level > 0).map((b) => b.id)).toEqual(['rain']);
    second(120);
    expect(engine.report().hits).toBe(hits);
    // The place again: its wind back at once.
    engine.setPlace(storm);
    expect(engine.report().beds.filter((b) => b.level > 0).map((b) => b.id)).toContain('wind');
  });

  it('dips the beds under thunders that overlap as the deepest of them does, not by their sum', () => {
    const near = thunderOf(SEED, 1, 0.3, 343);
    const nearToo = thunderOf(SEED, 3, 0.6, 343);
    /** The beds' gain every 50 ms under these strikes, each `after` s from now. */
    const under = (strikes: { thunder: typeof near; after: number }[]) => {
      const { ctx, engine, second, place, now } = setup();
      engine.setPlace(place('clear'));
      second();
      const start = ctx.currentTime;
      strikes.forEach(({ thunder, after }, i) => engine.play({ id: `${i}`, at: now() + after * 1000, voice: 'thunder', pan: 0, thunder }));
      const dip = dipOf(ctx)!;
      return Array.from({ length: 800 }, (_, k) => dip.at(start + 0.025 + k * 0.05));
    };
    const first = under([{ thunder: near, after: 0 }]);
    const later = under([{ thunder: nearToo, after: 1 }]);
    // In either order, one begun within the other's dip: at every moment the deeper of the two.
    for (const both of [under([{ thunder: near, after: 0 }, { thunder: nearToo, after: 1 }]), under([{ thunder: nearToo, after: 1 }, { thunder: near, after: 0 }])]) {
      both.forEach((gain, k) => expect(gain, `${k}`).toBeCloseTo(Math.min(first[k]!, later[k]!), 2));
    }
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

  it("rolls a thunder in the open air off the land, worked out with it, never in the place's short room-like echo", () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    // The place's echo, the only convolver: the thunder's nodes don't feed its sends.
    const [echo, ...others] = ctx.nodes.filter((n) => n.kind === 'convolver');
    expect(others).toEqual([]);
    const feeding = (target: FakeNode) => ctx.nodes.filter((n) => n.outputs.has(target));
    const sends = feeding(echo!).flatMap(feeding);
    const nodes = ctx.nodes.length;
    const at = ctx.currentTime;
    const th = thunderOf(SEED, 1, 0.3, 343);
    engine.play({ id: 'strike', at: now(), voice: 'thunder', pan: 0, thunder: th });
    const added = ctx.nodes.slice(nodes);
    for (const n of added) expect(sends.some((send) => n.outputs.has(send))).toBe(false);
    // Two buffers at its moment: the thunder, and its roll (longer by the echo), each into the thunder's track, the
    // roll at the model's share of it through the gain the land's enclosure and the wind set.
    const [dry, roll] = (added.filter((n) => n.kind === 'buffer' && (n as FakeSource).startedAt === at) as FakeSource[]).sort((a, b) => a.buffer!.duration - b.buffer!.duration);
    const land = soundWorld(ENV, SEED).land;
    expect(roll!.buffer!.duration - dry!.buffer!.duration).toBeCloseTo(THUNDER_TUNING.echoDelay + THUNDER_TUNING.echoDecay * landRoll(land.enclosure).length, 2);
    const gainOf = (n: FakeNode) => (n as unknown as { gain: FakeParam }).gain;
    expect(gainOf(only(roll!)).value / gainOf(only(dry!)).value).toBeCloseTo(THUNDER_TUNING.echo, 6);
    const rollOut = only(only(roll!));
    expect(only(rollOut)).toBe(only(only(dry!)));
    expect(gainOf(rollOut).events[0]).toMatchObject({ kind: 'set' });
  });

  it("echoes a thunder off each range of the land: twice its distance over the speed of sound late, dulled by the air, across the view", () => {
    const { ctx, engine, second, place, now } = setup();
    const here = place('clear');
    engine.setPlace(here);
    second();
    const world = soundWorld(ENV, SEED);
    expect(world.land.echoes.length).toBeGreaterThan(1);
    type Param = { value: number; events: { kind: string; value: unknown }[] };
    const param = (n: FakeNode, name: string) => (n as unknown as Record<string, Param>)[name]!;
    const latest = (p: Param) => (p.events.at(-1)?.value ?? p.value) as number;
    const at = ctx.currentTime;
    const { conditions } = here.at(now());
    const nodes = ctx.nodes.length;
    engine.play({ id: 'strike', at: now(), voice: 'thunder', pan: 0, thunder: thunderOf(SEED, 1, 0.3, 343) });
    const thunder = (ctx.nodes.slice(nodes).filter((n) => n.kind === 'buffer') as FakeSource[])
      .filter((s) => s.startedAt === at && !s.loop)
      .sort((a, b) => a.buffer!.duration - b.buffer!.duration)[0]!;
    const track = only(only(thunder));
    // Its own sound again, the same buffer, from three parts of each range: nothing of a range built before its echo is due.
    const replies = () => ctx.sources.filter((s) => s !== thunder && s.buffer === thunder.buffer);
    const farthest = Math.max(...world.land.echoes.map((e) => (2000 * e.distance * LAND_PARTS[2][1]) / conditions.speed));
    expect(replies().length).toBeLessThan(3 * world.land.echoes.length);
    const seen = new Map<FakeSource, { filter: FakeNode; gain: FakeNode; panner: FakeNode }>();
    for (let s = 0; s < farthest + 2; s++) {
      for (const reply of replies()) {
        if (seen.has(reply)) continue;
        const filter = only(only(reply));
        seen.set(reply, { filter, gain: only(filter), panner: only(only(filter)) });
        const wind = landInWind(here.at(now()).conditions.wind.speed);
        // As strong as the range answers against the thunder's send (less in the wind), its flutter slow noise into it.
        const echo = world.land.echoes.find((e) => LAND_PARTS.some(([, late]) => Math.abs(reply.startedAt! - at - ((2000 * e.distance) / conditions.speed) * late) < 1e-6))!;
        expect(echo, `${reply.startedAt! - at}`).toBeDefined();
        const level = (echo.strength / THUNDER_TUNING.echo / Math.sqrt(LAND_PARTS.length)) * wind.level;
        expect(latest(param(only(filter), 'gain'))).toBeCloseTo(level, 6);
        expect(latest(param(filter, 'frequency'))).toBeCloseTo(Math.min(16000, airCutoff(2 * echo.distance * world.air.absorb)) * wind.dull, 3);
        const flutter = ctx.nodes.find((n) => n.kind === 'gain' && [...n.outputs].includes(param(only(filter), 'gain') as unknown as FakeNode))!;
        expect(latest(param(flutter, 'gain'))).toBeCloseTo(level * wind.flutter, 6);
      }
      second();
    }
    expect(seen.size).toBe(LAND_PARTS.length * world.land.echoes.length);
    expect([...seen.values()].map(({ panner }) => param(panner, 'pan').value).sort()).toEqual(world.land.echoes.flatMap(() => LAND_PARTS.map(([pan]) => pan)).sort());
    // Its nodes gone once the last echo has ended, however long after; none is left to run.
    second(Math.ceil(thunder.buffer!.duration) + 3);
    for (const { filter } of seen.values()) expect(filter.disconnected).toBe(true);
    expect(track.disconnected).toBe(false);
  });

  it("plays a thunder under the sea through the water: steeply muffled, quieter, into the water's own echo", () => {
    const sea: Environment = { ...ENV, biome: 'undersea', variant: 'coral' };
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear', sea, 'sea'));
    second();
    const world = soundWorld(sea, SEED);
    const echoIn = ctx.nodes.find((n) => n.kind === 'convolver' && ctx.nodes.some((m) => m.outputs.has(n)))!;
    const send = ctx.nodes.find((n) => n.outputs.has(echoIn))!;
    const nodes = ctx.nodes.length;
    const thunder = thunderOf(SEED, 1, 0.3, 343);
    engine.play({ id: 'strike', at: now(), voice: 'thunder', pan: 0, thunder });
    const added = ctx.nodes.slice(nodes);
    const through = thunderThrough(world, thunder)!;
    // Two lowpasses in a row at what the water lets through, the thunder's own buffer into the first.
    const filters = added.filter((n) => n.kind === 'filter') as unknown as (FakeNode & { type: string; frequency: FakeParam })[];
    expect(filters.length).toBe(2);
    for (const f of filters) {
      expect(f.type).toBe('lowpass');
      expect(f.frequency.value).toBeCloseTo(through.cutoff, 6);
    }
    expect(filters[0]!.outputs.has(filters[1]!)).toBe(true);
    const source = added.find((n) => n.kind === 'buffer')!;
    expect(source.outputs.has(filters[0]!)).toBe(true);
    // Into the water's echo (the place's), as much as it gives; no land's echo, no roll.
    const out = only(filters[1]!);
    // (through the thunder track's send, which a mute takes too)
    const echo = [...out.outputs].find((n) => [...n.outputs].some((m) => m.outputs.has(send)))!;
    expect((echo as unknown as { gain: FakeParam }).gain.value).toBe(through.echo);
    expect(ctx.nodes.filter((n) => n.kind === 'delay').length).toBe(0);
  });

  it("plays no thunder under the SGC's mountain", () => {
    const { ctx, engine, second, now } = setup();
    engine.setPlace(planetPlace({ key: 'sgc', now, env: ENV, seed: SEED, earth: true }));
    second();
    const nodes = ctx.nodes.length;
    engine.play({ id: 'strike', at: now(), voice: 'thunder', pan: 0, thunder: thunderOf(SEED, 1, 0.3, 343) });
    expect(ctx.nodes.length).toBe(nodes);
  });

  it("rings a cave's echo for as long as its look and size say, its first reflections as far as its walls", () => {
    const cave: Environment = { ...ENV, biome: 'cavern', variant: 'crystals' };
    const { ctx, engine, second, place } = setup();
    engine.setPlace(place('clear', cave, 'cave'));
    second();
    const { space } = soundWorld(cave, SEED);
    const echo = ctx.nodes.find((n) => n.kind === 'convolver') as unknown as { buffer: { duration: number } };
    expect(echo.buffer.duration).toBeCloseTo(space.decay + space.predelay!, 2);
  });

  it("puts no land's echo in a cave", () => {
    const { ctx, engine, second, place } = setup();
    engine.setPlace(place('clear', { ...ENV, biome: 'cavern', variant: 'dark' }, 'cave'));
    second();
    expect(ctx.nodes.filter((n) => n.kind === 'delay').length).toBe(0);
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
    // (Each with its roll.)
    expect(made.map((m) => m.rate)).toEqual([24000, 24000, 48000, 48000, 24000, 24000]);
    // The same flash: as long at either rate.
    expect(made[2]!.length / 48000).toBeCloseTo(made[0]!.length / 24000, 2);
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
    expect(engine.report().tracks.map((t) => t.id)).toEqual(['thunder', 'life', 'ground']);
    const params = ctx.nodes.map((n) => (n as unknown as { gain?: FakeParam }).gain).filter((g): g is FakeParam => g instanceof FakeParam);
    const counts = new Map(params.map((p) => [p, p.events.length]));
    engine.setMuted(['thunder']);
    expect(engine.report().tracks[0]!.muted).toBe(true);
    // The tracks' gains alone are moved (each of the place's three tracks' own and its send into the place's echo): the
    // thunder's two to 0, its echo with it, and back to 1 once heard again.
    const moved = params.filter((p) => p.events.length > counts.get(p)!);
    expect(moved.length).toBe(6);
    const thunder = moved.filter((p) => p.events.at(-1)!.value === 0);
    expect(thunder.length).toBe(2);
    engine.setMuted([]);
    for (const p of thunder) expect(p.events.at(-1)).toMatchObject({ kind: 'target', value: 1 });
    expect(engine.report().tracks[0]!.muted).toBe(false);
  });

  it("sings a creature's phrase on the life track: its notes' pitch and loudness on the audio clock, then gone", () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    const nodes = ctx.nodes.length;
    const song = songOf({ kind: 'whistle', seed: 5, pitch: 3000 }, 0, () => 0.7);
    engine.play({ id: 'song', at: now() + 500, voice: 'song', pan: 0.3, level: 0.1, song, cutoff: 9000, echo: 0.3 });
    const added = ctx.nodes.slice(nodes);
    // Its phrase made whole, played once at its moment and pace, its highs as far as it is, then gone.
    const voice = added.find((n) => n instanceof FakeSource) as FakeSource;
    const at = ctx.currentTime + 0.5;
    expect(voice.startedAt).toBeCloseTo(at, 9);
    expect(voice.playbackRate.value).toBe(song.pace);
    expect(voice.buffer!.duration).toBeCloseTo(song.length * song.pace, 3);
    expect(voice.stoppedAt).toBeCloseTo(at + song.length + 0.2, 9);
    expect(engine.report().tracks.map((t) => t.id)).toContain('life');
  });

  it("plays a chorus from its species' two rendered loops, once rendered, at the pace the warmth gives", () => {
    const ctx = new FakeContext();
    const kit = new Kit(ctx as unknown as BaseAudioContext);
    const life = lifeOf({ ...ENV, biome: 'jungle' }, 3, 'lowland');
    const chorus = life.choruses[0]!;
    const out = ctx.createGain();
    const outs = { dry: out, echo: out } as unknown as Outs;
    const buffers = () => ctx.nodes.filter((n) => n.kind === 'buffer' && (n as FakeSource).buffer?.duration && (n as FakeSource).buffer!.duration > 5);
    const player = startBed(kit, 'chorus', outs, 0, { chorus });
    player.set(0.05, { pace: 1 }, 0);
    const loops = buffers() as FakeSource[];
    expect(loops.length).toBe(2);
    for (const l of loops) expect(l.loop).toBe(true);
    expect(loops[1]!.buffer!.duration / loops[0]!.buffer!.duration).toBeCloseTo(1.21, 3);
    // A little warmer: the same loops, a shade quicker. Much warmer: new ones, made at that pace, the old faded out.
    player.set(0.05, { pace: 1.06 }, 1);
    expect(buffers().length).toBe(2);
    for (const l of loops) expect(l.playbackRate.events.at(-1)!.value).toBeCloseTo(Math.sqrt(1.06), 9);
    player.set(0.05, { pace: 1.3 }, 2);
    const warm = (buffers() as FakeSource[]).slice(2);
    expect(warm.length).toBe(2);
    for (const l of warm) expect(l.playbackRate.events.at(-1)!.value).toBeCloseTo(Math.sqrt(1.3 / 1.25), 9);
    expect((only(loops[0]!) as unknown as { gain: FakeParam }).gain.events.at(-1)!.value).toBe(0);
    expect((only(warm[0]!) as unknown as { gain: FakeParam }).gain.events.at(-1)!.value).toBe(1);
    player.set(0.05, { pace: 1.3 }, 20);
    expect(loops[0]!.stoppedAt).not.toBeNull();
    // A second time, the same buffers (kept in the kit), not rendered again.
    startBed(kit, 'chorus', outs, 0, { chorus }).set(0.05, { pace: 1 }, 0);
    const again = buffers() as FakeSource[];
    expect(again[4]!.buffer).toBe(loops[0]!.buffer);
    expect(() => startBed(kit, 'chorus', outs, 0)).toThrow();
  });

  it("strikes the ground's event on its own track: its tones and bursts of noise on the audio clock, then gone", () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    const nodes = ctx.nodes.length;
    const strike = boomStrike(6, () => 0.5);
    engine.play({ id: 'boom', at: now(), voice: 'strike', pan: -0.3, level: 0.1, strike, cutoff: 14000, echo: 0.4 });
    const added = ctx.nodes.slice(nodes);
    // A tone for its thump, a noise for each burst, each from its start.
    const tones = added.filter((n) => n.kind === 'oscillator') as FakeSource[];
    const noises = added.filter((n) => n.kind === 'buffer') as FakeSource[];
    expect(tones.length).toBe(strike.partials.length);
    expect(noises.length).toBe(strike.bursts.length);
    const at = Math.min(...noises.map((s) => s.startedAt!));
    strike.bursts.forEach((b, i) => expect(noises[i]!.startedAt).toBeCloseTo(at + b.at, 9));
    // Each burst's band gliding to its end.
    const bands = added.filter((n) => n.kind === 'filter' && (n as unknown as { type: string }).type === 'bandpass') as unknown as { frequency: FakeParam }[];
    expect(bands.length).toBe(strike.bursts.length);
    for (const band of bands) expect(band.frequency.events.some((e) => e.kind === 'exp')).toBe(true);
    for (const s of [...tones, ...noises]) expect(s.stoppedAt).toBeCloseTo(at + strike.length + 0.1, 9);
    expect(engine.report().tracks.map((t) => t.id)).toContain('ground');
  });

  it("plays a wave made in the worker at its moment and pace, then takes it down; none once the planet is left", () => {
    const water: { done: () => void }[] = [];
    const late: Renderer = { run: (job, done) => (job.kind === 'event' ? void water.push({ done: () => done({ channels: [new Float32Array(24000), new Float32Array(24000)], rate: 24000 }) }) : quietThunders.run(job, done)) };
    const { ctx, engine, second, place, now } = setup(late);
    engine.setPlace(place('clear'));
    second();
    const strike = waveStrike(0.8, false, () => 0.5);
    const wave = (id: string) => engine.play({ id, at: now() + 2000, voice: 'strike', pan: 0, level: 0.1, strike, cutoff: 14000, echo: 0.2 });
    wave('one');
    const at = ctx.currentTime + 2;
    second();
    const before = ctx.sources.length;
    water.shift()!.done();
    const source = ctx.sources[before]!;
    expect(source.startedAt).toBeCloseTo(at, 6);
    expect(source.playbackRate.value).toBe(strike.pace);
    expect(source.stoppedAt).toBeCloseTo(at + strike.length + 0.1, 6);
    // The same wave again: kept, played at once. Another, come after its planet is left: not at all.
    wave('again');
    expect(ctx.sources.length).toBe(before + 2);
    engine.play({ id: 'other', at: now() + 2000, voice: 'strike', pan: 0, level: 0.1, strike: waveStrike(0.8, true, () => 0.5), cutoff: 14000, echo: 0.2 });
    engine.setPlace(null);
    const left = ctx.sources.length;
    water.shift()!.done();
    expect(ctx.sources.length).toBe(left);
  });

  it("plays a lava lake from its two rendered loops, its deep roar, and steam's hiss where the rain falls", () => {
    const ctx = new FakeContext();
    const kit = new Kit(ctx as unknown as BaseAudioContext);
    const out = ctx.createGain();
    const outs = { dry: out, echo: out } as unknown as Outs;
    const texture = textureOf('lava', 3);
    const player = startBed(kit, 'texture', outs, 0, { texture });
    const loops = (ctx.nodes.filter((n) => n.kind === 'buffer') as FakeSource[]).filter((s) => Math.abs(s.buffer!.duration - texture.seconds) < 0.01 || Math.abs(s.buffer!.duration - texture.seconds * 1.21) < 0.01);
    expect(loops.length).toBe(2);
    player.set(0.1, { rain: 0.5 }, 1);
    const hiss = ctx.nodes.filter((n) => n.kind === 'gain').map((n) => (n as unknown as { gain: FakeParam }).gain).find((g) => g.events.some((e) => e.kind === 'target' && e.value === 0.3));
    expect(hiss).toBeDefined();
    expect(() => startBed(kit, 'texture', outs, 0)).toThrow();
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

  it("plays a violent world's hail thicker and faster, on the ice that lies there; any other as it was", () => {
    const loops = (fierce: number) => {
      const ctx = new FakeContext();
      const kit = new Kit(ctx as unknown as BaseAudioContext);
      const out = ctx.createGain();
      startBed(kit, 'hail', { dry: out, echo: out } as unknown as Outs, 100).set(0.2, { hail: 1, soft: 1, fierce }, 100);
      // (A hail texture lasts 5 s, the shared noises 4.)
      return ctx.sources.filter((s) => s.buffer?.duration === 5).map((s) => s.playbackRate.events.at(-1)?.value ?? s.playbackRate.value);
    };
    expect(loops(0)).toEqual([1, 1.06, 0.95]);
    const violent = loops(1);
    expect(violent).toHaveLength(12);
    for (const pace of violent) expect(pace).toBeGreaterThan(1.2);
  });

  it('keeps a voice silent until its buffers come from the worker, then sets it as it was last asked', () => {
    const ctx = new FakeContext();
    const waiting: (() => void)[] = [];
    const kit = new Kit(ctx as unknown as BaseAudioContext, { run: (job, done) => void waiting.push(() => done(runJob(job))) });
    const out = ctx.createGain();
    const player = startBed(kit, 'wind', { dry: out, echo: out } as unknown as Outs, 100);
    const level = ctx.nodes.find((n) => n.outputs.has(out)) as unknown as { gain: FakeParam };
    const wind = { speed: 5, open: 1 };
    player.set(0.1, wind, 100);
    ctx.advance(1);
    player.set(0.2, wind, 101);
    expect(level.gain.events).toEqual([]);
    expect(ctx.sources.every((s) => s.startedAt === null)).toBe(true);
    while (waiting.length > 0) waiting.shift()!();
    expect(level.gain.events).toEqual([{ kind: 'target', value: expect.closeTo(0.2 * 7.7, 9), at: 101 }]);
    expect(ctx.sources.every((s) => s.startedAt === 101)).toBe(true);
    // One stopped before they come starts nothing, and is gone.
    const nodes = ctx.nodes.length;
    const late = startBed(new Kit(ctx as unknown as BaseAudioContext, { run: (job, done) => void waiting.push(() => done(runJob(job))) }), 'drift', { dry: out, echo: out } as unknown as Outs, 101);
    late.set(0.1, {}, 101);
    late.stop(101);
    while (waiting.length > 0) waiting.shift()!();
    for (const n of ctx.nodes.slice(nodes)) {
      expect(n.disconnected, n.kind).toBe(true);
      if (n instanceof FakeSource) expect(n.startedAt).toBeNull();
    }
  });

  it("builds a voice's part only while it is heard: a gale's whistles, a wood's leaves", () => {
    const ctx = new FakeContext();
    const out = ctx.createGain();
    const kit = new Kit(ctx as unknown as BaseAudioContext);
    const player = startBed(kit, 'wind', { dry: out, echo: out } as unknown as Outs, 100);
    const sounding = () => ctx.sources.filter((s) => s.stoppedAt === null).length;
    const set = (params: Record<string, number>) => {
      ctx.advance(1);
      player.set(0.1, { open: 1, keen: 0.5, ...params }, ctx.currentTime);
    };
    // The wind: all of it from one loop of air.
    set({ speed: 5 });
    expect(sounding()).toBe(1);
    const air = ctx.sources[0]!;
    const fed = air.outputs.size;
    // A gale: two whistles wandering, its buffets.
    set({ speed: 18 });
    expect(sounding()).toBe(3);
    expect(air.outputs.size).toBe(fed + 3);
    set({ speed: 5 });
    expect(sounding()).toBe(3);
    for (let i = 0; i < 6; i++) set({ speed: 5 });
    expect(sounding()).toBe(1);
    // (And the air let go of what they were.)
    expect(air.outputs.size).toBe(fed);
    // A wood: a branch here and there in a light air; then the whole crown, upwind too, and the sough of its branches.
    const plant = { kind: 'broadleaf', amount: 1, seed: 3 } as const;
    const wood = startBed(kit, 'plants', { dry: out, echo: out } as unknown as Outs, ctx.currentTime, { plant });
    const blow = (speed: number) => {
      ctx.advance(1);
      wood.set(0.1, { speed, upwind: -1 }, ctx.currentTime);
    };
    blow(1.3);
    expect(sounding()).toBe(1 + 1 + 2);
    blow(5);
    expect(sounding()).toBe(1 + 3 + 2);
    for (let i = 0; i < 7; i++) blow(14);
    expect(sounding()).toBe(1 + 2 + 2);
    // Stopped a while ahead (a planet fading out), the buffets and the whistles fed from its air last until then.
    set({ speed: 18 });
    player.stop(ctx.currentTime + 2);
    expect(air.outputs.size).toBe(fed + 3);
    ctx.advance(3);
    expect(air.outputs.size).toBe(0);
    expect(() => startBed(kit, 'plants', { dry: out, echo: out } as unknown as Outs, 0)).toThrow();
  });

  it("sends a parameter nowhere it already is (a filter told its own pitch is worked out at every sample for nothing)", () => {
    const param = new FakeParam(0.5);
    const send = (value: number, at: number, glide?: number) => to(param as unknown as AudioParam, value, at, glide);
    send(0.5, 1);
    expect(param.events).toEqual([]);
    send(0.7, 2);
    send(0.7, 3);
    send(0.5, 4);
    expect(param.events.map((e) => e.at)).toEqual([2, 4]);
  });

  it('stops what still sounds on leaving a planet: a thunder rolling on, its echoes to come', () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    engine.play({ id: 'strike', at: now(), voice: 'thunder', pan: 0, thunder: thunderOf(SEED, 1, 0.3, 343) });
    second();
    engine.setPlace(null);
    const left = ctx.currentTime;
    for (const s of ctx.sources) expect(s.stoppedAt).toBeLessThan(left + 1);
    const nodes = ctx.nodes.length;
    second(60);
    expect(ctx.nodes.length).toBe(nodes);
  });

  it('plays a thunder rendered late from where it would be by then', () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    const nodes = ctx.nodes.length;
    const graph = new Graph(ctx as unknown as BaseAudioContext, new Kit(ctx as unknown as BaseAudioContext));
    const buffer = { duration: 10 } as unknown as AudioBuffer;
    const late = graph.once(buffer, ctx.currentTime - 0.3) as unknown as FakeSource;
    expect(late.startedAt).toBe(ctx.currentTime);
    expect(late.offset).toBeCloseTo(0.3, 9);
    expect(ctx.nodes.length).toBe(nodes + 1);
    expect(now()).toBeGreaterThan(0);
  });

  it('plays the gate room on Earth', () => {
    const { engine } = setup();
    engine.setPlace(planetPlace({ key: 'earth', now: () => 0, env: ENV, seed: 1, earth: true }));
    expect(engine.report().beds.map((b) => b.id)).toEqual(['roomTone', 'hum']);
    expect(engine.report().kind).toBe('gateRoom');
  });
});

const gateAt = (phase: GatePhase, since: number, patch: Partial<GateState> = {}): GateState => ({
  planetId: 1, phase, direction: phase === 'idle' ? null : 'outbound', since, until: null, timeoutAt: null, dialed: [], chevrons: 0, litAt: null, peer: null,
  ring: { from: 0, to: 0, startedAt: 0, durationMs: 0 }, iris: null, queued: [], auto: false, autoAt: null, aborting: false, ...patch,
});
/** The soundscape's volume (the chain's last gain, into the bus) and the gate's dip just before it: the newest. */
const chainEnd = (ctx: FakeContext, out: FakeNode) => {
  type Gain = FakeNode & { gain: FakeParam };
  const volume = ctx.nodes.filter((n) => n.outputs.has(out)).at(-1) as Gain;
  const duck = ctx.nodes.filter((n) => n.outputs.has(volume)).at(-1) as Gain;
  return { volume, duck };
};

describe('the gate in its place (phase 5)', () => {
  it('startles the wildlife at the first chevron: wings and alarm calls at their moments, once', () => {
    const { engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    const before = engine.report().hits;
    engine.setGate(gateAt('idle', now()));
    engine.setGate(gateAt('dialing', now()));
    expect(engine.report().hits).toBe(before);
    engine.setGate(gateAt('dialing', now(), { chevrons: 1 }));
    const startled = startleHits(soundWorld(ENV, SEED), now()).length;
    expect(startled).toBeGreaterThan(3);
    expect(engine.report().hits).toBe(before + startled);
    expect(engine.report().lastHits.every((h) => h.id.startsWith('startle:'))).toBe(true);
    // The gate already stirring: no second startle.
    engine.setGate(gateAt('dialing', now(), { chevrons: 2 }));
    expect(engine.report().hits).toBe(before + startled);
  });

  it("startles nothing for a gate found already stirring (a player arriving, the page opened): only its hush", () => {
    const { engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    const before = engine.report().hits;
    engine.setGate(gateAt('open', now()), false);
    expect(engine.report().hits).toBe(before);
    engine.setGate(gateAt('open', now()));
    expect(engine.report().hits).toBe(before);
    // The page opened on it after a click elsewhere (the soundscape already on): no gate known, then an open one.
    engine.setGate(null);
    engine.setGate(gateAt('opening', now()));
    expect(engine.report().hits).toBe(before);
  });

  it('hushes the night chorus while the gate stirs, and brings it back a minute or two after it is idle', () => {
    const env: Environment = { ...deriveEnvironment(3), biome: 'jungle', variant: 'lowland', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };
    const world = soundWorld(env, 3);
    const { engine, second, now } = setup();
    const conditions = { ...conditionsAt(world, env, now(), now(), { weather: 'clear' }), sun: -20, rising: false };
    const life = lifeBeds(world, conditions).map((b) => b.id);
    expect(life.length).toBeGreaterThan(0);
    engine.setPlace({ key: 'jungle', now, at: () => ({ world, env, conditions }) });
    const ids = () => engine.report().beds.map((b) => b.id);
    expect(ids()).toEqual(expect.arrayContaining(life));
    engine.setGate(gateAt('open', now()));
    second();
    for (const id of life) expect(ids()).not.toContain(id);
    engine.setGate(gateAt('idle', now()));
    second(HUSH_BACK[0] / 1000);
    for (const id of life) expect(ids()).not.toContain(id);
    second((HUSH_BACK[1] - HUSH_BACK[0]) / 1000);
    expect(ids()).toEqual(expect.arrayContaining(life));
  });

  it("gusts as it opens and dips the soundscape under the kawoosh for a moment, then lets it back", () => {
    const { ctx, engine, second, place, out, now } = setup();
    engine.setPlace(place('clear'));
    second();
    engine.setGate(gateAt('locked', now()));
    const hits = engine.report().hits;
    const { duck } = chainEnd(ctx, out);
    // (With the gate's own sound, a moment after its first flecks.)
    const at = ctx.currentTime + WHEN.sound / 1000;
    engine.setGate(gateAt('opening', now()));
    expect(engine.report().hits).toBe(hits + 1);
    expect(engine.report().lastHits.at(-1)!.id).toMatch(/^kawoosh:/);
    const targets = () => duck.gain.events.filter((e) => e.kind === 'target');
    expect(targets()).toContainEqual({ kind: 'target', value: DUCK.kawoosh, at });
    expect(targets()).toContainEqual({ kind: 'target', value: 1, at: at + DUCK.kawooshSeconds });
    // The mixer's tick doesn't undo the dip while it lasts.
    const during = targets().length;
    second();
    expect(targets().length).toBe(during);
    second(3);
    expect(targets().at(-1)!.value).toBe(1);
  });

  it("dips nothing under the gate when the sound tester's mix wants none of it", () => {
    const { ctx, engine, second, out, now } = setup();
    engine.setPlace(planetPlace({ key: 'earth', now, env: ENV, seed: 1, earth: true }));
    engine.setByHand({ bed: () => 0, hit: () => 0, dip: 1, gateDip: 0 });
    const { duck } = chainEnd(ctx, out);
    engine.setGate(gateAt('dialing', now(), { direction: 'inbound', chevrons: 2 }));
    second();
    engine.setGate(gateAt('opening', now()));
    for (const e of duck.gain.events) expect(e.value).toBe(1);
  });

  it("dips the SGC's soundscape under its alarm while it sounds, back once it stops", () => {
    const { ctx, engine, second, out, now } = setup();
    engine.setPlace(planetPlace({ key: 'earth', now, env: ENV, seed: 1, earth: true }));
    const { duck } = chainEnd(ctx, out);
    engine.setGate(gateAt('dialing', now(), { direction: 'inbound', chevrons: 2 }));
    second();
    expect(duck.gain.events.at(-1)).toMatchObject({ kind: 'target', value: DUCK.alarm });
    // The gate room has no wildlife to startle.
    expect(engine.report().lastHits).toEqual([]);
    engine.setGate(gateAt('idle', now()));
    second();
    expect(duck.gain.events.at(-1)).toMatchObject({ kind: 'target', value: 1 });
  });

  it("fades a new world in after the wormhole's whoosh on arriving, at once when the soundscape is first turned on", () => {
    const { ctx, engine, second, place, out } = setup();
    const first = ctx.currentTime;
    engine.setPlace(place('clear'));
    expect(chainEnd(ctx, out).volume.gain.events[0]).toMatchObject({ kind: 'target', at: first });
    second(3);
    const arrived = ctx.currentTime;
    engine.setPlace(place('clear', ENV, 'another world'));
    const target = chainEnd(ctx, out).volume.gain.events[0]!;
    expect(target.kind).toBe('target');
    expect(target.at).toBeGreaterThan(arrived + 0.5);
    expect(target.at).toBeLessThan(arrived + 1.5);
    // Turned off and on again: no wait.
    engine.setPlace(null);
    second();
    const again = ctx.currentTime;
    engine.setPlace(place('clear', ENV, 'a third'));
    expect(chainEnd(ctx, out).volume.gain.events[0]).toMatchObject({ kind: 'target', at: again });
  });
});

describe("the gate's own sounds through the place (lib/audio.ts GatePath)", () => {
  const world = (biome: Environment['biome'], variant: string) => soundWorld({ ...deriveEnvironment(SEED), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, biome, variant }, SEED);
  const path = () => {
    const ctx = new FakeContext();
    ctx.sampleRate = 48000;
    const from = ctx.createGain();
    const to = ctx.createGain();
    const gate = new GatePath(ctx as unknown as BaseAudioContext, from as unknown as AudioNode, to as unknown as AudioNode);
    type Gain = FakeNode & { gain: FakeParam };
    type Filter = FakeNode & { frequency: FakeParam };
    const sends = [...from.outputs].filter((n) => n.kind === 'gain') as Gain[];
    const air = [...from.outputs].find((n) => n.kind === 'filter') as Filter;
    const level = ctx.nodes.find((n) => n.outputs.has(to)) as Gain;
    const last = (param: FakeParam) => param.events.at(-1)!.value;
    return { ctx, from, gate, sends, air, level, last };
  };

  it('plays them straight out through the place\'s air and into its echo: as recorded in the open, ringing in a cave, muffled under the sea', () => {
    const { gate, sends, air, level, last } = path();
    expect(sends).toHaveLength(2);
    for (const send of sends) expect(only(only(send)), 'its echo into the air').toBe(air);
    gate.place(null, 0);
    expect(last(level.gain)).toBe(1);
    expect(last(air.frequency)).toBe(20000);
    expect(sends.map((s) => last(s.gain))).toEqual([0, 0]);
    // A cave: its echo in the other send, crossfaded with the first.
    const cave = world('cavern', 'dark');
    gate.place(cave, 101);
    const live = sends.findIndex((s) => last(s.gain) === gatePlaceOf(cave).send);
    expect(live).toBeGreaterThanOrEqual(0);
    expect(gatePlaceOf(cave).send).toBeGreaterThan(0.3);
    expect(sends[1 - live]!.gain.events.at(-1)).toMatchObject({ value: 0, at: 101 });
    expect((only(sends[live]!) as unknown as { buffer: unknown }).buffer).not.toBeNull();
    // Under the sea: the next place in the other send again, dull.
    gate.place(world('undersea', 'coral'), 102);
    expect(last(sends[1 - live]!.gain)).toBe(0.5);
    expect(last(sends[live]!.gain)).toBe(0);
    expect(last(air.frequency)).toBe(700);
    // Without air: nothing, its echo neither (all of it goes out through the place's level).
    gate.place(soundWorld({ ...ENV, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }, SEED), 103);
    expect(last(level.gain)).toBe(0);
  });

  it('goes into a 3D world as one of its sounds: its place\'s echo off in the open air (the land answers there), whole in a cave; back out as it was', () => {
    const { ctx, gate, sends, level, last } = path();
    const meadow = world('plains', 'meadow');
    gate.place(meadow, 101);
    const live = sends.findIndex((s) => last(s.gain) === gatePlaceOf(meadow).send);
    expect(live).toBeGreaterThanOrEqual(0);
    const emitter = ctx.createGain();
    gate.attach(emitter as unknown as AudioNode, diffuseIn3d(meadow), 102);
    expect([...level.outputs]).toEqual([emitter]);
    expect(last(sends[live]!.gain)).toBe(0);
    // A cave's walls the 3D world has not: its own echo kept whole, and nothing reconnected for it.
    const cave = world('cavern', 'dark');
    expect(diffuseIn3d(cave)).toBe(1);
    gate.diffuseTo(diffuseIn3d(cave), 103);
    expect([...level.outputs]).toEqual([emitter]);
    expect(last(sends[live]!.gain)).toBe(gatePlaceOf(meadow).send);
    // Out of the 3D world: as in the 2D game.
    gate.attach(null, 0, 104);
    expect([...level.outputs]).not.toContain(emitter);
    expect(last(sends[live]!.gain)).toBe(gatePlaceOf(meadow).send);
  });

  it("plays what is at hand (the SGC's keyboard) the same way, with less of the echo", () => {
    const { gate, sends, air } = path();
    const [dry, faint] = [...(gate.near as unknown as FakeNode).outputs] as (FakeNode & { gain: FakeParam })[];
    expect(dry).toBe(air);
    expect([...faint!.outputs]).toEqual(sends);
    expect(faint!.gain.value).toBeLessThan(0.5);
  });

  it("muffles the wormhole's hum through the shut iris, and lets it out as it opens", () => {
    const { from, gate, last } = path();
    const iris = only(gate.wormhole as unknown as FakeNode) as FakeNode & { gain: FakeParam };
    expect(only(iris)).toBe(from);
    gate.iris(true, 3);
    expect(last((gate.wormhole as unknown as { frequency: FakeParam }).frequency)).toBe(IRIS_MUFFLE.cutoff);
    expect(last(iris.gain)).toBe(IRIS_MUFFLE.level);
    gate.iris(false, 5);
    expect(last((gate.wormhole as unknown as { frequency: FakeParam }).frequency)).toBe(20000);
    expect(last(iris.gain)).toBe(1);
  });
});

describe("the characters' sounds (foley.ts)", () => {
  const step = (over: Partial<CharacterCue> = {}): CharacterCue => ({ kind: 'step', who: '', figure: 'man', x: 0, y: 0, z: 6, behind: false, surface: 'gravel', wet: 0, force: 0.3, side: 0, part: 'heel', vx: 0, vz: 0, n: 5, ...over });
  /** Strips that are a moment of silence, each made when asked or held back. */
  const strips = (held?: (() => void)[]): Renderer => ({
    run(job, done) {
      const make = () => done(job.kind === 'foley' ? { channels: [new Float32Array(32000 * 4), new Float32Array(32000 * 4)], rate: 32000 } : runJob(job));
      if (job.kind === 'foley' && held) held.push(make);
      else make();
    },
  });
  /** A silent place: nothing but them. */
  const still = (s: ReturnType<typeof setup>, env = BARE, key = 'still') => ({ ...s.place('clear', env, key), beds: () => [] });
  const reaches = (n: FakeNode, to: FakeNode): boolean => n === to || [...n.outputs].some((next) => reaches(next, to));

  it('play at once, a take of their strip, through the place, and leave nothing behind', () => {
    const s = setup(strips());
    s.engine.setPlace(still(s));
    expect(s.engine.report().tracks.map((t) => t.id)).not.toContain('character');
    const before = s.ctx.nodes.length;
    s.engine.cue(step());
    const [source] = s.ctx.sources;
    expect(s.ctx.sources).toHaveLength(1);
    expect(source!.startedAt).toBe(s.ctx.currentTime);
    expect(reaches(source!, s.out)).toBe(true);
    expect(s.engine.report()).toMatchObject({ steps: 1 });
    expect(s.engine.report().tracks.map((t) => t.id)).toContain('character');
    // The same take never twice running.
    s.engine.cue(step());
    expect(s.ctx.sources[1]!.offset).not.toBe(source!.offset);
    s.second(2);
    expect(s.engine.report().steps).toBe(0);
    expect(source!.disconnected).toBe(true);
    s.engine.setPlace(null);
    s.second(2);
    for (const node of s.ctx.nodes.slice(before)) expect(node.disconnected, node.kind).toBe(true);
  });

  it("go out in a 3D world through the sound placed where he is, and as the 2D game has them once out of it", () => {
    const s = setup(strips());
    s.engine.setPlace(still(s));
    const placed = s.ctx.createGain();
    s.engine.placeFoley(placed as unknown as AudioNode);
    s.engine.cue(step());
    const source = s.ctx.sources.at(-1)!;
    expect(reaches(source, placed)).toBe(true);
    // Nothing of it out through the soundscape: its echo send is there, at nothing (placed pieces have none: foley.test.ts).
    const heard = (n: FakeNode, to: FakeNode): boolean => n === to || [...n.outputs].some((next) => !((next as { gain?: FakeParam }).gain?.value === 0) && heard(next, to));
    expect(heard(source, s.out)).toBe(false);
    // Out of it: the next one heard through the soundscape again, none into the 3D world's.
    s.engine.placeFoley(null);
    s.engine.cue(step({ n: 6 }));
    const next = s.ctx.sources.at(-1)!;
    expect(reaches(next, s.out)).toBe(true);
    expect(reaches(next, placed)).toBe(false);
  });

  it("are the player's own first: the others capped, the quietest giving way", () => {
    const s = setup(strips());
    s.engine.setPlace(still(s));
    s.engine.cue(step());
    for (let k = 0; k < 40; k++) s.engine.cue(step({ who: `b${k}`, x: 8, n: k }));
    expect(s.engine.report().steps).toBe(1 + MAX_OTHERS);
    // One nearer takes the place of one far off.
    s.engine.cue(step({ who: 'near', x: 1 }));
    expect(s.engine.report().steps).toBe(1 + MAX_OTHERS);
    expect(s.ctx.sources.at(-1)!.outputs.size).toBe(1);
    for (let k = 0; k < 60; k++) s.engine.cue(step({ n: k }));
    expect(s.engine.report().steps).toBe(MAX_FOLEY);
  });

  it('are dropped when their strip comes too late, and heard from the next on', () => {
    const held: (() => void)[] = [];
    const s = setup(strips(held));
    s.engine.setPlace(still(s));
    s.engine.cue(step());
    s.ctx.currentTime += 0.2;
    for (const make of held.splice(0)) make();
    expect(s.ctx.sources).toHaveLength(0);
    s.engine.cue(step());
    expect(s.ctx.sources).toHaveLength(1);
  });

  it('need air, as every sound: without it only his own, through his body; muted or not on a planet, silent', () => {
    const none: Environment = { ...BARE, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere };
    const s = setup(strips());
    s.engine.cue(step());
    expect(s.ctx.sources).toHaveLength(0);
    s.engine.setPlace(still(s, none));
    s.engine.cue(step());
    s.engine.cue(step({ who: 'b', x: 1 }));
    expect(s.ctx.sources).toHaveLength(1);
    s.engine.setMuted(['character']);
    const track = s.ctx.nodes.filter((n) => n.kind === 'gain' && (n as unknown as { gain: FakeParam }).gain.events.at(-1)?.value === 0);
    // (The track, its echo, the body's way.)
    expect(track.length).toBeGreaterThanOrEqual(3);
  });

  it('are there at once on arriving through the gate, at the volume of the soundscape', () => {
    const s = setup(strips());
    s.engine.setVolume(0.5);
    s.engine.setPlace(still(s, BARE, 'a'));
    s.engine.setPlace(still(s, ENV, 'b'));
    s.engine.cue(step());
    const volume = [...s.ctx.nodes].reverse().find((n) => n.kind === 'gain' && n.outputs.has(s.out))!;
    expect((volume as unknown as { gain: FakeParam }).gain.value).toBe(0.5);
  });
});

describe('the audio manager', () => {
  afterEach(() => vi.unstubAllGlobals());

  /** A manager on a page: its context (one the browser can pause), the page's clicks. */
  function page() {
    const contexts: (FakeContext & { changed: () => void })[] = [];
    const clicks = new Set<() => void>();
    vi.stubGlobal('window', { addEventListener: (_: string, fn: () => void) => clicks.add(fn), removeEventListener: (_: string, fn: () => void) => clicks.delete(fn) });
    vi.stubGlobal('fetch', () => Promise.reject(new Error('no files here')));
    vi.stubGlobal(
      'AudioContext',
      class extends FakeContext {
        changed = () => {};
        constructor() {
          super();
          contexts.push(this);
        }
        addEventListener(_: string, fn: () => void) {
          this.changed = fn;
        }
        close() {
          this.state = 'closed';
          return Promise.resolve();
        }
      },
    );
    return { contexts, clicks, click: () => [...clicks].forEach((fn) => fn()) };
  }
  const there = (key: string) => planetPlace({ key, now: () => 1_000_000, env: BARE, seed: SEED, weather: 'rain' });

  it('is closed by the one a hot reload puts in its place, which sounds at once', () => {
    const { contexts, clicks, click } = page();
    const old = new AudioManager();
    old.setAmbience(there('a'));
    click();
    expect(old.ambienceReport()?.on).toBe(true);
    const next = new AudioManager();
    next.replace(old);
    next.setAmbience(there('b'));
    expect(contexts.map((c) => c.state)).toEqual(['closed', 'running']);
    expect(old.ambienceReport()?.on).toBe(false);
    expect(next.ambienceReport()?.place).toBe('b');
    // No click wakes the old one.
    expect(clicks.size).toBe(1);
    click();
    expect(contexts).toHaveLength(2);
    next.close();
  });

  it('hears what the characters do while it plays, and no longer once closed', () => {
    const { contexts, click } = page();
    const manager = new AudioManager();
    manager.setAmbience({ ...there('a'), beds: () => [] });
    click();
    const cue: CharacterCue = { kind: 'cloth', who: '', figure: 'man', x: 0, y: 0, z: 6, behind: false, surface: 'soil', wet: 0, force: 0.3, side: 0, vx: 0, vz: 0, n: 5 };
    const before = contexts[0]!.sources.length;
    sayCue(cue);
    expect(contexts[0]!.sources.length).toBe(before + 1);
    manager.close();
    sayCue(cue);
    expect(contexts[0]!.sources.length).toBe(before + 1);
  });

  it("clicks with the SGC's keyboard's keys, whether the planets' sound is on or not; not before the page may sound", async () => {
    const { contexts, click } = page();
    const manager = new AudioManager();
    const key = { key: 3, big: false, pan: 0 } as const;
    manager.keyStroke({ ...key, way: 'down' });
    await manager.readyKeys();
    expect(contexts).toHaveLength(0);
    click();
    const before = contexts[0]!.sources.length;
    manager.keyStroke({ ...key, way: 'down' });
    manager.keyStroke({ ...key, way: 'up', after: 75 });
    await new Promise((done) => setTimeout(done, 0));
    expect(contexts[0]!.sources.length).toBe(before + 2);
    manager.close();
  });

  it('plays without being heard while it is held, without waiting for a click where the browser lets it; let go, it rises (the end of a wormhole)', () => {
    const { contexts } = page();
    const manager = new AudioManager();
    manager.setVolume(0.6);
    manager.setAmbience(there('a'));
    manager.hold(true);
    expect(contexts).toHaveLength(1);
    expect(manager.ambienceReport()?.place).toBe('a');
    const master = contexts[0]!.nodes.find((n) => n.kind === 'gain') as FakeNode & { gain: FakeParam };
    const last = () => master.gain.events.at(-1);
    // (Its volume changed meanwhile: kept for later, not heard.)
    manager.setVolume(0.4);
    expect(master.gain.events.every((e) => e.value === 0)).toBe(true);
    manager.hold(false);
    expect(last()).toMatchObject({ kind: 'target', value: 0.4 });
    manager.setVolume(0.8);
    expect(last()).toMatchObject({ kind: 'set', value: 0.8 });
    manager.close();
  });

  it('lets go of a planet left while nothing is heard: the volume at 0, the sound paused by the browser', () => {
    const { contexts, click } = page();
    const manager = new AudioManager();
    manager.setAmbience(there('a'));
    click();
    manager.setVolume(0);
    manager.setAmbience(there('b'));
    expect(manager.ambienceReport()?.place).toBeNull();
    manager.setVolume(0.5);
    expect(manager.ambienceReport()?.place).toBe('b');
    contexts[0]!.state = 'suspended';
    manager.setAmbience(there('c'));
    expect(manager.ambienceReport()?.place).toBeNull();
    // Started again by the browser itself, without a click.
    contexts[0]!.state = 'running';
    contexts[0]!.changed();
    expect(manager.ambienceReport()?.place).toBe('c');
    manager.close();
  });
});

describe('what lives and grows round the ear in a 3D world', () => {
  /** Whether `n` plays into `to`, by any way (a param played into is no node; a loop is gone round once). */
  const reaches = (n: FakeNode, to: FakeNode, seen = new Set<FakeNode>()): boolean => n === to || (!seen.has(n) && n.outputs instanceof Set && (seen.add(n), [...n.outputs].some((next) => reaches(next, to, seen))));
  const world = soundWorld(ENV, SEED, false);
  const chorus = world.life.choruses[0]!;
  const singer = world.life.singers[0]!;
  /** A forest whose one chorus is heard all from the first side round the ear, a bird's song from between the third and the fourth. */
  const around = (s: ReturnType<typeof setup>) => ({
    ...s.place('clear', ENV, 'round'),
    around: (_c: unknown, from: number) => ({
      beds: [{ of: { id: `woods:${chorus.id}`, voice: 'chorus' as const, level: 0.08, params: { pace: 1 }, chorus }, sides: [1, 0, 0, 0, 0, 0] }],
      hits: [{ of: { id: `song:${from}`, at: from + 300, voice: 'song' as const, pan: 0, level: 0.1, song: songOf(singer, 0, () => 0.5), cutoff: 8000, echo: 0.2 }, sides: [0, 0, 0.6, 0.8, 0, 0] }],
    }),
  });

  it('goes out through the sounds round the ear, each from its side, none of it through the soundscape', () => {
    const s = setup();
    const lanes = Array.from({ length: 6 }, () => s.ctx.createGain());
    s.engine.placeAround(lanes as unknown as AudioNode[]);
    const before = s.ctx.nodes.length;
    s.engine.setPlace(around(s));
    s.second();
    expect(s.engine.report().beds.find((b) => b.id === `woods:${chorus.id}`)?.playing).toBe(true);
    const made = s.ctx.sources.filter((n) => s.ctx.nodes.indexOf(n) >= before);
    const toLanes = made.filter((n) => lanes.some((l) => reaches(n, l)));
    expect(toLanes.length).toBeGreaterThan(0);
    // (Only through the place's echo, as everything of the soundscape: none of it dry.)
    const dry = (n: FakeNode, to: FakeNode, seen = new Set<FakeNode>()): boolean => n === to || (n.kind !== 'convolver' && !seen.has(n) && n.outputs instanceof Set && (seen.add(n), [...n.outputs].some((next) => dry(next, to, seen))));
    for (const n of toLanes) expect(dry(n, s.out)).toBe(false);
    // (The song: into its two sides alone; the chorus into all six, each at its share.)
    const song = made.filter((n) => reaches(n, lanes[2]!) && !reaches(n, lanes[1]!));
    expect(song.length).toBeGreaterThan(0);
    for (const n of song) {
      expect(reaches(n, lanes[3]!)).toBe(true);
      expect(reaches(n, lanes[0]!)).toBe(false);
    }
    // Leaving: all of it taken down.
    s.engine.setPlace(null);
    s.second(3);
    for (const node of s.ctx.nodes.slice(before)) if (!lanes.includes(node as never)) expect(node.disconnected, node.kind).toBe(true);
  });

  it('without them, is all heard here, through the soundscape', () => {
    const s = setup();
    const before = s.ctx.nodes.length;
    s.engine.setPlace(around(s));
    s.second();
    expect(s.engine.report().beds.find((b) => b.id === `woods:${chorus.id}`)?.playing).toBe(true);
    const made = s.ctx.sources.filter((n) => s.ctx.nodes.indexOf(n) >= before);
    expect(made.length).toBeGreaterThan(0);
    expect(made.some((n) => reaches(n, s.out))).toBe(true);
  });
});
