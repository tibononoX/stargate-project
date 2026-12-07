// Whether people need a suit on a world, in words, the same in the planet info, the editor, the viewer and both maps (shared
// limits.ts `gateSurvival`: what kills there, and what stops it). The description's sentences: planetStory.ts. Pure, tested
// (test/planetStory.test.ts).
import { SURVIVAL_MESSAGES, type SurvivalProblem } from '@stargate/shared';

/** What is wrong with a gravity (Earth's = 1), too weak or too strong: no suit helps. */
export const gravityWords = (gravity: number) => (gravity < 1 ? 'too little gravity to stay healthy' : SURVIVAL_MESSAGES.gravity);

/** `free`: where no suit is needed; `most`: a short card's, at most that many reasons. */
export function peopleWords(problems: readonly SurvivalProblem[], gravity: number, { free = 'Can live here unprotected', most }: { free?: string; most?: number } = {}): string {
  const suit = problems.filter((p) => p !== 'gravity').map((p) => SURVIVAL_MESSAGES[p]);
  const heavy = problems.includes('gravity');
  if (suit.length === 0) return heavy ? `No suit needed, but not for long: ${gravityWords(gravity)}` : free;
  const more = suit.length - (most ?? suit.length);
  return `Need a suit: ${suit.slice(0, most).join(', ')}${more > 0 ? ` and ${more} more` : ''}${heavy && most === undefined ? `; no suit helps against ${gravityWords(gravity)}` : ''}`;
}
