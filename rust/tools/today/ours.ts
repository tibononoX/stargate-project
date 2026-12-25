// The show's worlds this game has otherwise than today's, whose own lists (packages/shared) stay as they are: another seed, other words. Read by canon.ts and galaxy.ts.
import { LORE_SEEDS } from '@stargate/shared';

const OURS: Readonly<Record<string, { seed: number; about: string }>> = {
  // (The owner, 2026-12-25: its black hole is not its sun but what the other of its two suns became. rules/src/collapsed.rs)
  'P3W-451': { seed: 1700597646, about: 'One of its two suns has collapsed into a black hole, which draws the other\'s gas and the world itself in; time runs slow there.' },
};

/** Its seed in this game. */
export const seedOf = (name: string): number | undefined => OURS[name]?.seed ?? LORE_SEEDS[name]?.[0];
export const oursOf = (name: string | null) => (name === null ? undefined : OURS[name]);
