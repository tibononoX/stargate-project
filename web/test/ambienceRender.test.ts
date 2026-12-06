// What makes the soundscape's buffers (docs/SOUND_PLAN.md, phase 6): the jobs (lib/ambience/render.ts), who runs them
// (renderer.ts: a worker, or in place), and a thunder's roll worked out ahead (convolve.ts).
import { seededRandom } from '@stargate/shared';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { convolve, convolverScale, echoOf, fourier, halved } from '../src/lib/ambience/convolve.ts';
import { runJob, type Job } from '../src/lib/ambience/render.ts';
import { WORKER_IDLE, WorkerRenderer, inPlace, type JobWorker } from '../src/lib/ambience/renderer.ts';
import { thunderOf } from '../src/lib/ambience/score.ts';
import { figuresOf } from '../src/lib/ambience/voices.ts';

const noise = (length: number, salt: number) => {
  const random = seededRandom(7, salt);
  return Float32Array.from({ length }, () => random() * 2 - 1);
};
const energy = (samples: Float32Array) => samples.reduce((a, v) => a + v * v, 0);

describe('an echo worked out ahead', () => {
  it('transforms and comes back', () => {
    const { forward, inverse } = fourier(64);
    const re = Float64Array.from(noise(64, 1));
    const im = Float64Array.from(noise(64, 2));
    const [was, wasIm] = [re.slice(), im.slice()];
    forward(re, im);
    expect(re[0]).toBeCloseTo(was.reduce((a, v) => a + v, 0), 9);
    inverse(re, im);
    re.forEach((v, i) => expect(v / 64).toBeCloseTo(was[i]!, 9));
    im.forEach((v, i) => expect(v / 64).toBeCloseTo(wasIm[i]!, 9));
  });

  it('is the sum a convolver makes, each side through its own echo, over several blocks and to the end of its tail', () => {
    const sides: [Float32Array, Float32Array] = [noise(900, 3), noise(900, 4)];
    const echo: [Float32Array, Float32Array] = [noise(100, 5), noise(100, 6)];
    const out = convolve(sides, echoOf(echo));
    for (const c of [0, 1] as const) {
      expect(out[c].length).toBe(999);
      for (const i of [0, 1, 99, 157, 158, 500, 899, 998]) {
        let sum = 0;
        for (let k = 0; k < 100; k++) sum += echo[c][k]! * (sides[c][i - k] ?? 0);
        expect(out[c][i], `${c}:${i}`).toBeCloseTo(sum, 4);
      }
    }
  });

  it("scales an echo as the Web Audio spec's convolver does, whatever its own loudness", () => {
    const side = noise(1000, 8);
    const scale = convolverScale([side, side], 48000);
    expect(convolverScale([side.map((v) => v * 10), side.map((v) => v * 10)], 48000) * 10).toBeCloseTo(scale, 6);
    expect(convolverScale([side, side], 24000)).toBeCloseTo(2 * scale, 9);
  });

  it('halves a rate, keeping what is under half the new one, taking out what is over it', () => {
    const tone = (f: number) => Float32Array.from({ length: 4800 }, (_, i) => Math.sin((2 * Math.PI * f * i) / 48000));
    const low = halved(tone(1000)).subarray(100, 2300);
    low.forEach((v, i) => expect(v).toBeCloseTo(Math.sin((2 * Math.PI * 1000 * (i + 100)) / 24000), 3));
    expect(energy(halved(tone(16000)).subarray(100, 2300))).toBeLessThan(1e-4 * energy(low));
  });
});

const thunderJob = (): Job => {
  const th = thunderOf(7, 3, 2, 343);
  return { kind: 'thunder', bolt: th.bolt, speed: 343, rate: 24000, figures: figuresOf(th), crest: 12, width: 1 };
};

describe('the jobs', () => {
  it('give the same samples each time, a thunder with its loudness and its roll', () => {
    const roll = { decay: 1, knee: 700, seed: 1, predelay: 0.15, swell: 0.35 };
    const job = { ...thunderJob(), roll } as Job;
    const out = runJob(job);
    expect(runJob(job)).toEqual(out);
    expect(out.loudness).toBeGreaterThan(0);
    // It comes after the thunder's first wave (its echo's delay), and rolls on past its end.
    expect(out.roll![0]!.length).toBeGreaterThan(out.channels[0]!.length + 24000);
    expect(energy(out.roll![0]!.subarray(0, 24000 * 0.14))).toBeLessThan(1e-4 * energy(out.roll![0]!));
    expect(runJob(thunderJob()).roll).toBeUndefined();
  });
});

describe('who runs them', () => {
  afterEach(() => void vi.useRealTimers());
  const echo = (seed: number): Job => ({ kind: 'echo', rate: 8000, decay: 0.1, brightness: 0.5, seed, salt: 227 });
  const fake = () => {
    const asked: { id: number; job: Job }[] = [];
    const worker: JobWorker & { ended: boolean } = { ended: false, onmessage: null, onerror: null, postMessage: (m: { id: number; job: Job }) => void asked.push(m), terminate: () => void (worker.ended = true) };
    return { asked, worker, answer: () => asked.splice(0).forEach(({ id, job }) => worker.onmessage!({ data: { id, out: runJob(job), ms: 5 } } as MessageEvent)) };
  };

  it('hands them to the worker, each answer to who asked; ends it after a minute without work, starts another for more', () => {
    vi.useFakeTimers();
    const made: ReturnType<typeof fake>[] = [];
    const renderer = new WorkerRenderer(() => (made.push(fake()), made.at(-1)!.worker));
    const got: number[] = [];
    renderer.run(echo(1), (out) => got.push(energy(out.channels[0]!)));
    renderer.run(echo(2), (out) => got.push(energy(out.channels[0]!)));
    expect(got).toEqual([]);
    made[0]!.answer();
    expect(got).toEqual([1, 2].map((seed) => energy(runJob(echo(seed)).channels[0]!)));
    vi.advanceTimersByTime(WORKER_IDLE - 1);
    expect(made[0]!.worker.ended).toBe(false);
    vi.advanceTimersByTime(1);
    expect(made[0]!.worker.ended).toBe(true);
    renderer.run(echo(3), () => got.push(0));
    made[1]!.answer();
    expect(got.length).toBe(3);
    // What it did, for the performance log: none of it on the page's thread.
    expect(renderer.work).toEqual({ jobs: 3, ms: 15, onPage: 0 });
  });

  it('runs them in place where a worker fails: what it was asked, and all that follows', () => {
    const { worker, asked } = fake();
    const renderer = new WorkerRenderer(() => worker);
    let got = 0;
    renderer.run(echo(1), () => got++);
    expect(asked.length).toBe(1);
    worker.onerror!({} as ErrorEvent);
    expect(got).toBe(1);
    renderer.run(echo(2), () => got++);
    expect(got).toBe(2);
    expect(renderer.work).toMatchObject({ jobs: 2, onPage: 2 });
    new WorkerRenderer(() => {
      throw new Error('no workers here');
    }).run(echo(3), () => got++);
    expect(got).toBe(3);
    inPlace.run(echo(4), () => got++);
    expect(got).toBe(4);
  });
});
