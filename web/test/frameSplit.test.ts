// How a frame's time is split between what it does, in Play in 3D's debug panel (src/tuner/camera/frameSplit.ts; the owner, 2026-12-14: "add an info about
// how the frametime is split between tasks in the debug panel. Make the listeners/hooks ... only work if debug mode is on"). Its wiring read as text.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { KINDS } from '../src/tuner/camera/cardTimer.ts';
import { FrameSplit, PASSES, SPLIT_FRAMES, splitRows } from '../src/tuner/camera/frameSplit.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');

/** A split on a clock moved by hand. */
const clocked = () => {
  let t = 0;
  const split = new FrameSplit(() => t);
  return { split, go: (ms: number) => void (t += ms) };
};

describe("a frame's time split between what it does (frameSplit.ts)", () => {
  it('keeps each lap from its mark to the next, a name met again adding to it, their means over the frames kept', () => {
    const { split, go } = clocked();
    for (const [a, b, c] of [[2, 5, 1], [4, 3, 1]]) {
      split.start('sky');
      go(a!);
      split.lap('moving');
      go(b!);
      split.lap('sky');
      go(c!);
      split.finish();
      // (The wait till the next beat counts for nothing.)
      go(100);
    }
    const s = split.split();
    expect(s.frames).toBe(2);
    expect(s.laps).toEqual([['sky', 4], ['moving', 4]]);
    expect(s.total).toBe(8);
  });

  it('keeps a beat left early, its laps so far, not the one going on (it would hold the wait till the next)', () => {
    const { split, go } = clocked();
    split.start('sky');
    go(3);
    split.lap('moving');
    go(50);
    split.start('sky');
    go(1);
    split.finish();
    // (The lap left open never closed: not counted, nor named.)
    expect(split.split()).toEqual({ laps: [['sky', 2]], total: 2, frames: 2 });
  });

  it('keeps no more than its last frames', () => {
    const { split, go } = clocked();
    for (let i = 0; i < SPLIT_FRAMES + 30; i++) {
      split.start('a');
      go(i < 30 ? 100 : 1);
      split.finish();
    }
    expect(split.split()).toMatchObject({ frames: SPLIT_FRAMES, total: 1 });
  });

  it("writes the panel's rows: each lap and each of the card's passes as so many ms and a share of the whole, the rest what none of them is", () => {
    const cpu = { laps: [['Sky and clock', 1], ['Scene: drawing', 3]] as const, total: 4, frames: 120 };
    const rows = splitRows(cpu, { all: 10, land: 4, trees: 2, sky: NaN, frames: 200 });
    expect(rows).toEqual([
      ['Processor', '4.00 ms a beat (120 beats)'],
      ['· Sky and clock', '1.00 ms, 25 %'],
      ['· Scene: drawing', '3.00 ms, 75 %'],
      ['Graphics card', '10.00 ms a frame'],
      ['· Land', '4.00 ms, 40 %'],
      ['· Trees', '2.00 ms, 20 %'],
      ['· Waiting, the rest', '4.00 ms, 40 %'],
    ]);
    // (No timer in this browser; or none come back yet.)
    expect(splitRows(cpu, null).at(-1)).toEqual(['Graphics card', 'no timer in this browser']);
    expect(splitRows(cpu, { all: NaN }).at(-1)).toEqual(['Graphics card', 'timing…']);
  });

  it("names every pass the card times, its whole aside", () => {
    expect(Object.keys(PASSES).sort()).toEqual(KINDS.filter((k) => k !== 'all').sort());
  });

  it('times nothing while the debug panel is off: no laps marked, no card timer made', () => {
    const page = source('CameraTrial.tsx');
    expect(page).toContain("      const cut = kept.debug ? split : null;\n      cut?.start('Sky and clock');\n      r.split = cut;\n      r.timing(kept.debug);");
    // (Every lap through the beat marked through `cut`, none of it when it is none.)
    expect(page.match(/\bsplit\.(lap|start|finish)\(/g)).toBeNull();
    const trial = source('glTrial.ts');
    expect(trial).toContain('    const wanted = on || this.timingAsked;\n    if (wanted && !this.timer) this.timer = new CardTimer(this.gl);');
    expect(trial).toContain("this.split?.lap('Scene: drawing');");
    // (Each pass timed in pairs, every one it begins ended.)
    const begins = trial.match(/this\.timer\?\.begin\('(\w+)'\)/g)!.map((m) => m.slice(19, -2)).sort();
    const ends = trial.match(/this\.timer\?\.end\('(\w+)'\)/g)!.map((m) => m.slice(17, -2)).sort();
    expect(begins).toEqual(ends);
    for (const kind of new Set(begins)) expect(KINDS).toContain(kind);
  });
});
