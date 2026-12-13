// How finely the puddle jumper is made, its levels of detail (the owner's request, 2026-12-13: "optimize it as much as you can, without sacrificing any
// details up close? It'll need LODs too"; docs/jumper-plan/08-optimised.md): 0 all of it, for close up; 1, 2, 3 each coarser, for further and further away.
// Set for the time one is made (`madeAt`), read by what makes it (`detail`). Which one a view needs: so many pixels to a metre on the screen (`levelFor`).
// Pure.

export type Level = 0 | 1 | 2 | 3;
export const LEVELS: readonly Level[] = [0, 1, 2, 3];
let now: Level = 0;
/** The level being made. */
export const detail = (): Level => now;
/** Makes something at a level, the level put back after. */
export function madeAt<T>(level: Level, make: () => T): T {
  const was = now;
  now = level;
  try {
    return make();
  } finally {
    now = was;
  }
}
/**
 * From how many pixels a metre of it takes on the screen each level serves (level 0 as long as a centimetre is more than half a pixel; then 1 until a
 * centimetre is a fifth of one, 2 until a twentieth); the share that must be passed beyond either way before it changes, so that it does not flicker.
 */
export const SERVES: readonly number[] = [50, 18, 5];
const ROOM = 0.12;
/** The level a view needs, so many pixels to a metre of the ship on the screen, from the one it had. */
export function levelFor(perMetre: number, was: Level = 0): Level {
  const k = SERVES.findIndex((least) => perMetre >= least);
  const want = (k < 0 ? 3 : k) as Level;
  if (want === was) return was;
  // (Finer once past its own bound by that share, coarser once below its own by as much.)
  const bound = want < was ? SERVES[want]! * (1 + ROOM) : SERVES[was]! * (1 - ROOM);
  return (want < was ? perMetre >= bound : perMetre < bound) ? want : was;
}
