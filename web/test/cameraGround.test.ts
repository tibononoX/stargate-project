// Play in 3D's star system map lays a gate's world's real ground on its ball (src/tuner/camera/maps/groundFrame.ts; the owner's request, 2026-12-13), and
// its system's other rocky planets' (docs/real-sky-plan/08 phase 2), each made in a worker, one at a time (maps/ground.ts).
import { describe, expect, it, vi } from 'vitest';
import { fineGroundOf, fineIf, GROUND_SIDE, groundIf, groundOf, letGoFine, neighbourGroundOf, NEIGHBOUR_SIDE, onGround } from '../src/tuner/camera/maps/ground.ts';
import { groundFrame } from '../src/tuner/camera/maps/groundFrame.ts';
import type { FromGround, ToGround } from '../src/tuner/camera/maps/groundWorker.ts';
import { worldMap } from '../src/tuner/camera/worldMap.ts';

describe("a gate's world's ground on its ball, in Play in 3D's system map", () => {
  it('turns its ball onto its map: square, not mirrored, the gate where its map has it', () => {
    const { placed } = worldMap(3000);
    const f = groundFrame(placed);
    const col = (i: number) => [f[3 * i]!, f[3 * i + 1]!, f[3 * i + 2]!];
    const dot = (a: number[], b: number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
    const cross = (a: number[], b: number[]) => [a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!];
    const [m, e, n] = [col(0), col(1), col(2)];
    for (const [a, b, v] of [[m, m, 1], [e, e, 1], [n, n, 1], [m, e, 0], [m, n, 0], [e, n, 0]] as const) expect(dot(a, b)).toBeCloseTo(v, 9);
    // (Right-handed: its east is its north crossed with its meridian, as it turns.)
    expect(dot(cross(n, m), e)).toBeCloseTo(1, 9);
    // The gate, at its latitude on its prime meridian, falls where its map has it.
    const phi = (placed.latitude * Math.PI) / 180;
    const gate = [0, 1, 2].map((i) => m[i]! * Math.cos(phi) + n[i]! * Math.sin(phi));
    for (let i = 0; i < 3; i++) expect(gate[i]).toBeCloseTo(placed.up[i]!, 6);
  }, 60_000);
});

describe('the grounds made', () => {
  it('one at a time, the last asked for first, what the sky asks for later after all the rest; each one\'s mean from what its faces reflect', () => {
    const posted: { worker: { onmessage: ((e: { data: FromGround }) => void) | null }; job: ToGround }[] = [];
    vi.stubGlobal(
      'Worker',
      class {
        onmessage: ((e: { data: FromGround }) => void) | null = null;
        onerror: (() => void) | null = null;
        postMessage(job: ToGround) {
          posted.push({ worker: this, job });
        }
        terminate() {}
      },
    );
    let came = 0;
    const stop = onGround(() => came++);
    // (Each worker's faces done, what they reflect summed: 0.3, 0.2 and 0.1 on the mean.)
    const finish = (k: number) => {
      const { worker, job } = posted[k]!;
      const faces = job.faces.map((face) => ({ face, mips: [new Uint8ClampedArray(4)] }));
      worker.onmessage!({ data: { faces, frame: [1, 0, 0, 0, 1, 0, 0, 0, 1], light: [0.6, 0.4, 0.2, 2] } });
    };
    const made = () => posted.map(({ job }) => (job.neighbour === null ? `${job.seed}` : `${job.seed}:${job.neighbour}`));
    expect(neighbourGroundOf(7, 1, true)).toBeNull();
    neighbourGroundOf(7, 2, true);
    groundOf(9);
    neighbourGroundOf(7, 3, true);
    // (Asked for later again: where it was. Then shown big in the map: made next.)
    neighbourGroundOf(7, 2, true);
    neighbourGroundOf(7, 3);
    expect(made()).toEqual(['7:1']);
    expect(posted[0]!.job).toMatchObject({ seed: 7, neighbour: 1, side: NEIGHBOUR_SIDE, faces: [0, 1, 2, 3, 4, 5], given: null });
    finish(0);
    const g = groundIf(7, 1)!;
    expect(g).toMatchObject({ seed: 7, neighbour: 1, side: NEIGHBOUR_SIDE, mean: [0.3, 0.2, 0.1] });
    expect(neighbourGroundOf(7, 1, true)).toBe(g);
    for (let k = 1; k < 4; k++) finish(k);
    expect(made()).toEqual(['7:1', '7:3', '9', '7:2']);
    expect(came).toBe(4);
    expect(groundIf(9)!.neighbour).toBeNull();
    stop();
    vi.unstubAllGlobals();
  });
});

describe("a near planet's finer ground (docs/real-sky-plan/10 phase 7)", () => {
  it('is made next, as fine as a gate\'s world\'s, its faces shared among up to six workers; let go as it falls behind, and not kept if let go while made', () => {
    const posted: { worker: { onmessage: ((e: { data: FromGround }) => void) | null }; job: ToGround }[] = [];
    vi.stubGlobal('navigator', { hardwareConcurrency: 16 });
    vi.stubGlobal(
      'Worker',
      class {
        onmessage: ((e: { data: FromGround }) => void) | null = null;
        onerror: (() => void) | null = null;
        postMessage(job: ToGround) {
          posted.push({ worker: this, job });
        }
        terminate() {}
      },
    );
    const finish = (from: number, to: number) => {
      for (let k = from; k < to; k++) {
        const { worker, job } = posted[k]!;
        worker.onmessage!({ data: { faces: job.faces.map((face) => ({ face, mips: [new Uint8ClampedArray(4)] })), frame: [1, 0, 0, 0, 1, 0, 0, 0, 1], light: [0.3, 0.3, 0.3, 1], ...(job.relief ? { top: 4620 } : {}) } });
      }
    };
    // (Its fine one asked for, then its small one later: the fine one first, in six workers of one face each, each making its map.)
    expect(fineGroundOf(11, 4)).toBeNull();
    neighbourGroundOf(11, 4, true);
    // (With its relief: each texel's height in its alpha, its highest land given back, for the sky to light its slopes by: phase 7.)
    expect(posted.map((p) => p.job)).toEqual([0, 1, 2, 3, 4, 5].map((f) => ({ seed: 11, neighbour: 4, side: GROUND_SIDE, faces: [f], given: null, relief: true })));
    finish(0, 6);
    expect(fineIf(11, 4)).toMatchObject({ seed: 11, neighbour: 4, side: GROUND_SIDE, top: 4620 });
    expect(fineGroundOf(11, 4)).toBe(fineIf(11, 4));
    // (Then its small one, apart: one worker.)
    expect(posted.slice(6).map((p) => p.job)).toEqual([{ seed: 11, neighbour: 4, side: NEIGHBOUR_SIDE, faces: [0, 1, 2, 3, 4, 5], given: null }]);
    finish(6, 7);
    expect(groundIf(11, 4)!.side).toBe(NEIGHBOUR_SIDE);
    // (Fallen behind: let go, its small one kept.)
    letGoFine(11, 4);
    expect(fineIf(11, 4)).toBeNull();
    expect(groundIf(11, 4)).not.toBeNull();
    // (Asked again, let go while being made: not kept when it comes.)
    fineGroundOf(11, 4);
    letGoFine(11, 4);
    finish(7, 13);
    expect(fineIf(11, 4)).toBeNull();
    vi.unstubAllGlobals();
  });
});
