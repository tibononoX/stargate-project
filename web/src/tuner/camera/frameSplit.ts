// How a frame's time is split between what it does (the owner, 2026-12-14: "add an info about how the frametime is split between tasks in the debug
// panel. Make the listeners/hooks ... only work if debug mode is on"): the processor's, in laps, each from its mark to the next (CameraTrial.tsx's beat,
// glTrial.ts's draw); its means over the last frames, in the order first met. The graphics card's is cardTimer.ts's. Made and marked only while the
// debug panel is on: nothing timed otherwise. Pure but its clock; tested (test/frameSplit.test.ts).

/** How many of the last frames its means are of. */
export const SPLIT_FRAMES = 120;

export type Split = {
  /** Each lap's name and its mean, ms, in the order first met; the beat's whole, ms; how many frames they are of. */
  laps: readonly (readonly [string, number])[];
  total: number;
  frames: number;
};

export class FrameSplit {
  /** When the lap going on began (none: no beat going on), and its name. */
  private at: number | null = null;
  private name = '';
  /** This beat's laps so far, ms; and the last beats'. */
  private frame = new Map<string, number>();
  private readonly frames: Map<string, number>[] = [];
  /** Every lap's name in the order first met. */
  private readonly order: string[] = [];

  constructor(private readonly clock: () => number = () => performance.now()) {}

  /** A beat begins, its first lap so named. One left early: its laps so far kept, not the one going on (it would hold the wait till this one). */
  start(name: string): void {
    if (this.at !== null) this.close();
    this.at = this.clock();
    this.name = name;
  }
  /** The lap going on ends, the next, so named, begins. A name met again in the same beat adds to its time. */
  lap(name: string): void {
    if (this.at === null) return;
    const t = this.clock();
    if (!this.order.includes(this.name)) this.order.push(this.name);
    this.frame.set(this.name, (this.frame.get(this.name) ?? 0) + t - this.at);
    this.at = t;
    this.name = name;
  }
  /** The beat ends: its laps kept with the last ones'. */
  finish(): void {
    if (this.at === null) return;
    this.lap('');
    this.close();
  }
  private close(): void {
    this.frame.delete('');
    this.frames.push(this.frame);
    if (this.frames.length > SPLIT_FRAMES) this.frames.shift();
    this.frame = new Map();
    this.at = null;
  }
  /** Each lap's mean over the frames kept (a frame without it counting none), their sum. */
  split(): Split {
    const n = this.frames.length;
    if (!n) return { laps: [], total: 0, frames: 0 };
    const laps = this.order.map((name) => [name, this.frames.reduce((s, f) => s + (f.get(name) ?? 0), 0) / n] as const);
    return { laps, total: laps.reduce((s, [, ms]) => s + ms, 0), frames: n };
  }
}

/** The graphics card's passes as the debug panel names them (cardTimer.ts KINDS, its whole aside). */
export const PASSES: Readonly<Record<string, string>> = {
  ready: "Uploads, the sky's view",
  shadows: 'Shadows',
  sky: 'Sky',
  land: 'Land',
  trees: 'Trees',
  things: 'Things on the ground',
  grass: 'Grass',
  gate: 'The gate',
  jumper: 'The jumper',
  hud: 'HUD and nav',
  after: 'Sun shafts, aurora',
};
const ms = (v: number) => `${v.toFixed(2)} ms`;
const share = (part: number, whole: number) => `${whole > 0 ? Math.round((100 * part) / whole) : 0} %`;

/**
 * The debug panel's rows of it (CameraTrial.tsx): the processor's beat and each of its laps, as so many ms and a share of it; the card's frame and each of
 * its passes, the rest of it what none of them is, mostly the card waiting for the processor (`card`: its medians, cardTimer.ts; none, no timer).
 */
export function splitRows(cpu: Split, card: Readonly<Record<string, number>> | null): [string, string][] {
  const rows: [string, string][] = [['Processor', `${ms(cpu.total)} a beat (${cpu.frames} beats)`]];
  for (const [name, t] of cpu.laps) rows.push([`· ${name}`, `${ms(t)}, ${share(t, cpu.total)}`]);
  if (!card) return [...rows, ['Graphics card', 'no timer in this browser']];
  const all = card.all ?? NaN;
  if (!Number.isFinite(all)) return [...rows, ['Graphics card', 'timing…']];
  rows.push(['Graphics card', `${ms(all)} a frame`]);
  let summed = 0;
  for (const [kind, name] of Object.entries(PASSES)) {
    const t = card[kind];
    if (t === undefined || !Number.isFinite(t)) continue;
    summed += t;
    rows.push([`· ${name}`, `${ms(t)}, ${share(t, all)}`]);
  }
  const rest = Math.max(0, all - summed);
  // (A timer counts the time between its two marks, the card's waits for the processor's commands with it: what no pass takes is mostly those.)
  rows.push(['· Waiting, the rest', `${ms(rest)}, ${share(rest, all)}`]);
  return rows;
}
