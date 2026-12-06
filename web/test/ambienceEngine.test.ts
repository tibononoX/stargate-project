// The soundscape's mixer (lib/ambience/engine.ts) on a fake audio context (Vitest has no Web Audio): a voice is built
// only while it is heard and taken down when it has been silent a while, the hits start at their moment on the audio
// clock, and leaving a planet takes every node down.
import { ATMOSPHERE_PRESETS, deriveEnvironment, type Environment, type GatePhase, type GateState, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { AmbienceEngine, DIP_FLOOR, DIP_MOST, LAND_PARTS, dipCurve, planetPlace } from '../src/lib/ambience/engine.ts';
import { Kit, THUNDER_LOUDNESS, figuresOf, startBed, type Outs } from '../src/lib/ambience/voices.ts';
import { lifeOf, songOf } from '../src/lib/ambience/life.ts';
import { textureOf, waveStrike } from '../src/lib/ambience/ground.ts';
import { THUNDER_TUNING, airCutoff } from '../src/lib/ambience/thunder.ts';
import { conditionsAt, hitsBetween, landInWind, landRoll, thunderOf, thunderThrough } from '../src/lib/ambience/score.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';
import { DUCK, HUSH_BACK, IRIS_MUFFLE, gatePlaceOf, startleHits } from '../src/lib/ambience/gate.ts';
import { GatePath } from '../src/lib/audio.ts';
import { lifeBeds } from '../src/lib/ambience/score.ts';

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
  return { ctx, engine, second, place, out, now: () => clock };
}

