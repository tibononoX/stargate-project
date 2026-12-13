// The ground pushed up round each rock sunk in it, seen in depth by the land (src/tuner/camera/mounds.ts; docs/land-up-close-plan/16, phase 3).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { BLOCK_FLOATS, MOUNDS, MOUNDS_BINDING, MOUNDS_GLSL, cellSide, gridAt, moundHere, moundOf, moundsBlock, moundWide, type Mound } from '../src/tuner/camera/mounds.ts';
import { BROKEN, STONES, WORN } from '../src/tuner/rocks/make.ts';

const program = readFileSync(new URL('../src/lib/glProgram.ts', import.meta.url), 'utf8');

describe("the rocks' lips", () => {
  it('round a worn rock, long sunk, higher than round one broken off lately, as big as it is, never over their top', () => {
    const worn = moundOf(WORN[0]!, 1, 0, 0)!;
    const broken = moundOf(BROKEN[0]!, 1, 0, 0);
    expect(worn.h).toBeGreaterThan(broken?.h ?? 0);
    expect(moundOf(WORN[0]!, 2, 0, 0)!.h).toBeGreaterThanOrEqual(worn.h);
    expect(moundOf(WORN[0]!, 20, 0, 0)!.h).toBe(MOUNDS.top);
    // (A pebble's too low to count.)
    expect(moundOf(STONES[0]!, 0.05, 0, 0)).toBeNull();
  });

  it('highest against the rock, gone some three widths off', () => {
    const m: Mound = { x: 1, z: 2, r: 0.4, h: 0.05 };
    expect(moundHere(m, 1.4, 2)).toBeCloseTo(0.05, 6);
    expect(moundHere(m, 1.6, 2)).toBeLessThan(0.05);
    expect(moundHere(m, 1 + 0.4 + 3.01 * moundWide(0.4), 2)).toBe(0);
  });

  it('in a block, the nearest first, each cell keeping those that reach it, on whole cells round the eye', () => {
    const [x0, z0] = gridAt(5.3, -2.1);
    expect(x0 + MOUNDS.half).toBeCloseTo(Math.floor(5.3 / cellSide()) * cellSide(), 9);
    const mounds: Mound[] = [{ x: 8, z: -2, r: 0.3, h: 0.04 }, { x: 5.5, z: -2, r: 0.2, h: 0.02 }, { x: 60, z: 0, r: 1, h: 0.1 }];
    const block = moundsBlock(mounds, 5.3, -2.1);
    const f = new Float32Array(block);
    const i = new Int32Array(block);
    expect(f.length).toBe(BLOCK_FLOATS);
    // (The far one left out; the nearest first.)
    expect(f[3]).toBe(2);
    expect([f[4], f[6]]).toEqual([5.5, Math.fround(0.2)]);
    // (The cell under the nearer one has it.)
    const cells = 4 + 4 * MOUNDS.most;
    const [ci, cj] = [Math.floor((5.5 - x0) / cellSide()), Math.floor((-2 - z0) / cellSide())];
    expect(Array.from(i.subarray(cells + 4 * (cj * MOUNDS.grid + ci), cells + 4 * (cj * MOUNDS.grid + ci) + 4))).toContain(1);
  });

  it("read by the land's pixels as laid in the block, bound where the program helper binds it", () => {
    expect(MOUNDS_GLSL).toContain(`vec4 mound_[${MOUNDS.most}];`);
    expect(MOUNDS_GLSL).toContain(`ivec4 moundCell_[${MOUNDS.grid * MOUNDS.grid}];`);
    expect(BLOCK_FLOATS).toBe(4 + 4 * MOUNDS.most + 4 * MOUNDS.grid * MOUNDS.grid);
    expect(program).toContain(`['Mounds_', ${MOUNDS_BINDING}]`);
  });
});
