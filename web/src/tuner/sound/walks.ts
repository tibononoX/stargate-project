// The sound tester's characters: what one does on a ground, as the cues the game's own sends (lib/character/cues.ts), each at
// its moment. Pure.
import type { Figure } from '@stargate/shared';
import { SURFACES, type CharacterCue, type SurfaceKind } from '../../lib/character/cues.ts';

export type Timed = { after: number; cue: CharacterCue };
export type Who = { who: string; figure: Figure; x: number; z: number; wet: number };

/** A pace: how hard a foot comes down, a step's length (s), heel to ball (s; a run has no heel), how hard he breathes. */
export const PACES = {
  sneak: { name: 'Sneak', force: 0.08, step: 0.62, ball: 0.17, breath: 0.05 },
  walk: { name: 'Walk', force: 0.3, step: 0.53, ball: 0.13, breath: 0.12 },
  run: { name: 'Run', force: 0.6, step: 0.36, ball: 0, breath: 0.5 },
  sprint: { name: 'Sprint', force: 0.85, step: 0.29, ball: 0, breath: 0.8 },
} as const;
export type Pace = keyof typeof PACES;

/** What is done once. */
export const ONCE = {
  turn: 'Turn', stop: 'Skid', jump: 'Jump', land: 'Land', drop: 'Land hard', climb: 'Climb', torch: 'Flashlight',
} as const;
export type Once = keyof typeof ONCE;

/** The grounds in the order shown. */
export const GROUNDS: readonly SurfaceKind[] = SURFACES;

const cueOf = (on: SurfaceKind, w: Who, n: number, rest: Pick<CharacterCue, 'kind' | 'force'> & Partial<CharacterCue>): CharacterCue => ({ who: w.who, figure: w.figure, x: w.x, y: 0, z: w.z, behind: false, surface: on, wet: w.wet, side: 0, vx: 0, vz: 0, n, ...rest });

/** One step at a pace, the `i`th: the foot, his clothes and gear, his breath every few. */
export function stepOf(on: SurfaceKind, pace: Pace, i: number, w: Who, random: () => number): Timed[] {
  const p = PACES[pace];
  const n = () => Math.floor(random() * 2 ** 31);
  const side = (i % 2) as 0 | 1;
  const force = p.force * (0.92 + 0.16 * random());
  const out: Timed[] = [];
  const at = (after: number, rest: Parameters<typeof cueOf>[3]) => out.push({ after, cue: cueOf(on, w, n(), { side, ...rest }) });
  if (p.ball > 0) {
    at(0, { kind: 'step', part: 'heel', force });
    at(p.ball, { kind: 'step', part: 'ball', force });
  } else at(0, { kind: 'step', part: 'ball', force });
  at(0.68 * p.step, { kind: 'push', force });
  at(0.35 * p.step, { kind: 'cloth', force });
  if (p.ball === 0 || i % 2 === 0) at(0.03, { kind: 'gear', force });
  // In over so many steps, out over as many.
  const steps = p.ball > 0 ? 3 : 2;
  if (i % steps === 0) at(0.1, { kind: i % (2 * steps) === 0 ? 'inhale' : 'exhale', force: p.breath, seconds: 0.8 * steps * p.step });
  return out;
}

/** Something done once. */
export function onceOf(on: SurfaceKind, what: Once, w: Who, random: () => number): Timed[] {
  const out: Timed[] = [];
  const at = (after: number, rest: Parameters<typeof cueOf>[3]) => out.push({ after, cue: cueOf(on, w, Math.floor(random() * 2 ** 31), rest) });
  const landing = (after: number, force: number) => {
    at(after, { kind: 'land', force });
    if (force > 0.7) at(after + 0.08, { kind: 'effort', force });
  };
  switch (what) {
    case 'turn':
      at(0, { kind: 'scuff', force: 0.3 });
      at(0.28, { kind: 'cloth', force: 0.3 });
      at(0.45, { kind: 'scuff', force: 0.25, side: 1 });
      break;
    case 'stop':
      at(0, { kind: 'step', part: 'ball', force: 0.8 });
      at(0.08, { kind: 'skid', force: 0.6, seconds: 0.45 });
      at(0.2, { kind: 'gear', force: 0.6 });
      at(0.6, { kind: 'step', part: 'ball', force: 0.25, side: 1 });
      break;
    case 'jump':
      at(0, { kind: 'jump', force: 0.5 });
      at(0.1, { kind: 'gear', force: 0.3 });
      landing(0.95, 0.5);
      break;
    case 'land':
      landing(0, 0.45);
      break;
    case 'drop':
      landing(0, 1);
      break;
    case 'torch':
      // His flashlight on, and off again (Play in 3D's: tuner/camera/torch.ts).
      at(0, { kind: 'switch', force: 0.3 });
      at(1, { kind: 'switch', force: 0.3 });
      break;
    case 'climb':
      // Up and over a ledge: both hands, a knee, the pull, a boot on top, the hands let go.
      at(0, { kind: 'grab', force: 0.5 });
      at(0.12, { kind: 'grab', force: 0.45, side: 1 });
      at(0.2, { kind: 'bump', force: 0.4 });
      at(0.32, { kind: 'effort', force: 0.6 });
      at(0.45, { kind: 'cloth', force: 0.6 });
      at(0.55, { kind: 'scuff', force: 0.35 });
      at(0.8, { kind: 'bump', force: 0.3, side: 1 });
      at(0.85, { kind: 'gear', force: 0.6 });
      at(1.1, { kind: 'step', part: 'ball', force: 0.35 });
      at(1.2, { kind: 'release', force: 0.3 });
      at(1.45, { kind: 'step', part: 'heel', force: 0.3, side: 1 });
      at(1.7, { kind: 'exhale', force: 0.5, seconds: 0.6 });
      break;
  }
  return out;
}
