// The character's test planet (web/character.html, on the hub; the owner's request, 2026-12-07): a course of obstacles round the
// gate's platform, one or more for everything he does: steps and kerbs, pads to jump between, blocks to climb at every
// height, a slope, a narrow beam, a low roof to crouch under, hurdles to vault, a deck with a railing. They are plain
// solids (lib/character/ground.ts `Props`): what can be done with them comes from his rules alone, as with anything that
// will stand there later. In metres: x to the right of the gate's middle, z towards the viewer. All of it, and more than
// he is wide beside it, is in the page's far view (`farGate`). Pure.
import type { Props, Solid } from '../../lib/character/ground.ts';

/** What it is for: its colour. */
export type Use = 'climb' | 'jump' | 'duck' | 'walk' | 'vault';
export type Obstacle = Solid & { use: Use; /** He can only bump into it, go over it or under it. */ bar?: true };

const box = (use: Use, x0: number, x1: number, z0: number, z1: number, top: number, more: Partial<Obstacle> = {}): Obstacle => ({ use, x0, x1, z0, z1, top0: top, top1: top, ...more });
/** Steps up to the right, `n` of them. */
const steps = (x: number, z0: number, z1: number, n: number, rise: number, tread: number) => Array.from({ length: n }, (_, i) => box('walk', x + i * tread, x + (i + 1) * tread, z0, z1, (i + 1) * rise));

/** The low roof: its underside, what it stands on. */
export const ROOF = { low: 1.36, x0: -4.8, x1: -3, z0: 5.3, z1: 6.8 };
const post = (x: number, z: number) => box('duck', x - 0.06, x + 0.06, z - 0.06, z + 0.06, ROOF.low, { bar: true });
/** The deck with a railing, reached by its steps. */
export const DECK = { top: 1, x0: 3.8, x1: 4.85, z0: 5.3, z1: 6.7, rail: 0.75 };

export const COURSE: readonly Obstacle[] = [
  // To the right, by the platform: something to climb at every height, each from the one before or from the front; a slope up to the first.
  box('climb', 4.7, 5.8, -0.8, 2.1, 0.6),
  box('climb', 5.8, 6.9, -0.8, 2.1, 1.15),
  box('climb', 6.9, 8, -0.8, 2.1, 1.75),
  box('climb', 8, 9.1, -0.8, 2.1, 2.3),
  box('walk', 4.8, 5.7, 2.1, 3.8, 0.6, { top1: 0 }),
  // To the left: pads to jump between, further up each time; a narrow beam before them.
  box('jump', -5.5, -4.7, -0.8, 1.9, 0.45),
  box('jump', -7.5, -6.7, -0.8, 1.9, 0.8),
  box('jump', -9.5, -8.7, -0.8, 1.9, 1.2),
  box('walk', -8.6, -5.2, 2.9, 3.2, 0.5),
  // In front, to the left: a low roof, then a bar, to crouch under.
  box('duck', ROOF.x0, ROOF.x1, ROOF.z0, ROOF.z1, ROOF.low + 0.24, { low: ROOF.low }),
  ...[ROOF.x0 + 0.1, ROOF.x1 - 0.1].flatMap((x) => [ROOF.z0 + 0.1, ROOF.z1 - 0.1].map((z) => post(x, z))),
  box('duck', -2.16, -2.06, 5.3, 6.8, 1.5, { low: 1.4, bar: true }),
  box('duck', -2.17, -2.05, 5.24, 5.36, 1.5, { bar: true }),
  box('duck', -2.17, -2.05, 6.74, 6.86, 1.5, { bar: true }),
  // To the right: kerbs, hurdles to jump or vault, steps up to a deck with a railing on its front.
  box('walk', -1.1, -0.4, DECK.z0, DECK.z1, 0.12),
  box('walk', -0.4, 0.2, DECK.z0, DECK.z1, 0.2),
  box('vault', 0.9, 1, DECK.z0, DECK.z1, 0.45, { bar: true }),
  box('vault', 1.8, 1.9, DECK.z0, DECK.z1, 0.9, { bar: true }),
  ...steps(2.6, DECK.z0, DECK.z1, 4, 0.2, 0.3),
  box('climb', DECK.x0, DECK.x1, DECK.z0, DECK.z1, DECK.top),
  box('vault', DECK.x0, DECK.x1, DECK.z1 - 0.1, DECK.z1, DECK.top + DECK.rail, { low: DECK.top + DECK.rail - 0.12, bar: true }),
  ...[DECK.x0, DECK.x1 - 0.08].map((x) => box('vault', x, x + 0.08, DECK.z1 - 0.09, DECK.z1 - 0.01, DECK.top + DECK.rail, { low: DECK.top, bar: true })),
];

export const courseProps: Props = { solids: COURSE.filter((o) => !o.bar), bars: COURSE.filter((o) => o.bar) };

/** The gate in a window that shows it all: some twenty metres across; he is smaller there. */
export const farGate = (width: number, height: number) => ({ cx: width / 2, top: Math.round(height * 0.14), size: Math.min(650, Math.round(width * 0.265)) });
