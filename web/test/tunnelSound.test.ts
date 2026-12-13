// What the wormhole sounds like from inside (src/lib/wormhole/sound.ts, tunnelSound.ts; docs/WORMHOLE_PLAN.md, section 11): its parts as made, and each heard at its own
// moment of the trip, however busy the page is and whatever it is told late.
import { describe, expect, it } from 'vitest';
import { fourier } from '../src/lib/ambience/convolve.ts';
import {
  ARRIVAL_LANDS,
  ARRIVAL_SECONDS,
  BAND_LANDS,
  CLOSE_SECONDS,
  OFF_DB,
  SLIT_LEAD,
  TUNNEL_LOOPS,
  VOICES_TUNNEL,
  WORMHOLE_SOUND_DEFAULTS,
  bandHeard,
  bandSeconds,
  gainOfDb,
  levelAt,
  slitLevels,
  slitSeconds,
  tunnelPart,
  wallless,
  type TunnelLoop,
} from '../src/lib/wormhole/sound.ts';
import { AHEAD, TUNNEL_LEVEL, TunnelSound } from '../src/lib/wormhole/tunnelSound.ts';
import { SLIT } from '../src/lib/wormhole/slit.ts';
import { ARRIVAL, ENTRY, MOUTH, Trip, WORMHOLE_DEFAULTS, bandsOf, type Band } from '../src/lib/wormhole/trip.ts';
import type { Job, Rendered } from '../src/lib/ambience/render.ts';

const RATE = 32000;
const dB = (v: number) => 10 * Math.log10(v + 1e-15);
const SIZE = 1024;
const transform = fourier(SIZE);
const mirror = Array.from({ length: SIZE }, (_, k) => parseInt(k.toString(2).padStart(10, '0').split('').reverse().join(''), 2));
/** A side's mean energy at each pitch between two moments (s): a step of `rate` / SIZE / `thin` Hz (`thin`: one sample in so many, for what is low). */
function pitches(x: Float32Array, rate: number, from: number, to: number, thin = 1): Float64Array {
  const [a, b] = [Math.max(0, Math.round(from * rate)), Math.min(x.length, Math.round(to * rate))];
  const out = new Float64Array(SIZE / 2);
  const size = SIZE * thin;
  let many = 0;
  for (let at = Math.min(a, b - size); many === 0 || at + size <= b; at += size / 2, many++) {
    const [re, im] = [new Float64Array(SIZE), new Float64Array(SIZE)];
    for (let i = 0; i < SIZE; i++) {
      const k = at + i * thin;
      if (k < a || k >= b) continue;
      for (let n = 0; n < thin; n++) re[i]! += ((x[k + n] ?? 0) / thin) * (1 - Math.cos((2 * Math.PI * i) / SIZE));
    }
    transform.forward(re, im);
    for (let k = 0; k < SIZE / 2; k++) out[k]! += (re[mirror[k]!]! ** 2 + im[mirror[k]!]! ** 2) / (0.75 * SIZE * SIZE);
  }
  return out.map((v) => v / many);
}
/** Its energy between two pitches. */
function power(x: Float32Array, rate: number, from: number, to: number, low: number, high: number): number {
  const thin = high <= 150 ? 8 : 1;
  const step = rate / SIZE / thin;
  return pitches(x, rate, from, to, thin).reduce((s, v, k) => (k * step >= low && k * step < high ? s + v : s), 0);
}
/** The energy of both sides between two moments (s), between two pitches. */
const loud = ([left, right]: Float32Array[], rate: number, from: number, to: number, low = 40, high = rate / 2) => dB((power(left!, rate, from, to, low, high) + power(right!, rate, from, to, low, high)) / 2);
const COMING: Band = { at: 0, goes: -12, long: 2, bright: 1 };
const OVERTAKING: Band = { at: 0, goes: 12, long: 2, bright: 1 };
const whoosh = (band: Band, seed = 5, falls = 13) => tunnelPart({ of: 'band', band, seed, falls }, RATE).channels;