const live = (ctx: FakeContext) => ctx.sources.filter((s) => s.stoppedAt === null);
/** The node a node plays into (its first). */
const only = (n: FakeNode) => [...n.outputs][0] as FakeNode;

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

  it("echoes a thunder off each range of the land: twice its distance over the speed of sound late, dulled by the air, across the view", () => {
    const { ctx, engine, second, place, now } = setup();
    const here = place('clear');
    // Entering the planet sets them at once, by the conditions then.
    const entered = now();
    engine.setPlace(here);
    second();
    const world = soundWorld(ENV, SEED);
    expect(world.land.echoes.length).toBeGreaterThan(1);
    type Param = { events: { kind: string; value: unknown }[] };
    const param = (n: FakeNode, name: string) => (n as unknown as Record<string, Param>)[name]!;
    const first = (p: Param) => p.events.find((e) => e.kind === 'set')?.value as number;
    const latest = (p: Param) => p.events[p.events.length - 1]!.value as number;
    // What a thunder sends to the land: one node feeding the roll's convolver and every range's echo.
    const roll = ctx.nodes.find((n) => n.kind === 'convolver' && ctx.nodes.some((m) => m.outputs.has(n) && [...m.outputs].some((o) => o.kind === 'delay')))!;
    const send = ctx.nodes.find((n) => n.outputs.has(roll))!;
    const taps = ctx.nodes.filter((n) => n.kind === 'delay' && send.outputs.has(n));
    expect(taps.length).toBe(LAND_PARTS.length * world.land.echoes.length);
    // The roll as loud as the land closes in (less in the wind), into the thunder's track, as the echoes are.
    const rollOut = only(roll);
    const track = only(rollOut);
    const { conditions } = here.at(entered);
    expect(first(param(rollOut, 'gain'))).toBeCloseTo(landRoll(world.land.enclosure).level * landInWind(conditions.wind.speed).roll, 6);
    world.land.echoes.forEach((echo, i) => {
      const parts = taps.slice(3 * i, 3 * i + 3);
      // Set at once (no glide, which would bend the pitch): twice the distance over the speed of sound, its three
      // parts a little apart and across the view.
      const delays = parts.map((d) => first(param(d, 'delayTime')));
      expect(delays[1]).toBeCloseTo((2000 * echo.distance) / conditions.speed, 6);
      expect(delays[0]! / delays[1]!).toBeCloseTo(LAND_PARTS[0][1], 6);
      expect(delays[2]! / delays[1]!).toBeCloseTo(LAND_PARTS[2][1], 6);
      parts.forEach((delay, k) => {
        const filter = only(delay);
        const gain = only(filter);
        const panner = only(gain);
        // Its highs as twice its distance of air leaves them (fewer in the wind).
        const cutoff = Math.min(16000, airCutoff(2 * echo.distance * world.air.absorb));
        expect(first(param(filter, 'frequency'))).toBeCloseTo(cutoff * landInWind(conditions.wind.speed).dull, 3);
        // As strong as the range answers against the thunder's send, its power split over the parts.
        const level = echo.strength / THUNDER_TUNING.echo / Math.sqrt(LAND_PARTS.length);
        expect(first(param(gain, 'gain'))).toBeCloseTo(level * landInWind(conditions.wind.speed).level, 6);
        expect(param(panner, 'pan') as unknown as { value: number }).toMatchObject({ value: LAND_PARTS[k]![0] });
        expect(panner.outputs.has(track)).toBe(true);
      });
    });
    // Each second after: the wind of the moment, its gusts weakening, dulling and fluttering them as they come.
    second(4);
    const later = here.at(now()).conditions;
    const wind = landInWind(later.wind.speed);
    const echo = world.land.echoes[0]!;
    const gain = only(only(taps[0]!));
    const level = (echo.strength / THUNDER_TUNING.echo / Math.sqrt(LAND_PARTS.length)) * wind.level;
    expect(latest(param(gain, 'gain'))).toBeCloseTo(level, 6);
    expect(latest(param(only(taps[0]!), 'frequency'))).toBeCloseTo(Math.min(16000, airCutoff(2 * echo.distance * world.air.absorb)) * wind.dull, 3);
    // Its flutter: slow noise into the gains of the range's three parts, as deep as the wind makes it.
    const flutter = ctx.nodes.find((n) => n.kind === 'gain' && [...n.outputs].includes(param(gain, 'gain') as unknown as FakeNode))!;
    expect(latest(param(flutter, 'gain'))).toBeCloseTo(level * wind.flutter, 6);
    expect(ctx.sources.some((s) => s.outputs.has(flutter) && s.loop)).toBe(true);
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
    expect(engine.report().tracks.map((t) => t.id)).toEqual(['thunder', 'life', 'ground']);
    const params = ctx.nodes.map((n) => (n as unknown as { gain?: FakeParam }).gain).filter((g): g is FakeParam => g instanceof FakeParam);
    const counts = new Map(params.map((p) => [p, p.events.length]));
    engine.setMuted(['thunder']);
    expect(engine.report().tracks[0]!.muted).toBe(true);
    // The tracks' gains alone are moved (each of the four tracks' own and its send into the place's echo): the
    // thunder's two to 0, its echo with it, and back to 1 once heard again.
    const moved = params.filter((p) => p.events.length > counts.get(p)!);
    expect(moved.length).toBe(8);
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
    const song = songOf({ kind: 'whistle', seed: 5, pitch: 3000 }, 0, () => 0.5);
    engine.play({ id: 'bird', at: now(), voice: 'song', pan: 0.4, level: 0.1, song, cutoff: 12000, echo: 0.3 });
    const added = ctx.nodes.slice(nodes);
    const voice = added.find((n) => n.kind === 'oscillator') as FakeSource;
    expect(voice.type).toBe('sine');
    const at = voice.startedAt!;
    // Each note's pitch set at its start and gliding to its end.
    const glides = voice.frequency.events.filter((e) => e.kind === 'exp');
    expect(glides.length).toBe(song.notes.length);
    song.notes.forEach((n, i) => expect(glides[i]!.at).toBeCloseTo(at + n.at + n.length, 9));
    // Its loudness rising and falling with each note.
    const env = added.find((n) => n.kind === 'gain' && (n as unknown as { gain: FakeParam }).gain.events.some((e) => e.kind === 'ramp')) as unknown as { gain: FakeParam };
    expect(env.gain.events.filter((e) => e.kind === 'ramp').length).toBe(2 * song.notes.length);
    // Stopped once sung, and on the life track (a mute takes it).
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
    const loops = buffers() as FakeSource[];
    expect(loops.length).toBe(2);
    for (const l of loops) expect(l.loop).toBe(true);
    expect(loops[1]!.buffer!.duration / loops[0]!.buffer!.duration).toBeCloseTo(1.21, 3);
    player.set(0.05, { pace: 1.3 }, 1);
    for (const l of loops) expect(l.playbackRate.events.at(-1)).toMatchObject({ kind: 'target', value: 1.3 });
    // A second time, the same buffers (kept in the kit), not rendered again.
    startBed(kit, 'chorus', outs, 0, { chorus });
    const again = buffers() as FakeSource[];
    expect(again[2]!.buffer).toBe(loops[0]!.buffer);
    expect(() => startBed(kit, 'chorus', outs, 0)).toThrow();
  });

  it("strikes the ground's event on its own track: its tones and bursts of noise on the audio clock, then gone", () => {
    const { ctx, engine, second, place, now } = setup();
    engine.setPlace(place('clear'));
    second();
    const nodes = ctx.nodes.length;
    const strike = waveStrike(0.8, true, () => 0.5);
    engine.play({ id: 'wave', at: now(), voice: 'strike', pan: -0.3, level: 0.1, strike, cutoff: 14000, echo: 0.4 });
    const added = ctx.nodes.slice(nodes);
    // A tone for its cliff's boom, a noise for each burst, each from its start.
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
    const at = ctx.currentTime;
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
    gate.place(cave, 1);
    const live = sends.findIndex((s) => last(s.gain) === gatePlaceOf(cave).send);
    expect(live).toBeGreaterThanOrEqual(0);
    expect(gatePlaceOf(cave).send).toBeGreaterThan(0.3);
    expect(sends[1 - live]!.gain.events.at(-1)).toMatchObject({ value: 0, at: 1 });
    expect((only(sends[live]!) as unknown as { buffer: unknown }).buffer).not.toBeNull();
    // Under the sea: the next place in the other send again, dull.
    gate.place(world('undersea', 'coral'), 2);
    expect(last(sends[1 - live]!.gain)).toBe(0.5);
    expect(last(sends[live]!.gain)).toBe(0);
    expect(last(air.frequency)).toBe(700);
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