describe("the tunnel's roar", () => {
  const loops = Object.fromEntries((Object.keys(TUNNEL_LOOPS) as TunnelLoop[]).map((of) => [of, tunnelPart({ of }, RATE)])) as unknown as Record<TunnelLoop, Rendered>;

  it('goes round without a seam, each side its own, its loops never round together', () => {
    const seconds = Object.values(loops).map(({ channels, rate }) => channels[0]!.length / rate);
    // (None a whole number of times another, nor two of them soon together again.)
    for (const [i, a] of seconds.entries()) for (const b of seconds.slice(i + 1)) for (let k = 1; k <= 5; k++) for (let j = 1; j <= 5; j++) expect(Math.abs((k * a) / (j * b) - 1)).toBeGreaterThan(0.005);
    for (const [of, { channels, rate }] of Object.entries(loops)) {
      expect(rate).toBe(TUNNEL_LOOPS[of as TunnelLoop].rate);
      for (const x of channels) {
        // (From its last sample to its first no further than anywhere else.)
        let most = 0;
        for (let i = 1; i < x.length; i++) most = Math.max(most, Math.abs(x[i]! - x[i - 1]!));
        expect(Math.abs(x[0]! - x.at(-1)!)).toBeLessThanOrEqual(most);
        expect(Math.max(...[0, 1, 2, 3].map((k) => x.subarray(k * 30000, (k + 1) * 30000).reduce((m, v) => Math.max(m, Math.abs(v)), 0)))).toBeLessThan(0.4);
      }
      const [l, r] = channels as [Float32Array, Float32Array];
      const [ll, rr, lr] = l.reduce((s, v, i) => [s[0]! + v * v, s[1]! + r[i]! ** 2, s[2]! + v * r[i]!], [0, 0, 0]) as [number, number, number];
      expect(Math.abs(10 * Math.log10(ll / rr))).toBeLessThan(2);
      expect(lr / Math.sqrt(ll * rr)).toBeLessThan(0.85);
    }
  });

  it("is as loud at each pitch as the clips' tunnels, its rumble, body and air each in its place", () => {
    const at = (of: TunnelLoop, low: number, high: number) => loud(loops[of].channels, loops[of].rate, 0, 5, low, high);
    // (Half octaves of the clip of Atlantis, between its whooshes, a few dB either way.)
    expect(Math.abs(at('rumble', 53, 75) - -38)).toBeLessThan(5);
    expect(Math.abs(at('body', 300, 424) - -34.5)).toBeLessThan(4);
    expect(Math.abs(at('body', 1680, 2370) - -39)).toBeLessThan(4);
    expect(Math.abs(at('air', 3360, 4760) - -40.5)).toBeLessThan(4);
    expect(at('rumble', 400, 4000)).toBeLessThan(-60);
    expect(at('body', 40, 150)).toBeLessThan(-60);
    expect(at('air', 100, 1800)).toBeLessThan(-60);
    expect(at('air', 12000, 16000)).toBeLessThan(at('air', 3360, 4760) - 12);
  });

  it("swoops about once a second in its body, as the film's tunnel does", () => {
    const { channels, rate } = loops.body;
    const each = Array.from({ length: 60 }, (_, k) => loud(channels, rate, k * 0.1, k * 0.1 + 0.1, 1200, 2600));
    expect(Math.max(...each) - Math.min(...each)).toBeGreaterThan(6);
  });

  it('has voices far off: tones that waver, from 450 Hz to 2.4 kHz, wide and given back by a great space', () => {
    const { channels, rate } = loops.voices;
    const [l, r] = channels as [Float32Array, Float32Array];
    // (Tones: narrow peaks far over what is between them, where the film's are.)
    const step = rate / SIZE;
    const right = pitches(r, rate, 0, 6);
    const e = pitches(l, rate, 0, 6).map((v, k) => v + right[k]!);
    const band = [...e.slice(Math.round(450 / step), Math.round(2400 / step))].sort((a, b) => a - b);
    expect(dB(band.at(-1)!) - dB(band[band.length >> 1]!)).toBeGreaterThan(12);
    expect(loud(channels, rate, 0, 18, 400, 2500)).toBeGreaterThan(loud(channels, rate, 0, 18, 3500, 6500) + 15);
    // (Far: the space gives the two sides apart, so they share little.)
    const [ll, rr, lr] = l.reduce((s, v, i) => [s[0]! + v * v, s[1]! + r[i]! ** 2, s[2]! + v * r[i]!], [0, 0, 0]) as [number, number, number];
    expect(Math.abs(lr / Math.sqrt(ll * rr))).toBeLessThan(0.5);
  });

  it('has its streaks high, thin and faint, under all of it', () => {
    const { channels, rate } = loops.glints;
    expect(loud(channels, rate, 0, 8, 4000, 12000)).toBeGreaterThan(loud(channels, rate, 0, 8, 100, 3500) + 15);
    expect(loud(channels, rate, 0, 8)).toBeLessThan(-40);
  });
});

describe("a band of light's whoosh", () => {
  it.each([['coming', COMING], ['overtaking', OVERTAKING]])('is loudest as its light passes one, %s: up and down in a fifth of a second, its highs most of all', (_, band) => {
    const x = whoosh(band);
    expect(x[0]!.length / RATE).toBeCloseTo(bandSeconds(band), 2);
    const now = (t: number, low: number, high: number) => loud(x, RATE, BAND_LANDS + t - 0.06, BAND_LANDS + t + 0.06, low, high);
    for (const t of [-0.4, 0.4]) {
      expect(now(0, 1200, 5000)).toBeGreaterThan(now(t, 1200, 5000) + 10);
      expect(now(0, 9000, 15000)).toBeGreaterThan(now(t, 9000, 15000) + 18);
    }
    // (Its ends fade to nothing: no click.)
    for (const side of x) expect(Math.max(...[...side.subarray(0, 40), ...side.subarray(-40)].map(Math.abs))).toBeLessThan(1e-4);
  });

  it('comes from where its light does: ahead then behind, or behind then ahead; a long one for longer, a faint one fainter', () => {
    const [coming, overtaking] = [bandHeard(COMING), bandHeard(OVERTAKING)];
    expect([coming(-0.3).ahead, coming(0.3).ahead].map(Math.sign)).toEqual([1, -1]);
    expect([overtaking(-0.3).ahead, overtaking(0.3).ahead].map(Math.sign)).toEqual([-1, 1]);
    // (As it is drawn: the rim is at the far end of its light; what comes brightens, then is dark at once; what overtakes is there at once, then dies away.)
    const [early, late] = [(f: typeof coming) => f(-0.12).loud, (f: typeof coming) => f(0.12).loud];
    expect(early(coming)).toBeGreaterThan(late(coming));
    expect(late(overtaking)).toBeGreaterThan(early(overtaking));
    const long = bandHeard({ ...COMING, long: 7 });
    expect(long(-0.35).loud).toBeGreaterThan(coming(-0.35).loud * 1.5);
    const full = loud(whoosh(COMING), RATE, BAND_LANDS - 0.1, BAND_LANDS + 0.1);
    expect(loud(whoosh({ ...COMING, bright: 0.6 }), RATE, BAND_LANDS - 0.1, BAND_LANDS + 0.1)).toBeLessThan(full - 2);
  });

  it('falls in pitch as it goes by, whichever way it goes; not at all if told so', () => {
    /** The middle of its pitches, weighed by their loudness, from `a` to `b` round its passing. */
    const middle = (x: Float32Array[], a: number, b: number) => {
      let [sum, all] = [0, 0];
      for (const side of x)
        pitches(side, RATE, BAND_LANDS + a, BAND_LANDS + b).forEach((e, k) => {
          const f = (k * RATE) / SIZE;
          if (f < 700 || f > 6000) return;
          sum += e * Math.log2(f);
          all += e;
        });
      return sum / all;
    };
    const fall = (band: Band, falls: number) => [1, 2, 3, 4, 5, 6].reduce((s, seed) => s + middle(whoosh(band, seed, falls), -0.25, -0.08) - middle(whoosh(band, seed, falls), 0.08, 0.25), 0) / 6;
    for (const band of [COMING, OVERTAKING]) expect(fall(band, 35)).toBeGreaterThan(fall(band, 0) + 0.25);
  });

  it('is its own for each band, the same for every player', () => {
    const [a, b, c] = [whoosh(COMING, 1), whoosh(COMING, 1), whoosh(COMING, 2)];
    expect(a[0]).toEqual(b[0]);
    expect(a[0]).not.toEqual(c[0]);
  });
});

describe('stepping in and coming out', () => {
  it('bursts at once with a deep blow, and swells deepest again as the tunnel opens', () => {
    const { channels: x, rate } = tunnelPart({ of: 'entry' }, RATE);
    expect(loud(x, rate, 0.02, 0.15, 2500, 12000)).toBeGreaterThan(loud(x, rate, 2.4, 2.6, 2500, 12000) + 10);
    const low = (t: number) => loud(x, rate, t - 0.2, t + 0.2, 25, 100);
    expect(loud(x, rate, 0, 0.25, 25, 100)).toBeGreaterThan(low(3.2) + 15);
    expect(low(1.75)).toBeGreaterThan(low(1.05) + 2);
    expect(low(1.65)).toBeGreaterThan(low(3.2) + 12);
    for (const side of x) expect(Math.max(...[...side.subarray(0, 20), ...side.subarray(-40)].map(Math.abs))).toBeLessThan(1e-3);
  });

  it("zips as one is through, a buzz on 780 Hz; then a whoom of low notes goes by from left to right (the 1994 movie's)", () => {
    const { channels: x, rate } = tunnelPart({ of: 'entry' }, RATE);
    // (Its harmonics, held, far over what is between them.)
    const step = rate / SIZE;
    const e = pitches(x[0]!, rate, 0.07, 0.17).map((v, k) => v + pitches(x[1]!, rate, 0.07, 0.17)[k]!);
    const near = (f: number) => Math.max(...[-1, 0, 1].map((d) => e[Math.round(f / step) + d]!));
    const [on, off] = [4, 5, 6, 7, 8].reduce(([a, b], h) => [a + dB(near(780 * h)), b + dB(near(780 * (h + 0.5)))], [0, 0]);
    expect((on - off) / 5).toBeGreaterThan(6);
    // (The whoom: from the left, then the right; well over what follows.)
    const side = (c: 0 | 1, a: number, b: number) => dB(power(x[c]!, rate, a, b, 220, 450));
    expect(side(0, 0.3, 0.5) - side(1, 0.3, 0.5)).toBeGreaterThan(3);
    expect(side(1, 1, 1.25) - side(0, 1, 1.25)).toBeGreaterThan(3);
    expect(loud(x, rate, 0.6, 1.1, 220, 450)).toBeGreaterThan(loud(x, rate, 2.5, 3, 220, 450) + 10);
  });

  it('thumps deep as all is white, then falls away: nothing of its own as one comes out through the surface (the gate\'s sound is played there)', () => {
    const { channels: x, rate } = tunnelPart({ of: 'arrival' }, RATE);
    const at = ARRIVAL_LANDS;
    expect(loud(x, rate, at + 0.02, at + 0.3, 25, 100)).toBeGreaterThan(loud(x, rate, at - 0.5, at - 0.1, 25, 100) + 10);
    const through = at + ARRIVAL.held;
    expect(loud(x, rate, through + 0.2, through + 0.9, 400, 8000)).toBeLessThan(loud(x, rate, at + 0.02, at + 0.2, 400, 8000) - 10);
  });

  it('rises to the white, strikes low as it comes, and is gone under the world there in a couple of seconds', () => {
    const { channels: x, rate } = tunnelPart({ of: 'arrival' }, RATE);
    expect(x[0]!.length / rate).toBeCloseTo(ARRIVAL_SECONDS, 3);
    expect(ARRIVAL_LANDS).toBe(ARRIVAL.comes);
    const high = (t: number) => loud(x, rate, t - 0.1, t + 0.1, 500, 12000);
    for (const [a, b] of [[0.6, 1.5], [1.5, 2.1], [2.1, 2.5]] as const) expect(high(b)).toBeGreaterThan(high(a) + 3);
    const low = (from: number, to: number) => loud(x, rate, ARRIVAL_LANDS + from, ARRIVAL_LANDS + to, 25, 150);
    expect(low(0.03, 0.4)).toBeGreaterThan(low(-0.4, -0.03) + 15);
    expect(low(1.9, 2.3)).toBeLessThan(low(0.03, 0.4) - 12);
    for (const side of x) expect(Math.max(...[...side.subarray(0, 40), ...side.subarray(-40)].map(Math.abs))).toBeLessThan(1e-3);
  });
});

// ------------------------------------------------------------------------------------------ played

class Param {
  value: number;
  events: { kind: 'set' | 'ramp' | 'target'; value: number; at: number }[] = [];
  constructor(value = 0) {
    this.value = value;
  }
  private push(kind: 'set' | 'ramp' | 'target', value: number, at: number) {
    // (As the browser: a moment before the sound began is an error.)
    if (!(at >= 0) || !Number.isFinite(value)) throw new RangeError(`${kind} ${value} at ${at}`);
    this.events.push({ kind, value, at });
    return this;
  }
  setValueAtTime = (value: number, at: number) => this.push('set', value, at);
  linearRampToValueAtTime = (value: number, at: number) => this.push('ramp', value, at);
  setTargetAtTime = (value: number, at: number) => this.push('target', value, at);
  cancelScheduledValues(at: number) {
    this.events = this.events.filter((e) => e.at < at);
    return this;
  }
}
type Source = { began: number; offset: number; stopped: number | undefined; loop: boolean; buffer: { duration: number }; onended: () => void; playbackRate: Param; connect(): void; start(at: number, offset?: number): void; stop(at: number): void };
class Clock {
  currentTime = 10;
  sampleRate = 8000;
  sources: Source[] = [];
  gains: Param[] = [];
  panner = new Param();
  private node<T extends object>(own: T) {
    const node = { context: this, to: null as unknown, connect: (to: unknown) => (node.to = to), disconnect: () => undefined, ...own };
    return node;
  }
  createGain = () => {
    const gain = new Param(1);
    this.gains.push(gain);
    return this.node({ gain });
  };
  createStereoPanner = () => this.node({ pan: this.panner });
  createDynamicsCompressor = () => this.node({ threshold: new Param(), knee: new Param(), ratio: new Param(), attack: new Param(), release: new Param() });
  createBuffer = (channels: number, length: number, rate: number) => ({ duration: length / rate, numberOfChannels: channels, copyToChannel: () => undefined });
  createBufferSource = () => {
    const s: Source = { began: -1, offset: 0, stopped: undefined, loop: false, buffer: { duration: 0 }, onended: () => undefined, playbackRate: new Param(1), connect: () => undefined, start: (at, offset = 0) => void Object.assign(s, { began: at, offset }), stop: (at) => void (s.stopped = at) };
    this.sources.push(s);
    return s;
  };
}

/** A tunnel's sound on a pretended clock, its parts silences of their own lengths; `waits`: made only when told. */
/** How long the stand-in for the gate's recorded sound is, s, and where its burst begins (as the real ones: quiet for a fifth of a second first). */
const SURFACE = 1.37;
const BURST = 0.2;
function setup({ waits = false } = {}) {
  const clock = new Clock();
  const surfaces: number[] = [];
  const jobs: { part: Extract<Job, { kind: 'tunnel' }>['part']; done: () => void }[] = [];
  const renderer = {
    run: (job: Job, done: (out: Rendered) => void) => {
      if (job.kind !== 'tunnel') throw new Error(job.kind);
      const { part } = job;
      const seconds = part.of === 'band' ? bandSeconds(part.band) : part.of === 'arrival' ? ARRIVAL_SECONDS : part.of === 'entry' ? 3.6 : part.of === 'slit' ? slitSeconds(part.pace) : part.of === 'close' ? CLOSE_SECONDS : 10;
      const go = () => done({ channels: [new Float32Array(Math.round(seconds * 100)), new Float32Array(Math.round(seconds * 100))], rate: 100 });
      jobs.push({ part, done: go });
      if (!waits) go();
    },
  };
  const recorded = Float32Array.from({ length: Math.round(SURFACE * 100) }, (_, i) => (i < BURST * 100 ? 0.01 : 0.8 * Math.cos(i)));
  const surface = (seed: number) => (surfaces.push(seed), Promise.resolve({ ...clock.createBuffer(2, recorded.length, 100), sampleRate: 100, length: recorded.length, getChannelData: () => recorded } as unknown as AudioBuffer));
  const sound = new TunnelSound(clock as unknown as BaseAudioContext, {} as AudioNode, renderer, WORMHOLE_SOUND_DEFAULTS, { surface });
  const sources = () => clock.sources;
  // (Each source known by how long it is.)
  const lasts = (s: number) => (x: Source) => !x.loop && Math.abs(x.buffer.duration - s) < 0.011;
  const others = [3.6, ARRIVAL_SECONDS, slitSeconds(WORMHOLE_DEFAULTS.slitPace), CLOSE_SECONDS, SURFACE];
  return {
    clock,
    jobs,
    surfaces,
    sound,
    surfacings: () => sources().filter(lasts(SURFACE)),
    sources,
    entries: () => sources().filter(lasts(3.6)),
    arrivals: () => sources().filter(lasts(ARRIVAL_SECONDS)),
    slits: () => sources().filter(lasts(slitSeconds(WORMHOLE_DEFAULTS.slitPace))),
    closings: () => sources().filter(lasts(CLOSE_SECONDS)),
    loops: () => sources().filter((s) => s.loop),
    whooshes: () => sources().filter((s) => !s.loop && !others.some((o) => lasts(o)(s))),
  };
}
const SEED = 77;
const BANDS = bandsOf(WORMHOLE_DEFAULTS, SEED, 120);
const bandJobs = (t: ReturnType<typeof setup>) => t.jobs.filter((j) => j.part.of === 'band').length;

describe("the tunnel's sound, in step with its picture", () => {
  it('is made ready as the gate opens, once: the same trip asked for again is nothing more', () => {
    const t = setup();
    t.sound.aim({ seed: SEED });
    expect(t.jobs.map((j) => j.part.of).filter((of) => of !== 'band').sort()).toEqual(['air', 'arrival', 'body', 'close', 'clouds', 'entry', 'glints', 'rumble', 'slit', 'voices']);
    const first = bandJobs(t);
    expect(first).toBeGreaterThan(5);
    expect(first).toBeLessThan(20);
    expect(t.sources()).toHaveLength(0);
    t.sound.aim({ seed: SEED });
    // (Nor for what isn't heard of its numbers: how its wall glows.)
    t.sound.aim({ seed: SEED, params: { ...WORMHOLE_DEFAULTS, glow: 1 } });
    expect(bandJobs(t)).toBe(first);
    // Another trip: its own whooshes and stars, the same roar.
    t.sound.aim({ seed: SEED + 1 });
    expect(bandJobs(t)).toBeGreaterThan(first);
    expect(t.jobs.filter((j) => j.part.of !== 'band')).toHaveLength(11);
  });

  it('sets each whoosh on the clock for the moment its light passes, long before it is heard', () => {
    const t = setup();
    t.sound.aim({ seed: SEED });
    t.sound.play(0, 12);
    const until = BANDS.filter((b) => b.at <= AHEAD);
    expect(t.whooshes().map((s) => s.began + BAND_LANDS - s.offset).sort((a, b) => a - b)).toEqual(until.map((b) => expect.closeTo(12 + b.at, 5)));
    expect(t.entries().map((s) => [s.began, s.offset])).toEqual([[12, 0]]);
    expect(t.loops()).toHaveLength(6);
    // On from there, more of them as they near; none twice.
    t.clock.currentTime = 22;
    t.sound.at(10, 22);
    const more = BANDS.filter((b) => b.at <= 10 + AHEAD);
    expect(t.whooshes()).toHaveLength(more.length);
  });

  it('leaves no hole as one steps in: half its roar there at once, the rest as one is drawn in, never going back', () => {
    const t = setup();
    t.sound.aim({ seed: SEED });
    t.sound.play(0, 12);
    const { events } = t.clock.gains.find((g) => g.events.some((e) => e.kind === 'ramp' && e.value === 1))!;
    /** How loud it is at a moment of the trip, s. */
    const roar = (moment: number) => {
      const at = 12 + moment;
      const k = events.findIndex((e) => e.at > at);
      const [a, b] = [events[(k < 0 ? events.length : k) - 1]!, k < 0 ? null : events[k]!];
      return b?.kind === 'ramp' ? a.value + ((b.value - a.value) * (at - a.at)) / (b.at - a.at) : a.value;
    };
    expect(roar(-0.5)).toBe(0);
    expect(roar(0.07)).toBeGreaterThanOrEqual(0.5);
    for (let moment = 0; moment < ENTRY.turnsTo; moment += 0.05) expect(roar(moment + 0.05)).toBeGreaterThan(roar(moment));
    for (const moment of [ENTRY.turnsTo + 0.01, 8]) expect(roar(moment)).toBe(1);
  });

  it('puts right what has not begun when the trip is not where it was thought, and begins it again if it only begins then', () => {
    const t = setup();
    t.sound.aim({ seed: SEED });
    t.sound.play(0, 10);
    // (Four seconds in, its picture is half a second late.)
    t.clock.currentTime = 14.5;
    t.sound.at(4, 14.5);
    const kept = t.whooshes().filter((s) => s.stopped === undefined);
    for (const s of kept.filter((s) => s.began > 14.6)) expect(BANDS.some((b) => Math.abs(10.5 + b.at - (s.began + BAND_LANDS - s.offset)) < 1e-6)).toBe(true);
    // (One that had just begun is left to it.)
    expect(kept.filter((s) => s.began > 14.6).length).toBeGreaterThanOrEqual(BANDS.filter((b) => b.at <= 4 + AHEAD && 10.5 + b.at - BAND_LANDS > 14.6).length - 1);
    expect(t.entries()).toHaveLength(1);

    const u = setup();
    u.sound.aim({ seed: SEED });
    u.sound.play(0, 10);
    // (The page thought it had begun; it begins only now, white till then.)
    u.clock.currentTime = 12;
    u.sound.at(0.02, 12);
    expect(u.entries().map((s) => s.stopped !== undefined)).toEqual([true, false]);
    expect(u.entries()[1]!.began - u.entries()[1]!.offset).toBeCloseTo(11.98, 2);
  });

  it('strikes as all turns white, its rise before; no band passes after, and its roar dies', () => {
    const t = setup();
    t.sound.aim({ seed: SEED });
    t.sound.play(0, 10);
    t.clock.currentTime = 16;
    t.sound.at(6, 16);
    t.sound.comes(9.5);
    t.sound.comes(9.5);
    expect(t.arrivals().map((s) => s.began + ARRIVAL_LANDS - s.offset)).toEqual([expect.closeTo(19.5, 5)]);
    for (const s of t.whooshes().filter((s) => s.began + BAND_LANDS > 19.5 + 1e-6)) expect(s.stopped).toBeDefined();
    const roar = t.clock.gains.find((g) => g.events.some((e) => e.kind === 'ramp' && e.value > 1.2))!;
    expect(roar.events.at(-1)).toMatchObject({ kind: 'target', value: 0, at: 19.5 });
    // (Told late, its picture held up: not again for a hair, put right for more.)
    t.sound.comes(9.51);
    expect(t.arrivals()).toHaveLength(1);
    // Over, its last heard out: then nothing plays.
    t.sound.over();
    expect(t.sound.playing).toBe(true);
    t.arrivals()[0]!.onended();
    expect(t.sound.playing).toBe(false);
    for (const s of t.loops()) expect(s.stopped).toBeDefined();
  });

  it("comes out through the arrival gate's surface with the gate's own sound as one steps in, its burst on the white flash; moved if the white is; taken back if it is stopped first", async () => {
    const t = setup();
    t.sound.aim({ seed: SEED });
    await Promise.resolve();
    expect(t.surfaces).toEqual([SEED]);
    t.sound.play(0, 10);
    t.clock.currentTime = 16;
    t.sound.at(6, 16);
    expect(t.surfacings()).toHaveLength(0);
    t.sound.comes(9.5);
    expect(t.surfacings().map((s) => s.began)).toEqual([expect.closeTo(10 + 9.5 - BURST, 5)]);
    // (The white later: set again, the first let go.)
    t.sound.comes(9.8);
    expect(t.surfacings().filter((s) => s.stopped === undefined).map((s) => s.began)).toEqual([expect.closeTo(10 + 9.8 - BURST, 5)]);
    // (Through the tunnel's own level and its compressor, the exit it is: not at the gate's own, under the tunnel there.)
    const { out, surfacing } = t.sound as unknown as { out: { to: unknown }; surfacing: { level: { to: { to: unknown } } } };
    expect(surfacing.level.to.to).toBe(out);
    t.sound.stop();
    expect(t.surfacings().every((s) => s.stopped !== undefined)).toBe(true);
  });

  it('lets by what was made too late, and joins in where a sound should be by then', () => {
    const t = setup({ waits: true });
    t.sound.aim({ seed: SEED });
    t.sound.play(0, 10);
    expect(t.sources()).toHaveLength(0);
    t.clock.currentTime = 13;
    for (const j of t.jobs) j.done();
    // (Stepping in, three seconds on already; the bands that have passed, not at all.)
    expect(t.entries().map((s) => [s.began, s.offset])).toEqual([[13, 3]]);
    const left = BANDS.filter((b) => b.at > 3 && b.at <= AHEAD);
    expect(t.whooshes()).toHaveLength(left.length);
    for (const s of t.whooshes()) expect(s.began).toBeGreaterThanOrEqual(13);
  });

  it('is nothing of the last trip once another begins, though it was being made', () => {
    const t = setup({ waits: true });
    t.sound.aim({ seed: SEED });
    t.sound.play(0, 10);
    t.sound.stop();
    for (const j of t.jobs) j.done();
    expect(t.sources()).toHaveLength(0);
    expect(t.sound.playing).toBe(false);
    // (Told of a trip nobody hears: nothing.)
    t.sound.at(3, 13);
    t.sound.comes(9);
    expect(t.sources()).toHaveLength(0);
  });

  it('is calm for who asks for less motion: no whoosh, no bursting in, lower', () => {
    const t = setup();
    t.sound.aim({ seed: SEED, calm: true });
    t.sound.play(0, 10);
    expect([t.whooshes().length, t.entries().length, t.loops().length]).toEqual([0, 0, 5]);
    for (const s of t.loops()) expect(s.playbackRate.value).toBeLessThan(0.85);
  });

  it('leans as the tunnel bends, from its wall to its way ahead first; never beyond the moment it is', () => {
    const t = setup();
    // (The very first moments of a page's sound: its picture a little ahead of it.)
    t.clock.currentTime = 0;
    t.sound.aim({ seed: SEED });
    t.sound.play(0.1, -0.02);
    const { events } = t.clock.panner;
    expect(events[0]!.value).toBeGreaterThan(0.3);
    expect(events.at(-1)).toMatchObject({ kind: 'ramp', value: 0, at: expect.closeTo(ENTRY.turnsTo - 0.12, 5) });
    t.clock.currentTime = 5;
    t.sound.at(5.12, 5, -1);
    expect(events.at(-1)!.value).toBeLessThan(-0.3);
  });

  it('is held in by a compressor on its way out, so that its blows stay punchy and nothing clips', () => {
    const t = setup();
    const squeeze = (t.sound as unknown as { out: { to: { threshold: Param; ratio: Param } } }).out.to;
    expect([squeeze.threshold.value, squeeze.ratio.value]).toEqual([-16, 3]);
  });

  it('has each of its parts as loud as its slider says, off at its bottom', () => {
    expect([gainOfDb(0), gainOfDb(OFF_DB), gainOfDb(6)]).toEqual([1, 0, expect.closeTo(2, 1)]);
    const t = setup();
    expect(t.clock.gains[0]!.events.at(-1)!.value).toBeCloseTo(TUNNEL_LEVEL, 6);
    t.sound.mix({ ...WORMHOLE_SOUND_DEFAULTS, whole: OFF_DB });
    expect(t.clock.gains[0]!.events.at(-1)!.value).toBe(0);
  });
});

describe('half way: the stars closing in, the bands, their clouds', () => {
  const PACE = WORMHOLE_DEFAULTS.slitPace;
  const stars = (seed = 3) => tunnelPart({ of: 'slit', pace: PACE, seed }, RATE).channels;
  /** A moment of the stars' part, in the show's seconds from the first star. */
  const show = (s: number) => SLIT_LEAD + s / PACE;
  /** The middle of its pitches between two, weighed by their loudness, in octaves. */
  const middle = (x: Float32Array[], from: number, to: number, low: number, high: number) => {
    let [sum, all] = [0, 0];
    for (const side of x)
      pitches(side, RATE, from, to).forEach((e, k) => {
        const f = (k * RATE) / SIZE;
        if (f < low || f > high) return;
        sum += e * Math.log2(f);
        all += e;
      });
    return sum / all;
  };

  it("goes dark as the tunnel's mouth goes by: its lows up for half a second", () => {
    const x = stars();
    expect(x[0]!.length / RATE).toBeCloseTo(slitSeconds(PACE), 2);
    const rim = SLIT_LEAD + MOUTH.goes;
    const low = (a: number, b: number) => loud(x, RATE, a, b, 30, 220);
    expect(low(rim - 0.05, rim + 0.3)).toBeGreaterThan(low(0, 0.15) + 12);
    expect(low(rim - 0.05, rim + 0.3)).toBeGreaterThan(low(rim + 1.2, rim + 1.5) + 8);
    for (const side of x) expect(Math.max(...[...side.subarray(0, 40), ...side.subarray(-40)].map(Math.abs))).toBeLessThan(1e-3);
  });

  it('swells as a cymbal played backwards as the first stars come, in tones that make no chord; then sizzles as long as there are stars', () => {
    const x = stars();
    const high = (a: number, b: number) => loud(x, RATE, show(a), show(b), 2400, 11000);
    expect(high(0.25, 0.75)).toBeGreaterThan(high(-0.3, -0.05) + 12);
    // (Tones: narrow peaks far over what is between them.)
    const step = RATE / SIZE;
    const band = [...pitches(x[0]!, RATE, show(0.3), show(0.7)).slice(Math.round(2500 / step), Math.round(10000 / step))].sort((a, b) => a - b);
    expect(dB(band.at(-1)!) - dB(band[band.length >> 1]!)).toBeGreaterThan(15);
    // The sizzle: high, and gone with the last star.
    const sizzle = (a: number, b: number) => loud(x, RATE, show(a), show(b), 4000, 11000);
    expect(sizzle(2, 3.5)).toBeGreaterThan(loud(x, RATE, show(2), show(3.5), 500, 1500) + 6);
    expect(sizzle(2, 3.5)).toBeGreaterThan(sizzle(SLIT.gone + 0.3, SLIT.gone + 0.6) + 10);
  });

  it('rushes in, rising, as the bands close in over the last stars, and swishes as the last goes', () => {
    const x = stars();
    expect(loud(x, RATE, show(4.5), show(4.8), 1000, 5000)).toBeGreaterThan(loud(x, RATE, show(3.85), show(4.15), 1000, 5000) + 8);
    expect(middle(x, show(4.6), show(4.8), 900, 5000)).toBeGreaterThan(middle(x, show(4.35), show(4.55), 900, 5000) + 0.12);
    expect(loud(x, RATE, show(SLIT.gone), show(SLIT.gone + 0.15), 6000, 11000)).toBeGreaterThan(loud(x, RATE, show(5.3), show(5.5), 6000, 11000) + 10);
  });

  it('has other tones each time they come, the same for every player', () => {
    const [a, b, c] = [stars(1), stars(1), stars(2)];
    expect(a[0]).toEqual(b[0]);
    expect(a[0]).not.toEqual(c[0]);
  });

  it('rings and sweeps between the bands: wide glassy bands from 5.9 to 8 kHz, big whooshes', () => {
    const { channels: x, rate } = tunnelPart({ of: 'clouds' }, RATE);
    const seconds = x[0]!.length / rate;
    expect(loud(x, rate, 0, seconds, 5800, 8000)).toBeGreaterThan(loud(x, rate, 0, seconds, 8500, 9800) + 3);
    const each = Array.from({ length: Math.floor(seconds / 0.1) }, (_, k) => loud(x, rate, k * 0.1, k * 0.1 + 0.1, 1500, 6000));
    expect(Math.max(...each) - Math.min(...each)).toBeGreaterThan(9);
  });

  it('closes round one again from high to low, with a soft blow as it is round', () => {
    const { channels: x, rate } = tunnelPart({ of: 'close' }, RATE);
    expect(x[0]!.length / rate).toBeCloseTo(CLOSE_SECONDS, 2);
    expect(middle(x, 0.5, 0.8, 700, 9000)).toBeGreaterThan(middle(x, 1.25, 1.5, 700, 9000) + 0.5);
    const low = (a: number, b: number) => loud(x, rate, a, b, 30, 200);
    expect(low(MOUTH.closes, MOUTH.closes + 0.3)).toBeGreaterThan(low(0.2, 0.5) + 10);
  });

  it("takes the walls' sound and their whooshes away once the mouth goes by, gives them back with the bands, the clouds between; all of it again as the tube closes", () => {
    const first = 6;
    const at = (t: number) => levelAt(slitLevels(first, null, PACE), t);
    expect(at(first).slice(0, 4)).toEqual([1, 1, 0, 1]);
    const [walls, whooshes, clouds, rumble, voices] = at(first + MOUTH.goes + 0.5);
    expect([whooshes, clouds, voices]).toEqual([0, 0, 1]);
    expect(at(first - 2)[4]).toBe(VOICES_TUNNEL);
    expect(walls).toBeLessThan(0.5);
    expect(rumble).toBeLessThan(0.7);
    expect(at(first + (SLIT.bands + 2) / PACE)[1]).toBe(1);
    expect(at(first + 6 / PACE)[2]).toBe(1);
    const closes = first + 8;
    const closing = slitLevels(first, closes, PACE);
    expect(levelAt(closing, closes - 0.01)[2]).toBeCloseTo(1, 1);
    expect(levelAt(closing, closes + MOUTH.closes + 0.01)).toEqual([1, 1, 0, 1, VOICES_TUNNEL]);
    for (let t = closes; t < closes + MOUTH.closes; t += 0.1) expect(levelAt(closing, t + 0.1)[0]).toBeGreaterThanOrEqual(levelAt(closing, t)[0]);
    expect(slitLevels(null, null, PACE)).toEqual([[0, 1, 1, 0, 1, VOICES_TUNNEL]]);
    expect([wallless(first - 1, first, PACE), wallless(first + 1, first, PACE), wallless(first + 4 / PACE, first, PACE), wallless(first + 1, null, PACE)]).toEqual([false, true, false, false]);
  });

  it('is told by the trip when the stars come, and when the tube closes again while the world is not there', () => {
    const way = Array.from({ length: 40 }, (_, i) => [i * 40, 200 * Math.sin(i / 7), 0] as [number, number, number]);
    const told = (trip: Trip, ready: number, until: number) => {
      const heard: { at: number; first: number | null; closes: number | null }[] = [];
      while (!trip.over && trip.time < until) {
        if (trip.time > ready) trip.ready();
        trip.step(1 / 30);
        heard.push({ at: trip.time, ...trip.slitHeard });
      }
      return heard;
    };
    // The world there soon: they come once, sure before they are seen, and the end comes between the bands.
    const soon = told(new Trip(way, SEED, 1), 1, 40);
    const firsts = [...new Set(soon.map((h) => h.first).filter((f) => f !== null))];
    expect(firsts).toHaveLength(1);
    expect(soon.find((h) => h.first !== null)!.at).toBeLessThan(firsts[0]! - 2);
    expect(soon.every((h) => h.closes === null)).toBe(true);
    // A world that keeps one waiting: the tube closes round one again, then none are sure to come for a while.
    const slow = told(new Trip(way, SEED, 60), 60, 30);
    const closed = slow.find((h) => h.closes !== null)!;
    expect(closed.closes).toBeGreaterThan(firsts[0]! + SLIT.bands / PACE);
    expect(slow.find((h) => h.at > closed.closes! + MOUTH.closes + 0.1)).toMatchObject({ first: null, closes: null });
  });
});

describe("the stars closing in, in step with their picture", () => {
  const PACE = WORMHOLE_DEFAULTS.slitPace;
  const FIRST = 5.6;

  it("sets their part on the clock as soon as their coming is sure, the walls' sound and whooshes away meanwhile; the tube's closing after; other stars the next time", () => {
    const t = setup();
    t.sound.aim({ seed: SEED });
    t.sound.play(0, 10);
    t.clock.currentTime = 11;
    t.sound.at(1, 11);
    t.sound.closingIn(FIRST, null);
    expect(t.slits().map((s) => s.began)).toEqual([expect.closeTo(10 + FIRST - SLIT_LEAD, 5)]);
    // (None where the tunnel has no wall: there are some.)
    expect(BANDS.some((b) => b.at < AHEAD && wallless(b.at, FIRST, PACE))).toBe(true);
    for (const s of t.whooshes().filter((s) => s.stopped === undefined)) expect(wallless(s.began + BAND_LANDS - s.offset - 10, FIRST, PACE)).toBe(false);
    // (The whooshes' own level: none from just after the mouth goes by, back with the bands.)
    const [gone, back] = [10 + FIRST + MOUTH.goes + 0.1, 10 + FIRST + (SLIT.bands + 0.4) / PACE];
    const ramps = (g: Param, at: number, value: number) => g.events.some((e) => e.kind === 'ramp' && Math.abs(e.at - at) < 1e-6 && e.value === value);
    expect(t.clock.gains.filter((g) => ramps(g, gone, 0) && ramps(g, back, 1))).toHaveLength(1);
    // (Told again: nothing more.)
    t.sound.closingIn(FIRST, null);
    expect(t.slits()).toHaveLength(1);
    // The tube closes round one again.
    const closes = FIRST + 7;
    t.clock.currentTime = 10 + closes - 0.5;
    t.sound.at(closes - 0.5, 10 + closes - 0.5);
    t.sound.closingIn(FIRST, closes);
    expect(t.closings().map((s) => s.began)).toEqual([expect.closeTo(10 + closes, 5)]);
    // Over, the tube round again; the next time they come, other stars.
    t.clock.currentTime = 10 + closes + 2;
    t.sound.at(closes + 2, 10 + closes + 2);
    t.sound.closingIn(null, null);
    t.sound.closingIn(closes + 16, null);
    expect(new Set(t.jobs.filter((j) => j.part.of === 'slit').map((j) => JSON.stringify(j.part))).size).toBe(2);
    expect(t.slits()).toHaveLength(2);
  });

  it('sets them again where they should be when the trip is not where it was thought', () => {
    const t = setup();
    t.sound.aim({ seed: SEED });
    t.sound.play(0, 10);
    t.clock.currentTime = 11;
    t.sound.closingIn(FIRST, null);
    t.clock.currentTime = 12;
    t.sound.at(2, 12.5);
    expect(t.slits().filter((s) => s.stopped === undefined).map((s) => s.began)).toEqual([expect.closeTo(10.5 + FIRST - SLIT_LEAD, 5)]);
  });

  it('hears nothing of them for who asks for less motion', () => {
    const t = setup();
    t.sound.aim({ seed: SEED, calm: true });
    t.sound.play(0, 10);
    t.sound.closingIn(FIRST, null);
    expect(t.slits()).toHaveLength(0);
    expect(t.jobs.some((j) => ['slit', 'clouds', 'close'].includes(j.part.of))).toBe(false);
  });
});
